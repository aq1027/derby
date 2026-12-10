pub mod hud;
pub mod input_map;
pub mod roles;
pub mod screens;
pub mod settings;
pub mod widgets;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::app::{GameRulesSet, Initialization, PresentationSnapshot, RetryLoading};
use crate::game::{PauseRequested, RestartRound, ReturnToTitle, StartRound, state::RoundState};
use crate::platform::persistence::PlayerSettings;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
struct StatusText;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
struct SummaryText;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
struct HintText;

type StatusOnly = (With<StatusText>, Without<SummaryText>, Without<HintText>);
type SummaryOnly = (With<SummaryText>, Without<StatusText>, Without<HintText>);
type HintOnly = (With<HintText>, Without<StatusText>, Without<SummaryText>);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UiAction {
    Start,
    Resume,
    Restart,
    Title,
    Mute,
    Retry,
}

impl UiAction {
    const ALL: [UiAction; 6] = [
        UiAction::Start,
        UiAction::Resume,
        UiAction::Restart,
        UiAction::Title,
        UiAction::Mute,
        UiAction::Retry,
    ];

    fn label(self, sound_enabled: bool) -> &'static str {
        match self {
            UiAction::Start => "Start",
            UiAction::Resume => "Resume",
            UiAction::Restart => "Restart",
            UiAction::Title => "Title",
            UiAction::Mute if sound_enabled => "Mute",
            UiAction::Mute => "Unmute",
            UiAction::Retry => "Retry",
        }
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

/// Keyboard shortcuts: Enter starts/resumes/retries, Escape toggles pause, R restarts.
pub fn action_for_key(state: RoundState, key: KeyCode) -> Option<UiAction> {
    match (key, state) {
        (KeyCode::Enter, RoundState::Title | RoundState::Complete) => Some(UiAction::Start),
        (KeyCode::Enter, RoundState::Paused) => Some(UiAction::Resume),
        (KeyCode::Enter, RoundState::LoadFailure) => Some(UiAction::Retry),
        (KeyCode::KeyR, RoundState::Paused | RoundState::Complete) => Some(UiAction::Restart),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
struct ActionButton(UiAction);

const TIMING_HINT: &str =
    "Space or click to swing. Swing as the ball reaches the plate: early pulls, late slices.";

#[derive(Debug, Clone, Copy, Message)]
struct UiActionRequested(UiAction);

pub struct GameplayUiPlugin;

impl Plugin for GameplayUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_gameplay_ui);
        app.add_message::<UiActionRequested>();
        app.add_systems(
            Update,
            (
                handle_ui_action_keys,
                handle_action_button_clicks,
                dispatch_ui_actions,
            )
                .chain()
                .before(GameRulesSet),
        );
        app.add_systems(
            Update,
            (synchronize_ui_snapshot, synchronize_action_buttons).after(GameRulesSet),
        );
    }
}

fn spawn_gameplay_ui(mut commands: Commands) {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::FlexStart,
                align_items: AlignItems::FlexStart,
                padding: UiRect::all(Val::Px(16.0)),
                row_gap: Val::Px(8.0),
                ..default()
            },
            BackgroundColor(Color::NONE),
        ))
        .with_children(|parent| {
            parent.spawn((
                StatusText,
                Text::new("Loading..."),
                TextFont {
                    font_size: 28.0.into(),
                    ..default()
                },
                TextColor(Color::WHITE),
            ));

            parent.spawn((
                SummaryText,
                Text::new(""),
                TextFont {
                    font_size: 20.0.into(),
                    ..default()
                },
                TextColor(Color::srgb(0.85, 0.91, 1.0)),
            ));

            parent.spawn((
                HintText,
                Text::new(""),
                TextFont {
                    font_size: 18.0.into(),
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.93, 0.6)),
            ));

            parent
                .spawn(Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(12.0),
                    margin: UiRect::top(Val::Px(8.0)),
                    ..default()
                })
                .with_children(|row| {
                    for action in UiAction::ALL {
                        row.spawn((
                            ActionButton(action),
                            Node {
                                padding: UiRect::axes(Val::Px(18.0), Val::Px(10.0)),
                                display: Display::None,
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.12, 0.32, 0.72)),
                        ))
                        .with_child((
                            Text::new(action.label(true)),
                            TextFont {
                                font_size: 22.0.into(),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    }
                });
        });
}

fn handle_ui_action_keys(
    initialization: Res<Initialization>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut action_writer: MessageWriter<UiActionRequested>,
    mut pause_writer: MessageWriter<PauseRequested>,
) {
    let state = initialization.state();
    for key in [KeyCode::Enter, KeyCode::KeyR] {
        if keyboard.just_pressed(key)
            && let Some(action) = action_for_key(state, key)
        {
            action_writer.write(UiActionRequested(action));
        }
    }

    if keyboard.just_pressed(KeyCode::Escape) {
        pause_writer.write(PauseRequested);
    }
}

fn handle_action_button_clicks(
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    buttons: Query<(&ActionButton, &Node, &ComputedNode, &UiGlobalTransform)>,
    mut action_writer: MessageWriter<UiActionRequested>,
) {
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let Some(cursor) = windows
        .iter()
        .find_map(|window| window.physical_cursor_position())
    else {
        return;
    };

    for (button, node, computed, transform) in &buttons {
        if node.display != Display::None && computed.contains_point(*transform, cursor) {
            action_writer.write(UiActionRequested(button.0));
            break;
        }
    }
}

#[derive(SystemParam)]
struct ActionWriters<'w> {
    start: MessageWriter<'w, StartRound>,
    pause: MessageWriter<'w, PauseRequested>,
    restart: MessageWriter<'w, RestartRound>,
    title: MessageWriter<'w, ReturnToTitle>,
    retry: MessageWriter<'w, RetryLoading>,
}

fn dispatch_ui_actions(
    initialization: Res<Initialization>,
    mut settings: ResMut<PlayerSettings>,
    mut actions: MessageReader<UiActionRequested>,
    mut writers: ActionWriters,
) {
    let state = initialization.state();
    for UiActionRequested(action) in actions.read() {
        if !actions_for_state(state).contains(action) {
            continue;
        }
        match action {
            UiAction::Start => {
                writers.start.write(StartRound);
            }
            UiAction::Resume => {
                writers.pause.write(PauseRequested);
            }
            UiAction::Restart => {
                writers.restart.write(RestartRound);
            }
            UiAction::Title => {
                writers.title.write(ReturnToTitle);
            }
            UiAction::Mute => settings.sound_enabled = !settings.sound_enabled,
            UiAction::Retry => {
                writers.retry.write(RetryLoading);
            }
        }
    }
}

fn synchronize_action_buttons(
    initialization: Res<Initialization>,
    settings: Res<PlayerSettings>,
    mut buttons: Query<(&ActionButton, &mut Node, &Children)>,
    mut labels: Query<&mut Text>,
) {
    let visible = actions_for_state(initialization.state());
    for (button, mut node, children) in &mut buttons {
        let display = if visible.contains(&button.0) {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
        for child in children.iter() {
            if let Ok(mut text) = labels.get_mut(child) {
                let label = button.0.label(settings.sound_enabled);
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

    if let Ok(mut text) = status_text.single_mut() {
        *text = Text::new(status);
    }
    if let Ok(mut text) = summary_text.single_mut() {
        *text = Text::new(summary);
    }
    if let Ok(mut text) = hint_text.single_mut() {
        *text = Text::new(timing_hint(state).unwrap_or_default());
    }
}

fn result_summary(snapshot: &PresentationSnapshot) -> String {
    let outcome = match (snapshot.timing_label, snapshot.is_home_run) {
        ("None", _) => "None",
        ("Miss", _) => "Miss",
        ("Foul", _) => "Foul",
        (_, true) => "Home run",
        _ => "In play",
    };
    format!(
        "Last: {} | {} | {} ft | +{} points | Longest: {} ft\n\
         Scoring: 1 point per 4 ft (rounded down), +100 per home run\n\
         Controls: Enter Start/Resume/Retry, Esc Pause, R Restart, M Mute, V Reduced motion",
        snapshot.timing_label,
        outcome,
        snapshot.distance_feet,
        snapshot.result_points,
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
            Some(best) => format!("Browser Home Run Derby - Press Start | Best {best}"),
            None => "Browser Home Run Derby - Press Start".to_owned(),
        },
        RoundState::Ready | RoundState::PitchInFlight | RoundState::Result => format!(
            "Swing {}/10 | Score {} | HR {}",
            snapshot.swing_number, snapshot.score, snapshot.home_runs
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
    use bevy::input::keyboard::KeyCode;

    use super::{
        UiAction, action_for_key, actions_for_state, result_summary, status_line, timing_hint,
    };
    use crate::app::PresentationSnapshot;
    use crate::game::state::RoundState;

    #[test]
    fn in_round_status_line_includes_scoreboard() {
        let snapshot = PresentationSnapshot {
            swing_number: 4,
            score: 700,
            home_runs: 1,
            distance_feet: 330,
            result_points: 182,
            longest_hit_feet: 330,
            timing_label: "Ideal",
            is_home_run: true,
            is_new_local_record: false,
            local_best_score: None,
        };
        let line = status_line(RoundState::PitchInFlight, &snapshot);
        assert!(line.contains("Swing 4/10"));
        assert!(line.contains("Score 700"));
    }

    #[test]
    fn result_summary_explains_scoring_and_distinguishes_outcomes() {
        let mut snapshot = PresentationSnapshot {
            swing_number: 1,
            timing_label: "Early",
            distance_feet: 240,
            ..PresentationSnapshot::default()
        };
        let in_play = result_summary(&snapshot);
        assert!(in_play.contains("In play"));
        assert!(in_play.contains("1 point per 4 ft"));
        assert!(in_play.contains("+100 per home run"));

        snapshot.is_home_run = true;
        assert!(result_summary(&snapshot).contains("Home run"));
        snapshot.is_home_run = false;
        snapshot.timing_label = "Foul";
        assert!(result_summary(&snapshot).contains("Foul"));
        snapshot.timing_label = "Miss";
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
            swing_number: 10,
            score: 2400,
            home_runs: 3,
            longest_hit_feet: 422,
            distance_feet: 411,
            result_points: 202,
            timing_label: "Ideal",
            is_home_run: true,
            is_new_local_record: false,
            local_best_score: None,
        };
        let line = status_line(RoundState::Complete, &snapshot);
        assert!(line.contains("Score 2400"));
        assert!(line.contains("Longest 422"));
    }

    #[test]
    fn local_best_shows_on_title_and_new_best_only_on_completion() {
        let snapshot = PresentationSnapshot {
            swing_number: 10,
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

    #[test]
    fn enter_never_pauses_an_active_round() {
        for state in [
            RoundState::Ready,
            RoundState::PitchInFlight,
            RoundState::Result,
        ] {
            assert_eq!(action_for_key(state, KeyCode::Enter), None);
        }
        assert_eq!(
            action_for_key(RoundState::Paused, KeyCode::Enter),
            Some(UiAction::Resume)
        );
        assert_eq!(
            action_for_key(RoundState::LoadFailure, KeyCode::Enter),
            Some(UiAction::Retry)
        );
    }
}
