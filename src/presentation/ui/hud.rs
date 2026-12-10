//! In-round HUD: the scoreboard (top-left) and the controls reminder (bottom-left).
//!
//! HUD entities carry [`HudElement`] and never [`UiButton`](super::widgets::UiButton), so the
//! pointer hit test ignores them and every click during a pitch stays a swing (FR-005).

use bevy::prelude::*;

use super::roles::{FaceRole, SpaceSize, SpacingRole, SurfaceRole, TextRole, TextTone};
use super::widgets;
use crate::app::{Initialization, PresentationSnapshot};
use crate::game::state::RoundState;
use crate::presentation::theme::{TypeSize, zones};

/// Marks every HUD entity: display only, never a pointer target.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct HudElement;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScoreboardRoot;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControlsReminder;

/// Which scoreboard value a text shows.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScoreboardField {
    Pitch,
    Score,
    HomeRuns,
}

/// Shown under the scoreboard before each pitch (ASCII only: the built-in font has no `·`).
pub const CONTROLS_REMINDER: &str = "Space or click: swing  |  Esc: pause";

/// Widest score the scoreboard reserves room for, so the panel never resizes mid-round.
const SCORE_WIDTH_SAMPLE: &str = "0000";

pub fn pitch_text(snapshot: &PresentationSnapshot) -> String {
    format!(
        "Pitch {} of {}",
        snapshot.pitch_number, snapshot.swing_limit
    )
}

fn field_text(field: ScoreboardField, snapshot: &PresentationSnapshot) -> String {
    match field {
        ScoreboardField::Pitch => pitch_text(snapshot),
        // Right-aligned to the widest score so the panel width stays fixed for four digits.
        ScoreboardField::Score => format!(
            "{:>width$}",
            snapshot.score,
            width = SCORE_WIDTH_SAMPLE.len()
        ),
        ScoreboardField::HomeRuns => snapshot.home_runs.to_string(),
    }
}

/// States that show the scoreboard (`contracts/ui-screens.md` HUD table).
pub fn shows_scoreboard(state: RoundState) -> bool {
    matches!(
        state,
        RoundState::Ready | RoundState::PitchInFlight | RoundState::Result | RoundState::Paused
    )
}

/// The reminder shows before each pitch only (FR-007).
pub fn shows_controls_reminder(state: RoundState) -> bool {
    state == RoundState::Ready
}

fn label(parent: &mut ChildSpawnerCommands, value: &str) {
    parent.spawn((
        HudElement,
        Text::new(value),
        TextRole::new(TypeSize::Caption, TextTone::Muted, FaceRole::Body),
    ));
}

fn stat(parent: &mut ChildSpawnerCommands, caption: &str, field: ScoreboardField) {
    widgets::panel(
        parent,
        SurfaceRole::Clear,
        SpacingRole::gap(SpaceSize::Xs),
        Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Baseline,
            ..default()
        },
    )
    .insert(HudElement)
    .with_children(|stat| {
        label(stat, caption);
        stat.spawn((
            HudElement,
            field,
            Text::new(""),
            TextRole::new(TypeSize::Title, TextTone::Accent, FaceRole::Numeral),
        ));
    });
}

pub fn spawn_hud(mut commands: Commands) {
    commands
        .spawn((
            HudElement,
            SurfaceRole::Clear,
            SpacingRole::padded(SpaceSize::Lg, SpaceSize::Sm),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(zones::FULL),
                height: Val::Percent(zones::FULL),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::FlexStart,
                ..default()
            },
            BackgroundColor::default(),
            BorderColor::default(),
        ))
        .with_children(|hud| {
            widgets::panel(
                hud,
                SurfaceRole::Surface,
                SpacingRole::padded(SpaceSize::Md, SpaceSize::Xs),
                Node {
                    flex_direction: FlexDirection::Column,
                    max_width: Val::Percent(zones::SCOREBOARD_MAX_WIDTH),
                    max_height: Val::Percent(zones::SCOREBOARD_MAX_HEIGHT),
                    ..default()
                },
            )
            .insert((HudElement, ScoreboardRoot, Visibility::Hidden))
            .with_children(|board| {
                board.spawn((
                    HudElement,
                    ScoreboardField::Pitch,
                    Text::new(""),
                    TextRole::new(TypeSize::Body, TextTone::Primary, FaceRole::Heading),
                ));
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
                .insert(HudElement)
                .with_children(|stats| {
                    stat(stats, "SCORE", ScoreboardField::Score);
                    stat(stats, "HR", ScoreboardField::HomeRuns);
                });
            });

            widgets::panel(
                hud,
                SurfaceRole::Surface,
                SpacingRole::padded(SpaceSize::Sm, SpaceSize::Xs),
                Node::default(),
            )
            .insert((HudElement, ControlsReminder, Visibility::Hidden))
            .with_children(|reminder| {
                reminder.spawn((
                    HudElement,
                    Text::new(CONTROLS_REMINDER),
                    TextRole::new(TypeSize::Caption, TextTone::Primary, FaceRole::Body),
                ));
            });
        });
}

fn set_visible(visibility: &mut Mut<Visibility>, shown: bool) {
    let next = if shown {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    if **visibility != next {
        **visibility = next;
    }
}

type ScoreboardVisibility = (With<ScoreboardRoot>, Without<ControlsReminder>);
type ReminderVisibility = (With<ControlsReminder>, Without<ScoreboardRoot>);

pub fn update_hud(
    initialization: Res<Initialization>,
    snapshot: Res<PresentationSnapshot>,
    mut scoreboard: Query<&mut Visibility, ScoreboardVisibility>,
    mut reminder: Query<&mut Visibility, ReminderVisibility>,
    mut fields: Query<(&ScoreboardField, &mut Text)>,
) {
    let state = initialization.state();
    for mut visibility in &mut scoreboard {
        set_visible(&mut visibility, shows_scoreboard(state));
    }
    for mut visibility in &mut reminder {
        set_visible(&mut visibility, shows_controls_reminder(state));
    }
    if !snapshot.is_changed() {
        return;
    }
    for (field, mut text) in &mut fields {
        let value = field_text(*field, &snapshot);
        if text.0 != value {
            text.0 = value;
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use super::{
        CONTROLS_REMINDER, HudElement, ScoreboardField, field_text, pitch_text,
        shows_controls_reminder, shows_scoreboard, spawn_hud, update_hud,
    };
    use crate::app::{AssetsReady, Initialization, PresentationSnapshot, build_app};
    use crate::game::StartRound;
    use crate::game::state::RoundState;
    use crate::presentation::ui::widgets::UiButton;

    #[test]
    fn scoreboard_reads_pitch_one_of_ten_before_the_first_pitch() {
        let mut app = build_app();
        app.add_systems(Startup, spawn_hud)
            .add_systems(Update, update_hud.after(crate::app::GameRulesSet));
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();

        let mut fields = app.world_mut().query::<(&ScoreboardField, &Text)>();
        let pitch = fields
            .iter(app.world())
            .find(|(field, _)| **field == ScoreboardField::Pitch)
            .map(|(_, text)| text.0.clone());
        assert_eq!(pitch.as_deref(), Some("Pitch 1 of 10"));
    }

    #[test]
    fn pitch_advances_once_per_result() {
        let mut app = build_app();
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();
        let state = |app: &App| app.world().resource::<Initialization>().state();
        let shown = |app: &App| pitch_text(app.world().resource::<PresentationSnapshot>());

        let mut seen = vec![shown(&app)];
        let mut guard = 0;
        while state(&app) != RoundState::Complete {
            app.world_mut().run_schedule(FixedUpdate);
            let text = shown(&app);
            if seen.last() != Some(&text) {
                seen.push(text);
            }
            guard += 1;
            assert!(guard < 20_000, "round never completed");
        }
        let expected: Vec<_> = (1..=10)
            .map(|pitch| format!("Pitch {pitch} of 10"))
            .collect();
        assert_eq!(
            seen, expected,
            "each pitch shown once, in order, through results"
        );
    }

    #[test]
    fn four_digit_scores_keep_a_fixed_width() {
        let widths: Vec<_> = [0, 7, 95, 812, 2400, 9999]
            .into_iter()
            .map(|score| {
                let snapshot = PresentationSnapshot {
                    score,
                    ..PresentationSnapshot::default()
                };
                field_text(ScoreboardField::Score, &snapshot)
            })
            .collect();
        assert!(widths.iter().all(|text| text.len() == 4), "{widths:?}");
        assert_eq!(widths[4].trim(), "2400");
        assert_eq!(widths[5], "9999");
    }

    #[test]
    fn scoreboard_and_reminder_show_in_the_right_states() {
        for state in [
            RoundState::Ready,
            RoundState::PitchInFlight,
            RoundState::Result,
            RoundState::Paused,
        ] {
            assert!(shows_scoreboard(state), "{state:?}");
        }
        for state in [
            RoundState::Loading,
            RoundState::Title,
            RoundState::Complete,
            RoundState::LoadFailure,
        ] {
            assert!(!shows_scoreboard(state), "{state:?}");
        }
        assert!(shows_controls_reminder(RoundState::Ready));
        for state in [
            RoundState::PitchInFlight,
            RoundState::Result,
            RoundState::Paused,
            RoundState::Title,
        ] {
            assert!(!shows_controls_reminder(state), "{state:?}");
        }
        assert!(
            CONTROLS_REMINDER.is_ascii(),
            "the built-in font is ASCII only"
        );
    }

    #[test]
    fn every_hud_entity_is_display_only() {
        let mut app = App::new();
        app.add_systems(Startup, spawn_hud);
        app.update();
        let world = app.world_mut();
        let mut hud = world.query_filtered::<Entity, With<HudElement>>();
        let hud: Vec<_> = hud.iter(world).collect();
        assert!(hud.len() >= 10, "scoreboard, stats, labels, and reminder");
        let mut nodes = world.query_filtered::<Entity, Or<(With<Node>, With<Text>)>>();
        for entity in nodes.iter(world) {
            assert!(hud.contains(&entity), "every HUD node is marked");
        }
        let mut buttons = world.query::<&UiButton>();
        assert_eq!(
            buttons.iter(world).count(),
            0,
            "no HUD entity can take a click"
        );
    }
}
