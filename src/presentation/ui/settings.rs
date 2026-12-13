//! The Settings panel: its rows, how each one changes `PlayerSettings`, and a live preview.
//!
//! Every change applies and saves at once (there is no Apply button). The rows and their
//! transitions are shared with the keyboard dispatcher, so a shortcut and a click change the
//! same thing and the panel shows it on the same frame.

use bevy::prelude::*;

use super::UiScreen;
use super::hud::meter_track;
use super::input_map::UiAction;
use super::roles::{FaceRole, SizeRole, SpaceSize, SpacingRole, SurfaceRole, TextRole, TextTone};
use super::screens::{action_row, menu_frame};
use super::widgets::{self, SettingValue};
use crate::platform::persistence::{PlayerSettings, SystemMotionPreference};
use crate::presentation::theme::{TimingKind, TypeSize, zones};

pub const SETTINGS_HEADING: &str = "Settings";
/// Segments in the volume bar, one per 10%.
pub const VOLUME_SEGMENTS: usize = 10;
/// Sample values the preview scoreboard shows.
pub const PREVIEW_PITCH: &str = "Pitch 3 of 10";
pub const PREVIEW_SCORE: &str = "245";
pub const PREVIEW_HOME_RUNS: &str = "1";

/// One row of the Settings panel, in focus order (see `contracts/ui-screens.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SettingRow {
    Theme,
    Volume,
    InterfaceSize,
    ReducedMotion,
    Camera,
    CameraShake,
    TimingMeter,
}

impl SettingRow {
    pub const ALL: [SettingRow; 7] = [
        SettingRow::Theme,
        SettingRow::Volume,
        SettingRow::InterfaceSize,
        SettingRow::ReducedMotion,
        SettingRow::Camera,
        SettingRow::CameraShake,
        SettingRow::TimingMeter,
    ];

    /// Steppers take Left/Right; toggles flip on activate.
    pub fn is_stepper(self) -> bool {
        !matches!(self, SettingRow::CameraShake | SettingRow::TimingMeter)
    }
}

/// Stepper direction: Left / ◀ is `Previous`, Right / ▶ is `Next`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Step {
    Previous,
    Next,
}

impl Step {
    pub fn signum(self) -> i32 {
        match self {
            Step::Previous => -1,
            Step::Next => 1,
        }
    }
}

/// Steps a stepper row; toggles ignore steps.
pub fn apply_step(settings: &mut PlayerSettings, row: SettingRow, step: Step) {
    let direction = step.signum();
    match row {
        SettingRow::Theme => settings.theme = settings.theme.stepped(direction),
        SettingRow::Volume => settings.step_volume(direction),
        SettingRow::InterfaceSize => settings.ui_size = settings.ui_size.stepped(direction),
        SettingRow::ReducedMotion => settings.step_reduced_motion(direction),
        // Two values, so either direction flips it.
        SettingRow::Camera => settings.camera_view = settings.camera_view.next(),
        SettingRow::CameraShake | SettingRow::TimingMeter => {}
    }
}

/// Flips a toggle row; steppers ignore toggles.
pub fn apply_toggle(settings: &mut PlayerSettings, row: SettingRow) {
    match row {
        SettingRow::CameraShake => settings.camera_shake = !settings.camera_shake,
        SettingRow::TimingMeter => settings.timing_meter = !settings.timing_meter,
        SettingRow::Theme
        | SettingRow::Volume
        | SettingRow::InterfaceSize
        | SettingRow::ReducedMotion
        | SettingRow::Camera => {}
    }
}

/// Label shown beside a row's control.
pub fn row_label(row: SettingRow) -> &'static str {
    match row {
        SettingRow::Theme => "Theme",
        SettingRow::Volume => "Volume",
        SettingRow::InterfaceSize => "Interface size",
        SettingRow::ReducedMotion => "Reduced motion",
        SettingRow::Camera => "Camera",
        SettingRow::CameraShake => "Camera shake",
        SettingRow::TimingMeter => "Timing meter",
    }
}

fn on_off(value: bool) -> &'static str {
    if value { "On" } else { "Off" }
}

/// The value a row's control shows for these settings.
pub fn row_value(
    row: SettingRow,
    settings: &PlayerSettings,
    system_reduced_motion: bool,
) -> String {
    match row {
        SettingRow::Theme => settings.theme.display_name().to_owned(),
        SettingRow::Volume => {
            if settings.playback_gain() > 0.0 {
                format!("{}%", settings.volume_percent)
            } else {
                "Muted".to_owned()
            }
        }
        SettingRow::InterfaceSize => settings.ui_size.display_name().to_owned(),
        SettingRow::ReducedMotion => match settings.reduced_motion {
            None => format!("Follow system ({})", on_off(system_reduced_motion)),
            Some(value) => on_off(value).to_owned(),
        },
        SettingRow::Camera => settings.camera_view.display_name().to_owned(),
        SettingRow::CameraShake => {
            if settings.camera_shake && settings.effective_reduced_motion(system_reduced_motion) {
                "Off (reduced motion)".to_owned()
            } else {
                on_off(settings.camera_shake).to_owned()
            }
        }
        SettingRow::TimingMeter => on_off(settings.timing_meter).to_owned(),
    }
}

/// "Label: value", as a screen reader or test would read the row.
pub fn row_text(row: SettingRow, settings: &PlayerSettings, system_reduced_motion: bool) -> String {
    format!(
        "{}: {}",
        row_label(row),
        row_value(row, settings, system_reduced_motion)
    )
}

/// How many volume bar segments are lit: one per 10%, none when muted.
pub fn lit_volume_segments(settings: &PlayerSettings) -> usize {
    if settings.playback_gain() > 0.0 {
        usize::from(settings.volume_percent) / 10
    } else {
        0
    }
}

// ---------------------------------------------------------------------------------------------
// Building

/// One segment of the volume bar; lit segments use the accent surface, unlit ones the flat track.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct VolumeSegment(pub usize);

/// Marks the live preview so tests and later focus code can find it.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingsPreview;

fn column<'a>(
    parent: &'a mut ChildSpawnerCommands,
    gap: SpaceSize,
    align: AlignItems,
) -> EntityCommands<'a> {
    widgets::panel(
        parent,
        SurfaceRole::Clear,
        SpacingRole::gap(gap),
        Node {
            flex_direction: FlexDirection::Column,
            align_items: align,
            ..default()
        },
    )
}

fn volume_bar(parent: &mut ChildSpawnerCommands) {
    widgets::panel(
        parent,
        SurfaceRole::Clear,
        SpacingRole::gap(SpaceSize::Xs),
        Node {
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::Center,
            ..default()
        },
    )
    .with_children(|bar| {
        for index in 0..VOLUME_SEGMENTS {
            bar.spawn((
                VolumeSegment(index),
                SurfaceRole::Track,
                SizeRole {
                    width: Some(SpaceSize::Sm),
                    height: Some(SpaceSize::Md),
                },
                Node::default(),
                BackgroundColor::default(),
                BorderColor::default(),
            ));
        }
    });
}

/// One row's label and control, placed straight into the rows grid so every label shares the
/// first column and every control shares the second: toggles stretch to the stepper width and
/// line up with the arrows above them.
fn setting_row(grid: &mut ChildSpawnerCommands, row: SettingRow) {
    widgets::text(grid, row_label(row), TextRole::body(TextTone::Primary))
        .insert(TextLayout::no_wrap());
    column(grid, SpaceSize::Xs, AlignItems::Stretch).with_children(|control| {
        if row.is_stepper() {
            widgets::stepper(control, row, "");
        } else {
            widgets::toggle(control, row, "");
        }
        if row == SettingRow::Volume {
            volume_bar(control);
        }
    });
}

fn caption(parent: &mut ChildSpawnerCommands, value: &str) {
    widgets::text(
        parent,
        value,
        TextRole::new(TypeSize::Caption, TextTone::Muted, FaceRole::Body),
    );
}

/// A sample scoreboard and a sample meter with an IDEAL marker, drawn with the same roles as the
/// HUD, so the active theme and interface size show before the player returns to the round.
fn preview(parent: &mut ChildSpawnerCommands) {
    widgets::panel(
        parent,
        SurfaceRole::Raised,
        SpacingRole::padded(SpaceSize::Md, SpaceSize::Md),
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Stretch,
            // The preview takes whatever width the rows leave.
            flex_grow: 1.0,
            min_width: Val::ZERO,
            ..default()
        },
    )
    .insert(SettingsPreview)
    .with_children(|preview| {
        caption(preview, "PREVIEW");
        widgets::panel(
            preview,
            SurfaceRole::Surface,
            SpacingRole::padded(SpaceSize::Md, SpaceSize::Xs),
            Node {
                flex_direction: FlexDirection::Column,
                ..default()
            },
        )
        .with_children(|board| {
            widgets::text(
                board,
                PREVIEW_PITCH,
                TextRole::new(TypeSize::Body, TextTone::Primary, FaceRole::Heading),
            );
            widgets::panel(
                board,
                SurfaceRole::Clear,
                SpacingRole::gap(SpaceSize::Lg),
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Baseline,
                    ..default()
                },
            )
            .with_children(|stats| {
                for (label, value) in [("SCORE", PREVIEW_SCORE), ("HR", PREVIEW_HOME_RUNS)] {
                    caption(stats, label);
                    widgets::text(
                        stats,
                        value,
                        TextRole::new(TypeSize::Title, TextTone::Accent, FaceRole::Numeral),
                    );
                }
            });
        });
        widgets::panel(
            preview,
            SurfaceRole::Surface,
            SpacingRole::padded(SpaceSize::Md, SpaceSize::Xs),
            Node {
                flex_direction: FlexDirection::Column,
                ..default()
            },
        )
        .with_children(|meter| {
            meter_track(meter, (), ());
            widgets::panel(
                meter,
                SurfaceRole::Clear,
                SpacingRole::gap(SpaceSize::Sm),
                Node {
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Baseline,
                    ..default()
                },
            )
            .with_children(|labels| {
                caption(labels, "EARLY");
                widgets::text(
                    labels,
                    "Ideal",
                    TextRole::body(TextTone::Timing(TimingKind::Ideal)),
                );
                caption(labels, "LATE");
            });
        });
    });
}

pub fn spawn_settings(mut commands: Commands) {
    menu_frame(
        &mut commands,
        UiScreen::Settings,
        SETTINGS_HEADING,
        TextTone::Primary,
        zones::RESULTS_PANEL_MAX_WIDTH_PX,
        |panel| {
            widgets::panel(
                panel,
                SurfaceRole::Clear,
                SpacingRole::gap(SpaceSize::Lg),
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::FlexStart,
                    width: Val::Percent(zones::FULL),
                    ..default()
                },
            )
            .with_children(|content| {
                widgets::panel(
                    content,
                    SurfaceRole::Clear,
                    SpacingRole::gap(SpaceSize::Md),
                    // Labels | controls. The grid is as wide as its longest label and widest
                    // control, so no label or value wraps.
                    Node {
                        display: Display::Grid,
                        grid_template_columns: vec![GridTrack::flex(1.0), GridTrack::max_content()],
                        align_items: AlignItems::Center,
                        flex_shrink: 0.0,
                        ..default()
                    },
                )
                .with_children(|rows| {
                    for row in SettingRow::ALL {
                        setting_row(rows, row);
                    }
                });
                preview(content);
            });
            action_row(
                panel,
                &[
                    ("Back", UiAction::CloseSettings),
                    ("Restore defaults", UiAction::RestoreDefaults),
                ],
            );
        },
    );
}

// ---------------------------------------------------------------------------------------------
// Updating

/// Shows the current value in every row and lights the volume bar.
pub fn update_settings_panel(
    settings: Res<PlayerSettings>,
    system_motion: Option<Res<SystemMotionPreference>>,
    mut values: Query<(&SettingValue, &mut Text)>,
    mut segments: Query<(&VolumeSegment, &mut SurfaceRole)>,
) {
    let system_reduced_motion = system_motion.is_some_and(|pref| pref.prefers_reduced_motion);
    for (value, mut text) in &mut values {
        let shown = row_value(value.0, &settings, system_reduced_motion);
        if text.0 != shown {
            text.0 = shown;
        }
    }
    let lit = lit_volume_segments(&settings);
    for (segment, mut role) in &mut segments {
        let next = if segment.0 < lit {
            SurfaceRole::Accent
        } else {
            SurfaceRole::Track
        };
        if *role != next {
            *role = next;
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use super::{SettingRow, Step, apply_step, apply_toggle, row_text, row_value};
    use crate::app::{AssetsReady, Initialization, PresentationSnapshot, RuleClock, build_app};
    use crate::game::state::RoundState;
    use crate::game::{PauseRequested, StartRound};
    use crate::platform::persistence::{PlayerSettings, ThemeId, UiSize};
    use crate::presentation::ui::SettingsOverlay;
    use crate::presentation::ui::input_map::{UiAction, UiActionRequested, dispatch_ui_actions};

    #[test]
    fn row_text_reads_label_and_value() {
        let mut settings = PlayerSettings {
            theme: ThemeId::Broadcast,
            volume_percent: 60,
            ..PlayerSettings::default()
        };
        assert_eq!(
            row_text(SettingRow::Theme, &settings, false),
            "Theme: TV Broadcast"
        );
        assert_eq!(
            row_text(SettingRow::Volume, &settings, false),
            "Volume: 60%"
        );
        assert_eq!(
            row_text(SettingRow::InterfaceSize, &settings, false),
            "Interface size: Medium"
        );
        assert_eq!(
            row_text(SettingRow::ReducedMotion, &settings, true),
            "Reduced motion: Follow system (On)"
        );
        assert_eq!(
            row_text(SettingRow::ReducedMotion, &settings, false),
            "Reduced motion: Follow system (Off)"
        );
        assert_eq!(
            row_text(SettingRow::CameraShake, &settings, false),
            "Camera shake: On"
        );
        assert_eq!(
            row_text(SettingRow::TimingMeter, &settings, false),
            "Timing meter: On"
        );

        settings.sound_enabled = false;
        assert_eq!(row_value(SettingRow::Volume, &settings, false), "Muted");
        settings.sound_enabled = true;
        settings.volume_percent = 0;
        assert_eq!(row_value(SettingRow::Volume, &settings, false), "Muted");

        settings.reduced_motion = Some(true);
        assert_eq!(row_value(SettingRow::ReducedMotion, &settings, false), "On");
        assert_eq!(
            row_text(SettingRow::CameraShake, &settings, false),
            "Camera shake: Off (reduced motion)",
            "an overridden shake reads as off, with the reason"
        );
        settings.camera_shake = false;
        assert_eq!(row_value(SettingRow::CameraShake, &settings, false), "Off");
        settings.reduced_motion = Some(false);
        assert_eq!(row_value(SettingRow::ReducedMotion, &settings, true), "Off");
        settings.timing_meter = false;
        assert_eq!(row_value(SettingRow::TimingMeter, &settings, false), "Off");
    }

    #[test]
    fn list_steppers_wrap_around_and_volume_clamps() {
        let mut settings = PlayerSettings {
            theme: ThemeId::Arcade,
            ui_size: UiSize::Large,
            reduced_motion: Some(false),
            volume_percent: 100,
            ..PlayerSettings::default()
        };
        apply_step(&mut settings, SettingRow::Theme, Step::Next);
        apply_step(&mut settings, SettingRow::InterfaceSize, Step::Next);
        apply_step(&mut settings, SettingRow::ReducedMotion, Step::Next);
        apply_step(&mut settings, SettingRow::Volume, Step::Next);
        assert_eq!(settings.theme, ThemeId::Ballpark);
        assert_eq!(settings.ui_size, UiSize::Small);
        assert_eq!(settings.reduced_motion, None);
        assert_eq!(settings.volume_percent, 100, "volume clamps at 100%");

        apply_step(&mut settings, SettingRow::Theme, Step::Previous);
        apply_step(&mut settings, SettingRow::InterfaceSize, Step::Previous);
        apply_step(&mut settings, SettingRow::ReducedMotion, Step::Previous);
        assert_eq!(settings.theme, ThemeId::Arcade);
        assert_eq!(settings.ui_size, UiSize::Large);
        assert_eq!(settings.reduced_motion, Some(false));

        settings.volume_percent = 0;
        apply_step(&mut settings, SettingRow::Volume, Step::Previous);
        assert_eq!(settings.volume_percent, 0, "volume clamps at 0%");
    }

    #[test]
    fn restore_defaults_resets_every_row() {
        let mut settings = PlayerSettings::default();
        for row in SettingRow::ALL {
            apply_step(&mut settings, row, Step::Next);
            apply_toggle(&mut settings, row);
        }
        settings.sound_enabled = false;
        assert_ne!(settings, PlayerSettings::default());
        settings.restore_defaults();
        assert_eq!(settings, PlayerSettings::default());
        for row in SettingRow::ALL {
            assert_eq!(
                row_value(row, &settings, false),
                row_value(row, &PlayerSettings::default(), false)
            );
        }
    }

    fn round_view(app: &App) -> (RoundState, u32, u32, u64) {
        let world = app.world();
        let snapshot = world.resource::<PresentationSnapshot>();
        (
            world.resource::<Initialization>().state(),
            snapshot.pitch_number,
            snapshot.score,
            world.resource::<RuleClock>().step(),
        )
    }

    #[test]
    fn settings_from_paused_leave_the_round_untouched() {
        let mut app = build_app();
        app.init_resource::<PlayerSettings>()
            .init_resource::<SettingsOverlay>()
            .add_message::<UiActionRequested>()
            .add_systems(Update, dispatch_ui_actions.before(crate::app::GameRulesSet));
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();
        for _ in 0..5 {
            app.world_mut().run_schedule(FixedUpdate);
        }
        app.world_mut().write_message(PauseRequested);
        app.update();
        let paused = round_view(&app);
        assert_eq!(paused.0, RoundState::Paused);

        let send = |app: &mut App, action: UiAction| {
            app.world_mut().write_message(UiActionRequested(action));
            app.update();
            for _ in 0..3 {
                app.world_mut().run_schedule(FixedUpdate);
            }
        };
        send(&mut app, UiAction::OpenSettings);
        assert!(app.world().resource::<SettingsOverlay>().open);
        assert_eq!(round_view(&app), paused, "opening settings");
        send(
            &mut app,
            UiAction::StepSetting(SettingRow::Theme, Step::Next),
        );
        send(&mut app, UiAction::ToggleSetting(SettingRow::TimingMeter));
        assert_eq!(round_view(&app), paused, "changing settings");
        send(&mut app, UiAction::CloseSettings);
        assert!(!app.world().resource::<SettingsOverlay>().open);
        assert_eq!(round_view(&app), paused, "closing settings");
    }

    #[test]
    fn steppers_step_and_toggles_flip() {
        let mut settings = PlayerSettings::default();
        apply_step(&mut settings, SettingRow::Theme, Step::Next);
        assert_eq!(settings.theme, ThemeId::Broadcast);
        apply_step(&mut settings, SettingRow::Volume, Step::Previous);
        assert_eq!(settings.volume_percent, 40);
        apply_step(&mut settings, SettingRow::InterfaceSize, Step::Previous);
        assert_eq!(settings.ui_size, UiSize::Small);
        apply_step(&mut settings, SettingRow::ReducedMotion, Step::Next);
        assert_eq!(settings.reduced_motion, Some(true));

        let before = settings;
        apply_step(&mut settings, SettingRow::CameraShake, Step::Next);
        apply_toggle(&mut settings, SettingRow::Theme);
        assert_eq!(
            settings, before,
            "steps and toggles only reach their own rows"
        );

        apply_toggle(&mut settings, SettingRow::CameraShake);
        apply_toggle(&mut settings, SettingRow::TimingMeter);
        assert!(!settings.camera_shake && !settings.timing_meter);
    }

    #[test]
    fn the_camera_row_reads_flips_both_ways_and_sits_before_camera_shake() {
        use crate::platform::persistence::CameraView;

        let mut settings = PlayerSettings::default();
        assert_eq!(
            row_text(SettingRow::Camera, &settings, false),
            "Camera: Plate view"
        );
        assert!(SettingRow::Camera.is_stepper());
        for step in [Step::Next, Step::Previous] {
            settings.camera_view = CameraView::Plate;
            apply_step(&mut settings, SettingRow::Camera, step);
            assert_eq!(settings.camera_view, CameraView::Side, "{step:?}");
            assert_eq!(
                row_text(SettingRow::Camera, &settings, false),
                "Camera: Side view"
            );
            apply_step(&mut settings, SettingRow::Camera, step);
            assert_eq!(settings.camera_view, CameraView::Plate, "{step:?}");
        }
        let before = settings;
        apply_toggle(&mut settings, SettingRow::Camera);
        assert_eq!(
            settings, before,
            "the camera row is a stepper, not a toggle"
        );

        assert_eq!(
            SettingRow::ALL,
            [
                SettingRow::Theme,
                SettingRow::Volume,
                SettingRow::InterfaceSize,
                SettingRow::ReducedMotion,
                SettingRow::Camera,
                SettingRow::CameraShake,
                SettingRow::TimingMeter,
            ]
        );

        settings.camera_view = CameraView::Side;
        settings.restore_defaults();
        assert_eq!(settings.camera_view, CameraView::Plate);
        assert_eq!(
            row_text(SettingRow::Camera, &settings, false),
            "Camera: Plate view"
        );
    }

    #[test]
    fn changing_the_camera_from_paused_settings_leaves_the_round_untouched() {
        use crate::platform::persistence::CameraView;

        let mut app = build_app();
        app.init_resource::<PlayerSettings>()
            .init_resource::<SettingsOverlay>()
            .add_message::<UiActionRequested>()
            .add_systems(Update, dispatch_ui_actions.before(crate::app::GameRulesSet));
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();
        for _ in 0..5 {
            app.world_mut().run_schedule(FixedUpdate);
        }
        app.world_mut().write_message(PauseRequested);
        app.update();
        let paused = round_view(&app);
        assert_eq!(paused.0, RoundState::Paused);

        let send = |app: &mut App, action: UiAction| {
            app.world_mut().write_message(UiActionRequested(action));
            app.update();
            for _ in 0..3 {
                app.world_mut().run_schedule(FixedUpdate);
            }
        };
        send(&mut app, UiAction::OpenSettings);
        for (step, expected) in [
            (Step::Next, CameraView::Side),
            (Step::Previous, CameraView::Plate),
        ] {
            send(&mut app, UiAction::StepSetting(SettingRow::Camera, step));
            assert_eq!(
                app.world().resource::<PlayerSettings>().camera_view,
                expected
            );
            assert_eq!(round_view(&app), paused, "{step:?}");
        }
        send(&mut app, UiAction::CloseSettings);
        assert_eq!(round_view(&app), paused, "closing settings");
    }

    #[test]
    fn only_shake_and_meter_are_toggles() {
        let toggles: Vec<_> = SettingRow::ALL
            .into_iter()
            .filter(|row| !row.is_stepper())
            .collect();
        assert_eq!(toggles, [SettingRow::CameraShake, SettingRow::TimingMeter]);
    }

    #[test]
    fn panel_has_every_row_its_actions_and_a_preview() {
        use super::{
            SETTINGS_HEADING, SettingsPreview, VOLUME_SEGMENTS, VolumeSegment, spawn_settings,
            update_settings_panel,
        };
        use crate::presentation::ui::UiScreen;
        use crate::presentation::ui::roles::SurfaceRole;
        use crate::presentation::ui::screens::MenuScreen;
        use crate::presentation::ui::widgets::{SettingValue, UiButton};

        let mut app = App::new();
        app.insert_resource(PlayerSettings {
            theme: ThemeId::Broadcast,
            volume_percent: 60,
            ..PlayerSettings::default()
        })
        .add_systems(Startup, spawn_settings)
        .add_systems(Update, update_settings_panel);
        app.update();

        let world = app.world_mut();
        let roots: Vec<_> = world
            .query::<&MenuScreen>()
            .iter(world)
            .map(|s| s.0)
            .collect();
        assert_eq!(roots, [UiScreen::Settings]);
        let texts: Vec<String> = world
            .query::<&Text>()
            .iter(world)
            .map(|t| t.0.clone())
            .collect();
        assert!(texts.iter().any(|text| text == SETTINGS_HEADING));
        for row in SettingRow::ALL {
            assert!(
                texts.iter().any(|text| text == super::row_label(row)),
                "{row:?}"
            );
        }

        let mut values: Vec<(SettingRow, String)> = world
            .query::<(&SettingValue, &Text)>()
            .iter(world)
            .map(|(value, text)| (value.0, text.0.clone()))
            .collect();
        values.sort_by_key(|(row, _)| SettingRow::ALL.iter().position(|r| r == row));
        let rows: Vec<_> = values.iter().map(|(row, _)| *row).collect();
        assert_eq!(rows, SettingRow::ALL, "one value per row");
        assert_eq!(values[0].1, "TV Broadcast");
        assert_eq!(values[1].1, "60%");

        let actions: Vec<UiAction> = world
            .query::<&UiButton>()
            .iter(world)
            .map(|b| b.action)
            .collect();
        for action in [UiAction::CloseSettings, UiAction::RestoreDefaults] {
            assert!(actions.contains(&action), "{action:?}");
        }
        for row in SettingRow::ALL {
            let expected = if row.is_stepper() {
                UiAction::StepSetting(row, Step::Next)
            } else {
                UiAction::ToggleSetting(row)
            };
            assert!(actions.contains(&expected), "{row:?}");
        }

        let mut segments: Vec<(usize, SurfaceRole)> = world
            .query::<(&VolumeSegment, &SurfaceRole)>()
            .iter(world)
            .map(|(segment, role)| (segment.0, *role))
            .collect();
        segments.sort_by_key(|(index, _)| *index);
        assert_eq!(segments.len(), VOLUME_SEGMENTS);
        let lit = segments
            .iter()
            .filter(|(_, role)| *role == SurfaceRole::Accent)
            .count();
        assert_eq!(lit, 6, "60% lights six segments");
        assert!(
            segments[..6]
                .iter()
                .all(|(_, role)| *role == SurfaceRole::Accent)
        );

        assert_eq!(world.query::<&SettingsPreview>().iter(world).count(), 1);
        assert!(texts.iter().any(|text| text == super::PREVIEW_PITCH));

        app.world_mut()
            .resource_mut::<PlayerSettings>()
            .sound_enabled = false;
        app.update();
        let world = app.world_mut();
        let muted_lit = world
            .query::<(&VolumeSegment, &SurfaceRole)>()
            .iter(world)
            .filter(|(_, role)| **role == SurfaceRole::Accent)
            .count();
        assert_eq!(muted_lit, 0, "muted lights nothing");
        let volume = world
            .query::<(&SettingValue, &Text)>()
            .iter(world)
            .find(|(value, _)| value.0 == SettingRow::Volume)
            .map(|(_, text)| text.0.clone());
        assert_eq!(volume.as_deref(), Some("Muted"));
    }

    // --- Spec 006 US4: PC guards (T023) -----------------------------------------------------

    use crate::presentation::ui::test_support::{desktop_ui_app, shown_texts};
    use crate::presentation::ui::widgets::{Focusable, UiFocus};

    fn press(app: &mut App, key: KeyCode) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(key);
        app.update();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(key);
        keys.clear();
    }

    fn focused_action(app: &mut App) -> UiAction {
        let world = app.world_mut();
        let focused = world
            .resource::<UiFocus>()
            .focused
            .expect("a stop has focus");
        world
            .get::<Focusable>(focused)
            .expect("the focused stop")
            .action
    }

    #[test]
    fn without_touch_ui_settings_has_spec_005_rows_and_focus_order_only() {
        let mut app = desktop_ui_app(1280, 720);
        app.world_mut()
            .write_message(UiActionRequested(UiAction::OpenSettings));
        app.update();
        app.update();
        assert!(app.world().resource::<SettingsOverlay>().open);

        // Spec 005's Settings focus order, written out so a new stop fails this guard.
        let expected = [
            UiAction::StepSetting(SettingRow::Theme, Step::Next),
            UiAction::StepSetting(SettingRow::Volume, Step::Next),
            UiAction::StepSetting(SettingRow::InterfaceSize, Step::Next),
            UiAction::StepSetting(SettingRow::ReducedMotion, Step::Next),
            UiAction::StepSetting(SettingRow::Camera, Step::Next),
            UiAction::ToggleSetting(SettingRow::CameraShake),
            UiAction::ToggleSetting(SettingRow::TimingMeter),
            UiAction::CloseSettings,
            UiAction::RestoreDefaults,
        ];
        let mut visited = vec![focused_action(&mut app)];
        for _ in 0..expected.len() {
            press(&mut app, KeyCode::Tab);
            visited.push(focused_action(&mut app));
        }
        assert_eq!(visited[..expected.len()], expected, "Tab order");
        assert_eq!(visited[expected.len()], expected[0], "Tab wraps to Theme");

        let texts = shown_texts(&mut app);
        for label in ["Touch zones", "Left loads", "Right loads"] {
            assert!(
                !texts.iter().any(|text| text.contains(label)),
                "{label:?} shows without touch UI"
            );
        }
    }
}
