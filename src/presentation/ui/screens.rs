//! Menu screens: title, paused, results, and load failure.
//!
//! Each screen is one full-screen backdrop holding a centered panel built from the shared menu
//! frame. Every panel is spawned once and shown or hidden as the [`UiScreen`] changes, so a theme
//! or size switch restyles it in place. Text that depends on the round lives in pure functions
//! below so it can be tested without a window.

use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::input::touch::Touches;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

use super::roles::{FaceRole, SpaceSize, SpacingRole, SurfaceRole, TextRole, TextTone};
use super::settings::SettingRow;
use super::widgets::{self, FocusOrder, FocusScope, Focusable, TableCell};
use super::{
    SettingsOverlay, UiScreen, hit_type_text, input_map::UiAction, load_timing_text, outcome_text,
    timing_text, ui_screen, zone_text,
};
use bevy::window::PrimaryWindow;

use crate::app::{Initialization, Outcome, PresentationSnapshot, SwingLogEntry};
use crate::game::hitting::LoadTiming;
use crate::game::pitching::Difficulty;
use crate::platform::persistence::{PlayerSettings, StorageStatus, TouchZones};
use crate::presentation::theme::{TimingKind, TypeSize, zones};
use crate::presentation::touch::InputMode;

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
/// Marks the load of a sweet spot in the results table (`Perfect*`).
pub const SWEET_SPOT_MARK: &str = "*";

/// Menus draw above the HUD so the paused scoreboard sits under the dim.
const MENU_LAYER: i32 = 1;
/// The rotate overlay covers every screen, menus included.
const OVERLAY_LAYER: i32 = MENU_LAYER + 1;

pub const ROTATE_HEADING: &str = "Rotate your device";
pub const ROTATE_LINE: &str = "Derby plays in landscape.";

/// The full-screen rotate overlay (contracts/touch-ui.md `Rotate overlay`).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct RotateOverlay;

/// The room beside a [`CompactPart::SpaceAfter`] or [`CompactPart::SpaceBefore`], in logical pixels.
const COMPACT_SPACE_PX: f32 = 16.0;

/// A node whose arrangement changes on short screens (contracts/touch-ui.md `Compact layout`).
/// Desktop windows are never short, so the normal arrangement is the spec 005 layout.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompactPart {
    /// Stacks its children normally and puts them side by side when compact.
    SideBySide,
    /// Room after a part of a [`CompactPart::SideBySide`] group, so its neighbour reads apart.
    SpaceAfter,
    /// The same, before it.
    SpaceBefore,
    /// A row of buttons normally, a column when compact.
    StackedActions,
    /// Full width normally; shares the row equally when compact.
    Half,
    /// The title's parts: one column normally, a two-column grid when compact.
    TitleGrid,
    /// The title's controls list: beside the other parts, over the full height, when compact.
    TitleList,
    /// A title part in the grid's second column, in this row, when compact.
    TitleSide(i16),
}

/// Puts a node in a grid's `column`. A node whose parent is not a grid ignores it.
fn place(node: &mut Mut<Node>, column: i16, row: GridPlacement) {
    let column = GridPlacement::start(column);
    if node.grid_column != column || node.grid_row != row {
        node.grid_column = column;
        node.grid_row = row;
    }
}

impl CompactPart {
    fn arrange(self, node: &mut Mut<Node>, compact: bool) {
        match self {
            CompactPart::SideBySide | CompactPart::StackedActions => {
                let side_by_side = (self == CompactPart::SideBySide) == compact;
                let direction = if side_by_side {
                    FlexDirection::Row
                } else {
                    FlexDirection::Column
                };
                if node.flex_direction != direction {
                    node.flex_direction = direction;
                }
            }
            CompactPart::SpaceAfter | CompactPart::SpaceBefore => {
                let space = Val::Px(if compact { COMPACT_SPACE_PX } else { 0.0 });
                let margin = if self == CompactPart::SpaceAfter {
                    UiRect::right(space)
                } else {
                    UiRect::left(space)
                };
                if node.margin != margin {
                    node.margin = margin;
                }
            }
            CompactPart::Half => {
                let (width, grow, basis) = if compact {
                    (Val::Auto, 1.0, Val::ZERO)
                } else {
                    (Val::Percent(zones::FULL), 0.0, Val::Auto)
                };
                if node.width != width || node.flex_grow != grow || node.flex_basis != basis {
                    node.width = width;
                    node.flex_grow = grow;
                    node.flex_basis = basis;
                }
            }
            CompactPart::TitleGrid => {
                let display = if compact {
                    Display::Grid
                } else {
                    Display::Flex
                };
                if node.display != display {
                    node.display = display;
                }
            }
            CompactPart::TitleList => place(node, 1, GridPlacement::span(2)),
            CompactPart::TitleSide(row) => place(node, 2, GridPlacement::start(row)),
        }
    }
}

/// A menu area that scrolls when the screen is too short for it (the Results tables on a phone),
/// so the panel's heading and buttons always stay on screen. Drag it, or use the mouse wheel.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuScroll;

/// Logical pixels one wheel line scrolls.
const SCROLL_LINE_PX: f32 = 24.0;

/// The root backdrop of one menu screen.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuScreen(pub UiScreen);

/// A menu text that depends on the round or on the stored best.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenField {
    /// What the picked mode is like.
    TitleMode,
    TitleBest,
    PausedLine,
    ResultsHeading,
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

/// A best score and the mode it was made in.
fn best_text(difficulty: Difficulty, best: u32) -> String {
    format!("{} best: {best}", difficulty.name())
}

pub fn paused_line(snapshot: &PresentationSnapshot) -> String {
    format!(
        "Swing {} of {}  |  Score {}  |  HR {}",
        snapshot.swing_number, snapshot.swing_limit, snapshot.score, snapshot.home_runs
    )
}

/// The text a field shows, or `None` when it is hidden.
pub fn field_text(
    field: ScreenField,
    snapshot: &PresentationSnapshot,
    storage_available: bool,
) -> Option<String> {
    match field {
        ScreenField::TitleMode => Some(snapshot.difficulty.title_line().to_owned()),
        ScreenField::TitleBest => snapshot
            .local_best_score
            .filter(|_| storage_available)
            .map(|best| best_text(snapshot.difficulty, best)),
        ScreenField::ResultsHeading => {
            Some(format!("{RESULTS_HEADING}: {}", snapshot.difficulty.name()))
        }
        ScreenField::PausedLine => Some(paused_line(snapshot)),
        ScreenField::ResultsScore => Some(snapshot.score.to_string()),
        ScreenField::ResultsHomeRuns => Some(format!("Home runs: {}", snapshot.home_runs)),
        ScreenField::ResultsLongest => {
            Some(format!("Longest hit: {} ft", snapshot.longest_hit_feet))
        }
        ScreenField::ResultsBest => match record_line(snapshot, storage_available) {
            RecordLine::Best(best) => Some(best_text(snapshot.difficulty, best)),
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
            ("H", "Camera height"),
        ],
        UiScreen::Paused => &[
            ("Space / Click", "Swing"),
            ("Esc / Enter", "Resume"),
            ("R", "Restart"),
            ("M", "Mute"),
            ("V", "Reduced motion"),
            ("C", "Camera view"),
            ("H", "Camera height"),
        ],
        _ => &[],
    }
}

/// What the Settings rows replace (M, V, C and H) in the touch lists.
const TOUCH_SETTINGS_LINE: &str = "Sound, motion, camera, zones";

/// The title and paused lists while touch UI shows: the zones, the menu buttons, and Settings
/// (contracts/touch-ui.md `Touch wording`). Sides follow `zones`.
pub fn touch_controls_for(
    screen: UiScreen,
    zones: TouchZones,
) -> &'static [(&'static str, &'static str)] {
    match (screen, zones) {
        (UiScreen::Title, TouchZones::LeftLoads) => &[
            ("Right side", "Swing"),
            ("Hold left side", "Load"),
            ("Start", "Start"),
            ("Settings", TOUCH_SETTINGS_LINE),
        ],
        (UiScreen::Title, TouchZones::RightLoads) => &[
            ("Left side", "Swing"),
            ("Hold right side", "Load"),
            ("Start", "Start"),
            ("Settings", TOUCH_SETTINGS_LINE),
        ],
        (UiScreen::Paused, TouchZones::LeftLoads) => &[
            ("Right side", "Swing"),
            ("Hold left side", "Load"),
            ("Resume", "Resume"),
            ("Restart", "Restart"),
            ("Settings", TOUCH_SETTINGS_LINE),
        ],
        (UiScreen::Paused, TouchZones::RightLoads) => &[
            ("Left side", "Swing"),
            ("Hold right side", "Load"),
            ("Resume", "Resume"),
            ("Restart", "Restart"),
            ("Settings", TOUCH_SETTINGS_LINE),
        ],
        _ => &[],
    }
}

/// One of the two controls lists on a title or paused panel: the key list, or the touch list
/// that replaces it while touch UI shows.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControlsList {
    pub touch: bool,
}

/// The `index`th touch-list entry of `screen`: its "keys" text follows `TouchZones`.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct TouchControlsKeys {
    pub screen: UiScreen,
    pub index: usize,
}

/// One results table row: its cell texts and the timing color of the timing cell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultsRow {
    pub cells: [String; RESULTS_COLUMN_COUNT],
    pub timing: Option<TimingKind>,
}

/// The Hit column: the hit type, home run, foul, or a dash for a miss.
fn hit_cell(entry: &SwingLogEntry) -> &'static str {
    match entry.outcome {
        Outcome::Miss => MISSING_DISTANCE,
        Outcome::Foul | Outcome::HomeRun => outcome_text(entry.outcome),
        Outcome::InPlay => entry.hit_type.map_or(MISSING_DISTANCE, hit_type_text),
    }
}

/// The Load column: how the load was timed, with `Perfect*` for a sweet spot, which only a
/// perfect load earns (spec 007 FR-012).
fn load_cell(entry: &SwingLogEntry) -> String {
    let load = load_timing_text(entry.load_timing);
    if entry.sweet_spot && entry.load_timing == LoadTiming::Perfect {
        format!("{load}{SWEET_SPOT_MARK}")
    } else {
        load.to_owned()
    }
}

fn results_row(swing: usize, entry: Option<&SwingLogEntry>) -> ResultsRow {
    let Some(entry) = entry else {
        let mut cells: [String; RESULTS_COLUMN_COUNT] =
            std::array::from_fn(|_| MISSING_DISTANCE.to_owned());
        cells[0] = swing.to_string();
        return ResultsRow {
            cells,
            timing: None,
        };
    };
    let distance = if entry.outcome == Outcome::Miss {
        MISSING_DISTANCE.to_owned()
    } else {
        format!("{} ft", entry.distance_feet)
    };
    ResultsRow {
        cells: [
            entry.swing_number.to_string(),
            timing_text(entry.timing).to_owned(),
            hit_cell(entry).to_owned(),
            entry.zone.map_or(MISSING_DISTANCE, zone_text).to_owned(),
            load_cell(entry),
            distance,
            format!("+{}", entry.points),
        ],
        timing: Some(TimingKind::of(entry.timing, entry.outcome)),
    }
}

/// Always ten rows, in swing order; swings not in the log show blanks.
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
                    // Never taller than the screen; a `MenuScroll` area gives way instead.
                    max_height: Val::Percent(zones::FULL),
                    ..default()
                },
            )
            .with_children(|panel| {
                let mut heading = widgets::text(
                    panel,
                    heading,
                    TextRole::new(TypeSize::Heading, heading_tone, FaceRole::Heading),
                );
                if screen == UiScreen::Results {
                    heading.insert(ScreenField::ResultsHeading);
                }
                body(panel);
            });
        });
}

/// A row of buttons; the first action is primary, the rest secondary.
pub(super) fn action_row<'a>(
    parent: &'a mut ChildSpawnerCommands,
    actions: &[(&str, UiAction)],
) -> EntityCommands<'a> {
    let mut row = widgets::panel(
        parent,
        SurfaceRole::Clear,
        SpacingRole::padded(SpaceSize::Sm, SpaceSize::Md),
        Node {
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::Center,
            ..default()
        },
    );
    row.with_children(|row| {
        for (index, (label, action)) in actions.iter().enumerate() {
            if index == 0 {
                widgets::primary_button(row, *label, *action);
            } else {
                widgets::secondary_button(row, *label, *action);
            }
        }
    });
    row
}

/// A [`CompactPart::SideBySide`] group with the panel's gap, so in the normal arrangement it lays
/// out exactly like its children placed in the panel directly.
fn side_by_side<'a>(
    parent: &'a mut ChildSpawnerCommands,
    gap: SpaceSize,
    align_items: AlignItems,
) -> EntityCommands<'a> {
    let mut group = widgets::panel(
        parent,
        SurfaceRole::Clear,
        SpacingRole::gap(gap),
        Node {
            flex_direction: FlexDirection::Column,
            align_items,
            width: Val::Percent(zones::FULL),
            ..default()
        },
    );
    group.insert(CompactPart::SideBySide);
    group
}

/// A [`CompactPart::Half`] column inside a [`side_by_side`] group.
fn half<'a>(
    parent: &'a mut ChildSpawnerCommands,
    gap: SpaceSize,
    align_items: AlignItems,
) -> EntityCommands<'a> {
    let mut column = widgets::panel(
        parent,
        SurfaceRole::Clear,
        SpacingRole::gap(gap),
        Node {
            flex_direction: FlexDirection::Column,
            align_items,
            width: Val::Percent(zones::FULL),
            ..default()
        },
    );
    column.insert(CompactPart::Half);
    column
}

fn field(parent: &mut ChildSpawnerCommands, field: ScreenField, role: TextRole) {
    widgets::text(parent, "", role).insert(field);
}

/// The controls lists' two columns, actions then keys, from the left. Both are as wide as their
/// words need; on a compact screen the actions take only their longest word, so the keys keep the
/// rest and a long action wraps instead.
fn list_columns(compact: bool) -> Vec<RepeatedGridTrack> {
    let actions = if compact {
        GridTrack::min_content()
    } else {
        GridTrack::auto()
    };
    vec![actions, GridTrack::auto()]
}

/// The key list, and the touch list in its place (hidden until touch UI shows).
fn controls_list(parent: &mut ChildSpawnerCommands, screen: UiScreen) {
    for touch in [false, true] {
        let entries = if touch {
            touch_controls_for(screen, TouchZones::default())
        } else {
            controls_for(screen)
        };
        // Two columns, actions then keys: each key starts just past the widest action, so the
        // keys line up (spec 011 FR-017). The texts stay key then action in the tree.
        widgets::panel(
            parent,
            SurfaceRole::Raised,
            SpacingRole::padded(SpaceSize::Md, SpaceSize::Xs).with_column_gap(SpaceSize::Md),
            Node {
                display: if touch { Display::None } else { Display::Grid },
                grid_template_columns: list_columns(false),
                justify_content: JustifyContent::Start,
                align_items: AlignItems::Start,
                width: Val::Percent(zones::FULL),
                ..default()
            },
        )
        .insert(ControlsList { touch })
        .with_children(|list| {
            for (index, (keys, action)) in entries.iter().enumerate() {
                let line = GridPlacement::start(index as i16 + 1);
                let mut keys = widgets::text(list, *keys, TextRole::body(TextTone::Accent));
                keys.insert(Node {
                    grid_row: line,
                    grid_column: GridPlacement::start(2),
                    ..default()
                });
                if touch {
                    keys.insert(TouchControlsKeys { screen, index });
                }
                widgets::text(list, *action, TextRole::body(TextTone::Primary)).insert(Node {
                    grid_row: line,
                    grid_column: GridPlacement::start(1),
                    ..default()
                });
            }
        });
    }
}

fn spawn_title(commands: &mut Commands) {
    menu_frame(
        commands,
        UiScreen::Title,
        TITLE_HEADING,
        TextTone::Primary,
        zones::MENU_PANEL_MAX_WIDTH_PX,
        |panel| {
            // Compact: the controls list on the left, and the mode and the buttons on the right.
            widgets::panel(
                panel,
                SurfaceRole::Clear,
                SpacingRole::gap(SpaceSize::Md),
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    // Equal, so the picker stays put whatever its mode's line says.
                    grid_template_columns: vec![GridTrack::flex(1.0); 2],
                    width: Val::Percent(zones::FULL),
                    ..default()
                },
            )
            .insert(CompactPart::TitleGrid)
            .with_children(|body| {
                mode_picker(body);
                title_part(body, SpaceSize::Md)
                    .insert(CompactPart::TitleList)
                    .with_children(|list| {
                        controls_list(list, UiScreen::Title);
                        widgets::text(list, SCORING_RULE, TextRole::body(TextTone::Muted));
                    });
                title_part(body, SpaceSize::Md)
                    .insert(CompactPart::TitleSide(2))
                    .with_children(|side| {
                        action_row(
                            side,
                            &[
                                ("Start", UiAction::Start),
                                ("Settings", UiAction::OpenSettings),
                            ],
                        )
                        .insert(CompactPart::StackedActions);
                    });
            });
        },
    );
}

/// A full-width centered column of the title.
fn title_part<'a>(parent: &'a mut ChildSpawnerCommands, gap: SpaceSize) -> EntityCommands<'a> {
    widgets::panel(
        parent,
        SurfaceRole::Clear,
        SpacingRole::gap(gap),
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            width: Val::Percent(zones::FULL),
            ..default()
        },
    )
}

/// The `< Starter >` picker, what the mode is like, and its best score (spec 008
/// contracts/round-and-modes.md `Title picker`).
fn mode_picker(parent: &mut ChildSpawnerCommands) {
    title_part(parent, SpaceSize::Xs)
        .insert(CompactPart::TitleSide(1))
        .with_children(|mode| {
            widgets::stepper(
                mode,
                SettingRow::Difficulty,
                "",
                zones::MODE_VALUE_MIN_WIDTH_PX,
            );
            field(
                mode,
                ScreenField::TitleMode,
                TextRole::new(TypeSize::Caption, TextTone::Muted, FaceRole::Body),
            );
            field(
                mode,
                ScreenField::TitleBest,
                // Body size keeps the line clear of the list on a phone in the wide pixel face.
                TextRole::new(TypeSize::Body, TextTone::Accent, FaceRole::Numeral),
            );
        });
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
            // Compact: the buttons beside the controls list.
            side_by_side(panel, SpaceSize::Md, AlignItems::Center).with_children(|body| {
                half(body, SpaceSize::Md, AlignItems::Center).with_children(|list| {
                    controls_list(list, UiScreen::Paused);
                });
                action_row(
                    body,
                    &[
                        ("Resume", UiAction::Resume),
                        ("Restart", UiAction::Restart),
                        ("Settings", UiAction::OpenSettings),
                        ("Title", UiAction::Title),
                    ],
                )
                .insert(CompactPart::StackedActions);
            });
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

fn results_header<'a>(table: &'a mut ChildSpawnerCommands) -> EntityCommands<'a> {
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
    widgets::table_row(table, header, false)
}

/// The 10 swings in one full-width table on every screen. Two half-width tables side by side
/// (spec 006 as first built) left the columns too narrow on a phone: headers and cells ran into
/// each other. On a short screen the table scrolls instead, inside the results area.
fn results_table(parent: &mut ChildSpawnerCommands) {
    widgets::panel(
        parent,
        SurfaceRole::Clear,
        SpacingRole::gap(SpaceSize::Xs),
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Stretch,
            width: Val::Percent(zones::FULL),
            ..default()
        },
    )
    .with_children(|table| {
        results_header(table);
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
            widgets::table_row(table, cells, row.is_multiple_of(2));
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
                    // On a short screen this area shrinks and scrolls; the buttons below stay.
                    min_height: Val::ZERO,
                    flex_shrink: 1.0,
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
            )
            .insert((MenuScroll, ScrollPosition::default()))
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

fn spawn_rotate_overlay(commands: &mut Commands) {
    commands
        .spawn((
            RotateOverlay,
            SurfaceRole::Surface,
            SpacingRole::padded(SpaceSize::Xl, SpaceSize::Md),
            GlobalZIndex(OVERLAY_LAYER),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(zones::FULL),
                height: Val::Percent(zones::FULL),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                display: Display::None,
                ..default()
            },
            BackgroundColor::default(),
            BorderColor::default(),
        ))
        .with_children(|overlay| {
            widgets::text(
                overlay,
                ROTATE_HEADING,
                TextRole::new(TypeSize::Heading, TextTone::Primary, FaceRole::Heading),
            )
            .insert(TextLayout::new(Justify::Center, LineBreak::WordBoundary));
            widgets::text(overlay, ROTATE_LINE, TextRole::body(TextTone::Primary))
                .insert(TextLayout::new(Justify::Center, LineBreak::WordBoundary));
        });
}

pub fn spawn_screens(mut commands: Commands) {
    spawn_title(&mut commands);
    spawn_paused(&mut commands);
    spawn_results(&mut commands);
    spawn_load_failure(&mut commands);
    spawn_rotate_overlay(&mut commands);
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

/// Picks the normal or compact arrangement from the window height (`compact`), switching when it
/// crosses 540 logical pixels.
pub fn apply_compact_layout(
    windows: Query<&Window, With<PrimaryWindow>>,
    mut parts: Query<(&CompactPart, &mut Node)>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    if window.height() <= 0.0 {
        return;
    }
    let compact = super::compact(window.height());
    for (part, mut node) in &mut parts {
        part.arrange(&mut node, compact);
    }
}

/// Shows the touch list in place of the key list while touch UI shows, with sides from
/// `TouchZones`; the key list comes back without touch UI.
pub fn update_controls_lists(
    mode: Option<Res<InputMode>>,
    settings: Res<PlayerSettings>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut lists: Query<(&ControlsList, &mut Node)>,
    mut keys: Query<(&TouchControlsKeys, &mut Text)>,
) {
    let touch_ui = mode.is_some_and(|mode| mode.touch_controls());
    let columns = list_columns(
        windows
            .single()
            .is_ok_and(|window| super::compact(window.height())),
    );
    for (list, mut node) in &mut lists {
        if node.grid_template_columns != columns {
            node.grid_template_columns = columns.clone();
        }
        // A shown list is a grid, actions then keys (spec 011 FR-017).
        let display = if list.touch == touch_ui {
            Display::Grid
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
    if !touch_ui {
        return;
    }
    for (entry, mut text) in &mut keys {
        let Some((value, _)) =
            touch_controls_for(entry.screen, settings.touch_zones).get(entry.index)
        else {
            continue;
        };
        if text.0 != *value {
            text.0 = (*value).to_owned();
        }
    }
}

/// Scrolls a [`MenuScroll`] area by a finger dragged from inside it or by the mouse wheel over
/// it, starting from the position the layout last drew (which it clamps to the content), and
/// back to the top whenever it is not laid out. Each finger's last height is kept here: Bevy's
/// `Touch::delta` repeats while a finger rests, since it only updates on frames with touch events.
pub fn scroll_menus(
    touches: Option<Res<Touches>>,
    wheel: Option<Res<AccumulatedMouseScroll>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut last_heights: Local<HashMap<u64, f32>>,
    mut areas: Query<
        (
            &ComputedNode,
            &UiGlobalTransform,
            &InheritedVisibility,
            &mut ScrollPosition,
        ),
        With<MenuScroll>,
    >,
) {
    let window = windows.iter().next();
    let cursor = window.and_then(Window::physical_cursor_position);
    // Touches are logical pixels; the hit test is physical, as for the cursor.
    let scale = window.map_or(1.0, Window::scale_factor);
    let wheel_moved = wheel.as_deref().map_or(0.0, |wheel| match wheel.unit {
        MouseScrollUnit::Line => wheel.delta.y * SCROLL_LINE_PX,
        MouseScrollUnit::Pixel => wheel.delta.y,
    });
    // How far each finger moved up or down since last frame.
    let mut fingers: Vec<(Vec2, f32)> = Vec::new();
    if let Some(touches) = touches.as_deref() {
        last_heights.retain(|id, _| touches.get_pressed(*id).is_some());
        for touch in touches.iter() {
            let height = touch.position().y;
            let last = last_heights
                .insert(touch.id(), height)
                .unwrap_or(touch.start_position().y);
            fingers.push((touch.start_position() * scale, height - last));
        }
    } else {
        last_heights.clear();
    }
    for (computed, transform, visibility, mut scroll) in &mut areas {
        if computed.size().y <= 0.0 {
            if scroll.0 != Vec2::ZERO {
                scroll.0 = Vec2::ZERO;
            }
            continue;
        }
        let hit = |point: Vec2| widgets::is_hit(computed, transform, visibility, Some(point));
        let dragged: f32 = fingers
            .iter()
            .filter(|(start, _)| hit(*start))
            .map(|(_, moved)| moved)
            .sum();
        let wheeled = if cursor.is_some_and(hit) {
            wheel_moved
        } else {
            0.0
        };
        let change = dragged + wheeled;
        if change == 0.0 {
            continue;
        }
        // Moving the finger or wheel up shows what is further down.
        let shown = computed.scroll_position.y * computed.inverse_scale_factor;
        scroll.0.y = (shown - change).max(0.0);
    }
}

/// Shows the rotate overlay while a phone or tablet is held upright.
pub fn update_rotate_overlay(
    mode: Option<Res<InputMode>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut overlays: Query<&mut Node, With<RotateOverlay>>,
) {
    let shown = super::overlay_shown(mode.as_deref(), &windows);
    for mut node in &mut overlays {
        set_display(&mut node, shown);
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
    use crate::app::{AssetsReady, GameRulesSet};
    use crate::app::{Outcome, PresentationSnapshot, SwingLogEntry};
    use crate::game::StartRound;
    use crate::game::hitting::LoadTiming;
    use crate::game::state::RoundState;
    use crate::game::swing::TimingClass;
    use crate::presentation::theme::TimingKind;
    use crate::presentation::ui::UiScreen;
    use crate::presentation::ui::input_map::UiAction;
    use crate::presentation::ui::widgets::UiButton;

    fn entry(pitch: u32, timing: TimingClass, outcome: Outcome, feet: u32) -> SwingLogEntry {
        SwingLogEntry {
            swing_number: pitch,
            timing,
            outcome,
            distance_feet: feet,
            points: if outcome == Outcome::Miss {
                0
            } else {
                feet / 4
            },
            contact_offset: 0,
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

    const TITLE_FIELDS: [ScreenField; 2] = [ScreenField::TitleMode, ScreenField::TitleBest];

    #[test]
    fn title_shows_no_last_swing_details() {
        let log = full_round();
        let snapshot = PresentationSnapshot {
            swing_number: 10,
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
    fn the_title_and_pause_controls_list_c_and_h_for_the_camera_after_v() {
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
            assert_eq!(
                controls.get(v + 2),
                Some(&("H", "Camera height")),
                "{screen:?}"
            );
            assert_eq!(controls.len(), v + 3, "{screen:?}: nothing after it");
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
            Some("Starter best: 1880")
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
            Some("Starter best: 2400")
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
                assert_eq!(row.cells[0], (index + 1).to_string(), "swing order");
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
            (LoadTiming::Tap, "Tap"),
            (LoadTiming::Perfect, "Perfect"),
            (LoadTiming::Over, "Over"),
            (LoadTiming::Crush, "Crush"),
        ] {
            assert_eq!(
                row(fair(HitType::FlyBall, FieldZone::Center, load))[4],
                text
            );
        }

        let sweet_spot = SwingLogEntry {
            sweet_spot: true,
            outcome: Outcome::HomeRun,
            ..fair(
                HitType::FlyBall,
                FieldZone::RightCenter,
                LoadTiming::Perfect,
            )
        };
        let cells = row(sweet_spot);
        assert_eq!(cells[2], "Home run");
        assert_eq!(cells[4], "Perfect*", "a sweet spot is marked");
        // Only a perfect swing earns the mark (FR-012); every other kind reads as its word.
        for (load, text) in [
            (LoadTiming::None, "None"),
            (LoadTiming::Tap, "Tap"),
            (LoadTiming::Over, "Over"),
            (LoadTiming::Crush, "Crush"),
        ] {
            let marked = SwingLogEntry {
                load_timing: load,
                ..sweet_spot
            };
            assert_eq!(row(marked)[4], text, "{load:?}");
        }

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

        let miss = entry(4, TimingClass::Miss, Outcome::Miss, 0);
        assert_eq!(
            row(miss),
            ["4", "Miss", "-", "-", "None", "-", "+0"].map(String::from)
        );
    }

    #[test]
    fn swings_not_taken_show_dashes_in_every_column() {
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
            Some("Swing 1 of 10  |  Score 0  |  HR 0")
        );
    }

    // --- Spec 006 US1: compact layout (T014) ------------------------------------------------

    use bevy::window::{PrimaryWindow, WindowResolution};

    use super::{CompactPart, ROTATE_HEADING, ROTATE_LINE, RotateOverlay, apply_compact_layout};
    use crate::presentation::ui::compact;

    #[test]
    fn compact_is_only_below_540_logical_pixels() {
        for height in [300.0, 360.0, 390.0, 539.9] {
            assert!(compact(height), "{height}");
        }
        for height in [540.0, 720.0, 768.0, 1080.0] {
            assert!(!compact(height), "{height}");
        }
    }

    fn window(width: u32, height: u32) -> (Window, PrimaryWindow) {
        (
            Window {
                resolution: WindowResolution::new(width, height),
                ..default()
            },
            PrimaryWindow,
        )
    }

    /// `root`'s descendants, depth first.
    fn descendants(world: &World, root: Entity) -> Vec<Entity> {
        let mut found = Vec::new();
        let mut stack = vec![root];
        while let Some(entity) = stack.pop() {
            if entity != root {
                found.push(entity);
            }
            if let Some(children) = world.get::<Children>(entity) {
                stack.extend(children.iter().rev());
            }
        }
        found
    }

    /// Every compact part on `screen`'s panel, with its node.
    fn compact_parts(app: &mut App, screen: UiScreen) -> Vec<(CompactPart, Node)> {
        let world = app.world_mut();
        let root = world
            .query::<(Entity, &MenuScreen)>()
            .iter(world)
            .find(|(_, menu)| menu.0 == screen)
            .map(|(entity, _)| entity)
            .expect("the screen's panel");
        descendants(world, root)
            .into_iter()
            .filter_map(|entity| {
                let part = *world.get::<CompactPart>(entity)?;
                Some((part, world.get::<Node>(entity)?.clone()))
            })
            .collect()
    }

    fn layout_app(width: u32, height: u32) -> App {
        let mut app = App::new();
        app.add_systems(Startup, spawn_screens)
            .add_systems(Update, apply_compact_layout);
        app.world_mut().spawn(window(width, height));
        app.update();
        app
    }

    fn assert_arrangement(app: &mut App, screen: UiScreen, compact: bool, size: &str) {
        let parts = compact_parts(app, screen);
        assert!(
            parts
                .iter()
                .any(|(part, _)| matches!(part, CompactPart::SideBySide | CompactPart::TitleGrid)),
            "{screen:?} has a compact arrangement"
        );
        for (part, node) in parts {
            match part {
                CompactPart::SideBySide => {
                    let expected = if compact {
                        FlexDirection::Row
                    } else {
                        FlexDirection::Column
                    };
                    assert_eq!(node.flex_direction, expected, "{screen:?} {size}");
                }
                CompactPart::SpaceAfter | CompactPart::SpaceBefore => {
                    let spaced = node.margin.left != node.margin.right;
                    assert_eq!(spaced, compact, "{screen:?} {size}");
                }
                CompactPart::StackedActions => {
                    let expected = if compact {
                        FlexDirection::Column
                    } else {
                        FlexDirection::Row
                    };
                    assert_eq!(node.flex_direction, expected, "{screen:?} {size}");
                }
                CompactPart::Half => {
                    let expected = if compact {
                        Val::Auto
                    } else {
                        Val::Percent(crate::presentation::theme::zones::FULL)
                    };
                    assert_eq!(node.width, expected, "{screen:?} {size}");
                }
                CompactPart::TitleGrid => {
                    let expected = if compact {
                        Display::Grid
                    } else {
                        Display::Flex
                    };
                    assert_eq!(node.display, expected, "{screen:?} {size}");
                }
                // Where they sit matters only in the grid.
                CompactPart::TitleList | CompactPart::TitleSide(_) => {}
            }
        }
    }

    #[test]
    fn the_title_uses_the_compact_arrangement_only_on_short_screens() {
        for (width, height) in [(740, 360), (844, 390)] {
            let mut app = layout_app(width, height);
            assert_arrangement(
                &mut app,
                UiScreen::Title,
                true,
                &format!("{width}x{height}"),
            );
        }
        for (width, height) in [(960, 540), (1024, 768), (1280, 720), (1920, 1080)] {
            let mut app = layout_app(width, height);
            assert_arrangement(
                &mut app,
                UiScreen::Title,
                false,
                &format!("{width}x{height}"),
            );
        }
    }

    #[test]
    fn the_arrangement_switches_when_the_height_crosses_540() {
        let mut app = layout_app(960, 540);
        assert_arrangement(&mut app, UiScreen::Title, false, "960x540");
        let world = app.world_mut();
        let mut windows = world.query::<&mut Window>();
        windows
            .single_mut(world)
            .unwrap()
            .resolution
            .set(960.0, 500.0);
        app.update();
        assert_arrangement(&mut app, UiScreen::Title, true, "960x500");
        let world = app.world_mut();
        let mut windows = world.query::<&mut Window>();
        windows
            .single_mut(world)
            .unwrap()
            .resolution
            .set(960.0, 600.0);
        app.update();
        assert_arrangement(&mut app, UiScreen::Title, false, "960x600");
    }

    #[test]
    fn the_results_keep_one_full_width_table_of_ten_rows_on_every_screen() {
        // Two half-width tables were too narrow on a phone: the headers ran into each other.
        for (width, height) in [(740, 360), (844, 390), (960, 540), (1280, 720)] {
            let mut app = layout_app(width, height);
            assert!(
                compact_parts(&mut app, UiScreen::Results).is_empty(),
                "{width}x{height}: Results has no compact arrangement"
            );
            let world = app.world_mut();
            let mut rows: Vec<usize> = world
                .query::<&ResultsCell>()
                .iter(world)
                .filter(|cell| cell.column == 0)
                .map(|cell| cell.row)
                .collect();
            rows.sort_unstable();
            assert_eq!(
                rows,
                (0..RESULTS_ROWS).collect::<Vec<_>>(),
                "{width}x{height}"
            );
            let headers = world
                .query::<&Text>()
                .iter(world)
                .filter(|text| text.0 == RESULTS_HEADER[1])
                .count();
            assert_eq!(headers, 1, "{width}x{height}: one header row");
        }
    }

    // --- Spec 006 US1: rotate overlay (T015) ------------------------------------------------

    use crate::app::{RuleClock, build_app};
    use crate::game::{SuspendRequested, SwingRequested};
    use crate::presentation::input::GameplayInputPlugin;
    use crate::presentation::touch::{InputMode, TouchPlugin, test_input};
    use crate::presentation::ui::GameplayUiPlugin;

    #[derive(Resource, Default)]
    struct Counts {
        suspends: usize,
        swings: usize,
    }

    fn count(
        mut suspends: MessageReader<SuspendRequested>,
        mut swings: MessageReader<SwingRequested>,
        mut counts: ResMut<Counts>,
    ) {
        counts.suspends += suspends.read().count();
        counts.swings += swings.read().count();
    }

    fn overlay_app(touch_primary: bool, width: u32, height: u32) -> App {
        let mut app = build_app();
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<UiScale>()
            .init_resource::<Counts>()
            .add_plugins((GameplayInputPlugin, TouchPlugin, GameplayUiPlugin))
            .insert_resource(InputMode::new(touch_primary))
            .add_systems(Update, count.after(GameRulesSet));
        test_input::add_touch_input(&mut app);
        app.world_mut().spawn(window(width, height));
        app
    }

    fn overlay_shown(app: &mut App) -> bool {
        let world = app.world_mut();
        world
            .query_filtered::<&Node, With<RotateOverlay>>()
            .single(world)
            .expect("one rotate overlay")
            .display
            != Display::None
    }

    fn resize(app: &mut App, width: f32, height: f32) {
        let world = app.world_mut();
        let mut windows = world.query::<&mut Window>();
        windows
            .single_mut(world)
            .unwrap()
            .resolution
            .set(width, height);
    }

    fn round_state(app: &App) -> RoundState {
        app.world().resource::<crate::app::Initialization>().state()
    }

    fn counts(app: &App) -> (usize, usize) {
        let counts = app.world().resource::<Counts>();
        (counts.suspends, counts.swings)
    }

    fn press(app: &mut App, key: KeyCode) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(key);
        app.update();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release_all();
        keys.clear();
    }

    #[test]
    fn the_overlay_says_to_rotate() {
        let mut app = overlay_app(true, 390, 844);
        app.update();
        let world = app.world_mut();
        let overlay = world
            .query_filtered::<Entity, With<RotateOverlay>>()
            .single(world)
            .unwrap();
        let texts: Vec<String> = descendants(world, overlay)
            .into_iter()
            .filter_map(|entity| world.get::<Text>(entity).map(|text| text.0.clone()))
            .collect();
        assert_eq!(texts, [ROTATE_HEADING, ROTATE_LINE]);
        assert_eq!(ROTATE_HEADING, "Rotate your device");
        assert_eq!(ROTATE_LINE, "Derby plays in landscape.");
    }

    #[test]
    fn a_phone_opened_in_portrait_shows_the_overlay_from_the_first_frame() {
        let mut app = overlay_app(true, 390, 844);
        app.update();
        assert!(overlay_shown(&mut app), "loading");
        app.world_mut().write_message(AssetsReady);
        app.update();
        assert_eq!(round_state(&app), RoundState::Title);
        assert!(overlay_shown(&mut app), "over the title");
    }

    #[test]
    fn a_desktop_window_of_any_shape_never_shows_the_overlay() {
        for (width, height) in [(500, 1000), (960, 540), (600, 600)] {
            let mut app = overlay_app(false, width, height);
            app.update();
            assert!(!overlay_shown(&mut app), "{width}x{height}");
            // Even after a touch on a touchscreen laptop.
            test_input::start(&mut app, 1, Vec2::new(10.0, 10.0));
            app.update();
            assert!(app.world().resource::<InputMode>().touch_controls());
            assert!(!overlay_shown(&mut app), "{width}x{height} after a touch");
        }
    }

    #[test]
    fn turning_to_portrait_mid_round_pauses_once_and_landscape_shows_the_pause_menu() {
        let mut app = overlay_app(true, 844, 390);
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();
        while round_state(&app) != RoundState::PitchInFlight {
            app.world_mut().run_schedule(FixedUpdate);
        }
        app.update();
        assert!(!overlay_shown(&mut app));
        assert_eq!(counts(&app).0, 0);

        resize(&mut app, 390.0, 844.0);
        app.update();
        assert!(overlay_shown(&mut app));
        assert_eq!(round_state(&app), RoundState::Paused);
        for _ in 0..5 {
            app.update();
        }
        assert_eq!(counts(&app).0, 1, "one suspend on entering portrait");

        resize(&mut app, 844.0, 390.0);
        app.update();
        assert!(!overlay_shown(&mut app));
        assert_eq!(round_state(&app), RoundState::Paused);
        assert!(
            shown_screens(&mut app).contains(&UiScreen::Paused),
            "the pause menu underneath"
        );
        assert_eq!(counts(&app).0, 1);
    }

    #[test]
    fn touch_mouse_and_keys_do_nothing_while_the_overlay_shows() {
        let mut app = overlay_app(true, 844, 390);
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();
        while round_state(&app) != RoundState::PitchInFlight {
            app.world_mut().run_schedule(FixedUpdate);
        }
        app.update();

        // Portrait arrives on the same frame as a Space swing and a swing-half touch.
        resize(&mut app, 390.0, 844.0);
        test_input::start(&mut app, 1, Vec2::new(300.0, 400.0));
        test_input::start(&mut app, 2, Vec2::new(100.0, 400.0));
        press(&mut app, KeyCode::Space);
        assert_eq!(counts(&app).1, 0, "no swing");
        assert_eq!(round_state(&app), RoundState::Paused);
        assert_eq!(
            app.world()
                .resource::<crate::presentation::input::LoadControl>()
                .started_step(),
            None,
            "no load"
        );

        // Escape and Enter would resume; a click on Resume would too.
        let step = app.world().resource::<RuleClock>().step();
        press(&mut app, KeyCode::Escape);
        press(&mut app, KeyCode::Enter);
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.world_mut()
            .write_message(crate::presentation::ui::input_map::UiActionRequested(
                UiAction::Resume,
            ));
        app.update();
        test_input::end(&mut app, 1, Vec2::new(300.0, 400.0));
        test_input::end(&mut app, 2, Vec2::new(100.0, 400.0));
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(round_state(&app), RoundState::Paused, "still paused");
        assert_eq!(app.world().resource::<RuleClock>().step(), step);
        assert_eq!(counts(&app).1, 0);
    }

    // --- Spec 006 US4: PC guards (T023) -----------------------------------------------------

    use crate::presentation::ui::test_support::{desktop_ui_app, shown};

    /// The title and pause controls lists for a keyboard, byte for byte. Written out here, not taken from
    /// `controls_for`, so a change to the keyboard wording fails this guard.
    /// Spec 009 adds H at the end.
    const KEY_TITLE_CONTROLS: [(&str, &str); 8] = [
        ("Space / Click", "Swing"),
        ("Esc", "Pause"),
        ("Enter", "Start"),
        ("R", "Restart"),
        ("M", "Mute"),
        ("V", "Reduced motion"),
        ("C", "Camera view"),
        ("H", "Camera height"),
    ];
    const KEY_PAUSE_CONTROLS: [(&str, &str); 7] = [
        ("Space / Click", "Swing"),
        ("Esc / Enter", "Resume"),
        ("R", "Restart"),
        ("M", "Mute"),
        ("V", "Reduced motion"),
        ("C", "Camera view"),
        ("H", "Camera height"),
    ];

    /// The shown texts on `screen`'s panel, in reading order.
    fn panel_texts(app: &mut App, screen: UiScreen) -> Vec<String> {
        let world = app.world_mut();
        let root = world
            .query::<(Entity, &MenuScreen)>()
            .iter(world)
            .find(|(_, menu)| menu.0 == screen)
            .map(|(entity, _)| entity)
            .expect("the screen's panel");
        descendants(world, root)
            .into_iter()
            .filter(|entity| shown(world, *entity))
            .filter_map(|entity| world.get::<Text>(entity).map(|text| text.0.clone()))
            .collect()
    }

    fn assert_lists(texts: &[String], expected: &[(&str, &str)], screen: UiScreen) {
        let flat: Vec<&str> = expected
            .iter()
            .flat_map(|(keys, action)| [*keys, *action])
            .collect();
        let found = texts
            .windows(flat.len())
            .any(|window| window.iter().map(String::as_str).eq(flat.iter().copied()));
        assert!(
            found,
            "{screen:?} lists {flat:?} in order; shown: {texts:?}"
        );
        for keys in [
            "Hold left side",
            "Right side",
            "Left side",
            "Hold right side",
        ] {
            assert!(
                !texts.iter().any(|text| text == keys),
                "{screen:?} shows touch wording {keys:?}"
            );
        }
    }

    #[test]
    fn without_touch_ui_the_title_and_pause_lists_read_exactly_as_the_contracts() {
        let mut app = desktop_ui_app(1280, 720);
        assert_eq!(round_state(&app), RoundState::Title);
        let title = panel_texts(&mut app, UiScreen::Title);
        assert_lists(&title, &KEY_TITLE_CONTROLS, UiScreen::Title);

        app.world_mut().write_message(StartRound);
        app.update();
        app.world_mut().write_message(crate::game::PauseRequested);
        app.update();
        app.update();
        assert_eq!(round_state(&app), RoundState::Paused);
        let paused = panel_texts(&mut app, UiScreen::Paused);
        assert_lists(&paused, &KEY_PAUSE_CONTROLS, UiScreen::Paused);
    }

    #[test]
    fn desktop_windows_never_use_any_compact_arrangement() {
        for (width, height) in [(960, 540), (1024, 768), (1280, 720), (1920, 1080)] {
            let mut app = desktop_ui_app(width, height);
            let world = app.world_mut();
            let parts: Vec<(CompactPart, Node)> = world
                .query::<(&CompactPart, &Node)>()
                .iter(world)
                .map(|(part, node)| (*part, node.clone()))
                .collect();
            assert!(!parts.is_empty(), "the screens have compact parts");
            for (part, node) in parts {
                let size = format!("{width}x{height} {part:?}");
                match part {
                    CompactPart::SideBySide => {
                        assert_eq!(node.flex_direction, FlexDirection::Column, "{size}");
                    }
                    CompactPart::SpaceAfter | CompactPart::SpaceBefore => {
                        assert_eq!(node.margin.left, node.margin.right, "{size}");
                    }
                    CompactPart::StackedActions => {
                        assert_eq!(node.flex_direction, FlexDirection::Row, "{size}");
                    }
                    CompactPart::Half => {
                        assert_eq!(
                            node.width,
                            Val::Percent(crate::presentation::theme::zones::FULL),
                            "{size}"
                        );
                    }
                    CompactPart::TitleGrid => {
                        assert_eq!(node.display, Display::Flex, "{size}");
                    }
                    CompactPart::TitleList | CompactPart::TitleSide(_) => {}
                }
            }
        }
    }

    // --- Spec 006 US3: touch wording, lists (T033) ------------------------------------------

    use super::touch_controls_for;
    use crate::platform::persistence::{PlayerSettings, TouchZones};
    use crate::presentation::ui::test_support::touch_ui_app;

    const TOUCH_TITLE_CONTROLS: [(&str, &str); 4] = [
        ("Right side", "Swing"),
        ("Hold left side", "Load"),
        ("Start", "Start"),
        ("Settings", "Sound, motion, camera, zones"),
    ];
    const TOUCH_PAUSE_CONTROLS: [(&str, &str); 5] = [
        ("Right side", "Swing"),
        ("Hold left side", "Load"),
        ("Resume", "Resume"),
        ("Restart", "Restart"),
        ("Settings", "Sound, motion, camera, zones"),
    ];

    /// `expected` with its sides swapped, as `RightLoads` reads.
    fn swapped(expected: &[(&'static str, &'static str)]) -> Vec<(&'static str, &'static str)> {
        expected
            .iter()
            .map(|(keys, action)| {
                let keys = match *keys {
                    "Right side" => "Left side",
                    "Hold left side" => "Hold right side",
                    other => other,
                };
                (keys, *action)
            })
            .collect()
    }

    fn assert_touch_list(texts: &[String], expected: &[(&str, &str)], screen: UiScreen) {
        let flat: Vec<&str> = expected
            .iter()
            .flat_map(|(keys, action)| [*keys, *action])
            .collect();
        let found = texts
            .windows(flat.len())
            .any(|window| window.iter().map(String::as_str).eq(flat.iter().copied()));
        assert!(found, "{screen:?} lists {flat:?}; shown: {texts:?}");
        for keys in ["Space / Click", "Esc", "Esc / Enter", "M", "V", "C", "H"] {
            assert!(
                !texts.iter().any(|text| text == keys),
                "{screen:?} still shows key {keys:?}"
            );
        }
    }

    #[test]
    fn touch_lists_name_the_zones_the_buttons_and_settings() {
        assert_eq!(
            touch_controls_for(UiScreen::Title, TouchZones::LeftLoads),
            TOUCH_TITLE_CONTROLS
        );
        assert_eq!(
            touch_controls_for(UiScreen::Paused, TouchZones::LeftLoads),
            TOUCH_PAUSE_CONTROLS
        );
        assert_eq!(
            touch_controls_for(UiScreen::Title, TouchZones::RightLoads),
            swapped(&TOUCH_TITLE_CONTROLS)
        );
        assert_eq!(
            touch_controls_for(UiScreen::Paused, TouchZones::RightLoads),
            swapped(&TOUCH_PAUSE_CONTROLS)
        );
        assert!(touch_controls_for(UiScreen::InRound, TouchZones::LeftLoads).is_empty());
    }

    #[test]
    fn with_touch_ui_the_title_and_pause_lists_use_touch_wording() {
        let mut app = touch_ui_app(844, 390);
        assert_eq!(round_state(&app), RoundState::Title);
        let title = panel_texts(&mut app, UiScreen::Title);
        assert_touch_list(&title, &TOUCH_TITLE_CONTROLS, UiScreen::Title);

        app.world_mut().write_message(StartRound);
        app.update();
        app.world_mut().write_message(crate::game::PauseRequested);
        app.update();
        app.update();
        assert_eq!(round_state(&app), RoundState::Paused);
        let paused = panel_texts(&mut app, UiScreen::Paused);
        assert_touch_list(&paused, &TOUCH_PAUSE_CONTROLS, UiScreen::Paused);

        app.world_mut().resource_mut::<PlayerSettings>().touch_zones = TouchZones::RightLoads;
        app.update();
        let paused = panel_texts(&mut app, UiScreen::Paused);
        assert_touch_list(&paused, &swapped(&TOUCH_PAUSE_CONTROLS), UiScreen::Paused);
    }

    #[test]
    fn a_touchscreen_laptop_lists_touch_wording_after_its_first_touch() {
        let mut app = desktop_ui_app(1280, 720);
        let title = panel_texts(&mut app, UiScreen::Title);
        assert_lists(&title, &KEY_TITLE_CONTROLS, UiScreen::Title);
        app.world_mut()
            .resource_mut::<crate::presentation::touch::InputMode>()
            .touch_seen = true;
        app.update();
        let title = panel_texts(&mut app, UiScreen::Title);
        assert_touch_list(&title, &TOUCH_TITLE_CONTROLS, UiScreen::Title);
    }

    // --- Spec 006 US3: compact Paused (T040) ------------------------------------------------

    #[test]
    fn paused_uses_the_compact_arrangement_only_on_short_screens() {
        for (width, height) in [(740, 360), (844, 390)] {
            let mut app = layout_app(width, height);
            assert_arrangement(
                &mut app,
                UiScreen::Paused,
                true,
                &format!("{width}x{height}"),
            );
        }
        for (width, height) in [(960, 540), (1024, 768), (1280, 720)] {
            let mut app = layout_app(width, height);
            assert_arrangement(
                &mut app,
                UiScreen::Paused,
                false,
                &format!("{width}x{height}"),
            );
        }
    }

    // --- Spec 006: Results fit a phone (buttons always on screen) ---------------------------

    use super::{MenuScroll, scroll_menus};
    use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};

    #[test]
    fn menu_panels_never_grow_past_the_screen_and_results_scroll_above_their_buttons() {
        let mut app = layout_app(780, 340);
        let world = app.world_mut();
        let roots: Vec<(Entity, UiScreen)> = world
            .query::<(Entity, &MenuScreen)>()
            .iter(world)
            .map(|(entity, menu)| (entity, menu.0))
            .collect();
        for (root, screen) in roots {
            let panel = world.get::<Children>(root).expect("a panel")[0];
            assert_eq!(
                world.get::<Node>(panel).unwrap().max_height,
                Val::Percent(crate::presentation::theme::zones::FULL),
                "{screen:?}"
            );
            if screen != UiScreen::Results {
                continue;
            }
            let areas: Vec<Entity> = descendants(world, root)
                .into_iter()
                .filter(|entity| world.get::<MenuScroll>(*entity).is_some())
                .collect();
            assert_eq!(areas.len(), 1, "one scrolling area");
            let area = world.get::<Node>(areas[0]).unwrap();
            assert_eq!(area.overflow, Overflow::scroll_y());
            assert_eq!(area.min_height, Val::ZERO, "it gives way first");
            let inside = descendants(world, areas[0]);
            assert!(
                inside
                    .iter()
                    .any(|entity| world.get::<ResultsCell>(*entity).is_some()),
                "the tables scroll"
            );
            let buttons: Vec<Entity> = descendants(world, root)
                .into_iter()
                .filter(|entity| {
                    world
                        .get::<crate::presentation::ui::widgets::UiButton>(*entity)
                        .is_some()
                })
                .collect();
            assert_eq!(buttons.len(), 2, "Play again and Title");
            for button in buttons {
                assert!(!inside.contains(&button), "the buttons never scroll away");
            }
        }
    }

    /// A 300x100 logical area at (100..400, 100..200) holding 300 logical pixels of content.
    fn scroll_app() -> (App, Entity) {
        let mut app = App::new();
        app.add_systems(Update, scroll_menus);
        test_input::add_touch_input(&mut app);
        app.world_mut().spawn(window(800, 400));
        let area = app
            .world_mut()
            .spawn((
                MenuScroll,
                ScrollPosition::default(),
                ComputedNode {
                    size: Vec2::new(300.0, 100.0),
                    content_size: Vec2::new(300.0, 300.0),
                    inverse_scale_factor: 1.0,
                    ..default()
                },
                UiGlobalTransform::from_translation(Vec2::new(250.0, 150.0)),
                InheritedVisibility::VISIBLE,
            ))
            .id();
        app.update();
        (app, area)
    }

    fn scrolled(app: &App, area: Entity) -> f32 {
        app.world().get::<ScrollPosition>(area).unwrap().y
    }

    /// What the layout would draw: the stored position, clamped to the content.
    fn lay_out(app: &mut App, area: Entity) {
        let y = scrolled(app, area).clamp(0.0, 200.0);
        app.world_mut()
            .get_mut::<ComputedNode>(area)
            .unwrap()
            .scroll_position = Vec2::new(0.0, y);
    }

    #[test]
    fn dragging_up_inside_a_menu_area_scrolls_it_and_a_resting_finger_does_not() {
        let (mut app, area) = scroll_app();
        test_input::start(&mut app, 1, Vec2::new(200.0, 180.0));
        app.update();
        assert_eq!(scrolled(&app, area), 0.0, "a touch alone does not scroll");
        test_input::move_to(&mut app, 1, Vec2::new(200.0, 140.0));
        app.update();
        assert_eq!(scrolled(&app, area), 40.0, "up 40 shows 40 further down");
        lay_out(&mut app, area);
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(
            scrolled(&app, area),
            40.0,
            "a resting finger keeps it still"
        );
        test_input::move_to(&mut app, 1, Vec2::new(200.0, 160.0));
        app.update();
        assert_eq!(scrolled(&app, area), 20.0, "down again shows what is above");
        test_input::move_to(&mut app, 1, Vec2::new(200.0, 400.0));
        app.update();
        assert_eq!(scrolled(&app, area), 0.0, "never above the top");
        test_input::end(&mut app, 1, Vec2::new(200.0, 400.0));
        app.update();

        // A finger that starts outside the area never scrolls it.
        lay_out(&mut app, area);
        test_input::start(&mut app, 2, Vec2::new(600.0, 180.0));
        app.update();
        test_input::move_to(&mut app, 2, Vec2::new(200.0, 100.0));
        app.update();
        assert_eq!(scrolled(&app, area), 0.0);
    }

    #[test]
    fn the_wheel_over_a_menu_area_scrolls_it_and_a_hidden_area_returns_to_the_top() {
        let (mut app, area) = scroll_app();
        app.insert_resource(AccumulatedMouseScroll {
            unit: MouseScrollUnit::Line,
            delta: Vec2::new(0.0, -2.0),
        });
        app.update();
        assert_eq!(scrolled(&app, area), 0.0, "no cursor over the area");
        let world = app.world_mut();
        let mut windows = world.query::<&mut Window>();
        windows
            .single_mut(world)
            .unwrap()
            .set_physical_cursor_position(Some(bevy::math::DVec2::new(200.0, 150.0)));
        app.update();
        assert_eq!(scrolled(&app, area), 48.0, "two lines down");

        app.world_mut().get_mut::<ComputedNode>(area).unwrap().size = Vec2::ZERO;
        app.update();
        assert_eq!(scrolled(&app, area), 0.0, "back to the top while not shown");
    }

    // --- Spec 008 T046: the title and results fit, with the mode picker ---

    use crate::presentation::ui::layout_support::{
        SCREENS, assert_menu_fits, laid_out_app, settle,
    };
    use crate::presentation::ui::settings::{SettingRow, Step};
    use crate::presentation::ui::test_support::shown_texts;

    use crate::game::pitching::Difficulty;
    use crate::platform::persistence::{LocalBest, LocalRecord, StorageStatus, ThemeId, UiSize};

    fn every_look(mut check: impl FnMut(u32, u32, bool, PlayerSettings, &str)) {
        for (width, height, touch) in SCREENS {
            for theme in ThemeId::ALL {
                for ui_size in UiSize::ALL {
                    let settings = PlayerSettings {
                        theme,
                        ui_size,
                        ..PlayerSettings::default()
                    };
                    let context = format!("{width}x{height} {theme:?} {ui_size:?}");
                    check(width, height, touch, settings, &context);
                }
            }
        }
    }

    /// Sizes of the two arrows that step `row`.
    fn button_sizes(app: &mut App, row: SettingRow) -> [Vec2; 2] {
        let world = app.world_mut();
        let mut buttons = world.query::<(&UiButton, &ComputedNode)>();
        [Step::Previous, Step::Next].map(|step| {
            buttons
                .iter(world)
                .find(|(button, _)| button.action == UiAction::StepSetting(row, step))
                .map(|(_, node)| node.size())
                .expect("an arrow")
        })
    }

    #[test]
    fn the_title_fits_with_the_picker_and_a_best_in_every_theme_and_size() {
        every_look(|width, height, touch, settings, context| {
            let mut app = laid_out_app(width, height, touch, settings);
            for difficulty in Difficulty::ALL {
                app.world_mut().resource_mut::<LocalBest>().submit(
                    difficulty,
                    LocalRecord::new(12_880, 9, 480.0).expect("a valid record"),
                );
            }
            for difficulty in Difficulty::ALL {
                app.world_mut().resource_mut::<PlayerSettings>().difficulty = difficulty;
                settle(&mut app);
                let texts = shown_texts(&mut app);
                let best = format!("{} best: 12880", difficulty.name());
                for expected in [difficulty.name(), difficulty.title_line(), &best] {
                    assert!(texts.iter().any(|text| text == expected), "{texts:?}");
                }
                assert_menu_fits(
                    &mut app,
                    UiScreen::Title,
                    &format!("{context} {difficulty:?}"),
                );
                if touch {
                    for size in button_sizes(&mut app, SettingRow::Difficulty) {
                        assert!(size.min_element() >= 43.9, "{context}: {size}");
                    }
                }
            }
        });
    }

    #[test]
    fn the_results_name_the_mode_and_still_fit() {
        let medium = PresentationSnapshot {
            difficulty: Difficulty::Medium,
            local_best_score: Some(640),
            ..PresentationSnapshot::default()
        };
        assert_eq!(
            field_text(ScreenField::ResultsHeading, &medium, true).as_deref(),
            Some("Round Complete: Medium")
        );
        for best in [ScreenField::ResultsBest, ScreenField::TitleBest] {
            assert_eq!(
                field_text(best, &medium, true).as_deref(),
                Some("Medium best: 640")
            );
        }
    }

    #[test]
    fn without_storage_the_picker_still_works_and_no_best_shows() {
        let mut app = laid_out_app(960, 540, false, PlayerSettings::default());
        app.insert_resource(StorageStatus { available: false });
        app.world_mut()
            .resource_mut::<LocalBest>()
            .submit(Difficulty::Starter, LocalRecord::new(1, 0, 10.0).unwrap());
        for expected in ["Medium", "Hard", "Starter"] {
            app.world_mut()
                .write_message(crate::presentation::ui::UiActionRequested(
                    UiAction::StepSetting(SettingRow::Difficulty, Step::Next),
                ));
            settle(&mut app);
            let texts = shown_texts(&mut app);
            assert!(texts.iter().any(|text| text == expected), "{texts:?}");
            assert!(!texts.iter().any(|text| text.contains("best")), "{texts:?}");
        }
    }

    #[test]
    fn the_pickers_arrows_stay_put_as_the_mode_changes() {
        for (width, height, touch) in SCREENS {
            let mut app = laid_out_app(width, height, touch, PlayerSettings::default());
            let arrows = Difficulty::ALL.map(|difficulty| {
                app.world_mut().resource_mut::<PlayerSettings>().difficulty = difficulty;
                settle(&mut app);
                let world = app.world_mut();
                let mut buttons = world.query::<(&UiButton, &ComputedNode, &UiGlobalTransform)>();
                let mut places: Vec<f32> = buttons
                    .iter(world)
                    .filter(|(button, ..)| {
                        matches!(
                            button.action,
                            UiAction::StepSetting(SettingRow::Difficulty, _)
                        )
                    })
                    .map(|(_, _, place)| place.translation.x)
                    .collect();
                places.sort_by(f32::total_cmp);
                places
            });
            assert_eq!(arrows[0].len(), 2);
            for places in &arrows[1..] {
                assert_eq!(arrows[0], *places, "{width}x{height}");
            }
        }
    }

    /// Spec 009 T019: the title is checked with its picker and best above, the same way.
    #[test]
    fn the_pause_menu_fits_with_every_key_listed_in_every_theme_and_size() {
        every_look(|width, height, touch, settings, context| {
            let mut app = laid_out_app(width, height, touch, settings);
            app.world_mut().write_message(StartRound);
            app.update();
            app.world_mut().write_message(crate::game::PauseRequested);
            settle(&mut app);
            assert_eq!(round_state(&app), RoundState::Paused, "{context}");
            let texts = panel_texts(&mut app, UiScreen::Paused);
            let listed = texts.iter().any(|text| text == "Camera height");
            assert_eq!(listed, !touch, "{context}: {texts:?}");
            assert_menu_fits(&mut app, UiScreen::Paused, context);
        });
    }

    // --- Spec 011 FR-017: the controls lists read action then key -----------------------------

    /// Each shown line of `screen`'s controls list: where its action and its key are drawn.
    fn list_lines(app: &mut App, screen: UiScreen, touch: bool) -> Vec<(Rect, Rect)> {
        use crate::presentation::ui::layout_support::drawn_rect;
        let entries = if touch {
            touch_controls_for(screen, TouchZones::default())
        } else {
            controls_for(screen)
        };
        let world = app.world_mut();
        let root = world
            .query::<(Entity, &MenuScreen)>()
            .iter(world)
            .find(|(_, menu)| menu.0 == screen)
            .map(|(entity, _)| entity)
            .expect("the screen's panel");
        let list = descendants(world, root)
            .into_iter()
            .find(|entity| {
                world
                    .get::<super::ControlsList>(*entity)
                    .is_some_and(|list| list.touch == touch)
            })
            .expect("the controls list");
        let texts: Vec<(String, Rect)> = descendants(world, list)
            .into_iter()
            .filter_map(|entity| {
                let text = world.get::<Text>(entity)?;
                Some((text.0.clone(), drawn_rect(world, entity)))
            })
            .collect();
        let find = |word: &str, from: usize| {
            texts[from..]
                .iter()
                .position(|(text, _)| text == word)
                .map(|at| at + from)
                .unwrap_or_else(|| panic!("{screen:?} lists {word:?}"))
        };
        let mut lines = Vec::new();
        let mut from = 0;
        for (keys, action) in entries {
            // The tree keeps each line key then action ("Start" can be both).
            let key = find(keys, from);
            let action = find(action, key + 1);
            from = action + 1;
            lines.push((texts[action].1, texts[key].1));
        }
        lines
    }

    #[test]
    fn the_controls_lists_read_action_then_key_with_the_keys_lined_up() {
        for (width, height, touch) in [(1280, 720, false), (863, 360, true)] {
            let mut app = laid_out_app(width, height, touch, PlayerSettings::default());
            settle(&mut app);
            for screen in [UiScreen::Title, UiScreen::Paused] {
                if screen == UiScreen::Paused {
                    app.world_mut().write_message(StartRound);
                    app.update();
                    app.world_mut().write_message(crate::game::PauseRequested);
                    settle(&mut app);
                    assert_eq!(round_state(&app), RoundState::Paused);
                }
                let context = format!("{width}x{height} {screen:?}");
                let lines = list_lines(&mut app, screen, touch);
                let keys_x = lines[0].1.min.x;
                let widest = lines
                    .iter()
                    .map(|(action, _)| action.max.x)
                    .fold(f32::MIN, f32::max);
                for (action, key) in &lines {
                    assert!(
                        action.max.x < key.min.x,
                        "{context}: action {action:?} left of its key {key:?}"
                    );
                    assert!(
                        (key.min.x - keys_x).abs() <= 1.0,
                        "{context}: keys start at {keys_x}, one at {}",
                        key.min.x
                    );
                }
                // Right after the actions: no more than a couple of character widths.
                let gap = keys_x - widest;
                let line_height = lines[0].1.height();
                assert!(
                    gap <= line_height * 1.5,
                    "{context}: keys {gap} px past the widest action (line {line_height} px)"
                );
            }
        }
    }
}
