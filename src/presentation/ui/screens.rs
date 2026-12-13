//! Menu screens: title, paused, results, and load failure.
//!
//! Each screen is one full-screen backdrop holding a centered panel built from the shared menu
//! frame. Every panel is spawned once and shown or hidden as the [`UiScreen`] changes, so a theme
//! or size switch restyles it in place. Text that depends on the round lives in pure functions
//! below so it can be tested without a window.

use bevy::prelude::*;

use super::roles::{FaceRole, SpaceSize, SpacingRole, SurfaceRole, TextRole, TextTone};
use super::widgets::{self, FocusOrder, FocusScope, Focusable, TableCell};
use super::{
    SettingsOverlay, UiScreen, hit_type_text, input_map::UiAction, load_timing_text, outcome_text,
    timing_text, ui_screen, zone_text,
};
use crate::app::{Initialization, Outcome, PresentationSnapshot, SwingLogEntry};
use crate::platform::persistence::StorageStatus;
use crate::presentation::theme::{TimingKind, TypeSize, zones};

pub const TITLE_HEADING: &str = "Home Run Derby";
pub const SCORING_RULE: &str = "1 point per 4 ft, +100 per home run";
pub const PAUSED_HEADING: &str = "Paused";
pub const RESULTS_HEADING: &str = "Round Complete";
pub const LOAD_FAILURE_HEADING: &str = "Couldn't load the game";
pub const LOAD_FAILURE_REASON: &str =
    "Some game files did not download. Check your connection and retry.";
/// Text of the new-best badge; the badge is never conveyed by color alone (FR-016).
pub const NEW_BEST_BADGE: &str = "NEW BEST";
/// Icon shape beside the badge text. ASCII, because only the Arcade pixel face has a star.
pub const NEW_BEST_ICON: &str = "*";
/// Distance shown for a miss. Table cells use the numeral face, which is the ASCII-only built-in
/// font in Clean Minimal, so this stays `-` rather than `–`.
pub const MISSING_DISTANCE: &str = "-";
pub const RESULTS_ROWS: usize = 10;
pub const RESULTS_HEADER: [&str; RESULTS_COLUMN_COUNT] = [
    "#",
    "Timing",
    "Hit",
    "Direction",
    "Load",
    "Distance",
    "Points",
];
pub const RESULTS_COLUMN_COUNT: usize = 7;
/// Number columns use the theme's numeral face; word columns use the body face, because the
/// display faces (Arcade's pixel face above all) are too wide for zone names at 960x540.
const RESULTS_FACES: [FaceRole; RESULTS_COLUMN_COUNT] = [
    FaceRole::Numeral,
    FaceRole::Body,
    FaceRole::Body,
    FaceRole::Body,
    FaceRole::Body,
    FaceRole::Numeral,
    FaceRole::Numeral,
];
/// Marks the load of a sweet spot in the results table (`Full*`).
pub const SWEET_SPOT_MARK: &str = "*";

/// Menus draw above the HUD so the paused scoreboard sits under the dim.
const MENU_LAYER: i32 = 1;

/// The root backdrop of one menu screen.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuScreen(pub UiScreen);

/// A menu text that depends on the round or on the stored best.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenField {
    TitleBest,
    PausedLine,
    ResultsScore,
    ResultsHomeRuns,
    ResultsLongest,
    ResultsBest,
}

/// The NEW BEST badge on the results screen.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewBestBadge;

/// One cell of the results table body.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResultsCell {
    pub row: usize,
    pub column: usize,
}

/// How the results screen reports the local best.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordLine {
    NewBest,
    Best(u32),
    /// No stored best, or storage is unavailable.
    Hidden,
}

pub fn record_line(snapshot: &PresentationSnapshot, storage_available: bool) -> RecordLine {
    if !storage_available {
        return RecordLine::Hidden;
    }
    match (snapshot.is_new_local_record, snapshot.local_best_score) {
        (true, _) => RecordLine::NewBest,
        (false, Some(best)) => RecordLine::Best(best),
        (false, None) => RecordLine::Hidden,
    }
}

fn best_text(best: Option<u32>, storage_available: bool) -> Option<String> {
    best.filter(|_| storage_available)
        .map(|best| format!("Best: {best}"))
}

pub fn paused_line(snapshot: &PresentationSnapshot) -> String {
    format!(
        "Pitch {} of {}  |  Score {}  |  HR {}",
        snapshot.pitch_number, snapshot.swing_limit, snapshot.score, snapshot.home_runs
    )
}

/// The text a field shows, or `None` when it is hidden.
pub fn field_text(
    field: ScreenField,
    snapshot: &PresentationSnapshot,
    storage_available: bool,
) -> Option<String> {
    match field {
        ScreenField::TitleBest => best_text(snapshot.local_best_score, storage_available),
        ScreenField::PausedLine => Some(paused_line(snapshot)),
        ScreenField::ResultsScore => Some(snapshot.score.to_string()),
        ScreenField::ResultsHomeRuns => Some(format!("Home runs: {}", snapshot.home_runs)),
        ScreenField::ResultsLongest => {
            Some(format!("Longest hit: {} ft", snapshot.longest_hit_feet))
        }
        ScreenField::ResultsBest => match record_line(snapshot, storage_available) {
            RecordLine::Best(best) => Some(format!("Best: {best}")),
            RecordLine::NewBest | RecordLine::Hidden => None,
        },
    }
}

/// Keys and what they do, as listed on the title and paused panels.
pub fn controls_for(screen: UiScreen) -> &'static [(&'static str, &'static str)] {
    match screen {
        UiScreen::Title => &[
            ("Space / Click", "Swing"),
            ("Esc", "Pause"),
            ("Enter", "Start"),
            ("R", "Restart"),
            ("M", "Mute"),
            ("V", "Reduced motion"),
            ("C", "Camera view"),
        ],
        UiScreen::Paused => &[
            ("Space / Click", "Swing"),
            ("Esc / Enter", "Resume"),
            ("R", "Restart"),
            ("M", "Mute"),
            ("V", "Reduced motion"),
            ("C", "Camera view"),
        ],
        _ => &[],
    }
}

/// One results table row: its cell texts and the timing color of the timing cell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultsRow {
    pub cells: [String; RESULTS_COLUMN_COUNT],
    pub timing: Option<TimingKind>,
}

/// The Hit column: the hit type, home run, foul, or a dash for a miss or no-swing.
fn hit_cell(entry: &SwingLogEntry) -> &'static str {
    match entry.outcome {
        Outcome::Miss => MISSING_DISTANCE,
        Outcome::Foul | Outcome::HomeRun => outcome_text(entry.outcome),
        Outcome::InPlay => entry.hit_type.map_or(MISSING_DISTANCE, hit_type_text),
    }
}

/// The Load column: how the load was timed, with `Full*` for a sweet spot.
fn load_cell(entry: &SwingLogEntry) -> String {
    let load = load_timing_text(entry.load_timing);
    if entry.sweet_spot {
        format!("{load}{SWEET_SPOT_MARK}")
    } else {
        load.to_owned()
    }
}

fn results_row(pitch: usize, entry: Option<&SwingLogEntry>) -> ResultsRow {
    let Some(entry) = entry else {
        let mut cells: [String; RESULTS_COLUMN_COUNT] =
            std::array::from_fn(|_| MISSING_DISTANCE.to_owned());
        cells[0] = pitch.to_string();
        return ResultsRow {
            cells,
            timing: None,
        };
    };
    let timing = if entry.swung {
        timing_text(entry.timing)
    } else {
        "No swing"
    };
    let distance = if entry.outcome == Outcome::Miss {
        MISSING_DISTANCE.to_owned()
    } else {
        format!("{} ft", entry.distance_feet)
    };
    ResultsRow {
        cells: [
            entry.pitch_number.to_string(),
            timing.to_owned(),
            hit_cell(entry).to_owned(),
            entry.zone.map_or(MISSING_DISTANCE, zone_text).to_owned(),
            load_cell(entry),
            distance,
            format!("+{}", entry.points),
        ],
        timing: Some(TimingKind::of(entry.timing, entry.outcome)),
    }
}

/// Always ten rows, in pitch order; pitches not in the log show blanks.
pub fn results_rows(log: &[SwingLogEntry]) -> Vec<ResultsRow> {
    (0..RESULTS_ROWS)
        .map(|index| results_row(index + 1, log.get(index)))
        .collect()
}

fn cell_tone(column: usize, timing: Option<TimingKind>) -> TextTone {
    match (column, timing) {
        (1, Some(kind)) => TextTone::Timing(kind),
        _ => TextTone::Primary,
    }
}

// ---------------------------------------------------------------------------------------------
// Building

/// The shared menu frame: a full-screen `backdrop_dim` holding a centered panel with a heading.
/// `body` fills the panel below the heading; finish it with [`action_row`].
pub(super) fn menu_frame(
    commands: &mut Commands,
    screen: UiScreen,
    heading: &str,
    heading_tone: TextTone,
    max_width_px: f32,
    body: impl FnOnce(&mut ChildSpawnerCommands),
) {
    commands
        .spawn((
            MenuScreen(screen),
            SurfaceRole::Backdrop,
            GlobalZIndex(MENU_LAYER),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(zones::FULL),
                height: Val::Percent(zones::FULL),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                display: Display::None,
                ..default()
            },
            BackgroundColor::default(),
            BorderColor::default(),
        ))
        .with_children(|backdrop| {
            widgets::panel(
                backdrop,
                SurfaceRole::Surface,
                SpacingRole::padded(SpaceSize::Xl, SpaceSize::Md),
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    width: Val::Percent(zones::MENU_PANEL_WIDTH),
                    max_width: Val::Px(max_width_px),
                    ..default()
                },
            )
            .with_children(|panel| {
                widgets::text(
                    panel,
                    heading,
                    TextRole::new(TypeSize::Heading, heading_tone, FaceRole::Heading),
                );
                body(panel);
            });
        });
}

/// A row of buttons; the first action is primary, the rest secondary.
pub(super) fn action_row(parent: &mut ChildSpawnerCommands, actions: &[(&str, UiAction)]) {
    widgets::panel(
        parent,
        SurfaceRole::Clear,
        SpacingRole::padded(SpaceSize::Sm, SpaceSize::Md),
        Node {
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::Center,
            ..default()
        },
    )
    .with_children(|row| {
        for (index, (label, action)) in actions.iter().enumerate() {
            if index == 0 {
                widgets::primary_button(row, *label, *action);
            } else {
                widgets::secondary_button(row, *label, *action);
            }
        }
    });
}

fn field(parent: &mut ChildSpawnerCommands, field: ScreenField, role: TextRole) {
    widgets::text(parent, "", role).insert(field);
}

fn controls_list(parent: &mut ChildSpawnerCommands, screen: UiScreen) {
    widgets::panel(
        parent,
        SurfaceRole::Raised,
        SpacingRole::padded(SpaceSize::Md, SpaceSize::Xs),
        Node {
            flex_direction: FlexDirection::Column,
            width: Val::Percent(zones::FULL),
            ..default()
        },
    )
    .with_children(|list| {
        for (keys, action) in controls_for(screen) {
            widgets::panel(
                list,
                SurfaceRole::Clear,
                SpacingRole::gap(SpaceSize::Md),
                Node {
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                },
            )
            .with_children(|row| {
                widgets::text(row, *keys, TextRole::body(TextTone::Accent));
                widgets::text(row, *action, TextRole::body(TextTone::Primary));
            });
        }
    });
}

fn spawn_title(commands: &mut Commands) {
    menu_frame(
        commands,
        UiScreen::Title,
        TITLE_HEADING,
        TextTone::Primary,
        zones::MENU_PANEL_MAX_WIDTH_PX,
        |panel| {
            field(
                panel,
                ScreenField::TitleBest,
                TextRole::new(TypeSize::Title, TextTone::Accent, FaceRole::Numeral),
            );
            controls_list(panel, UiScreen::Title);
            widgets::text(panel, SCORING_RULE, TextRole::body(TextTone::Muted));
            action_row(
                panel,
                &[
                    ("Start", UiAction::Start),
                    ("Settings", UiAction::OpenSettings),
                ],
            );
        },
    );
}

fn spawn_paused(commands: &mut Commands) {
    menu_frame(
        commands,
        UiScreen::Paused,
        PAUSED_HEADING,
        TextTone::Primary,
        zones::MENU_PANEL_MAX_WIDTH_PX,
        |panel| {
            field(
                panel,
                ScreenField::PausedLine,
                // Body size keeps the whole line on one row in the wide pixel face.
                TextRole::new(TypeSize::Body, TextTone::Primary, FaceRole::Numeral),
            );
            controls_list(panel, UiScreen::Paused);
            action_row(
                panel,
                &[
                    ("Resume", UiAction::Resume),
                    ("Restart", UiAction::Restart),
                    ("Settings", UiAction::OpenSettings),
                    ("Title", UiAction::Title),
                ],
            );
        },
    );
}

/// The round summary, in one row above the table.
fn results_summary(parent: &mut ChildSpawnerCommands) {
    widgets::panel(
        parent,
        SurfaceRole::Clear,
        SpacingRole::gap(SpaceSize::Xl),
        Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            ..default()
        },
    )
    .with_children(|summary| {
        summary_column(summary).with_children(|score| {
            widgets::text(
                score,
                "SCORE",
                TextRole::new(TypeSize::Caption, TextTone::Muted, FaceRole::Body),
            );
            field(
                score,
                ScreenField::ResultsScore,
                TextRole::new(TypeSize::Display, TextTone::Accent, FaceRole::Numeral),
            );
        });
        summary_column(summary).with_children(|stats| {
            field(
                stats,
                ScreenField::ResultsHomeRuns,
                TextRole::body(TextTone::Primary),
            );
            field(
                stats,
                ScreenField::ResultsLongest,
                TextRole::body(TextTone::Primary),
            );
        });
        summary_column(summary).with_children(|record| {
            record_summary(record);
        });
    });
}

/// One column of the summary row.
fn summary_column<'a>(parent: &'a mut ChildSpawnerCommands) -> EntityCommands<'a> {
    widgets::panel(
        parent,
        SurfaceRole::Clear,
        SpacingRole::gap(SpaceSize::Xs),
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::FlexStart,
            ..default()
        },
    )
}

/// The NEW BEST badge, or the stored best.
fn record_summary(summary: &mut ChildSpawnerCommands) {
    widgets::panel(
        summary,
        SurfaceRole::Accent,
        SpacingRole::padded(SpaceSize::Xs, SpaceSize::Xs),
        Node {
            flex_direction: FlexDirection::Row,
            display: Display::None,
            ..default()
        },
    )
    .insert(NewBestBadge)
    .with_children(|badge| {
        let role = TextRole::new(TypeSize::Body, TextTone::OnAccent, FaceRole::Heading);
        widgets::text(badge, NEW_BEST_ICON, role);
        widgets::text(badge, NEW_BEST_BADGE, role);
    });
    field(
        summary,
        ScreenField::ResultsBest,
        TextRole::body(TextTone::Muted),
    );
}

fn results_table(parent: &mut ChildSpawnerCommands) {
    widgets::panel(
        parent,
        SurfaceRole::Clear,
        SpacingRole::gap(SpaceSize::Xs),
        Node {
            flex_direction: FlexDirection::Column,
            width: Val::Percent(zones::FULL),
            ..default()
        },
    )
    .with_children(|table| {
        let header = RESULTS_HEADER
            .iter()
            .zip(zones::RESULTS_COLUMNS)
            .zip(RESULTS_FACES)
            .map(|((text, width_percent), face)| TableCell {
                text: (*text).to_owned(),
                tone: TextTone::Muted,
                face,
                width_percent,
                marker: (),
            });
        widgets::table_row(table, header, false);
        for (row, contents) in results_rows(&[]).into_iter().enumerate() {
            let cells = contents
                .cells
                .into_iter()
                .zip(zones::RESULTS_COLUMNS)
                .enumerate()
                .map(|(column, (text, width_percent))| TableCell {
                    text,
                    tone: cell_tone(column, contents.timing),
                    face: RESULTS_FACES[column],
                    width_percent,
                    marker: ResultsCell { row, column },
                });
            widgets::table_row(table, cells, row % 2 == 0);
        }
    });
}

fn spawn_results(commands: &mut Commands) {
    menu_frame(
        commands,
        UiScreen::Results,
        RESULTS_HEADING,
        TextTone::Primary,
        zones::RESULTS_PANEL_MAX_WIDTH_PX,
        |panel| {
            widgets::panel(
                panel,
                SurfaceRole::Clear,
                SpacingRole::gap(SpaceSize::Md),
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::FlexStart,
                    width: Val::Percent(zones::FULL),
                    ..default()
                },
            )
            .with_children(|content| {
                results_summary(content);
                results_table(content);
            });
            action_row(
                panel,
                &[("Play again", UiAction::Start), ("Title", UiAction::Title)],
            );
        },
    );
}

fn spawn_load_failure(commands: &mut Commands) {
    menu_frame(
        commands,
        UiScreen::LoadFailure,
        LOAD_FAILURE_HEADING,
        TextTone::Danger,
        zones::MENU_PANEL_MAX_WIDTH_PX,
        |panel| {
            widgets::text(
                panel,
                LOAD_FAILURE_REASON,
                TextRole::body(TextTone::Primary),
            );
            action_row(panel, &[("Retry", UiAction::Retry)]);
        },
    );
}

pub fn spawn_screens(mut commands: Commands) {
    spawn_title(&mut commands);
    spawn_paused(&mut commands);
    spawn_results(&mut commands);
    spawn_load_failure(&mut commands);
}

/// Numbers every focus stop of every menu panel in visual order and tags it with its menu.
///
/// Panels lay out as columns of rows, so a depth-first walk of each panel's children is top to
/// bottom, then left to right (`contracts/ui-screens.md`); the first stop is the primary action
/// or first setting, which takes focus when the screen opens. Runs after every panel is spawned.
pub fn assign_focus_order(
    mut commands: Commands,
    roots: Query<(Entity, &MenuScreen)>,
    children: Query<&Children>,
    stops: Query<(), With<Focusable>>,
) {
    for (root, screen) in &roots {
        let ordered = children
            .iter_descendants_depth_first(root)
            .filter(|entity| stops.contains(*entity));
        for (index, entity) in (0_u32..).zip(ordered) {
            commands
                .entity(entity)
                .insert((FocusOrder(index), FocusScope(screen.0)));
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Updating

fn set_display(node: &mut Mut<Node>, shown: bool) {
    let display = if shown { Display::Flex } else { Display::None };
    if node.display != display {
        node.display = display;
    }
}

type RootQuery<'w, 's> = Query<'w, 's, (&'static MenuScreen, &'static mut Node)>;
type FieldQuery<'w, 's> = Query<
    'w,
    's,
    (&'static ScreenField, &'static mut Text, &'static mut Node),
    Without<MenuScreen>,
>;
type BadgeQuery<'w, 's> = Query<
    'w,
    's,
    &'static mut Node,
    (
        With<NewBestBadge>,
        Without<MenuScreen>,
        Without<ScreenField>,
    ),
>;

/// Shows the panel for the current screen and fills its round-dependent text.
pub fn update_screens(
    initialization: Res<Initialization>,
    overlay: Res<SettingsOverlay>,
    storage: Option<Res<StorageStatus>>,
    snapshot: Res<PresentationSnapshot>,
    mut roots: RootQuery,
    mut fields: FieldQuery,
    mut badges: BadgeQuery,
) {
    let screen = ui_screen(initialization.state(), &overlay);
    for (root, mut node) in &mut roots {
        set_display(&mut node, root.0 == screen);
    }

    let storage_available = storage.is_none_or(|status| status.available);
    for (field, mut text, mut node) in &mut fields {
        let value = field_text(*field, &snapshot, storage_available);
        set_display(&mut node, value.is_some());
        let value = value.unwrap_or_default();
        if text.0 != value {
            text.0 = value;
        }
    }
    let new_best = record_line(&snapshot, storage_available) == RecordLine::NewBest;
    for mut node in &mut badges {
        set_display(&mut node, new_best);
    }
}

/// Refills the results table when the swing log changes.
pub fn update_results_table(
    snapshot: Res<PresentationSnapshot>,
    mut cells: Query<(&ResultsCell, &mut Text, &mut TextRole)>,
) {
    if !snapshot.is_changed() {
        return;
    }
    let rows = results_rows(&snapshot.swing_log);
    for (cell, mut text, mut role) in &mut cells {
        let Some(row) = rows.get(cell.row) else {
            continue;
        };
        if text.0 != row.cells[cell.column] {
            text.0.clone_from(&row.cells[cell.column]);
        }
        let tone = cell_tone(cell.column, row.timing);
        if role.tone != tone {
            role.tone = tone;
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use super::{
        MISSING_DISTANCE, MenuScreen, NEW_BEST_BADGE, NewBestBadge, RESULTS_ROWS, RecordLine,
        ResultsCell, SCORING_RULE, ScreenField, controls_for, field_text, record_line,
        results_rows, spawn_screens,
    };
    use crate::app::{Outcome, PresentationSnapshot, SwingLogEntry};
    use crate::game::hitting::LoadTiming;
    use crate::game::swing::TimingClass;
    use crate::presentation::theme::TimingKind;
    use crate::presentation::ui::UiScreen;
    use crate::presentation::ui::input_map::UiAction;
    use crate::presentation::ui::widgets::UiButton;

    fn entry(pitch: u32, timing: TimingClass, outcome: Outcome, feet: u32) -> SwingLogEntry {
        SwingLogEntry {
            pitch_number: pitch,
            timing,
            outcome,
            distance_feet: feet,
            points: if outcome == Outcome::Miss {
                0
            } else {
                feet / 4
            },
            contact_offset: 0,
            swung: true,
            hit_type: None,
            zone: None,
            load_timing: LoadTiming::None,
            sweet_spot: false,
            landing: None,
        }
    }

    fn full_round() -> Vec<SwingLogEntry> {
        (1..=10)
            .map(|pitch| match pitch % 3 {
                0 => entry(pitch, TimingClass::Miss, Outcome::Miss, 0),
                1 => entry(pitch, TimingClass::Ideal, Outcome::HomeRun, 410),
                _ => entry(pitch, TimingClass::Early, Outcome::InPlay, 220),
            })
            .collect()
    }

    const TITLE_FIELDS: [ScreenField; 1] = [ScreenField::TitleBest];

    #[test]
    fn title_shows_no_last_swing_details() {
        let log = full_round();
        let snapshot = PresentationSnapshot {
            pitch_number: 10,
            score: 2400,
            longest_hit_feet: 410,
            last_result: log.last().copied(),
            swing_log: log,
            local_best_score: Some(2400),
            ..PresentationSnapshot::default()
        };
        for field in TITLE_FIELDS {
            let text = field_text(field, &snapshot, true).unwrap_or_default();
            for detail in ["ft", "Ideal", "Miss", "Home run", "2400 pts", "410"] {
                assert!(!text.contains(detail), "{field:?} shows {detail:?}: {text}");
            }
        }
        for (keys, action) in controls_for(UiScreen::Title) {
            assert!(!keys.contains("ft") && !action.contains("ft"));
        }
        assert!(SCORING_RULE.contains("1 point per 4 ft"));
    }

    #[test]
    fn the_title_and_pause_controls_list_c_for_the_camera_after_v() {
        for screen in [UiScreen::Title, UiScreen::Paused] {
            let controls = controls_for(screen);
            let v = controls
                .iter()
                .position(|line| *line == ("V", "Reduced motion"))
                .expect("the V line");
            assert_eq!(
                controls.get(v + 1),
                Some(&("C", "Camera view")),
                "{screen:?}"
            );
        }
    }

    #[test]
    fn title_shows_the_best_score_only_when_one_exists() {
        let with_best = PresentationSnapshot {
            local_best_score: Some(1880),
            ..PresentationSnapshot::default()
        };
        assert_eq!(
            field_text(ScreenField::TitleBest, &with_best, true).as_deref(),
            Some("Best: 1880")
        );
        assert_eq!(
            field_text(
                ScreenField::TitleBest,
                &PresentationSnapshot::default(),
                true
            ),
            None,
            "no empty or zero best"
        );
    }

    #[test]
    fn best_score_is_omitted_when_storage_is_unavailable() {
        let snapshot = PresentationSnapshot {
            is_new_local_record: true,
            local_best_score: Some(1880),
            ..PresentationSnapshot::default()
        };
        assert_eq!(field_text(ScreenField::TitleBest, &snapshot, false), None);
        assert_eq!(field_text(ScreenField::ResultsBest, &snapshot, false), None);
        assert_eq!(record_line(&snapshot, false), RecordLine::Hidden);
    }

    #[test]
    fn results_report_new_best_or_the_stored_best() {
        let new_best = PresentationSnapshot {
            is_new_local_record: true,
            local_best_score: Some(2400),
            ..PresentationSnapshot::default()
        };
        assert_eq!(record_line(&new_best, true), RecordLine::NewBest);
        assert_eq!(
            field_text(ScreenField::ResultsBest, &new_best, true),
            None,
            "the badge replaces the best line"
        );
        let not_new = PresentationSnapshot {
            is_new_local_record: false,
            ..new_best
        };
        assert_eq!(record_line(&not_new, true), RecordLine::Best(2400));
        assert_eq!(
            field_text(ScreenField::ResultsBest, &not_new, true).as_deref(),
            Some("Best: 2400")
        );
        assert_eq!(
            record_line(&PresentationSnapshot::default(), true),
            RecordLine::Hidden
        );
    }

    #[test]
    fn new_best_badge_has_text_as_well_as_color() {
        let mut app = App::new();
        app.add_systems(Startup, spawn_screens);
        app.update();
        let world = app.world_mut();
        let badge = world
            .query_filtered::<Entity, With<NewBestBadge>>()
            .single(world)
            .expect("one badge");
        let children: Vec<Entity> = world.get::<Children>(badge).unwrap().to_vec();
        let texts: Vec<String> = children
            .iter()
            .filter_map(|child| world.get::<Text>(*child).map(|text| text.0.clone()))
            .collect();
        assert!(texts.iter().any(|text| text == NEW_BEST_BADGE), "{texts:?}");
        assert!(texts.len() >= 2, "an icon shape beside the text");
    }

    #[test]
    fn results_table_always_has_ten_rows() {
        for log in [Vec::new(), full_round()[..4].to_vec(), full_round()] {
            let rows = results_rows(&log);
            assert_eq!(rows.len(), RESULTS_ROWS);
            for (index, row) in rows.iter().enumerate() {
                assert_eq!(row.cells[0], (index + 1).to_string(), "pitch order");
            }
        }
    }

    #[test]
    fn misses_show_a_dash_for_distance() {
        let rows = results_rows(&full_round());
        let miss = &rows[2];
        assert_eq!(
            miss.cells,
            ["3", "Miss", "-", "-", "None", MISSING_DISTANCE, "+0"].map(String::from)
        );
        assert_eq!(miss.timing, Some(TimingKind::Miss));

        let home_run = &rows[0];
        assert_eq!(home_run.cells[2], "Home run");
        assert_eq!(home_run.cells[5], "410 ft");
        assert_eq!(home_run.timing, Some(TimingKind::HomeRun));
        for row in &rows {
            for cell in &row.cells {
                assert!(cell.is_ascii(), "the built-in font is ASCII only: {cell}");
            }
        }
    }

    // --- Spec 003 US4: seven-column results table (T046) -----------------------------------

    use super::{RESULTS_COLUMN_COUNT, RESULTS_HEADER};
    use crate::game::hitting::{FieldZone, HitType};
    use crate::presentation::theme::zones::RESULTS_COLUMNS;

    #[test]
    fn the_results_table_has_seven_headers_with_widths_from_the_contract() {
        assert_eq!(
            RESULTS_HEADER,
            [
                "#",
                "Timing",
                "Hit",
                "Direction",
                "Load",
                "Distance",
                "Points"
            ]
        );
        assert_eq!(RESULTS_COLUMNS, [6.0, 14.0, 16.0, 18.0, 12.0, 18.0, 16.0]);
        assert_eq!(RESULTS_COLUMNS.iter().sum::<f32>(), 100.0);
        assert_eq!(RESULTS_HEADER.len(), RESULTS_COLUMN_COUNT);
    }

    #[test]
    fn each_row_shows_hit_type_direction_load_distance_and_points() {
        let fair = |hit, zone, load| SwingLogEntry {
            hit_type: Some(hit),
            zone: Some(zone),
            load_timing: load,
            ..entry(1, TimingClass::Early, Outcome::InPlay, 362)
        };
        let row = |entry: SwingLogEntry| results_rows(&[entry])[0].cells.clone();

        assert_eq!(
            row(fair(
                HitType::LineDrive,
                FieldZone::LeftCenter,
                LoadTiming::None
            )),
            [
                "1",
                "Early",
                "Line drive",
                "Left-center",
                "None",
                "362 ft",
                "+90"
            ]
            .map(String::from)
        );
        for (hit, text) in [
            (HitType::Grounder, "Grounder"),
            (HitType::LineDrive, "Line drive"),
            (HitType::FlyBall, "Fly ball"),
            (HitType::PopUp, "Pop-up"),
        ] {
            assert_eq!(row(fair(hit, FieldZone::Center, LoadTiming::None))[2], text);
        }
        for (zone, text) in [
            (FieldZone::LeftLine, "Left line"),
            (FieldZone::LeftCenter, "Left-center"),
            (FieldZone::Center, "Center"),
            (FieldZone::RightCenter, "Right-center"),
            (FieldZone::RightLine, "Right line"),
        ] {
            assert_eq!(row(fair(HitType::FlyBall, zone, LoadTiming::None))[3], text);
        }
        for (load, text) in [
            (LoadTiming::None, "None"),
            (LoadTiming::Early, "Early"),
            (LoadTiming::Full, "Full"),
            (LoadTiming::Late, "Late"),
        ] {
            assert_eq!(
                row(fair(HitType::FlyBall, FieldZone::Center, load))[4],
                text
            );
        }

        let sweet_spot = SwingLogEntry {
            sweet_spot: true,
            outcome: Outcome::HomeRun,
            ..fair(HitType::FlyBall, FieldZone::RightCenter, LoadTiming::Full)
        };
        let cells = row(sweet_spot);
        assert_eq!(cells[2], "Home run");
        assert_eq!(cells[4], "Full*", "a sweet spot is marked");

        let foul = SwingLogEntry {
            zone: None,
            points: 0,
            outcome: Outcome::Foul,
            timing: TimingClass::Foul,
            ..fair(HitType::FlyBall, FieldZone::Center, LoadTiming::None)
        };
        let cells = row(foul);
        assert_eq!((cells[1].as_str(), cells[2].as_str()), ("Foul", "Foul"));
        assert_eq!(cells[3], MISSING_DISTANCE, "a foul has no direction");
        assert_eq!(cells[6], "+0");

        let take = SwingLogEntry {
            swung: false,
            ..entry(4, TimingClass::Miss, Outcome::Miss, 0)
        };
        assert_eq!(
            row(take),
            ["4", "No swing", "-", "-", "None", "-", "+0"].map(String::from)
        );
    }

    #[test]
    fn unplayed_pitches_show_dashes_in_every_column() {
        let rows = results_rows(&[]);
        assert_eq!(rows[6].cells[0], "7");
        assert!(
            rows[6].cells[1..]
                .iter()
                .all(|cell| cell == MISSING_DISTANCE)
        );
        assert_eq!(rows[6].timing, None);
    }

    #[test]
    fn every_menu_screen_has_one_panel_with_its_actions() {
        let mut app = App::new();
        app.add_systems(Startup, spawn_screens);
        app.update();
        let world = app.world_mut();
        let screens: Vec<UiScreen> = world
            .query::<&MenuScreen>()
            .iter(world)
            .map(|screen| screen.0)
            .collect();
        for screen in [
            UiScreen::Title,
            UiScreen::Paused,
            UiScreen::Results,
            UiScreen::LoadFailure,
        ] {
            assert_eq!(
                screens.iter().filter(|shown| **shown == screen).count(),
                1,
                "{screen:?}"
            );
        }
        let actions: Vec<UiAction> = world
            .query::<&UiButton>()
            .iter(world)
            .map(|button| button.action)
            .collect();
        for action in [
            UiAction::Start,
            UiAction::Resume,
            UiAction::Restart,
            UiAction::Title,
            UiAction::Retry,
        ] {
            assert!(actions.contains(&action), "{action:?}");
        }
        assert_eq!(
            actions
                .iter()
                .filter(|action| **action == UiAction::OpenSettings)
                .count(),
            2,
            "Settings on Title and Paused"
        );
        let cells = world.query::<&ResultsCell>().iter(world).count();
        assert_eq!(cells, RESULTS_ROWS * super::RESULTS_COLUMN_COUNT);
    }

    fn shown_screens(app: &mut App) -> Vec<UiScreen> {
        let world = app.world_mut();
        world
            .query::<(&MenuScreen, &Node)>()
            .iter(world)
            .filter(|(_, node)| node.display != Display::None)
            .map(|(screen, _)| screen.0)
            .collect()
    }

    #[test]
    fn only_the_current_screens_panel_is_shown() {
        use crate::app::{AssetsReady, GameRulesSet, build_app};
        use crate::game::{PauseRequested, StartRound};
        use crate::presentation::ui::SettingsOverlay;

        let mut app = build_app();
        app.init_resource::<SettingsOverlay>()
            .add_systems(Startup, spawn_screens)
            .add_systems(
                Update,
                (super::update_screens, super::update_results_table).after(GameRulesSet),
            );
        app.update();
        assert!(
            shown_screens(&mut app).is_empty(),
            "loading uses the web shell"
        );

        app.world_mut().write_message(AssetsReady);
        app.update();
        assert_eq!(shown_screens(&mut app), [UiScreen::Title]);

        app.world_mut().write_message(StartRound);
        app.update();
        assert!(shown_screens(&mut app).is_empty(), "no panel over play");

        app.world_mut().write_message(PauseRequested);
        app.update();
        assert_eq!(shown_screens(&mut app), [UiScreen::Paused]);
        let world = app.world_mut();
        let paused_line = world
            .query::<(&ScreenField, &Text)>()
            .iter(world)
            .find(|(field, _)| **field == ScreenField::PausedLine)
            .map(|(_, text)| text.0.clone());
        assert_eq!(
            paused_line.as_deref(),
            Some("Pitch 1 of 10  |  Score 0  |  HR 0")
        );
    }
}
