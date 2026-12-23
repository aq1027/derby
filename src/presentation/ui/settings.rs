//! The Settings panel: its rows, how each one changes `PlayerSettings`, and a live preview.
//!
//! Every change applies and saves at once (there is no Apply button). The rows and their
//! transitions are shared with the keyboard dispatcher, so a shortcut and a click change the
//! same thing and the panel shows it on the same frame.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::hud::meter_track;
use super::input_map::UiAction;
use super::roles::{
    ButtonRole, FaceRole, SizeRole, SpaceSize, SpacingRole, SurfaceRole, TextRole, TextTone,
};
use super::screens::{action_row, menu_frame};
use super::widgets::{self, SettingValue, UiButton};
use super::{SettingsOverlay, UiScreen};
use crate::app::{Initialization, PresentationSnapshot};
use crate::game::pitching::{Hand, MatchUp};
use crate::game::state::RoundState;
use crate::platform::persistence::{BatMaterial, PlayerSettings, SystemMotionPreference};
use crate::presentation::bat::{BatLook, PICTURE_SIZE, bat_picture};
use crate::presentation::body::{Look, batter_picture};
use crate::presentation::figures::FigureKind;
use crate::presentation::theme::{ButtonKind, TimingKind, TypeSize, zones};
use crate::presentation::touch::InputMode;

pub const SETTINGS_HEADING: &str = "Settings";
/// Segments in the volume bar, one per 10%.
pub const VOLUME_SEGMENTS: usize = 10;
/// Sample values the preview scoreboard shows.
pub const PREVIEW_SWING: &str = "Swing 3 of 10";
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
    /// How fast a hit is shown flying (spec 010).
    BallFlight,
    /// The batter's hand, from the next round (spec 011).
    Batter,
    /// The pitcher's hand, from the next round (spec 011).
    Pitcher,
    /// What the bat is made of, at once, in a round too (spec 012).
    Bat,
    /// The picked material's color; each material keeps its own (spec 012).
    BatColor,
    /// How an aluminum bat is built; shown only while the bat is aluminum (spec 012).
    BatShape,
    /// The color of the batter's helmet, jersey and socks, at once (spec 013).
    TeamColor,
    /// The batter's skin tone, at once (spec 013).
    SkinTone,
    CameraShake,
    TimingMeter,
    /// Which half of the screen loads (spec 006); shown only while touch UI shows.
    TouchZones,
    /// The next round's mode. Picked on the title, so it is not a row of the Settings panel
    /// (spec 008 contracts/round-and-modes.md `Title picker`).
    Difficulty,
}

impl SettingRow {
    /// The panel's rows, tab by tab (General, Customization, Video, Audio), each tab's in its focus order
    /// (spec 011 contracts/settings-rows.md `The tabs`).
    pub const ALL: [SettingRow; 16] = [
        SettingRow::Batter,
        SettingRow::Pitcher,
        SettingRow::BallFlight,
        SettingRow::TimingMeter,
        SettingRow::TouchZones,
        SettingRow::Bat,
        SettingRow::BatColor,
        SettingRow::BatShape,
        SettingRow::TeamColor,
        SettingRow::SkinTone,
        SettingRow::Theme,
        SettingRow::InterfaceSize,
        SettingRow::Camera,
        SettingRow::CameraShake,
        SettingRow::ReducedMotion,
        SettingRow::Volume,
    ];

    /// Rows shown only while touch UI shows (`Display::None` and no focus stop otherwise).
    pub fn touch_only(self) -> bool {
        self == SettingRow::TouchZones
    }

    /// Rows shown only while the bat is aluminum. Their place is kept, empty, for wood, so that
    /// changing Bat moves nothing (spec 012 contracts/customization-tab.md `The tab`).
    pub fn aluminum_only(self) -> bool {
        self == SettingRow::BatShape
    }

    /// Steppers take Left/Right; toggles flip on activate.
    pub fn is_stepper(self) -> bool {
        !matches!(self, SettingRow::CameraShake | SettingRow::TimingMeter)
    }
}

/// A tab of the Settings panel (spec 011 contracts/settings-rows.md `The tabs`). Only the shown
/// tab's rows are displayed; the tab is kept for the visit in the Settings overlay, not saved.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum SettingsTab {
    #[default]
    General,
    /// The bat and the batter, with their pictures (specs 012 and 013).
    Customization,
    Video,
    Audio,
}

impl SettingsTab {
    /// The tabs, in the order of the tab line.
    pub const ALL: [SettingsTab; 4] = [
        SettingsTab::General,
        SettingsTab::Customization,
        SettingsTab::Video,
        SettingsTab::Audio,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SettingsTab::General => "General",
            SettingsTab::Customization => "Customization",
            SettingsTab::Video => "Video",
            SettingsTab::Audio => "Audio",
        }
    }

    /// The tab's rows, in order (Touch zones shows only while touch UI shows, Bat shape only for
    /// aluminum).
    pub fn rows(self) -> &'static [SettingRow] {
        match self {
            SettingsTab::General => &[
                SettingRow::Batter,
                SettingRow::Pitcher,
                SettingRow::BallFlight,
                SettingRow::TimingMeter,
                SettingRow::TouchZones,
            ],
            SettingsTab::Customization => &[
                SettingRow::Bat,
                SettingRow::BatColor,
                SettingRow::BatShape,
                SettingRow::TeamColor,
                SettingRow::SkinTone,
            ],
            SettingsTab::Video => &[
                SettingRow::Theme,
                SettingRow::InterfaceSize,
                SettingRow::Camera,
                SettingRow::CameraShake,
                SettingRow::ReducedMotion,
            ],
            SettingsTab::Audio => &[SettingRow::Volume],
        }
    }

    /// The tab's rows that have a place: all of them but Touch zones without touch UI.
    fn placed_rows(self, touch_ui: bool) -> impl Iterator<Item = SettingRow> {
        self.rows()
            .iter()
            .copied()
            .filter(move |row| touch_ui || !row.touch_only())
    }

    /// The rows that show: those with a place, but Bat shape for a wood bat, whose place is empty.
    pub fn shown_rows(self, touch_ui: bool, bat: BatMaterial) -> impl Iterator<Item = SettingRow> {
        self.placed_rows(touch_ui)
            .filter(move |row| bat == BatMaterial::Aluminum || !row.aluminum_only())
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

/// Steps a stepper row; toggles ignore steps. With `touch_ui`, raising Volume while muted also
/// unmutes (FR-008a), since touch has no M key; without it the step is spec 005's.
pub fn apply_step(settings: &mut PlayerSettings, row: SettingRow, step: Step, touch_ui: bool) {
    let direction = step.signum();
    match row {
        SettingRow::Theme => settings.theme = settings.theme.stepped(direction),
        SettingRow::Volume => {
            settings.step_volume(direction);
            if touch_ui && step == Step::Next {
                settings.sound_enabled = true;
            }
        }
        SettingRow::InterfaceSize => settings.ui_size = settings.ui_size.stepped(direction),
        SettingRow::ReducedMotion => settings.step_reduced_motion(direction),
        SettingRow::Camera => settings.step_camera(direction),
        SettingRow::BallFlight => settings.ball_flight = settings.ball_flight.stepped(direction),
        SettingRow::Batter => settings.batter_hand = settings.batter_hand.stepped(direction),
        SettingRow::Pitcher => settings.pitcher_hand = settings.pitcher_hand.stepped(direction),
        SettingRow::Bat => settings.bat = settings.bat.stepped(direction),
        SettingRow::BatColor => match settings.bat {
            BatMaterial::Wood => settings.wood_color = settings.wood_color.stepped(direction),
            BatMaterial::Aluminum => {
                settings.aluminum_color = settings.aluminum_color.stepped(direction);
            }
        },
        SettingRow::BatShape => {
            settings.aluminum_shape = settings.aluminum_shape.stepped(direction);
        }
        SettingRow::TeamColor => settings.team_color = settings.team_color.stepped(direction),
        SettingRow::SkinTone => settings.skin_tone = settings.skin_tone.stepped(direction),
        SettingRow::TouchZones => settings.touch_zones = settings.touch_zones.next(),
        SettingRow::Difficulty => settings.difficulty = settings.difficulty.stepped(direction),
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
        | SettingRow::Camera
        | SettingRow::BallFlight
        | SettingRow::Batter
        | SettingRow::Pitcher
        | SettingRow::Bat
        | SettingRow::BatColor
        | SettingRow::BatShape
        | SettingRow::TeamColor
        | SettingRow::SkinTone
        | SettingRow::TouchZones
        | SettingRow::Difficulty => {}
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
        SettingRow::BallFlight => "Ball flight",
        SettingRow::Batter => "Batter",
        SettingRow::Pitcher => "Pitcher",
        SettingRow::Bat => "Bat",
        SettingRow::BatColor => "Bat color",
        SettingRow::BatShape => "Bat shape",
        SettingRow::TeamColor => "Team color",
        SettingRow::SkinTone => "Skin tone",
        SettingRow::CameraShake => "Camera shake",
        SettingRow::TimingMeter => "Timing meter",
        SettingRow::TouchZones => "Touch zones",
        SettingRow::Difficulty => "Difficulty",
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
        SettingRow::Camera => settings.camera_name().to_owned(),
        SettingRow::BallFlight => settings.ball_flight.display_name().to_owned(),
        SettingRow::Batter => settings.batter_hand.name().to_owned(),
        SettingRow::Pitcher => settings.pitcher_hand.name().to_owned(),
        SettingRow::Bat => settings.bat.display_name().to_owned(),
        SettingRow::BatColor => match settings.bat {
            BatMaterial::Wood => settings.wood_color.display_name().to_owned(),
            BatMaterial::Aluminum => settings.aluminum_color.display_name().to_owned(),
        },
        SettingRow::BatShape => settings.aluminum_shape.display_name().to_owned(),
        SettingRow::TeamColor => settings.team_color.display_name().to_owned(),
        SettingRow::SkinTone => settings.skin_tone.display_name().to_owned(),
        SettingRow::CameraShake => {
            if settings.camera_shake && settings.effective_reduced_motion(system_reduced_motion) {
                "Off (reduced motion)".to_owned()
            } else {
                on_off(settings.camera_shake).to_owned()
            }
        }
        SettingRow::TimingMeter => on_off(settings.timing_meter).to_owned(),
        SettingRow::TouchZones => settings.touch_zones.display_name().to_owned(),
        SettingRow::Difficulty => settings.difficulty.name().to_owned(),
    }
}

/// The value a row's control shows in the panel: [`row_value`], and for a hand unlike the paused
/// round's, when it applies. `paused_round` is the paused round's match-up, or `None` outside one
/// (spec 011 contracts/settings-rows.md `The round's match-up`).
pub fn panel_value(
    row: SettingRow,
    settings: &PlayerSettings,
    system_reduced_motion: bool,
    paused_round: Option<MatchUp>,
) -> String {
    let value = row_value(row, settings, system_reduced_motion);
    let waits = paused_round.is_some_and(|round| match row {
        SettingRow::Batter => settings.batter_hand != round.batter,
        SettingRow::Pitcher => settings.pitcher_hand != round.pitcher,
        _ => false,
    });
    if waits {
        format!("{value}, next round")
    } else {
        value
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

/// The Back and Restore defaults row. Its parent is the panel, whose first child is the heading.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingsActions;

/// The volume bar, hidden on phones, where the percentage says enough.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct VolumeBar;

/// The picture of the picked bat under the Customization tab's rows (spec 012
/// contracts/customization-tab.md `The picture`). It holds the look it was last drawn for.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BatPicture(Option<BatLook>);

/// The picture of the batter to its right (spec 013 contracts/team-and-skin.md `The pictures`). It holds
/// the look and the hand it was last drawn for.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BatterPicture(Option<(Look, Hand)>);

/// The line under the Customization tab's rows that holds both pictures.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PictureLine;

/// The labels | controls grid of rows.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingsGrid;

/// The line of tab buttons under the heading.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingsTabs;

/// One grid cell: a row's label, or its control (`control`). Placed explicitly only in the
/// compact arrangement.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingCell {
    pub row: SettingRow,
    pub control: bool,
}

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
    .insert(VolumeBar)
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
    // Rows start as the first tab shows them without touch UI; `update_settings_panel` keeps them
    // in step with the tab shown and touch UI.
    let hidden = !SettingsTab::default()
        .placed_rows(false)
        .any(|shown| shown == row);
    let display = if hidden {
        Display::None
    } else {
        Display::DEFAULT
    };
    widgets::text(grid, row_label(row), TextRole::body(TextTone::Primary)).insert((
        TextLayout::no_wrap(),
        SettingCell {
            row,
            control: false,
        },
        Node {
            display,
            ..default()
        },
    ));
    let mut cell = column(grid, SpaceSize::Xs, AlignItems::Stretch);
    cell.insert(SettingCell { row, control: true });
    if hidden {
        cell.entry::<Node>()
            .and_modify(|mut node| node.display = Display::None);
    }
    cell.with_children(|control| {
        if row.is_stepper() {
            widgets::stepper(control, row, "", zones::SETTING_VALUE_MIN_WIDTH_PX);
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
                PREVIEW_SWING,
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

/// How wide the bat's picture is where the panel has the room, in node pixels.
const BAT_PICTURE_WIDTH_PX: f32 = 480.0;
/// The batter's picture is a square of this side, in node pixels, on every screen.
const BATTER_PICTURE_PX: f32 = 80.0;

pub fn spawn_settings(mut commands: Commands) {
    menu_frame(
        &mut commands,
        UiScreen::Settings,
        SETTINGS_HEADING,
        TextTone::Primary,
        zones::RESULTS_PANEL_MAX_WIDTH_PX,
        |panel| {
            // The tabs, under the heading; the first is shown, so it starts as the primary button.
            let tabs = SettingsTab::ALL.map(|tab| (tab.label(), UiAction::ShowTab(tab)));
            action_row(panel, &tabs).insert(SettingsTabs);
            widgets::panel(
                panel,
                SurfaceRole::Clear,
                SpacingRole::gap(SpaceSize::Lg),
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::FlexStart,
                    // Without the preview the rows sit in the middle; with it, the preview takes
                    // the rest of the width.
                    justify_content: JustifyContent::Center,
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
                .insert(SettingsGrid)
                .with_children(|rows| {
                    for row in SettingRow::ALL {
                        setting_row(rows, row);
                    }
                });
                preview(content);
            });
            widgets::panel(
                panel,
                SurfaceRole::Clear,
                SpacingRole::gap(SpaceSize::Md),
                Node {
                    display: Display::None,
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    width: Val::Percent(zones::FULL),
                    ..default()
                },
            )
            .insert(PictureLine)
            .with_children(|line| {
                line.spawn((
                    BatPicture::default(),
                    ImageNode::default(),
                    // Narrower only where the line is too short for both.
                    Node {
                        width: Val::Px(BAT_PICTURE_WIDTH_PX),
                        min_width: Val::ZERO,
                        aspect_ratio: Some(PICTURE_SIZE.x as f32 / PICTURE_SIZE.y as f32),
                        ..default()
                    },
                ));
                line.spawn((
                    BatterPicture::default(),
                    ImageNode::default(),
                    Node {
                        width: Val::Px(BATTER_PICTURE_PX),
                        height: Val::Px(BATTER_PICTURE_PX),
                        flex_shrink: 0.0,
                        ..default()
                    },
                ));
            });
            action_row(
                panel,
                &[
                    ("Back", UiAction::CloseSettings),
                    ("Restore defaults", UiAction::RestoreDefaults),
                ],
            )
            .insert(SettingsActions);
        },
    );
}

// ---------------------------------------------------------------------------------------------
// Updating

/// The tab shown: the overlay's, or the first where there is no overlay.
fn shown_tab(overlay: Option<&SettingsOverlay>) -> SettingsTab {
    overlay.map(|overlay| overlay.tab).unwrap_or_default()
}

/// Shows the current value in every row, lights the volume bar, shows the shown tab's rows (the
/// touch-only ones only while touch UI shows, the aluminum-only ones as an empty place for wood),
/// and fills the shown tab's button.
#[allow(clippy::too_many_arguments)]
pub fn update_settings_panel(
    settings: Res<PlayerSettings>,
    system_motion: Option<Res<SystemMotionPreference>>,
    mode: Option<Res<InputMode>>,
    overlay: Option<Res<SettingsOverlay>>,
    initialization: Option<Res<Initialization>>,
    snapshot: Option<Res<PresentationSnapshot>>,
    mut values: Query<(&SettingValue, &mut Text)>,
    mut segments: Query<(&VolumeSegment, &mut SurfaceRole)>,
    mut cells: Query<(&SettingCell, &mut Node, &mut Visibility)>,
    mut buttons: Query<(&UiButton, &mut ButtonRole)>,
) {
    let touch_ui = mode.is_some_and(|mode| mode.touch_controls());
    let tab = shown_tab(overlay.as_deref());
    for (cell, mut node, mut visibility) in &mut cells {
        let display = if tab.placed_rows(touch_ui).any(|row| row == cell.row) {
            Display::DEFAULT
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
        let shown = tab
            .shown_rows(touch_ui, settings.bat)
            .any(|row| row == cell.row);
        visibility.set_if_neq(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    for (button, mut role) in &mut buttons {
        let UiAction::ShowTab(each) = button.action else {
            continue;
        };
        let kind = if each == tab {
            ButtonKind::Primary
        } else {
            ButtonKind::Secondary
        };
        if role.kind != kind {
            role.kind = kind;
        }
    }
    let system_reduced_motion = system_motion.is_some_and(|pref| pref.prefers_reduced_motion);
    let paused_round = initialization
        .is_some_and(|initialization| initialization.state() == RoundState::Paused)
        .then(|| snapshot.map(|snapshot| snapshot.match_up))
        .flatten();
    for (value, mut text) in &mut values {
        let shown = panel_value(value.0, &settings, system_reduced_motion, paused_round);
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

type GridQuery<'w, 's> =
    Query<'w, 's, &'static mut Node, (With<SettingsGrid>, Without<SettingCell>)>;

/// Where a cell sits: auto-placed normally; compact, the first half of the shown tab's places,
/// rounded up, fill the left label | control pair top to bottom and the rest the right pair, so
/// the left column is read first (contracts/touch-ui.md `Compact layout`, spec 011 `The tabs`).
fn cell_placement(
    cell: SettingCell,
    compact: bool,
    tab: SettingsTab,
    touch_ui: bool,
) -> (GridPlacement, GridPlacement) {
    let Some(index) = tab
        .placed_rows(touch_ui)
        .position(|row| row == cell.row)
        .filter(|_| compact)
    else {
        return (GridPlacement::DEFAULT, GridPlacement::DEFAULT);
    };
    let per_column = tab.placed_rows(touch_ui).count().div_ceil(2);
    let (line, first_column) = if index < per_column {
        (index, 1)
    } else {
        (index - per_column, 3)
    };
    let column = first_column + i16::from(cell.control);
    (
        GridPlacement::start(line as i16 + 1),
        GridPlacement::start(column),
    )
}

type ValueQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static SettingValue,
        &'static mut Node,
        &'static mut TextLayout,
    ),
    (
        Without<SettingCell>,
        Without<SettingsGrid>,
        Without<SettingsPreview>,
    ),
>;

/// The grid's columns: labels | controls, twice over when compact. Compact controls share the
/// panel's width instead of taking their widest value, so both pairs fit a phone held sideways;
/// they never get less than their narrowest (values wrapped at word breaks), and where that is
/// short a label wraps instead (spec 011: a tab's two long labels can share the right column).
fn grid_columns(compact: bool) -> Vec<RepeatedGridTrack> {
    if compact {
        vec![
            GridTrack::auto(),
            GridTrack::fr(1.0),
            GridTrack::auto(),
            GridTrack::fr(1.0),
        ]
    } else {
        vec![GridTrack::flex(1.0), GridTrack::max_content()]
    }
}

/// The compact Settings (window height below 540): rows in two label | control columns in
/// reading order across the panel, and no preview (see [`show_preview_where_it_fits`]). Values
/// may wrap at word breaks there and steppers drop their widest-value minimum; a row is as tall
/// as its 44-pixel arrows either way.
pub fn apply_compact_settings(
    windows: Query<&Window, With<PrimaryWindow>>,
    overlay: Option<Res<SettingsOverlay>>,
    mode: Option<Res<InputMode>>,
    mut grids: GridQuery,
    mut cells: Query<(&SettingCell, &mut Node, Option<&mut TextLayout>)>,
    mut values: ValueQuery,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    if window.height() <= 0.0 {
        return;
    }
    let compact = super::compact(window.height());
    let columns = grid_columns(compact);
    let width = if compact {
        Val::Percent(zones::FULL)
    } else {
        Val::Auto
    };
    for mut grid in &mut grids {
        if grid.grid_template_columns != columns || grid.width != width {
            grid.grid_template_columns.clone_from(&columns);
            grid.width = width;
        }
    }
    let tab = shown_tab(overlay.as_deref());
    let touch_ui = mode.is_some_and(|mode| mode.touch_controls());
    let linebreak = if compact {
        LineBreak::WordBoundary
    } else {
        LineBreak::NoWrap
    };
    for (cell, mut node, label) in &mut cells {
        let (row, column) = cell_placement(*cell, compact, tab, touch_ui);
        if node.grid_row != row || node.grid_column != column {
            node.grid_row = row;
            node.grid_column = column;
        }
        if let Some(mut label) = label
            && label.linebreak != linebreak
        {
            label.linebreak = linebreak;
        }
    }
    for (value, mut node, mut layout) in &mut values {
        // The title's mode picker keeps its own width.
        if !SettingRow::ALL.contains(&value.0) {
            continue;
        }
        if layout.linebreak != linebreak {
            layout.linebreak = linebreak;
        }
        if value.0.is_stepper() {
            let min_width = if compact {
                Val::Auto
            } else {
                Val::Px(zones::SETTING_VALUE_MIN_WIDTH_PX)
            };
            if node.min_width != min_width {
                node.min_width = min_width;
            }
        }
    }
}

/// The narrowest the preview is drawn, in node pixels (`Val::Px`, before `UiScale`): its widest
/// line, EARLY Ideal LATE under the meter, takes about 190 in the widest theme.
const PREVIEW_MIN_WIDTH_PX: f32 = 200.0;

/// The preview shows only on the Video tab, which holds the two settings it shows (Theme and
/// Interface size), and there beside the rows where they leave it room: not on a compact screen,
/// and not where Video's rows are too wide for it (a tablet at the Large size: spec 011 research
/// R9). The room is read from the last layout; the rows' width does not depend on the preview, so
/// showing or hiding it cannot change the answer.
pub fn show_preview_where_it_fits(
    overlay: Option<Res<SettingsOverlay>>,
    mut last_tab: Local<Option<SettingsTab>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    grids: Query<(&ComputedNode, &ChildOf), With<SettingsGrid>>,
    contents: Query<(&ComputedNode, &Node), Without<SettingsPreview>>,
    mut previews: Query<&mut Node, With<SettingsPreview>>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    if window.height() <= 0.0 {
        return;
    }
    let tab = overlay.map(|overlay| overlay.tab);
    let tab_changed = *last_tab != tab;
    *last_tab = tab;
    let on_video = tab == Some(SettingsTab::Video);
    let room = if !on_video || super::compact(window.height()) {
        Some(false)
    } else {
        grids.single().ok().and_then(|(grid, content)| {
            let (row, node) = contents.get(content.parent()).ok()?;
            // Not laid out (Settings closed): leave the preview as it is, unless Video was just
            // shown; then show it, as it is first drawn, and the next layout says if it fits.
            if row.size.x <= 0.0 {
                return tab_changed.then_some(true);
            }
            let gap = match node.column_gap {
                Val::Px(gap) => gap,
                _ => 0.0,
            };
            // Layout pixels to node pixels: the inverse scale takes out the window's scale and
            // `UiScale` both.
            let free = (row.size.x - grid.size.x) * row.inverse_scale_factor() - gap;
            Some(free >= PREVIEW_MIN_WIDTH_PX)
        })
    };
    let Some(room) = room else {
        return;
    };
    let display = if room { Display::Flex } else { Display::None };
    for mut preview in &mut previews {
        if preview.display != display {
            preview.display = display;
        }
    }
}

/// Shows the two pictures on the Customization tab only.
pub fn show_pictures_on_their_tab(
    overlay: Option<Res<SettingsOverlay>>,
    mut lines: Query<&mut Node, With<PictureLine>>,
) {
    let on_tab = shown_tab(overlay.as_deref()) == SettingsTab::Customization;
    let display = if on_tab { Display::Flex } else { Display::None };
    for mut line in &mut lines {
        if line.display != display {
            line.display = display;
        }
    }
}

/// Draws the bat's picture again when it is up and the bat is not the one in it.
pub fn update_bat_picture(
    settings: Res<PlayerSettings>,
    overlay: Option<Res<SettingsOverlay>>,
    images: Option<ResMut<Assets<Image>>>,
    mut pictures: Query<(&mut BatPicture, &mut ImageNode)>,
) {
    let Ok((mut picture, mut image)) = pictures.single_mut() else {
        return;
    };
    let on_tab = shown_tab(overlay.as_deref()) == SettingsTab::Customization;
    let look = BatLook::of(&settings);
    let Some(mut images) = images.filter(|_| on_tab && picture.0 != Some(look)) else {
        return;
    };
    draw_picture(
        &mut images,
        &mut image,
        picture.0.is_none(),
        bat_picture(look),
    );
    picture.0 = Some(look);
}

/// Draws the batter's picture on the first frame, behind the loading screen, and again when a pick or
/// the picked hand is not the one in it.
pub fn update_batter_picture(
    settings: Res<PlayerSettings>,
    images: Option<ResMut<Assets<Image>>>,
    mut pictures: Query<(&mut BatterPicture, &mut ImageNode)>,
) {
    let Ok((mut picture, mut image)) = pictures.single_mut() else {
        return;
    };
    let look = Look::of(FigureKind::Batter, &settings);
    let wanted = (look, settings.batter_hand);
    let Some(mut images) = images.filter(|_| picture.0 != Some(wanted)) else {
        return;
    };
    let drawn = batter_picture(look, settings.batter_hand);
    draw_picture(&mut images, &mut image, picture.0.is_none(), drawn);
    picture.0 = Some(wanted);
}

/// The first drawing makes the image, and the others are drawn over it.
fn draw_picture(images: &mut Assets<Image>, node: &mut ImageNode, first: bool, drawn: Image) {
    if first {
        node.image = images.add(drawn);
    } else {
        // The handle is live (the node holds it), so the insert cannot fail.
        let _ = images.insert(node.image.id(), drawn);
    }
}

/// The line that holds the heading and the buttons on a phone: a touch button and a little room.
const TOP_LINE_PX: f32 = 50.0;
/// How far the buttons sit from the panel's corner there.
const CORNER_PX: f32 = 4.0;
/// Below this window height the rows sit closer together, so they fit the smallest desktop window.
const CLOSE_ROWS_BELOW_HEIGHT: f32 = 600.0;

type FrameQuery<'w, 's> = Query<'w, 's, (&'static mut Node, Option<&'static mut SpacingRole>)>;

/// The rest of the compact Settings: the panel takes the full width, Back and Restore defaults
/// share the heading's line, and the volume bar goes (spec 010 research R10). Every arrangement is
/// written out both ways, since a window can be resized. All sizes are logical pixels, so they are
/// divided by the scale that `Val::Px` is multiplied by.
pub fn apply_compact_settings_frame(
    windows: Query<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    actions: Query<(Entity, &ChildOf), With<SettingsActions>>,
    grids: Query<Entity, With<SettingsGrid>>,
    bars: Query<Entity, With<VolumeBar>>,
    children: Query<&Children>,
    mut frames: FrameQuery,
) {
    let (Ok(window), Ok((actions, panel))) = (windows.single(), actions.single()) else {
        return;
    };
    if window.height() <= 0.0 || scale.0 <= 0.0 {
        return;
    }
    let compact = super::compact(window.height());
    let mut arrange = |entity: Entity, spacing: SpacingRole, change: &dyn Fn(&mut Node)| {
        let Ok((mut node, role)) = frames.get_mut(entity) else {
            return;
        };
        let mut wanted = node.clone();
        change(&mut wanted);
        node.set_if_neq(wanted);
        if let Some(mut role) = role {
            role.set_if_neq(spacing);
        }
    };

    let close = SpacingRole::padded(SpaceSize::Sm, SpaceSize::Sm);
    let roomy = SpacingRole::padded(SpaceSize::Xl, SpaceSize::Md);
    let panel = panel.parent();
    arrange(panel, if compact { close } else { roomy }, &|node| {
        (node.width, node.max_width) = if compact {
            (Val::Percent(zones::FULL), Val::Percent(zones::FULL))
        } else {
            (
                Val::Percent(zones::MENU_PANEL_WIDTH),
                Val::Px(zones::RESULTS_PANEL_MAX_WIDTH_PX),
            )
        };
    });
    let buttons = SpacingRole::padded(SpaceSize::Sm, SpaceSize::Md);
    let corner = SpacingRole::gap(SpaceSize::Sm);
    arrange(actions, if compact { corner } else { buttons }, &|node| {
        if compact {
            node.position_type = PositionType::Absolute;
            node.top = Val::Px(CORNER_PX / scale.0);
            node.right = Val::Px(2.0 * CORNER_PX / scale.0);
            node.padding = UiRect::ZERO;
        } else {
            node.position_type = PositionType::Relative;
            node.top = Val::Auto;
            node.right = Val::Auto;
        }
    });
    let rows = if window.height() < CLOSE_ROWS_BELOW_HEIGHT {
        SpaceSize::Sm
    } else {
        SpaceSize::Md
    };
    if let Ok(grid) = grids.single() {
        arrange(grid, SpacingRole::gap(rows), &|_| {});
    }
    // The heading has no spacing of its own.
    let no_spacing = SpacingRole::gap(SpaceSize::Xs);
    if let Some(&heading) = children.get(panel).ok().and_then(|parts| parts.first()) {
        arrange(heading, no_spacing, &|node| {
            (node.align_self, node.min_height) = if compact {
                (AlignSelf::FlexStart, Val::Px(TOP_LINE_PX / scale.0))
            } else {
                (AlignSelf::Auto, Val::Auto)
            };
        });
    }
    for bar in &bars {
        arrange(bar, no_spacing, &|node| {
            node.display = if compact {
                Display::None
            } else {
                Display::Flex
            };
        });
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use super::{SettingRow, Step, apply_step, apply_toggle, panel_value, row_text, row_value};
    use crate::app::{AssetsReady, Initialization, PresentationSnapshot, RuleClock, build_app};
    use crate::game::state::RoundState;
    use crate::game::{PauseRequested, StartRound};
    use crate::platform::persistence::{CameraHeight, CameraView, PlayerSettings, ThemeId, UiSize};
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
        apply_step(&mut settings, SettingRow::Theme, Step::Next, false);
        apply_step(&mut settings, SettingRow::InterfaceSize, Step::Next, false);
        apply_step(&mut settings, SettingRow::ReducedMotion, Step::Next, false);
        apply_step(&mut settings, SettingRow::Volume, Step::Next, false);
        assert_eq!(settings.theme, ThemeId::Ballpark);
        assert_eq!(settings.ui_size, UiSize::Small);
        assert_eq!(settings.reduced_motion, None);
        assert_eq!(settings.volume_percent, 100, "volume clamps at 100%");

        apply_step(&mut settings, SettingRow::Theme, Step::Previous, false);
        apply_step(
            &mut settings,
            SettingRow::InterfaceSize,
            Step::Previous,
            false,
        );
        apply_step(
            &mut settings,
            SettingRow::ReducedMotion,
            Step::Previous,
            false,
        );
        assert_eq!(settings.theme, ThemeId::Arcade);
        assert_eq!(settings.ui_size, UiSize::Large);
        assert_eq!(settings.reduced_motion, Some(false));

        settings.volume_percent = 0;
        apply_step(&mut settings, SettingRow::Volume, Step::Previous, false);
        assert_eq!(settings.volume_percent, 0, "volume clamps at 0%");
    }

    #[test]
    fn restore_defaults_resets_every_row() {
        let mut settings = PlayerSettings::default();
        for row in SettingRow::ALL {
            apply_step(&mut settings, row, Step::Next, false);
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
            snapshot.swing_number,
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
        apply_step(&mut settings, SettingRow::Theme, Step::Next, false);
        assert_eq!(settings.theme, ThemeId::Broadcast);
        apply_step(&mut settings, SettingRow::Volume, Step::Previous, false);
        assert_eq!(settings.volume_percent, 40);
        apply_step(
            &mut settings,
            SettingRow::InterfaceSize,
            Step::Previous,
            false,
        );
        assert_eq!(settings.ui_size, UiSize::Small);
        apply_step(&mut settings, SettingRow::ReducedMotion, Step::Next, false);
        assert_eq!(settings.reduced_motion, Some(true));

        let before = settings;
        apply_step(&mut settings, SettingRow::CameraShake, Step::Next, false);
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
    fn the_camera_row_steps_through_its_four_choices_and_sits_before_camera_shake() {
        // The row's choices in order (spec 009 data-model.md `PlayerSettings`).
        let choices = [
            (CameraView::Plate, CameraHeight::High, "Camera: Plate, high"),
            (
                CameraView::Plate,
                CameraHeight::Middle,
                "Camera: Plate, middle",
            ),
            (CameraView::Plate, CameraHeight::Low, "Camera: Plate, low"),
        ];
        let mut settings = PlayerSettings::default();
        let read = |settings: &PlayerSettings| row_text(SettingRow::Camera, settings, false);
        assert_eq!(read(&settings), "Camera: Plate, middle");
        assert!(SettingRow::Camera.is_stepper());
        let step = |settings: &mut PlayerSettings, step| {
            apply_step(settings, SettingRow::Camera, step, false);
        };

        // Forward from the side view, whatever height it keeps, and round to it again.
        for kept in CameraHeight::ALL {
            settings.camera_view = CameraView::Side;
            settings.camera_height = kept;
            assert_eq!(read(&settings), "Camera: Side view");
            for (view, height, text) in choices {
                step(&mut settings, Step::Next);
                assert_eq!(
                    (settings.camera_view, settings.camera_height),
                    (view, height)
                );
                assert_eq!(read(&settings), text);
            }
            step(&mut settings, Step::Next);
            assert_eq!(read(&settings), "Camera: Side view");
            assert_eq!(settings.camera_height, CameraHeight::Low, "left as it was");
        }
        // And back.
        for kept in CameraHeight::ALL {
            settings.camera_view = CameraView::Side;
            settings.camera_height = kept;
            for (view, height, text) in choices.into_iter().rev() {
                step(&mut settings, Step::Previous);
                assert_eq!(
                    (settings.camera_view, settings.camera_height),
                    (view, height)
                );
                assert_eq!(read(&settings), text);
            }
            step(&mut settings, Step::Previous);
            assert_eq!(read(&settings), "Camera: Side view");
            assert_eq!(settings.camera_height, CameraHeight::High, "left as it was");
        }
        // C goes back to the height left behind.
        settings.camera_view = settings.camera_view.next();
        assert_eq!(read(&settings), "Camera: Plate, high");

        let before = settings;
        apply_toggle(&mut settings, SettingRow::Camera);
        assert_eq!(
            settings, before,
            "the camera row is a stepper, not a toggle"
        );

        // Spec 011: the rows go tab by tab, General, Customization, Video, Audio; Camera is just before Camera
        // shake in Video.
        assert_eq!(
            SettingRow::ALL,
            [
                SettingRow::Batter,
                SettingRow::Pitcher,
                SettingRow::BallFlight,
                SettingRow::TimingMeter,
                SettingRow::TouchZones,
                SettingRow::Bat,
                SettingRow::BatColor,
                SettingRow::BatShape,
                SettingRow::TeamColor,
                SettingRow::SkinTone,
                SettingRow::Theme,
                SettingRow::InterfaceSize,
                SettingRow::Camera,
                SettingRow::CameraShake,
                SettingRow::ReducedMotion,
                SettingRow::Volume,
            ]
        );

        settings.camera_view = CameraView::Side;
        settings.camera_height = CameraHeight::Low;
        settings.restore_defaults();
        assert_eq!(read(&settings), "Camera: Plate, middle");
    }

    #[test]
    fn changing_the_camera_from_paused_settings_leaves_the_round_untouched() {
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
            (Step::Next, "Plate, low"),
            (Step::Next, "Side view"),
            (Step::Next, "Plate, high"),
            (Step::Previous, "Side view"),
            (Step::Previous, "Plate, low"),
        ] {
            send(&mut app, UiAction::StepSetting(SettingRow::Camera, step));
            let settings = app.world().resource::<PlayerSettings>();
            assert_eq!(row_value(SettingRow::Camera, settings, false), expected);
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
        // In the rows' order, tab by tab (spec 011).
        assert_eq!(toggles, [SettingRow::TimingMeter, SettingRow::CameraShake]);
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
        let value_of = |row: SettingRow| {
            values
                .iter()
                .find(|(each, _)| *each == row)
                .map(|(_, text)| text.as_str())
        };
        assert_eq!(value_of(SettingRow::Theme), Some("TV Broadcast"));
        assert_eq!(value_of(SettingRow::Volume), Some("60%"));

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
        assert!(texts.iter().any(|text| text == super::PREVIEW_SWING));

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
    fn without_touch_ui_settings_has_no_touch_rows_and_keeps_its_focus_order() {
        let mut app = desktop_ui_app(1280, 720);
        app.world_mut()
            .write_message(UiActionRequested(UiAction::OpenSettings));
        app.update();
        app.update();
        assert!(app.world().resource::<SettingsOverlay>().open);

        // The Settings focus order on the General tab (spec 011: the tabs, the shown tab's rows,
        // Back, Restore defaults), written out so a new stop fails this guard.
        let expected = [
            UiAction::ShowTab(SettingsTab::General),
            UiAction::ShowTab(SettingsTab::Customization),
            UiAction::ShowTab(SettingsTab::Video),
            UiAction::ShowTab(SettingsTab::Audio),
            UiAction::StepSetting(SettingRow::Batter, Step::Next),
            UiAction::StepSetting(SettingRow::Pitcher, Step::Next),
            UiAction::StepSetting(SettingRow::BallFlight, Step::Next),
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
        assert_eq!(
            visited[expected.len()],
            expected[0],
            "Tab wraps to the General tab"
        );

        let texts = shown_texts(&mut app);
        for label in ["Touch zones", "Left loads", "Right loads"] {
            assert!(
                !texts.iter().any(|text| text.contains(label)),
                "{label:?} shows without touch UI"
            );
        }
    }

    // --- Spec 006 US3: Touch zones row (T034) -----------------------------------------------

    use crate::platform::persistence::TouchZones;
    use crate::presentation::ui::test_support::{shown, touch_ui_app};

    fn open_settings(app: &mut App) {
        app.world_mut()
            .write_message(UiActionRequested(UiAction::OpenSettings));
        app.update();
        app.update();
        assert!(app.world().resource::<SettingsOverlay>().open);
    }

    fn act(app: &mut App, action: UiAction) {
        app.world_mut().write_message(UiActionRequested(action));
        app.update();
    }

    #[test]
    fn touch_zones_is_the_last_row_and_reads_left_or_right_loads() {
        // The last row of the General tab (spec 011).
        assert_eq!(
            SettingsTab::General.rows().last(),
            Some(&SettingRow::TouchZones)
        );
        assert!(SettingRow::TouchZones.is_stepper());
        let mut settings = PlayerSettings::default();
        assert_eq!(
            row_text(SettingRow::TouchZones, &settings, false),
            "Touch zones: Left loads"
        );
        settings.touch_zones = TouchZones::RightLoads;
        assert_eq!(
            row_value(SettingRow::TouchZones, &settings, false),
            "Right loads"
        );
    }

    #[test]
    fn either_arrow_flips_touch_zones_and_restore_defaults_resets_it() {
        for touch_ui in [true, false] {
            for step in [Step::Previous, Step::Next] {
                let mut settings = PlayerSettings::default();
                apply_step(&mut settings, SettingRow::TouchZones, step, touch_ui);
                assert_eq!(settings.touch_zones, TouchZones::RightLoads, "{step:?}");
                apply_step(&mut settings, SettingRow::TouchZones, step, touch_ui);
                assert_eq!(settings.touch_zones, TouchZones::LeftLoads, "{step:?}");
                apply_toggle(&mut settings, SettingRow::TouchZones);
                assert_eq!(settings.touch_zones, TouchZones::LeftLoads, "not a toggle");
            }
        }

        let mut app = touch_ui_app(1280, 720);
        open_settings(&mut app);
        act(
            &mut app,
            UiAction::StepSetting(SettingRow::TouchZones, Step::Previous),
        );
        assert_eq!(
            app.world().resource::<PlayerSettings>().touch_zones,
            TouchZones::RightLoads,
            "changed (and so saved) on the same frame"
        );
        act(&mut app, UiAction::RestoreDefaults);
        assert_eq!(
            app.world().resource::<PlayerSettings>().touch_zones,
            TouchZones::LeftLoads
        );
    }

    #[test]
    fn with_touch_ui_the_touch_zones_row_shows_and_is_the_last_focus_stop_before_back() {
        let mut app = touch_ui_app(1280, 720);
        open_settings(&mut app);
        let texts = shown_texts(&mut app);
        assert!(texts.iter().any(|text| text == "Touch zones"), "{texts:?}");
        assert!(texts.iter().any(|text| text == "Left loads"), "{texts:?}");

        // The General tab with touch UI (spec 011).
        let expected = [
            UiAction::ShowTab(SettingsTab::General),
            UiAction::ShowTab(SettingsTab::Customization),
            UiAction::ShowTab(SettingsTab::Video),
            UiAction::ShowTab(SettingsTab::Audio),
            UiAction::StepSetting(SettingRow::Batter, Step::Next),
            UiAction::StepSetting(SettingRow::Pitcher, Step::Next),
            UiAction::StepSetting(SettingRow::BallFlight, Step::Next),
            UiAction::ToggleSetting(SettingRow::TimingMeter),
            UiAction::StepSetting(SettingRow::TouchZones, Step::Next),
            UiAction::CloseSettings,
            UiAction::RestoreDefaults,
        ];
        let mut visited = vec![focused_action(&mut app)];
        for _ in 1..expected.len() {
            press(&mut app, KeyCode::Tab);
            visited.push(focused_action(&mut app));
        }
        assert_eq!(visited, expected, "Tab order");

        // Back up from Restore defaults past Back to the row; Left flips it, as either arrow does.
        press(&mut app, KeyCode::ArrowUp);
        press(&mut app, KeyCode::ArrowUp);
        assert_eq!(
            focused_action(&mut app),
            UiAction::StepSetting(SettingRow::TouchZones, Step::Next)
        );
        press(&mut app, KeyCode::ArrowLeft);
        assert_eq!(
            app.world().resource::<PlayerSettings>().touch_zones,
            TouchZones::RightLoads
        );
    }

    // --- Spec 006 US3: unmute through Volume (T034) -----------------------------------------

    fn muted(volume_percent: u8) -> PlayerSettings {
        PlayerSettings {
            sound_enabled: false,
            volume_percent,
            ..PlayerSettings::default()
        }
    }

    #[test]
    fn with_touch_ui_raising_volume_unmutes_at_the_new_level() {
        let mut settings = muted(40);
        apply_step(&mut settings, SettingRow::Volume, Step::Next, true);
        assert!(settings.sound_enabled);
        assert_eq!(settings.volume_percent, 50);
        assert_eq!(row_value(SettingRow::Volume, &settings, false), "50%");

        let mut silent = muted(0);
        apply_step(&mut silent, SettingRow::Volume, Step::Next, true);
        assert!(silent.sound_enabled);
        assert_eq!(row_value(SettingRow::Volume, &silent, false), "10%");
    }

    #[test]
    fn with_touch_ui_lowering_volume_stays_muted() {
        let mut settings = muted(40);
        apply_step(&mut settings, SettingRow::Volume, Step::Previous, true);
        assert!(!settings.sound_enabled);
        assert_eq!(settings.volume_percent, 30);
        assert_eq!(row_value(SettingRow::Volume, &settings, false), "Muted");
    }

    #[test]
    fn without_touch_ui_volume_steps_exactly_as_spec_005() {
        for step in [Step::Previous, Step::Next] {
            let mut settings = muted(40);
            apply_step(&mut settings, SettingRow::Volume, step, false);
            assert!(!settings.sound_enabled, "{step:?}");
            assert_eq!(
                settings.volume_percent,
                if step == Step::Next { 50 } else { 30 },
                "{step:?}"
            );
        }
        // Unmuted volume steps the same either way.
        for touch_ui in [true, false] {
            let mut settings = PlayerSettings {
                volume_percent: 40,
                ..PlayerSettings::default()
            };
            apply_step(&mut settings, SettingRow::Volume, Step::Next, touch_ui);
            assert!(settings.sound_enabled);
            assert_eq!(settings.volume_percent, 50);
        }
    }

    #[test]
    fn the_settings_arrow_unmutes_on_a_phone_but_not_on_a_desktop() {
        for (mut app, unmutes) in [
            (touch_ui_app(1280, 720), true),
            (desktop_ui_app(1280, 720), false),
        ] {
            app.insert_resource(muted(40));
            open_settings(&mut app);
            act(
                &mut app,
                UiAction::StepSetting(SettingRow::Volume, Step::Next),
            );
            let settings = app.world().resource::<PlayerSettings>();
            assert_eq!(settings.sound_enabled, unmutes);
            assert_eq!(settings.volume_percent, 50);
        }
    }

    // --- Spec 006 US3: compact Settings (T034, T040) ----------------------------------------

    use super::{SettingCell, SettingsGrid, SettingsPreview};
    use crate::presentation::ui::widgets::SettingValue;

    /// Each row's (grid row, label column, control column), in `SettingRow::ALL` order.
    fn placements(app: &mut App) -> Vec<(SettingRow, GridPlacement, GridPlacement)> {
        let world = app.world_mut();
        let mut cells: Vec<(SettingCell, Node)> = world
            .query::<(&SettingCell, &Node)>()
            .iter(world)
            .map(|(cell, node)| (*cell, node.clone()))
            .collect();
        cells.sort_by_key(|(cell, _)| {
            (
                SettingRow::ALL.iter().position(|row| *row == cell.row),
                cell.control,
            )
        });
        cells
            .chunks(2)
            .map(|pair| {
                let (label, control) = (&pair[0], &pair[1]);
                assert_eq!(label.0.row, control.0.row);
                assert_eq!(label.1.grid_row, control.1.grid_row, "{:?}", label.0.row);
                (label.0.row, label.1.grid_column, control.1.grid_column)
            })
            .collect()
    }

    fn grid_tracks(app: &mut App) -> usize {
        let world = app.world_mut();
        let grids: Vec<Node> = world
            .query_filtered::<&Node, With<SettingsGrid>>()
            .iter(world)
            .cloned()
            .collect();
        assert_eq!(grids.len(), 1);
        grids[0].grid_template_columns.len()
    }

    /// Each Settings row value's line break and, for steppers, minimum width.
    fn value_layouts(app: &mut App) -> Vec<(SettingRow, LineBreak, Val)> {
        let world = app.world_mut();
        world
            .query::<(&SettingValue, &TextLayout, &Node)>()
            .iter(world)
            .filter(|(value, ..)| SettingRow::ALL.contains(&value.0))
            .map(|(value, layout, node)| (value.0, layout.linebreak, node.min_width))
            .collect()
    }

    fn preview_shown(app: &mut App) -> bool {
        let world = app.world_mut();
        let preview = world
            .query_filtered::<Entity, With<SettingsPreview>>()
            .single(world)
            .unwrap();
        shown(world, preview)
    }

    #[test]
    fn compact_settings_use_two_columns_in_reading_order_without_the_preview() {
        let mut app = touch_ui_app(844, 390);
        open_settings(&mut app);
        assert!(!preview_shown(&mut app), "no preview");
        assert_eq!(
            grid_tracks(&mut app),
            4,
            "label | control | label | control"
        );
        // The shown tab's rows (General, with touch: spec 011), three on the left, two on the right.
        let shown = shown_rows(&mut app);
        assert_eq!(shown, SettingsTab::General.rows());
        let placed: Vec<_> = placements(&mut app)
            .into_iter()
            .filter(|(row, ..)| shown.contains(row))
            .collect();
        for (index, (row, label, control)) in placed.into_iter().enumerate() {
            let (grid_row, first) = if index < 3 {
                (index + 1, 1)
            } else {
                (index - 2, 3)
            };
            let row_start = |placement: GridPlacement| placement.get_start();
            assert_eq!(label, GridPlacement::start(first as i16), "{row:?}");
            assert_eq!(control, GridPlacement::start(first as i16 + 1), "{row:?}");
            let world = app.world_mut();
            let rows: Vec<GridPlacement> = world
                .query::<(&SettingCell, &Node)>()
                .iter(world)
                .filter(|(cell, _)| cell.row == row)
                .map(|(_, node)| node.grid_row)
                .collect();
            for placement in rows {
                assert_eq!(row_start(placement), Some(grid_row as i16), "{row:?}");
            }
        }

        // The controls share the panel's width: values may wrap, steppers have no fixed minimum.
        for (row, linebreak, min_width) in value_layouts(&mut app) {
            assert_eq!(linebreak, LineBreak::WordBoundary, "{row:?}");
            assert_eq!(min_width, Val::Auto, "{row:?}");
        }

        // Focus still runs down the left column, then the right: the rows' own order, after the
        // tabs.
        for _ in SettingsTab::ALL {
            press(&mut app, KeyCode::Tab);
        }
        let mut visited = vec![focused_action(&mut app)];
        for _ in 1..shown.len() {
            press(&mut app, KeyCode::Tab);
            visited.push(focused_action(&mut app));
        }
        let rows: Vec<SettingRow> = visited
            .into_iter()
            .map(|action| match action {
                UiAction::StepSetting(row, _) | UiAction::ToggleSetting(row) => row,
                other => panic!("{other:?} is not a row"),
            })
            .collect();
        assert_eq!(rows, shown);
    }

    #[test]
    fn tall_windows_keep_one_column_beside_the_preview() {
        for mut app in [touch_ui_app(1024, 768), desktop_ui_app(1280, 720)] {
            open_settings(&mut app);
            act(&mut app, UiAction::ShowTab(SettingsTab::Video));
            app.update();
            assert!(preview_shown(&mut app));
            assert_eq!(grid_tracks(&mut app), 2);
            for (row, label, control) in placements(&mut app) {
                assert_eq!(label, GridPlacement::DEFAULT, "{row:?}");
                assert_eq!(control, GridPlacement::DEFAULT, "{row:?}");
            }
            for (row, linebreak, min_width) in value_layouts(&mut app) {
                assert_eq!(linebreak, LineBreak::NoWrap, "{row:?}");
                let expected = if row.is_stepper() {
                    Val::Px(crate::presentation::theme::zones::SETTING_VALUE_MIN_WIDTH_PX)
                } else {
                    Val::Auto
                };
                assert_eq!(min_width, expected, "{row:?}");
            }
        }
    }

    // --- Spec 009 T017: the Camera row's four texts fit its control ---

    #[test]
    fn every_camera_choice_fits_between_its_arrows_in_every_theme_and_size() {
        use crate::presentation::ui::layout_support::{SCREENS, drawn_rect, laid_out_app, settle};
        use bevy::text::TextLayoutInfo;

        for (width, height, touch) in SCREENS {
            for theme in ThemeId::ALL {
                for ui_size in UiSize::ALL {
                    let settings = PlayerSettings {
                        theme,
                        ui_size,
                        ..PlayerSettings::default()
                    };
                    let mut app = laid_out_app(width, height, touch, settings);
                    open_settings(&mut app);
                    // The Camera row is on the Video tab (spec 011).
                    act(&mut app, UiAction::ShowTab(SettingsTab::Video));
                    for _ in 0..4 {
                        act(
                            &mut app,
                            UiAction::StepSetting(SettingRow::Camera, Step::Next),
                        );
                        settle(&mut app);
                        let world = app.world_mut();
                        let shown = row_value(SettingRow::Camera, world.resource(), false);
                        let context = format!("{width}x{height} {theme:?} {ui_size:?} {shown:?}");
                        let value = world
                            .query::<(Entity, &SettingValue)>()
                            .iter(world)
                            .find(|(_, value)| value.0 == SettingRow::Camera)
                            .map(|(entity, _)| entity)
                            .expect("the Camera row's value");
                        let world = app.world();
                        assert_eq!(world.get::<Text>(value).unwrap().0, shown, "{context}");
                        let stepper = world.get::<ChildOf>(value).unwrap().parent();
                        let parts: Vec<Rect> = world
                            .get::<Children>(stepper)
                            .unwrap()
                            .iter()
                            .map(|part| drawn_rect(world, part))
                            .collect();
                        let [previous, text, next] = parts[..] else {
                            panic!("{context}: two arrows and a value");
                        };
                        assert!(
                            previous.max.x <= text.min.x + 0.5 && text.max.x <= next.min.x + 0.5,
                            "{context}: {parts:?}"
                        );
                        let drawn = world.get::<TextLayoutInfo>(value).unwrap().size;
                        assert!(
                            drawn.x <= text.width() + 0.5 && drawn.y <= text.height() + 0.5,
                            "{context}: {drawn} in {text:?}"
                        );
                        // Two lines at most on a phone, so the row never gets taller.
                        let row = drawn_rect(world, stepper).height();
                        assert!(row <= previous.height() + 0.5, "{context}: {row} tall");
                    }
                }
            }
        }
    }

    // --- Spec 010: Ball flight, and room for it ---

    #[test]
    fn the_ball_flight_row_steps_both_ways_and_restore_defaults_puts_it_back() {
        let mut settings = PlayerSettings::default();
        let mut step = |step| {
            apply_step(&mut settings, SettingRow::BallFlight, step, false);
            row_text(SettingRow::BallFlight, &settings, false)
        };
        assert_eq!(step(Step::Next), "Ball flight: Quick");
        assert_eq!(step(Step::Next), "Ball flight: Turbo");
        assert_eq!(step(Step::Next), "Ball flight: Natural");
        assert_eq!(step(Step::Previous), "Ball flight: Turbo");
        settings.restore_defaults();
        assert_eq!(settings, PlayerSettings::default());
    }

    // --- Spec 011 T012: the Batter row ---

    use crate::game::pitching::{Hand, MatchUp};

    #[test]
    fn the_batter_row_steps_both_ways_and_restore_defaults_puts_it_back() {
        assert!(SettingRow::Batter.is_stepper());
        assert_eq!(
            row_text(SettingRow::Batter, &PlayerSettings::default(), false),
            "Batter: Right"
        );
        for first in [Step::Next, Step::Previous] {
            let mut settings = PlayerSettings::default();
            let mut step = |step| {
                apply_step(&mut settings, SettingRow::Batter, step, false);
                row_text(SettingRow::Batter, &settings, false)
            };
            assert_eq!(step(first), "Batter: Left", "{first:?}");
            assert_eq!(step(first), "Batter: Right", "{first:?}: two values wrap");
            assert_eq!(step(first), "Batter: Left", "{first:?}");
            let mut toggled = settings;
            apply_toggle(&mut toggled, SettingRow::Batter);
            assert_eq!(toggled, settings, "a stepper, not a toggle");
            settings.restore_defaults();
            assert_eq!(settings.batter_hand, Hand::Right);
        }
    }

    #[test]
    fn the_batter_row_changes_by_key_and_by_its_arrows_and_saves_at_once() {
        // By its arrows: a click and a tap both send the row's step.
        for mut app in [desktop_ui_app(1280, 720), touch_ui_app(1280, 720)] {
            open_settings(&mut app);
            act(
                &mut app,
                UiAction::StepSetting(SettingRow::Batter, Step::Previous),
            );
            assert_eq!(
                app.world().resource::<PlayerSettings>().batter_hand,
                Hand::Left,
                "changed (and so saved) on the same frame"
            );
            assert!(shown_texts(&mut app).iter().any(|text| text == "Left"));
            act(&mut app, UiAction::RestoreDefaults);
            assert_eq!(
                app.world().resource::<PlayerSettings>().batter_hand,
                Hand::Right
            );
        }
        // By key: Tab to the row, then Right and Left.
        let mut app = desktop_ui_app(1280, 720);
        open_settings(&mut app);
        while focused_action(&mut app) != UiAction::StepSetting(SettingRow::Batter, Step::Next) {
            press(&mut app, KeyCode::Tab);
        }
        press(&mut app, KeyCode::ArrowRight);
        assert_eq!(
            app.world().resource::<PlayerSettings>().batter_hand,
            Hand::Left
        );
        press(&mut app, KeyCode::ArrowLeft);
        assert_eq!(
            app.world().resource::<PlayerSettings>().batter_hand,
            Hand::Right
        );
    }

    // --- Spec 011 T020: the Pitcher row ---

    #[test]
    fn the_pitcher_row_steps_both_ways_and_restore_defaults_puts_it_back() {
        assert!(SettingRow::Pitcher.is_stepper());
        let at = |row| SettingRow::ALL.iter().position(|&other| other == row);
        assert_eq!(
            at(SettingRow::Pitcher),
            at(SettingRow::Batter).map(|batter| batter + 1)
        );
        assert_eq!(
            row_text(SettingRow::Pitcher, &PlayerSettings::default(), false),
            "Pitcher: Right"
        );
        for first in [Step::Next, Step::Previous] {
            let mut settings = PlayerSettings::default();
            let mut step = |step| {
                apply_step(&mut settings, SettingRow::Pitcher, step, false);
                row_text(SettingRow::Pitcher, &settings, false)
            };
            assert_eq!(step(first), "Pitcher: Left", "{first:?}");
            assert_eq!(step(first), "Pitcher: Right", "{first:?}: two values wrap");
            assert_eq!(step(first), "Pitcher: Left", "{first:?}");
            assert_eq!(settings.batter_hand, Hand::Right, "the batter stays");
            let mut toggled = settings;
            apply_toggle(&mut toggled, SettingRow::Pitcher);
            assert_eq!(toggled, settings, "a stepper, not a toggle");
            settings.restore_defaults();
            assert_eq!(settings.pitcher_hand, Hand::Right);
        }
    }

    #[test]
    fn the_pitcher_row_changes_by_key_and_by_its_arrows_and_saves_at_once() {
        for mut app in [desktop_ui_app(1280, 720), touch_ui_app(1280, 720)] {
            open_settings(&mut app);
            act(
                &mut app,
                UiAction::StepSetting(SettingRow::Pitcher, Step::Next),
            );
            let settings = *app.world().resource::<PlayerSettings>();
            assert_eq!(
                settings.pitcher_hand,
                Hand::Left,
                "changed (and so saved) at once"
            );
            assert_eq!(settings.match_up().pitcher, Hand::Left);
            act(&mut app, UiAction::RestoreDefaults);
            assert_eq!(
                app.world().resource::<PlayerSettings>().pitcher_hand,
                Hand::Right
            );
        }
        let mut app = desktop_ui_app(1280, 720);
        open_settings(&mut app);
        while focused_action(&mut app) != UiAction::StepSetting(SettingRow::Pitcher, Step::Next) {
            press(&mut app, KeyCode::Tab);
        }
        press(&mut app, KeyCode::ArrowLeft);
        assert_eq!(
            app.world().resource::<PlayerSettings>().pitcher_hand,
            Hand::Left
        );
        press(&mut app, KeyCode::ArrowRight);
        assert_eq!(
            app.world().resource::<PlayerSettings>().pitcher_hand,
            Hand::Right
        );
    }

    // --- Spec 011 T025: a hand changed mid-round waits for the next round ---

    /// The text a row's control shows.
    fn value_shown(app: &mut App, row: SettingRow) -> String {
        let world = app.world_mut();
        world
            .query::<(&SettingValue, &Text)>()
            .iter(world)
            .find(|(value, _)| value.0 == row)
            .map(|(_, text)| text.0.clone())
            .expect("the row's value")
    }

    /// Starts a round with the settings' hands, pauses it and opens Settings.
    fn pause_a_round_in_settings(app: &mut App) {
        app.world_mut().write_message(StartRound);
        app.update();
        app.world_mut().write_message(PauseRequested);
        app.update();
        assert_eq!(
            app.world().resource::<Initialization>().state(),
            RoundState::Paused
        );
        open_settings(app);
    }

    #[test]
    fn only_a_hand_unlike_the_paused_rounds_reads_next_round() {
        for batter in Hand::ALL {
            for pitcher in Hand::ALL {
                for round_batter in Hand::ALL {
                    for round_pitcher in Hand::ALL {
                        let settings = PlayerSettings {
                            batter_hand: batter,
                            pitcher_hand: pitcher,
                            ..PlayerSettings::default()
                        };
                        let round = Some(MatchUp {
                            batter: round_batter,
                            pitcher: round_pitcher,
                        });
                        for (row, hand, rounds) in [
                            (SettingRow::Batter, batter, round_batter),
                            (SettingRow::Pitcher, pitcher, round_pitcher),
                        ] {
                            let plain = hand.name().to_owned();
                            let expected = if hand == rounds {
                                plain.clone()
                            } else {
                                format!("{plain}, next round")
                            };
                            assert_eq!(panel_value(row, &settings, false, round), expected);
                            assert_eq!(panel_value(row, &settings, false, None), plain);
                        }
                        for row in SettingRow::ALL {
                            if !matches!(row, SettingRow::Batter | SettingRow::Pitcher) {
                                assert_eq!(
                                    panel_value(row, &settings, false, round),
                                    row_value(row, &settings, false),
                                    "{row:?}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_hand_changed_while_paused_says_next_round_until_it_is_put_back_or_the_next_round_starts() {
        let mut app = desktop_ui_app(1280, 720);
        let step = |app: &mut App, row| {
            act(app, UiAction::StepSetting(row, Step::Next));
        };
        let hands = |app: &mut App| {
            [SettingRow::Batter, SettingRow::Pitcher].map(|row| value_shown(app, row))
        };
        // On the title a change is already the next round's.
        open_settings(&mut app);
        step(&mut app, SettingRow::Pitcher);
        assert_eq!(hands(&mut app), ["Right", "Left"], "the title");
        act(&mut app, UiAction::CloseSettings);

        pause_a_round_in_settings(&mut app);
        assert_eq!(hands(&mut app), ["Right", "Left"], "as the round's");
        step(&mut app, SettingRow::Batter);
        assert_eq!(hands(&mut app), ["Left, next round", "Left"]);
        step(&mut app, SettingRow::Pitcher);
        assert_eq!(hands(&mut app), ["Left, next round", "Right, next round"]);
        step(&mut app, SettingRow::Batter);
        assert_eq!(hands(&mut app), ["Right", "Right, next round"], "put back");

        // Restarting is the next round.
        act(&mut app, UiAction::CloseSettings);
        act(&mut app, UiAction::Restart);
        app.world_mut().write_message(PauseRequested);
        app.update();
        open_settings(&mut app);
        assert_eq!(hands(&mut app), ["Right", "Right"], "the next round");
    }

    #[test]
    fn next_round_fits_between_its_arrows_on_every_screen_theme_and_size() {
        use crate::presentation::ui::UiScreen;
        use crate::presentation::ui::layout_support::{
            FIT_LIST, assert_menu_fits, drawn_rect, laid_out_app, settle,
        };
        use bevy::text::TextLayoutInfo;

        for (width, height, touch) in FIT_LIST {
            for theme in ThemeId::ALL {
                for ui_size in UiSize::ALL {
                    // Both rounds, so both words are measured.
                    for hand in Hand::ALL {
                        let settings = PlayerSettings {
                            theme,
                            ui_size,
                            batter_hand: hand,
                            pitcher_hand: hand,
                            ..PlayerSettings::default()
                        };
                        let mut app = laid_out_app(width, height, touch, settings);
                        pause_a_round_in_settings(&mut app);
                        for row in [SettingRow::Batter, SettingRow::Pitcher] {
                            act(&mut app, UiAction::StepSetting(row, Step::Next));
                        }
                        settle(&mut app);
                        let context = format!("{width}x{height} {theme:?} {ui_size:?} {hand:?}");
                        assert_menu_fits(&mut app, UiScreen::Settings, &context);
                        for row in [SettingRow::Batter, SettingRow::Pitcher] {
                            assert!(
                                value_shown(&mut app, row).ends_with(", next round"),
                                "{context}"
                            );
                            let world = app.world_mut();
                            let value = world
                                .query::<(Entity, &SettingValue)>()
                                .iter(world)
                                .find(|(_, value)| value.0 == row)
                                .map(|(entity, _)| entity)
                                .expect("the row's value");
                            let world = app.world();
                            let text = drawn_rect(world, value);
                            // The letters, not the layout's width: a small phone wraps the value,
                            // and its width then counts the space the line broke at.
                            let laid_out = world.get::<TextLayoutInfo>(value).unwrap();
                            assert!(!laid_out.glyphs.is_empty(), "{context}");
                            for glyph in &laid_out.glyphs {
                                let half = glyph.atlas_info.rect.width() / 2.0;
                                assert!(
                                    glyph.position.x - half >= -0.5
                                        && glyph.position.x + half <= text.width() + 0.5,
                                    "{context}: a letter at {} in {text:?}",
                                    glyph.position
                                );
                            }
                            assert!(
                                laid_out.size.y <= text.height() + 0.5,
                                "{context}: {} in {text:?}",
                                laid_out.size
                            );
                            // The row is no taller than its arrows, so nothing moves as it changes.
                            let stepper = world.get::<ChildOf>(value).unwrap().parent();
                            let arrow = world.get::<Children>(stepper).unwrap()[0];
                            let [row, arrow] =
                                [stepper, arrow].map(|part| drawn_rect(world, part).height());
                            assert!(row <= arrow + 0.5, "{context}: {row} tall, arrow {arrow}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn settings_fits_every_screen_theme_and_size_with_every_value_shown() {
        use super::SettingsTab;
        use crate::presentation::ui::UiScreen;
        use crate::presentation::ui::layout_support::{
            FIT_LIST, assert_menu_fits, drawn_rect, laid_out_app, settle,
        };
        use crate::presentation::ui::widgets::{TOUCH_TARGET_PX, UiButton};

        // Spec 011: every screen of the fit list, in every tab.
        for (width, height, touch) in FIT_LIST {
            for theme in ThemeId::ALL {
                for ui_size in UiSize::ALL {
                    let settings = PlayerSettings {
                        theme,
                        ui_size,
                        ..PlayerSettings::default()
                    };
                    let mut app = laid_out_app(width, height, touch, settings);
                    open_settings(&mut app);
                    settle(&mut app);
                    for tab in SettingsTab::ALL {
                        act(&mut app, UiAction::ShowTab(tab));
                        settle(&mut app);
                        // Four turns show every value of every row but Volume's, and end as they began
                        // for Camera. The theme and size stay, being the case under test.
                        for turn in 0..4 {
                            let context = format!(
                                "{width}x{height} {theme:?} {ui_size:?} {tab:?} turn {turn}"
                            );
                            assert_menu_fits(&mut app, UiScreen::Settings, &context);
                            assert_picture_where_it_belongs(&mut app, tab, &context);
                            let world = app.world_mut();
                            let buttons: Vec<_> = world
                                .query::<(Entity, &UiButton, &ComputedNode)>()
                                .iter(world)
                                .filter(|(.., node)| node.size().x > 0.0)
                                .map(|(entity, button, _)| (entity, button.action))
                                .collect();
                            for (entity, action) in buttons {
                                let size = drawn_rect(app.world(), entity).size();
                                assert!(
                                    !touch || size.min_element() >= TOUCH_TARGET_PX - 0.5,
                                    "{context}: {action:?} is {size}"
                                );
                            }
                            for row in SettingRow::ALL {
                                if matches!(row, SettingRow::Theme | SettingRow::InterfaceSize) {
                                    continue;
                                }
                                act(
                                    &mut app,
                                    if row.is_stepper() {
                                        UiAction::StepSetting(row, Step::Next)
                                    } else {
                                        UiAction::ToggleSetting(row)
                                    },
                                );
                            }
                            settle(&mut app);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_window_made_short_and_tall_again_gets_its_settings_back() {
        use crate::presentation::ui::layout_support::{laid_out_app, settle};

        let nodes = |app: &mut App| {
            let world = app.world_mut();
            world
                .query::<&Node>()
                .iter(world)
                .cloned()
                .collect::<Vec<_>>()
        };
        let mut app = laid_out_app(1024, 768, true, PlayerSettings::default());
        open_settings(&mut app);
        settle(&mut app);
        let before = nodes(&mut app);
        for height in [390.0, 768.0] {
            let world = app.world_mut();
            let mut window = world.query::<&mut Window>().single_mut(world).unwrap();
            window.resolution.set(1024.0, height);
            settle(&mut app);
            assert_eq!(nodes(&mut app) == before, height == 768.0, "{height}");
        }
    }

    // --- Spec 011 US4: Settings in tabs (T032) ---------------------------------------------

    use super::{SETTINGS_HEADING, SettingsActions, SettingsTab};

    /// A row's focus stop: its stepper or its toggle.
    fn row_stop(row: SettingRow) -> UiAction {
        if row.is_stepper() {
            UiAction::StepSetting(row, Step::Next)
        } else {
            UiAction::ToggleSetting(row)
        }
    }

    /// The rows whose label shows, in the order they were spawned.
    fn shown_rows(app: &mut App) -> Vec<SettingRow> {
        let world = app.world_mut();
        let cells: Vec<(Entity, SettingCell)> = world
            .query::<(Entity, &SettingCell)>()
            .iter(world)
            .map(|(entity, cell)| (entity, *cell))
            .collect();
        let mut rows: Vec<SettingRow> = cells
            .into_iter()
            .filter(|(entity, cell)| !cell.control && shown(world, *entity))
            .map(|(_, cell)| cell.row)
            .collect();
        rows.sort_by_key(|row| SettingRow::ALL.iter().position(|other| other == row));
        rows
    }

    /// The focus stops from the focused one round to it again, by Tab.
    fn tab_cycle(app: &mut App) -> Vec<UiAction> {
        let first = focused_action(app);
        let mut visited = vec![first];
        for _ in 0..40 {
            press(app, KeyCode::Tab);
            let action = focused_action(app);
            if action == first {
                return visited;
            }
            visited.push(action);
        }
        panic!("focus never came round: {visited:?}");
    }

    /// The tabbed focus order: the tabs, the shown tab's rows, Back, Restore defaults.
    fn tabbed_order(rows: &[SettingRow]) -> Vec<UiAction> {
        let mut order: Vec<UiAction> = SettingsTab::ALL.map(UiAction::ShowTab).to_vec();
        order.extend(rows.iter().map(|row| row_stop(*row)));
        order.extend([UiAction::CloseSettings, UiAction::RestoreDefaults]);
        order
    }

    #[test]
    fn the_four_tabs_hold_their_rows_in_order_and_every_row_is_in_one_tab() {
        use SettingRow as R;
        assert_eq!(
            SettingsTab::ALL.map(SettingsTab::label),
            ["General", "Customization", "Video", "Audio"]
        );
        assert_eq!(
            SettingsTab::General.rows(),
            [
                R::Batter,
                R::Pitcher,
                R::BallFlight,
                R::TimingMeter,
                R::TouchZones
            ]
        );
        assert_eq!(
            SettingsTab::Customization.rows(),
            [R::Bat, R::BatColor, R::BatShape, R::TeamColor, R::SkinTone]
        );
        assert_eq!(
            SettingsTab::Video.rows(),
            [
                R::Theme,
                R::InterfaceSize,
                R::Camera,
                R::CameraShake,
                R::ReducedMotion
            ]
        );
        assert_eq!(SettingsTab::Audio.rows(), [R::Volume]);
        // The panel's rows are the tabs' rows, tab by tab, so the focus order follows the tabs.
        let by_tab: Vec<SettingRow> = SettingsTab::ALL
            .iter()
            .flat_map(|tab| tab.rows().iter().copied())
            .collect();
        assert_eq!(by_tab, SettingRow::ALL);
        assert_eq!(SettingsOverlay::default().tab, SettingsTab::General);
    }

    #[test]
    fn each_tab_shows_exactly_its_rows_with_touch_and_without() {
        for touch in [false, true] {
            let mut app = if touch {
                touch_ui_app(1280, 720)
            } else {
                desktop_ui_app(1280, 720)
            };
            open_settings(&mut app);
            for tab in SettingsTab::ALL {
                act(&mut app, UiAction::ShowTab(tab));
                let expected: Vec<SettingRow> = tab
                    .rows()
                    .iter()
                    .copied()
                    .filter(|row| touch || !row.touch_only())
                    // The default bat is wood (spec 012).
                    .filter(|row| !row.aluminum_only())
                    .collect();
                assert_eq!(shown_rows(&mut app), expected, "{tab:?} touch {touch}");
                let texts = shown_texts(&mut app);
                for label in [
                    "General",
                    "Customization",
                    "Video",
                    "Audio",
                    "Back",
                    "Restore defaults",
                ] {
                    assert!(
                        texts.iter().any(|text| text == label),
                        "{label:?} on {tab:?} touch {touch}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_tab_line_sits_under_the_heading_and_the_shown_tab_is_the_primary_button() {
        use crate::presentation::theme::ButtonKind;
        use crate::presentation::ui::roles::ButtonRole;
        use crate::presentation::ui::widgets::UiButton;

        let mut app = desktop_ui_app(1280, 720);
        open_settings(&mut app);
        for tab in SettingsTab::ALL {
            act(&mut app, UiAction::ShowTab(tab));
            let world = app.world_mut();
            let panel = world
                .query_filtered::<&ChildOf, With<SettingsActions>>()
                .single(world)
                .expect("the actions row")
                .parent();
            let world = app.world();
            let parts = world.get::<Children>(panel).expect("the panel's parts");
            assert!(
                world
                    .get::<Text>(parts[0])
                    .is_some_and(|text| text.0 == SETTINGS_HEADING),
                "the heading comes first"
            );
            let line: Vec<(UiAction, ButtonKind)> = world
                .get::<Children>(parts[1])
                .expect("the tab line")
                .iter()
                .filter_map(|button| {
                    Some((
                        world.get::<UiButton>(button)?.action,
                        world.get::<ButtonRole>(button)?.kind,
                    ))
                })
                .collect();
            let expected: Vec<(UiAction, ButtonKind)> = SettingsTab::ALL
                .map(|each| {
                    let kind = if each == tab {
                        ButtonKind::Primary
                    } else {
                        ButtonKind::Secondary
                    };
                    (UiAction::ShowTab(each), kind)
                })
                .to_vec();
            assert_eq!(line, expected, "{tab:?}");
        }
    }

    #[test]
    fn the_focus_order_is_the_tabs_then_the_shown_rows_then_back_and_restore() {
        use SettingRow as R;
        for touch in [false, true] {
            let mut app = if touch {
                touch_ui_app(1280, 720)
            } else {
                desktop_ui_app(1280, 720)
            };
            open_settings(&mut app);
            assert_eq!(
                focused_action(&mut app),
                UiAction::ShowTab(SettingsTab::General),
                "opens on the General tab's button"
            );
            let mut general = vec![R::Batter, R::Pitcher, R::BallFlight, R::TimingMeter];
            if touch {
                general.push(R::TouchZones);
            }
            assert_eq!(tab_cycle(&mut app), tabbed_order(&general), "touch {touch}");
            let video = [
                R::Theme,
                R::InterfaceSize,
                R::Camera,
                R::CameraShake,
                R::ReducedMotion,
            ];
            for (tab, rows) in [
                (
                    SettingsTab::Customization,
                    &[R::Bat, R::BatColor, R::TeamColor, R::SkinTone][..],
                ),
                (SettingsTab::Video, &video[..]),
                (SettingsTab::Audio, &[R::Volume]),
            ] {
                act(&mut app, UiAction::ShowTab(tab));
                let cycle = tab_cycle(&mut app);
                let start = cycle
                    .iter()
                    .position(|action| *action == UiAction::ShowTab(SettingsTab::General))
                    .expect("the General tab is a stop");
                let mut from_general = cycle[start..].to_vec();
                from_general.extend_from_slice(&cycle[..start]);
                assert_eq!(from_general, tabbed_order(rows), "{tab:?} touch {touch}");
            }
        }
    }

    #[test]
    fn a_tab_is_shown_by_enter_space_click_and_tap_and_focus_stays_on_its_button() {
        for touch in [false, true] {
            let mut app = if touch {
                touch_ui_app(1280, 720)
            } else {
                desktop_ui_app(1280, 720)
            };
            open_settings(&mut app);
            press(&mut app, KeyCode::Tab);
            press(&mut app, KeyCode::Enter);
            assert_eq!(
                app.world().resource::<SettingsOverlay>().tab,
                SettingsTab::Customization
            );
            assert_eq!(
                focused_action(&mut app),
                UiAction::ShowTab(SettingsTab::Customization)
            );
            assert_eq!(
                shown_rows(&mut app),
                [
                    SettingRow::Bat,
                    SettingRow::BatColor,
                    SettingRow::TeamColor,
                    SettingRow::SkinTone
                ]
            );
            press(&mut app, KeyCode::Tab);
            press(&mut app, KeyCode::Enter);
            assert_eq!(
                app.world().resource::<SettingsOverlay>().tab,
                SettingsTab::Video
            );
            assert_eq!(
                focused_action(&mut app),
                UiAction::ShowTab(SettingsTab::Video)
            );
            assert_eq!(shown_rows(&mut app), SettingsTab::Video.rows());
            press(&mut app, KeyCode::Tab);
            press(&mut app, KeyCode::Space);
            assert_eq!(
                app.world().resource::<SettingsOverlay>().tab,
                SettingsTab::Audio
            );
            assert_eq!(
                focused_action(&mut app),
                UiAction::ShowTab(SettingsTab::Audio)
            );
            // A click or a tap on a tab is its button's action (update_buttons also moves focus
            // to the button pressed; the browser tests press the real buttons).
            act(&mut app, UiAction::ShowTab(SettingsTab::General));
            assert_eq!(
                app.world().resource::<SettingsOverlay>().tab,
                SettingsTab::General
            );
            assert_eq!(shown_rows(&mut app)[0], SettingRow::Batter, "touch {touch}");
            // Nothing else changes: a tab is not a setting.
            assert_eq!(
                *app.world().resource::<PlayerSettings>(),
                PlayerSettings::default()
            );
        }
    }

    #[test]
    fn settings_opens_on_general_then_on_the_tab_and_stop_it_was_left_on() {
        let mut app = desktop_ui_app(1280, 720);
        open_settings(&mut app);
        assert_eq!(
            app.world().resource::<SettingsOverlay>().tab,
            SettingsTab::General
        );
        // Past Customization and Video to Audio.
        for _ in 0..3 {
            press(&mut app, KeyCode::Tab);
        }
        press(&mut app, KeyCode::Enter);
        press(&mut app, KeyCode::Tab);
        assert_eq!(focused_action(&mut app), row_stop(SettingRow::Volume));
        press(&mut app, KeyCode::Escape);
        app.update();
        assert!(!app.world().resource::<SettingsOverlay>().open);

        open_settings(&mut app);
        assert_eq!(
            app.world().resource::<SettingsOverlay>().tab,
            SettingsTab::Audio
        );
        assert_eq!(shown_rows(&mut app), [SettingRow::Volume]);
        assert_eq!(focused_action(&mut app), row_stop(SettingRow::Volume));

        // Where the stop left is not shown any more, focus opens on the shown tab's button.
        press(&mut app, KeyCode::Escape);
        app.update();
        app.world_mut()
            .resource_mut::<SettingsOverlay>()
            .focused_row = 50;
        open_settings(&mut app);
        assert_eq!(
            focused_action(&mut app),
            UiAction::ShowTab(SettingsTab::Audio)
        );
    }

    #[test]
    fn restore_defaults_from_audio_resets_every_tab_and_keeps_audio_shown() {
        let mut app = touch_ui_app(1280, 720);
        {
            let mut settings = app.world_mut().resource_mut::<PlayerSettings>();
            for row in SettingRow::ALL {
                if row.is_stepper() {
                    apply_step(&mut settings, row, Step::Next, true);
                } else {
                    apply_toggle(&mut settings, row);
                }
            }
        }
        let changed = *app.world().resource::<PlayerSettings>();
        let mut expected = changed;
        expected.restore_defaults();
        assert_ne!(changed, expected, "every tab had a change");
        open_settings(&mut app);
        act(&mut app, UiAction::ShowTab(SettingsTab::Audio));
        act(&mut app, UiAction::RestoreDefaults);
        assert_eq!(*app.world().resource::<PlayerSettings>(), expected);
        assert_eq!(
            app.world().resource::<SettingsOverlay>().tab,
            SettingsTab::Audio
        );
        app.update();
        assert_eq!(shown_rows(&mut app), [SettingRow::Volume]);
    }

    /// Each shown row's (grid row, label column), from its label and control cells.
    fn shown_placements(app: &mut App) -> Vec<(SettingRow, Option<i16>, Option<i16>)> {
        let rows = shown_rows(app);
        placements(app)
            .into_iter()
            .filter(|(row, ..)| rows.contains(row))
            .map(|(row, label, control)| {
                let world = app.world_mut();
                let line = world
                    .query::<(&SettingCell, &Node)>()
                    .iter(world)
                    .find(|(cell, _)| cell.row == row)
                    .map(|(_, node)| node.grid_row.get_start())
                    .unwrap_or_default();
                assert_eq!(
                    control.get_start(),
                    label.get_start().map(|start| start + 1)
                );
                (row, line, label.get_start())
            })
            .collect()
    }

    #[test]
    fn compact_settings_split_each_tab_three_and_two_three_and_two_and_one() {
        use SettingRow as R;
        let mut app = touch_ui_app(863, 360);
        open_settings(&mut app);
        // (tab, [(row, grid row, label column)]).
        type Case = (SettingsTab, &'static [(SettingRow, i16, i16)]);
        let cases: [Case; 4] = [
            (
                SettingsTab::General,
                &[
                    (R::Batter, 1, 1),
                    (R::Pitcher, 2, 1),
                    (R::BallFlight, 3, 1),
                    (R::TimingMeter, 1, 3),
                    (R::TouchZones, 2, 3),
                ],
            ),
            (
                SettingsTab::Customization,
                &[
                    (R::Bat, 1, 1),
                    (R::BatColor, 2, 1),
                    (R::TeamColor, 1, 3),
                    (R::SkinTone, 2, 3),
                ],
            ),
            (
                SettingsTab::Video,
                &[
                    (R::Theme, 1, 1),
                    (R::InterfaceSize, 2, 1),
                    (R::Camera, 3, 1),
                    (R::CameraShake, 1, 3),
                    (R::ReducedMotion, 2, 3),
                ],
            ),
            (SettingsTab::Audio, &[(R::Volume, 1, 1)]),
        ];
        for (tab, expected) in cases {
            act(&mut app, UiAction::ShowTab(tab));
            app.update();
            let expected: Vec<_> = expected
                .iter()
                .map(|(row, line, column)| (*row, Some(*line), Some(*column)))
                .collect();
            assert_eq!(shown_placements(&mut app), expected, "{tab:?}");
        }
    }

    #[test]
    fn the_preview_shows_on_the_video_tab_only_where_the_rows_leave_it_room() {
        use crate::presentation::ui::layout_support::{laid_out_app, settle};
        use SettingsTab::{Audio, Customization, General, Video};

        // (width, height, touch, size, tab, shown): only Video holds Theme and Interface size, the
        // two settings the preview shows. A tablet at the Large size has no room beside Video's
        // rows; the smaller tablet and the desktop have room.
        let cases = [
            (1280, 720, false, UiSize::Medium, General, false),
            (1280, 720, false, UiSize::Medium, Customization, false),
            (1280, 720, false, UiSize::Medium, Video, true),
            (1280, 720, false, UiSize::Medium, Audio, false),
            (1194, 834, true, UiSize::Large, Video, false),
            (1194, 834, true, UiSize::Large, Audio, false),
            (1194, 834, true, UiSize::Medium, Video, true),
            (1024, 640, true, UiSize::Large, Video, true),
            (1024, 640, true, UiSize::Large, General, false),
            (1280, 720, false, UiSize::Large, Video, true),
            (863, 360, true, UiSize::Small, Video, false),
        ];
        for (width, height, touch, ui_size, tab, expected) in cases {
            let settings = PlayerSettings {
                theme: ThemeId::Minimal,
                ui_size,
                ..PlayerSettings::default()
            };
            let mut app = laid_out_app(width, height, touch, settings);
            open_settings(&mut app);
            act(&mut app, UiAction::ShowTab(tab));
            settle(&mut app);
            assert_eq!(
                preview_shown(&mut app),
                expected,
                "{width}x{height} {ui_size:?} {tab:?}"
            );
        }
        // Back to Video from a tab without the preview: it shows again.
        let mut app = laid_out_app(1280, 720, false, PlayerSettings::default());
        open_settings(&mut app);
        for tab in [SettingsTab::Audio, SettingsTab::Video] {
            act(&mut app, UiAction::ShowTab(tab));
            settle(&mut app);
        }
        assert!(preview_shown(&mut app), "Video again");
    }

    #[test]
    fn without_the_preview_the_rows_sit_in_the_middle_of_the_panel() {
        use crate::presentation::ui::layout_support::{drawn_rect, laid_out_app, settle};

        // (width, height, touch, size, tab): a tab without the preview, and Video where the
        // preview has no room.
        let cases = [
            (1280, 720, false, UiSize::Medium, SettingsTab::General),
            (1280, 720, false, UiSize::Small, SettingsTab::Audio),
            (1024, 640, true, UiSize::Medium, SettingsTab::General),
            (1194, 834, true, UiSize::Large, SettingsTab::Video),
        ];
        for (width, height, touch, ui_size, tab) in cases {
            let settings = PlayerSettings {
                ui_size,
                ..PlayerSettings::default()
            };
            let mut app = laid_out_app(width, height, touch, settings);
            open_settings(&mut app);
            act(&mut app, UiAction::ShowTab(tab));
            settle(&mut app);
            assert!(!preview_shown(&mut app));
            let world = app.world_mut();
            let (grid, parent) = world
                .query_filtered::<(Entity, &ChildOf), With<SettingsGrid>>()
                .single(world)
                .map(|(grid, child_of)| (grid, child_of.parent()))
                .unwrap();
            let grid = drawn_rect(world, grid).center().x;
            let row = drawn_rect(world, parent).center().x;
            assert!(
                (grid - row).abs() <= 1.0,
                "{width}x{height} {ui_size:?} {tab:?}: rows at {grid}, panel middle at {row}"
            );
        }
    }

    // --- Spec 012 T005: the Customization tab (contracts/customization-tab.md) ---

    use super::BatPicture;
    use crate::platform::persistence::BatMaterial;
    use crate::presentation::bat::{BatLook, PICTURE_SIZE, bat_picture};

    fn bat(app: &App) -> BatMaterial {
        app.world().resource::<PlayerSettings>().bat
    }

    #[test]
    fn the_bat_row_steps_both_ways_and_restore_defaults_puts_it_back() {
        assert!(SettingRow::Bat.is_stepper());
        let mut settings = PlayerSettings::default();
        assert_eq!(row_text(SettingRow::Bat, &settings, false), "Bat: Wood");
        for first in [Step::Next, Step::Previous] {
            let mut step = |step| {
                apply_step(&mut settings, SettingRow::Bat, step, false);
                row_text(SettingRow::Bat, &settings, false)
            };
            assert_eq!(step(first), "Bat: Aluminum", "{first:?}");
            assert_eq!(step(first), "Bat: Wood", "{first:?}: two values wrap");
            assert_eq!(step(first), "Bat: Aluminum", "{first:?}");
            let mut toggled = settings;
            apply_toggle(&mut toggled, SettingRow::Bat);
            assert_eq!(toggled, settings, "a stepper, not a toggle");
            settings.restore_defaults();
            assert_eq!(settings, PlayerSettings::default());
        }
    }

    #[test]
    fn the_bat_row_changes_by_key_and_by_its_arrows_and_saves_at_once() {
        // By its arrows: a click and a tap both send the row's step.
        for mut app in [desktop_ui_app(1280, 720), touch_ui_app(1280, 720)] {
            open_settings(&mut app);
            act(&mut app, UiAction::ShowTab(SettingsTab::Customization));
            for (step, expected, name) in [
                (Step::Next, BatMaterial::Aluminum, "Aluminum"),
                (Step::Previous, BatMaterial::Wood, "Wood"),
                (Step::Previous, BatMaterial::Aluminum, "Aluminum"),
            ] {
                act(&mut app, UiAction::StepSetting(SettingRow::Bat, step));
                assert_eq!(bat(&app), expected, "changed (and so saved) at once");
                assert!(shown_texts(&mut app).iter().any(|text| text == name));
            }
            act(&mut app, UiAction::RestoreDefaults);
            assert_eq!(bat(&app), BatMaterial::Wood);
        }
        // By key: the tab, then its row, then Right and Left.
        let mut app = desktop_ui_app(1280, 720);
        open_settings(&mut app);
        press(&mut app, KeyCode::Tab);
        press(&mut app, KeyCode::Enter);
        while focused_action(&mut app) != row_stop(SettingRow::Bat) {
            press(&mut app, KeyCode::Tab);
        }
        press(&mut app, KeyCode::ArrowRight);
        assert_eq!(bat(&app), BatMaterial::Aluminum);
        press(&mut app, KeyCode::ArrowLeft);
        assert_eq!(bat(&app), BatMaterial::Wood);
    }

    /// The bat changes in the round in progress, so its row never waits (FR-015).
    #[test]
    fn a_bat_changed_while_paused_does_not_say_next_round() {
        let mut app = desktop_ui_app(1280, 720);
        pause_a_round_in_settings(&mut app);
        act(&mut app, UiAction::ShowTab(SettingsTab::Customization));
        act(&mut app, UiAction::StepSetting(SettingRow::Bat, Step::Next));
        assert_eq!(value_shown(&mut app, SettingRow::Bat), "Aluminum");
        assert_eq!(
            app.world().resource::<Initialization>().state(),
            RoundState::Paused
        );
    }

    fn picture(app: &mut App) -> Entity {
        let world = app.world_mut();
        world
            .query_filtered::<Entity, With<BatPicture>>()
            .single(world)
            .expect("one picture")
    }

    /// The dots of the picture that is up.
    fn picture_dots(app: &mut App) -> Vec<u8> {
        let picture = picture(app);
        let world = app.world();
        let node = world.get::<ImageNode>(picture).expect("an image");
        let images = world.resource::<Assets<Image>>();
        let image = images.get(&node.image).expect("the picture is drawn");
        image.data.clone().expect("its dots")
    }

    /// On the Customization tab, under the rows, in the middle, whole and big enough to see; on
    /// the others, not at all.
    fn assert_picture_where_it_belongs(app: &mut App, tab: SettingsTab, context: &str) {
        use crate::presentation::ui::layout_support::drawn_rect;

        let entity = picture(app);
        let world = app.world_mut();
        let on_tab = tab == SettingsTab::Customization;
        assert_eq!(shown(world, entity), on_tab, "{context}: the picture");
        if !on_tab {
            return;
        }
        let grid = world
            .query_filtered::<Entity, With<SettingsGrid>>()
            .single(world)
            .unwrap();
        // The rows' line, as wide as the panel inside its borders.
        let line = world.get::<ChildOf>(grid).unwrap().parent();
        let panel = drawn_rect(world, line);
        let (rows, rect) = (drawn_rect(world, grid), drawn_rect(world, entity));
        assert!(
            rect.min.y >= rows.max.y - 0.5,
            "{context}: {rect:?} is under the rows, {rows:?}"
        );
        // The two pictures together are in the middle, the batter's on the right.
        let batter = world
            .query_filtered::<Entity, With<BatterPicture>>()
            .single(world)
            .expect("one picture of the batter");
        let batter = drawn_rect(world, batter);
        let both = rect.union(batter);
        assert!(
            (both.center().x - panel.center().x).abs() <= 1.0,
            "{context}: {both:?} in the middle of {panel:?}"
        );
        assert!(batter.min.x > rect.max.x, "{context}: {rect:?} {batter:?}");
        assert!((batter.center().y - rect.center().y).abs() <= 1.0);
        assert!(batter.min.y >= rows.max.y - 0.5, "{context}: {batter:?}");
        let square = batter.size();
        assert!(
            (square.x - square.y).abs() <= 1.0 && square.min_element() >= 50.0,
            "{context}: {square}"
        );
        let size = rect.size();
        assert!(size.x >= 300.0 && size.y >= 34.0, "{context}: {size}");
        let drawn = PICTURE_SIZE.as_vec2();
        let stretched = size.x / size.y / (drawn.x / drawn.y);
        assert!((stretched - 1.0).abs() < 0.04, "{context}: {size}");
    }

    #[test]
    fn the_picture_is_the_picked_bat_and_changes_on_the_same_frame_as_the_row() {
        use crate::presentation::ui::layout_support::{laid_out_app, settle};

        let mut app = laid_out_app(1280, 720, false, PlayerSettings::default());
        open_settings(&mut app);
        act(&mut app, UiAction::ShowTab(SettingsTab::Customization));
        let drawn = |bat| {
            let settings = PlayerSettings {
                bat,
                ..PlayerSettings::default()
            };
            bat_picture(BatLook::of(&settings)).data.expect("dots")
        };
        let (wood, aluminum) = (drawn(BatMaterial::Wood), drawn(BatMaterial::Aluminum));
        assert!(wood != aluminum);
        assert!(picture_dots(&mut app) == wood, "up with the tab");
        let images = app.world().resource::<Assets<Image>>().len();
        for expected in [&aluminum, &wood, &aluminum] {
            act(&mut app, UiAction::StepSetting(SettingRow::Bat, Step::Next));
            assert!(picture_dots(&mut app) == *expected, "on the same frame");
        }
        // Drawn over, not one more for each change.
        assert_eq!(app.world().resource::<Assets<Image>>().len(), images);
        // Restore defaults on another tab, then back.
        act(&mut app, UiAction::ShowTab(SettingsTab::Audio));
        act(&mut app, UiAction::RestoreDefaults);
        act(&mut app, UiAction::ShowTab(SettingsTab::Customization));
        assert!(picture_dots(&mut app) == wood, "right when it is back");
        // A theme changes nothing of it.
        app.world_mut().resource_mut::<PlayerSettings>().theme = ThemeId::Arcade;
        settle(&mut app);
        assert!(picture_dots(&mut app) == wood);
        let entity = picture(&mut app);
        let node = app.world().get::<ImageNode>(entity).unwrap();
        assert_eq!(node.color, Color::WHITE);
    }

    #[test]
    fn the_picture_is_drawn_again_only_when_the_bat_changes() {
        use crate::presentation::ui::layout_support::{laid_out_app, settle};

        #[derive(Resource, Default)]
        struct Redrawn(usize);
        let mut app = laid_out_app(1280, 720, false, PlayerSettings::default());
        open_settings(&mut app);
        act(&mut app, UiAction::ShowTab(SettingsTab::Customization));
        settle(&mut app);
        let entity = picture(&mut app);
        let watched = app.world().get::<ImageNode>(entity).unwrap().image.id();
        app.init_resource::<Redrawn>().add_systems(
            Last,
            move |mut events: MessageReader<AssetEvent<Image>>, mut redrawn: ResMut<Redrawn>| {
                let is_it = |event: &&AssetEvent<Image>| event.is_modified(watched);
                redrawn.0 += events.read().filter(is_it).count();
            },
        );
        settle(&mut app);
        app.world_mut().resource_mut::<Redrawn>().0 = 0;
        let redrawn = |app: &mut App, action| {
            act(app, action);
            settle(app);
            std::mem::take(&mut app.world_mut().resource_mut::<Redrawn>().0)
        };
        let volume = UiAction::StepSetting(SettingRow::Volume, Step::Next);
        let bat = UiAction::StepSetting(SettingRow::Bat, Step::Next);
        assert_eq!(redrawn(&mut app, volume), 0, "another setting");
        assert_eq!(redrawn(&mut app, bat), 1, "the bat");
        for tab in [SettingsTab::Video, SettingsTab::Customization] {
            assert_eq!(redrawn(&mut app, UiAction::ShowTab(tab)), 0, "{tab:?}");
        }
    }

    #[test]
    fn the_picture_is_not_a_button_and_not_a_focus_stop() {
        use crate::presentation::ui::widgets::UiButton;

        for mut app in [desktop_ui_app(1280, 720), touch_ui_app(844, 390)] {
            open_settings(&mut app);
            act(&mut app, UiAction::ShowTab(SettingsTab::Customization));
            let entity = picture(&mut app);
            assert!(shown(app.world(), entity));
            assert!(app.world().get::<UiButton>(entity).is_none());
            assert!(app.world().get::<Focusable>(entity).is_none());
            // From the last row, the next stop is Back.
            while focused_action(&mut app) != row_stop(SettingRow::SkinTone) {
                press(&mut app, KeyCode::Tab);
            }
            press(&mut app, KeyCode::Tab);
            assert_eq!(focused_action(&mut app), UiAction::CloseSettings);
        }
    }

    // --- Spec 012 T022: Bat color and Bat shape (contracts/customization-tab.md `The tab`) ---

    use crate::platform::persistence::{
        AluminumColor, AluminumShape, SkinTone, TeamColor, WoodColor,
    };

    /// What a row reads after each of `count` steps the same way.
    fn steps_read(
        settings: &mut PlayerSettings,
        row: SettingRow,
        step: Step,
        count: usize,
    ) -> Vec<String> {
        (0..count)
            .map(|_| {
                apply_step(settings, row, step, false);
                row_value(row, settings, false)
            })
            .collect()
    }

    #[test]
    fn bat_color_steps_through_the_picked_materials_colors_both_ways_and_wraps() {
        let woods = ["Natural", "Brown", "Cherry", "Mahogany", "Walnut", "Black"];
        let metals = ["Silver", "Black", "Blue", "Red"];
        for (bat, names) in [
            (BatMaterial::Wood, &woods[..]),
            (BatMaterial::Aluminum, &metals[..]),
        ] {
            let start = PlayerSettings {
                bat,
                ..PlayerSettings::default()
            };
            assert_eq!(
                row_text(SettingRow::BatColor, &start, false),
                format!("Bat color: {}", names[0])
            );
            let mut settings = start;
            let mut forward = names[1..].to_vec();
            forward.push(names[0]);
            let row = SettingRow::BatColor;
            let count = names.len();
            assert_eq!(steps_read(&mut settings, row, Step::Next, count), forward);
            assert_eq!(settings, start, "only the color changed, and it came round");
            let backward: Vec<_> = names.iter().rev().copied().collect();
            assert_eq!(
                steps_read(&mut settings, row, Step::Previous, count),
                backward
            );
            assert_eq!(settings, start);
            apply_toggle(&mut settings, row);
            assert_eq!(settings, start, "a stepper, not a toggle");
        }
    }

    #[test]
    fn bat_shape_steps_both_ways_and_wraps() {
        let start = PlayerSettings {
            bat: BatMaterial::Aluminum,
            ..PlayerSettings::default()
        };
        let row = SettingRow::BatShape;
        assert_eq!(row_text(row, &start, false), "Bat shape: One-piece");
        for step in [Step::Next, Step::Previous] {
            let mut settings = start;
            assert_eq!(
                steps_read(&mut settings, row, step, 2),
                ["Two-piece", "One-piece"]
            );
            assert_eq!(settings, start);
            apply_toggle(&mut settings, row);
            assert_eq!(settings, start, "a stepper, not a toggle");
        }
    }

    #[test]
    fn each_materials_color_and_the_shape_are_back_after_switching_and_back() {
        let mut app = desktop_ui_app(1280, 720);
        open_settings(&mut app);
        act(&mut app, UiAction::ShowTab(SettingsTab::Customization));
        let step = |app: &mut App, row, step| act(app, UiAction::StepSetting(row, step));
        // A walnut bat, then a red two-piece aluminum one.
        for _ in 0..4 {
            step(&mut app, SettingRow::BatColor, Step::Next);
        }
        step(&mut app, SettingRow::Bat, Step::Next);
        assert_eq!(value_shown(&mut app, SettingRow::BatColor), "Silver");
        step(&mut app, SettingRow::BatColor, Step::Previous);
        step(&mut app, SettingRow::BatShape, Step::Next);
        for _ in 0..2 {
            step(&mut app, SettingRow::Bat, Step::Next);
            assert_eq!(value_shown(&mut app, SettingRow::BatColor), "Walnut");
            step(&mut app, SettingRow::Bat, Step::Next);
            assert_eq!(value_shown(&mut app, SettingRow::BatColor), "Red");
            assert_eq!(value_shown(&mut app, SettingRow::BatShape), "Two-piece");
        }
        let expected = PlayerSettings {
            bat: BatMaterial::Aluminum,
            wood_color: WoodColor::Walnut,
            aluminum_color: AluminumColor::Red,
            aluminum_shape: AluminumShape::TwoPiece,
            ..PlayerSettings::default()
        };
        assert_eq!(*app.world().resource::<PlayerSettings>(), expected);
    }

    #[test]
    fn bat_shape_is_seen_and_is_a_stop_only_for_aluminum() {
        use SettingRow as R;
        for touch in [false, true] {
            for (width, height) in [(1280, 720), (863, 360)] {
                let mut app = if touch {
                    touch_ui_app(width, height)
                } else {
                    desktop_ui_app(width, height)
                };
                open_settings(&mut app);
                act(&mut app, UiAction::ShowTab(SettingsTab::Customization));
                for bat in [
                    BatMaterial::Wood,
                    BatMaterial::Aluminum,
                    BatMaterial::Wood,
                    BatMaterial::Aluminum,
                ] {
                    app.world_mut().resource_mut::<PlayerSettings>().bat = bat;
                    app.update();
                    let context = format!("{bat:?} {width}x{height} touch {touch}");
                    let mut rows = vec![R::Bat, R::BatColor];
                    if bat == BatMaterial::Aluminum {
                        rows.push(R::BatShape);
                    }
                    rows.extend([R::TeamColor, R::SkinTone]);
                    assert_eq!(shown_rows(&mut app), rows, "{context}");
                    let texts = shown_texts(&mut app);
                    for word in ["Bat shape", "One-piece"] {
                        assert_eq!(
                            texts.iter().any(|text| text == word),
                            bat == BatMaterial::Aluminum,
                            "{context}: {word}"
                        );
                    }
                    let mut stops = tab_cycle(&mut app);
                    let first = UiAction::ShowTab(SettingsTab::General);
                    let start = stops.iter().position(|stop| *stop == first).unwrap();
                    stops.rotate_left(start);
                    assert_eq!(stops, tabbed_order(&rows), "{context}");
                }
                // On another tab it is not there, for aluminum either.
                act(&mut app, UiAction::ShowTab(SettingsTab::Audio));
                app.update();
                assert_eq!(shown_rows(&mut app), [R::Volume]);
            }
        }
    }

    #[test]
    fn compact_customization_has_the_bat_on_the_left_and_the_batter_on_the_right() {
        use SettingRow as R;
        let mut app = touch_ui_app(863, 360);
        app.world_mut().resource_mut::<PlayerSettings>().bat = BatMaterial::Aluminum;
        open_settings(&mut app);
        act(&mut app, UiAction::ShowTab(SettingsTab::Customization));
        app.update();
        assert_eq!(
            shown_placements(&mut app),
            [
                (R::Bat, Some(1), Some(1)),
                (R::BatColor, Some(2), Some(1)),
                (R::BatShape, Some(3), Some(1)),
                (R::TeamColor, Some(1), Some(3)),
                (R::SkinTone, Some(2), Some(3)),
            ]
        );
    }

    #[test]
    fn restore_defaults_from_every_tab_puts_the_bat_and_the_batter_back() {
        for tab in SettingsTab::ALL {
            let mut app = desktop_ui_app(1280, 720);
            {
                let mut settings = app.world_mut().resource_mut::<PlayerSettings>();
                settings.bat = BatMaterial::Aluminum;
                settings.wood_color = WoodColor::Cherry;
                settings.aluminum_color = AluminumColor::Blue;
                settings.aluminum_shape = AluminumShape::TwoPiece;
                settings.team_color = TeamColor::Orange;
                settings.skin_tone = SkinTone::Brown;
            }
            open_settings(&mut app);
            act(&mut app, UiAction::ShowTab(tab));
            act(&mut app, UiAction::RestoreDefaults);
            assert_eq!(
                *app.world().resource::<PlayerSettings>(),
                PlayerSettings::default(),
                "{tab:?}"
            );
        }
    }

    /// Every bat, on every screen: it fits, and nothing the player presses moves as the bat changes.
    #[test]
    fn customization_fits_with_every_bat_and_nothing_moves_as_it_changes() {
        use crate::presentation::ui::UiScreen;
        use crate::presentation::ui::layout_support::{
            FIT_LIST, assert_menu_fits, drawn_rect, laid_out_app, settle,
        };
        use crate::presentation::ui::widgets::UiButton;

        for (width, height, touch) in FIT_LIST {
            for theme in ThemeId::ALL {
                for ui_size in UiSize::ALL {
                    let settings = PlayerSettings {
                        theme,
                        ui_size,
                        ..PlayerSettings::default()
                    };
                    let mut app = laid_out_app(width, height, touch, settings);
                    open_settings(&mut app);
                    act(&mut app, UiAction::ShowTab(SettingsTab::Customization));
                    // Where each button of the panel is, the kept place of Bat shape included.
                    let places = |app: &mut App| {
                        let world = app.world_mut();
                        let buttons: Vec<_> = world
                            .query::<(Entity, &UiButton, &ComputedNode)>()
                            .iter(world)
                            .filter(|(.., node)| node.size().x > 0.0)
                            .map(|(entity, button, _)| (entity, button.action))
                            .collect();
                        let mut places: Vec<_> = buttons
                            .into_iter()
                            .map(|(entity, action)| {
                                (format!("{action:?}"), drawn_rect(world, entity))
                            })
                            .collect();
                        places.sort_by(|a, b| a.0.cmp(&b.0));
                        places
                    };
                    let mut before = None;
                    // Every team color and skin tone too, in turn.
                    for (index, look) in BatLook::all().into_iter().enumerate() {
                        let mut settings = app.world_mut().resource_mut::<PlayerSettings>();
                        look.pick(&mut settings);
                        settings.team_color = TeamColor::ALL[index % TeamColor::ALL.len()];
                        settings.skin_tone = SkinTone::ALL[index % SkinTone::ALL.len()];
                        settle(&mut app);
                        let context = format!("{width}x{height} {theme:?} {ui_size:?} {look:?}");
                        assert_menu_fits(&mut app, UiScreen::Settings, &context);
                        assert_picture_where_it_belongs(
                            &mut app,
                            SettingsTab::Customization,
                            &context,
                        );
                        let now = places(&mut app);
                        assert!(now.len() > 8, "{context}: {now:?}");
                        let before = before.get_or_insert_with(|| now.clone());
                        for ((name, was), (same, is)) in before.iter().zip(&now) {
                            assert_eq!(name, same, "{context}");
                            let moved = (was.min - is.min).abs().max((was.max - is.max).abs());
                            assert!(
                                moved.max_element() < 0.5,
                                "{context}: {name} went from {was:?} to {is:?}"
                            );
                        }
                    }
                }
            }
        }
    }

    // --- Spec 013 T020: Team color and Skin tone (contracts/team-and-skin.md) ---

    use super::{BatterPicture, row_label};
    use crate::presentation::body::{Look, batter_picture};
    use crate::presentation::figures::FigureKind;

    const PICKS: [(SettingRow, &[&str], usize); 2] = [
        (
            SettingRow::TeamColor,
            &["Blue", "Red", "Green", "Purple", "Orange", "Black"],
            0,
        ),
        (
            SettingRow::SkinTone,
            &["Fair", "Light", "Tan", "Brown", "Dark"],
            1,
        ),
    ];

    #[test]
    fn team_color_and_skin_tone_step_both_ways_and_wrap() {
        for (row, names, first) in PICKS {
            assert!(row.is_stepper());
            let start = PlayerSettings::default();
            let label = row_label(row);
            assert_eq!(
                row_text(row, &start, false),
                format!("{label}: {}", names[first])
            );
            let from_default = |step: isize| {
                let count = names.len() as isize;
                (1..=count)
                    .map(|at| names[(first as isize + step * at).rem_euclid(count) as usize])
                    .collect::<Vec<_>>()
            };
            for (step, way) in [(Step::Next, 1), (Step::Previous, -1)] {
                let mut settings = start;
                let read = steps_read(&mut settings, row, step, names.len());
                assert_eq!(read, from_default(way), "{row:?} {step:?}");
                assert_eq!(settings, start, "only the pick changed, and it came round");
                apply_toggle(&mut settings, row);
                assert_eq!(settings, start, "a stepper, not a toggle");
            }
        }
        assert_eq!(row_label(SettingRow::TeamColor), "Team color");
        assert_eq!(row_label(SettingRow::SkinTone), "Skin tone");
    }

    #[test]
    fn the_picks_change_by_key_and_by_their_arrows_and_save_at_once() {
        let picks = |app: &App| {
            let settings = app.world().resource::<PlayerSettings>();
            (settings.team_color, settings.skin_tone)
        };
        // By their arrows: a click and a tap both send the row's step.
        for mut app in [desktop_ui_app(1280, 720), touch_ui_app(1280, 720)] {
            open_settings(&mut app);
            act(&mut app, UiAction::ShowTab(SettingsTab::Customization));
            act(
                &mut app,
                UiAction::StepSetting(SettingRow::TeamColor, Step::Next),
            );
            assert_eq!(value_shown(&mut app, SettingRow::TeamColor), "Red");
            assert_eq!(picks(&app), (TeamColor::Red, SkinTone::Light));
            act(
                &mut app,
                UiAction::StepSetting(SettingRow::SkinTone, Step::Previous),
            );
            assert_eq!(value_shown(&mut app, SettingRow::SkinTone), "Fair");
            assert_eq!(picks(&app), (TeamColor::Red, SkinTone::Fair));
        }
        // By key, for both bats: past the bat's rows, then the two, then Back.
        for bat in BatMaterial::ALL {
            let mut app = desktop_ui_app(1280, 720);
            app.world_mut().resource_mut::<PlayerSettings>().bat = bat;
            open_settings(&mut app);
            act(&mut app, UiAction::ShowTab(SettingsTab::Customization));
            let last_of_the_bat = match bat {
                BatMaterial::Wood => SettingRow::BatColor,
                BatMaterial::Aluminum => SettingRow::BatShape,
            };
            while focused_action(&mut app) != row_stop(last_of_the_bat) {
                press(&mut app, KeyCode::Tab);
            }
            press(&mut app, KeyCode::Tab);
            assert_eq!(focused_action(&mut app), row_stop(SettingRow::TeamColor));
            press(&mut app, KeyCode::ArrowLeft);
            press(&mut app, KeyCode::Tab);
            assert_eq!(focused_action(&mut app), row_stop(SettingRow::SkinTone));
            press(&mut app, KeyCode::ArrowRight);
            assert_eq!(picks(&app), (TeamColor::Black, SkinTone::Tan));
            press(&mut app, KeyCode::Tab);
            assert_eq!(focused_action(&mut app), UiAction::CloseSettings);
        }
    }

    /// The colors change in the round in progress, so their rows never wait.
    #[test]
    fn a_pick_changed_while_paused_does_not_say_next_round() {
        let mut app = desktop_ui_app(1280, 720);
        pause_a_round_in_settings(&mut app);
        act(&mut app, UiAction::ShowTab(SettingsTab::Customization));
        for (row, name) in [
            (SettingRow::TeamColor, "Red"),
            (SettingRow::SkinTone, "Tan"),
        ] {
            act(&mut app, UiAction::StepSetting(row, Step::Next));
            assert_eq!(value_shown(&mut app, row), name);
        }
        let state = app.world().resource::<Initialization>().state();
        assert_eq!(state, RoundState::Paused);
    }

    fn batters_picture(app: &mut App) -> Entity {
        let world = app.world_mut();
        let mut pictures = world.query_filtered::<Entity, With<BatterPicture>>();
        pictures.single(world).expect("one picture of the batter")
    }

    fn batters_dots(app: &mut App) -> Vec<u8> {
        let picture = batters_picture(app);
        let world = app.world();
        let node = world.get::<ImageNode>(picture).expect("an image");
        assert_eq!(node.color, Color::WHITE);
        let images = world.resource::<Assets<Image>>();
        let image = images.get(&node.image).expect("the picture is drawn");
        image.data.clone().expect("its dots")
    }

    #[test]
    fn the_batters_picture_is_the_picked_one_and_changes_on_the_same_frame_as_the_row() {
        use crate::presentation::ui::layout_support::{laid_out_app, settle};

        let mut app = laid_out_app(1280, 720, false, PlayerSettings::default());
        let right = |app: &mut App, context: &str| {
            let settings = *app.world().resource::<PlayerSettings>();
            let look = Look::of(FigureKind::Batter, &settings);
            let wanted = batter_picture(look, settings.batter_hand).data;
            assert!(Some(batters_dots(app)) == wanted, "{context}: {look:?}");
        };
        right(&mut app, "before Settings is opened");
        let images = app.world().resource::<Assets<Image>>().len();
        open_settings(&mut app);
        act(&mut app, UiAction::ShowTab(SettingsTab::Customization));
        for (row, names, _) in PICKS {
            for _ in names {
                act(&mut app, UiAction::StepSetting(row, Step::Next));
                right(&mut app, "on the same frame");
            }
        }
        // The bat's picture was made when its tab was first shown; no more are made for a change.
        assert!(app.world().resource::<Assets<Image>>().len() <= images + 1);
        // The hand is on another tab.
        act(&mut app, UiAction::ShowTab(SettingsTab::General));
        act(
            &mut app,
            UiAction::StepSetting(SettingRow::Batter, Step::Next),
        );
        act(&mut app, UiAction::ShowTab(SettingsTab::Customization));
        assert_eq!(
            app.world().resource::<PlayerSettings>().batter_hand,
            Hand::Left
        );
        right(&mut app, "the picked hand");
        for theme in ThemeId::ALL {
            app.world_mut().resource_mut::<PlayerSettings>().theme = theme;
            settle(&mut app);
            right(&mut app, "in every theme");
        }
    }

    #[test]
    fn the_batters_picture_is_drawn_on_the_first_frame_and_again_only_for_a_pick_or_the_hand() {
        use crate::presentation::ui::layout_support::{laid_out_app, settle};

        // Behind the loading screen: with no more than the panels put up.
        let mut app = desktop_ui_app(1280, 720);
        if app.world().contains_resource::<Assets<Image>>() {
            assert!(!batters_dots(&mut app).is_empty());
        }

        #[derive(Resource, Default)]
        struct Redrawn(usize);
        let mut app = laid_out_app(1280, 720, false, PlayerSettings::default());
        let entity = batters_picture(&mut app);
        let watched = app.world().get::<ImageNode>(entity).unwrap().image.id();
        app.init_resource::<Redrawn>().add_systems(
            Last,
            move |mut events: MessageReader<AssetEvent<Image>>, mut redrawn: ResMut<Redrawn>| {
                let is_it = |event: &&AssetEvent<Image>| event.is_modified(watched);
                redrawn.0 += events.read().filter(is_it).count();
            },
        );
        settle(&mut app);
        app.world_mut().resource_mut::<Redrawn>().0 = 0;
        open_settings(&mut app);
        let redrawn = |app: &mut App, action| {
            act(app, action);
            settle(app);
            std::mem::take(&mut app.world_mut().resource_mut::<Redrawn>().0)
        };
        let next = |row| UiAction::StepSetting(row, Step::Next);
        for (action, times) in [
            (UiAction::ShowTab(SettingsTab::Customization), 0),
            (next(SettingRow::Bat), 0),
            (next(SettingRow::Volume), 0),
            (next(SettingRow::Pitcher), 0),
            (next(SettingRow::TeamColor), 1),
            (next(SettingRow::SkinTone), 1),
            (next(SettingRow::Batter), 1),
            (UiAction::ShowTab(SettingsTab::Video), 0),
            (UiAction::RestoreDefaults, 1),
        ] {
            assert_eq!(redrawn(&mut app, action), times, "{action:?}");
        }
    }

    #[test]
    fn the_batters_picture_is_on_its_tab_only_and_is_not_a_button() {
        use crate::presentation::ui::widgets::UiButton;

        for mut app in [desktop_ui_app(1280, 720), touch_ui_app(844, 390)] {
            open_settings(&mut app);
            let entity = batters_picture(&mut app);
            for tab in SettingsTab::ALL {
                act(&mut app, UiAction::ShowTab(tab));
                let on_tab = tab == SettingsTab::Customization;
                assert_eq!(shown(app.world(), entity), on_tab, "{tab:?}");
            }
            assert!(app.world().get::<UiButton>(entity).is_none());
            assert!(app.world().get::<Focusable>(entity).is_none());
        }
    }
}
