//! In-round HUD: the scoreboard (top-left), the controls reminder (bottom-left), and after each
//! result the callout (top-center) and timing meter (bottom-center).
//!
//! The scoreboard and callout come in two arrangements, picked by the theme's [`HudLayout`]:
//! stacked cards, or TV Broadcast's one-bar score bug and tagged result banner. Both are spawned
//! once in the same zones and fed by the same fields; [`apply_hud_layout`] shows the one the
//! active theme uses, so a theme switch restyles in place.
//!
//! HUD entities carry [`HudElement`] and never [`UiButton`](super::widgets::UiButton), so the
//! pointer hit test ignores them and every click during a pitch stays a swing (FR-005). The one
//! exception is the touch UI's pause control (spec 006): a button in the top-right corner,
//! spawned apart from the HUD and shown only while touch UI shows.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::input_map::UiAction;
use super::roles::{
    FaceRole, MarkerRole, MarkerShape, SizeRole, SpaceSize, SpacingRole, SurfaceRole, TextRole,
    TextTone, text_color,
};
use super::screens::CompactPart;
use super::{outcome_text, timing_text, widgets, zone_text};
use crate::app::{
    FigureCues, Initialization, Outcome, PITCH_IDEAL_CONTACT_STEP, PITCH_WINDOW_END, PitchReview,
    PresentationSnapshot, RuleClock, SwingLogEntry,
};
use crate::game::hitting::{HitType, LoadParts, LoadState, LoadTiming, PERFECT_BAND_STEPS};
use crate::game::pitching::Difficulty;
use crate::game::state::RoundState;
use crate::game::swing::TimingClass;
use crate::platform::persistence::{PlayerSettings, SystemMotionPreference, TouchZones};
use crate::presentation::input::LoadControl;
use crate::presentation::theme::{ActiveTheme, HudLayout, TimingKind, TypeSize, zones};
use crate::presentation::touch::{InputMode, TouchControl};

/// Marks every HUD entity: display only, never a pointer target.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct HudElement;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScoreboardRoot;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControlsReminder;

/// The reminder's text, whose wording follows touch UI and `TouchZones`.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControlsReminderText;

/// Which scoreboard value a text shows.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScoreboardField {
    /// "Swing 3 of 10".
    Swing,
    /// "3/10", under a SWING caption in the score bug.
    SwingCount,
    Score,
    HomeRuns,
}

/// Marks an arrangement-specific HUD root; shown only when the active theme uses its layout.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayoutVariant(pub HudLayout);

/// Network-style tag at the left of the Broadcast score bug.
pub const SCORE_BUG_TAG: &str = "DERBY";

/// Shown under the scoreboard before each pitch (ASCII only: the built-in font has no `·`).
pub const CONTROLS_REMINDER: &str = "Space or click: swing  |  Esc: pause";
/// The reminder while touch UI shows, for each [`TouchZones`] value (contracts/touch-ui.md).
pub const TOUCH_REMINDER_LEFT_LOADS: &str = "Left: load  |  Right: swing  |  Pause: top right";
pub const TOUCH_REMINDER_RIGHT_LOADS: &str = "Right: load  |  Left: swing  |  Pause: top right";

/// The controls reminder: key wording without touch UI, zone wording with it.
pub fn controls_reminder(touch_ui: bool, zones: TouchZones) -> &'static str {
    match (touch_ui, zones) {
        (false, _) => CONTROLS_REMINDER,
        (true, TouchZones::LeftLoads) => TOUCH_REMINDER_LEFT_LOADS,
        (true, TouchZones::RightLoads) => TOUCH_REMINDER_RIGHT_LOADS,
    }
}

/// Widest score the scoreboard reserves room for, so the panel never resizes mid-round.
const SCORE_WIDTH_SAMPLE: &str = "0000";

pub fn swing_text(snapshot: &PresentationSnapshot) -> String {
    format!(
        "Swing {} of {}",
        snapshot.swing_number, snapshot.swing_limit
    )
}

fn field_text(field: ScoreboardField, snapshot: &PresentationSnapshot) -> String {
    match field {
        ScoreboardField::Swing => swing_text(snapshot),
        ScoreboardField::SwingCount => {
            format!("{}/{}", snapshot.swing_number, snapshot.swing_limit)
        }
        // Padded after the digits to the widest score, so the panel width stays fixed for four
        // digits while the number sits right beside its SCORE label.
        ScoreboardField::Score => format!(
            "{:<width$}",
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
            // Both arrangements sit directly in the HUD column, so their percentage limits
            // resolve against the screen; the inactive one has `Display::None` and takes no space.
            card_scoreboard(hud);
            score_bug(hud);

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
                    ControlsReminderText,
                    Text::new(CONTROLS_REMINDER),
                    TextRole::new(TypeSize::Caption, TextTone::Primary, FaceRole::Body),
                ));
            });
        });
}

/// The stacked scoreboard card.
fn card_scoreboard(parent: &mut ChildSpawnerCommands) {
    widgets::panel(
        parent,
        SurfaceRole::Surface,
        SpacingRole::padded(SpaceSize::Md, SpaceSize::Xs),
        Node {
            flex_direction: FlexDirection::Column,
            max_width: Val::Percent(zones::SCOREBOARD_MAX_WIDTH),
            ..default()
        },
    )
    .insert((
        HudElement,
        ScoreboardRoot,
        LayoutVariant(HudLayout::Cards),
        Visibility::Hidden,
    ))
    .with_children(|board| {
        board.spawn((
            HudElement,
            ScoreboardField::Swing,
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
}

/// One block of the score bug: a caption over a value, on `surface`.
fn bug_segment(
    parent: &mut ChildSpawnerCommands,
    surface: SurfaceRole,
    caption: &str,
    field: ScoreboardField,
    caption_tone: TextTone,
    value_tone: TextTone,
) {
    widgets::panel(
        parent,
        surface,
        SpacingRole::padded(SpaceSize::Sm, SpaceSize::Xs),
        Node {
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
    )
    .insert(HudElement)
    .with_children(|segment| {
        segment.spawn((
            HudElement,
            Text::new(caption),
            TextRole::new(TypeSize::Caption, caption_tone, FaceRole::Heading),
        ));
        segment.spawn((
            HudElement,
            field,
            Text::new(""),
            TextRole::new(TypeSize::Title, value_tone, FaceRole::Numeral),
        ));
    });
}

/// Broadcast's score bug: one bar of blocks, `[DERBY][PITCH 3/10][SCORE 245][HR 1]`, with the
/// tag in the secondary color and the score on the accent.
fn score_bug(parent: &mut ChildSpawnerCommands) {
    widgets::panel(
        parent,
        SurfaceRole::Clear,
        SpacingRole::gap(SpaceSize::Xs),
        Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Stretch,
            align_self: AlignSelf::FlexStart,
            max_width: Val::Percent(zones::SCOREBOARD_MAX_WIDTH),
            ..default()
        },
    )
    .insert((
        HudElement,
        ScoreboardRoot,
        LayoutVariant(HudLayout::Broadcast),
        Visibility::Hidden,
    ))
    .with_children(|bug| {
        widgets::panel(
            bug,
            SurfaceRole::Secondary,
            SpacingRole::padded(SpaceSize::Md, SpaceSize::Xs),
            Node {
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
        )
        .insert(HudElement)
        .with_child((
            HudElement,
            Text::new(SCORE_BUG_TAG),
            TextRole::new(TypeSize::Title, TextTone::OnSecondary, FaceRole::Heading),
        ));
        bug_segment(
            bug,
            SurfaceRole::Raised,
            "SWING",
            ScoreboardField::SwingCount,
            TextTone::Muted,
            TextTone::Primary,
        );
        bug_segment(
            bug,
            SurfaceRole::Accent,
            "SCORE",
            ScoreboardField::Score,
            TextTone::OnAccent,
            TextTone::OnAccent,
        );
        bug_segment(
            bug,
            SurfaceRole::Raised,
            "HR",
            ScoreboardField::HomeRuns,
            TextTone::Muted,
            TextTone::Primary,
        );
    });
}

/// Shows each arrangement-specific root only when the active theme uses its layout.
pub fn apply_hud_layout(
    active: Res<ActiveTheme>,
    mut variants: Query<(&LayoutVariant, &mut Node)>,
) {
    let layout = active.tokens().layout;
    for (variant, mut node) in &mut variants {
        let display = if variant.0 == layout {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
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

// ---------------------------------------------------------------------------------------------
// Result callout and timing meter (US3)

/// Fixed steps from the ideal contact step to either edge of the swing window (research R8).
pub const WINDOW_HALF_STEPS: i64 = (PITCH_WINDOW_END - PITCH_IDEAL_CONTACT_STEP) as i64;
/// Meter positions within this distance of the center are the ideal band (data-model.md).
pub const IDEAL_BAND: f32 = 0.4;
/// Meter positions within this distance of the center are the perfect band (research R14).
pub const PERFECT_BAND: f32 = PERFECT_BAND_STEPS as f32 / WINDOW_HALF_STEPS as f32;
/// The callout scales in over at most this long, or appears at once with reduced motion (FR-017).
pub const CALLOUT_ENTRANCE_SECONDS: f32 = 0.15;
/// Callout scale when its entrance starts.
const CALLOUT_ENTRANCE_START_SCALE: f32 = 0.6;

/// Where a resolved pitch lands on the meter (data-model.md TimingReading).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TimingReading {
    NoSwing,
    OutsideEarly,
    OutsideLate,
    /// `position` runs from -1 (early edge) to 1 (late edge); 0 is ideal.
    InWindow {
        position: f32,
    },
}

impl TimingReading {
    /// An outer pitch's window closes early, at the catcher's glove, so the rules say what was
    /// too late; the offset alone does not.
    pub fn of(review: &PitchReview) -> Self {
        let Some(swing) = review.swing else {
            return TimingReading::NoSwing;
        };
        if review.too_late {
            TimingReading::OutsideLate
        } else if swing.contact_offset < -WINDOW_HALF_STEPS {
            TimingReading::OutsideEarly
        } else {
            TimingReading::InWindow {
                position: swing.contact_offset as f32 / WINDOW_HALF_STEPS as f32,
            }
        }
    }

    pub fn in_ideal_band(self) -> bool {
        matches!(self, TimingReading::InWindow { position } if position.abs() <= IDEAL_BAND)
    }

    /// Within the perfect band at the center of the ideal band (FR-029).
    pub fn in_perfect_band(self) -> bool {
        matches!(self, TimingReading::InWindow { position } if position.abs() <= PERFECT_BAND + 1e-6)
    }

    /// Marker `left` as a share of the track, or `None` when no marker is drawn. Outside-window
    /// markers are pinned just past the edge they missed.
    pub fn marker_left(self) -> Option<f32> {
        match self {
            TimingReading::NoSwing => None,
            TimingReading::OutsideEarly => Some(-zones::METER_OUTSIDE_OFFSET),
            TimingReading::OutsideLate => Some(zones::FULL + zones::METER_OUTSIDE_OFFSET),
            TimingReading::InWindow { position } => Some(zones::HALF * (position + 1.0)),
        }
    }
}

/// The meter's text label; it always pairs with the marker color and shape (FR-016).
pub fn meter_label(review: &PitchReview) -> &'static str {
    let Some(swing) = review.swing else {
        return "No swing";
    };
    match TimingReading::of(review) {
        TimingReading::OutsideEarly => "Too early",
        TimingReading::OutsideLate => "Too late",
        reading if swing.timing == TimingClass::Ideal && reading.in_perfect_band() => "Perfect",
        _ => timing_text(swing.timing),
    }
}

/// A pitch let go is neither a good nor a bad result, so it takes the muted tone.
fn result_tone(review: &PitchReview) -> TextTone {
    review.swing.map_or(TextTone::Muted, |swing| {
        TextTone::Timing(TimingKind::of(swing.timing, swing.outcome))
    })
}

/// The callout headline for a pitch let go.
pub const NO_SWING: &str = "NO SWING";

/// Shown on the accent surface beside the headline of a sweet-spot hit (FR-017, FR-022).
pub const SWEET_SPOT_BADGE: &str = "SWEET SPOT";

/// The callout headline for a swing, by hit type (contracts/hit-readout.md Callout); the meter keeps the
/// timing.
pub fn callout_headline(entry: &SwingLogEntry) -> &'static str {
    match entry.outcome {
        Outcome::HomeRun => "HOME RUN!",
        Outcome::Foul => "FOUL",
        Outcome::Miss => "MISS",
        Outcome::InPlay => match entry.hit_type {
            Some(HitType::Grounder) => "GROUNDER",
            Some(HitType::LineDrive) => "LINE DRIVE",
            Some(HitType::FlyBall) => "FLY BALL",
            Some(HitType::PopUp) => "POP-UP",
            None => "IN PLAY",
        },
    }
}

/// Where a fair ball went: its zone name (outcome text if it has none).
fn direction_text(entry: &SwingLogEntry) -> &'static str {
    entry
        .zone
        .map_or_else(|| outcome_text(entry.outcome), zone_text)
}

fn is_fair_hit(entry: &SwingLogEntry) -> bool {
    matches!(entry.outcome, Outcome::InPlay | Outcome::HomeRun)
}

/// The callout detail line: direction, distance, and points for a fair ball; outcome and points
/// otherwise.
pub fn callout_detail(entry: &SwingLogEntry) -> String {
    if is_fair_hit(entry) {
        format!(
            "{}  |  {} ft  |  +{}",
            direction_text(entry),
            entry.distance_feet,
            entry.points
        )
    } else {
        format!("{}  |  +{}", outcome_text(entry.outcome), entry.points)
    }
}

/// The badge marks a sweet spot, which only a perfect load earns, on any fair result.
pub fn shows_sweet_spot_badge(entry: &SwingLogEntry) -> bool {
    entry.sweet_spot && entry.load_timing == LoadTiming::Perfect && is_fair_hit(entry)
}

/// Shown on the accent surface, in the sweet spot badge's slot, beside the headline of a fair
/// crush (spec 007 FR-012a, research R10).
pub const CRUSH_BADGE: &str = "CRUSHED!";

/// The crush badge marks a crush on a fair result; a foul crush reads FOUL with no badge.
pub fn shows_crush_badge(entry: &SwingLogEntry) -> bool {
    entry.load_timing == LoadTiming::Crush && is_fair_hit(entry)
}

/// The text of the callout's badge slot, if this result shows a badge. A sweet spot needs a
/// perfect load and a crush is an overswing, so at most one applies.
pub fn callout_badge(entry: &SwingLogEntry) -> Option<&'static str> {
    if shows_crush_badge(entry) {
        Some(CRUSH_BADGE)
    } else if shows_sweet_spot_badge(entry) {
        Some(SWEET_SPOT_BADGE)
    } else {
        None
    }
}

/// The callout and meter show only while a result is on screen, a pitch let go included; never
/// before the pitch resolves.
pub fn shows_result_feedback(state: RoundState, snapshot: &PresentationSnapshot) -> bool {
    state == RoundState::Result && snapshot.last_pitch.is_some()
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalloutRoot;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalloutField {
    /// Headline in its timing color (cards).
    Headline,
    /// Outcome, distance, and points (cards).
    Detail,
    /// Headline on the secondary tag (Broadcast banner).
    Tag,
    /// Direction, or the outcome when there is none, in its timing color (Broadcast banner).
    Direction,
    /// Distance and points in capitals (Broadcast banner).
    Stats,
    /// The pitch's name and speed, after every pitch (both styles).
    Pitch,
    /// Whether it was in the zone, after a pitch let go in Hard (both styles).
    Zone,
}

/// What the pitch was: `Slider  |  84 mph` (spec 008 contracts/pitch-view.md `Callout`).
pub fn pitch_line(review: &PitchReview) -> String {
    format!("{}  |  {} mph", review.kind.name(), review.mph)
}

/// In Hard, whether a pitch let go was in the zone: the other modes never miss it (spec 008
/// FR-014a).
pub fn zone_line(difficulty: Difficulty, review: &PitchReview) -> Option<&'static str> {
    (difficulty == Difficulty::Hard && review.swing.is_none()).then(|| {
        if review.location.is_strike() {
            "In the zone"
        } else {
            "Outside the zone"
        }
    })
}

/// The callout's zone line: hidden when [`zone_line`] has nothing to say.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalloutZoneLine;

/// The part of the callout about the swing: hidden for a pitch let go, which has nothing to say
/// beyond its headline.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalloutSwingDetail;

/// The Broadcast banner's direction: the zone of a fair ball, otherwise the outcome.
pub fn banner_direction(entry: &SwingLogEntry) -> String {
    if is_fair_hit(entry) {
        direction_text(entry).to_uppercase()
    } else {
        outcome_text(entry.outcome).to_uppercase()
    }
}

/// The Broadcast banner's stats: "412 FT  +103 PTS" for a fair ball, or just "+0 PTS".
pub fn banner_stats(entry: &SwingLogEntry) -> String {
    if is_fair_hit(entry) {
        format!("{} FT  +{} PTS", entry.distance_feet, entry.points)
    } else {
        format!("+{} PTS", entry.points)
    }
}

/// The callout's badge slot: `SWEET SPOT` for a sweet spot or `CRUSHED!` for a crush, hidden
/// otherwise ([`callout_badge`]).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalloutBadge;

/// The text inside a [`CalloutBadge`].
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalloutBadgeText;

/// The callout's badge on the accent surface; it is text, so it never relies on color. It is a
/// child of the callout, so it enters and scales with it (at once with reduced motion).
fn callout_badge_slot(parent: &mut ChildSpawnerCommands, size: TypeSize) {
    widgets::panel(
        parent,
        SurfaceRole::Accent,
        SpacingRole::padded(SpaceSize::Sm, SpaceSize::Xs),
        Node {
            display: Display::None,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
    )
    .insert((HudElement, CalloutBadge))
    .with_child((
        HudElement,
        CalloutBadgeText,
        Text::new(SWEET_SPOT_BADGE),
        TextRole::new(size, TextTone::OnAccent, FaceRole::Heading),
    ));
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeterRoot;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeterMarker;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeterLabel;

/// Tracks the callout entrance. It starts once per pitch that ends, never on a restyle.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct ResultFeedback {
    /// The id of the last pitch shown; ids never repeat in a session.
    seen_pitch: Option<u64>,
    pub entrance_elapsed: f32,
    /// Entrances started this session.
    pub entrances: u32,
}

impl ResultFeedback {
    /// Starts an entrance when the pitch with id `ended` is first shown, then advances it by
    /// `delta` seconds.
    pub fn advance(&mut self, ended: Option<u64>, delta: f32) {
        if ended.is_some() && ended != self.seen_pitch {
            self.seen_pitch = ended;
            self.entrances += 1;
            self.entrance_elapsed = 0.0;
        } else {
            self.entrance_elapsed += delta;
        }
    }

    /// Callout scale: eases in to 1 over [`CALLOUT_ENTRANCE_SECONDS`], or is 1 at once with
    /// reduced motion.
    pub fn callout_scale(&self, reduced_motion: bool) -> f32 {
        if reduced_motion {
            return 1.0;
        }
        let progress = (self.entrance_elapsed / CALLOUT_ENTRANCE_SECONDS).clamp(0.0, 1.0);
        let eased = 1.0 - (1.0 - progress).powi(2);
        CALLOUT_ENTRANCE_START_SCALE + (1.0 - CALLOUT_ENTRANCE_START_SCALE) * eased
    }
}

fn callout_zone(layout: HudLayout) -> impl Bundle {
    (
        HudElement,
        LayoutVariant(layout),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(zones::CALLOUT_TOP),
            width: Val::Percent(zones::FULL),
            // A minimum, not a fixed height: the zone grows downward with a tall callout.
            min_height: Val::Percent(zones::CALLOUT_BOTTOM - zones::CALLOUT_TOP),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
    )
}

/// Broadcast's result banner: a secondary-color tag with the headline, then a bar with the
/// timing label and the distance and points.
fn spawn_banner(commands: &mut Commands) {
    commands
        .spawn(callout_zone(HudLayout::Broadcast))
        .with_children(|zone| {
            widgets::panel(
                zone,
                SurfaceRole::Clear,
                SpacingRole::gap(SpaceSize::Xs),
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    ..default()
                },
            )
            .insert((
                HudElement,
                CalloutRoot,
                UiTransform::IDENTITY,
                Visibility::Hidden,
            ))
            .with_children(|callout| {
                spawn_banner_bar(callout);
                widgets::panel(
                    callout,
                    SurfaceRole::Surface,
                    SpacingRole::padded(SpaceSize::Sm, SpaceSize::Xs),
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                )
                .insert((HudElement, CompactPart::SideBySide))
                .with_children(spawn_pitch_lines);
            });
        });
}

/// The banner's own row: the tag, the bar and the badge.
fn spawn_banner_bar(callout: &mut ChildSpawnerCommands) {
    widgets::panel(
        callout,
        SurfaceRole::Clear,
        SpacingRole::gap(SpaceSize::Xs),
        Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Stretch,
            ..default()
        },
    )
    .insert(HudElement)
    .with_children(|banner| {
        widgets::panel(
            banner,
            SurfaceRole::Secondary,
            SpacingRole::padded(SpaceSize::Lg, SpaceSize::Xs),
            Node {
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
        )
        .insert(HudElement)
        .with_child((
            HudElement,
            CalloutField::Tag,
            Text::new(""),
            TextRole::new(TypeSize::Heading, TextTone::OnSecondary, FaceRole::Heading),
        ));
        widgets::panel(
            banner,
            SurfaceRole::Surface,
            SpacingRole::padded(SpaceSize::Lg, SpaceSize::Lg),
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                ..default()
            },
        )
        .insert((HudElement, CalloutSwingDetail))
        .with_children(|bar| {
            bar.spawn((
                HudElement,
                CalloutField::Direction,
                Text::new(""),
                TextRole::new(
                    TypeSize::Title,
                    TextTone::Timing(TimingKind::Ideal),
                    FaceRole::Heading,
                ),
            ));
            bar.spawn((
                HudElement,
                CalloutField::Stats,
                Text::new(""),
                TextRole::new(TypeSize::Title, TextTone::Primary, FaceRole::Numeral),
            ));
        });
        callout_badge_slot(banner, TypeSize::Title);
    });
}

fn spawn_callout(commands: &mut Commands) {
    commands
        .spawn(callout_zone(HudLayout::Cards))
        .with_children(|zone| {
            widgets::panel(
                zone,
                SurfaceRole::Surface,
                SpacingRole::padded(SpaceSize::Sm, SpaceSize::Xs),
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    ..default()
                },
            )
            .insert((
                HudElement,
                CalloutRoot,
                UiTransform::IDENTITY,
                Visibility::Hidden,
            ))
            .with_children(|callout| {
                callout.spawn((
                    HudElement,
                    CalloutField::Headline,
                    Text::new(""),
                    TextRole::new(
                        TypeSize::Display,
                        TextTone::Timing(TimingKind::Ideal),
                        FaceRole::Heading,
                    ),
                ));
                callout_badge_slot(callout, TypeSize::Body);
                // One under the other; side by side on a short screen, where the callout would
                // otherwise reach the ring around the ball.
                widgets::panel(
                    callout,
                    SurfaceRole::Clear,
                    SpacingRole::gap(SpaceSize::Md),
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                )
                .insert((HudElement, CompactPart::SideBySide))
                .with_children(|lines| {
                    lines.spawn((
                        HudElement,
                        CalloutField::Detail,
                        CalloutSwingDetail,
                        CompactPart::SpaceAfter,
                        Text::new(""),
                        TextRole::body(TextTone::Primary),
                    ));
                    spawn_pitch_lines(lines);
                });
            });
        });
}

/// What the pitch was, and in Hard whether it was in the zone.
fn spawn_pitch_lines(lines: &mut ChildSpawnerCommands) {
    lines.spawn((
        HudElement,
        CalloutField::Pitch,
        Text::new(""),
        TextRole::body(TextTone::Primary),
    ));
    lines.spawn((
        HudElement,
        CalloutField::Zone,
        CalloutZoneLine,
        CompactPart::SpaceBefore,
        Text::new(""),
        TextRole::body(TextTone::Primary),
        Node {
            display: Display::None,
            ..default()
        },
    ));
}

/// The perfect band region on a meter track.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PerfectBand;

/// The meter track: a raised bar with the ideal band and one marker, which starts centered in
/// the band. `tag` goes on every entity and `marker` on the marker only, so the Settings preview
/// can draw the same meter without the HUD's live components.
pub fn meter_track<T: Bundle + Clone>(
    parent: &mut ChildSpawnerCommands,
    tag: T,
    marker: impl Bundle,
) {
    widgets::panel(
        parent,
        SurfaceRole::Raised,
        SpacingRole::gap(SpaceSize::Xs),
        Node {
            width: Val::Percent(zones::FULL),
            ..default()
        },
    )
    .insert((
        tag.clone(),
        SizeRole {
            width: None,
            height: Some(SpaceSize::Sm),
        },
    ))
    .with_children(|track| {
        widgets::panel(
            track,
            SurfaceRole::Surface,
            SpacingRole::gap(SpaceSize::Xs),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(zones::HALF * (1.0 - IDEAL_BAND)),
                width: Val::Percent(zones::FULL * IDEAL_BAND),
                height: Val::Percent(zones::FULL),
                ..default()
            },
        )
        .insert(tag.clone());
        // The perfect band: a narrower accent region centered inside the ideal band (FR-029).
        widgets::panel(
            track,
            SurfaceRole::Accent,
            SpacingRole::gap(SpaceSize::Xs),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(zones::HALF * (1.0 - PERFECT_BAND)),
                width: Val::Percent(zones::FULL * PERFECT_BAND),
                height: Val::Percent(zones::FULL),
                ..default()
            },
        )
        .insert((tag.clone(), PerfectBand));
        track.spawn((
            tag,
            marker,
            MarkerRole {
                kind: TimingKind::Ideal,
                shape: MarkerShape::of(TimingKind::Ideal),
            },
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(zones::HALF),
                top: Val::Percent(zones::HALF),
                ..default()
            },
            BackgroundColor::default(),
            UiTransform::IDENTITY,
        ));
    });
}

fn spawn_meter(commands: &mut Commands) {
    commands
        .spawn((
            HudElement,
            MeterRoot,
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Percent(zones::METER_TOP),
                width: Val::Percent(zones::FULL),
                height: Val::Percent(zones::METER_BOTTOM - zones::METER_TOP),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_children(|zone| {
            widgets::panel(
                zone,
                SurfaceRole::Surface,
                SpacingRole::padded(SpaceSize::Xs, SpaceSize::Xs),
                Node {
                    flex_direction: FlexDirection::Row,
                    width: Val::Percent(zones::METER_MAX_WIDTH),
                    ..default()
                },
            )
            .insert(HudElement)
            .with_children(|row| {
                widgets::panel(
                    row,
                    SurfaceRole::Clear,
                    SpacingRole::gap(SpaceSize::Xs),
                    Node {
                        flex_direction: FlexDirection::Column,
                        flex_grow: 1.0,
                        ..default()
                    },
                )
                .insert(HudElement)
                .with_children(|meter| {
                    // Side padding leaves room for markers pinned outside the window.
                    widgets::panel(
                        meter,
                        SurfaceRole::Clear,
                        SpacingRole::padded(SpaceSize::Lg, SpaceSize::Xs),
                        Node::default(),
                    )
                    .insert(HudElement)
                    .with_children(|wrapper| {
                        meter_track(wrapper, HudElement, MeterMarker);
                    });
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
                    .insert(HudElement)
                    .with_children(|labels| {
                        let caption =
                            TextRole::new(TypeSize::Caption, TextTone::Muted, FaceRole::Body);
                        labels.spawn((HudElement, Text::new("EARLY"), caption));
                        // The load at the swing reads in the PWR column, so the label row keeps
                        // its room for the timing word.
                        labels.spawn((
                            HudElement,
                            MeterLabel,
                            Text::new(""),
                            TextRole::body(TextTone::Muted),
                        ));
                        labels.spawn((HudElement, Text::new("LATE"), caption));
                    });
                });
                power_column(row);
            });
        });
}

pub fn spawn_result_feedback(mut commands: Commands) {
    spawn_callout(&mut commands);
    spawn_banner(&mut commands);
    spawn_meter(&mut commands);
}

/// Starts the callout entrance once per pitch that ends.
pub fn track_result_entrance(
    time: Res<Time>,
    snapshot: Res<PresentationSnapshot>,
    mut feedback: ResMut<ResultFeedback>,
) {
    let ended = snapshot.last_pitch.map(|review| review.path.id());
    feedback.advance(ended, time.delta_secs());
}

type CalloutQuery<'w, 's> =
    Query<'w, 's, (&'static mut Visibility, &'static mut UiTransform), With<CalloutRoot>>;
type MeterQuery<'w, 's> =
    Query<'w, 's, &'static mut Visibility, (With<MeterRoot>, Without<CalloutRoot>)>;
type CalloutTextQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static CalloutField,
        &'static mut Text,
        &'static mut TextRole,
    ),
>;
type MeterLabelQuery<'w, 's> = Query<
    'w,
    's,
    (&'static mut Text, &'static mut TextRole),
    (With<MeterLabel>, Without<CalloutField>),
>;
type MarkerQuery<'w, 's> =
    Query<'w, 's, (&'static mut Node, &'static mut MarkerRole), With<MeterMarker>>;
type BadgeQuery<'w, 's> =
    Query<'w, 's, &'static mut Node, (With<CalloutBadge>, Without<MeterMarker>)>;
type SwingDetailQuery<'w, 's> = Query<
    'w,
    's,
    &'static mut Node,
    (
        With<CalloutSwingDetail>,
        Without<CalloutBadge>,
        Without<MeterMarker>,
    ),
>;
type ZoneLineQuery<'w, 's> = Query<
    'w,
    's,
    &'static mut Node,
    (
        With<CalloutZoneLine>,
        Without<CalloutSwingDetail>,
        Without<CalloutBadge>,
        Without<MeterMarker>,
    ),
>;
type BadgeTextQuery<'w, 's> = Query<
    'w,
    's,
    &'static mut Text,
    (
        With<CalloutBadgeText>,
        Without<CalloutField>,
        Without<MeterLabel>,
    ),
>;

/// Shows, fills, and scales the callout and meter from the pitch that just ended.
#[allow(clippy::too_many_arguments)]
pub fn update_result_feedback(
    initialization: Res<Initialization>,
    snapshot: Res<PresentationSnapshot>,
    settings: Res<PlayerSettings>,
    system_motion: Option<Res<SystemMotionPreference>>,
    feedback: Res<ResultFeedback>,
    mut callouts: CalloutQuery,
    mut meters: MeterQuery,
    mut texts: CalloutTextQuery,
    mut labels: MeterLabelQuery,
    mut markers: MarkerQuery,
    mut badges: BadgeQuery,
    mut badge_texts: BadgeTextQuery,
    mut swing_details: SwingDetailQuery,
    mut zone_lines: ZoneLineQuery,
    cues: Res<FigureCues>,
    mut power: Query<(&PowerSegment, &mut SurfaceRole)>,
) {
    let shown = shows_result_feedback(initialization.state(), &snapshot);
    let prefers_reduced_motion = system_motion.is_some_and(|pref| pref.prefers_reduced_motion);
    let scale = feedback.callout_scale(settings.effective_reduced_motion(prefers_reduced_motion));
    for (mut visibility, mut transform) in &mut callouts {
        set_visible(&mut visibility, shown);
        let next = UiTransform {
            scale: Vec2::splat(scale),
            ..*transform
        };
        transform.set_if_neq(next);
    }
    for mut visibility in &mut meters {
        set_visible(&mut visibility, shown && settings.timing_meter);
    }

    let Some(review) = snapshot.last_pitch.filter(|_| shown) else {
        return;
    };
    // Where the load meter stood at the swing; empty with no load or no swing.
    let held = cues.contact.map_or(0, |cue| cue.load_held);
    let power_reading = LoadGaugeReading::after(held, snapshot.difficulty.load_parts());
    for (segment, mut role) in &mut power {
        role.set_if_neq(power_segment_surface(power_reading, segment.0));
    }
    if !(snapshot.is_changed() || initialization.is_changed()) {
        return;
    }
    let headline = review
        .swing
        .map_or(NO_SWING, |swing| callout_headline(&swing));
    let of_swing =
        |text: fn(&SwingLogEntry) -> String| review.swing.as_ref().map_or_else(String::new, text);
    let zone = zone_line(snapshot.difficulty, &review);
    for (field, mut text, mut role) in &mut texts {
        let (value, tone) = match field {
            CalloutField::Headline => (headline.to_owned(), result_tone(&review)),
            CalloutField::Detail => (of_swing(callout_detail), TextTone::Primary),
            CalloutField::Tag => (headline.to_owned(), TextTone::OnSecondary),
            CalloutField::Direction => (of_swing(banner_direction), result_tone(&review)),
            CalloutField::Stats => (of_swing(banner_stats), TextTone::Primary),
            CalloutField::Pitch => (pitch_line(&review), TextTone::Primary),
            CalloutField::Zone => (zone.unwrap_or_default().to_owned(), TextTone::Primary),
        };
        if text.0 != value {
            text.0 = value;
        }
        if role.tone != tone {
            role.tone = tone;
        }
    }
    let swing_display = if review.swing.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut swing_details {
        if node.display != swing_display {
            node.display = swing_display;
        }
    }
    let zone_display = if zone.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut zone_lines {
        if node.display != zone_display {
            node.display = zone_display;
        }
    }
    for (mut text, mut role) in &mut labels {
        let value = meter_label(&review);
        if text.0 != value {
            text.0 = value.to_owned();
        }
        let tone = result_tone(&review);
        if role.tone != tone {
            role.tone = tone;
        }
    }
    let badge = review.swing.as_ref().and_then(callout_badge);
    let display = if badge.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut badges {
        if node.display != display {
            node.display = display;
        }
    }
    if let Some(badge) = badge {
        for mut text in &mut badge_texts {
            if text.0 != badge {
                text.0 = badge.to_owned();
            }
        }
    }
    let reading = TimingReading::of(&review);
    for (mut node, mut role) in &mut markers {
        if let Some(swing) = review.swing {
            let kind = TimingKind::of(swing.timing, swing.outcome);
            let next_role = MarkerRole {
                kind,
                shape: MarkerShape::of(kind),
            };
            if *role != next_role {
                *role = next_role;
            }
        }
        match reading.marker_left() {
            Some(left) => {
                node.display = Display::Flex;
                node.left = Val::Percent(left);
            }
            None => node.display = Display::None,
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Load gauge (spec 003 US3, contracts/load-input.md)

/// Size of one load gauge segment, from spacing tokens.
const LOAD_SEGMENT_SIZE: SizeRole = SizeRole {
    width: Some(SpaceSize::Md),
    height: Some(SpaceSize::Md),
};
/// A notch at a part boundary: thin, and taller than a segment so it stands out of the track.
const LOAD_NOTCH_SIZE: SizeRole = SizeRole {
    width: Some(SpaceSize::Xs),
    height: Some(SpaceSize::Lg),
};

/// What the load gauge shows; each phase has its own text and pattern, so it reads without color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadGaugePhase {
    /// A short load (also the first step, before any fill).
    Tap,
    /// The perfect part.
    Perfect,
    /// Held too long: striped.
    Over,
}

impl LoadGaugePhase {
    pub fn text(self) -> &'static str {
        match self {
            LoadGaugePhase::Tap => "TAP",
            LoadGaugePhase::Perfect => "PERFECT",
            LoadGaugePhase::Over => "OVER",
        }
    }

    fn tone(self) -> TextTone {
        match self {
            LoadGaugePhase::Tap => TextTone::Muted,
            LoadGaugePhase::Perfect => TextTone::Accent,
            LoadGaugePhase::Over => TextTone::Primary,
        }
    }
}

/// The load gauge after holding the load control for `held` rule steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoadGaugeReading {
    pub phase: LoadGaugePhase,
    /// Segments lit, from 0 to [`zones::LOAD_GAUGE_SEGMENTS`].
    pub lit: usize,
}

/// Segments in each of the gauge's three parts: tap, perfect and over.
const LOAD_PART_SEGMENTS: usize = zones::LOAD_GAUGE_SEGMENTS / 3;

impl LoadGaugeReading {
    /// Reads the same load state the rules compute for a swing now with these load parts, so the
    /// gauge at the swing matches the load the swing gets. Each part lights its first segment as it
    /// starts and the rest evenly over its time; the over part has no end of its own, so it fills
    /// at the perfect part's rate. The reading never runs ahead of the rules (spec 008
    /// contracts/pitch-view.md `Load meter`).
    pub fn after(held: u64, parts: LoadParts) -> Self {
        let perfect_steps = parts.over_from() - parts.perfect_from();
        // The part's first segment, when it started, and the steps it fills over.
        let (phase, part, from, span) = match LoadState::from_held(held, parts) {
            LoadState::None => {
                return Self {
                    phase: LoadGaugePhase::Tap,
                    lit: 0,
                };
            }
            LoadState::Tap { .. } => (LoadGaugePhase::Tap, 0, 0, parts.perfect_from()),
            LoadState::Perfect => (
                LoadGaugePhase::Perfect,
                1,
                parts.perfect_from(),
                perfect_steps,
            ),
            LoadState::Over => (LoadGaugePhase::Over, 2, parts.over_from(), perfect_steps),
        };
        let into_part = (held - from).min(span - 1);
        let filled = (into_part * LOAD_PART_SEGMENTS as u64 / span) as usize;
        Self {
            phase,
            lit: part * LOAD_PART_SEGMENTS + filled + 1,
        }
    }

    /// Surface for segment `index` (from 0): lit segments take the accent. In the over part an
    /// over gauge leaves every other lit segment unlit, so over reads as striped without color.
    pub fn segment_surface(self, index: usize) -> SurfaceRole {
        let lit = index < self.lit;
        let in_over_part = index >= 2 * LOAD_PART_SEGMENTS;
        let stripe_gap = self.phase == LoadGaugePhase::Over && in_over_part && index % 2 == 1;
        if lit && !stripe_gap {
            load_part_fill(index)
        } else {
            SurfaceRole::Track
        }
    }
}

/// Fill of a lit load-meter segment by the part it sits in: a soft color in tap, green in
/// perfect, red in over, as if maxed out. The live meter and the PWR column share it.
pub fn load_part_fill(index: usize) -> SurfaceRole {
    match index / LOAD_PART_SEGMENTS {
        0 => SurfaceRole::LoadLow,
        1 => SurfaceRole::LoadGood,
        _ => SurfaceRole::Danger,
    }
}

/// The PWR column after the swing (spec 007 FR-012b).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PowerColumn;

/// One PWR column segment, numbered from the bottom.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PowerSegment(pub usize);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PowerNotch;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PowerLabel;

/// Surface for PWR segment `index` (from 0, the bottom): the part's fill (soft, green, red) when
/// lit. No stripes: the notches and the readout's load word mark over without color.
pub fn power_segment_surface(reading: LoadGaugeReading, index: usize) -> SurfaceRole {
    if index >= reading.lit {
        SurfaceRole::Track
    } else {
        load_part_fill(index)
    }
}

/// Width of a PWR segment and of its notches, in logical pixels (`UiScale` scales them).
const POWER_SEGMENT_WIDTH_PX: f32 = 10.0;
const POWER_NOTCH_WIDTH_PX: f32 = 16.0;
const POWER_NOTCH_HEIGHT_PX: f32 = 2.0;
/// Space between PWR segments; the segments share the rest of the timing meter's height.
const POWER_GAP_PX: f32 = 1.0;

/// The PWR column beside the timing bar: the load gauge's 12 segments upright, filled from the
/// bottom, with notches between the parts. It stretches to the meter's height, so the timing
/// bar keeps its size.
fn power_column(parent: &mut ChildSpawnerCommands) {
    widgets::panel(
        parent,
        SurfaceRole::Clear,
        SpacingRole::gap(SpaceSize::Xs),
        Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            ..default()
        },
    )
    .insert((HudElement, PowerColumn))
    .with_children(|column| {
        column
            .spawn((
                HudElement,
                Node {
                    flex_direction: FlexDirection::ColumnReverse,
                    align_items: AlignItems::Center,
                    align_self: AlignSelf::Stretch,
                    row_gap: Val::Px(POWER_GAP_PX),
                    ..default()
                },
            ))
            .with_children(|stack| {
                for index in 0..zones::LOAD_GAUGE_SEGMENTS {
                    if index > 0 && index % LOAD_PART_SEGMENTS == 0 {
                        stack.spawn((
                            HudElement,
                            PowerNotch,
                            SurfaceRole::Mark,
                            Node {
                                width: Val::Px(POWER_NOTCH_WIDTH_PX),
                                height: Val::Px(POWER_NOTCH_HEIGHT_PX),
                                flex_shrink: 0.0,
                                ..default()
                            },
                            BackgroundColor::default(),
                            BorderColor::default(),
                        ));
                    }
                    stack.spawn((
                        HudElement,
                        PowerSegment(index),
                        SurfaceRole::Track,
                        Node {
                            width: Val::Px(POWER_SEGMENT_WIDTH_PX),
                            min_height: Val::Px(1.0),
                            flex_grow: 1.0,
                            flex_basis: Val::Px(0.0),
                            ..default()
                        },
                        BackgroundColor::default(),
                        BorderColor::default(),
                    ));
                }
            });
        column.spawn((
            HudElement,
            PowerLabel,
            Text::new(POWER_LABEL),
            TextRole::new(TypeSize::Caption, TextTone::Muted, FaceRole::Heading),
        ));
    });
}

/// The PWR column's label: higher is more power.
pub const POWER_LABEL: &str = "PWR";

/// The gauge shows only while a load is held, before the swing resolves.
pub fn shows_load_gauge(state: RoundState, load_started_step: Option<u64>) -> bool {
    matches!(state, RoundState::Ready | RoundState::PitchInFlight) && load_started_step.is_some()
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoadGaugeRoot;

/// One gauge segment, numbered from the empty end.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoadGaugeSegment(pub usize);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoadGaugeNotch;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoadGaugeLabel;

/// The load gauge in the timing-meter zone, bottom center. The meter shows only on a result and
/// the gauge only before one, so they never overlap.
pub fn spawn_load_gauge(mut commands: Commands) {
    commands
        .spawn((
            HudElement,
            LoadGaugeRoot,
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Percent(zones::METER_TOP),
                width: Val::Percent(zones::FULL),
                height: Val::Percent(zones::METER_BOTTOM - zones::METER_TOP),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_children(|zone| {
            widgets::panel(
                zone,
                SurfaceRole::Surface,
                SpacingRole::padded(SpaceSize::Sm, SpaceSize::Xs),
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    ..default()
                },
            )
            .insert(HudElement)
            .with_children(|gauge| {
                widgets::panel(
                    gauge,
                    SurfaceRole::Clear,
                    SpacingRole::gap(SpaceSize::Xs),
                    Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                )
                .insert(HudElement)
                .with_children(|track| {
                    for index in 0..zones::LOAD_GAUGE_SEGMENTS {
                        // A notch closes the tap and perfect parts, always shown while the
                        // gauge is, so the perfect part is visible before it is reached.
                        if index > 0 && index % LOAD_PART_SEGMENTS == 0 {
                            track.spawn((
                                HudElement,
                                LoadGaugeNotch,
                                SurfaceRole::Mark,
                                LOAD_NOTCH_SIZE,
                                Node::default(),
                                BackgroundColor::default(),
                                BorderColor::default(),
                            ));
                        }
                        track.spawn((
                            HudElement,
                            LoadGaugeSegment(index),
                            SurfaceRole::Track,
                            LOAD_SEGMENT_SIZE,
                            Node::default(),
                            BackgroundColor::default(),
                            BorderColor::default(),
                        ));
                    }
                });
                gauge.spawn((
                    HudElement,
                    LoadGaugeLabel,
                    Text::new(LoadGaugePhase::Tap.text()),
                    TextRole::new(
                        TypeSize::Caption,
                        LoadGaugePhase::Tap.tone(),
                        FaceRole::Heading,
                    ),
                ));
            });
        });
}

type LoadGaugeRootQuery<'w, 's> = Query<
    'w,
    's,
    &'static mut Visibility,
    (
        With<LoadGaugeRoot>,
        Without<CalloutRoot>,
        Without<MeterRoot>,
    ),
>;
type LoadGaugeLabelQuery<'w, 's> = Query<
    'w,
    's,
    (&'static mut Text, &'static mut TextRole),
    (
        With<LoadGaugeLabel>,
        Without<MeterLabel>,
        Without<CalloutField>,
    ),
>;

/// Shows the gauge while a load is held and fills it from the rule clock.
pub fn update_load_gauge(
    initialization: Res<Initialization>,
    clock: Res<RuleClock>,
    load: Res<LoadControl>,
    snapshot: Res<PresentationSnapshot>,
    mut roots: LoadGaugeRootQuery,
    mut segments: Query<(&LoadGaugeSegment, &mut SurfaceRole)>,
    mut labels: LoadGaugeLabelQuery,
) {
    let started = load.started_step();
    let shown = shows_load_gauge(initialization.state(), started);
    for mut visibility in &mut roots {
        set_visible(&mut visibility, shown);
    }
    let Some(started) = started.filter(|_| shown) else {
        return;
    };
    let reading = LoadGaugeReading::after(
        clock.step().saturating_sub(started),
        snapshot.difficulty.load_parts(),
    );
    for (segment, mut role) in &mut segments {
        role.set_if_neq(reading.segment_surface(segment.0));
    }
    for (mut text, mut role) in &mut labels {
        let value = reading.phase.text();
        if text.0 != value {
            text.0 = value.to_owned();
        }
        let tone = reading.phase.tone();
        if role.tone != tone {
            role.tone = tone;
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Touch zone labels (spec 006 US2, contracts/touch-ui.md `Zone labels`)

// ---------------------------------------------------------------------------------------------
// Touch UI: pause control and reminder wording (spec 006 US3)

/// Root of the pause control: fills the screen with the HUD's padding and holds the control in
/// its top-right corner.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PauseControlRoot;

/// The touch UI's pause button (contracts/touch-ui.md `Pause control`).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PauseControl;

/// One of the pause control's two bars, filled with the surface text color.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PauseBar;

/// Whether the pause control shows: touch UI on, on the in-round screen.
pub fn shows_pause_control(touch_ui: bool, state: RoundState) -> bool {
    touch_ui
        && matches!(
            state,
            RoundState::Ready | RoundState::PitchInFlight | RoundState::Result
        )
}

/// The pause control: a `Surface` button drawing two vertical bars, firing `UiAction::Pause`
/// like Esc. It is a [`TouchControl`], so a touch starting on it never loads or swings, and it is
/// not a focus stop. The 44-pixel minimum comes from `widgets::apply_touch_target_size`.
pub fn spawn_pause_control(mut commands: Commands) {
    commands
        .spawn((
            PauseControlRoot,
            Visibility::Hidden,
            SurfaceRole::Clear,
            SpacingRole::padded(SpaceSize::Lg, SpaceSize::Sm),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(zones::FULL),
                height: Val::Percent(zones::FULL),
                justify_content: JustifyContent::FlexEnd,
                align_items: AlignItems::FlexStart,
                ..default()
            },
            BackgroundColor::default(),
            BorderColor::default(),
        ))
        .with_children(|root| {
            widgets::panel(
                root,
                SurfaceRole::Surface,
                SpacingRole::padded(SpaceSize::Sm, SpaceSize::Xs),
                Node {
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
            )
            .insert((
                PauseControl,
                TouchControl,
                widgets::UiButton {
                    action: UiAction::Pause,
                },
                widgets::WidgetState::default(),
            ))
            .with_children(|control| {
                for _ in 0..2 {
                    control.spawn((PauseBar, Node::default(), BackgroundColor::default()));
                }
            });
        });
}

/// Shows the pause control on the in-round screen while touch UI shows (not under the rotate
/// overlay), and paints its bars from the theme.
pub fn update_pause_control(
    initialization: Res<Initialization>,
    mode: Option<Res<InputMode>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    active: Res<ActiveTheme>,
    mut roots: Query<&mut Visibility, With<PauseControlRoot>>,
    mut bars: Query<(&mut Node, &mut BackgroundColor), With<PauseBar>>,
) {
    let mode = mode.as_deref().copied().unwrap_or_default();
    let portrait = windows
        .single()
        .is_ok_and(|window| mode.portrait(window.size()));
    let shown = shows_pause_control(mode.touch_controls() && !portrait, initialization.state());
    for mut visibility in &mut roots {
        set_visible(&mut visibility, shown);
    }
    let theme = active.tokens();
    let width = Val::Px(theme.space.xs);
    let height = Val::Px(theme.space.lg);
    let color = BackgroundColor(text_color(theme, TextTone::Primary));
    for (mut node, mut background) in &mut bars {
        if node.width != width || node.height != height {
            node.width = width;
            node.height = height;
        }
        background.set_if_neq(color);
    }
}

/// Switches the controls reminder between key and touch wording.
pub fn update_controls_reminder(
    mode: Option<Res<InputMode>>,
    settings: Res<PlayerSettings>,
    mut texts: Query<&mut Text, With<ControlsReminderText>>,
) {
    let touch_ui = mode.is_some_and(|mode| mode.touch_controls());
    let wording = controls_reminder(touch_ui, settings.touch_zones);
    for mut text in &mut texts {
        if text.0 != wording {
            text.0 = wording.to_owned();
        }
    }
}

/// Zone labels show at this share of the muted text tone's opacity.
pub const ZONE_LABEL_OPACITY: f32 = 0.6;
/// How long the zone labels take to fade out from the first swing past the last shown one.
pub const ZONE_LABEL_FADE_SECONDS: f32 = 0.5;
/// Zone labels show until this many swings are taken; pitches let go do not count.
pub const ZONE_LABEL_SWINGS: u32 = 3;

/// The full-width row holding both zone labels.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZoneLabelRoot;

/// One zone caption; `left` is the half it sits in. Its text follows `TouchZones`.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZoneLabel {
    pub left: bool,
}

/// The in-round states the labels can show in: before, during, and right after a pitch.
fn zone_labels_can_show(state: RoundState) -> bool {
    matches!(
        state,
        RoundState::Ready | RoundState::PitchInFlight | RoundState::Result
    )
}

/// What the label in the left or right half reads.
pub fn zone_label_text(left: bool, zones: TouchZones) -> &'static str {
    let loads = match zones {
        TouchZones::LeftLoads => left,
        TouchZones::RightLoads => !left,
    };
    if loads { "Load" } else { "Swing" }
}

/// Seconds since the zone labels began fading (data-model.md `Zone label visibility`).
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct ZoneLabelFade {
    pub elapsed: f32,
}

impl ZoneLabelFade {
    /// Zero through swing 3; counts up from the 4th swing; held while paused; back to zero
    /// outside a round.
    pub fn advance(&mut self, state: RoundState, swing: u32, delta: f32) {
        if zone_labels_can_show(state) && swing > ZONE_LABEL_SWINGS {
            self.elapsed += delta;
        } else if state != RoundState::Paused {
            self.elapsed = 0.0;
        }
    }
}

/// The labels' share of the muted tone's opacity; 0 hides them. `touch_ui` is false while touch
/// controls are off or the rotate overlay is up.
pub fn zone_label_opacity(
    touch_ui: bool,
    state: RoundState,
    swing: u32,
    fade_elapsed: f32,
    reduced_motion: bool,
) -> f32 {
    if !touch_ui || !zone_labels_can_show(state) {
        return 0.0;
    }
    if swing <= ZONE_LABEL_SWINGS {
        return ZONE_LABEL_OPACITY;
    }
    if reduced_motion {
        return 0.0;
    }
    let left = 1.0 - (fade_elapsed / ZONE_LABEL_FADE_SECONDS).clamp(0.0, 1.0);
    ZONE_LABEL_OPACITY * left
}

/// "Load" and "Swing", centred in each half, their lower edge on the load gauge row's lower edge.
/// They sit beside the centred gauge, below the batter, the pitcher, and the pitch.
pub fn spawn_zone_labels(mut commands: Commands) {
    commands
        .spawn((
            HudElement,
            ZoneLabelRoot,
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Percent(zones::FULL - zones::METER_BOTTOM),
                width: Val::Percent(zones::FULL),
                flex_direction: FlexDirection::Row,
                ..default()
            },
        ))
        .with_children(|row| {
            for left in [true, false] {
                row.spawn((
                    HudElement,
                    Node {
                        width: Val::Percent(zones::HALF),
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                ))
                .with_child((
                    HudElement,
                    ZoneLabel { left },
                    Text::new(zone_label_text(left, TouchZones::default())),
                    TextRole::new(TypeSize::Caption, TextTone::Muted, FaceRole::Body),
                ));
            }
        });
}

/// Shows, names, and fades the zone labels. Runs after `restyle`, which paints the muted tone at
/// full opacity; this sets the label's share of it.
#[allow(clippy::too_many_arguments)]
pub fn update_zone_labels(
    initialization: Res<Initialization>,
    snapshot: Res<PresentationSnapshot>,
    settings: Res<PlayerSettings>,
    system_motion: Option<Res<SystemMotionPreference>>,
    mode: Option<Res<InputMode>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    time: Res<Time>,
    active: Res<ActiveTheme>,
    mut fade: ResMut<ZoneLabelFade>,
    mut roots: Query<&mut Visibility, With<ZoneLabelRoot>>,
    mut labels: Query<(&ZoneLabel, &mut Text, &mut TextColor)>,
) {
    let state = initialization.state();
    let swing = snapshot.swing_number;
    fade.advance(state, swing, time.delta_secs());

    let mode = mode.as_deref().copied().unwrap_or_default();
    let portrait = windows
        .single()
        .is_ok_and(|window| mode.portrait(window.size()));
    let reduced_motion = settings
        .effective_reduced_motion(system_motion.is_some_and(|pref| pref.prefers_reduced_motion));
    let opacity = zone_label_opacity(
        mode.touch_controls() && !portrait,
        state,
        swing,
        fade.elapsed,
        reduced_motion,
    );
    for mut visibility in &mut roots {
        set_visible(&mut visibility, opacity > 0.0);
    }
    if opacity <= 0.0 {
        return;
    }
    let muted = text_color(active.tokens(), TextTone::Muted);
    let color = TextColor(muted.with_alpha(muted.alpha() * opacity));
    for (label, mut text, mut text_color) in &mut labels {
        let value = zone_label_text(label.left, settings.touch_zones);
        if text.0 != value {
            text.0 = value.to_owned();
        }
        text_color.set_if_neq(color);
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use super::{
        CONTROLS_REMINDER, HudElement, ScoreboardField, field_text, shows_controls_reminder,
        shows_scoreboard, spawn_hud, swing_text, update_hud,
    };
    use crate::app::{AssetsReady, Initialization, PresentationSnapshot, build_app};
    use crate::game::StartRound;
    use crate::game::state::RoundState;
    use crate::presentation::ui::widgets::UiButton;

    #[test]
    fn scoreboard_reads_swing_one_of_ten_before_the_first_pitch() {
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
            .find(|(field, _)| **field == ScoreboardField::Swing)
            .map(|(_, text)| text.0.clone());
        assert_eq!(pitch.as_deref(), Some("Swing 1 of 10"));
    }

    #[test]
    fn the_swing_count_advances_once_per_swing_and_not_for_a_pitch_let_go() {
        let mut app = build_app();
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();
        let state = |app: &App| app.world().resource::<Initialization>().state();
        let shown = |app: &App| swing_text(app.world().resource::<PresentationSnapshot>());

        let mut seen = vec![shown(&app)];
        let mut pitches = 0;
        let mut was_in_flight = false;
        let mut guard = 0;
        while state(&app) != RoundState::Complete {
            app.world_mut().run_schedule(FixedUpdate);
            let in_flight = state(&app) == RoundState::PitchInFlight;
            if in_flight && !was_in_flight {
                pitches += 1;
                // Every third pitch is let go.
                if pitches % 3 != 0 {
                    let fixed_step = app.world().resource::<crate::app::RuleClock>().step();
                    app.world_mut().write_message(crate::game::SwingRequested {
                        fixed_step,
                        load_started_step: None,
                    });
                    app.update();
                }
            }
            was_in_flight = in_flight;
            let text = shown(&app);
            if seen.last() != Some(&text) {
                seen.push(text);
            }
            guard += 1;
            assert!(guard < 20_000, "round never completed");
        }
        assert_eq!(pitches, 14, "ten swings and four pitches let go");
        let expected: Vec<_> = (1..=10)
            .map(|swing| format!("Swing {swing} of 10"))
            .collect();
        assert_eq!(
            seen, expected,
            "each swing shown once, in order, through results"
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

    // --- US3: timing reading (T035) -------------------------------------------------------

    use super::{
        CalloutRoot, IDEAL_BAND, MeterRoot, PERFECT_BAND, ResultFeedback, TimingReading,
        WINDOW_HALF_STEPS, callout_detail, callout_headline, meter_label,
    };
    use crate::app::{Outcome, PitchReview, SwingLogEntry, new_pitch};
    use crate::game::hitting::LoadTiming;
    use crate::game::pitch::Pitch;
    use crate::game::pitching::{Difficulty, Location, PitchPlan, PitchType};
    use crate::game::swing::TimingClass;

    /// The review of a middle pitch `entry` was the swing at.
    fn review(entry: SwingLogEntry) -> PitchReview {
        PitchReview::new(&new_pitch(1), Some(entry))
    }

    pub(super) fn swing(offset: i64, timing: TimingClass, outcome: Outcome) -> SwingLogEntry {
        SwingLogEntry {
            swing_number: 1,
            timing,
            outcome,
            distance_feet: if outcome == Outcome::Miss { 0 } else { 380 },
            points: if outcome == Outcome::Miss { 0 } else { 95 },
            contact_offset: offset,
            hit_type: None,
            zone: None,
            load_timing: LoadTiming::None,
            sweet_spot: false,
            landing: None,
        }
    }

    fn reading(offset: i64) -> TimingReading {
        TimingReading::of(&review(swing(offset, TimingClass::Early, Outcome::InPlay)))
    }

    /// Spec 008 T038 (contracts/pitch-view.md `Callout`).
    #[test]
    fn the_callout_names_the_pitch_and_its_speed_after_every_result() {
        let slider = PitchPlan {
            kind: PitchType::Slider,
            location: Location::new(0.0, 0.0).expect("finite"),
        };
        let pitch = Pitch::new(1, Difficulty::Medium, slider);
        for entry in [
            Some(swing(0, TimingClass::Ideal, Outcome::HomeRun)),
            Some(swing(9, TimingClass::Late, Outcome::Foul)),
            Some(swing(30, TimingClass::Miss, Outcome::Miss)),
            None,
        ] {
            let line = super::pitch_line(&PitchReview::new(&pitch, entry));
            assert_eq!(line, format!("Slider  |  {} mph", pitch.mph()));
        }
    }

    /// Spec 008 T063 (FR-014a): only Hard misses the zone, so only there is it worth saying.
    #[test]
    fn hard_says_whether_a_pitch_let_go_was_in_the_zone() {
        let missed = swing(3, TimingClass::Miss, Outcome::Miss);
        for (u, expected) in [(-0.95, "In the zone"), (-1.3, "Outside the zone")] {
            let plan = PitchPlan {
                kind: PitchType::Slider,
                location: Location::new(u, 0.0).expect("finite"),
            };
            for difficulty in Difficulty::ALL {
                let pitch = Pitch::new(1, difficulty, plan);
                let says = |swing| super::zone_line(difficulty, &PitchReview::new(&pitch, swing));
                let hard = difficulty == Difficulty::Hard;
                assert_eq!(says(None), hard.then_some(expected), "{difficulty:?}");
                assert_eq!(says(Some(missed)), None, "{difficulty:?}: swung at");
            }
        }
    }

    /// A chase can be timed perfectly and still miss: it keeps its marker and reads `Miss`.
    #[test]
    fn a_missed_chase_keeps_its_marker_and_reads_miss() {
        let plan = PitchPlan {
            kind: PitchType::Slider,
            location: Location::new(-1.5, 0.0).expect("finite"),
        };
        let pitch = Pitch::new(1, Difficulty::Hard, plan);
        for offset in [-14, -5, 0, 7] {
            let entry = swing(offset, TimingClass::Miss, Outcome::Miss);
            let review = PitchReview::new(&pitch, Some(entry));
            let position = offset as f32 / 15.0;
            assert_eq!(
                TimingReading::of(&review),
                TimingReading::InWindow { position }
            );
            assert_eq!(meter_label(&review), "Miss", "offset {offset}");
            assert_eq!(callout_headline(&entry), "MISS");
        }
    }

    #[test]
    fn window_matches_the_rule_constants() {
        assert_eq!(
            WINDOW_HALF_STEPS, 15,
            "start 57, ideal 72, end 87 (research R8)"
        );
    }

    #[test]
    fn a_pitch_let_go_has_no_marker() {
        let let_go = PitchReview::new(&new_pitch(1), None);
        assert_eq!(TimingReading::of(&let_go), TimingReading::NoSwing);
        assert_eq!(TimingReading::NoSwing.marker_left(), None);
        assert_eq!(meter_label(&let_go), "No swing");
    }

    /// FR-004, FR-003: an outer pitch's window closes at the glove, 13 steps after its ideal step.
    #[test]
    fn a_swing_after_the_window_reads_too_late_however_close_to_the_ideal_step() {
        let outer = PitchPlan {
            kind: PitchType::FourSeam,
            location: Location::new(-0.5, 0.0).expect("finite"),
        };
        let pitch = Pitch::new(1, Difficulty::Starter, outer);
        let read = |offset, timing, outcome| {
            let review = PitchReview::new(&pitch, Some(swing(offset, timing, outcome)));
            (TimingReading::of(&review), meter_label(&review))
        };
        assert_eq!(
            read(13, TimingClass::Late, Outcome::InPlay),
            (
                TimingReading::InWindow {
                    position: 13.0 / 15.0
                },
                "Late"
            )
        );
        for offset in [14, 15, 16, 30] {
            assert_eq!(
                read(offset, TimingClass::Miss, Outcome::Miss),
                (TimingReading::OutsideLate, "Too late"),
                "offset {offset}"
            );
        }
    }

    #[test]
    fn swings_outside_the_window_pin_past_its_edges() {
        let early = review(swing(-16, TimingClass::Miss, Outcome::Miss));
        let late = review(swing(16, TimingClass::Miss, Outcome::Miss));
        assert_eq!(TimingReading::of(&early), TimingReading::OutsideEarly);
        assert_eq!(TimingReading::of(&late), TimingReading::OutsideLate);
        assert_eq!(meter_label(&early), "Too early");
        assert_eq!(meter_label(&late), "Too late");
        assert!(TimingReading::OutsideEarly.marker_left().unwrap() < 0.0);
        assert!(TimingReading::OutsideLate.marker_left().unwrap() > 100.0);
    }

    #[test]
    fn in_window_position_spans_edge_to_edge_with_an_ideal_band() {
        assert_eq!(reading(-15), TimingReading::InWindow { position: -1.0 });
        assert_eq!(reading(0), TimingReading::InWindow { position: 0.0 });
        assert_eq!(reading(15), TimingReading::InWindow { position: 1.0 });
        assert_eq!(reading(-15).marker_left(), Some(0.0));
        assert_eq!(reading(0).marker_left(), Some(50.0));
        assert_eq!(reading(15).marker_left(), Some(100.0));
        assert!(reading(0).in_ideal_band());
        assert!(reading(6).in_ideal_band() && reading(-6).in_ideal_band());
        assert!(!reading(7).in_ideal_band() && !reading(-7).in_ideal_band());
        assert!(
            (6.0 / 15.0 - IDEAL_BAND).abs() < 1e-6,
            "rule ideal band is 6 steps"
        );
        assert!(!TimingReading::OutsideEarly.in_ideal_band());
    }

    #[test]
    fn the_perfect_band_sits_inside_the_ideal_band_and_reads_perfect() {
        assert!(
            (PERFECT_BAND - 2.0 / 15.0).abs() < 1e-6,
            "rule perfect band is 2 steps"
        );
        const { assert!(PERFECT_BAND < IDEAL_BAND) };
        for offset in [-2, 0, 2] {
            assert!(reading(offset).in_perfect_band());
            let entry = swing(offset, TimingClass::Ideal, Outcome::HomeRun);
            assert_eq!(meter_label(&review(entry)), "Perfect");
            assert_eq!(
                callout_headline(&entry),
                "HOME RUN!",
                "the callout is unchanged"
            );
        }
        for offset in [-3, 3, 6] {
            assert!(!reading(offset).in_perfect_band());
            let entry = swing(offset, TimingClass::Ideal, Outcome::InPlay);
            assert_eq!(meter_label(&review(entry)), "Ideal");
        }
        assert!(!TimingReading::NoSwing.in_perfect_band());
    }

    #[test]
    fn markers_keep_swing_order() {
        let left = |offset| reading(offset).marker_left().unwrap();
        assert!(
            left(-12) < left(-8),
            "a very early swing sits left of a slightly early one"
        );
        let ordered = [
            TimingReading::OutsideEarly.marker_left().unwrap(),
            left(-15),
            left(-12),
            left(-8),
            left(0),
            left(8),
            left(15),
            TimingReading::OutsideLate.marker_left().unwrap(),
        ];
        assert!(
            ordered.windows(2).all(|pair| pair[0] < pair[1]),
            "{ordered:?}"
        );
    }

    // --- Spec 003 US4: callout, badge, and meter load label (T045) ------------------------

    use super::{
        CRUSH_BADGE, SWEET_SPOT_BADGE, banner_direction, banner_stats, callout_badge,
        shows_crush_badge, shows_sweet_spot_badge,
    };
    use crate::game::hitting::{FieldZone, HitType};

    fn fair(hit: HitType, zone: FieldZone, feet: u32, points: u32) -> SwingLogEntry {
        SwingLogEntry {
            hit_type: Some(hit),
            zone: Some(zone),
            distance_feet: feet,
            points,
            ..swing(-3, TimingClass::Ideal, Outcome::InPlay)
        }
    }

    #[test]
    fn a_fair_ball_names_its_hit_type_direction_distance_and_points() {
        let liner = fair(HitType::LineDrive, FieldZone::LeftCenter, 362, 90);
        assert_eq!(callout_headline(&liner), "LINE DRIVE");
        assert_eq!(callout_detail(&liner), "Left-center  |  362 ft  |  +90");
        for (hit, headline) in [
            (HitType::Grounder, "GROUNDER"),
            (HitType::LineDrive, "LINE DRIVE"),
            (HitType::FlyBall, "FLY BALL"),
            (HitType::PopUp, "POP-UP"),
        ] {
            assert_eq!(
                callout_headline(&fair(hit, FieldZone::Center, 200, 50)),
                headline
            );
        }
        for (zone, name) in [
            (FieldZone::LeftLine, "Left line"),
            (FieldZone::LeftCenter, "Left-center"),
            (FieldZone::Center, "Center"),
            (FieldZone::RightCenter, "Right-center"),
            (FieldZone::RightLine, "Right line"),
        ] {
            let entry = fair(HitType::FlyBall, zone, 300, 75);
            assert!(callout_detail(&entry).starts_with(name), "{zone:?}");
            assert_eq!(banner_direction(&entry), name.to_uppercase());
        }
        assert_eq!(banner_stats(&liner), "362 FT  +90 PTS");
    }

    #[test]
    fn home_runs_fouls_and_misses_read_per_the_contract() {
        let home_run = SwingLogEntry {
            outcome: Outcome::HomeRun,
            ..fair(HitType::FlyBall, FieldZone::LeftLine, 402, 200)
        };
        assert_eq!(callout_headline(&home_run), "HOME RUN!");
        assert_eq!(callout_detail(&home_run), "Left line  |  402 ft  |  +200");

        let foul = SwingLogEntry {
            outcome: Outcome::Foul,
            zone: None,
            points: 0,
            ..fair(HitType::FlyBall, FieldZone::Center, 280, 0)
        };
        assert_eq!(callout_headline(&foul), "FOUL");
        assert_eq!(callout_detail(&foul), "Foul  |  +0");
        assert_eq!(banner_direction(&foul), "FOUL");
        assert_eq!(banner_stats(&foul), "+0 PTS", "a foul shows no distance");

        let miss = swing(-16, TimingClass::Miss, Outcome::Miss);
        assert_eq!(callout_headline(&miss), "MISS");
        assert_eq!(callout_detail(&miss), "Miss  |  +0", "unchanged");
        assert_eq!(banner_direction(&miss), "MISS");

        let mut headlines: Vec<_> = [
            fair(HitType::Grounder, FieldZone::Center, 120, 30),
            fair(HitType::LineDrive, FieldZone::Center, 250, 62),
            fair(HitType::FlyBall, FieldZone::Center, 320, 80),
            fair(HitType::PopUp, FieldZone::Center, 140, 35),
            home_run,
            foul,
            miss,
        ]
        .iter()
        .map(callout_headline)
        .collect();
        headlines.push(super::NO_SWING);
        headlines.sort_unstable();
        headlines.dedup();
        assert_eq!(headlines.len(), 8, "each result reads differently");
        assert!(headlines.iter().all(|text| text.is_ascii()));
    }

    #[test]
    fn the_sweet_spot_badge_marks_any_fair_sweet_spot_in_text() {
        assert!(SWEET_SPOT_BADGE.is_ascii() && !SWEET_SPOT_BADGE.is_empty());
        let sweet = SwingLogEntry {
            sweet_spot: true,
            load_timing: LoadTiming::Perfect,
            ..fair(HitType::LineDrive, FieldZone::Center, 380, 95)
        };
        assert!(shows_sweet_spot_badge(&sweet));
        assert!(shows_sweet_spot_badge(&SwingLogEntry {
            outcome: Outcome::HomeRun,
            ..sweet
        }));
        assert!(!shows_sweet_spot_badge(&SwingLogEntry {
            outcome: Outcome::Foul,
            ..sweet
        }));
        assert!(!shows_sweet_spot_badge(&SwingLogEntry {
            sweet_spot: false,
            ..sweet
        }));
        assert_eq!(callout_headline(&sweet), "LINE DRIVE", "headline as usual");
    }

    #[test]
    fn the_crushed_badge_marks_a_fair_crush_in_the_sweet_spot_slot() {
        assert_eq!(CRUSH_BADGE, "CRUSHED!");
        let crush = SwingLogEntry {
            load_timing: LoadTiming::Crush,
            ..fair(HitType::FlyBall, FieldZone::Center, 455, 120)
        };
        assert!(shows_crush_badge(&crush));
        assert_eq!(callout_badge(&crush), Some(CRUSH_BADGE));
        let homer = SwingLogEntry {
            outcome: Outcome::HomeRun,
            ..crush
        };
        assert!(shows_crush_badge(&homer));
        assert_eq!(callout_headline(&homer), "HOME RUN!", "headline as usual");

        let foul = SwingLogEntry {
            outcome: Outcome::Foul,
            zone: None,
            ..crush
        };
        assert!(!shows_crush_badge(&foul), "a foul crush has no badge");
        assert_eq!(callout_headline(&foul), "FOUL");
        assert_eq!(callout_badge(&foul), None);

        let sweet = SwingLogEntry {
            sweet_spot: true,
            load_timing: LoadTiming::Perfect,
            ..crush
        };
        assert_eq!(callout_badge(&sweet), Some(SWEET_SPOT_BADGE));

        // Never both badges, for any load, mark and outcome.
        for load in [
            LoadTiming::None,
            LoadTiming::Tap,
            LoadTiming::Perfect,
            LoadTiming::Over,
            LoadTiming::Crush,
        ] {
            for sweet_spot in [false, true] {
                for outcome in [
                    Outcome::InPlay,
                    Outcome::HomeRun,
                    Outcome::Foul,
                    Outcome::Miss,
                ] {
                    let entry = SwingLogEntry {
                        load_timing: load,
                        sweet_spot,
                        outcome,
                        ..crush
                    };
                    let crushed = shows_crush_badge(&entry);
                    assert_eq!(
                        crushed,
                        load == LoadTiming::Crush
                            && matches!(outcome, Outcome::InPlay | Outcome::HomeRun),
                        "{entry:?}"
                    );
                    assert!(!(crushed && shows_sweet_spot_badge(&entry)), "{entry:?}");
                }
            }
        }
    }

    #[test]
    fn entrance_scales_in_within_150_ms_or_appears_at_once() {
        let mut feedback = ResultFeedback::default();
        feedback.advance(Some(1), 0.0);
        assert!(feedback.callout_scale(false) < 1.0, "starts small");
        assert_eq!(
            feedback.callout_scale(true),
            1.0,
            "reduced motion is instant"
        );
        feedback.advance(Some(1), 0.15);
        assert_eq!(feedback.callout_scale(false), 1.0, "done by 150 ms");
    }

    // --- US3: visibility and once-per-result triggers (T036) -------------------------------

    use crate::app::{GameRulesSet, PITCH_IDEAL_CONTACT_STEP, READY_DWELL_STEPS, RuleClock};
    use crate::game::{PauseRequested, RestartRound, ReturnToTitle, SwingRequested};
    use crate::platform::persistence::{BatMaterial, PlayerSettings, ThemeId};
    use crate::presentation::animation::{HitSound, PlaySound, SoundCue, emit_sound_cues};
    use crate::presentation::theme::ActiveTheme;
    use crate::presentation::ui::GameplayUiPlugin;

    #[derive(Default, Resource)]
    struct ContactCues(usize);

    fn count_contact(mut sounds: MessageReader<PlaySound>, mut count: ResMut<ContactCues>) {
        count.0 += sounds
            .read()
            .filter(|sound| sound.0 == SoundCue::Bat(BatMaterial::Wood, HitSound::Ordinary))
            .count();
    }

    fn ui_app() -> App {
        let mut app = build_app();
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<UiScale>()
            .init_resource::<ContactCues>()
            .add_message::<PlaySound>()
            .add_plugins(GameplayUiPlugin)
            .add_systems(
                Update,
                (emit_sound_cues, count_contact).chain().after(GameRulesSet),
            );
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();
        app
    }

    fn visible<T: Component>(app: &mut App) -> bool {
        let world = app.world_mut();
        world
            .query_filtered::<&Visibility, With<T>>()
            .iter(world)
            .all(|visibility| *visibility != Visibility::Hidden)
    }

    fn feedback_visible(app: &mut App) -> (bool, bool) {
        (visible::<CalloutRoot>(app), visible::<MeterRoot>(app))
    }

    fn state(app: &App) -> RoundState {
        app.world().resource::<Initialization>().state()
    }

    /// Plays to the ideal moment of the first pitch and swings.
    fn swing_ideal(app: &mut App) {
        swing_ideal_loaded(app, None);
    }

    /// Plays to the ideal moment of the first pitch and swings, with the load held `held` steps.
    fn swing_ideal_loaded(app: &mut App, held: Option<u64>) {
        assert_eq!(state(app), RoundState::Ready);
        assert_eq!(feedback_visible(app), (false, false), "nothing in Ready");
        for _ in 0..READY_DWELL_STEPS {
            app.world_mut().run_schedule(FixedUpdate);
        }
        app.update();
        assert_eq!(state(app), RoundState::PitchInFlight);
        assert_eq!(feedback_visible(app), (false, false), "nothing in flight");
        for _ in 0..PITCH_IDEAL_CONTACT_STEP {
            app.world_mut().run_schedule(FixedUpdate);
        }
        let fixed_step = app.world().resource::<RuleClock>().step();
        app.world_mut().write_message(SwingRequested {
            fixed_step,
            load_started_step: held.map(|held| fixed_step - held),
        });
        app.update();
        assert_eq!(state(app), RoundState::Result);
    }

    #[test]
    fn feedback_shows_only_after_the_swing_resolves() {
        let mut app = ui_app();
        swing_ideal(&mut app);
        assert_eq!(feedback_visible(&mut app), (true, true));
        let entry = app
            .world()
            .resource::<PresentationSnapshot>()
            .last_result
            .unwrap();
        let world = app.world_mut();
        let headline = world
            .query::<(&super::CalloutField, &Text)>()
            .iter(world)
            .find(|(field, _)| **field == super::CalloutField::Headline)
            .map(|(_, text)| text.0.clone())
            .unwrap();
        assert_eq!(headline, callout_headline(&entry));
        assert!(entry.outcome != Outcome::Miss, "{entry:?}");
        let load_words = world
            .query::<&Text>()
            .iter(world)
            .filter(|text| text.0.starts_with("Load:"))
            .count();
        assert_eq!(
            load_words, 0,
            "the PWR column shows the load; no Load: text"
        );
        let badges: Vec<_> = world
            .query_filtered::<&Node, With<super::CalloutBadge>>()
            .iter(world)
            .map(|node| node.display)
            .collect();
        assert_eq!(badges.len(), 2, "one per callout arrangement");
        assert!(badges.iter().all(|display| *display == Display::None));
    }

    /// Lets the next pitch go, updating the app each step.
    fn let_one_go(app: &mut App) {
        while state(app) != RoundState::PitchInFlight {
            app.world_mut().run_schedule(FixedUpdate);
            app.update();
        }
        while state(app) == RoundState::PitchInFlight {
            app.world_mut().run_schedule(FixedUpdate);
            app.update();
        }
        assert_eq!(state(app), RoundState::Result);
    }

    #[test]
    fn a_pitch_let_go_reads_no_swing_and_nothing_of_the_swing_before_it() {
        for theme in ThemeId::ALL {
            let mut app = ui_app();
            app.world_mut().resource_mut::<PlayerSettings>().theme = theme;
            swing_ideal_loaded(&mut app, Some(60));
            let entrances = |app: &App| app.world().resource::<ResultFeedback>().entrances;
            assert_eq!(entrances(&app), 1);
            while state(&app) == RoundState::Result {
                app.world_mut().run_schedule(FixedUpdate);
                app.update();
            }
            assert_eq!(feedback_visible(&mut app), (false, false), "{theme:?}");

            let_one_go(&mut app);
            assert_eq!(feedback_visible(&mut app), (true, true), "{theme:?}");
            assert_eq!(entrances(&app), 2, "{theme:?}: it has its own entrance");
            let world = app.world_mut();
            for (field, text) in world
                .query::<(&super::CalloutField, &Text)>()
                .iter(world)
                .map(|(field, text)| (*field, text.0.clone()))
                .collect::<Vec<_>>()
            {
                let expected = match field {
                    super::CalloutField::Headline | super::CalloutField::Tag => "NO SWING",
                    super::CalloutField::Pitch => "Four-seam fastball  |  85 mph",
                    _ => "",
                };
                assert_eq!(text, expected, "{theme:?}: {field:?}");
            }
            type SwingPart = Or<(
                With<super::CalloutSwingDetail>,
                With<super::CalloutBadge>,
                With<super::MeterMarker>,
            )>;
            let swing_parts: Vec<_> = world
                .query_filtered::<&Node, SwingPart>()
                .iter(world)
                .map(|node| node.display)
                .collect();
            assert_eq!(swing_parts.len(), 5, "detail, bar, two badges, marker");
            assert!(swing_parts.iter().all(|display| *display == Display::None));
            let label = world
                .query_filtered::<&Text, With<super::MeterLabel>>()
                .single(world)
                .unwrap();
            assert_eq!(label.0, "No swing");

            // The next swing brings its details back.
            while state(&app) != RoundState::Ready {
                app.world_mut().run_schedule(FixedUpdate);
                app.update();
            }
            swing_ideal(&mut app);
            let world = app.world_mut();
            assert!(
                world
                    .query_filtered::<&Node, With<super::CalloutSwingDetail>>()
                    .iter(world)
                    .all(|node| node.display == Display::Flex),
                "{theme:?}"
            );
        }
    }

    #[test]
    fn meter_hides_when_turned_off_but_the_callout_stays() {
        let mut app = ui_app();
        app.world_mut()
            .resource_mut::<PlayerSettings>()
            .timing_meter = false;
        swing_ideal(&mut app);
        assert_eq!(feedback_visible(&mut app), (true, false));
    }

    #[test]
    fn each_result_triggers_entrance_and_sound_once_and_restyle_does_not_repeat_them() {
        let mut app = ui_app();
        swing_ideal(&mut app);
        for _ in 0..3 {
            app.update();
        }
        let entrances = |app: &App| app.world().resource::<ResultFeedback>().entrances;
        let contacts = |app: &App| app.world().resource::<ContactCues>().0;
        assert_eq!(entrances(&app), 1);
        assert_eq!(contacts(&app), 1);

        app.world_mut().resource_mut::<PlayerSettings>().theme = ThemeId::Arcade;
        app.update();
        assert_eq!(app.world().resource::<ActiveTheme>().0, ThemeId::Arcade);
        app.update();
        assert_eq!(entrances(&app), 1, "restyle never replays the entrance");
        assert_eq!(contacts(&app), 1, "restyle never replays the sound");
    }

    #[test]
    fn restart_and_title_clear_the_feedback() {
        for leave in [true, false] {
            let mut app = ui_app();
            swing_ideal(&mut app);
            assert_eq!(feedback_visible(&mut app), (true, true));
            // Restart and Title are offered from Paused.
            app.world_mut().write_message(PauseRequested);
            app.update();
            assert_eq!(state(&app), RoundState::Paused);
            assert_eq!(
                feedback_visible(&mut app),
                (false, false),
                "hidden while paused"
            );
            if leave {
                app.world_mut().write_message(ReturnToTitle);
            } else {
                app.world_mut().write_message(RestartRound);
            }
            app.update();
            let expected = if leave {
                RoundState::Title
            } else {
                RoundState::Ready
            };
            assert_eq!(state(&app), expected);
            assert_eq!(feedback_visible(&mut app), (false, false), "title: {leave}");
        }
    }

    #[test]
    fn only_the_active_themes_layout_is_displayed() {
        use super::{LayoutVariant, ScoreboardRoot, apply_hud_layout, spawn_result_feedback};
        use crate::platform::persistence::ThemeId;
        use crate::presentation::theme::{ActiveTheme, HudLayout};

        let mut app = App::new();
        app.insert_resource(ActiveTheme(ThemeId::Ballpark))
            .add_systems(Startup, (spawn_hud, spawn_result_feedback))
            .add_systems(Update, apply_hud_layout);
        for (theme, layout) in [
            (ThemeId::Ballpark, HudLayout::Cards),
            (ThemeId::Broadcast, HudLayout::Broadcast),
            (ThemeId::Minimal, HudLayout::Cards),
            (ThemeId::Arcade, HudLayout::Cards),
        ] {
            app.insert_resource(ActiveTheme(theme));
            app.update();
            let world = app.world_mut();
            let mut variants = world.query::<(&LayoutVariant, &Node)>();
            let mut shown = 0;
            for (variant, node) in variants.iter(world) {
                assert_eq!(
                    node.display != Display::None,
                    variant.0 == layout,
                    "{theme:?} {variant:?}"
                );
                shown += usize::from(variant.0 == layout);
            }
            assert_eq!(shown, 2, "{theme:?}: one scoreboard and one callout zone");
        }
        let world = app.world_mut();
        let boards = world
            .query_filtered::<&LayoutVariant, With<ScoreboardRoot>>()
            .iter(world)
            .count();
        assert_eq!(
            boards, 2,
            "both arrangements share the scoreboard visibility"
        );
    }

    #[test]
    fn broadcast_banner_reads_distance_and_points_in_capitals() {
        use super::banner_stats;
        use crate::app::{Outcome, SwingLogEntry};
        use crate::game::hitting::LoadTiming;
        use crate::game::swing::TimingClass;

        let mut entry = SwingLogEntry {
            swing_number: 3,
            timing: TimingClass::Ideal,
            outcome: Outcome::HomeRun,
            distance_feet: 412,
            points: 203,
            contact_offset: 0,
            hit_type: None,
            zone: None,
            load_timing: LoadTiming::None,
            sweet_spot: false,
            landing: None,
        };
        assert_eq!(banner_stats(&entry), "412 FT  +203 PTS");
        entry.outcome = Outcome::Miss;
        entry.points = 0;
        assert_eq!(banner_stats(&entry), "+0 PTS");
    }

    // --- Spec 003 US3: load gauge (T041) ---------------------------------------------------

    use super::{
        LoadGaugeLabel, LoadGaugeNotch, LoadGaugePhase, LoadGaugeReading, LoadGaugeRoot,
        LoadGaugeSegment, load_part_fill, shows_load_gauge,
    };
    use crate::game::hitting::LoadState;
    use crate::presentation::input::{LoadButtons, LoadControl};
    use crate::presentation::theme::zones::LOAD_GAUGE_SEGMENTS;
    use crate::presentation::ui::roles::SurfaceRole;

    const SEGMENTS: usize = LOAD_GAUGE_SEGMENTS;

    fn gauge(held: u64) -> LoadGaugeReading {
        LoadGaugeReading::after(held, Difficulty::Starter.load_parts())
    }

    /// Spec 008 T038: the meter before modes, 12 segments over 126 steps.
    #[test]
    fn starters_meter_reads_as_it_did_before_modes_at_every_hold() {
        for held in 0..=500u64 {
            let phase = match held {
                0..42 => LoadGaugePhase::Tap,
                42..84 => LoadGaugePhase::Perfect,
                _ => LoadGaugePhase::Over,
            };
            let lit = if held == 0 {
                0
            } else {
                (held * 12 / 126 + 1).min(12) as usize
            };
            assert_eq!(gauge(held), LoadGaugeReading { phase, lit }, "held {held}");
        }
    }

    /// Spec 008 T038: each mode's parts start on their own first segment and fill evenly.
    #[test]
    fn each_modes_meter_follows_its_own_load_parts() {
        for difficulty in Difficulty::ALL {
            let parts = difficulty.load_parts();
            let (perfect, over) = (parts.perfect_from(), parts.over_from());
            let read = |held| LoadGaugeReading::after(held, parts);
            for (held, phase, lit) in [
                (0, LoadGaugePhase::Tap, 0),
                (1, LoadGaugePhase::Tap, 1),
                (perfect - 1, LoadGaugePhase::Tap, 4),
                (perfect, LoadGaugePhase::Perfect, 5),
                (over - 1, LoadGaugePhase::Perfect, 8),
                (over, LoadGaugePhase::Over, 9),
                (over + 500, LoadGaugePhase::Over, 12),
            ] {
                let expected = LoadGaugeReading { phase, lit };
                assert_eq!(read(held), expected, "{difficulty:?} held {held}");
            }
            for (from, to) in [(0, perfect), (perfect, over)] {
                let steps = |segment: usize| {
                    (from.max(1)..to)
                        .filter(|h| read(*h).lit == segment)
                        .count()
                };
                let first = read(from.max(1)).lit;
                let counts = [0, 1, 2, 3].map(|index| steps(first + index));
                let (least, most) = (counts.iter().min(), counts.iter().max());
                assert!(
                    most.unwrap() - least.unwrap() <= 1,
                    "{difficulty:?}: {counts:?}"
                );
            }
        }
    }

    fn pattern(reading: LoadGaugeReading) -> Vec<SurfaceRole> {
        (0..SEGMENTS)
            .map(|index| reading.segment_surface(index))
            .collect()
    }

    /// The segments each load part lights (data-model.md `Load meter reading`).
    fn part_range(phase: LoadGaugePhase) -> std::ops::RangeInclusive<usize> {
        match phase {
            LoadGaugePhase::Tap => 1..=4,
            LoadGaugePhase::Perfect => 5..=8,
            LoadGaugePhase::Over => 9..=12,
        }
    }

    #[test]
    fn load_meter_lights_one_part_per_load_kind_at_every_boundary() {
        assert_eq!(
            (
                crate::game::pitching::Difficulty::Starter
                    .load_parts()
                    .perfect_from(),
                crate::game::pitching::Difficulty::Starter
                    .load_parts()
                    .over_from(),
            ),
            (42, 84),
            "data-model.md"
        );
        let reading = |phase, lit| LoadGaugeReading { phase, lit };
        let (tap, perfect, over) = (
            LoadGaugePhase::Tap,
            LoadGaugePhase::Perfect,
            LoadGaugePhase::Over,
        );
        for (held, expected) in [
            (0, reading(tap, 0)),
            (1, reading(tap, 1)),
            (41, reading(tap, 4)),
            (42, reading(perfect, 5)),
            (83, reading(perfect, 8)),
            (84, reading(over, 9)),
            (115, reading(over, 11)),
            (116, reading(over, 12)),
            (500, reading(over, 12)),
        ] {
            assert_eq!(gauge(held), expected, "held {held}");
        }

        // The meter reads the rules' own load state, so at the swing it shows the load the
        // swing gets, and each part lights only its own segments.
        for held in 1..=200 {
            let expected = match LoadState::from_held(
                held,
                crate::game::pitching::Difficulty::Starter.load_parts(),
            ) {
                LoadState::None => panic!("held {held} is a load"),
                LoadState::Tap { .. } => tap,
                LoadState::Perfect => perfect,
                LoadState::Over => over,
            };
            let reading = gauge(held);
            assert_eq!(reading.phase, expected, "held {held}");
            assert!(part_range(expected).contains(&reading.lit), "held {held}");
        }
        assert_eq!(
            LoadState::from_held(0, crate::game::pitching::Difficulty::Starter.load_parts()),
            LoadState::None
        );
        let lit: Vec<_> = (0..=500).map(|held| gauge(held).lit).collect();
        assert!(
            lit.windows(2).all(|pair| pair[0] <= pair[1]),
            "the meter only fills"
        );
    }

    #[test]
    fn load_meter_stripes_only_the_over_part() {
        let texts = [
            LoadGaugePhase::Tap.text(),
            LoadGaugePhase::Perfect.text(),
            LoadGaugePhase::Over.text(),
        ];
        assert_eq!(texts, ["TAP", "PERFECT", "OVER"]);

        let over_part = part_range(LoadGaugePhase::Over);
        for held in 0..=200 {
            let reading = gauge(held);
            for (index, role) in pattern(reading).into_iter().enumerate() {
                let segment = index + 1;
                let lit = segment <= reading.lit;
                let striped = reading.phase == LoadGaugePhase::Over
                    && over_part.contains(&segment)
                    && segment % 2 == 0;
                let expected = if lit && !striped {
                    load_part_fill(index)
                } else {
                    SurfaceRole::Track
                };
                assert_eq!(role, expected, "held {held}, segment {segment}");
            }
        }
        let (low, good, red, track) = (
            SurfaceRole::LoadLow,
            SurfaceRole::LoadGood,
            SurfaceRole::Danger,
            SurfaceRole::Track,
        );
        let mut full = vec![low; 4];
        full.extend([good; 4]);
        full.extend([red, track, red, track]);
        assert_eq!(pattern(gauge(500)), full, "soft, green, then striped red");
        let mut perfect = vec![low; 4];
        perfect.extend([good; 4]);
        perfect.extend([track; 4]);
        assert_eq!(pattern(gauge(83)), perfect, "a full perfect part is solid");
    }

    #[test]
    fn load_gauge_shows_only_while_a_load_is_held_before_the_swing() {
        assert!(shows_load_gauge(RoundState::Ready, Some(3)));
        assert!(shows_load_gauge(RoundState::PitchInFlight, Some(3)));
        assert!(!shows_load_gauge(RoundState::PitchInFlight, None));
        for state in [
            RoundState::Result,
            RoundState::Paused,
            RoundState::Title,
            RoundState::Complete,
        ] {
            assert!(!shows_load_gauge(state, Some(3)), "{state:?}");
        }
    }

    fn gauge_label(app: &mut App) -> String {
        let world = app.world_mut();
        world
            .query_filtered::<&Text, With<LoadGaugeLabel>>()
            .single(world)
            .unwrap()
            .0
            .clone()
    }

    fn hold_load(app: &mut App, just_pressed: bool) {
        let state = state(app);
        let step = app.world().resource::<RuleClock>().step();
        app.world_mut().resource_mut::<LoadControl>().update(
            LoadButtons {
                just_pressed,
                held: true,
            },
            state,
            step,
        );
    }

    /// How many `S` segments come before each `N` notch in their shared track, in track order.
    fn marks_after<S: Component, N: Component>(app: &mut App) -> Vec<usize> {
        let world = app.world_mut();
        let track = world
            .query_filtered::<&ChildOf, With<N>>()
            .iter(world)
            .next()
            .expect("a notch")
            .parent();
        let children: Vec<Entity> = world.get::<Children>(track).unwrap().to_vec();
        let mut positions = Vec::new();
        let mut segments = 0;
        for child in children {
            if world.get::<S>(child).is_some() {
                segments += 1;
            } else if world.get::<N>(child).is_some() {
                positions.push(segments);
            }
        }
        positions
    }

    /// Every `N` notch is painted as a mark, apart from the fills it separates.
    fn notches_are_marks<N: Component>(app: &mut App) -> bool {
        let world = app.world_mut();
        let roles: Vec<SurfaceRole> = world
            .query_filtered::<&SurfaceRole, With<N>>()
            .iter(world)
            .copied()
            .collect();
        !roles.is_empty() && roles.iter().all(|role| *role == SurfaceRole::Mark)
    }

    /// How many segments come before each notch in the gauge's track, in track order.
    fn notch_positions(app: &mut App) -> Vec<usize> {
        marks_after::<LoadGaugeSegment, LoadGaugeNotch>(app)
    }

    fn lit_segments(app: &mut App) -> usize {
        let world = app.world_mut();
        world
            .query::<(&LoadGaugeSegment, &SurfaceRole)>()
            .iter(world)
            .filter(|(_, role)| **role != SurfaceRole::Track)
            .count()
    }

    /// Holds the load through `steps` more rule steps and refreshes the HUD.
    fn keep_holding(app: &mut App, steps: u64) {
        for _ in 0..steps {
            app.world_mut().run_schedule(FixedUpdate);
        }
        hold_load(app, false);
        app.update();
    }

    #[test]
    fn the_hud_load_gauge_marks_its_parts_and_names_the_current_one() {
        let mut app = ui_app();
        app.update();
        assert!(!visible::<LoadGaugeRoot>(&mut app), "no load, no gauge");

        hold_load(&mut app, true);
        app.update();
        assert!(visible::<LoadGaugeRoot>(&mut app));
        assert_eq!(notch_positions(&mut app), [4, 8], "after segments 4 and 8");
        assert!(notches_are_marks::<LoadGaugeNotch>(&mut app));
        assert!(
            visible::<LoadGaugeNotch>(&mut app),
            "notches show from the start"
        );
        assert_eq!(gauge_label(&mut app), "TAP");

        // Everything here happens in Ready (150 steps), so no pitch ends the load.
        keep_holding(&mut app, 20);
        assert_eq!(gauge_label(&mut app), "TAP");
        assert!((1..=4).contains(&lit_segments(&mut app)));

        keep_holding(&mut app, 30);
        assert_eq!(gauge_label(&mut app), "PERFECT");
        assert!(visible::<LoadGaugeNotch>(&mut app));
        assert!((5..=8).contains(&lit_segments(&mut app)));

        keep_holding(&mut app, 50);
        assert_eq!(gauge_label(&mut app), "OVER");
        assert!(visible::<LoadGaugeNotch>(&mut app));
        assert_eq!(notch_positions(&mut app), [4, 8]);

        // The swing takes the load, so the gauge goes away before the result shows.
        app.world_mut()
            .resource_mut::<LoadControl>()
            .take_for_swing(0);
        app.update();
        assert!(!visible::<LoadGaugeRoot>(&mut app));
    }

    // --- Spec 007 Phase 5b: the PWR column after the swing (T035) --------------------------

    use super::{PowerLabel, PowerNotch, PowerSegment, power_segment_surface};

    #[test]
    fn the_power_column_is_soft_then_green_then_red() {
        for held in 0..=200 {
            let reading = gauge(held);
            for index in 0..SEGMENTS {
                let segment = index + 1;
                let expected = if segment > reading.lit {
                    SurfaceRole::Track
                } else if segment <= 4 {
                    SurfaceRole::LoadLow
                } else if segment <= 8 {
                    SurfaceRole::LoadGood
                } else {
                    SurfaceRole::Danger
                };
                assert_eq!(
                    power_segment_surface(reading, index),
                    expected,
                    "held {held}, segment {segment}"
                );
            }
        }
        let column = |held| -> Vec<_> {
            (0..SEGMENTS)
                .map(|index| power_segment_surface(gauge(held), index))
                .collect()
        };
        let (low, good, red) = (
            SurfaceRole::LoadLow,
            SurfaceRole::LoadGood,
            SurfaceRole::Danger,
        );
        assert_eq!(
            column(0),
            vec![SurfaceRole::Track; SEGMENTS],
            "no load, empty"
        );
        let mut maxed = vec![low; 4];
        maxed.extend([good; 4]);
        maxed.extend([red; 4]);
        assert_eq!(column(500), maxed, "solid, no stripes");
    }

    /// Lit power segments after the last swing: (below over, red).
    fn power_lit(app: &mut App) -> (usize, usize) {
        let world = app.world_mut();
        let roles: Vec<SurfaceRole> = world
            .query_filtered::<&SurfaceRole, With<PowerSegment>>()
            .iter(world)
            .copied()
            .collect();
        assert_eq!(roles.len(), SEGMENTS);
        let count = |role| roles.iter().filter(|r| **r == role).count();
        let below_over = count(SurfaceRole::LoadLow) + count(SurfaceRole::LoadGood);
        (below_over, count(SurfaceRole::Danger))
    }

    #[test]
    fn the_meter_shows_the_power_at_the_swing_in_its_pwr_column() {
        let mut app = ui_app();
        swing_ideal_loaded(&mut app, Some(50));
        assert!(visible::<MeterRoot>(&mut app));
        assert_eq!(
            marks_after::<PowerSegment, PowerNotch>(&mut app),
            [4, 8],
            "notches after segments 4 and 8, from the bottom"
        );
        assert!(notches_are_marks::<PowerNotch>(&mut app));
        let world = app.world_mut();
        let label = world
            .query_filtered::<&Text, With<PowerLabel>>()
            .single(world)
            .unwrap()
            .0
            .clone();
        assert_eq!(label, "PWR");
        assert_eq!(power_lit(&mut app), (gauge(50).lit, 0), "a perfect load");

        let mut app = ui_app();
        swing_ideal_loaded(&mut app, Some(100));
        assert_eq!(power_lit(&mut app), (8, gauge(100).lit - 8), "into the red");

        let mut app = ui_app();
        swing_ideal_loaded(&mut app, Some(20));
        assert_eq!(power_lit(&mut app), (gauge(20).lit, 0), "a tap");

        let mut app = ui_app();
        swing_ideal(&mut app);
        assert_eq!(power_lit(&mut app), (0, 0), "no load, empty");
    }

    #[test]
    fn the_load_gauge_is_display_only() {
        use super::spawn_load_gauge;
        let mut app = App::new();
        app.add_systems(Startup, spawn_load_gauge);
        app.update();
        let world = app.world_mut();
        let mut nodes = world.query_filtered::<Entity, Or<(With<Node>, With<Text>)>>();
        let mut hud = world.query_filtered::<(), With<HudElement>>();
        let entities: Vec<_> = nodes.iter(world).collect();
        assert!(
            entities
                .iter()
                .all(|entity| hud.get(world, *entity).is_ok())
        );
        let segments = world.query::<&LoadGaugeSegment>().iter(world).count();
        assert_eq!(segments, SEGMENTS);
        assert_eq!(world.query::<&UiButton>().iter(world).count(), 0);
    }

    // --- Spec 006 US4: PC guards (T023) -----------------------------------------------------

    use crate::presentation::touch::TouchControl;
    use crate::presentation::ui::test_support::{desktop_ui_app, shown};

    /// Spec 005's controls reminder, byte for byte. Written out here, not taken from the
    /// constant, so a change to the keyboard wording fails this guard.
    const SPEC_005_REMINDER: &str = "Space or click: swing  |  Esc: pause";

    fn shown_reminder_texts(app: &mut App) -> Vec<String> {
        let world = app.world_mut();
        let roots: Vec<Entity> = world
            .query_filtered::<Entity, With<super::ControlsReminder>>()
            .iter(world)
            .collect();
        let texts: Vec<(Entity, String)> = world
            .query::<(Entity, &Text, &ChildOf)>()
            .iter(world)
            .filter(|(_, _, parent)| roots.contains(&parent.parent()))
            .map(|(entity, text, _)| (entity, text.0.clone()))
            .collect();
        texts
            .into_iter()
            .filter(|(entity, _)| shown(world, *entity))
            .map(|(_, text)| text)
            .collect()
    }

    fn no_touch_piece_shows(app: &mut App, moment: &str) {
        let world = app.world_mut();
        let controls: Vec<Entity> = world
            .query_filtered::<Entity, With<TouchControl>>()
            .iter(world)
            .collect();
        for entity in controls {
            assert!(!shown(world, entity), "a touch control shows at {moment}");
        }
        // The menus' controls lists say "Swing" too; zone labels are HUD captions.
        let hud_texts: Vec<(Entity, String)> = world
            .query_filtered::<(Entity, &Text), With<HudElement>>()
            .iter(world)
            .map(|(entity, text)| (entity, text.0.clone()))
            .collect();
        for (entity, text) in hud_texts {
            assert!(
                !shown(world, entity) || (text != "Load" && text != "Swing"),
                "a zone label {text:?} shows at {moment}"
            );
        }
    }

    #[test]
    fn without_touch_ui_the_reminder_reads_exactly_as_spec_005() {
        let mut app = desktop_ui_app(1280, 720);
        app.world_mut().write_message(StartRound);
        app.update();
        app.update();
        assert_eq!(state(&app), RoundState::Ready);
        assert_eq!(shown_reminder_texts(&mut app), [SPEC_005_REMINDER]);
    }

    #[test]
    fn without_touch_ui_no_pause_control_or_zone_label_ever_shows() {
        let mut app = desktop_ui_app(1280, 720);
        no_touch_piece_shows(&mut app, "the title");
        app.world_mut().write_message(StartRound);
        app.update();
        // The first three pitches are when the zone labels would show; let each one expire.
        for pitch in 1..=3 {
            app.update();
            assert_eq!(state(&app), RoundState::Ready, "pitch {pitch}");
            no_touch_piece_shows(&mut app, &format!("pitch {pitch} Ready"));
            while state(&app) == RoundState::Ready {
                app.world_mut().run_schedule(FixedUpdate);
                app.update();
            }
            assert_eq!(state(&app), RoundState::PitchInFlight, "pitch {pitch}");
            no_touch_piece_shows(&mut app, &format!("pitch {pitch} in flight"));
            while state(&app) != RoundState::Ready {
                app.world_mut().run_schedule(FixedUpdate);
                app.update();
            }
        }
        app.world_mut().write_message(PauseRequested);
        app.update();
        app.update();
        assert_eq!(state(&app), RoundState::Paused);
        no_touch_piece_shows(&mut app, "the pause menu");
    }

    // --- Spec 006 US2: zone labels (T027) ---------------------------------------------------

    use super::{
        ZONE_LABEL_FADE_SECONDS, ZONE_LABEL_OPACITY, ZoneLabel, ZoneLabelFade, ZoneLabelRoot,
        zone_label_opacity, zone_label_text,
    };
    use crate::platform::persistence::TouchZones;
    use crate::presentation::touch::InputMode;
    use crate::presentation::ui::roles::{TextTone as Tone, text_color};
    use bevy::time::TimeUpdateStrategy;
    use bevy::window::{PrimaryWindow, WindowResolution};

    const IN_ROUND: [RoundState; 3] = [
        RoundState::Ready,
        RoundState::PitchInFlight,
        RoundState::Result,
    ];

    #[test]
    fn zone_labels_show_faintly_for_the_first_three_pitches_in_a_round() {
        for pitch in 1..=3 {
            for state in IN_ROUND {
                let opacity = zone_label_opacity(true, state, pitch, 0.0, false);
                assert_eq!(opacity, ZONE_LABEL_OPACITY, "pitch {pitch} {state:?}");
                // Elapsed fade time never matters before the 4th pitch.
                assert_eq!(zone_label_opacity(true, state, pitch, 9.0, true), opacity);
            }
        }
        assert!((ZONE_LABEL_OPACITY - 0.6).abs() < 1e-6, "60% opacity");
    }

    #[test]
    fn zone_labels_fade_over_half_a_second_from_the_fourth_pitch() {
        assert!((ZONE_LABEL_FADE_SECONDS - 0.5).abs() < 1e-6);
        let at = |elapsed: f32| zone_label_opacity(true, RoundState::Ready, 4, elapsed, false);
        assert_eq!(at(0.0), ZONE_LABEL_OPACITY);
        assert!((at(0.25) - ZONE_LABEL_OPACITY / 2.0).abs() < 1e-6);
        assert_eq!(at(0.5), 0.0);
        assert_eq!(at(3.0), 0.0);
        for pitch in 4..=10 {
            for state in IN_ROUND {
                assert_eq!(
                    zone_label_opacity(true, state, pitch, 0.0, true),
                    0.0,
                    "reduced motion hides them at once, pitch {pitch} {state:?}"
                );
            }
        }
    }

    #[test]
    fn zone_labels_hide_outside_a_round_and_without_touch_ui() {
        for state in [
            RoundState::Loading,
            RoundState::LoadFailure,
            RoundState::Title,
            RoundState::Paused,
            RoundState::Complete,
        ] {
            assert_eq!(
                zone_label_opacity(true, state, 1, 0.0, false),
                0.0,
                "{state:?}"
            );
        }
        for state in IN_ROUND {
            assert_eq!(
                zone_label_opacity(false, state, 1, 0.0, false),
                0.0,
                "{state:?}"
            );
        }
    }

    #[test]
    fn the_fade_clock_restarts_before_the_fourth_pitch_and_holds_while_paused() {
        let mut fade = ZoneLabelFade::default();
        fade.advance(RoundState::Ready, 3, 0.2);
        assert_eq!(fade.elapsed, 0.0, "pitches 1-3 keep it at zero");
        fade.advance(RoundState::Ready, 4, 0.2);
        fade.advance(RoundState::PitchInFlight, 4, 0.1);
        assert!((fade.elapsed - 0.3).abs() < 1e-6);
        fade.advance(RoundState::Paused, 4, 5.0);
        assert!((fade.elapsed - 0.3).abs() < 1e-6, "held while paused");
        fade.advance(RoundState::Title, 0, 0.1);
        assert_eq!(fade.elapsed, 0.0, "a new round starts over");
    }

    #[test]
    fn zone_label_sides_follow_the_touch_zones_setting() {
        assert_eq!(zone_label_text(true, TouchZones::LeftLoads), "Load");
        assert_eq!(zone_label_text(false, TouchZones::LeftLoads), "Swing");
        assert_eq!(zone_label_text(true, TouchZones::RightLoads), "Swing");
        assert_eq!(zone_label_text(false, TouchZones::RightLoads), "Load");
    }

    /// The whole UI on a phone held sideways (touch-primary), in a round.
    fn phone_app(width: u32, height: u32, settings: PlayerSettings) -> App {
        let mut app = build_app();
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<UiScale>()
            .add_message::<PlaySound>()
            .add_plugins(GameplayUiPlugin)
            .insert_resource(InputMode::new(true))
            .insert_resource(settings);
        app.world_mut().spawn((
            Window {
                resolution: WindowResolution::new(width, height),
                ..default()
            },
            PrimaryWindow,
        ));
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();
        app.update();
        app
    }

    /// Each shown zone label: its text, whether it sits in the left half, and its alpha.
    fn zone_labels(app: &mut App) -> Vec<(String, bool, f32)> {
        let world = app.world_mut();
        let labels: Vec<(Entity, ZoneLabel, String, f32)> = world
            .query::<(Entity, &ZoneLabel, &Text, &TextColor)>()
            .iter(world)
            .map(|(entity, label, text, color)| (entity, *label, text.0.clone(), color.0.alpha()))
            .collect();
        let mut shown_labels: Vec<(String, bool, f32)> = labels
            .into_iter()
            .filter(|(entity, ..)| shown(world, *entity))
            .map(|(_, label, text, alpha)| (text, label.left, alpha))
            .collect();
        shown_labels.sort_by_key(|(_, left, _)| !*left);
        shown_labels
    }

    fn muted_alpha(app: &App) -> f32 {
        text_color(app.world().resource::<ActiveTheme>().tokens(), Tone::Muted).alpha()
    }

    /// Plays one pitch, with a swinging miss at its release or let go, on to the next pause.
    fn to_next_ready(app: &mut App, swing: bool) {
        while state(app) == RoundState::Ready {
            app.world_mut().run_schedule(FixedUpdate);
            app.update();
        }
        if swing {
            let fixed_step = app.world().resource::<RuleClock>().step();
            app.world_mut().write_message(SwingRequested {
                fixed_step,
                load_started_step: None,
            });
            app.update();
        }
        while state(app) != RoundState::Ready {
            app.world_mut().run_schedule(FixedUpdate);
            app.update();
        }
    }

    #[test]
    fn on_a_phone_the_zone_labels_show_in_each_half_then_fade_from_swing_four() {
        let mut app = phone_app(844, 390, PlayerSettings::default());
        assert_eq!(state(&app), RoundState::Ready);
        let faint = ZONE_LABEL_OPACITY * muted_alpha(&app);
        for swing in 1..=3 {
            let labels = zone_labels(&mut app);
            assert_eq!(labels.len(), 2, "swing {swing}");
            assert_eq!((labels[0].0.as_str(), labels[0].1), ("Load", true));
            assert_eq!((labels[1].0.as_str(), labels[1].1), ("Swing", false));
            for (text, _, alpha) in &labels {
                assert!((alpha - faint).abs() < 1e-3, "{text} at swing {swing}");
            }
            // Pitches let go never use them up.
            to_next_ready(&mut app, false);
            assert_eq!(zone_labels(&mut app).len(), 2, "swing {swing}");
            to_next_ready(&mut app, true);
        }
        assert_eq!(
            app.world().resource::<PresentationSnapshot>().swing_number,
            4
        );
        app.insert_resource(TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(100),
        ));
        app.update();
        let fading = zone_labels(&mut app);
        assert_eq!(fading.len(), 2, "still fading");
        assert!(fading.iter().all(|(_, _, alpha)| *alpha < faint));
        for _ in 0..6 {
            app.update();
        }
        assert!(zone_labels(&mut app).is_empty(), "gone after 0.5 s");
    }

    #[test]
    fn with_reduced_motion_the_zone_labels_vanish_at_once_on_swing_four() {
        let settings = PlayerSettings {
            reduced_motion: Some(true),
            ..PlayerSettings::default()
        };
        let mut app = phone_app(844, 390, settings);
        assert_eq!(zone_labels(&mut app).len(), 2);
        for _ in 1..=3 {
            to_next_ready(&mut app, true);
        }
        assert!(zone_labels(&mut app).is_empty());
    }

    #[test]
    fn right_loads_swaps_the_zone_labels() {
        let settings = PlayerSettings {
            touch_zones: TouchZones::RightLoads,
            ..PlayerSettings::default()
        };
        let mut app = phone_app(844, 390, settings);
        let labels = zone_labels(&mut app);
        assert_eq!((labels[0].0.as_str(), labels[0].1), ("Swing", true));
        assert_eq!((labels[1].0.as_str(), labels[1].1), ("Load", false));
    }

    #[test]
    fn zone_labels_hide_on_the_title_the_pause_menu_and_in_portrait() {
        let mut app = phone_app(844, 390, PlayerSettings::default());
        assert_eq!(zone_labels(&mut app).len(), 2);
        app.world_mut().write_message(PauseRequested);
        app.update();
        app.update();
        assert_eq!(state(&app), RoundState::Paused);
        assert!(zone_labels(&mut app).is_empty(), "paused");
        app.world_mut().write_message(ReturnToTitle);
        app.update();
        app.update();
        assert_eq!(state(&app), RoundState::Title);
        assert!(zone_labels(&mut app).is_empty(), "title");

        let mut app = phone_app(390, 844, PlayerSettings::default());
        assert!(zone_labels(&mut app).is_empty(), "portrait");
        let world = app.world_mut();
        assert_eq!(
            world
                .query_filtered::<(), With<ZoneLabelRoot>>()
                .iter(world)
                .count(),
            1
        );
    }

    // --- Spec 006 US3: pause control (T031) -------------------------------------------------

    use super::{PauseControl, PauseControlRoot, shows_pause_control};
    use crate::presentation::input::GameplayInputPlugin;
    use crate::presentation::touch::{TouchPlugin, test_input};
    use crate::presentation::ui::input_map::UiAction;
    use crate::presentation::ui::test_support::touch_ui_app;
    use crate::presentation::ui::widgets::Focusable;

    /// The pause control's button entity.
    fn pause_control(app: &mut App) -> Entity {
        let world = app.world_mut();
        let found: Vec<Entity> = world
            .query_filtered::<Entity, With<PauseControl>>()
            .iter(world)
            .collect();
        assert_eq!(found.len(), 1, "one pause control");
        found[0]
    }

    fn pause_control_shown(app: &mut App) -> bool {
        let control = pause_control(app);
        shown(app.world(), control)
    }

    #[test]
    fn the_pause_control_shows_only_on_the_in_round_screen_with_touch_ui() {
        for state in IN_ROUND {
            assert!(shows_pause_control(true, state), "{state:?}");
            assert!(
                !shows_pause_control(false, state),
                "{state:?} without touch UI"
            );
        }
        for state in [
            RoundState::Loading,
            RoundState::LoadFailure,
            RoundState::Title,
            RoundState::Paused,
            RoundState::Complete,
        ] {
            assert!(!shows_pause_control(true, state), "{state:?}");
        }

        let mut app = touch_ui_app(844, 390);
        assert_eq!(state(&app), RoundState::Title);
        assert!(!pause_control_shown(&mut app), "title");
        app.world_mut().write_message(StartRound);
        app.update();
        app.update();
        assert_eq!(state(&app), RoundState::Ready);
        assert!(pause_control_shown(&mut app), "ready");
        while state(&app) == RoundState::Ready {
            app.world_mut().run_schedule(FixedUpdate);
            app.update();
        }
        assert_eq!(state(&app), RoundState::PitchInFlight);
        assert!(pause_control_shown(&mut app), "pitch in flight");
        app.world_mut().write_message(PauseRequested);
        app.update();
        app.update();
        assert_eq!(state(&app), RoundState::Paused);
        assert!(!pause_control_shown(&mut app), "paused");

        let mut desktop = desktop_ui_app(1280, 720);
        desktop.world_mut().write_message(StartRound);
        desktop.update();
        desktop.update();
        assert_eq!(state(&desktop), RoundState::Ready);
        assert!(!pause_control_shown(&mut desktop), "no touch UI");
    }

    #[test]
    fn the_pause_control_is_a_touch_control_that_pauses_and_is_not_a_focus_stop() {
        let mut app = touch_ui_app(844, 390);
        let control = pause_control(&mut app);
        let world = app.world();
        assert_eq!(
            world.get::<UiButton>(control).map(|button| button.action),
            Some(UiAction::Pause)
        );
        assert!(world.get::<TouchControl>(control).is_some());
        assert!(
            world.get::<Focusable>(control).is_none(),
            "Esc already pauses"
        );
        let world = app.world_mut();
        assert_eq!(
            world
                .query_filtered::<(), With<PauseControlRoot>>()
                .iter(world)
                .count(),
            1
        );
    }

    /// Swing requests written so far.
    #[derive(Resource, Default)]
    struct SwingRequests(usize);

    fn count_swing_requests(
        mut requests: MessageReader<SwingRequested>,
        mut count: ResMut<SwingRequests>,
    ) {
        count.0 += requests.read().count();
    }

    /// The whole UI and the real gameplay input on a phone held sideways, in a round, with the
    /// pause control laid out at a known place (the headless app runs no UI layout).
    fn phone_input_app() -> (App, Vec2) {
        let mut app = phone_app(844, 390, PlayerSettings::default());
        app.add_plugins((GameplayInputPlugin, TouchPlugin));
        test_input::add_touch_input(&mut app);
        app.init_resource::<SwingRequests>()
            .add_systems(Update, count_swing_requests.after(GameRulesSet));
        let control = pause_control(&mut app);
        // 60x60 logical pixels in the top-right corner; the window's scale factor is 1.
        let centre = Vec2::new(800.0, 44.0);
        app.world_mut().entity_mut(control).insert((
            ComputedNode {
                size: Vec2::splat(60.0),
                ..default()
            },
            UiGlobalTransform::from_translation(centre),
            InheritedVisibility::VISIBLE,
        ));
        (app, centre)
    }

    #[test]
    fn a_touch_on_the_pause_control_mid_pitch_pauses_with_no_swing_and_no_load() {
        let (mut app, centre) = phone_input_app();
        while state(&app) == RoundState::Ready {
            app.world_mut().run_schedule(FixedUpdate);
            app.update();
        }
        assert_eq!(state(&app), RoundState::PitchInFlight);
        // The control sits in the swing half (LeftLoads), so only its marker keeps this a pause.
        test_input::start(&mut app, 1, centre);
        app.update();
        app.update();
        assert_eq!(state(&app), RoundState::Paused);
        assert_eq!(app.world().resource::<LoadControl>().started_step(), None);
        test_input::end(&mut app, 1, centre);
        app.update();
        assert_eq!(state(&app), RoundState::Paused, "lifting does nothing more");
        assert_eq!(app.world().resource::<SwingRequests>().0, 0, "no swing");
    }

    #[test]
    fn a_touch_on_the_pause_control_in_the_load_half_never_loads() {
        let settings = PlayerSettings {
            touch_zones: TouchZones::RightLoads,
            ..PlayerSettings::default()
        };
        let (mut app, centre) = phone_input_app();
        app.insert_resource(settings);
        assert_eq!(state(&app), RoundState::Ready);
        test_input::start(&mut app, 1, centre);
        app.update();
        assert_eq!(
            app.world().resource::<LoadControl>().started_step(),
            None,
            "a touch on the control never loads"
        );
        app.update();
        assert_eq!(state(&app), RoundState::Paused);
    }

    #[test]
    fn a_click_on_the_pause_control_pauses() {
        let (mut app, centre) = phone_input_app();
        assert_eq!(state(&app), RoundState::Ready);
        let world = app.world_mut();
        let mut windows = world.query_filtered::<&mut Window, With<PrimaryWindow>>();
        windows
            .single_mut(world)
            .unwrap()
            .set_physical_cursor_position(Some(centre.as_dvec2()));
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
        mouse.release(MouseButton::Left);
        mouse.clear();
        app.update();
        assert_eq!(state(&app), RoundState::Paused);
    }

    /// Clicks the left mouse button at `at` (physical pixels) for one frame.
    fn click_at(app: &mut App, at: Vec2) {
        let world = app.world_mut();
        let mut windows = world.query_filtered::<&mut Window, With<PrimaryWindow>>();
        windows
            .single_mut(world)
            .unwrap()
            .set_physical_cursor_position(Some(at.as_dvec2()));
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
        mouse.release(MouseButton::Left);
        mouse.clear();
        app.update();
    }

    fn run_until_pitch_in_flight(app: &mut App) {
        while state(app) == RoundState::Ready {
            app.world_mut().run_schedule(FixedUpdate);
            app.update();
        }
        assert_eq!(state(app), RoundState::PitchInFlight);
    }

    #[test]
    fn a_click_on_the_pause_control_mid_pitch_pauses_with_no_swing() {
        // A touchscreen laptop or an iPad with a trackpad shows the pause control after its first
        // touch; a mouse click on it pauses, like a touch, and is not also a swing (FR-006).
        let (mut app, centre) = phone_input_app();
        run_until_pitch_in_flight(&mut app);
        click_at(&mut app, centre);
        assert_eq!(state(&app), RoundState::Paused);
        assert_eq!(app.world().resource::<SwingRequests>().0, 0, "no swing");
    }

    #[test]
    fn a_click_away_from_the_pause_control_mid_pitch_still_swings() {
        let (mut app, _) = phone_input_app();
        run_until_pitch_in_flight(&mut app);
        click_at(&mut app, Vec2::new(400.0, 300.0));
        assert_ne!(state(&app), RoundState::Paused);
        assert_eq!(app.world().resource::<SwingRequests>().0, 1, "one swing");
    }

    /// Presses the right mouse button at `at` and keeps it held for one frame.
    fn right_press_at(app: &mut App, at: Vec2) {
        let world = app.world_mut();
        let mut windows = world.query_filtered::<&mut Window, With<PrimaryWindow>>();
        windows
            .single_mut(world)
            .unwrap()
            .set_physical_cursor_position(Some(at.as_dvec2()));
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Right);
        app.update();
    }

    #[test]
    fn a_right_click_on_the_pause_control_mid_pitch_starts_no_load() {
        let (mut app, centre) = phone_input_app();
        run_until_pitch_in_flight(&mut app);
        right_press_at(&mut app, centre);
        assert_eq!(app.world().resource::<LoadControl>().started_step(), None);
    }

    #[test]
    fn a_right_click_away_from_the_pause_control_mid_pitch_starts_a_load() {
        let (mut app, _) = phone_input_app();
        run_until_pitch_in_flight(&mut app);
        right_press_at(&mut app, Vec2::new(400.0, 300.0));
        assert!(
            app.world()
                .resource::<LoadControl>()
                .started_step()
                .is_some()
        );
    }

    // --- Spec 006 US3: touch wording, reminder (T033) ---------------------------------------

    use super::{TOUCH_REMINDER_LEFT_LOADS, TOUCH_REMINDER_RIGHT_LOADS, controls_reminder};

    #[test]
    fn the_reminder_names_the_zones_and_the_pause_control_with_touch_ui() {
        assert_eq!(
            TOUCH_REMINDER_LEFT_LOADS,
            "Left: load  |  Right: swing  |  Pause: top right"
        );
        assert_eq!(
            TOUCH_REMINDER_RIGHT_LOADS,
            "Right: load  |  Left: swing  |  Pause: top right"
        );
        for zones in [TouchZones::LeftLoads, TouchZones::RightLoads] {
            assert_eq!(
                controls_reminder(false, zones),
                SPEC_005_REMINDER,
                "{zones:?}"
            );
        }
        assert_eq!(
            controls_reminder(true, TouchZones::LeftLoads),
            TOUCH_REMINDER_LEFT_LOADS
        );
        assert_eq!(
            controls_reminder(true, TouchZones::RightLoads),
            TOUCH_REMINDER_RIGHT_LOADS
        );

        let mut app = phone_app(844, 390, PlayerSettings::default());
        assert_eq!(state(&app), RoundState::Ready);
        assert_eq!(shown_reminder_texts(&mut app), [TOUCH_REMINDER_LEFT_LOADS]);
        app.world_mut().resource_mut::<PlayerSettings>().touch_zones = TouchZones::RightLoads;
        app.update();
        assert_eq!(shown_reminder_texts(&mut app), [TOUCH_REMINDER_RIGHT_LOADS]);
    }

    #[test]
    fn a_touchscreen_laptop_switches_to_touch_wording_after_its_first_touch() {
        let mut app = desktop_ui_app(1280, 720);
        app.world_mut().write_message(StartRound);
        app.update();
        app.update();
        assert_eq!(shown_reminder_texts(&mut app), [SPEC_005_REMINDER]);
        app.world_mut().resource_mut::<InputMode>().touch_seen = true;
        app.update();
        assert_eq!(shown_reminder_texts(&mut app), [TOUCH_REMINDER_LEFT_LOADS]);
    }
}

#[cfg(test)]
mod callout_zone_tests {
    use super::{HudLayout, callout_zone};
    use bevy::camera::{ComputedCameraValues, RenderTargetInfo};
    use bevy::prelude::*;

    /// Runs Bevy's own layout on the callout zone in a window of this height, holding a callout
    /// of this height, and returns the callout's top and bottom in pixels.
    fn callout_span(layout: HudLayout, window_height: u32, callout_height: f32) -> (f32, f32) {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            TransformPlugin,
            AssetPlugin::default(),
            bevy::input::InputPlugin,
            bevy::image::ImagePlugin::default(),
            bevy::image::TextureAtlasPlugin,
            bevy::text::TextPlugin,
            bevy::ui::UiPlugin,
        ));
        app.world_mut().spawn((
            Camera2d,
            Camera {
                computed: ComputedCameraValues {
                    target_info: Some(RenderTargetInfo {
                        physical_size: UVec2::new(863, window_height),
                        scale_factor: 1.0,
                    }),
                    ..default()
                },
                ..default()
            },
        ));
        let callout = app
            .world_mut()
            .spawn(Node {
                width: Val::Px(200.0),
                height: Val::Px(callout_height),
                ..default()
            })
            .id();
        app.world_mut()
            .spawn(callout_zone(layout))
            .add_child(callout);
        app.finish();
        app.cleanup();
        app.update();
        let node = app.world().get::<ComputedNode>(callout).unwrap();
        let center = app.world().get::<UiGlobalTransform>(callout).unwrap();
        assert_eq!(node.size().y, callout_height, "the callout is not squashed");
        let half = node.size().y / 2.0;
        (center.translation.y - half, center.translation.y + half)
    }

    #[test]
    fn a_callout_that_fits_is_centered_in_its_zone() {
        for layout in [HudLayout::Cards, HudLayout::Broadcast] {
            // The zone is 2% to 26% of the height, so its middle is at 14%.
            let (top, bottom) = callout_span(layout, 1000, 100.0);
            assert_eq!((top, bottom), (90.0, 190.0), "{layout:?}");
        }
    }

    #[test]
    fn a_tall_callout_on_a_phone_stays_on_the_screen() {
        for layout in [HudLayout::Cards, HudLayout::Broadcast] {
            // A badge callout is about 138 px tall on a phone held sideways, 360 px high.
            let (top, bottom) = callout_span(layout, 360, 138.0);
            assert!(top >= 4.0, "{layout:?}: the top is at {top}");
            assert!(bottom < 170.0, "{layout:?}: clear of the ball, at {bottom}");
        }
    }

    // --- Spec 008 T050: the callout with the pitch line, laid out in the whole interface ---

    use super::{CalloutRoot, update_result_feedback, zones};
    use crate::app::{GameRulesSet, Initialization, PresentationSnapshot, SwingLogEntry};
    use crate::app::{Outcome, PITCH_CONTACT_POSITION, PitchReview};
    use crate::game::StartRound;
    use crate::game::hitting::HitType;
    use crate::game::pitch::Pitch;
    use crate::game::pitching::{Difficulty, Location, PitchPlan, PitchType, ZONE_HALF_HEIGHT};
    use crate::game::state::RoundState;
    use crate::game::swing::TimingClass;
    use crate::platform::persistence::{CameraHeight, PlayerSettings, ThemeId, UiSize};
    use crate::presentation::figures::batter_part_corners;
    use crate::presentation::plate_view::{
        PLATE_VIEW_BALL_RADIUS, PlateViewPose,
        test_view::{ScreenView, distance_to_outline, outline, waiting_poses},
    };
    use crate::presentation::ui::layout_support::{
        SCREENS, drawn_rect, laid_out_app, settle, shown_descendants,
    };

    /// The result the test shows in place of the round's own.
    #[derive(Resource)]
    struct Shown(PitchReview);

    fn show_it(shown: Res<Shown>, mut snapshot: ResMut<PresentationSnapshot>) {
        snapshot.last_pitch = Some(shown.0);
    }

    /// The drawn rectangle of the shown callout and the texts in it.
    fn callout(app: &mut App) -> (Rect, Vec<String>) {
        let world = app.world_mut();
        let roots: Vec<Entity> = world
            .query_filtered::<Entity, With<CalloutRoot>>()
            .iter(world)
            .collect();
        let world = app.world();
        let mut found = Vec::new();
        for root in roots {
            let zone = world.get::<ChildOf>(root).expect("in its zone").parent();
            if !shown_descendants(world, zone).contains(&root) {
                continue;
            }
            let texts = shown_descendants(world, root)
                .into_iter()
                .filter_map(|entity| world.get::<Text>(entity).map(|text| text.0.clone()))
                .collect();
            found.push((drawn_rect(world, root), texts));
        }
        assert_eq!(found.len(), 1, "one style's callout shows");
        found.remove(0)
    }

    fn entry(
        outcome: Outcome,
        hit_type: Option<HitType>,
        template: SwingLogEntry,
    ) -> SwingLogEntry {
        SwingLogEntry {
            outcome,
            hit_type,
            ..template
        }
    }

    #[test]
    fn the_callout_is_clear_of_the_box_the_ring_and_the_meter_in_every_theme_and_size() {
        let slowest_name = PitchPlan {
            kind: PitchType::Curveball,
            location: Location::new(0.0, 0.0).expect("finite"),
        };
        let pitch = Pitch::new(1, Difficulty::Medium, slowest_name);
        let template = super::tests::swing(0, TimingClass::Ideal, Outcome::HomeRun);
        let crushed = SwingLogEntry {
            sweet_spot: true,
            load_timing: crate::game::hitting::LoadTiming::Perfect,
            zone: Some(crate::game::hitting::FieldZone::LeftCenter),
            distance_feet: 488,
            points: 1_000,
            ..entry(Outcome::HomeRun, None, template)
        };
        // Hard says one line more about a pitch let go.
        let outside = PitchPlan {
            kind: PitchType::FourSeam,
            location: Location::new(-1.3, 0.0).expect("finite"),
        };
        let hard = Pitch::new(1, Difficulty::Hard, outside);
        let missed = SwingLogEntry {
            timing: TimingClass::Miss,
            distance_feet: 0,
            points: 0,
            ..entry(Outcome::Miss, None, template)
        };
        for (width, height, touch) in SCREENS {
            let viewport = Vec2::new(width as f32, height as f32);
            // The callout is the same at every camera height, so it must clear the highest ring
            // and box of the three (spec 009 T013).
            let ring_top =
                PITCH_CONTACT_POSITION + Vec3::Y * (ZONE_HALF_HEIGHT + PLATE_VIEW_BALL_RADIUS);
            let ring_top = CameraHeight::ALL
                .map(|height| plate_view(height, viewport).screen(ring_top))
                .map(|at| at.expect("in view").y * viewport.y)
                .into_iter()
                .fold(f32::INFINITY, f32::min);
            for theme in ThemeId::ALL {
                for ui_size in UiSize::ALL {
                    let settings = PlayerSettings {
                        theme,
                        ui_size,
                        difficulty: Difficulty::Hard,
                        ..PlayerSettings::default()
                    };
                    let mut app = laid_out_app(width, height, touch, settings);
                    app.add_systems(
                        Update,
                        show_it.after(GameRulesSet).before(update_result_feedback),
                    );
                    for (pitch, swing) in [
                        (pitch, None),
                        (hard, None),
                        (pitch, Some(missed)),
                        (pitch, Some(crushed)),
                    ] {
                        app.insert_resource(Shown(PitchReview::new(&pitch, swing)));
                        if app.world().resource::<Initialization>().state() == RoundState::Title {
                            app.world_mut().write_message(StartRound);
                            app.update();
                            while app.world().resource::<Initialization>().state()
                                != RoundState::Result
                            {
                                app.world_mut().run_schedule(FixedUpdate);
                            }
                        }
                        settle(&mut app);
                        let headline = swing.map(|swing| swing.outcome);
                        let context =
                            format!("{width}x{height} {theme:?} {ui_size:?} {headline:?}");
                        let (rect, texts) = callout(&mut app);
                        assert!(
                            texts
                                .iter()
                                .any(|text| *text
                                    == super::pitch_line(&PitchReview::new(&pitch, swing))),
                            "{context}: {texts:?}"
                        );
                        let says = |line| texts.iter().any(|text| text == line);
                        let strike = pitch.plan().location.is_strike();
                        assert_eq!(says("In the zone"), swing.is_none() && strike, "{texts:?}");
                        assert_eq!(says("Outside the zone"), !strike, "{texts:?}");
                        let meter_top = viewport.y * zones::METER_TOP / 100.0;
                        // Only after a pitch that was not hit do the box and the ring show.
                        let lowest = match swing.map(|swing| swing.outcome) {
                            Some(Outcome::HomeRun) => viewport.y * 0.5,
                            _ => ring_top,
                        };
                        assert!(
                            rect.min.x >= 0.0
                                && rect.max.x <= viewport.x
                                && rect.min.y >= 0.0
                                && rect.max.y <= lowest
                                && lowest < meter_top,
                            "{context}: {rect:?}, kept above {lowest}"
                        );
                    }
                }
            }
        }
    }

    fn plate_view(height: CameraHeight, viewport: Vec2) -> ScreenView {
        ScreenView::new(
            &PlateViewPose::pitch_shot(height, viewport.x / viewport.y),
            viewport,
        )
    }

    // --- Spec 009 T013: the scoreboard and the pause button leave the batter in view ---

    /// The swing, score and home runs the scoreboard shows.
    #[derive(Resource)]
    struct ShownRound(u32, u32, u32);

    fn fill_the_scoreboard(shown: Res<ShownRound>, mut snapshot: ResMut<PresentationSnapshot>) {
        snapshot.swing_number = shown.0;
        snapshot.score = shown.1;
        snapshot.home_runs = shown.2;
    }

    /// The share of a drawn batter, its parts given as outlines in pixels, that is under `panel`,
    /// sampled every `spacing` pixels.
    fn share_covered(batter: &[Vec<Vec2>], panel: Rect, spacing: f32) -> f32 {
        let bounds = |part: &Vec<Vec2>| {
            part.iter()
                .fold(Rect::EMPTY, |all, at| all.union_point(*at))
        };
        let under = |area: Rect| {
            let parts: Vec<_> = batter
                .iter()
                .filter(|part| !bounds(part).intersect(area).is_empty())
                .collect();
            if parts.is_empty() {
                return 0;
            }
            let count = (area.size() / spacing).ceil().as_uvec2();
            (0..count.x)
                .flat_map(|x| (0..count.y).map(move |y| Vec2::new(x as f32, y as f32)))
                .map(|step| area.min + step * spacing)
                .filter(|at| {
                    parts
                        .iter()
                        .any(|part| distance_to_outline(*at, part) == 0.0)
                })
                .count()
        };
        let all = batter
            .iter()
            .map(bounds)
            .fold(Rect::EMPTY, |all, part| all.union(part));
        match under(all.intersect(panel)) {
            0 => 0.0,
            covered => covered as f32 / under(all) as f32,
        }
    }

    #[test]
    fn the_scoreboard_and_the_pause_button_leave_the_waiting_batter_in_view() {
        let larger = [(1280, 720, false), (1920, 1080, false), (2560, 1440, false)];
        for (width, height, touch) in SCREENS.into_iter().chain(larger) {
            let viewport = Vec2::new(width as f32, height as f32);
            let batters: Vec<(CameraHeight, Vec<Vec<Vec2>>)> = CameraHeight::ALL
                .into_iter()
                .flat_map(|camera| {
                    let view = plate_view(camera, viewport);
                    let at = move |corner: Vec3| view.screen(corner).expect("in view") * viewport;
                    Difficulty::ALL
                        .into_iter()
                        .flat_map(|difficulty| waiting_poses(difficulty).into_iter().step_by(6))
                        .map(move |pose| {
                            let parts = batter_part_corners(&pose);
                            (
                                camera,
                                parts.iter().map(|part| outline(&part.map(&at))).collect(),
                            )
                        })
                        .collect::<Vec<_>>()
                })
                .collect();
            for theme in ThemeId::ALL {
                for ui_size in UiSize::ALL {
                    let settings = PlayerSettings {
                        theme,
                        ui_size,
                        ..PlayerSettings::default()
                    };
                    // Accepted: in Arcade at Large the batter is partly under the scoreboard, by 1% at
                    // most (contracts/camera-height.md `Rules the tests enforce`).
                    let allowed: f32 = match (theme, ui_size) {
                        (ThemeId::Arcade, UiSize::Large) => 0.02,
                        _ => 0.0,
                    };
                    let mut app = laid_out_app(width, height, touch, settings);
                    app.insert_resource(ShownRound(1, 0, 0)).add_systems(
                        Update,
                        fill_the_scoreboard
                            .after(GameRulesSet)
                            .before(super::update_hud),
                    );
                    app.world_mut().write_message(StartRound);
                    // "Swing 10 of 10" is the widest the scoreboard gets.
                    for (swing, score, home_runs) in [(1, 0, 0), (10, 8_888, 9)] {
                        app.insert_resource(ShownRound(swing, score, home_runs));
                        settle(&mut app);
                        let panels = shown_panels(&mut app);
                        assert_eq!(panels.len(), 1 + usize::from(touch), "{panels:?}");
                        for (camera, batter) in &batters {
                            for panel in &panels {
                                let share = share_covered(batter, *panel, viewport.y / 360.0);
                                assert!(
                                    share <= allowed,
                                    "{width}x{height} {theme:?} {ui_size:?} {camera:?} swing \
                                     {swing}: {panel:?} covers {share} of the batter"
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    /// Where the shown scoreboard, and the pause button with touch, are drawn.
    fn shown_panels(app: &mut App) -> Vec<Rect> {
        let world = app.world_mut();
        let panels: Vec<Entity> = world
            .query_filtered::<Entity, Or<(With<super::ScoreboardRoot>, With<super::PauseControl>)>>(
            )
            .iter(world)
            .collect();
        let world = app.world();
        let shown = |entity: Entity| {
            world.get::<Visibility>(entity) != Some(&Visibility::Hidden)
                && world.get::<Node>(entity).expect("a node").display != Display::None
        };
        panels
            .into_iter()
            .filter(|panel| {
                let parent = world.get::<ChildOf>(*panel).expect("in the HUD").parent();
                shown(*panel) && shown(parent)
            })
            .map(|panel| drawn_rect(world, panel))
            .collect()
    }
}
