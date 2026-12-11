//! Themed widget builders and the pointer layer behind them.
//!
//! The size gate in research R1 ruled out Bevy's `bevy_ui_widgets` and `ui_picking`, so buttons
//! use the spec 001 hit test, extended with hover and pressed state. A button fires on press, as
//! in spec 001, and the swing guard in `presentation/input.rs` keeps that click from becoming a
//! swing. Every builder emits [`UiAction`] messages; screens never see the pointer directly.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::input_map::{UiAction, UiActionRequested};
use super::roles::{
    ButtonLabel, ButtonRole, FaceRole, SpaceSize, SpacingRole, SurfaceRole, TextRole, TextTone,
};
use super::settings::{SettingRow, Step};
use crate::presentation::theme::{ButtonKind, ButtonState, TypeSize, zones};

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

/// Position of a control in its menu's keyboard focus order (top to bottom, then left to right).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct FocusOrder(pub u32);

/// Keyboard focus; replaces `bevy_input_focus` under the R1 fallback.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UiFocus {
    pub focused: Option<Entity>,
    /// The focus ring shows only after keyboard navigation.
    pub visible: bool,
}

/// Value text of a stepper or toggle, updated by the Settings panel.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingValue(pub SettingRow);

type HitTarget<'a> = (
    Entity,
    &'a UiButton,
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
/// topmost enabled button under a fresh left press.
pub fn update_buttons(
    mouse: Res<ButtonInput<MouseButton>>,
    focus: Res<UiFocus>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut buttons: Query<HitTarget>,
    mut actions: MessageWriter<UiActionRequested>,
) {
    let cursor = windows
        .iter()
        .find_map(|window| window.physical_cursor_position());
    let mut fired = false;
    for (entity, button, computed, transform, visibility, mut state) in &mut buttons {
        let hovered = is_hit(computed, transform, visibility, cursor);
        let next = WidgetState {
            hovered,
            pressed: hovered && mouse.pressed(MouseButton::Left),
            focused: focus.focused == Some(entity),
            disabled: state.disabled,
        };
        state.set_if_neq(next);
        if hovered && !next.disabled && !fired && mouse.just_pressed(MouseButton::Left) {
            fired = true;
            actions.write(UiActionRequested(button.action));
        }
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
    spawn_button(parent, ButtonKind::Primary, label, action)
}

pub fn secondary_button<'a>(
    parent: &'a mut ChildSpawnerCommands,
    label: impl Into<String>,
    action: UiAction,
) -> EntityCommands<'a> {
    spawn_button(parent, ButtonKind::Secondary, label, action)
}

/// Stepper arrows. They render in the body face, which is the ASCII-only built-in font in every
/// theme, so they stay `<` and `>` (only the Arcade pixel face has `◀` and `▶`).
const STEP_PREVIOUS_GLYPH: &str = "<";
const STEP_NEXT_GLYPH: &str = ">";

/// `< value >`: two control buttons around a value label.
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
    container.with_children(|controls| {
        spawn_button(
            controls,
            ButtonKind::Control,
            STEP_PREVIOUS_GLYPH,
            UiAction::StepSetting(row, Step::Previous),
        );
        controls.spawn((
            Text::new(value),
            TextLayout::justify(Justify::Center),
            Node {
                min_width: Val::Px(zones::SETTING_VALUE_MIN_WIDTH_PX),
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
    let mut button = parent.spawn(button_bundle(
        ButtonKind::Control,
        UiAction::ToggleSetting(row),
    ));
    button.with_child((
        Text::new(value),
        ButtonLabel {
            size: TypeSize::Body,
        },
        SettingValue(row),
    ));
    button
}

/// One table cell: its text, color role, share of the row width, and any marker the caller
/// needs to update it later.
pub struct TableCell<B: Bundle> {
    pub text: String,
    pub tone: TextTone,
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
                TextRole::new(TypeSize::Body, cell.tone, FaceRole::Numeral),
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
        SettingValue, UiButton, WidgetState, primary_button, secondary_button, stepper, toggle,
    };
    use crate::presentation::theme::{ButtonKind, ButtonState};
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
}
