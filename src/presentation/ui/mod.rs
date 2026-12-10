pub mod hud;
pub mod input_map;
pub mod roles;
pub mod screens;
pub mod settings;
pub mod widgets;

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::app::{GameRulesSet, Initialization, Outcome, PresentationSnapshot};
use crate::game::state::RoundState;
use crate::game::swing::TimingClass;
use crate::platform::persistence::{PlayerSettings, UiSize};
use crate::presentation::theme::{
    ActiveTheme, GameFonts, MAX_VIEWPORT_SCALE, MIN_VIEWPORT_SCALE, REFERENCE_HEIGHT, TypeSize,
    sync_active_theme,
};
use input_map::{UiAction, UiActionRequested, dispatch_ui_actions, map_ui_keys};
use roles::{FaceRole, SpaceSize, SpacingRole, SurfaceRole, TextRole, TextTone, restyle};
use settings::SettingRow;
use widgets::{UiButton, UiFocus, update_buttons};

/// The screen the player sees, derived each frame from `RoundState` and [`SettingsOverlay`]
/// (`contracts/ui-screens.md` state table).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UiScreen {
    Loading,
    LoadFailure,
    Title,
    Settings,
    /// Ready, PitchInFlight, and Result.
    InRound,
    Paused,
    Results,
}

/// Where Back or Escape returns from Settings.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum ReturnTo {
    #[default]
    Title,
    Paused,
}

/// UI-only settings overlay; never a `RoundState`, so a paused round stays frozen beneath it.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SettingsOverlay {
    pub open: bool,
    pub return_to: ReturnTo,
    /// Focused position in the Settings focus order; restored when reopened this session.
    pub focused_row: usize,
}

impl SettingsOverlay {
    /// Opens from Title or Paused; returns whether it opened.
    pub fn open_from(&mut self, screen: UiScreen) -> bool {
        let return_to = match screen {
            UiScreen::Title => ReturnTo::Title,
            UiScreen::Paused => ReturnTo::Paused,
            _ => return false,
        };
        self.open = true;
        self.return_to = return_to;
        true
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    /// The Settings row under keyboard focus, if focus is on a row rather than an action.
    pub fn focused_setting(&self) -> Option<SettingRow> {
        if self.open {
            SettingRow::ALL.get(self.focused_row).copied()
        } else {
            None
        }
    }
}

pub fn ui_screen(state: RoundState, overlay: &SettingsOverlay) -> UiScreen {
    let can_show_settings = matches!(
        (state, overlay.return_to),
        (RoundState::Title, ReturnTo::Title) | (RoundState::Paused, ReturnTo::Paused)
    );
    if overlay.open && can_show_settings {
        return UiScreen::Settings;
    }
    match state {
        RoundState::Loading => UiScreen::Loading,
        RoundState::LoadFailure => UiScreen::LoadFailure,
        RoundState::Title => UiScreen::Title,
        RoundState::Ready | RoundState::PitchInFlight | RoundState::Result => UiScreen::InRound,
        RoundState::Paused => UiScreen::Paused,
        RoundState::Complete => UiScreen::Results,
    }
}

/// Closes Settings if the round left the screen it was opened from (for example, a load retry).
fn close_settings_outside_menus(
    initialization: Res<Initialization>,
    mut overlay: ResMut<SettingsOverlay>,
) {
    if overlay.open && ui_screen(initialization.state(), &overlay) != UiScreen::Settings {
        overlay.close();
    }
}

/// `UiScale` for a logical window height and interface size (research R7).
pub fn ui_scale_for(window_logical_height: f32, size: UiSize) -> f32 {
    let viewport =
        (window_logical_height / REFERENCE_HEIGHT).clamp(MIN_VIEWPORT_SCALE, MAX_VIEWPORT_SCALE);
    viewport * size.factor()
}

fn update_ui_scale(
    windows: Query<&Window, With<PrimaryWindow>>,
    settings: Res<PlayerSettings>,
    mut ui_scale: ResMut<UiScale>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    if window.height() <= 0.0 {
        return;
    }
    let scale = ui_scale_for(window.height(), settings.ui_size);
    if (ui_scale.0 - scale).abs() > f32::EPSILON {
        ui_scale.0 = scale;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
struct StatusText;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
struct SummaryText;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
struct HintText;

type StatusOnly = (With<StatusText>, Without<SummaryText>, Without<HintText>);
type SummaryOnly = (With<SummaryText>, Without<StatusText>, Without<HintText>);
type HintOnly = (With<HintText>, Without<StatusText>, Without<SummaryText>);

/// Spec 001 button row, kept until the US2 screens replace it.
const LEGACY_ACTIONS: [UiAction; 6] = [
    UiAction::Start,
    UiAction::Resume,
    UiAction::Restart,
    UiAction::Title,
    UiAction::Mute,
    UiAction::Retry,
];

fn legacy_label(action: UiAction, muted: bool) -> &'static str {
    match action {
        UiAction::Start => "Start",
        UiAction::Resume => "Resume",
        UiAction::Restart => "Restart",
        UiAction::Title => "Title",
        UiAction::Mute if muted => "Unmute",
        UiAction::Mute => "Mute",
        UiAction::Retry => "Retry",
        _ => "",
    }
}

/// Pointer actions offered per state; in-round states stay button-free so clicks remain swings.
pub fn actions_for_state(state: RoundState) -> &'static [UiAction] {
    match state {
        RoundState::Title => &[UiAction::Start, UiAction::Mute],
        RoundState::Paused => &[
            UiAction::Resume,
            UiAction::Restart,
            UiAction::Title,
            UiAction::Mute,
        ],
        RoundState::Complete => &[
            UiAction::Start,
            UiAction::Restart,
            UiAction::Title,
            UiAction::Mute,
        ],
        RoundState::LoadFailure => &[UiAction::Retry],
        RoundState::Loading
        | RoundState::Ready
        | RoundState::PitchInFlight
        | RoundState::Result => &[],
    }
}

const TIMING_HINT: &str =
    "Space or click to swing. Swing as the ball reaches the plate: early pulls, late slices.";

pub struct GameplayUiPlugin;

impl Plugin for GameplayUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SettingsOverlay>();
        app.init_resource::<ActiveTheme>();
        app.init_resource::<GameFonts>();
        app.init_resource::<UiFocus>();
        app.init_resource::<PlayerSettings>();
        app.add_message::<UiActionRequested>();
        app.add_systems(Startup, spawn_gameplay_ui);
        app.add_systems(
            Update,
            (map_ui_keys, update_buttons, dispatch_ui_actions)
                .chain()
                .before(GameRulesSet),
        );
        app.add_systems(
            Update,
            (
                close_settings_outside_menus,
                sync_active_theme,
                update_ui_scale,
                synchronize_ui_snapshot,
                synchronize_action_buttons,
                restyle,
            )
                .chain()
                .after(GameRulesSet),
        );
    }
}

fn spawn_gameplay_ui(mut commands: Commands) {
    commands
        .spawn((
            SurfaceRole::Clear,
            SpacingRole::padded(SpaceSize::Lg, SpaceSize::Sm),
            Node {
                width: Val::Percent(crate::presentation::theme::zones::FULL),
                height: Val::Percent(crate::presentation::theme::zones::FULL),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::FlexStart,
                align_items: AlignItems::FlexStart,
                ..default()
            },
            BackgroundColor::default(),
            BorderColor::default(),
        ))
        .with_children(|parent| {
            parent.spawn((
                StatusText,
                Text::new("Loading..."),
                TextRole::new(TypeSize::Title, TextTone::Primary, FaceRole::Numeral),
            ));
            parent.spawn((SummaryText, Text::new(""), TextRole::body(TextTone::Muted)));
            parent.spawn((HintText, Text::new(""), TextRole::body(TextTone::Accent)));

            widgets::panel(
                parent,
                SurfaceRole::Clear,
                SpacingRole::gap(SpaceSize::Md),
                Node {
                    flex_direction: FlexDirection::Row,
                    ..default()
                },
            )
            .with_children(|row| {
                for action in LEGACY_ACTIONS {
                    let mut button = if action == UiAction::Mute {
                        widgets::secondary_button(row, legacy_label(action, false), action)
                    } else {
                        widgets::primary_button(row, legacy_label(action, false), action)
                    };
                    button.entry::<Node>().and_modify(|mut node| {
                        node.display = Display::None;
                    });
                }
            });
        });
}

fn synchronize_action_buttons(
    initialization: Res<Initialization>,
    settings: Res<PlayerSettings>,
    mut buttons: Query<(&UiButton, &mut Node, &Children)>,
    mut labels: Query<&mut Text>,
) {
    let visible = actions_for_state(initialization.state());
    for (button, mut node, children) in &mut buttons {
        if !LEGACY_ACTIONS.contains(&button.action) {
            continue;
        }
        let display = if visible.contains(&button.action) {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
        for child in children.iter() {
            if let Ok(mut text) = labels.get_mut(child) {
                let label = legacy_label(button.action, settings.is_muted());
                if text.0 != label {
                    text.0 = label.to_owned();
                }
            }
        }
    }
}

fn synchronize_ui_snapshot(
    initialization: Res<Initialization>,
    snapshot: Res<PresentationSnapshot>,
    mut status_text: Query<&mut Text, StatusOnly>,
    mut summary_text: Query<&mut Text, SummaryOnly>,
    mut hint_text: Query<&mut Text, HintOnly>,
) {
    let state = initialization.state();
    let status = status_line(state, &snapshot);
    let summary = result_summary(&snapshot);
    let hint = timing_hint(state).unwrap_or_default();

    if let Ok(mut text) = status_text.single_mut()
        && text.0 != status
    {
        text.0 = status;
    }
    if let Ok(mut text) = summary_text.single_mut()
        && text.0 != summary
    {
        text.0 = summary;
    }
    if let Ok(mut text) = hint_text.single_mut()
        && text.0 != hint
    {
        text.0 = hint.to_owned();
    }
}

/// Player-facing timing label.
pub fn timing_text(timing: TimingClass) -> &'static str {
    match timing {
        TimingClass::Early => "Early",
        TimingClass::Ideal => "Ideal",
        TimingClass::Late => "Late",
        TimingClass::Foul => "Foul",
        TimingClass::Miss => "Miss",
    }
}

pub fn outcome_text(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::InPlay => "In play",
        Outcome::HomeRun => "Home run",
        Outcome::Foul => "Foul",
        Outcome::Miss => "Miss",
    }
}

fn result_summary(snapshot: &PresentationSnapshot) -> String {
    let (timing, outcome, distance, points) = match snapshot.last_result {
        Some(last) => (
            timing_text(last.timing),
            outcome_text(last.outcome),
            last.distance_feet,
            last.points,
        ),
        None => ("None", "None", 0, 0),
    };
    format!(
        "Last: {timing} | {outcome} | {distance} ft | +{points} points | Longest: {} ft\n\
         Scoring: 1 point per 4 ft (rounded down), +100 per home run\n\
         Controls: Enter Start/Resume/Retry, Esc Pause, R Restart, M Mute, V Reduced motion",
        snapshot.longest_hit_feet
    )
}

fn timing_hint(state: RoundState) -> Option<&'static str> {
    matches!(state, RoundState::Title | RoundState::Ready).then_some(TIMING_HINT)
}

fn status_line(state: RoundState, snapshot: &PresentationSnapshot) -> String {
    match state {
        RoundState::Loading => "Loading assets...".to_owned(),
        RoundState::LoadFailure => "Load failed. Retry to continue.".to_owned(),
        RoundState::Title => match snapshot.local_best_score {
            Some(best) => format!("Home Run Derby - Press Start | Best {best}"),
            None => "Home Run Derby - Press Start".to_owned(),
        },
        RoundState::Ready | RoundState::PitchInFlight | RoundState::Result => format!(
            "Pitch {} of {} | Score {} | HR {}",
            snapshot.pitch_number, snapshot.swing_limit, snapshot.score, snapshot.home_runs
        ),
        RoundState::Paused => "Paused - Resume or Restart".to_owned(),
        RoundState::Complete => {
            let record = match (snapshot.is_new_local_record, snapshot.local_best_score) {
                (true, _) => " | New local best!".to_owned(),
                (false, Some(best)) => format!(" | Best {best}"),
                (false, None) => String::new(),
            };
            format!(
                "Results - Score {} | HR {} | Longest {} ft{record}",
                snapshot.score, snapshot.home_runs, snapshot.longest_hit_feet
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        ReturnTo, SettingsOverlay, UiScreen, actions_for_state, result_summary, status_line,
        timing_hint, ui_scale_for, ui_screen,
    };
    use crate::app::{Outcome, PresentationSnapshot, SwingLogEntry};
    use crate::game::state::RoundState;
    use crate::game::swing::TimingClass;
    use crate::platform::persistence::UiSize;
    use crate::presentation::ui::input_map::UiAction;

    fn entry(timing: TimingClass, outcome: Outcome, distance_feet: u32) -> SwingLogEntry {
        SwingLogEntry {
            pitch_number: 1,
            timing,
            outcome,
            distance_feet,
            points: distance_feet / 4,
            contact_offset: 0,
            swung: true,
        }
    }

    #[test]
    fn screen_follows_the_state_table() {
        let closed = SettingsOverlay::default();
        for (state, screen) in [
            (RoundState::Loading, UiScreen::Loading),
            (RoundState::LoadFailure, UiScreen::LoadFailure),
            (RoundState::Title, UiScreen::Title),
            (RoundState::Ready, UiScreen::InRound),
            (RoundState::PitchInFlight, UiScreen::InRound),
            (RoundState::Result, UiScreen::InRound),
            (RoundState::Paused, UiScreen::Paused),
            (RoundState::Complete, UiScreen::Results),
        ] {
            assert_eq!(ui_screen(state, &closed), screen, "{state:?}");
        }

        let mut overlay = SettingsOverlay::default();
        assert!(overlay.open_from(UiScreen::Title));
        assert_eq!(ui_screen(RoundState::Title, &overlay), UiScreen::Settings);
        assert!(overlay.open_from(UiScreen::Paused));
        assert_eq!(overlay.return_to, ReturnTo::Paused);
        assert_eq!(ui_screen(RoundState::Paused, &overlay), UiScreen::Settings);
        // Settings never shows outside the screen it was opened from.
        for state in [
            RoundState::Ready,
            RoundState::PitchInFlight,
            RoundState::Result,
            RoundState::Complete,
            RoundState::LoadFailure,
            RoundState::Title,
        ] {
            assert_ne!(ui_screen(state, &overlay), UiScreen::Settings, "{state:?}");
        }

        let mut refused = SettingsOverlay::default();
        for screen in [UiScreen::InRound, UiScreen::Results, UiScreen::LoadFailure] {
            assert!(!refused.open_from(screen));
        }
        assert!(!refused.open);
    }

    #[test]
    fn ui_scale_tracks_height_and_size() {
        assert!((ui_scale_for(720.0, UiSize::Medium) - 1.0).abs() < 1e-6);
        assert!((ui_scale_for(1440.0, UiSize::Medium) - 2.0).abs() < 1e-6);
        assert!((ui_scale_for(540.0, UiSize::Medium) - 0.75).abs() < 1e-6);
        assert!(
            (ui_scale_for(300.0, UiSize::Medium) - 0.75).abs() < 1e-6,
            "clamped low"
        );
        assert!(
            (ui_scale_for(4000.0, UiSize::Medium) - 2.0).abs() < 1e-6,
            "clamped high"
        );
        assert!((ui_scale_for(720.0, UiSize::Small) - 0.85).abs() < 1e-6);
        assert!((ui_scale_for(720.0, UiSize::Large) - 1.2).abs() < 1e-6);
        assert!((ui_scale_for(1080.0, UiSize::Large) - 1.8).abs() < 1e-6);
    }

    #[test]
    fn in_round_status_line_includes_scoreboard() {
        let snapshot = PresentationSnapshot {
            pitch_number: 4,
            score: 700,
            home_runs: 1,
            ..PresentationSnapshot::default()
        };
        let line = status_line(RoundState::PitchInFlight, &snapshot);
        assert!(line.contains("Pitch 4 of 10"));
        assert!(line.contains("Score 700"));
    }

    #[test]
    fn result_summary_explains_scoring_and_distinguishes_outcomes() {
        let mut snapshot = PresentationSnapshot {
            pitch_number: 1,
            last_result: Some(entry(TimingClass::Early, Outcome::InPlay, 240)),
            ..PresentationSnapshot::default()
        };
        let in_play = result_summary(&snapshot);
        assert!(in_play.contains("In play"));
        assert!(in_play.contains("1 point per 4 ft"));
        assert!(in_play.contains("+100 per home run"));

        snapshot.last_result = Some(entry(TimingClass::Ideal, Outcome::HomeRun, 420));
        assert!(result_summary(&snapshot).contains("Home run"));
        snapshot.last_result = Some(entry(TimingClass::Foul, Outcome::Foul, 90));
        assert!(result_summary(&snapshot).contains("Foul"));
        snapshot.last_result = Some(entry(TimingClass::Miss, Outcome::Miss, 0));
        assert!(result_summary(&snapshot).contains("Miss"));
    }

    #[test]
    fn timing_hint_shows_only_before_the_pitch() {
        assert!(timing_hint(RoundState::Ready).is_some_and(|hint| hint.contains("Space")));
        assert!(timing_hint(RoundState::PitchInFlight).is_none());
        assert!(timing_hint(RoundState::Complete).is_none());
    }

    #[test]
    fn complete_state_status_includes_results() {
        let snapshot = PresentationSnapshot {
            pitch_number: 10,
            score: 2400,
            home_runs: 3,
            longest_hit_feet: 422,
            ..PresentationSnapshot::default()
        };
        let line = status_line(RoundState::Complete, &snapshot);
        assert!(line.contains("Score 2400"));
        assert!(line.contains("Longest 422"));
    }

    #[test]
    fn local_best_shows_on_title_and_new_best_only_on_completion() {
        let snapshot = PresentationSnapshot {
            pitch_number: 10,
            score: 2400,
            is_new_local_record: true,
            local_best_score: Some(2400),
            ..PresentationSnapshot::default()
        };
        assert!(status_line(RoundState::Complete, &snapshot).contains("New local best!"));
        assert!(status_line(RoundState::Title, &snapshot).contains("Best 2400"));
        assert!(!status_line(RoundState::Result, &snapshot).contains("New local best"));

        let not_new = PresentationSnapshot {
            is_new_local_record: false,
            ..snapshot
        };
        let line = status_line(RoundState::Complete, &not_new);
        assert!(!line.contains("New local best"));
        assert!(line.contains("Best 2400"));
        assert!(!status_line(RoundState::Title, &PresentationSnapshot::default()).contains("Best"));
    }

    #[test]
    fn pointer_actions_cover_title_paused_complete_and_failure() {
        assert!(actions_for_state(RoundState::Title).contains(&UiAction::Start));
        assert!(actions_for_state(RoundState::Paused).contains(&UiAction::Resume));
        assert!(actions_for_state(RoundState::Paused).contains(&UiAction::Restart));
        assert!(actions_for_state(RoundState::Complete).contains(&UiAction::Restart));
        assert!(actions_for_state(RoundState::LoadFailure).contains(&UiAction::Retry));
        for state in [RoundState::Title, RoundState::Paused, RoundState::Complete] {
            assert!(actions_for_state(state).contains(&UiAction::Mute));
        }
        assert!(actions_for_state(RoundState::PitchInFlight).is_empty());
    }
}
