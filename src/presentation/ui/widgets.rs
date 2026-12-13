//! Themed widget builders and the pointer and focus layer behind them.
//!
//! The size gate in research R1 ruled out Bevy's `bevy_ui_widgets` and `ui_picking`, so buttons
//! use the spec 001 hit test, extended with hover and pressed state. A button fires on press, as
//! in spec 001, and the swing guard in `presentation/input.rs` keeps that click from becoming a
//! swing. Keyboard focus is a hand-written list in place of `bevy_input_focus`: every action and
//! setting carries a [`Focusable`], each menu numbers its stops with [`FocusOrder`], and
//! [`UiFocus`] holds the focused stop. Every builder emits [`UiAction`] messages; screens never see
//! the pointer or keyboard directly.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::UiScreen;
use super::input_map::{UiAction, UiActionRequested};
use super::roles::{
    ButtonLabel, ButtonRole, FaceRole, SpaceSize, SpacingRole, SurfaceRole, TextRole, TextTone,
};
use super::settings::{SettingRow, Step};
use crate::presentation::theme::{ActiveTheme, ButtonKind, ButtonState, TypeSize, zones};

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

/// Value text of a stepper or toggle, updated by the Settings panel.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingValue(pub SettingRow);

type HitTarget<'a> = (
    Entity,
    &'a UiButton,
    Has<Focusable>,
    &'a ComputedNode,
    &'a UiGlobalTransform,
    &'a InheritedVisibility,
    &'a mut WidgetState,
);

fn is_hit(
    computed: &ComputedNode,
    transform: &UiGlobalTransform,
    visibility: &InheritedVisibility,
    cursor: Option<Vec2>,
) -> bool {
    visibility.get()
        && computed.size().min_element() > 0.0
        && cursor.is_some_and(|point| computed.contains_point(*transform, point))
}

/// Updates hover, pressed, and focused state from the cursor and [`UiFocus`], and fires the
/// topmost enabled button under a fresh left press. A clicked focus stop takes focus, without
/// showing the ring.
pub fn update_buttons(
    mouse: Res<ButtonInput<MouseButton>>,
    mut focus: ResMut<UiFocus>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut buttons: Query<HitTarget>,
    mut actions: MessageWriter<UiActionRequested>,
) {
    let cursor = windows
        .iter()
        .find_map(|window| window.physical_cursor_position());
    let mut fired = false;
    for (entity, button, focusable, computed, transform, visibility, mut state) in &mut buttons {
        let hovered = is_hit(computed, transform, visibility, cursor);
        let next = WidgetState {
            hovered,
            pressed: hovered && mouse.pressed(MouseButton::Left),
            focused: focus.shows_on(entity),
            disabled: state.disabled,
        };
        state.set_if_neq(next);
        if hovered && !next.disabled && !fired && mouse.just_pressed(MouseButton::Left) {
            fired = true;
            if focusable && focus.focused != Some(entity) {
                focus.focused = Some(entity);
            }
            actions.write(UiActionRequested(button.action));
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
/// Left/Right step it, and Enter or Space step it forward.
pub fn stepper<'a>(
    parent: &'a mut ChildSpawnerCommands,
    row: SettingRow,
    value: impl Into<String>,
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
            TextLayout::new(Justify::Center, LineBreak::NoWrap),
            Node {
                min_width: Val::Px(zones::SETTING_VALUE_MIN_WIDTH_PX),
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
                stepper(parent, SettingRow::Theme, "Ballpark Scoreboard");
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
                stops.push(stepper(parent, SettingRow::Volume, "50%").id());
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
}
