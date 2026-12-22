//! Themed widget builders and the pointer and focus layer behind them.
//!
//! The size gate in research R1 ruled out Bevy's `bevy_ui_widgets` and `ui_picking`, so buttons
//! use the spec 001 hit test, extended with hover and pressed state. A button fires on press, as
//! in spec 001, and the swing guard in `presentation/input.rs` keeps that click from becoming a
//! swing. Keyboard focus is a hand-written list in place of `bevy_input_focus`: every action and
//! setting carries a [`Focusable`], each menu numbers its stops with [`FocusOrder`], and
//! [`UiFocus`] holds the focused stop. Every builder emits [`UiAction`] messages; screens never see
//! the pointer or keyboard directly.

use bevy::input::touch::Touches;
use bevy::prelude::*;
use bevy::ui::ComputedStackIndex;
use bevy::window::PrimaryWindow;

use super::UiScreen;
use super::input_map::{UiAction, UiActionRequested};
use super::roles::{
    ButtonLabel, ButtonRole, FaceRole, SpaceSize, SpacingRole, SurfaceRole, TextRole, TextTone,
};
use super::settings::{SettingRow, Step};
use crate::presentation::theme::{ActiveTheme, ButtonKind, ButtonState, TypeSize, zones};
use crate::presentation::touch::InputMode;

/// A pointer- and keyboard-activated control.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiButton {
    pub action: UiAction,
}

/// Interaction state that picks a button's theme colors.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WidgetState {
    pub hovered: bool,
    pub pressed: bool,
    pub focused: bool,
    pub disabled: bool,
}

impl WidgetState {
    /// Disabled wins, then pressed, hover, and focus. The focus ring outline is drawn separately,
    /// so a hovered focused button still shows its ring.
    pub fn button_state(&self) -> ButtonState {
        if self.disabled {
            ButtonState::Disabled
        } else if self.pressed {
            ButtonState::Pressed
        } else if self.hovered {
            ButtonState::Hover
        } else if self.focused {
            ButtonState::Focused
        } else {
            ButtonState::Default
        }
    }
}

/// Position of a control in its menu's keyboard focus order (top to bottom, then left to right);
/// stands in for `TabIndex` under the R1 fallback.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct FocusOrder(pub u32);

/// The menu a focus stop belongs to; stands in for `TabGroup` under the R1 fallback.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct FocusScope(pub UiScreen);

/// A keyboard focus stop: what Enter or Space does while it has focus, and the Settings row it
/// controls, if any (Left/Right step it when that row is a stepper).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Focusable {
    pub action: UiAction,
    pub setting: Option<SettingRow>,
}

impl Focusable {
    pub fn action(action: UiAction) -> Self {
        Self {
            action,
            setting: None,
        }
    }
}

/// An outline that draws nothing; focus stops keep one so showing the ring never moves tables.
pub const HIDDEN_OUTLINE: Outline = Outline::new(Val::ZERO, Val::ZERO, Color::NONE);

/// Keyboard focus; replaces `bevy_input_focus` under the R1 fallback.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UiFocus {
    pub focused: Option<Entity>,
    /// The focus ring shows only after keyboard navigation (`InputFocusVisible`).
    pub visible: bool,
    /// The screen focus was last placed on; a change moves focus to that screen's first stop.
    pub screen: Option<UiScreen>,
}

impl UiFocus {
    /// Whether `entity` shows as focused: it has focus and the ring is visible.
    pub fn shows_on(&self, entity: Entity) -> bool {
        self.visible && self.focused == Some(entity)
    }
}

/// What says whether a node shows: its display, its own visibility, and its parent's.
pub type LayoutQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static Node,
        Option<&'static Visibility>,
        Option<&'static ChildOf>,
    ),
>;

/// Whether a focus stop shows: nothing between it and its menu's root has `Display::None` or is
/// hidden. The root itself is not checked, since it only shows from the frame its screen opens.
/// Stops that do not show (the Touch zones row without touch UI, the Bat shape row with a wood
/// bat, whose place is kept) are left out of the focus order.
pub fn stop_displayed(entity: Entity, layout: &LayoutQuery) -> bool {
    let mut current = entity;
    while let Ok((node, visibility, Some(parent))) = layout.get(current) {
        if node.display == Display::None || visibility == Some(&Visibility::Hidden) {
            return false;
        }
        current = parent.parent();
    }
    true
}

/// Value text of a stepper or toggle, updated by the Settings panel.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingValue(pub SettingRow);

type HitTarget<'a> = (
    Entity,
    &'a UiButton,
    Has<Focusable>,
    &'a ComputedNode,
    &'a ComputedStackIndex,
    &'a UiGlobalTransform,
    &'a InheritedVisibility,
    &'a mut WidgetState,
);

/// Whether a physical-pixel `point` lies on a visible, laid-out node.
pub(crate) fn is_hit(
    computed: &ComputedNode,
    transform: &UiGlobalTransform,
    visibility: &InheritedVisibility,
    cursor: Option<Vec2>,
) -> bool {
    visibility.get()
        && computed.size().min_element() > 0.0
        && cursor.is_some_and(|point| computed.contains_point(*transform, point))
}

/// Updates hover, pressed, and focused state from the cursor, touches and [`UiFocus`], and fires
/// the topmost enabled button under a fresh left press or a touch that starts this frame. A
/// touch shows the button pressed while the finger that started on it stays inside, and never
/// hovers it. A clicked or tapped focus stop takes focus, without showing the ring.
pub fn update_buttons(
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Option<Res<Touches>>,
    mut focus: ResMut<UiFocus>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut buttons: Query<HitTarget>,
    mut actions: MessageWriter<UiActionRequested>,
) {
    let window = windows.iter().next();
    let cursor = window.and_then(Window::physical_cursor_position);
    // Touches are logical pixels; the hit test is physical, as for the cursor.
    let scale = window.map_or(1.0, Window::scale_factor);
    let touches = touches.as_deref();
    // The pressed button drawn on top (highest stack index) fires, whatever the query order.
    let mut topmost: Option<(u32, Entity, UiAction, bool)> = None;
    for (entity, button, focusable, computed, stack, transform, visibility, mut state) in
        &mut buttons
    {
        let hit = |point: Vec2| is_hit(computed, transform, visibility, Some(point * scale));
        let hovered = is_hit(computed, transform, visibility, cursor);
        let touch_held = touches.is_some_and(|touches| {
            touches
                .iter()
                .any(|touch| hit(touch.start_position()) && hit(touch.position()))
        });
        let touch_started = touches.is_some_and(|touches| {
            touches
                .iter_just_pressed()
                .any(|touch| hit(touch.start_position()))
        });
        let next = WidgetState {
            hovered,
            pressed: (hovered && mouse.pressed(MouseButton::Left)) || touch_held,
            focused: focus.shows_on(entity),
            disabled: state.disabled,
        };
        state.set_if_neq(next);
        let pressed_now = (hovered && mouse.just_pressed(MouseButton::Left)) || touch_started;
        if pressed_now && !next.disabled && topmost.is_none_or(|(top, ..)| stack.0 > top) {
            topmost = Some((stack.0, entity, button.action, focusable));
        }
    }
    if let Some((_, entity, action, focusable)) = topmost {
        if focusable && focus.focused != Some(entity) {
            focus.focused = Some(entity);
        }
        actions.write(UiActionRequested(action));
    }
}

/// Smallest touch target while touch UI shows, in logical pixels (contracts/touch-ui.md).
pub const TOUCH_TARGET_PX: f32 = 44.0;
/// Least space between buttons in the same row or column while touch UI shows, in logical pixels.
pub const TOUCH_GAP_PX: f32 = 8.0;

/// A button's minimum width and height: 44 logical pixels with touch UI, as node pixels
/// (`Val::Px` is multiplied by `UiScale`), and no minimum without it.
pub fn touch_min_size(touch_ui: bool, ui_scale: f32) -> Val {
    if touch_ui {
        Val::Px(TOUCH_TARGET_PX / ui_scale)
    } else {
        Val::Auto
    }
}

/// The gap, in node pixels, of a panel holding buttons: the theme's `theme_gap`, raised to 8
/// logical pixels with touch UI.
pub fn touch_gap(touch_ui: bool, ui_scale: f32, theme_gap: f32) -> f32 {
    if touch_ui {
        theme_gap.max(TOUCH_GAP_PX / ui_scale)
    } else {
        theme_gap
    }
}

type ButtonParents<'w, 's> =
    Query<'w, 's, (&'static SpacingRole, &'static mut Node), Without<UiButton>>;

/// Applies the touch minimum to every [`UiButton`] and the touch gap to the panels holding them
/// while touch UI shows, and puts both back without it; recomputed when `UiScale` changes. Runs
/// after `restyle`, which writes the theme's gaps.
pub fn apply_touch_target_size(
    mode: Option<Res<InputMode>>,
    ui_scale: Option<Res<UiScale>>,
    active: Res<ActiveTheme>,
    mut buttons: Query<(&mut Node, Option<&ChildOf>), With<UiButton>>,
    mut parents: ButtonParents,
) {
    let touch_ui = mode.is_some_and(|mode| mode.touch_controls());
    let scale = ui_scale.map_or(1.0, |scale| scale.0);
    if scale <= 0.0 {
        return;
    }
    let min = touch_min_size(touch_ui, scale);
    let theme = active.tokens();
    for (mut node, parent) in &mut buttons {
        if node.min_width != min || node.min_height != min {
            node.min_width = min;
            node.min_height = min;
        }
        let Some((role, mut parent)) = parent.and_then(|parent| parents.get_mut(parent.0).ok())
        else {
            continue;
        };
        let Some(gap) = role.gap else {
            continue;
        };
        let gap = Val::Px(touch_gap(touch_ui, scale, gap.of(theme)));
        if parent.row_gap != gap || parent.column_gap != gap {
            parent.row_gap = gap;
            parent.column_gap = gap;
        }
    }
}

/// Draws the theme's `focus_ring` outline on the focused stop while [`UiFocus::visible`] is set,
/// and no outline anywhere else.
pub fn update_focus_ring(
    focus: Res<UiFocus>,
    active: Res<ActiveTheme>,
    mut rings: Query<(Entity, &mut Outline), With<Focusable>>,
) {
    let theme = active.tokens();
    for (entity, mut outline) in &mut rings {
        let next = if focus.shows_on(entity) {
            let width = Val::Px(theme.edges.focus_ring_width);
            Outline::new(width, width, theme.palette.focus_ring)
        } else {
            HIDDEN_OUTLINE
        };
        outline.set_if_neq(next);
    }
}

fn button_bundle(kind: ButtonKind, action: UiAction) -> impl Bundle {
    (
        UiButton { action },
        ButtonRole { kind },
        WidgetState::default(),
        Node {
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor::default(),
        BorderColor::default(),
    )
}

fn spawn_button<'a>(
    parent: &'a mut ChildSpawnerCommands,
    kind: ButtonKind,
    label: impl Into<String>,
    action: UiAction,
) -> EntityCommands<'a> {
    let mut button = parent.spawn(button_bundle(kind, action));
    button.with_child((
        Text::new(label),
        ButtonLabel {
            size: TypeSize::Body,
        },
    ));
    button
}

/// A themed container. Pass [`SurfaceRole::Clear`] for layout-only groups.
pub fn panel<'a>(
    parent: &'a mut ChildSpawnerCommands,
    role: SurfaceRole,
    spacing: SpacingRole,
    node: Node,
) -> EntityCommands<'a> {
    parent.spawn((
        role,
        spacing,
        node,
        BackgroundColor::default(),
        BorderColor::default(),
    ))
}

/// Themed text.
pub fn text<'a>(
    parent: &'a mut ChildSpawnerCommands,
    value: impl Into<String>,
    role: TextRole,
) -> EntityCommands<'a> {
    parent.spawn((Text::new(value), role))
}

pub fn primary_button<'a>(
    parent: &'a mut ChildSpawnerCommands,
    label: impl Into<String>,
    action: UiAction,
) -> EntityCommands<'a> {
    let mut button = spawn_button(parent, ButtonKind::Primary, label, action);
    button.insert((Focusable::action(action), HIDDEN_OUTLINE));
    button
}

pub fn secondary_button<'a>(
    parent: &'a mut ChildSpawnerCommands,
    label: impl Into<String>,
    action: UiAction,
) -> EntityCommands<'a> {
    let mut button = spawn_button(parent, ButtonKind::Secondary, label, action);
    button.insert((Focusable::action(action), HIDDEN_OUTLINE));
    button
}

/// Stepper arrows. They render in the body face, which is the ASCII-only built-in font in every
/// theme, so they stay `<` and `>` (only the Arcade pixel face has `◀` and `▶`).
const STEP_PREVIOUS_GLYPH: &str = "<";
const STEP_NEXT_GLYPH: &str = ">";

/// `< value >`: two control buttons around a value label. The whole stepper is one focus stop:
/// Left/Right step it, and Enter or Space step it forward. `min_width_px` holds the longest value,
/// so the arrows stay put as it changes.
pub fn stepper<'a>(
    parent: &'a mut ChildSpawnerCommands,
    row: SettingRow,
    value: impl Into<String>,
    min_width_px: f32,
) -> EntityCommands<'a> {
    let value = value.into();
    let mut container = panel(
        parent,
        SurfaceRole::Clear,
        SpacingRole::gap(SpaceSize::Sm),
        Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            ..default()
        },
    );
    container.insert((
        Focusable {
            action: UiAction::StepSetting(row, Step::Next),
            setting: Some(row),
        },
        HIDDEN_OUTLINE,
    ));
    container.with_children(|controls| {
        spawn_button(
            controls,
            ButtonKind::Control,
            STEP_PREVIOUS_GLYPH,
            UiAction::StepSetting(row, Step::Previous),
        );
        controls.spawn((
            Text::new(value),
            // Text that may not wrap is laid out at its own width, so it would not be centered.
            TextLayout::new(Justify::Center, LineBreak::WordBoundary),
            Node {
                min_width: Val::Px(min_width_px),
                // Fills a stretched stepper so the arrows sit at its edges.
                flex_grow: 1.0,
                ..default()
            },
            TextRole::body(TextTone::Primary),
            SettingValue(row),
        ));
        spawn_button(
            controls,
            ButtonKind::Control,
            STEP_NEXT_GLYPH,
            UiAction::StepSetting(row, Step::Next),
        );
    });
    container
}

/// A control button whose label is the current value; activating it flips the setting.
pub fn toggle<'a>(
    parent: &'a mut ChildSpawnerCommands,
    row: SettingRow,
    value: impl Into<String>,
) -> EntityCommands<'a> {
    let action = UiAction::ToggleSetting(row);
    let mut button = parent.spawn((
        button_bundle(ButtonKind::Control, action),
        Focusable {
            action,
            setting: Some(row),
        },
        HIDDEN_OUTLINE,
    ));
    button.with_child((
        Text::new(value),
        TextLayout::no_wrap(),
        ButtonLabel {
            size: TypeSize::Body,
        },
        SettingValue(row),
    ));
    button
}

/// One table cell: its text, color role, typeface, share of the row width, and any marker the
/// caller needs to update it later.
pub struct TableCell<B: Bundle> {
    pub text: String,
    pub tone: TextTone,
    pub face: FaceRole,
    pub width_percent: f32,
    pub marker: B,
}

/// A table row of fixed-width text cells, on a raised surface when `striped`, so columns line up
/// from row to row.
pub fn table_row<'a, B: Bundle>(
    parent: &'a mut ChildSpawnerCommands,
    cells: impl IntoIterator<Item = TableCell<B>>,
    striped: bool,
) -> EntityCommands<'a> {
    let role = if striped {
        SurfaceRole::Raised
    } else {
        SurfaceRole::Clear
    };
    let mut row = panel(
        parent,
        role,
        SpacingRole::padded(SpaceSize::Xs, SpaceSize::Xs),
        Node {
            flex_direction: FlexDirection::Row,
            width: Val::Percent(zones::FULL),
            ..default()
        },
    );
    row.with_children(|row| {
        for cell in cells {
            row.spawn(Node {
                width: Val::Percent(cell.width_percent),
                ..default()
            })
            .with_child((
                Text::new(cell.text),
                TextRole::new(TypeSize::Body, cell.tone, cell.face),
                cell.marker,
            ));
        }
    });
    row
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use super::{
        Focusable, HIDDEN_OUTLINE, SettingValue, UiButton, UiFocus, WidgetState, primary_button,
        secondary_button, stepper, toggle, update_focus_ring,
    };
    use crate::platform::persistence::ThemeId;
    use crate::presentation::theme::{ActiveTheme, ButtonKind, ButtonState};
    use crate::presentation::ui::input_map::UiAction;
    use crate::presentation::ui::roles::ButtonRole;
    use crate::presentation::ui::settings::{SettingRow, Step};

    #[test]
    fn state_priority_is_disabled_pressed_hover_focus() {
        let all = WidgetState {
            hovered: true,
            pressed: true,
            focused: true,
            disabled: true,
        };
        assert_eq!(all.button_state(), ButtonState::Disabled);
        let enabled = WidgetState {
            disabled: false,
            ..all
        };
        assert_eq!(enabled.button_state(), ButtonState::Pressed);
        let released = WidgetState {
            pressed: false,
            ..enabled
        };
        assert_eq!(released.button_state(), ButtonState::Hover);
        let focused = WidgetState {
            hovered: false,
            ..released
        };
        assert_eq!(focused.button_state(), ButtonState::Focused);
        assert_eq!(WidgetState::default().button_state(), ButtonState::Default);
    }

    #[test]
    fn builders_emit_actions_with_themed_roles() {
        let mut world = World::new();
        world
            .commands()
            .spawn(Node::default())
            .with_children(|parent| {
                primary_button(parent, "Start", UiAction::Start);
                secondary_button(parent, "Title", UiAction::Title);
                stepper(parent, SettingRow::Theme, "Ballpark Scoreboard", 210.0);
                toggle(parent, SettingRow::CameraShake, "On");
            });
        world.flush();

        let mut buttons = world.query::<(&UiButton, &ButtonRole)>();
        let mut found: Vec<_> = buttons
            .iter(&world)
            .map(|(button, role)| (button.action, role.kind))
            .collect();
        found.sort_by_key(|(action, _)| format!("{action:?}"));
        assert!(found.contains(&(UiAction::Start, ButtonKind::Primary)));
        assert!(found.contains(&(UiAction::Title, ButtonKind::Secondary)));
        assert!(found.contains(&(
            UiAction::StepSetting(SettingRow::Theme, Step::Previous),
            ButtonKind::Control
        )));
        assert!(found.contains(&(
            UiAction::StepSetting(SettingRow::Theme, Step::Next),
            ButtonKind::Control
        )));
        assert!(found.contains(&(
            UiAction::ToggleSetting(SettingRow::CameraShake),
            ButtonKind::Control
        )));
        let mut values = world.query::<&SettingValue>();
        assert_eq!(values.iter(&world).count(), 2);
    }

    #[test]
    fn focus_ring_shows_only_on_the_focused_stop_while_visible() {
        let mut app = App::new();
        app.insert_resource(ActiveTheme(ThemeId::Arcade))
            .init_resource::<UiFocus>()
            .add_systems(Update, update_focus_ring);
        let world = app.world_mut();
        let mut stops = Vec::new();
        world
            .commands()
            .spawn(Node::default())
            .with_children(|parent| {
                stops.push(primary_button(parent, "Start", UiAction::Start).id());
                stops.push(stepper(parent, SettingRow::Volume, "50%", 210.0).id());
                stops.push(toggle(parent, SettingRow::TimingMeter, "On").id());
            });
        world.flush();
        let outline = |app: &App, entity| *app.world().get::<Outline>(entity).unwrap();

        let focused = stops[1];
        app.insert_resource(UiFocus {
            focused: Some(focused),
            visible: false,
            screen: None,
        });
        app.update();
        for stop in &stops {
            assert_eq!(
                outline(&app, *stop),
                HIDDEN_OUTLINE,
                "hidden before a key press"
            );
        }

        app.world_mut().resource_mut::<UiFocus>().visible = true;
        app.update();
        let theme = ActiveTheme(ThemeId::Arcade).tokens();
        let ring = outline(&app, focused);
        assert_eq!(ring.color, theme.palette.focus_ring);
        assert_eq!(ring.width, Val::Px(theme.edges.focus_ring_width));
        for stop in [stops[0], stops[2]] {
            assert_eq!(outline(&app, stop), HIDDEN_OUTLINE);
        }
        // The stepper's arrows are not separate stops.
        let world = app.world_mut();
        assert_eq!(world.query::<&Focusable>().iter(world).count(), 3);
    }

    // --- Spec 006 US1: button presses by touch (T012) ---------------------------------------

    use bevy::window::{PrimaryWindow, WindowResolution};

    use super::update_buttons;
    use crate::presentation::touch::test_input;
    use crate::presentation::ui::input_map::UiActionRequested;
    use bevy::ui::ComputedStackIndex;

    /// Physical pixels per logical pixel in these tests, so a missing scale shows up.
    const SCALE: f32 = 2.0;
    /// A button 100x50 physical pixels centred at (200, 100) physical: logical (75..125, 37.5..62.5).
    const CENTRE: Vec2 = Vec2::new(200.0, 100.0);
    const INSIDE: Vec2 = Vec2::new(100.0, 50.0);
    const OUTSIDE: Vec2 = Vec2::new(200.0, 100.0);

    #[derive(Resource, Default)]
    struct Fired(Vec<UiAction>);

    fn record(mut actions: MessageReader<UiActionRequested>, mut fired: ResMut<Fired>) {
        fired.0.extend(actions.read().map(|action| action.0));
    }

    fn button_app() -> App {
        let mut app = App::new();
        app.init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<UiFocus>()
            .init_resource::<Fired>()
            .add_message::<UiActionRequested>()
            .add_systems(Update, (update_buttons, record).chain());
        test_input::add_touch_input(&mut app);
        app.world_mut().spawn((
            Window {
                resolution: WindowResolution::new(1600, 900).with_scale_factor_override(SCALE),
                ..default()
            },
            PrimaryWindow,
        ));
        app
    }

    fn spawn_button(app: &mut App, action: UiAction, state: WidgetState, shown: bool) -> Entity {
        app.world_mut()
            .spawn((
                UiButton { action },
                state,
                ComputedNode {
                    size: Vec2::new(100.0, 50.0),
                    ..default()
                },
                UiGlobalTransform::from_translation(CENTRE),
                if shown {
                    InheritedVisibility::VISIBLE
                } else {
                    InheritedVisibility::HIDDEN
                },
            ))
            .id()
    }

    fn fired(app: &App) -> Vec<UiAction> {
        app.world().resource::<Fired>().0.clone()
    }

    fn state(app: &App, button: Entity) -> WidgetState {
        *app.world().get::<WidgetState>(button).unwrap()
    }

    #[test]
    fn a_touch_starting_inside_a_button_fires_it_once() {
        let mut app = button_app();
        spawn_button(&mut app, UiAction::Start, WidgetState::default(), true);
        test_input::start(&mut app, 1, OUTSIDE);
        app.update();
        assert!(
            fired(&app).is_empty(),
            "logical position is scaled to physical"
        );
        test_input::end(&mut app, 1, OUTSIDE);
        app.update();

        test_input::start(&mut app, 2, INSIDE);
        app.update();
        assert_eq!(fired(&app), [UiAction::Start]);
        app.update();
        test_input::end(&mut app, 2, INSIDE);
        app.update();
        assert_eq!(
            fired(&app),
            [UiAction::Start],
            "holding or lifting never fires again"
        );
    }

    #[test]
    fn only_one_enabled_visible_button_fires_under_a_touch() {
        let mut app = button_app();
        spawn_button(
            &mut app,
            UiAction::Title,
            WidgetState {
                disabled: true,
                ..default()
            },
            true,
        );
        spawn_button(&mut app, UiAction::Restart, WidgetState::default(), false);
        spawn_button(&mut app, UiAction::Start, WidgetState::default(), true);
        spawn_button(&mut app, UiAction::Resume, WidgetState::default(), true);
        test_input::start(&mut app, 1, INSIDE);
        test_input::start(&mut app, 2, INSIDE + Vec2::X);
        app.update();
        let fired = fired(&app);
        assert_eq!(fired.len(), 1, "{fired:?}");
        assert!(matches!(fired[0], UiAction::Start | UiAction::Resume));
    }

    #[test]
    fn the_button_drawn_on_top_fires_whatever_order_they_were_made_in() {
        for top_first in [true, false] {
            let mut app = button_app();
            let mut buttons = [(UiAction::Start, 7), (UiAction::Resume, 3)];
            if !top_first {
                buttons.reverse();
            }
            for (action, stack) in buttons {
                let button = spawn_button(&mut app, action, WidgetState::default(), true);
                app.world_mut()
                    .entity_mut(button)
                    .insert(ComputedStackIndex(stack));
            }
            test_input::start(&mut app, 1, INSIDE);
            app.update();
            assert_eq!(
                fired(&app),
                [UiAction::Start],
                "top made first: {top_first}"
            );
        }
    }

    #[test]
    fn a_disabled_or_hidden_button_never_fires_by_touch() {
        let mut app = button_app();
        spawn_button(
            &mut app,
            UiAction::Start,
            WidgetState {
                disabled: true,
                ..default()
            },
            true,
        );
        spawn_button(&mut app, UiAction::Resume, WidgetState::default(), false);
        test_input::start(&mut app, 1, INSIDE);
        app.update();
        assert!(fired(&app).is_empty());
    }

    #[test]
    fn a_touch_shows_pressed_while_it_stays_inside_and_never_hovers() {
        let mut app = button_app();
        let button = spawn_button(&mut app, UiAction::Start, WidgetState::default(), true);
        test_input::start(&mut app, 1, INSIDE);
        app.update();
        assert!(state(&app, button).pressed);
        assert!(!state(&app, button).hovered, "a touch never hovers");

        test_input::move_to(&mut app, 1, INSIDE + Vec2::new(10.0, 5.0));
        app.update();
        assert!(state(&app, button).pressed, "still inside");
        test_input::move_to(&mut app, 1, OUTSIDE);
        app.update();
        assert!(!state(&app, button).pressed, "slid out");
        test_input::move_to(&mut app, 1, INSIDE);
        app.update();
        assert!(state(&app, button).pressed, "back inside");
        test_input::end(&mut app, 1, INSIDE);
        app.update();
        assert_eq!(state(&app, button), WidgetState::default());

        // A touch that starts elsewhere and slides in neither presses nor fires.
        test_input::start(&mut app, 2, OUTSIDE);
        app.update();
        test_input::move_to(&mut app, 2, INSIDE);
        app.update();
        assert!(!state(&app, button).pressed);
        assert_eq!(fired(&app), [UiAction::Start]);
    }

    // --- Spec 006 US4: PC guards (T023) -----------------------------------------------------

    #[test]
    fn without_touch_ui_no_button_carries_a_touch_minimum_size() {
        use crate::platform::persistence::{PlayerSettings, UiSize};
        use crate::presentation::ui::test_support::desktop_ui_app;

        let mut app = desktop_ui_app(1280, 720);
        for size in [UiSize::Medium, UiSize::Small, UiSize::Large] {
            app.world_mut().resource_mut::<PlayerSettings>().ui_size = size;
            app.update();
            app.update();
            let world = app.world_mut();
            let nodes: Vec<(UiButton, Node)> = world
                .query::<(&UiButton, &Node)>()
                .iter(world)
                .map(|(button, node)| (*button, node.clone()))
                .collect();
            assert!(nodes.len() > 10, "every screen's buttons exist");
            for (button, node) in nodes {
                assert_eq!(node.min_width, Val::Auto, "{size:?} {:?}", button.action);
                assert_eq!(node.min_height, Val::Auto, "{size:?} {:?}", button.action);
            }
        }
    }

    // --- Spec 006 US3: minimum touch size (T032) --------------------------------------------

    use super::{TOUCH_GAP_PX, TOUCH_TARGET_PX, touch_gap, touch_min_size};

    #[test]
    fn the_touch_minimum_is_44_logical_pixels_at_every_scale_and_only_with_touch_ui() {
        assert_eq!(TOUCH_TARGET_PX, 44.0);
        assert_eq!(TOUCH_GAP_PX, 8.0);
        for scale in [0.6375, 0.75, 0.85, 1.0, 1.2, 1.8, 2.4] {
            let Val::Px(node) = touch_min_size(true, scale) else {
                panic!("a pixel minimum at {scale}");
            };
            assert!((node * scale - 44.0).abs() < 1e-4, "{scale}");
            assert_eq!(touch_min_size(false, scale), Val::Auto, "{scale}");
            // Theme gaps below 8 logical pixels grow to it; larger ones stay.
            assert!(
                (touch_gap(true, scale, 1.0) * scale - 8.0).abs() < 1e-4,
                "{scale}"
            );
            assert_eq!(touch_gap(true, scale, 40.0), 40.0, "{scale}");
            assert_eq!(touch_gap(false, scale, 1.0), 1.0, "{scale}");
        }
    }

    /// Every button's node, and the gap of the panel holding it, as logical pixels.
    fn button_sizes(app: &mut App) -> Vec<(UiAction, Val, Val, f32)> {
        let scale = app.world().resource::<UiScale>().0;
        let world = app.world_mut();
        let buttons: Vec<(UiAction, Node, Entity)> = world
            .query::<(&UiButton, &Node, &ChildOf)>()
            .iter(world)
            .map(|(button, node, parent)| (button.action, node.clone(), parent.parent()))
            .collect();
        buttons
            .into_iter()
            .map(|(action, node, parent)| {
                let gap = match world.get::<Node>(parent).map(|node| node.column_gap) {
                    Some(Val::Px(gap)) => gap * scale,
                    _ => f32::INFINITY,
                };
                (action, node.min_width, node.min_height, gap)
            })
            .collect()
    }

    #[test]
    fn with_touch_ui_every_button_is_at_least_44_logical_pixels_and_8_apart() {
        use crate::platform::persistence::{PlayerSettings, UiSize};
        use crate::presentation::ui::test_support::touch_ui_app;

        for (width, height) in [(740, 360), (844, 390), (1024, 768)] {
            let mut app = touch_ui_app(width, height);
            for size in [UiSize::Medium, UiSize::Small, UiSize::Large] {
                app.world_mut().resource_mut::<PlayerSettings>().ui_size = size;
                app.update();
                app.update();
                let scale = app.world().resource::<UiScale>().0;
                let sizes = button_sizes(&mut app);
                assert!(sizes.len() > 10, "every screen's buttons exist");
                assert!(
                    sizes.iter().any(|(action, ..)| *action == UiAction::Pause),
                    "the pause control is a button too"
                );
                for (action, min_width, min_height, gap) in sizes {
                    let at = format!("{width}x{height} {size:?} {action:?}");
                    let Val::Px(min_width) = min_width else {
                        panic!("{at}: no minimum width");
                    };
                    let Val::Px(min_height) = min_height else {
                        panic!("{at}: no minimum height");
                    };
                    assert!((min_width * scale - 44.0).abs() < 1e-3, "{at}");
                    assert!((min_height * scale - 44.0).abs() < 1e-3, "{at}");
                    assert!(gap >= 8.0 - 1e-3, "{at}: {gap} logical pixels apart");
                }
            }
        }
    }
}
