use bevy::asset::{AssetMetaCheck, RecursiveDependencyLoadState};
use bevy::math::Vec3Swizzles;
use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy::time::{Fixed, TimeUpdateStrategy};

/// The pitch's geometry belongs to the rules; the presentation reads it from here.
pub use crate::game::pitch::{
    CATCHER_GLOVE_DEPTH, FIELD_UNITS_PER_FOOT, PITCH_CONTACT_POSITION, PITCH_RELEASE_POSITION,
    PITCHING_DISTANCE_FEET,
};
use crate::game::{
    CoreGamePlugin, PauseRequested, PitchResolved, RestartRound, ReturnToTitle, StartRound,
    SuspendRequested, SwingRequested,
    ball_flight::{CONTACT_ORIGIN_FEET, simulate_flight},
    hitting::{FieldZone, HitType, Launch, LoadState, LoadTiming, mix64},
    pitch::{CONTACT_WINDOW_STEPS, LET_GO_STEPS, Pitch},
    pitching::{
        Difficulty, Hand, Location, MatchUp, PitchPlan, PitchType, PitcherRead, choose, pitch_rng,
    },
    state::{Round, RoundState},
    swing::{SwingResult, TimingClass},
};
use crate::platform::persistence::{
    BallFlight, LocalBest, LocalRecord, PersistencePlugin, PlayerSettings,
};
use crate::presentation::{
    animation::{GameplayAnimationPlugin, SoundCue},
    camera::GameplayCameraPlugin,
    figures::FiguresPlugin,
    input::GameplayInputPlugin,
    pitch_view::PitchViewPlugin,
    plate_view::PLATE_VIEW_BALL_RADIUS,
    prepare::{PreparePlugin, Preparing},
    stadium::StadiumPlugin,
    theme::{FontFace, GameFonts},
    touch::TouchPlugin,
    ui::GameplayUiPlugin,
};

pub const FIXED_UPDATE_HZ: f64 = 120.0;

#[derive(Resource, Debug, PartialEq, Eq)]
pub struct Initialization {
    state: RoundState,
}

impl Default for Initialization {
    fn default() -> Self {
        Self {
            state: RoundState::Loading,
        }
    }
}

impl Initialization {
    pub fn state(&self) -> RoundState {
        self.state
    }
}

/// What a resolved pitch amounted to; derived from `SwingResult`, never stored by the rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Outcome {
    InPlay,
    HomeRun,
    Foul,
    Miss,
}

impl Outcome {
    pub fn of(result: &SwingResult) -> Self {
        if result.is_home_run() {
            Outcome::HomeRun
        } else if result.timing_class() == TimingClass::Miss {
            Outcome::Miss
        } else if result.fair() {
            Outcome::InPlay
        } else {
            // Window-start contact, or any ball that lands or leaves the field foul.
            Outcome::Foul
        }
    }
}

/// One swing of the current round, as shown in the results table and timing meter. A pitch let go
/// has no entry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwingLogEntry {
    pub swing_number: u32,
    pub timing: TimingClass,
    pub outcome: Outcome,
    pub distance_feet: u32,
    pub points: u32,
    pub contact_offset: i64,
    /// `None` for a miss.
    pub hit_type: Option<HitType>,
    /// `None` for a miss or foul.
    pub zone: Option<FieldZone>,
    pub load_timing: LoadTiming,
    pub sweet_spot: bool,
    /// First ground contact in the flight frame (feet), for the landing marker.
    pub landing: Option<Vec3>,
}

impl SwingLogEntry {
    fn new(swing_number: u32, result: &SwingResult) -> Self {
        Self {
            swing_number,
            timing: result.timing_class(),
            outcome: Outcome::of(result),
            distance_feet: result.distance().value().round() as u32,
            points: result.points(),
            contact_offset: result.contact_offset(),
            hit_type: result.hit_type(),
            zone: result.zone(),
            load_timing: result.load_timing(),
            sweet_spot: result.sweet_spot(),
            landing: result.landing(),
        }
    }
}

/// The pitch that just ended, swung at or let go. Nothing in it is published while the pitch is on
/// its way, so nothing can name it early (spec 008 FR-013).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PitchReview {
    pub kind: PitchType,
    /// The speed shown, in miles per hour.
    pub mph: u32,
    pub location: Location,
    /// The pitch itself, for the line of its path.
    pub path: Pitch,
    /// `None` for a pitch let go.
    pub swing: Option<SwingLogEntry>,
    /// The swing came after the pitch's window had closed.
    pub too_late: bool,
}

impl PitchReview {
    pub fn new(pitch: &Pitch, swing: Option<SwingLogEntry>) -> Self {
        let late_limit = *pitch.valid_window().end() as i64 - pitch.ideal_contact_step() as i64;
        Self {
            kind: pitch.plan().kind,
            mph: pitch.mph(),
            // Where it really crossed: mirrored from the plan for a left-handed pitcher (spec 011).
            location: pitch.location(),
            path: *pitch,
            swing,
            too_late: swing.is_some_and(|swing| swing.contact_offset > late_limit),
        }
    }
}

/// Rule-owned values for presentation; UI code never recalculates them.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct PresentationSnapshot {
    /// The round's mode; on the title, the one picked for the next round.
    pub difficulty: Difficulty,
    /// The round's batter and pitcher; on the title, the settings' for the next round (spec 011).
    pub match_up: MatchUp,
    /// The swing to come or just taken (1-10); 0 outside a round.
    pub swing_number: u32,
    pub swing_limit: u32,
    pub score: u32,
    pub home_runs: u32,
    pub longest_hit_feet: u32,
    /// The last pitch's swing: kept through the next pitch until it resolves, and `None` once a
    /// pitch was let go, so an older swing is never shown again.
    pub last_result: Option<SwingLogEntry>,
    /// The pitch that just resolved; cleared when the next pre-pitch pause starts.
    pub last_pitch: Option<PitchReview>,
    pub swing_log: Vec<SwingLogEntry>,
    pub is_new_local_record: bool,
    /// The best score in `difficulty`.
    pub local_best_score: Option<u32>,
}

impl Default for PresentationSnapshot {
    fn default() -> Self {
        Self {
            difficulty: Difficulty::Starter,
            match_up: MatchUp::RIGHT_AGAINST_RIGHT,
            swing_number: 0,
            swing_limit: Round::SWING_LIMIT,
            score: 0,
            home_runs: 0,
            longest_hit_feet: 0,
            last_result: None,
            last_pitch: None,
            swing_log: Vec::new(),
            is_new_local_record: false,
            local_best_score: None,
        }
    }
}

impl PresentationSnapshot {
    /// Results recorded this round; increases by one per swing, and not for a pitch let go.
    pub fn results_recorded(&self) -> usize {
        self.swing_log.len()
    }
}

/// Swing shown to the player: the one to come before a result or after a pitch `let_go`, the one
/// just taken after a swing, and whichever applied when the round was paused.
pub fn swing_number(
    state: RoundState,
    paused_from: Option<RoundState>,
    swings_taken: u32,
    let_go: bool,
) -> u32 {
    match state {
        RoundState::Ready | RoundState::PitchInFlight => swings_taken + 1,
        RoundState::Result if let_go => swings_taken + 1,
        RoundState::Result | RoundState::Complete => swings_taken,
        RoundState::Paused => match paused_from {
            Some(previous) if previous != RoundState::Paused => {
                swing_number(previous, None, swings_taken, let_go)
            }
            _ => swings_taken,
        },
        RoundState::Loading | RoundState::Title | RoundState::LoadFailure => 0,
    }
}

/// Rule-owned fixed-step clock; it only advances during active play so pause freezes rules,
/// input timestamps, and animation together.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct RuleClock {
    step: u64,
}

impl RuleClock {
    pub fn step(&self) -> u64 {
        self.step
    }
}

/// Rule-owned ball pose for presentation: pitch positions are in scene units, flight
/// offsets are in feet relative to the contact point.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub enum BallPresentation {
    #[default]
    Waiting,
    Pitch {
        position: Vec3,
        /// How far the ball has turned since the release; with the position, all that is published
        /// of a pitch while it is in flight (spec 008 research R12).
        spin: Quat,
    },
    Flight {
        offset_feet: Vec3,
        /// How far the ball has turned, carrying on from the pitch's turn at the contact.
        spin: Quat,
    },
}

/// Whether an accepted swing met the ball (data-model.md `ContactCue`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ContactKind {
    Contact,
    /// Swung outside the pitch's window, with the ball well before or after the bat.
    Miss,
    /// Swung in time at a pitch outside the strike zone, and missed it (spec 008 FR-021).
    MissedChase,
}

/// The current pitch's resolved swing, for the figures: when it was pressed, when and where
/// (scene units) the bat meets the ball, and whether it was hit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContactCue {
    /// Rule step of the press.
    pub step: u64,
    /// Rule step the bat meets the ball: the press, or for contact further out front than the
    /// batter reaches from the box, the step the pitch comes on to the bat.
    pub meet_step: u64,
    /// Where the bat meets the ball: the pitch's position at `meet_step`, held at
    /// `CONTACT_HEIGHT_MIN` or higher for a hit and no farther back than the glove for a miss.
    pub point: Vec3,
    pub kind: ContactKind,
    /// Rule steps the load was held at the press; 0 with no load, or one started after the
    /// press. It feeds the after-swing PWR column (spec 007 FR-012b) and stays out of the log.
    pub load_held: u64,
}

/// The pitch's step (after launch) at which a swing at `contact_step` meets the ball: the same
/// step, unless the ball is still further out front than the batter reaches from the box, when
/// the pitch comes on along its path to the bat (research R5).
pub fn meet_contact_step(pitch: &Pitch, contact_step: u64) -> u64 {
    use crate::presentation::figures::{BATTER_ANCHOR, batter_reach_ahead};
    // The batter's reach is in right-handed terms, so the ball is taken into them (spec 011).
    let out_of_reach = |step| {
        let ball = pitch.match_up().batter.point(pitch.position_at(step));
        ball.z > BATTER_ANCHOR.z + batter_reach_ahead(ball)
    };
    let mut step = contact_step;
    while out_of_reach(step) && step < contact_step + pitch.valid_window().end() {
        step += 1;
    }
    step
}

/// Lowest scene height a hit is met at: the lowest point in view at the deepest contact (spec 008
/// research R2). A low pitch has dropped below it by the time a late swing meets it.
pub const CONTACT_HEIGHT_MIN: f32 = 0.45;

/// Where the bat meets `pitch` for a hit `step` steps after the launch.
pub fn met_point(pitch: &Pitch, step: u64) -> Vec3 {
    let position = pitch.position_at(step);
    position.with_y(position.y.max(CONTACT_HEIGHT_MIN))
}

/// Read-only timing cues for the figures, published after the rules run each step (research
/// R10). Pausing the game freezes the rule clock, so these stay put while paused.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct FigureCues {
    /// Rule step the current pre-pitch pause began; `None` outside a round.
    pub pause_started_step: Option<u64>,
    /// `pause_started_step + READY_DWELL_STEPS`: the step the rules launch the pitch.
    pub release_step: Option<u64>,
    /// The current pitch's resolved swing; cleared at each new pre-pitch pause.
    pub contact: Option<ContactCue>,
    /// The current pitch, once its ball has crossed the plate unhit and until the next pre-pitch
    /// pause. `None` before that, so nothing can point at its target early (spec 008 FR-013).
    pub passed: Option<Pitch>,
}

/// Fewest path points a hit's start blends over: enough that the blend adds at most 0.5 scene
/// units per rule step for the largest contact offset (contracts/contact-display.md).
pub const MIN_BLEND_POINTS: usize = 22;

/// How a hit's replay is drawn so it leaves from the contact point and still comes down where it
/// scored (data-model.md `Flight display`, research R7). Only what is shown changes; the rules'
/// path is untouched.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlightDisplay {
    /// The contact point's offset from `PITCH_CONTACT_POSITION`, in flight feet.
    pub display_offset_feet: Vec3,
    /// The path index nearest the scored landing.
    pub landing_index: usize,
    /// `max(landing_index, MIN_BLEND_POINTS)`: where the blend reaches zero.
    pub blend_end: usize,
}

impl FlightDisplay {
    /// The display for a hit met at `contact_point` (scene units) that flies `path` (flight
    /// feet) and scored its landing at `landing` (flight feet).
    pub fn new(contact_point: Vec3, path: &[Vec3], landing: Option<Vec3>) -> Self {
        let last = path.len().saturating_sub(1);
        let landing_index = landing.map_or(last, |landing| {
            let mut nearest = (last, f32::INFINITY);
            for (index, point) in path.iter().enumerate() {
                let gap = point.xz().distance(landing.xz());
                if gap < nearest.1 {
                    nearest = (index, gap);
                }
            }
            nearest.0
        });
        Self {
            display_offset_feet: (contact_point - PITCH_CONTACT_POSITION) / FIELD_UNITS_PER_FOOT,
            landing_index,
            blend_end: landing_index.max(MIN_BLEND_POINTS),
        }
    }

    /// The offset added at path point `index` (flight feet): all of it at the contact, easing
    /// to none at `blend_end`.
    pub fn offset_at(&self, index: usize) -> Vec3 {
        let t = index as f32 / self.blend_end as f32;
        self.display_offset_feet * (1.0 - crate::presentation::figures::smoothstep(t))
    }

    /// The shown point at path `position` (flight feet), between the two nearest path points and
    /// holding the last one after the path ends.
    pub fn shown(&self, path: &[Vec3], position: f32) -> Vec3 {
        between_points(path.len(), position, |index| {
            path[index] + self.offset_at(index)
        })
    }
}

/// The point at `position` along `count` points, between the two nearest and holding the last one.
fn between_points(count: usize, position: f32, point: impl Fn(usize) -> Vec3) -> Vec3 {
    let last = count - 1;
    let index = position.max(0.0) as usize;
    if index >= last {
        return point(last);
    }
    point(index).lerp(point(index + 1), position.max(0.0) - index as f32)
}

/// Path points a hit's replay shows per rule step as the ball leaves the bat. It was 3.0 on
/// v0.7.0's field, half the size; at more than this a high ball outruns the camera's limits, and
/// it still leaves the bat faster on the screen than it did there (spec 014 research R4).
pub const GLIDE_START_RATE: f32 = 1.7;
/// Path points per rule step of the quickest setting, which a hit's spin is measured against.
const GLIDE_TOP_RATE: f32 = 3.0;

/// Path points per rule step the replay eases to, by the Ball flight setting (spec 010 FR-007).
const fn glide_rate(flight: BallFlight) -> f32 {
    match flight {
        BallFlight::Natural => 1.5,
        BallFlight::Quick => 1.8,
        BallFlight::Turbo => GLIDE_TOP_RATE,
    }
}

/// How quickly the replay eases from its start to its glide, in rule steps (spec 010 research R1).
const GLIDE_EASE_STEPS: f32 = 30.0;
/// The most rule steps any hit takes to reach the ground; a hit that would take longer glides
/// faster (spec 010 research R1).
const GLIDE_LONGEST_STEPS: u64 = 504;
/// How long a ball that stays in the park is waited for after it first touches the ground, in
/// rule steps (spec 010 FR-006).
const AFTER_LANDING_STEPS: u64 = 90;

/// How far a hit's replay has come, for everything that shows it: the ball, its spin, the landing
/// marker, the camera, and how long the result lasts (spec 010 data-model.md `ReplayPace`). Worked
/// out once, when the hit resolves; the rules' path is untouched.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ReplayPace {
    /// Path points per rule step the replay eases to.
    rate: f32,
    /// Rule steps after the replay's start when it counts as over.
    end_step: u64,
}

impl ReplayPace {
    /// The pace for a hit of this kind that flies `path` (flight feet), shown as `flight` asks.
    pub fn new(flight: BallFlight, kind: HitType, path: &[Vec3]) -> Self {
        let on_the_ground = path.iter().position(|point| point.y <= 0.0);
        let ground = on_the_ground.unwrap_or(path.len() - 1) as f32;
        let eased = Self::starting_steps(GLIDE_LONGEST_STEPS);
        let needed = (ground - GLIDE_START_RATE * eased) / (GLIDE_LONGEST_STEPS as f32 - eased);
        let mut pace = Self {
            rate: glide_rate(flight).max(needed),
            end_step: 0,
        };
        let rest = pace.step_of(path.len());
        // A grounder's roll decides its distance, and a home run's path ends where it comes down.
        pace.end_step = match on_the_ground {
            Some(ground) if kind != HitType::Grounder => {
                rest.min(pace.step_of(ground) + AFTER_LANDING_STEPS)
            }
            _ => rest,
        };
        pace
    }

    /// The path position shown `steps` rule steps after the replay's start: a fraction, between
    /// two path points. The points shown per step ease from `GLIDE_START_RATE` to `rate`.
    pub fn position(&self, steps: u64) -> f32 {
        self.rate * steps as f32 + (GLIDE_START_RATE - self.rate) * Self::starting_steps(steps)
    }

    /// How many of `steps` rule steps count as shown at the start's speed, the rest being at the
    /// glide's. It grows ever slower, toward `GLIDE_EASE_STEPS`.
    fn starting_steps(steps: u64) -> f32 {
        GLIDE_EASE_STEPS * (1.0 - (-(steps as f32) / GLIDE_EASE_STEPS).exp())
    }

    /// The first rule step after the replay's start that shows path point `index`.
    pub fn step_of(&self, index: usize) -> u64 {
        let mut step = 0;
        while self.position(step) < index as f32 {
            step += 1;
        }
        step
    }

    pub fn end_step(&self) -> u64 {
        self.end_step
    }
}

/// The hit replay's progress, so the landing marker shows when the replay reaches the landing
/// rather than by distance (contracts/contact-display.md). Default outside a hit's result.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct FlightReplay {
    /// The path position shown now, between two path points.
    pub position: f32,
    /// The path index nearest the scored landing, during a hit's result.
    pub landing_index: Option<usize>,
}

impl FlightReplay {
    pub fn has_landed(&self) -> bool {
        self.landing_index
            .is_some_and(|landing| self.position >= landing as f32)
    }
}

/// A hit's flight as it is shown, for the plate view's follow (spec 005 data-model.md
/// `HitFlightCue`, research R5): published when a hit resolves and removed at the next pre-pitch
/// pause, on restart, and on the title, so the camera follows what the player sees without
/// working out any rule itself. Absent for misses and no-swings.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct HitFlightCue {
    /// Scene positions of the shown ball for each path index: the points the ball is drawn at.
    pub shown: Vec<Vec3>,
    /// `FlightDisplay.landing_index`: where the landing marker appears.
    pub landing_index: usize,
    /// Rule step the replay's index 0 is shown.
    pub replay_start_step: u64,
    /// How the replay moves on from there.
    pub pace: ReplayPace,
}

impl HitFlightCue {
    /// The cue for a hit flying `path` (flight feet), shown through `display`, whose replay's
    /// index 0 is shown at `replay_start_step` and moves on at `pace`.
    pub fn new(
        display: &FlightDisplay,
        path: &[Vec3],
        replay_start_step: u64,
        pace: ReplayPace,
    ) -> Self {
        let shown = (0..path.len())
            .map(|index| {
                crate::presentation::animation::flight_scene_position(
                    display.shown(path, index as f32) - CONTACT_ORIGIN_FEET,
                )
            })
            .collect();
        Self {
            shown,
            landing_index: display.landing_index,
            replay_start_step,
            pace,
        }
    }

    /// The rule step the replay counts as over.
    pub fn replay_end_step(&self) -> u64 {
        self.replay_start_step + self.pace.end_step()
    }

    /// The path position shown at rule `step`: 0 before the replay starts.
    pub fn position_at(&self, step: u64) -> f32 {
        self.pace
            .position(step.saturating_sub(self.replay_start_step))
    }

    /// The shown point at path `position`, holding the last point after the path ends.
    pub fn shown_at(&self, position: f32) -> Vec3 {
        between_points(self.shown.len(), position, |index| self.shown[index])
    }
}

/// Where an unhit pitch is shown `elapsed` steps after the launch: along the pitch until it
/// reaches the catcher's glove, then held there (data-model.md `Unhit pitch carry-on`).
pub fn carried_pitch_position(pitch: &Pitch, elapsed: u64) -> Vec3 {
    let position = pitch.position_at(elapsed);
    if position.z > CATCHER_GLOVE_DEPTH {
        position
    } else {
        pitch.glove_point()
    }
}

/// The ball of an unhit `pitch` as shown `elapsed` steps after its release: on its path and
/// turning, then held still in the catcher's glove.
fn pitched_ball(pitch: &Pitch, elapsed: u64) -> BallPresentation {
    BallPresentation::Pitch {
        position: carried_pitch_position(pitch, elapsed),
        spin: thrown_spin(pitch, elapsed.min(pitch.glove_step())),
    }
}

/// How far `pitch` has turned `elapsed` rule steps after its release: a right-hander's
/// `pitch_spin`, about the mirrored axis for a left-hander (spec 011 research R4). A rotation about
/// the mirrored axis `(x, -y, -z)` by the same angle is the quaternion `(x, -y, -z, w)`.
fn thrown_spin(pitch: &Pitch, elapsed: u64) -> Quat {
    let spin = pitch_spin(pitch.plan().kind, elapsed);
    match pitch.match_up().pitcher {
        Hand::Right => spin,
        Hand::Left => Quat::from_xyzw(spin.x, -spin.y, -spin.z, spin.w),
    }
}

/// The axis a pitch of `kind` turns about as it comes to the plate (-Z), and its turns a second,
/// slower than real so the laces read (spec 008 research R12). Backspin turns about +X: the top of
/// the ball moves back toward the pitcher.
pub fn pitch_spin_axis(kind: PitchType) -> (Vec3, f32) {
    let tilted = |degrees: f32| {
        let (sin, cos) = degrees.to_radians().sin_cos();
        Vec3::new(cos, -sin, 0.0)
    };
    match kind {
        PitchType::FourSeam => (Vec3::X, 6.0),
        PitchType::TwoSeam => (tilted(30.0), 6.0),
        PitchType::Slider => (Vec3::NEG_Z, 6.0),
        PitchType::Changeup => (tilted(45.0), 4.0),
        PitchType::Curveball => (Vec3::NEG_X, 5.0),
    }
}

/// How far a pitch of `kind` has turned `elapsed` rule steps after its release.
pub fn pitch_spin(kind: PitchType, elapsed: u64) -> Quat {
    let (axis, turns_a_second) = pitch_spin_axis(kind);
    let turns = turns_a_second * elapsed as f32 / FIXED_UPDATE_HZ as f32;
    Quat::from_axis_angle(axis, turns.fract() * std::f32::consts::TAU)
}

/// Turns a second a hit ball is shown making for each 1,000 rpm the rules gave it: slower than
/// real, like a pitch's, so the laces read (spec 008 research R12).
pub const HIT_TURNS_PER_1000_RPM: f32 = 2.7;
/// Fastest a hit ball is shown turning, in turns a second: the fastest pitch's. Much faster and
/// the laces seem to flicker or turn backward at 60 fps.
pub const HIT_MAX_TURNS_A_SECOND: f32 = 6.0;

/// How a hit ball is shown turning while its flight replays. Drawing only: the rules have already
/// flown the path, spin included.
#[derive(Debug, Clone, Copy, PartialEq)]
struct HitSpin {
    /// The launch's spin in the air: its direction is the axis, its length turns a second.
    turns_a_second: Vec3,
    /// The path index the ball first touches the ground at, or the path's end.
    ground_index: usize,
}

impl HitSpin {
    fn new(launch: &Launch, path: &[Vec3]) -> Self {
        let (sin, cos) = launch.spray_deg().to_radians().sin_cos();
        let outward = Vec3::new(sin, 0.0, cos);
        // The axes the flight uses: backspin across the launch, sidespin upright.
        let rpm = outward.cross(Vec3::Y) * launch.backspin_rpm() + Vec3::Y * launch.sidespin_rpm();
        Self {
            turns_a_second: (rpm / 1_000.0 * HIT_TURNS_PER_1000_RPM)
                .clamp_length_max(HIT_MAX_TURNS_A_SECOND),
            ground_index: path
                .iter()
                .position(|point| point.y <= 0.0)
                .unwrap_or(path.len()),
        }
    }

    /// The turn made in the rule step that takes the replay from path position `from` to `to`: the
    /// launch's spin until the ball lands, as much slower as the flight is shown slower than it
    /// leaves the bat, then rolling the way it moves, so it stops when it does.
    fn turn(&self, path: &[Vec3], from: f32, to: f32) -> Quat {
        let turns = if to < self.ground_index as f32 {
            self.turns_a_second / FIXED_UPDATE_HZ as f32 * ((to - from) / GLIDE_TOP_RATE)
        } else {
            let at = |position| between_points(path.len(), position, |index| path[index]);
            let moved = (at(to) - at(from)).with_y(0.0);
            let around = std::f32::consts::TAU * PLATE_VIEW_BALL_RADIUS;
            (Vec3::Y.cross(moved) * FIELD_UNITS_PER_FOOT / around)
                .clamp_length_max(HIT_MAX_TURNS_A_SECOND / FIXED_UPDATE_HZ as f32)
        };
        Quat::from_scaled_axis(turns * std::f32::consts::TAU)
    }
}

/// Seed of the current round's hitting randomness; the rules derive each pitch's stream from it.
/// Chosen by the app on start and restart, never shown to the player.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RoundSeed(pub u64);

/// Test hook: when present, every round uses this seed instead of a time-mixed one.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct FixedRoundSeed(pub u64);

/// Test hook: when present, a round throws these pitches in order, repeating, instead of the
/// pitcher's choice. `build_app` scripts one middle fastball; the real game never has a script.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct PitchScript(pub Vec<PitchPlan>);

impl PitchScript {
    /// The plan for the round's pitch number `index`, from 0; `None` from an empty script.
    fn plan(&self, index: usize) -> Option<PitchPlan> {
        self.0.get(index.checked_rem(self.0.len())?).copied()
    }
}

#[derive(Resource, Debug)]
struct GameplaySession {
    round: Round,
    /// The mode, from the settings when the round started or restarted.
    difficulty: Difficulty,
    /// The batter's and pitcher's hands, from the settings when the round started or restarted.
    match_up: MatchUp,
    /// What the pitcher has seen of the player this round.
    read: PitcherRead,
    round_seed: RoundSeed,
    /// Rounds started or restarted this session; mixed into the seed so two never share one.
    rounds_seeded: u64,
    created_at: Instant,
    next_pitch_id: u64,
    record_submitted: bool,
    pitch: Option<Pitch>,
    launch_step: u64,
    phase_started_step: u64,
    result_dwell_steps: u64,
    flight_path: Vec<Vec3>,
    flight_elapsed_steps: u64,
    /// How the current hit's replay moves on.
    replay_pace: ReplayPace,
    /// How the current hit's ball is shown turning, if it is a hit.
    hit_spin: Option<HitSpin>,
    /// Invariant: one entry per result recorded in `round`; cleared whenever the round resets.
    swing_log: Vec<SwingLogEntry>,
    /// The last pitch's swing; `None` before the first and after a pitch let go.
    last_swing: Option<SwingLogEntry>,
    /// The pitch that just resolved; `None` from the next pre-pitch pause.
    last_pitch: Option<PitchReview>,
    /// Rule step the current pre-pitch pause began; `None` outside a round.
    pause_started_step: Option<u64>,
    /// The current pitch's resolved swing, if any.
    contact: Option<ContactCue>,
    /// How the current hit's replay is shown, if it is a hit.
    flight_display: Option<FlightDisplay>,
    /// The current hit's shown flight for the camera, if it is a hit (spec 005 R5).
    hit_cue: Option<HitFlightCue>,
    /// The pitch carrying on: to the bat out front before an early hit leaves, or to the
    /// catcher's glove after a swung miss or a pitch let go.
    carry: Option<Pitch>,
    /// Rule steps left before an early hit's ball reaches the bat and its flight starts.
    meet_wait: u64,
}

impl Default for GameplaySession {
    fn default() -> Self {
        Self {
            round: Round::new(),
            difficulty: Difficulty::Starter,
            match_up: MatchUp::RIGHT_AGAINST_RIGHT,
            read: PitcherRead::default(),
            round_seed: RoundSeed::default(),
            rounds_seeded: 0,
            created_at: Instant::now(),
            next_pitch_id: 1,
            record_submitted: false,
            pitch: None,
            launch_step: 0,
            phase_started_step: 0,
            result_dwell_steps: 0,
            flight_path: Vec::new(),
            flight_elapsed_steps: 0,
            replay_pace: ReplayPace::default(),
            hit_spin: None,
            swing_log: Vec::new(),
            last_swing: None,
            last_pitch: None,
            pause_started_step: None,
            contact: None,
            flight_display: None,
            hit_cue: None,
            carry: None,
            meet_wait: 0,
        }
    }
}

impl GameplaySession {
    fn begin_phase(&mut self, step: u64) {
        self.phase_started_step = step;
    }

    /// Sets up a round that is starting or restarting: its mode and match-up from `settings`, its
    /// seed, and no swings.
    fn begin_round(&mut self, settings: &PlayerSettings, fixed: Option<&FixedRoundSeed>) {
        self.difficulty = settings.difficulty;
        self.match_up = settings.match_up();
        self.choose_round_seed(fixed);
        self.clear_swings();
    }

    /// Chooses the seed for a round that is starting or restarting.
    fn choose_round_seed(&mut self, fixed: Option<&FixedRoundSeed>) {
        self.rounds_seeded += 1;
        self.round_seed = match fixed {
            Some(fixed) => RoundSeed(fixed.0),
            None => {
                let elapsed_nanos = self.created_at.elapsed().as_nanos() as u64;
                // mix64 is a bijection, so distinct round counts give distinct seeds for one time.
                RoundSeed(mix64(
                    elapsed_nanos ^ mix64(self.rounds_seeded.wrapping_mul(0x9E37_79B9_7F4A_7C15)),
                ))
            }
        };
    }

    /// Forgets the round's swings, and what the pitcher made of them, when it starts, restarts or is
    /// left.
    fn clear_swings(&mut self) {
        self.swing_log.clear();
        self.last_swing = None;
        self.read = PitcherRead::default();
    }

    /// The current pitch once its ball is past the plate, unless it was hit (`FigureCues.passed`).
    fn passed_pitch(&self) -> Option<Pitch> {
        // With a flight path the carried pitch is an early hit's, on its way to the bat.
        let unhit = self.carry.filter(|_| self.flight_path.is_empty());
        self.pitch
            .or(unhit)
            .filter(|pitch| pitch.elapsed_steps() > pitch.plate_step())
    }

    /// Clears the ball after a round starts, restarts, ends, or a result's dwell ends. Called after
    /// the round's state has changed, so a new pre-pitch pause starts here when it is `Ready`.
    fn clear_ball(&mut self, step: u64, ball: &mut BallPresentation) {
        self.pause_started_step = (self.round.state() == RoundState::Ready).then_some(step);
        self.last_pitch = None;
        self.contact = None;
        self.flight_display = None;
        self.hit_cue = None;
        self.carry = None;
        self.meet_wait = 0;
        self.pitch = None;
        self.flight_path.clear();
        self.flight_elapsed_steps = 0;
        self.hit_spin = None;
        self.begin_phase(step);
        *ball = BallPresentation::Waiting;
    }
}

/// Rule-application systems; input and UI actions run before this set each frame.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GameRulesSet;

#[derive(Debug, Clone, Copy, Message)]
pub struct AssetsReady;

#[derive(Debug, Clone, Copy, Message)]
pub struct AssetsFailed;

#[derive(Debug, Clone, Copy, Message)]
pub struct RetryLoading;

/// The headless app the tests drive. Rule steps run only when a test runs `FixedUpdate` itself:
/// `App::update` never adds steps for the wall-clock time since the last update, so a slow or busy
/// machine cannot move the rules on between a test's steps (for example before a pause applies).
pub fn build_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, CoreGamePlugin));
    app.insert_resource(TimeUpdateStrategy::ManualDuration(
        std::time::Duration::ZERO,
    ));
    app.insert_resource(PitchScript(vec![PitchPlan::MIDDLE_FASTBALL]));
    configure_shared_app(&mut app);
    app
}

pub fn build_render_app() -> App {
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Derby".to_owned(),
                    fit_canvas_to_parent: true,
                    ..default()
                }),
                ..default()
            })
            .set(AssetPlugin {
                // Bundled assets ship without `.meta` files; skip the per-asset 404 probes.
                meta_check: AssetMetaCheck::Never,
                ..default()
            }),
        CoreGamePlugin,
    ));
    configure_shared_app(&mut app);
    app.add_plugins((
        PersistencePlugin,
        GameAssetsPlugin,
        StadiumPlugin,
        GameplayCameraPlugin,
        FiguresPlugin,
        GameplayAnimationPlugin,
        PitchViewPlugin,
        GameplayInputPlugin,
        TouchPlugin,
        GameplayUiPlugin,
        PreparePlugin,
    ));
    app
}

fn configure_shared_app(app: &mut App) {
    app.init_resource::<Initialization>();
    app.init_resource::<GameplaySession>();
    app.init_resource::<PresentationSnapshot>();
    app.init_resource::<RuleClock>();
    app.init_resource::<BallPresentation>();
    app.init_resource::<FigureCues>();
    app.init_resource::<FlightReplay>();
    app.init_resource::<LocalBest>();
    app.init_resource::<PlayerSettings>();
    app.add_message::<AssetsReady>();
    app.add_message::<AssetsFailed>();
    app.add_message::<RetryLoading>();
    app.add_systems(Startup, configure_fixed_step);
    app.add_systems(
        FixedUpdate,
        (advance_rules, synchronize_snapshot, publish_figure_cues).chain(),
    );
    app.add_systems(
        Update,
        (
            apply_asset_loading_result,
            apply_start_round_requests,
            apply_pause_requests,
            apply_restart_requests,
            apply_return_to_title_requests,
            resolve_swing_requests,
            synchronize_snapshot,
            publish_figure_cues,
        )
            .chain()
            .in_set(GameRulesSet),
    );
    crate::platform::visibility::add_visibility_systems(app);
}

/// Preloaded presentation assets; their real load state gates `Loading -> Title`.
#[derive(Resource, Debug, Default)]
pub struct GameAssets {
    pub sounds: Vec<(SoundCue, Handle<AudioSource>)>,
    /// Bundled typefaces; loaded before Title so a theme switch never waits on the network.
    pub fonts: Vec<(FontFace, Handle<Font>)>,
}

impl GameAssets {
    pub fn sound(&self, cue: SoundCue) -> Option<Handle<AudioSource>> {
        self.sounds
            .iter()
            .find(|(candidate, _)| *candidate == cue)
            .map(|(_, handle)| handle.clone())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetLoadOutcome {
    Pending,
    Ready,
    Failed,
}

pub fn combine_load_states(
    states: impl IntoIterator<Item = RecursiveDependencyLoadState>,
) -> AssetLoadOutcome {
    let mut outcome = AssetLoadOutcome::Ready;
    for state in states {
        match state {
            RecursiveDependencyLoadState::Failed(_) => return AssetLoadOutcome::Failed,
            RecursiveDependencyLoadState::Loaded => {}
            _ => outcome = AssetLoadOutcome::Pending,
        }
    }
    outcome
}

struct GameAssetsPlugin;

impl Plugin for GameAssetsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GameAssets>();
        app.init_resource::<GameFonts>();
        app.add_systems(Startup, load_game_assets);
        app.add_systems(
            Update,
            track_game_asset_loading.before(apply_asset_loading_result),
        );
    }
}

fn load_game_assets(asset_server: Res<AssetServer>, mut assets: ResMut<GameAssets>) {
    assets.sounds = SoundCue::ALL
        .iter()
        .map(|cue| (*cue, asset_server.load(cue.asset_path())))
        .collect();
    assets.fonts = bundled_font_paths()
        .map(|(face, path)| (face, asset_server.load(path)))
        .collect();
}

fn bundled_font_paths() -> impl Iterator<Item = (FontFace, &'static str)> {
    FontFace::BUNDLED
        .into_iter()
        .filter_map(|face| face.asset_path().map(|path| (face, path)))
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn track_game_asset_loading(
    initialization: Res<Initialization>,
    asset_server: Res<AssetServer>,
    assets: Res<GameAssets>,
    preparing: Option<Res<Preparing>>,
    mut retry_requests: MessageReader<RetryLoading>,
    mut fonts: ResMut<GameFonts>,
    mut ready_writer: MessageWriter<AssetsReady>,
    mut failed_writer: MessageWriter<AssetsFailed>,
) {
    if retry_requests.read().next().is_some() {
        // Loading a failed path again re-requests it from the asset source.
        for (cue, _) in &assets.sounds {
            let _: Handle<AudioSource> = asset_server.load(cue.asset_path());
        }
        for (_, path) in bundled_font_paths() {
            let _: Handle<Font> = asset_server.load(path);
        }
        return;
    }

    if initialization.state() != RoundState::Loading || assets.sounds.is_empty() {
        return;
    }

    let sound_states = assets
        .sounds
        .iter()
        .map(|(_, handle)| asset_server.recursive_dependency_load_state(handle));
    let font_states = assets
        .fonts
        .iter()
        .map(|(_, handle)| asset_server.recursive_dependency_load_state(handle));
    let outcome = combine_load_states(sound_states.chain(font_states));
    match wait_for_preparing(outcome, preparing.as_deref()) {
        AssetLoadOutcome::Ready => {
            // Filled once every face is loaded; the change restyles all text in place.
            *fonts = GameFonts::from_handles(&assets.fonts);
            ready_writer.write(AssetsReady);
        }
        AssetLoadOutcome::Failed => {
            failed_writer.write(AssetsFailed);
        }
        AssetLoadOutcome::Pending => {}
    }
}

/// Loaded files count only once everything has been drawn behind the loading screen (spec 010
/// FR-011). A failure is told at once.
fn wait_for_preparing(
    outcome: AssetLoadOutcome,
    preparing: Option<&Preparing>,
) -> AssetLoadOutcome {
    match outcome {
        AssetLoadOutcome::Ready if preparing.is_some_and(|preparing| !preparing.is_done()) => {
            AssetLoadOutcome::Pending
        }
        outcome => outcome,
    }
}

fn configure_fixed_step(mut fixed_time: ResMut<Time<Fixed>>) {
    fixed_time.set_timestep_hz(FIXED_UPDATE_HZ);
}

/// The middle Starter fastball's timing, in fixed steps after launch. The rules read every pitch's
/// own timing from the pitch; these are for code that shows or tests that one.
pub const PITCH_IDEAL_CONTACT_STEP: u64 = Difficulty::Starter.fastball_steps();
pub const PITCH_WINDOW_START: u64 = PITCH_IDEAL_CONTACT_STEP - CONTACT_WINDOW_STEPS;
pub const PITCH_WINDOW_END: u64 = PITCH_IDEAL_CONTACT_STEP + CONTACT_WINDOW_STEPS;
/// The last step a swing at it still counts; on the next it was let go.
pub const PITCH_LET_GO_STEP: u64 = PITCH_IDEAL_CONTACT_STEP + LET_GO_STEPS;
/// The pre-pitch pause: a 0.25 s set and the pitcher's fixed 1.0 s windup, released at the launch
/// (spec 004 research R3; was 90).
pub const READY_DWELL_STEPS: u64 = 150;
/// The wait after a hit comes to rest.
pub const RESULT_LINGER_STEPS: u64 = 90;
/// The wait after a pitch that was not hit, from when its ball crosses the plate: time to read the
/// review (spec 008 research R13).
pub const REVIEW_LINGER_STEPS: u64 = 144;
/// A middle fastball in Starter: the one pitch thrown before spec 008.
pub fn new_pitch(id: u64) -> Pitch {
    Pitch::new(id, Difficulty::Starter, PitchPlan::MIDDLE_FASTBALL)
}

fn advance_rules(
    script: Option<Res<PitchScript>>,
    mut clock: ResMut<RuleClock>,
    mut initialization: ResMut<Initialization>,
    mut session: ResMut<GameplaySession>,
    mut ball: ResMut<BallPresentation>,
    mut pitch_resolved: MessageWriter<PitchResolved>,
) {
    let state = session.round.state();
    if !matches!(
        state,
        RoundState::Ready | RoundState::PitchInFlight | RoundState::Result
    ) {
        return;
    }

    clock.step += 1;
    let step = clock.step;
    let phase_elapsed = step.saturating_sub(session.phase_started_step);

    match state {
        RoundState::Ready if phase_elapsed >= READY_DWELL_STEPS => {
            let pitch_id = session.next_pitch_id;
            // The pitches thrown before this one number the pitcher's draws and the script.
            let thrown = session.round.pitches_thrown();
            if session.round.set_active_pitch(pitch_id) {
                session.next_pitch_id += 1;
                let difficulty = session.difficulty;
                let plan = script
                    .and_then(|script| script.plan(thrown as usize))
                    .unwrap_or_else(|| {
                        choose(
                            difficulty,
                            &session.read,
                            &mut pitch_rng(session.round_seed.0, thrown),
                        )
                    });
                session.pitch = Some(Pitch::for_match_up(
                    pitch_id,
                    difficulty,
                    plan,
                    session.match_up,
                ));
                session.launch_step = step;
                session.begin_phase(step);
                *ball = session
                    .pitch
                    .map_or(BallPresentation::Waiting, |pitch| pitched_ball(&pitch, 0));
                initialization.state = session.round.state();
            }
        }
        RoundState::PitchInFlight => {
            let Some(pitch) = session.pitch.as_mut() else {
                return;
            };
            pitch.advance();
            // The pitch stays open a moment after the catch: the ball waits in the glove.
            *ball = pitched_ball(pitch, pitch.elapsed_steps());
            if pitch.is_expired() {
                end_pitch(
                    &mut session,
                    &mut initialization,
                    &mut ball,
                    &mut pitch_resolved,
                    None,
                    BallFlight::default(), // no hit to show
                    step,
                );
            }
        }
        RoundState::Result => {
            if session.meet_wait > 0 {
                // An early hit: the pitch comes on to the bat before the ball flies.
                session.meet_wait -= 1;
                if let Some(carry) = session.carry.as_mut() {
                    carry.advance();
                    *ball = pitched_ball(carry, carry.elapsed_steps());
                }
            } else if !session.flight_path.is_empty() {
                let from = session.replay_pace.position(session.flight_elapsed_steps);
                session.flight_elapsed_steps += 1;
                let to = session.replay_pace.position(session.flight_elapsed_steps);
                let path = &session.flight_path;
                let met = match *ball {
                    BallPresentation::Pitch { spin, .. }
                    | BallPresentation::Flight { spin, .. } => spin,
                    BallPresentation::Waiting => Quat::IDENTITY,
                };
                let turn = session
                    .hit_spin
                    .map_or(Quat::IDENTITY, |spin| spin.turn(path, from, to));
                let point = session.flight_display.map_or_else(
                    || between_points(path.len(), to, |index| path[index]),
                    |display| display.shown(path, to),
                );
                *ball = BallPresentation::Flight {
                    offset_feet: point - CONTACT_ORIGIN_FEET,
                    spin: (turn * met).normalize(),
                };
            } else if let Some(carry) = session.carry.as_mut() {
                carry.advance();
                *ball = pitched_ball(carry, carry.elapsed_steps());
            }
            if phase_elapsed >= session.result_dwell_steps && session.round.advance_after_result() {
                session.clear_ball(step, &mut ball);
                initialization.state = session.round.state();
            }
        }
        _ => {}
    }
}

/// Ends the pitch in flight: with the swing that resolved it and where the bat met the ball, or
/// with `None` once it was let go, which records no result (FR-002).
fn end_pitch(
    session: &mut GameplaySession,
    initialization: &mut Initialization,
    ball: &mut BallPresentation,
    pitch_resolved: &mut MessageWriter<PitchResolved>,
    swing: Option<(SwingResult, ContactCue)>,
    flight: BallFlight,
    step: u64,
) -> bool {
    let Some(pitch_id) = session.round.active_pitch() else {
        return false;
    };
    let ended = match swing {
        Some((result, _)) => session.round.record_result(result),
        None => session.round.let_go(),
    };
    if !ended {
        return false;
    }
    // The same launch the rules flew, so the replayed ball lands where it was scored.
    let flight_path = swing
        .and_then(|(result, _)| simulate_flight(&result.launch()))
        .map(|flight| flight.path)
        .unwrap_or_default();
    let swing_number = session.round.swings_taken();
    session.last_swing = swing.map(|(result, _)| SwingLogEntry::new(swing_number, &result));
    let entry = session.last_swing;
    session.swing_log.extend(entry);

    let pitch = session.pitch.take();
    session.last_pitch = pitch.map(|pitch| PitchReview::new(&pitch, entry));
    if let Some(pitch) = pitch {
        let offset = entry.map(|entry| entry.contact_offset);
        session.read.record(pitch.plan(), offset);
    }
    let contact = swing.map(|(_, contact)| contact);
    let landing = swing.and_then(|(result, _)| result.landing());
    session.contact = contact;
    session.flight_display = contact
        .filter(|cue| cue.kind == ContactKind::Contact && !flight_path.is_empty())
        .map(|cue| FlightDisplay::new(cue.point, &flight_path, landing));
    // An early hit's ball comes on to the bat first; the dwell after it lands is unchanged.
    session.meet_wait = session
        .flight_display
        .and(contact)
        .map_or(0, |cue| cue.meet_step.saturating_sub(cue.step));
    session.replay_pace =
        swing
            .filter(|_| !flight_path.is_empty())
            .map_or(ReplayPace::default(), |(result, _)| {
                let kind = HitType::from_launch_deg(result.launch().launch_deg());
                ReplayPace::new(flight, kind, &flight_path)
            });
    session.result_dwell_steps = if flight_path.is_empty() {
        let to_the_plate = pitch.map_or(0, |pitch| {
            pitch.plate_step().saturating_sub(pitch.elapsed_steps())
        });
        to_the_plate + REVIEW_LINGER_STEPS
    } else {
        session.replay_pace.end_step() + RESULT_LINGER_STEPS + session.meet_wait
    };
    // The replay's index 0 is shown once an early hit's ball has come on to the bat.
    session.hit_cue = session.flight_display.map(|display| {
        let start = step + session.meet_wait;
        HitFlightCue::new(&display, &flight_path, start, session.replay_pace)
    });
    session.hit_spin = swing
        .filter(|_| !flight_path.is_empty())
        .map(|(result, _)| HitSpin::new(&result.launch(), &flight_path));
    session.flight_path = flight_path;
    session.flight_elapsed_steps = 0;
    session.begin_phase(step);
    // An unhit pitch carries on to the catcher's glove instead of vanishing (FR-011).
    session.carry = pitch.filter(|_| session.flight_path.is_empty() || session.meet_wait > 0);
    if session.flight_path.is_empty() {
        *ball = session
            .carry
            .as_ref()
            .map_or(BallPresentation::Waiting, |carry| {
                pitched_ball(carry, carry.elapsed_steps())
            });
    }
    pitch_resolved.write(PitchResolved { pitch_id });
    initialization.state = session.round.state();
    true
}

fn apply_asset_loading_result(
    mut initialization: ResMut<Initialization>,
    mut session: ResMut<GameplaySession>,
    mut assets_ready: MessageReader<AssetsReady>,
    mut assets_failed: MessageReader<AssetsFailed>,
    mut retry_requests: MessageReader<RetryLoading>,
) {
    if retry_requests.read().next().is_some() && initialization.state == RoundState::LoadFailure {
        initialization.state = RoundState::Loading;
    }

    if initialization.state != RoundState::Loading {
        assets_failed.clear();
        assets_ready.clear();
        return;
    }

    if assets_failed.read().next().is_some() {
        assets_ready.clear();
        initialization.state = RoundState::LoadFailure;
        return;
    }

    if assets_ready.read().next().is_some() {
        initialization.state = RoundState::Title;
        session.round.abandon();
        session.clear_swings();
    }
}

fn apply_start_round_requests(
    clock: Res<RuleClock>,
    fixed_seed: Option<Res<FixedRoundSeed>>,
    settings: Res<PlayerSettings>,
    mut initialization: ResMut<Initialization>,
    mut session: ResMut<GameplaySession>,
    mut ball: ResMut<BallPresentation>,
    mut start_round_requests: MessageReader<StartRound>,
) {
    if start_round_requests.read().next().is_none() {
        return;
    }

    if matches!(
        initialization.state,
        RoundState::Title | RoundState::Complete
    ) && session.round.start()
    {
        session.begin_round(&settings, fixed_seed.as_deref());
        session.clear_ball(clock.step, &mut ball);
        initialization.state = session.round.state();
    }
}

fn apply_pause_requests(
    mut initialization: ResMut<Initialization>,
    mut session: ResMut<GameplaySession>,
    mut pause_requests: MessageReader<PauseRequested>,
    mut suspend_requests: MessageReader<SuspendRequested>,
) {
    let suspend = suspend_requests.read().next().is_some();
    let toggle = pause_requests.read().next().is_some();
    let changed = if suspend {
        session.round.pause()
    } else if toggle {
        if session.round.state() == RoundState::Paused {
            session.round.resume()
        } else {
            session.round.pause()
        }
    } else {
        false
    };
    if changed {
        initialization.state = session.round.state();
    }
}

fn apply_restart_requests(
    clock: Res<RuleClock>,
    fixed_seed: Option<Res<FixedRoundSeed>>,
    settings: Res<PlayerSettings>,
    mut initialization: ResMut<Initialization>,
    mut session: ResMut<GameplaySession>,
    mut ball: ResMut<BallPresentation>,
    mut restart_requests: MessageReader<RestartRound>,
) {
    if restart_requests.read().next().is_none() {
        return;
    }

    if session.round.restart() {
        session.begin_round(&settings, fixed_seed.as_deref());
        session.clear_ball(clock.step, &mut ball);
        initialization.state = session.round.state();
    }
}

fn apply_return_to_title_requests(
    clock: Res<RuleClock>,
    mut initialization: ResMut<Initialization>,
    mut session: ResMut<GameplaySession>,
    mut ball: ResMut<BallPresentation>,
    mut title_requests: MessageReader<ReturnToTitle>,
) {
    if title_requests.read().next().is_none() {
        return;
    }

    if matches!(
        session.round.state(),
        RoundState::Paused | RoundState::Complete
    ) && session.round.abandon()
    {
        session.clear_swings();
        session.clear_ball(clock.step, &mut ball);
        initialization.state = session.round.state();
    }
}

fn resolve_swing_requests(
    clock: Res<RuleClock>,
    settings: Res<PlayerSettings>,
    mut initialization: ResMut<Initialization>,
    mut session: ResMut<GameplaySession>,
    mut ball: ResMut<BallPresentation>,
    mut swing_requests: MessageReader<SwingRequested>,
    mut pitch_resolved: MessageWriter<PitchResolved>,
) {
    if session.round.state() != RoundState::PitchInFlight {
        swing_requests.clear();
        return;
    }

    for swing in swing_requests.read() {
        let launch_step = session.launch_step;
        let swing_number = u64::from(session.round.swings_taken()) + 1;
        let seed = session.round_seed.0;
        let load_parts = session.difficulty.load_parts();
        let Some(pitch) = session.pitch.as_mut() else {
            break;
        };
        if pitch.has_been_swung() {
            break;
        }
        let contact_step = swing.fixed_step.saturating_sub(launch_step);
        // Out-of-window swings are not recorded on the pitch but still resolve as a single Miss.
        pitch.try_swing(contact_step);
        // The load is timed on the rule clock, so it may have started before the pitch.
        let load = LoadState::at(swing.fixed_step, swing.valid_load_start(), load_parts);
        let result = SwingResult::resolve_pitch(swing_number, contact_step, load, pitch, seed);
        // Where the bat meets the ball (contracts/contact-display.md): where it is at the
        // press, or out front at the bat's reach for a very early hit.
        let kind = if Outcome::of(&result) != Outcome::Miss {
            ContactKind::Contact
        } else if pitch.valid_window().contains(&contact_step) {
            ContactKind::MissedChase
        } else {
            ContactKind::Miss
        };
        let (meet, point) = match kind {
            ContactKind::Contact => {
                let meet = meet_contact_step(pitch, contact_step);
                (meet, met_point(pitch, meet))
            }
            ContactKind::Miss | ContactKind::MissedChase => {
                (contact_step, carried_pitch_position(pitch, contact_step))
            }
        };
        let contact = ContactCue {
            step: swing.fixed_step,
            meet_step: swing.fixed_step + (meet - contact_step),
            point,
            kind,
            load_held: swing
                .valid_load_start()
                .map_or(0, |started| swing.fixed_step - started),
        };
        if end_pitch(
            &mut session,
            &mut initialization,
            &mut ball,
            &mut pitch_resolved,
            Some((result, contact)),
            settings.ball_flight,
            clock.step,
        ) {
            break;
        }
    }
    swing_requests.clear();
}

/// Copies the figures' cues, the hit replay's progress, and the hit's flight cue (spec 005)
/// out of the session after the rules have run (research R10).
fn publish_figure_cues(
    mut commands: Commands,
    session: Res<GameplaySession>,
    hit_cue: Option<Res<HitFlightCue>>,
    mut cues: ResMut<FigureCues>,
    mut replay: ResMut<FlightReplay>,
) {
    if hit_cue.as_deref() != session.hit_cue.as_ref() {
        match &session.hit_cue {
            Some(cue) => commands.insert_resource(cue.clone()),
            None => commands.remove_resource::<HitFlightCue>(),
        }
    }
    let in_flight = session.round.state() == RoundState::Result && !session.flight_path.is_empty();
    replay.set_if_neq(FlightReplay {
        position: if in_flight {
            session.replay_pace.position(session.flight_elapsed_steps)
        } else {
            0.0
        },
        landing_index: session
            .flight_display
            .filter(|_| in_flight)
            .map(|display| display.landing_index),
    });
    let published = FigureCues {
        pause_started_step: session.pause_started_step,
        release_step: session
            .pause_started_step
            .map(|started| started + READY_DWELL_STEPS),
        contact: session.contact,
        passed: session.passed_pitch(),
    };
    cues.set_if_neq(published);
}

fn synchronize_snapshot(
    mut snapshot: ResMut<PresentationSnapshot>,
    mut session: ResMut<GameplaySession>,
    mut local_best: ResMut<LocalBest>,
    settings: Res<PlayerSettings>,
) {
    (snapshot.difficulty, snapshot.match_up) = match session.round.state() {
        RoundState::Loading | RoundState::LoadFailure | RoundState::Title => {
            (settings.difficulty, settings.match_up())
        }
        _ => (session.difficulty, session.match_up),
    };
    snapshot.swing_number = swing_number(
        session.round.state(),
        session.round.paused_from(),
        session.round.swings_taken(),
        session
            .last_pitch
            .is_some_and(|pitch| pitch.swing.is_none()),
    );
    snapshot.swing_limit = session.round.swing_limit();
    snapshot.score = session.round.score();
    snapshot.home_runs = session.round.home_runs();
    snapshot.longest_hit_feet = session.round.longest_hit().value().round() as u32;
    if snapshot.swing_log != session.swing_log {
        snapshot.swing_log.clone_from(&session.swing_log);
    }
    snapshot.last_result = session.last_swing;
    snapshot.last_pitch = session.last_pitch;

    let is_complete = matches!(session.round.state(), RoundState::Complete);
    // Only a completed round is eligible, and it is judged exactly once.
    if !is_complete {
        session.record_submitted = false;
        snapshot.is_new_local_record = false;
    } else if !session.record_submitted {
        session.record_submitted = true;
        snapshot.is_new_local_record = LocalRecord::new(
            snapshot.score,
            snapshot.home_runs,
            session.round.longest_hit().value(),
        )
        .is_some_and(|candidate| local_best.submit(session.difficulty, candidate));
    }
    let best_score = local_best
        .record(snapshot.difficulty)
        .map(|record| record.score);
    if snapshot.local_best_score != best_score {
        snapshot.local_best_score = best_score;
    }
}

#[cfg(test)]
mod tests {
    use bevy::asset::RecursiveDependencyLoadState;

    use bevy::app::{App, FixedUpdate};

    use super::{
        AssetLoadOutcome, AssetsFailed, AssetsReady, FigureCues, FixedRoundSeed, GLIDE_START_RATE,
        GameplaySession, Initialization, Outcome, PITCH_IDEAL_CONTACT_STEP, PITCH_LET_GO_STEP,
        PITCH_WINDOW_END, PresentationSnapshot, READY_DWELL_STEPS, RetryLoading, RoundSeed,
        RuleClock, StartRound, SwingLogEntry, build_app, combine_load_states, swing_number,
    };
    use crate::game::hitting::{FieldZone, LoadTiming};
    use crate::game::state::RoundState;
    use crate::game::swing::{SwingResult, TimingClass};
    use crate::game::{PauseRequested, RestartRound, ReturnToTitle, SwingRequested};

    fn state(app: &App) -> RoundState {
        app.world().resource::<Initialization>().state()
    }

    fn snapshot(app: &App) -> PresentationSnapshot {
        app.world().resource::<PresentationSnapshot>().clone()
    }

    fn run_fixed_until(app: &mut App, target: RoundState) {
        let mut guard = 0;
        while state(app) != target {
            app.world_mut().run_schedule(FixedUpdate);
            guard += 1;
            assert!(guard < 5_000, "never reached {target:?}");
        }
    }

    fn started_app() -> App {
        let mut app = build_app();
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();
        app
    }

    /// Plays one pitch: swings at the middle pitch's ideal step, or lets the pitch go.
    fn play_pitch(app: &mut App, swing: bool) {
        run_fixed_until(app, RoundState::PitchInFlight);
        if swing {
            let contact = app.world().resource::<RuleClock>().step() + PITCH_IDEAL_CONTACT_STEP;
            while app.world().resource::<RuleClock>().step() < contact {
                app.world_mut().run_schedule(FixedUpdate);
            }
            app.world_mut().write_message(SwingRequested {
                fixed_step: contact,
                load_started_step: None,
            });
            app.update();
        } else {
            while state(app) == RoundState::PitchInFlight {
                app.world_mut().run_schedule(FixedUpdate);
            }
        }
        assert_eq!(state(app), RoundState::Result);
    }

    fn assert_log_invariant(app: &App) {
        let session = app.world().resource::<GameplaySession>();
        assert_eq!(session.swing_log.len() as u32, session.round.swings_taken());
        assert!(session.swing_log.len() <= 10);
        assert_eq!(snapshot(app).swing_log, session.swing_log);
    }

    #[test]
    fn pitch_number_follows_each_state() {
        use RoundState::*;
        for (state, paused_from, swings, let_go, expected) in [
            (Title, None, 0, false, 0),
            (Loading, None, 0, false, 0),
            (LoadFailure, None, 0, false, 0),
            (Ready, None, 0, false, 1),
            (PitchInFlight, None, 0, false, 1),
            (Result, None, 1, false, 1),
            (Ready, None, 1, false, 2),
            (Complete, None, 10, false, 10),
            (Paused, Some(PitchInFlight), 3, false, 4),
            (Paused, Some(Ready), 3, false, 4),
            (Paused, Some(Result), 3, false, 3),
            // After a pitch let go the same swing is still to come.
            (Result, None, 0, true, 1),
            (Result, None, 3, true, 4),
            (Paused, Some(Result), 3, true, 4),
        ] {
            assert_eq!(
                swing_number(state, paused_from, swings, let_go),
                expected,
                "{state:?} from {paused_from:?}, {swings} swings, let go {let_go}"
            );
        }
    }

    #[test]
    fn snapshot_reads_swing_one_of_ten_before_the_first_pitch() {
        let mut app = started_app();
        assert_eq!(state(&app), RoundState::Ready);
        let ready = snapshot(&app);
        assert_eq!((ready.swing_number, ready.swing_limit), (1, 10));
        assert_eq!(ready.last_result, None);

        play_pitch(&mut app, true);
        assert_eq!(snapshot(&app).swing_number, 1);
        run_fixed_until(&mut app, RoundState::Ready);
        assert_eq!(snapshot(&app).swing_number, 2);

        app.world_mut().write_message(PauseRequested);
        app.update();
        assert_eq!(state(&app), RoundState::Paused);
        assert_eq!(snapshot(&app).swing_number, 2);
    }

    #[test]
    fn swing_log_matches_swings_taken_and_skips_pitches_let_go() {
        let mut app = started_app();
        assert_log_invariant(&app);

        play_pitch(&mut app, true);
        assert_log_invariant(&app);
        let swung = snapshot(&app).last_result.expect("first result");
        assert_eq!(swung.swing_number, 1);
        assert_eq!(swung.timing, TimingClass::Ideal);

        play_pitch(&mut app, false);
        assert_log_invariant(&app);
        let after = snapshot(&app);
        assert_eq!(
            after.last_result, None,
            "the older swing is not shown again"
        );
        assert_eq!(after.swing_log, [swung]);
        assert_eq!(after.swing_number, 2, "the second swing is still to come");
        run_fixed_until(&mut app, RoundState::Ready);
        assert_eq!(snapshot(&app).swing_number, 2);
        assert_eq!(snapshot(&app).last_result, None);

        for _ in 1..10 {
            play_pitch(&mut app, true);
            assert_log_invariant(&app);
        }
        run_fixed_until(&mut app, RoundState::Complete);
        assert_log_invariant(&app);
        let numbers: Vec<_> = snapshot(&app)
            .swing_log
            .iter()
            .map(|entry| entry.swing_number)
            .collect();
        assert_eq!(numbers, (1..=10).collect::<Vec<_>>());
    }

    #[test]
    fn swing_log_clears_on_restart_title_and_start() {
        let mut app = started_app();
        play_pitch(&mut app, true);
        app.world_mut().write_message(PauseRequested);
        app.update();
        app.world_mut().write_message(RestartRound);
        app.update();
        assert_eq!(state(&app), RoundState::Ready);
        assert!(snapshot(&app).swing_log.is_empty());
        assert_eq!(snapshot(&app).last_result, None);
        assert_log_invariant(&app);

        play_pitch(&mut app, true);
        app.world_mut().write_message(PauseRequested);
        app.update();
        app.world_mut().write_message(ReturnToTitle);
        app.update();
        assert_eq!(state(&app), RoundState::Title);
        assert!(snapshot(&app).swing_log.is_empty());
        assert_eq!(snapshot(&app).swing_number, 0);

        app.world_mut().write_message(StartRound);
        app.update();
        assert!(snapshot(&app).swing_log.is_empty());
        assert_eq!(snapshot(&app).swing_number, 1);
    }

    #[test]
    fn outcome_is_foul_for_any_ball_ruled_foul() {
        let window_start = SwingResult::resolve(1, 57, 72, 57..=87, 0);
        assert_eq!(Outcome::of(&window_start), Outcome::Foul);

        let landed_foul = (0..200)
            .map(|seed| SwingResult::resolve(1, 87, 72, 57..=87, seed))
            .find(|result| !result.fair())
            .expect("some late swings slice foul");
        assert_eq!(landed_foul.timing_class(), TimingClass::Late);
        assert_eq!(Outcome::of(&landed_foul), Outcome::Foul);
        assert_eq!(landed_foul.points(), 0);

        let fair = SwingResult::resolve(1, 80, 72, 57..=87, 0);
        assert!(fair.fair());
        assert_eq!(Outcome::of(&fair), Outcome::InPlay);
        let miss = SwingResult::resolve(1, 99, 72, 57..=87, 0);
        assert_eq!(Outcome::of(&miss), Outcome::Miss);
    }

    #[test]
    fn swing_log_entry_copies_the_hit_fields_from_the_result() {
        let hit = SwingResult::resolve(1, 72, 72, 57..=87, 0);
        let entry = SwingLogEntry::new(3, &hit);
        assert_eq!(entry.swing_number, 3);
        assert_eq!(entry.hit_type, hit.hit_type());
        assert!(entry.hit_type.is_some());
        assert_eq!(entry.zone, Some(FieldZone::Center));
        assert_eq!(entry.load_timing, LoadTiming::None);
        assert!(!entry.sweet_spot);
        assert_eq!(entry.landing, hit.landing());
        assert!(entry.landing.is_some());

        let miss = SwingResult::resolve(2, 99, 72, 57..=87, 0);
        let entry = SwingLogEntry::new(4, &miss);
        assert_eq!(entry.hit_type, None);
        assert_eq!(entry.zone, None);
        assert_eq!(entry.landing, None);
    }

    fn round_seed(app: &App) -> RoundSeed {
        app.world().resource::<GameplaySession>().round_seed
    }

    #[test]
    fn a_new_round_seed_is_chosen_on_start_and_restart() {
        let mut app = build_app();
        app.world_mut().write_message(AssetsReady);
        app.update();
        let before_start = round_seed(&app);

        app.world_mut().write_message(StartRound);
        app.update();
        let first = round_seed(&app);
        assert_ne!(first, before_start, "starting a round chooses a seed");

        app.world_mut().write_message(PauseRequested);
        app.update();
        app.world_mut().write_message(RestartRound);
        app.update();
        assert_eq!(state(&app), RoundState::Ready);
        let restarted = round_seed(&app);
        assert_ne!(restarted, first, "restarting chooses a new seed");

        app.world_mut().write_message(PauseRequested);
        app.update();
        app.world_mut().write_message(ReturnToTitle);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();
        let second_round = round_seed(&app);
        assert_ne!(second_round, first);
        assert_ne!(second_round, restarted);
    }

    #[test]
    fn a_test_can_fix_the_round_seed() {
        let mut app = build_app();
        app.insert_resource(FixedRoundSeed(0xDEC0DE));
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();
        assert_eq!(round_seed(&app), RoundSeed(0xDEC0DE));

        app.world_mut().write_message(PauseRequested);
        app.update();
        app.world_mut().write_message(RestartRound);
        app.update();
        assert_eq!(round_seed(&app), RoundSeed(0xDEC0DE));
    }

    #[test]
    fn a_load_timed_on_the_rule_clock_reaches_the_swing_log() {
        let mut app = started_app();
        run_fixed_until(&mut app, RoundState::PitchInFlight);
        let contact = app.world().resource::<RuleClock>().step() + PITCH_IDEAL_CONTACT_STEP;
        while app.world().resource::<RuleClock>().step() < contact {
            app.world_mut().run_schedule(FixedUpdate);
        }
        let held = Difficulty::Starter.load_parts().perfect_from() + 8;
        app.world_mut().write_message(SwingRequested {
            fixed_step: contact,
            load_started_step: Some(contact - held),
        });
        app.update();

        let entry = snapshot(&app).last_result.expect("the swing resolved");
        assert_eq!(entry.load_timing, LoadTiming::Perfect);
        assert!(entry.sweet_spot, "an ideal swing with a perfect load");
    }

    #[test]
    fn a_load_held_through_a_pitch_let_go_ends_with_it() {
        use bevy::input::{ButtonInput, keyboard::KeyCode, mouse::MouseButton};

        let mut app = started_app();
        app.init_resource::<ButtonInput<KeyCode>>();
        app.init_resource::<ButtonInput<MouseButton>>();
        app.add_plugins(crate::presentation::input::GameplayInputPlugin);
        run_fixed_until(&mut app, RoundState::PitchInFlight);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::ShiftLeft);
        app.update();
        let load = *app
            .world()
            .resource::<crate::presentation::input::LoadControl>();
        assert!(load.started_step().is_some(), "the load is held");
        // Held from here on: no frame after this one is a fresh press.
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear();
        let load_started = |app: &App| {
            app.world()
                .resource::<crate::presentation::input::LoadControl>()
                .started_step()
        };
        for _ in 0..=PITCH_LET_GO_STEP {
            assert_eq!(load_started(&app), load.started_step(), "held to the end");
            app.world_mut().run_schedule(FixedUpdate);
            app.update();
        }
        assert_eq!(state(&app), RoundState::Result);
        assert!(
            snapshot(&app).swing_log.is_empty(),
            "loading is never a swing"
        );
        assert_eq!(snapshot(&app).last_result, None);
        // Still holding the key, the next pitch has no load until a fresh press.
        while state(&app) != RoundState::PitchInFlight {
            app.world_mut().run_schedule(FixedUpdate);
            app.update();
            assert_eq!(load_started(&app), None, "the load ended with the pitch");
        }
    }

    #[test]
    fn successful_load_enters_title_once() {
        let mut app = build_app();
        app.world_mut().write_message(AssetsReady);
        app.update();
        assert_eq!(
            app.world().resource::<Initialization>().state,
            RoundState::Title
        );

        app.world_mut().write_message(AssetsReady);
        app.update();
        assert_eq!(
            app.world().resource::<Initialization>().state,
            RoundState::Title
        );
    }

    #[test]
    fn failed_load_enters_failure_state() {
        let mut app = build_app();
        app.world_mut().write_message(AssetsFailed);
        app.update();
        assert_eq!(
            app.world().resource::<Initialization>().state,
            RoundState::LoadFailure
        );
    }

    #[test]
    fn start_round_request_enters_ready_state() {
        let mut app = build_app();
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();
        assert_eq!(
            app.world().resource::<Initialization>().state,
            RoundState::Ready
        );
    }

    #[test]
    fn retry_returns_failed_load_to_loading_then_title() {
        let mut app = build_app();
        app.world_mut().write_message(AssetsFailed);
        app.update();
        app.world_mut().write_message(AssetsReady);
        app.update();
        assert_eq!(
            app.world().resource::<Initialization>().state,
            RoundState::LoadFailure
        );

        app.world_mut().write_message(RetryLoading);
        app.update();
        assert_eq!(
            app.world().resource::<Initialization>().state,
            RoundState::Loading
        );
        app.world_mut().write_message(AssetsReady);
        app.update();
        assert_eq!(
            app.world().resource::<Initialization>().state,
            RoundState::Title
        );
    }

    #[test]
    fn asset_outcome_waits_for_every_asset_and_fails_fast() {
        use RecursiveDependencyLoadState::{Loaded, Loading, NotLoaded};

        assert_eq!(
            combine_load_states([Loaded, Loaded]),
            AssetLoadOutcome::Ready
        );
        assert_eq!(
            combine_load_states([Loaded, Loading]),
            AssetLoadOutcome::Pending
        );
        assert_eq!(
            combine_load_states([NotLoaded, Loaded]),
            AssetLoadOutcome::Pending
        );
    }

    // --- Spec 004 T008: figure cues ---

    fn cues(app: &App) -> FigureCues {
        *app.world().resource::<FigureCues>()
    }

    fn step(app: &App) -> u64 {
        app.world().resource::<RuleClock>().step()
    }

    /// A fresh pre-pitch pause starting on the current step, with no swing.
    fn assert_fresh_pause(app: &App, context: &str) {
        let now = step(app);
        assert_eq!(
            cues(app),
            FigureCues {
                pause_started_step: Some(now),
                release_step: Some(now + READY_DWELL_STEPS),
                contact: None,
                passed: None,
            },
            "{context}"
        );
    }

    #[test]
    fn figure_cues_start_with_each_pre_pitch_pause_and_clear_on_restart_and_title() {
        let mut app = build_app();
        app.world_mut().write_message(AssetsReady);
        app.update();
        assert_eq!(cues(&app), FigureCues::default(), "nothing at the title");

        app.world_mut().write_message(StartRound);
        app.update();
        assert_fresh_pause(&app, "a new round");
        let started = cues(&app).pause_started_step;

        run_fixed_until(&mut app, RoundState::PitchInFlight);
        assert_eq!(
            cues(&app).pause_started_step,
            started,
            "kept through the pitch"
        );

        play_pitch(&mut app, true);
        run_fixed_until(&mut app, RoundState::Ready);
        assert_fresh_pause(&app, "the next pitch's pause");

        app.world_mut().write_message(PauseRequested);
        app.update();
        app.world_mut().write_message(RestartRound);
        app.update();
        assert_fresh_pause(&app, "a restart");

        app.world_mut().write_message(PauseRequested);
        app.update();
        app.world_mut().write_message(ReturnToTitle);
        app.update();
        assert_eq!(cues(&app), FigureCues::default(), "empty back at the title");

        app.world_mut().write_message(StartRound);
        app.update();
        assert_fresh_pause(&app, "another new round");
    }

    // --- Spec 004 T011: the windup and the load ---

    #[test]
    fn the_pre_pitch_pause_holds_the_windup_and_ends_at_the_launch() {
        use crate::presentation::figures::RELEASE_STEP;
        assert_eq!(READY_DWELL_STEPS, 150);
        assert_eq!(READY_DWELL_STEPS, RELEASE_STEP, "the release is the launch");

        let mut app = started_app();
        for pitch in 0..3 {
            let release = cues(&app).release_step.expect("a pre-pitch pause");
            run_fixed_until(&mut app, RoundState::PitchInFlight);
            assert_eq!(
                step(&app),
                release,
                "pitch {pitch} launches at the release step"
            );
            play_pitch(&mut app, false);
            run_fixed_until(&mut app, RoundState::Ready);
        }
    }

    /// Plays one pitch with the load started `load_from_release` steps after the release (negative
    /// is before) and a swing at the ideal step; returns the logged load timing.
    fn load_timing_for(load_from_release: i64) -> LoadTiming {
        let mut app = started_app();
        let release = cues(&app).release_step.unwrap();
        run_fixed_until(&mut app, RoundState::PitchInFlight);
        let contact = release + PITCH_IDEAL_CONTACT_STEP;
        while step(&app) < contact {
            app.world_mut().run_schedule(FixedUpdate);
        }
        app.world_mut().write_message(SwingRequested {
            fixed_step: contact,
            load_started_step: Some((release as i64 + load_from_release) as u64),
        });
        app.update();
        snapshot(&app)
            .last_result
            .expect("the swing resolved")
            .load_timing
    }

    #[test]
    fn a_load_started_at_the_release_is_perfect_and_one_at_the_windup_start_is_over() {
        for after in 0..=24 {
            assert_eq!(
                load_timing_for(after),
                LoadTiming::Perfect,
                "{after} steps after"
            );
        }
        let windup_start =
            crate::presentation::figures::WINDUP_START_STEP as i64 - READY_DWELL_STEPS as i64;
        // An overswing on the ideal step sometimes crushes (research R4), and the round's seed
        // varies, so a crush counts: it is an overswing too.
        let timing = load_timing_for(windup_start);
        assert!(
            matches!(timing, LoadTiming::Over | LoadTiming::Crush),
            "over, got {timing:?}"
        );
    }

    #[test]
    fn pausing_mid_windup_freezes_the_pitcher_and_keeps_the_release_step() {
        use crate::presentation::figures::pitcher_pose;
        let mut app = started_app();
        for _ in 0..70 {
            app.world_mut().run_schedule(FixedUpdate);
        }
        let release = cues(&app).release_step.unwrap();
        let pose_now = |app: &App| {
            let started = cues(app).pause_started_step.unwrap();
            pitcher_pose((step(app) - started) as f32)
        };
        let before = pose_now(&app);
        let clock = step(&app);

        app.world_mut().write_message(PauseRequested);
        app.update();
        for _ in 0..500 {
            app.world_mut().run_schedule(FixedUpdate);
            app.update();
        }
        assert_eq!(step(&app), clock, "the rule clock is frozen");
        assert_eq!(pose_now(&app), before, "the pitcher is frozen mid-windup");

        app.world_mut().write_message(PauseRequested);
        app.update();
        assert_eq!(cues(&app).release_step, Some(release));
        run_fixed_until(&mut app, RoundState::PitchInFlight);
        assert_eq!(step(&app), release, "released on the same rule step");
    }

    // --- Spec 004 T019: the contact point, the hit's start, and unhit pitches ---

    use super::{
        BallPresentation, CATCHER_GLOVE_DEPTH, ContactCue, ContactKind, FIELD_UNITS_PER_FOOT,
        FlightDisplay, FlightReplay, MIN_BLEND_POINTS, PITCH_CONTACT_POSITION, PITCH_WINDOW_START,
        between_points, meet_contact_step, new_pitch,
    };
    use crate::game::ball_flight::{CONTACT_ORIGIN_FEET, simulate_flight};
    use crate::game::hitting::LoadState;
    use bevy::math::Vec3Swizzles;

    /// A flight-frame point (feet) in the scene.
    fn scene_point(point_feet: bevy::math::Vec3) -> bevy::math::Vec3 {
        PITCH_CONTACT_POSITION + (point_feet - CONTACT_ORIGIN_FEET) * FIELD_UNITS_PER_FOOT
    }

    /// Runs to the pitch and swings `contact_step` steps after the launch.
    fn swing_at(app: &mut App, contact_step: u64) -> u64 {
        run_fixed_until(app, RoundState::PitchInFlight);
        let swing_step = step(app) + contact_step;
        while step(app) < swing_step {
            app.world_mut().run_schedule(FixedUpdate);
        }
        app.world_mut().write_message(SwingRequested {
            fixed_step: swing_step,
            load_started_step: None,
        });
        app.update();
        swing_step
    }

    fn ball(app: &App) -> BallPresentation {
        *app.world().resource::<BallPresentation>()
    }

    #[test]
    fn the_contact_cue_is_where_the_bat_meets_the_ball() {
        for contact_step in [
            PITCH_WINDOW_START,
            PITCH_IDEAL_CONTACT_STEP - 4,
            PITCH_WINDOW_END,
        ] {
            let mut app = started_app();
            let swing_step = swing_at(&mut app, contact_step);
            let pitch = new_pitch(0);
            let meet = meet_contact_step(&pitch, contact_step);
            let expected = ContactCue {
                step: swing_step,
                meet_step: swing_step + (meet - contact_step),
                point: pitch.position_at(meet),
                kind: ContactKind::Contact,
                load_held: 0,
            };
            assert_eq!(
                cues(&app).contact,
                Some(expected),
                "contact at {contact_step}"
            );
            assert_eq!(
                ball(&app),
                pitched_ball(&pitch, contact_step),
                "no jump on the swing's frame"
            );
            // A very early hit: the pitch comes on to the bat out front, then leaves from it.
            for waited in 1..=meet - contact_step {
                app.world_mut().run_schedule(FixedUpdate);
                assert_eq!(ball(&app), pitched_ball(&pitch, contact_step + waited));
            }
            app.world_mut().run_schedule(FixedUpdate);
            let BallPresentation::Flight { offset_feet, .. } = ball(&app) else {
                panic!("the hit is in flight");
            };
            let shown = scene_point(offset_feet + CONTACT_ORIGIN_FEET);
            assert!(
                shown.distance(expected.point) < 1.0,
                "{shown} vs {}",
                expected.point
            );
        }
    }

    #[test]
    fn the_hit_leaves_from_the_contact_point_and_lands_where_it_scored() {
        let window = PITCH_WINDOW_START..=PITCH_WINDOW_END;
        let (mut hits, mut early_landings) = (0, 0);
        for seed in 0..200_u64 {
            for contact_step in window.clone() {
                let load = if seed % 2 == 0 {
                    LoadState::None
                } else {
                    LoadState::Perfect
                };
                let result = SwingResult::resolve_loaded(
                    seed % 10 + 1,
                    contact_step,
                    load,
                    PITCH_IDEAL_CONTACT_STEP,
                    window.clone(),
                    seed,
                );
                let Some(path) = simulate_flight(&result.launch()).map(|flight| flight.path) else {
                    continue;
                };
                hits += 1;
                let pitch = new_pitch(0);
                let contact = pitch.position_at(meet_contact_step(&pitch, contact_step));
                let display = FlightDisplay::new(contact, &path, result.landing());
                let context = format!("seed {seed}, contact {contact_step}");
                assert_eq!(
                    display.display_offset_feet,
                    (contact - PITCH_CONTACT_POSITION) / FIELD_UNITS_PER_FOOT
                );
                assert!(
                    scene_point(display.shown(&path, 0.0)).distance(contact) < 1e-3,
                    "{context}: point 0 is the contact point"
                );

                let landing = result.landing().expect("a hit lands");
                let nearest = path
                    .iter()
                    .map(|point| point.xz().distance(landing.xz()))
                    .fold(f32::INFINITY, f32::min);
                assert_eq!(
                    path[display.landing_index].xz().distance(landing.xz()),
                    nearest,
                    "{context}: the landing index is the point nearest the scored landing"
                );
                let at_landing = display.shown(&path, display.landing_index as f32);
                let gap = (at_landing - path[display.landing_index]).length();
                if display.landing_index >= MIN_BLEND_POINTS {
                    assert_eq!(display.blend_end, display.landing_index, "{context}");
                    assert_eq!(gap, 0.0, "{context}: lands where it scored");
                } else {
                    early_landings += 1;
                    assert_eq!(display.blend_end, MIN_BLEND_POINTS, "{context}");
                    assert!(
                        gap <= display.offset_at(display.landing_index).length() + 1e-4,
                        "{context}"
                    );
                }

                let rate = super::GLIDE_TOP_RATE as usize;
                for index in (rate..=path.len() + rate).step_by(rate) {
                    let added = (display.offset_at(index) - display.offset_at(index - rate))
                        .length()
                        * FIELD_UNITS_PER_FOOT;
                    assert!(added <= 0.5, "{context}: the blend adds {added} at {index}");
                }
                assert_eq!(display.offset_at(display.blend_end), bevy::math::Vec3::ZERO);
            }
        }
        assert!(hits >= 200 * 31 * 9 / 10, "{hits} hits");
        assert!(
            early_landings * 20 < hits,
            "{early_landings} of {hits} hits land before the blend can finish"
        );
    }

    #[test]
    fn the_landing_marker_cue_follows_the_replay_to_the_landing_index() {
        let mut app = started_app();
        swing_at(&mut app, PITCH_IDEAL_CONTACT_STEP);
        let landing_index = {
            let session = app.world().resource::<GameplaySession>();
            session.flight_display.expect("a hit").landing_index
        };
        let mut landed_at = None;
        for frame in 0.. {
            app.world_mut().run_schedule(FixedUpdate);
            let replay = *app.world().resource::<FlightReplay>();
            if state(&app) != RoundState::Result {
                break;
            }
            assert_eq!(replay.landing_index, Some(landing_index));
            if replay.has_landed() && landed_at.is_none() {
                landed_at = Some(frame);
                assert!(replay.position >= landing_index as f32);
                assert!(replay.position < landing_index as f32 + GLIDE_START_RATE);
            }
        }
        assert!(landed_at.is_some(), "the replay reaches the landing");
        assert_eq!(
            *app.world().resource::<FlightReplay>(),
            FlightReplay::default()
        );
    }

    /// The contact cue's `load_held` for an ideal-step swing with the load started `before`
    /// steps before the swing (negative is after it), or with no load.
    fn load_held_for(before: Option<i64>) -> u64 {
        let mut app = started_app();
        run_fixed_until(&mut app, RoundState::PitchInFlight);
        let contact = step(&app) + PITCH_IDEAL_CONTACT_STEP;
        while step(&app) < contact {
            app.world_mut().run_schedule(FixedUpdate);
        }
        app.world_mut().write_message(SwingRequested {
            fixed_step: contact,
            load_started_step: before.map(|before| (contact as i64 - before) as u64),
        });
        app.update();
        cues(&app).contact.expect("the swing resolved").load_held
    }

    #[test]
    fn the_contact_cue_records_how_long_the_load_was_held() {
        assert_eq!(load_held_for(Some(50)), 50, "a perfect load");
        assert_eq!(load_held_for(Some(100)), 100, "an overswing");
        assert_eq!(load_held_for(Some(0)), 0, "pressed with the swing");
        assert_eq!(load_held_for(None), 0, "no load");
        assert_eq!(load_held_for(Some(-3)), 0, "a load started after the swing");
    }

    #[test]
    fn a_swung_miss_carries_the_pitch_on_into_the_glove_and_holds_it() {
        let mut app = started_app();
        let contact_step = 20;
        let swing_step = swing_at(&mut app, contact_step);
        let pitch = new_pitch(0);
        assert_eq!(
            cues(&app).contact,
            Some(ContactCue {
                step: swing_step,
                meet_step: swing_step,
                point: pitch.position_at(contact_step),
                kind: ContactKind::Miss,
                load_held: 0,
            })
        );
        assert_eq!(state(&app), RoundState::Result);
        let mut previous_z = f32::INFINITY;
        let mut held = 0;
        while state(&app) == RoundState::Result {
            app.world_mut().run_schedule(FixedUpdate);
            if state(&app) != RoundState::Result {
                break;
            }
            let BallPresentation::Pitch { position, .. } = ball(&app) else {
                panic!("an unhit pitch stays on screen until the next pause");
            };
            let along = pitch.position_at(step(&app) - swing_step + contact_step);
            if along.z > CATCHER_GLOVE_DEPTH {
                assert_eq!(position, along, "carries on along the pitch");
            } else {
                assert!(
                    (position.z - CATCHER_GLOVE_DEPTH).abs() < 1e-4,
                    "held at the glove"
                );
                assert!(position.x.abs() < 1e-4);
                held += 1;
            }
            assert!(position.z <= previous_z);
            previous_z = position.z;
        }
        assert!(held > 0, "the ball reached the glove before the next pause");
        assert_eq!(
            ball(&app),
            BallPresentation::Waiting,
            "cleared at the next pause"
        );
    }

    #[test]
    fn a_no_swing_carries_the_last_bit_into_the_glove() {
        let mut app = started_app();
        play_pitch(&mut app, false);
        let caught = ball(&app);
        let BallPresentation::Pitch { position, .. } = caught else {
            panic!("the pitch stays on screen");
        };
        assert!(
            (position.z - CATCHER_GLOVE_DEPTH).abs() < 1e-4,
            "{position}"
        );
        assert_eq!(cues(&app).contact, None, "no swing, no contact cue");
        for _ in 0..10 {
            app.world_mut().run_schedule(FixedUpdate);
        }
        assert_eq!(ball(&app), caught);
    }

    // --- Spec 004 T031: the catch ---

    #[test]
    fn an_unhit_pitch_is_held_in_the_glove_until_the_next_pause_and_never_hit() {
        for swung in [true, false] {
            let context = if swung { "swung miss" } else { "no swing" };
            let mut app = started_app();
            if swung {
                swing_at(&mut app, 20);
            } else {
                play_pitch(&mut app, false);
            }
            let results = snapshot(&app).results_recorded();
            let mut caught = None;
            while state(&app) == RoundState::Result {
                let shown = ball(&app);
                let BallPresentation::Pitch { position, .. } = shown else {
                    panic!("{context}: the ball stays on screen until the next pause");
                };
                if position.z <= CATCHER_GLOVE_DEPTH + 1e-4 {
                    match caught {
                        None => caught = Some(shown),
                        Some(held) => assert_eq!(shown, held, "{context}: held still"),
                    }
                    // A swing at the caught ball does nothing: the rules take no swing now.
                    let now = step(&app);
                    app.world_mut().write_message(SwingRequested {
                        fixed_step: now,
                        load_started_step: None,
                    });
                    app.update();
                    assert_eq!(snapshot(&app).results_recorded(), results, "{context}");
                    assert_eq!(ball(&app), shown, "{context}");
                }
                app.world_mut().run_schedule(FixedUpdate);
            }
            assert!(caught.is_some(), "{context}: caught before the next pause");
            assert_eq!(state(&app), RoundState::Ready, "{context}");
            assert_eq!(
                ball(&app),
                BallPresentation::Waiting,
                "{context}: released on the step the next pause begins"
            );
            assert_fresh_pause(&app, context);
        }
    }

    // --- Spec 008 T009, T010: scripted pitches and the pitch past the plate ---

    use super::PitchScript;
    use crate::game::pitching::{Location, PitchPlan, PitchType};

    fn fastball_at(u: f32, v: f32) -> PitchPlan {
        PitchPlan {
            kind: PitchType::FourSeam,
            location: Location::new(u, v).expect("finite"),
        }
    }

    #[test]
    fn a_script_throws_its_pitches_in_order_and_repeats_from_each_round_start() {
        let script = [fastball_at(0.5, 0.0), fastball_at(-0.5, 0.0)];
        let mut app = started_app();
        assert_eq!(
            *app.world().resource::<PitchScript>(),
            PitchScript(vec![PitchPlan::MIDDLE_FASTBALL]),
            "the tests' app throws the middle fastball unless told otherwise"
        );
        app.insert_resource(PitchScript(script.to_vec()));
        let thrown = |app: &App| {
            let session = app.world().resource::<GameplaySession>();
            session.pitch.expect("a pitch is in flight").plan()
        };
        for pitch in 0..5 {
            run_fixed_until(&mut app, RoundState::PitchInFlight);
            assert_eq!(thrown(&app), script[pitch % 2], "pitch {pitch}");
            play_pitch(&mut app, false);
        }
        app.world_mut().write_message(PauseRequested);
        app.update();
        app.world_mut().write_message(RestartRound);
        app.update();
        run_fixed_until(&mut app, RoundState::PitchInFlight);
        assert_eq!(thrown(&app), script[0], "a restart starts the script again");
    }

    #[test]
    fn an_empty_script_throws_the_unscripted_pitch() {
        assert_eq!(PitchScript(Vec::new()).plan(0), None);
        let mut app = started_app();
        app.insert_resource(PitchScript(Vec::new()));
        run_fixed_until(&mut app, RoundState::PitchInFlight);
    }

    #[test]
    fn the_passed_pitch_is_published_only_once_it_crosses_the_plate_unhit() {
        let plan = fastball_at(-0.5, 0.0);
        let passed_plan = |app: &App| cues(app).passed.map(|pitch| pitch.plan());
        // (swing step, whether the swing meets the ball)
        for (swing, hit) in [
            (None, false),
            (Some(20), false),
            (Some(PITCH_WINDOW_START + 5), true),
            (Some(PITCH_IDEAL_CONTACT_STEP), true),
            (Some(PITCH_IDEAL_CONTACT_STEP + 6), true),
        ] {
            let context = format!("swing {swing:?}");
            let mut app = started_app();
            app.insert_resource(PitchScript(vec![plan]));
            while state(&app) == RoundState::Ready {
                assert_eq!(passed_plan(&app), None, "{context}: the windup");
                app.world_mut().run_schedule(FixedUpdate);
            }
            let release = step(&app);
            let mut published = 0;
            while state(&app) != RoundState::Ready {
                let since = step(&app) - release;
                if swing == Some(since) && state(&app) == RoundState::PitchInFlight {
                    app.world_mut().write_message(SwingRequested {
                        fixed_step: release + since,
                        load_started_step: None,
                    });
                    app.update();
                }
                let is_hit = hit && swing.is_some_and(|swing| since >= swing);
                let expected = (since > PITCH_IDEAL_CONTACT_STEP && !is_hit).then_some(plan);
                assert_eq!(passed_plan(&app), expected, "{context}: step {since}");
                published += u32::from(expected.is_some());
                app.world_mut().run_schedule(FixedUpdate);
            }
            assert_eq!(passed_plan(&app), None, "{context}: the next pause");
            assert!(hit || published > 30, "{context}: shown until the pause");
        }
    }

    // --- Spec 008 T044: the round's mode (FR-024, FR-025) ---

    use super::{REVIEW_LINGER_STEPS, pitch_spin, pitch_spin_axis, pitched_ball};
    use crate::game::pitching::{Hand, MatchUp};
    use crate::platform::persistence::{LocalBest, LocalRecord, PlayerSettings};
    use bevy::math::Quat;

    fn pick(app: &mut App, difficulty: Difficulty) {
        app.world_mut().resource_mut::<PlayerSettings>().difficulty = difficulty;
        app.update();
    }

    fn next_pitch(app: &mut App) -> Pitch {
        run_fixed_until(app, RoundState::PitchInFlight);
        let session = app.world().resource::<GameplaySession>();
        session.pitch.expect("a pitch is in flight")
    }

    #[test]
    fn a_round_keeps_the_mode_it_started_in_until_the_next_one() {
        let mut app = build_app();
        app.world_mut().write_message(AssetsReady);
        app.update();
        assert_eq!(snapshot(&app).difficulty, Difficulty::Starter);
        pick(&mut app, Difficulty::Medium);
        assert_eq!(snapshot(&app).difficulty, Difficulty::Medium, "the title");

        app.world_mut().write_message(StartRound);
        app.update();
        assert_eq!(next_pitch(&mut app).mph(), 91, "Medium's fastball");

        pick(&mut app, Difficulty::Starter);
        assert_eq!(
            snapshot(&app).difficulty,
            Difficulty::Medium,
            "a changed setting waits for the next round"
        );
        play_pitch(&mut app, false);
        assert_eq!(next_pitch(&mut app).mph(), 91, "still Medium");

        app.world_mut().write_message(PauseRequested);
        app.update();
        assert_eq!(snapshot(&app).difficulty, Difficulty::Medium, "paused");
        app.world_mut().write_message(RestartRound);
        app.update();
        assert_eq!(snapshot(&app).difficulty, Difficulty::Starter);
        assert_eq!(next_pitch(&mut app).mph(), 85, "the next round");
    }

    // --- Spec 011 T005: the round's match-up (contracts/settings-rows.md; FR-009) ---

    fn pick_hands(app: &mut App, batter: Hand, pitcher: Hand) {
        let mut settings = app.world_mut().resource_mut::<PlayerSettings>();
        settings.batter_hand = batter;
        settings.pitcher_hand = pitcher;
        app.update();
    }

    #[test]
    fn a_round_keeps_the_match_up_it_started_with_until_the_next_one() {
        let lefties = MatchUp {
            batter: Hand::Left,
            pitcher: Hand::Left,
        };
        let mut app = build_app();
        app.world_mut().write_message(AssetsReady);
        app.update();
        assert_eq!(snapshot(&app).match_up, MatchUp::RIGHT_AGAINST_RIGHT);

        app.world_mut().write_message(StartRound);
        app.update();
        assert_eq!(
            next_pitch(&mut app).match_up(),
            MatchUp::RIGHT_AGAINST_RIGHT
        );

        pick_hands(&mut app, Hand::Left, Hand::Left);
        assert_eq!(
            snapshot(&app).match_up,
            MatchUp::RIGHT_AGAINST_RIGHT,
            "a changed setting waits for the next round"
        );
        play_pitch(&mut app, false);
        assert_eq!(
            next_pitch(&mut app).match_up(),
            MatchUp::RIGHT_AGAINST_RIGHT,
            "still right against right"
        );

        app.world_mut().write_message(PauseRequested);
        app.update();
        assert_eq!(
            snapshot(&app).match_up,
            MatchUp::RIGHT_AGAINST_RIGHT,
            "paused"
        );
        app.world_mut().write_message(RestartRound);
        app.update();
        assert_eq!(snapshot(&app).match_up, lefties, "the next round");
        assert_eq!(next_pitch(&mut app).match_up(), lefties);

        // Back on the title, it shows the settings' match-up for the round to come.
        pick_hands(&mut app, Hand::Right, Hand::Left);
        app.world_mut().write_message(PauseRequested);
        app.update();
        app.world_mut().write_message(ReturnToTitle);
        app.update();
        let crossed = MatchUp {
            batter: Hand::Right,
            pitcher: Hand::Left,
        };
        assert_eq!(state(&app), RoundState::Title);
        assert_eq!(snapshot(&app).match_up, crossed, "the title");
    }

    #[test]
    fn a_round_is_judged_by_its_own_modes_best() {
        let mut app = build_app();
        let starter_best = LocalRecord::new(5_000, 5, 450.0).unwrap();
        app.world_mut()
            .resource_mut::<LocalBest>()
            .submit(Difficulty::Starter, starter_best);
        app.world_mut().write_message(AssetsReady);
        app.update();
        assert_eq!(snapshot(&app).local_best_score, Some(5_000));
        pick(&mut app, Difficulty::Medium);
        assert_eq!(
            snapshot(&app).local_best_score,
            None,
            "the title shows the picked mode's best at once"
        );
        app.world_mut().write_message(StartRound);
        app.update();
        while state(&app) != RoundState::Complete {
            run_fixed_until(&mut app, RoundState::PitchInFlight);
            swing_at(&mut app, 5);
            while state(&app) == RoundState::Result {
                app.world_mut().run_schedule(FixedUpdate);
            }
        }
        app.update();
        assert!(snapshot(&app).is_new_local_record, "Medium's first round");
        assert_eq!(snapshot(&app).local_best_score, Some(0));
        let best = *app.world().resource::<LocalBest>();
        assert_eq!(best.record(Difficulty::Starter), Some(starter_best));

        // The mode picked for the next round does not relabel these results.
        pick(&mut app, Difficulty::Starter);
        assert_eq!(snapshot(&app).difficulty, Difficulty::Medium);
        assert_eq!(snapshot(&app).local_best_score, Some(0));
    }

    #[test]
    fn a_medium_round_times_the_load_by_mediums_parts() {
        // An overswing in Starter, still perfect in Medium.
        let held = Difficulty::Starter.load_parts().over_from() + 5;
        for (difficulty, expected) in [
            (Difficulty::Starter, LoadTiming::Over),
            (Difficulty::Medium, LoadTiming::Perfect),
        ] {
            let mut app = build_app();
            app.world_mut().write_message(AssetsReady);
            app.update();
            pick(&mut app, difficulty);
            app.world_mut().write_message(StartRound);
            app.update();
            let ideal = next_pitch(&mut app).ideal_contact_step();
            for _ in 0..ideal {
                app.world_mut().run_schedule(FixedUpdate);
            }
            let now = step(&app);
            app.world_mut().write_message(SwingRequested {
                fixed_step: now,
                load_started_step: Some(now - held),
            });
            app.update();
            // A crush is an overswing too.
            let timing = snapshot(&app).last_result.expect("a swing").load_timing;
            let timing = match timing {
                LoadTiming::Crush => LoadTiming::Over,
                other => other,
            };
            assert_eq!(timing, expected, "{difficulty:?}");
        }
    }

    // --- Spec 008 T049: time to read the review ---

    #[test]
    fn an_unhit_pitch_waits_for_its_review_from_when_it_crosses_the_plate() {
        // (the step swung at, if any; the steps its result is shown for)
        let plate = PITCH_IDEAL_CONTACT_STEP;
        for (swing, shown) in [
            (None, REVIEW_LINGER_STEPS),
            (Some(20), plate - 20 + REVIEW_LINGER_STEPS),
            (Some(PITCH_WINDOW_END + 3), REVIEW_LINGER_STEPS),
        ] {
            let mut app = started_app();
            match swing {
                Some(swing) => {
                    swing_at(&mut app, swing);
                }
                None => {
                    play_pitch(&mut app, false);
                }
            }
            let resolved = step(&app);
            assert_eq!(state(&app), RoundState::Result, "{swing:?}");
            run_fixed_until(&mut app, RoundState::Ready);
            assert_eq!(step(&app) - resolved, shown, "{swing:?}");
        }
    }

    // --- Spec 008 T047: the ball's turn ---

    #[test]
    fn every_type_turns_about_its_own_axis() {
        for kind in PitchType::ALL {
            let (axis, rate) = pitch_spin_axis(kind);
            assert!((axis.length() - 1.0).abs() < 1e-5, "{kind:?}");
            assert!((4.0..=6.0).contains(&rate), "{kind:?}: {rate}");
            assert_eq!(pitch_spin(kind, 0), Quat::IDENTITY, "{kind:?}");
            let turned = pitch_spin(kind, 5);
            assert!((turned * axis).distance(axis) < 1e-4, "{kind:?}");
            let expected = rate * 5.0 / 120.0 * std::f32::consts::TAU;
            assert!(
                (turned.angle_between(Quat::IDENTITY) - expected).abs() < 1e-3,
                "{kind:?}"
            );
            for other in PitchType::ALL.into_iter().filter(|&other| other != kind) {
                assert!(
                    pitch_spin_axis(other).0.distance(axis) > 0.2,
                    "{kind:?} and {other:?} look the same"
                );
            }
        }
    }

    #[test]
    fn the_ball_turns_in_flight_and_stops_while_paused() {
        let mut app = started_app();
        app.insert_resource(PitchScript(vec![PitchPlan {
            kind: PitchType::Slider,
            location: Location::MIDDLE,
        }]));
        run_fixed_until(&mut app, RoundState::PitchInFlight);
        for elapsed in 1..=30 {
            app.world_mut().run_schedule(FixedUpdate);
            let BallPresentation::Pitch { spin, .. } = ball(&app) else {
                panic!("a pitch in flight");
            };
            assert_eq!(spin, pitch_spin(PitchType::Slider, elapsed));
        }
        let before = ball(&app);
        app.world_mut().write_message(PauseRequested);
        app.update();
        for _ in 0..40 {
            app.world_mut().run_schedule(FixedUpdate);
        }
        app.update();
        assert_eq!(ball(&app), before);
    }

    // --- Spec 005 T014: the hit's flight cue for the plate view's follow ---

    use super::HitFlightCue;
    use crate::presentation::animation::flight_scene_position;

    fn hit_cue(app: &App) -> Option<HitFlightCue> {
        app.world().get_resource::<HitFlightCue>().cloned()
    }

    #[test]
    fn a_hit_publishes_its_shown_flight_and_the_ball_is_drawn_at_its_points() {
        for contact_step in [
            PITCH_WINDOW_START,
            PITCH_IDEAL_CONTACT_STEP,
            PITCH_WINDOW_END,
        ] {
            let mut app = started_app();
            swing_at(&mut app, contact_step);
            let context = format!("contact {contact_step}");
            let (display, path, meet_wait) = {
                let session = app.world().resource::<GameplaySession>();
                (
                    session.flight_display.expect("a hit"),
                    session.flight_path.clone(),
                    session.meet_wait,
                )
            };
            let resolved_at = step(&app);
            let cue = hit_cue(&app).expect("published when the hit resolves");
            assert_eq!(cue.shown.len(), path.len(), "{context}");
            for (index, &point) in cue.shown.iter().enumerate() {
                let expected =
                    flight_scene_position(display.shown(&path, index as f32) - CONTACT_ORIGIN_FEET);
                assert!(point.distance(expected) < 1e-5, "{context}: point {index}");
            }
            assert_eq!(cue.landing_index, display.landing_index, "{context}");
            assert_eq!(cue.replay_start_step, resolved_at + meet_wait, "{context}");
            // The drawn ball is the cue's point for the replay index at each rule step.
            while state(&app) == RoundState::Result {
                app.world_mut().run_schedule(FixedUpdate);
                if state(&app) != RoundState::Result {
                    break;
                }
                assert_eq!(hit_cue(&app).as_ref(), Some(&cue), "{context}: unchanged");
                if let BallPresentation::Flight { offset_feet, .. } = ball(&app) {
                    let position = cue.position_at(step(&app));
                    let drawn = flight_scene_position(offset_feet);
                    assert!(
                        drawn.distance(cue.shown_at(position)) < 1e-4,
                        "{context}: drawn at {drawn}, cue {}",
                        cue.shown_at(position)
                    );
                }
            }
            assert_eq!(state(&app), RoundState::Ready);
            assert_eq!(hit_cue(&app), None, "{context}: cleared at the next pause");
        }
    }

    #[test]
    fn misses_and_no_swings_publish_no_hit_cue() {
        let mut app = started_app();
        swing_at(&mut app, 20);
        assert_eq!(
            cues(&app).contact.map(|cue| cue.kind),
            Some(ContactKind::Miss)
        );
        assert_eq!(hit_cue(&app), None, "a swung miss");
        run_fixed_until(&mut app, RoundState::Ready);
        play_pitch(&mut app, false);
        assert_eq!(hit_cue(&app), None, "no swing");
    }

    #[test]
    fn restart_and_the_title_clear_the_hit_cue() {
        let mut app = started_app();
        swing_at(&mut app, PITCH_IDEAL_CONTACT_STEP);
        assert!(hit_cue(&app).is_some());
        app.world_mut().write_message(PauseRequested);
        app.update();
        app.world_mut().write_message(RestartRound);
        app.update();
        assert_eq!(state(&app), RoundState::Ready);
        assert_eq!(hit_cue(&app), None, "cleared on restart");

        swing_at(&mut app, PITCH_IDEAL_CONTACT_STEP);
        assert!(hit_cue(&app).is_some());
        app.world_mut().write_message(PauseRequested);
        app.update();
        assert!(hit_cue(&app).is_some(), "pausing keeps the cue");
        app.world_mut().write_message(ReturnToTitle);
        app.update();
        assert_eq!(state(&app), RoundState::Title);
        assert_eq!(hit_cue(&app), None, "cleared on the title");
    }

    // --- Spec 008 T024, T025: thrown pitches, late swings and the pitch review ---

    use super::{CONTACT_HEIGHT_MIN, PitchReview, met_point};
    use crate::game::pitch::Pitch;
    use crate::game::pitching::{Difficulty, PitcherRead, choose, pitch_rng};

    /// A started round with `seed`, throwing `script`, or the pitcher's own choices.
    fn round_with(seed: u64, script: Option<Vec<PitchPlan>>) -> App {
        let mut app = build_app();
        app.insert_resource(FixedRoundSeed(seed));
        match script {
            Some(script) => app.insert_resource(PitchScript(script)),
            None => {
                app.world_mut().remove_resource::<PitchScript>();
                &mut app
            }
        };
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();
        app
    }

    fn pitch_in_flight(app: &App) -> Pitch {
        app.world()
            .resource::<GameplaySession>()
            .pitch
            .expect("a pitch is in flight")
    }

    #[test]
    fn without_a_script_the_pitcher_chooses_by_seed_and_pitches_thrown() {
        let mut app = round_with(5, None);
        let mut thrown = Vec::new();
        for pitch in 0..12 {
            run_fixed_until(&mut app, RoundState::PitchInFlight);
            let plan = pitch_in_flight(&app).plan();
            assert_eq!(
                plan,
                choose(
                    Difficulty::Starter,
                    &PitcherRead::default(),
                    &mut pitch_rng(5, pitch)
                )
            );
            thrown.push(plan.location.u());
            // Swung at or let go, the next pitch is the next one in the pitcher's stream.
            play_pitch(&mut app, pitch % 3 == 0);
        }
        for spot in [-0.5, 0.0, 0.5] {
            assert!(thrown.contains(&spot), "{spot} in {thrown:?}");
        }
    }

    #[test]
    fn a_swing_is_judged_by_the_pitch_it_was_at() {
        let plate = PITCH_IDEAL_CONTACT_STEP;
        for (u, ideal) in [(0.5, plate - 2), (-0.5, plate + 2)] {
            let mut app = round_with(3, Some(vec![fastball_at(u, 0.0)]));
            swing_at(&mut app, ideal);
            let entry = snapshot(&app).last_result.expect("a swing");
            assert_eq!(entry.contact_offset, 0, "measured from its own ideal step");
            let pitch = Pitch::new(1, Difficulty::Starter, fastball_at(u, 0.0));
            let expected = SwingResult::resolve_pitch(1, ideal, LoadState::None, &pitch, 3);
            assert_eq!(entry.landing, expected.landing());
        }
    }

    /// Spec 008 FR-021: a well-timed swing at a pitch outside the zone uses a swing and is weak
    /// contact, or a miss the figures show apart from a badly timed one.
    #[test]
    fn a_chase_uses_a_swing_on_a_miss_or_weak_contact() {
        let outside = fastball_at(-1.5, 0.0);
        let (mut missed, mut hit) = (0, 0);
        for seed in 0..20 {
            let mut app = round_with(seed, Some(vec![outside]));
            let pitch = Pitch::new(1, Difficulty::Starter, outside);
            swing_at(&mut app, pitch.ideal_contact_step());
            let shown = snapshot(&app);
            let entry = shown.last_result.expect("a swing");
            assert_eq!((shown.swing_log.len(), entry.contact_offset), (1, 0));
            assert!(!shown.last_pitch.expect("a review").too_late);
            let cue = cues(&app).contact.expect("a swing");
            if entry.outcome == Outcome::Miss {
                assert_eq!(cue.kind, ContactKind::MissedChase);
                assert_eq!(cue.point, pitch.position_at(pitch.ideal_contact_step()));
                assert_eq!(hit_cue(&app), None);
                missed += 1;
            } else {
                assert_eq!(cue.kind, ContactKind::Contact);
                assert_ne!(entry.outcome, Outcome::HomeRun);
                hit += 1;
            }
        }
        assert!(missed > hit && hit > 0, "{missed} missed, {hit} hit");
    }

    #[test]
    fn the_ball_waits_in_the_glove_while_the_pitch_can_still_be_swung_at() {
        for plan in [fastball_at(0.0, 0.0), fastball_at(-1.0, -1.0)] {
            let mut app = round_with(1, Some(vec![plan]));
            run_fixed_until(&mut app, RoundState::PitchInFlight);
            let pitch = pitch_in_flight(&app);
            let mut waited = 0;
            while state(&app) == RoundState::PitchInFlight {
                let BallPresentation::Pitch { position, .. } = ball(&app) else {
                    panic!("the ball is on its way or in the glove");
                };
                assert!(position.z >= CATCHER_GLOVE_DEPTH - 1e-4, "{position}");
                if position.z <= CATCHER_GLOVE_DEPTH + 1e-4 {
                    assert_eq!(position, pitch.glove_point());
                    waited += 1;
                }
                app.world_mut().run_schedule(FixedUpdate);
            }
            assert!(waited >= 10, "caught before it was let go: {waited} steps");
        }
    }

    #[test]
    fn a_late_miss_is_met_no_farther_back_than_the_glove() {
        for plan in [fastball_at(0.0, 0.0), fastball_at(-1.0, -1.0)] {
            let mut app = round_with(1, Some(vec![plan]));
            let pitch = Pitch::new(1, Difficulty::Starter, plan);
            swing_at(&mut app, pitch.let_go_step());
            let cue = cues(&app).contact.expect("a late swing still counts");
            assert_eq!(cue.kind, ContactKind::Miss);
            assert_eq!(cue.point, pitch.glove_point());
        }
    }

    #[test]
    fn no_hit_is_met_lower_than_the_lowest_point_in_view() {
        // A curveball drops the most. The fastball no longer gets that low: from further back it
        // comes in flatter (spec 014).
        let curveball = PitchPlan {
            kind: PitchType::Curveball,
            ..fastball_at(-1.0, -1.0)
        };
        let low = Pitch::new(1, Difficulty::Starter, curveball);
        let window = low.valid_window();
        let raw = low.position_at(*window.end());
        assert!(
            raw.y < CONTACT_HEIGHT_MIN,
            "low enough to need the limit: {raw}"
        );
        for step in window.clone() {
            let (met, position) = (met_point(&low, step), low.position_at(step));
            assert!(met.y >= CONTACT_HEIGHT_MIN, "step {step}: {met}");
            assert_eq!((met.x, met.z), (position.x, position.z), "only lifted");
            if position.y >= CONTACT_HEIGHT_MIN {
                assert_eq!(met, position, "step {step}");
            }
        }
        // The app's cue uses it, and the hit leaves from there.
        let mut app = round_with(1, Some(vec![low.plan()]));
        swing_at(&mut app, *window.end());
        let cue = cues(&app).contact.expect("a hit");
        assert_eq!(cue.kind, ContactKind::Contact);
        assert_eq!(cue.point.y, CONTACT_HEIGHT_MIN);
        let first = hit_cue(&app).expect("a hit").shown_at(0.0);
        assert!(first.distance(cue.point) < 1e-3, "{first} vs {}", cue.point);
    }

    #[test]
    fn the_review_appears_when_the_pitch_resolves_and_goes_at_the_next_pause() {
        let plan = fastball_at(0.5, 0.0);
        let ideal = PITCH_IDEAL_CONTACT_STEP - 2;
        // (swing step, or let go; whether it was too late)
        for (swing, too_late) in [
            (Some(20), false),
            (Some(ideal), false),
            (Some(ideal + 16), true),
            (Some(ideal + 30), true),
            (None, false),
        ] {
            let context = format!("swing {swing:?}");
            let mut app = round_with(2, Some(vec![plan]));
            while state(&app) != RoundState::PitchInFlight {
                assert_eq!(snapshot(&app).last_pitch, None, "{context}: the windup");
                app.world_mut().run_schedule(FixedUpdate);
            }
            match swing {
                Some(step) => {
                    swing_at(&mut app, step);
                }
                None => {
                    while state(&app) == RoundState::PitchInFlight {
                        assert_eq!(snapshot(&app).last_pitch, None, "{context}: on its way");
                        app.world_mut().run_schedule(FixedUpdate);
                    }
                }
            }
            let shown = snapshot(&app);
            let review = shown.last_pitch.expect("a review");
            assert_eq!(review.kind, PitchType::FourSeam);
            assert_eq!(review.mph, 85);
            assert_eq!(review.location, plan.location);
            assert_eq!(review.path.plan(), plan);
            assert_eq!(review.swing, shown.last_result, "{context}");
            assert_eq!(review.swing.is_some(), swing.is_some(), "{context}");
            assert_eq!(review.too_late, too_late, "{context}");
            while state(&app) == RoundState::Result {
                assert_eq!(snapshot(&app).last_pitch, Some(review), "{context}: kept");
                app.world_mut().run_schedule(FixedUpdate);
            }
            assert_eq!(snapshot(&app).last_pitch, None, "{context}: the next pause");
        }
    }

    #[test]
    fn restart_and_the_title_clear_the_review_and_the_last_result() {
        let shown = |app: &App| -> (Option<PitchReview>, bool) {
            let snapshot = snapshot(app);
            (snapshot.last_pitch, snapshot.last_result.is_some())
        };
        let mut app = started_app();
        for swing in [true, false] {
            play_pitch(&mut app, swing);
            app.world_mut().write_message(PauseRequested);
            app.update();
            assert!(shown(&app).0.is_some(), "pausing keeps it");
            app.world_mut().write_message(RestartRound);
            app.update();
            assert_eq!(shown(&app), (None, false), "restart");
        }
        play_pitch(&mut app, true);
        app.world_mut().write_message(PauseRequested);
        app.update();
        app.world_mut().write_message(ReturnToTitle);
        app.update();
        assert_eq!(shown(&app), (None, false), "the title");
    }

    /// FR-013: until it resolves, two different pitches publish the same snapshot and cues.
    #[test]
    fn nothing_published_names_the_pitch_before_it_resolves() {
        let mut inner = round_with(9, Some(vec![fastball_at(0.5, 0.0)]));
        let mut outer = round_with(9, Some(vec![fastball_at(-0.5, 0.0)]));
        for step in 0..READY_DWELL_STEPS + 72 {
            assert_eq!(snapshot(&inner), snapshot(&outer), "step {step}");
            assert_eq!(cues(&inner), cues(&outer), "step {step}");
            for app in [&mut inner, &mut outer] {
                app.world_mut().run_schedule(FixedUpdate);
            }
        }
        for app in [&mut inner, &mut outer] {
            assert_eq!(state(app), RoundState::PitchInFlight);
            while state(app) == RoundState::PitchInFlight {
                assert_eq!(snapshot(app).last_pitch, None);
                app.world_mut().run_schedule(FixedUpdate);
            }
        }
        assert_ne!(snapshot(&inner).last_pitch, snapshot(&outer).last_pitch);
    }

    // --- A hit ball turns as it flies ---

    use super::{HIT_MAX_TURNS_A_SECOND, HitSpin};
    use crate::game::hitting::Launch;
    use bevy::math::Vec3;

    /// Path points between the turns below: the quickest any hit is shown.
    const REPLAY: usize = super::GLIDE_TOP_RATE as usize;
    /// The most any shown ball turns in a rule step, in radians.
    const MOST_A_STEP: f32 = HIT_MAX_TURNS_A_SECOND * std::f32::consts::TAU / 120.0 + 1e-3;

    /// The flight of a launch, and the turn it is shown making in each step of its replay.
    fn shown_turns(launch: &Launch) -> (Vec<Vec3>, Vec<Quat>) {
        let path = simulate_flight(launch).expect("a hit").path;
        let spin = HitSpin::new(launch, &path);
        let turns = (0..path.len())
            .step_by(REPLAY)
            .map(|from| spin.turn(&path, from as f32, (from + REPLAY) as f32))
            .collect();
        (path, turns)
    }

    /// Which way a point of the ball moves in `turn`.
    fn moves(turn: Quat, point: Vec3) -> Vec3 {
        turn * point - point
    }

    #[test]
    fn a_fly_ball_turns_backward_and_a_grounder_forward() {
        for spray in [-40.0_f32, 0.0, 30.0] {
            let (sin, cos) = spray.to_radians().sin_cos();
            let outward = Vec3::new(sin, 0.0, cos);
            let fly = Launch::new(spray, 30.0, 130.0, 2_250.0, 0.0, false, false);
            let (_, turns) = shown_turns(&fly);
            assert!(
                moves(turns[0], Vec3::Y).dot(outward) < -0.1,
                "{spray}: back"
            );
            let grounder = Launch::new(spray, -5.0, 110.0, -1_200.0, 0.0, false, false);
            let (_, turns) = shown_turns(&grounder);
            assert!(moves(turns[0], Vec3::Y).dot(outward) > 0.1, "{spray}: over");
        }
    }

    #[test]
    fn a_hooking_ball_turns_toward_its_curve() {
        for (sidespin, side) in [(1_400.0, 1.0), (-1_400.0, -1.0)] {
            let launch = Launch::new(0.0, 25.0, 130.0, 0.0, sidespin, false, false);
            let (path, turns) = shown_turns(&launch);
            assert!(path[path.len() / 2].x * side > 1.0, "the path curves");
            // The outfield side of the ball turns the way the ball curves.
            assert!(moves(turns[0], Vec3::Z).x * side > 0.05);
        }
    }

    #[test]
    fn every_hit_turns_until_it_lands_then_rolls_and_stops() {
        let pitch = new_pitch(0);
        let mut hits = 0;
        for seed in 0..100_u64 {
            for contact_step in PITCH_WINDOW_START..=PITCH_WINDOW_END {
                let load =
                    [LoadState::None, LoadState::Perfect, LoadState::Over][(seed % 3) as usize];
                let result = SwingResult::resolve_pitch(1, contact_step, load, &pitch, seed);
                let (path, turns) = shown_turns(&result.launch());
                let context = format!("seed {seed}, contact {contact_step}");
                let landed = path.iter().position(|point| point.y <= 0.0);
                let landed = landed.unwrap_or(path.len());
                for (step, turn) in turns.iter().enumerate() {
                    let (from, to) = (step * REPLAY, (step + 1) * REPLAY);
                    let angle = turn.angle_between(Quat::IDENTITY);
                    assert!(angle <= MOST_A_STEP, "{context}, step {step}: {angle}");
                    if to < landed {
                        assert!(angle > 0.03, "{context}, step {step}: hangs still");
                    } else if from >= landed && to < path.len() {
                        // Rolling forward: the top goes the way the ball goes.
                        let moved = (path[to] - path[from]).with_y(0.0);
                        let top = moves(*turn, Vec3::Y);
                        assert!(top.dot(moved) >= 0.0, "{context}, step {step}: backward");
                        if moved.length() < 1e-4 {
                            assert!(angle < 1e-3, "{context}, step {step}: turns in place");
                        }
                    }
                }
                let end = HitSpin::new(&result.launch(), &path);
                let rest = (path.len() + 30) as f32;
                let after = end.turn(&path, rest, rest + GLIDE_START_RATE);
                assert!(
                    after.angle_between(Quat::IDENTITY) < 1e-3,
                    "{context}: at rest"
                );
                hits += 1;
            }
        }
        assert_eq!(hits, 3_100);
    }

    #[test]
    fn a_hit_ball_carries_on_from_the_pitchs_turn_without_a_jump() {
        for contact_step in [PITCH_WINDOW_START, PITCH_IDEAL_CONTACT_STEP] {
            let mut app = started_app();
            swing_at(&mut app, contact_step);
            let turned = |app: &App| match ball(app) {
                BallPresentation::Pitch { spin, .. } => (spin, false),
                BallPresentation::Flight { spin, .. } => (spin, true),
                BallPresentation::Waiting => panic!("the ball is in play"),
            };
            let (mut before, mut flown) = (turned(&app).0, 0);
            while flown < 20 {
                app.world_mut().run_schedule(FixedUpdate);
                let (now, flying) = turned(&app);
                let angle = now.angle_between(before);
                assert!(angle <= MOST_A_STEP, "{contact_step}, {flown}: {angle}");
                assert!(angle > 0.03, "{contact_step}, {flown}: stopped turning");
                flown += u32::from(flying);
                before = now;
            }
        }
    }

    // --- Spec 010 T003, T004: the glide ---

    use super::{AFTER_LANDING_STEPS, RESULT_LINGER_STEPS, ReplayPace};
    use crate::game::hitting::HitType;
    use crate::platform::persistence::BallFlight;
    use crate::presentation::stadium::FIELD_GROWTH;

    /// One simulated hit, as the replay sees it.
    struct SampleHit {
        kind: HitType,
        home_run: bool,
        path: Vec<Vec3>,
        landing_index: usize,
        context: String,
    }

    impl SampleHit {
        fn pace(&self, flight: BallFlight) -> ReplayPace {
            ReplayPace::new(flight, self.kind, &self.path)
        }

        /// The first path point on the ground.
        fn ground(&self) -> usize {
            let ground = self.path.iter().position(|point| point.y <= 0.0);
            ground.unwrap_or(self.path.len() - 1)
        }
    }

    /// 200 seeds at every contact step, with no load and a perfect one (contracts/glide.md).
    fn sample_hits() -> Vec<SampleHit> {
        let window = PITCH_WINDOW_START..=PITCH_WINDOW_END;
        let mut hits = Vec::new();
        for seed in 0..200_u64 {
            for load in [LoadState::None, LoadState::Perfect] {
                for contact_step in window.clone() {
                    let result = SwingResult::resolve_loaded(
                        seed % 10 + 1,
                        contact_step,
                        load,
                        PITCH_IDEAL_CONTACT_STEP,
                        window.clone(),
                        seed,
                    );
                    let Some(flight) = simulate_flight(&result.launch()) else {
                        continue;
                    };
                    let display =
                        FlightDisplay::new(PITCH_CONTACT_POSITION, &flight.path, result.landing());
                    hits.push(SampleHit {
                        kind: HitType::from_launch_deg(result.launch().launch_deg()),
                        home_run: result.is_home_run(),
                        path: flight.path,
                        landing_index: display.landing_index,
                        context: format!("seed {seed}, {load:?}, contact {contact_step}"),
                    });
                }
            }
        }
        assert_eq!(hits.len(), 12_400);
        hits
    }

    fn seconds(steps: u64) -> f32 {
        steps as f32 / 120.0
    }

    /// A started round whose hits are drawn from `seed`.
    fn seeded_app(seed: u64) -> App {
        let mut app = build_app();
        app.insert_resource(FixedRoundSeed(seed));
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();
        app
    }

    #[test]
    fn every_glide_starts_as_fast_as_before_then_eases_to_its_rate_without_a_step() {
        let hits = sample_hits();
        for flight in [BallFlight::Natural, BallFlight::Quick] {
            for hit in &hits {
                let pace = hit.pace(flight);
                let context = format!("{flight:?} {}", hit.context);
                // Spec 010 SC-003: a twentieth of a second off the bat, as far as it is drawn: a
                // foot was drawn half as long then (spec 014).
                let covered = between_points(hit.path.len(), pace.position(6), |at| hit.path[at])
                    .distance(hit.path[0])
                    * FIELD_GROWTH;
                let before = hit.path[18].distance(hit.path[0]);
                assert!(covered >= 0.9 * before, "{context}: {covered} of {before}");
                let shown = |step| pace.position(step) - pace.position(step - 1);
                assert!(shown(1) > 0.97 * GLIDE_START_RATE, "{context}");
                for step in 2..=pace.end_step() {
                    let changed = (shown(step - 1) - shown(step)).abs();
                    assert!(changed <= 0.06, "{context}: {changed}");
                }
                let settled = shown(pace.end_step());
                assert!((settled - pace.rate).abs() < 0.1, "{context}: {settled}");
            }
        }
    }

    #[test]
    fn every_glide_lands_within_the_times_the_spec_sets() {
        let hits = sample_hits();
        for flight in BallFlight::ALL {
            let mut to_the_fence = Vec::new();
            let mut longer = 0.0;
            for hit in &hits {
                let pace = hit.pace(flight);
                let ground = seconds(pace.step_of(hit.ground()));
                assert!(ground <= 4.5, "{}: {ground} s", hit.context);
                if hit.home_run {
                    to_the_fence.push(seconds(pace.step_of(hit.landing_index)));
                }
                longer += seconds(pace.end_step()) - seconds(hit.path.len() as u64 / 3);
            }
            to_the_fence.sort_by(f32::total_cmp);
            let typical = to_the_fence[to_the_fence.len() / 2];
            let round = 10.0 * longer / hits.len() as f32;
            println!("{flight:?}: fence {typical:.2} s, a round {round:.1} s longer");
            let expected = match flight {
                // Longer than spec 010's for the gentler start and for the real fence, up to 75 ft
                // further away (spec 014 research R3, R4).
                BallFlight::Natural => 2.25..=2.45,
                BallFlight::Quick => 1.85..=2.10,
                BallFlight::Turbo => 1.20..=1.40,
            };
            assert!(expected.contains(&typical), "{flight:?}: {typical} s");
            assert!(round <= 15.0, "{flight:?}: {round} s longer");
        }
    }

    /// Spec 014 T023 (contracts/hit-view.md `Pace`), on the longest and the shortest hit of each
    /// type and of the home runs.
    #[test]
    fn hits_jump_off_the_bat_and_the_three_settings_stay_apart() {
        use HitType::{FlyBall, Grounder, LineDrive, PopUp};
        let hits = sample_hits();
        for (kind, home_run) in [
            (Some(Grounder), false),
            (Some(LineDrive), false),
            (Some(FlyBall), false),
            (Some(PopUp), false),
            (None, true),
        ] {
            let mut of_type: Vec<_> = hits
                .iter()
                .filter(|hit| kind.is_none_or(|kind| hit.kind == kind))
                .filter(|hit| hit.home_run == home_run && hit.ground() > 0)
                .collect();
            of_type.sort_by_key(|hit| hit.ground());
            for hit in [of_type[0], of_type[of_type.len() - 1]] {
                let context = format!("{kind:?} {}", hit.context);
                let times = BallFlight::ALL.map(|flight| {
                    let pace = hit.pace(flight);
                    let first = pace.position(1);
                    let natural = super::glide_rate(BallFlight::Natural);
                    assert!(first > natural, "{context}: {first} a step");
                    // A grounder is on the ground at once: its time is to where it stops.
                    let shown = if kind == Some(Grounder) {
                        pace.end_step()
                    } else {
                        pace.step_of(hit.ground())
                    };
                    seconds(shown)
                });
                println!("{kind:?}: {times:.2?} s");
                assert!(times[0] <= 4.5, "{context}: {times:?}");
                // The longest pop-ups last as long as any hit may, on Natural and on Quick.
                let longest = seconds(super::GLIDE_LONGEST_STEPS);
                assert!(
                    times[0] > times[1] || times[1] >= longest,
                    "{context}: {times:?}"
                );
                assert!(times[1] > times[2], "{context}: {times:?}");
            }
        }
    }

    #[test]
    fn the_replay_is_over_soon_after_a_landing_and_at_rest_for_the_others() {
        let hits = sample_hits();
        for flight in BallFlight::ALL {
            for hit in &hits {
                let pace = hit.pace(flight);
                let context = format!("{flight:?} {}", hit.context);
                let rest = pace.step_of(hit.path.len());
                if hit.kind == HitType::Grounder || hit.home_run {
                    assert_eq!(pace.end_step(), rest, "{context}: shown to the end");
                } else {
                    let waited = pace.step_of(hit.ground()) + AFTER_LANDING_STEPS;
                    assert_eq!(pace.end_step(), waited.min(rest), "{context}");
                }
                // The ball never hangs still in the air while the result is read (FR-006).
                for step in pace.end_step()..pace.end_step() + RESULT_LINGER_STEPS {
                    let at = |step| {
                        between_points(hit.path.len(), pace.position(step), |at| hit.path[at])
                    };
                    let (ball, next) = (at(step), at(step + 1));
                    assert!(ball.y <= 1e-3 || ball != next, "{context}: stops at {ball}");
                }
            }
        }
    }

    #[test]
    fn turbo_eases_to_v0_3_0s_speed() {
        for hit in sample_hits().iter().step_by(7) {
            let pace = hit.pace(BallFlight::Turbo);
            assert_eq!(pace.rate, 3.0, "{}", hit.context);
            for step in [150, 301] {
                let shown = pace.position(step) - pace.position(step - 1);
                assert!((shown - 3.0).abs() < 0.02, "{}: {shown}", hit.context);
            }
        }
    }

    #[test]
    fn the_ball_flight_setting_changes_the_next_hits_replay_and_nothing_scored() {
        let hits = BallFlight::ALL.map(|flight| {
            let mut app = seeded_app(7);
            app.world_mut().resource_mut::<PlayerSettings>().ball_flight = flight;
            swing_at(&mut app, PITCH_IDEAL_CONTACT_STEP);
            let cue = hit_cue(&app).expect("a hit");
            assert_eq!(cue.pace.rate, super::glide_rate(flight));
            // A change while the hit is shown waits for the next one.
            app.world_mut().resource_mut::<PlayerSettings>().ball_flight = flight.stepped(1);
            app.world_mut().run_schedule(FixedUpdate);
            assert_eq!(hit_cue(&app).expect("the same hit").pace, cue.pace);
            let session = app.world().resource::<GameplaySession>();
            (cue.shown, session.last_swing, session.round.score())
        });
        assert_eq!(hits[0], hits[1]);
        assert_eq!(hits[0], hits[2]);
    }

    #[test]
    fn the_spin_slows_with_the_flight() {
        let fly = Launch::new(0.0, 30.0, 130.0, 2_250.0, 0.0, false, false);
        let path = simulate_flight(&fly).expect("a hit").path;
        let spin = HitSpin::new(&fly, &path);
        let full = spin.turn(&path, 0.0, GLIDE_START_RATE);
        let half = spin.turn(&path, 30.0, 30.0 + GLIDE_START_RATE / 2.0);
        let angle = |turn: Quat| turn.to_scaled_axis().length();
        assert!((angle(half) - angle(full) / 2.0).abs() < 1e-5);
    }

    #[test]
    fn a_pause_during_a_glide_holds_the_ball_and_carries_on_from_there() {
        let [mut paused, mut played] = [(); 2].map(|()| {
            let mut app = seeded_app(7);
            swing_at(&mut app, PITCH_IDEAL_CONTACT_STEP);
            for _ in 0..40 {
                app.world_mut().run_schedule(FixedUpdate);
            }
            app
        });
        let held = ball(&paused);
        assert_eq!(held, ball(&played));
        paused.world_mut().write_message(PauseRequested);
        paused.update();
        assert_eq!(state(&paused), RoundState::Paused);
        for _ in 0..200 {
            paused.world_mut().run_schedule(FixedUpdate);
            assert_eq!(ball(&paused), held);
        }
        paused.world_mut().write_message(PauseRequested);
        paused.update();
        while state(&played) == RoundState::Result {
            for app in [&mut paused, &mut played] {
                app.world_mut().run_schedule(FixedUpdate);
            }
            assert_eq!(ball(&paused), ball(&played));
            assert_eq!(state(&paused), state(&played));
        }
    }

    #[test]
    fn the_last_hit_is_shown_to_its_end_before_the_results() {
        let mut app = started_app();
        for _ in 0..9 {
            play_pitch(&mut app, true);
            run_fixed_until(&mut app, RoundState::Ready);
        }
        let swung = swing_at(&mut app, PITCH_IDEAL_CONTACT_STEP);
        let pace = app.world().resource::<GameplaySession>().replay_pace;
        run_fixed_until(&mut app, RoundState::Complete);
        assert_eq!(
            step(&app),
            swung + pace.end_step() + RESULT_LINGER_STEPS,
            "its replay, then the time to read it"
        );
    }

    // --- Spec 010 T015: loading waits for everything to be drawn once ---

    #[test]
    fn loaded_files_wait_for_preparing_and_a_failure_does_not() {
        use super::{AssetLoadOutcome, wait_for_preparing};
        use crate::presentation::prepare::Preparing;

        let preparing = Preparing::default();
        for (outcome, expected) in [
            (AssetLoadOutcome::Ready, AssetLoadOutcome::Pending),
            (AssetLoadOutcome::Pending, AssetLoadOutcome::Pending),
            (AssetLoadOutcome::Failed, AssetLoadOutcome::Failed),
        ] {
            assert_eq!(wait_for_preparing(outcome, Some(&preparing)), expected);
            assert_eq!(wait_for_preparing(outcome, None), outcome);
        }
    }

    // --- Spec 011 T019: the drawn spin and the review for a left-handed pitcher ---

    use crate::game::pitching::mirror_axis;

    fn thrown_by(pitcher: Hand, kind: PitchType, location: Location) -> Pitch {
        let match_up = MatchUp {
            batter: Hand::Right,
            pitcher,
        };
        Pitch::for_match_up(1, Difficulty::Hard, PitchPlan { kind, location }, match_up)
    }

    #[test]
    fn a_left_handers_pitch_turns_about_the_mirrored_axis() {
        for kind in PitchType::ALL {
            let right = thrown_by(Hand::Right, kind, Location::MIDDLE);
            let left = thrown_by(Hand::Left, kind, Location::MIDDLE);
            let (axis, _) = pitch_spin_axis(kind);
            let mirrored = mirror_axis(axis);
            for elapsed in 0..=right.glove_step() + 5 {
                let spin = |pitch: &Pitch| match pitched_ball(pitch, elapsed) {
                    BallPresentation::Pitch { spin, .. } => spin,
                    other => panic!("a pitch, not {other:?}"),
                };
                let (right_spin, left_spin) = (spin(&right), spin(&left));
                let held = elapsed.min(right.glove_step());
                assert_eq!(right_spin, pitch_spin(kind, held), "{kind:?}: as before");
                let angle = right_spin.angle_between(Quat::IDENTITY);
                let expected = if angle < 1e-6 {
                    Quat::IDENTITY
                } else {
                    Quat::from_axis_angle(mirrored, pitch_spin(kind, held).to_axis_angle().1)
                };
                for probe in [Vec3::X, Vec3::Y, Vec3::Z] {
                    let apart = (left_spin * probe).distance(expected * probe);
                    assert!(apart < 1e-4, "{kind:?} at {elapsed}: {apart}");
                }
                assert!((left_spin * mirrored).distance(mirrored) < 1e-4, "{kind:?}");
            }
        }
        // Backspin and topspin keep their axis; the slider turns the other way.
        assert_eq!(mirror_axis(pitch_spin_axis(PitchType::FourSeam).0), Vec3::X);
        assert_eq!(
            mirror_axis(pitch_spin_axis(PitchType::Curveball).0),
            Vec3::NEG_X
        );
        assert_eq!(mirror_axis(pitch_spin_axis(PitchType::Slider).0), Vec3::Z);
    }

    #[test]
    fn the_review_names_where_the_pitch_really_crossed() {
        for (u, v) in [(1.3, 0.2), (-0.6, 0.5), (0.0, -1.5)] {
            let location = Location::new(u, v).expect("finite");
            for kind in [PitchType::TwoSeam, PitchType::Slider] {
                let right = PitchReview::new(&thrown_by(Hand::Right, kind, location), None);
                assert_eq!(right.location, location, "a right-hander's, as before");
                let left = PitchReview::new(&thrown_by(Hand::Left, kind, location), None);
                assert_eq!(left.location, location.mirrored(), "{kind:?} ({u}, {v})");
                assert_eq!(left.location.is_strike(), right.location.is_strike());
            }
        }
    }

    // --- Spec 012 T011: every bat plays the same (FR-003, FR-015, SC-001) ---

    use crate::platform::persistence::{
        AluminumColor, AluminumShape, BatMaterial, SkinTone, TeamColor, WoodColor,
    };

    /// Picks a bat in the settings, or the batter's colors.
    type Pick = Box<dyn Fn(&mut PlayerSettings)>;

    /// A bat as the settings hold it.
    type Bat = (BatMaterial, WoodColor, AluminumColor, AluminumShape);

    fn pick_bat((bat, wood_color, aluminum_color, aluminum_shape): Bat) -> Pick {
        Box::new(move |settings| {
            *settings = PlayerSettings {
                bat,
                wood_color,
                aluminum_color,
                aluminum_shape,
                ..*settings
            };
        })
    }

    fn pick_colors(team_color: TeamColor, skin_tone: SkinTone) -> Pick {
        Box::new(move |settings| {
            (settings.team_color, settings.skin_tone) = (team_color, skin_tone);
        })
    }

    /// All there is to see of a round: the ball at every step, every pitch and swing, and the end.
    #[derive(Debug, PartialEq)]
    struct PlayedRound {
        ball: Vec<(u64, BallPresentation)>,
        pitches: Vec<PitchReview>,
        flights: Vec<HitFlightCue>,
        swings: Vec<SwingLogEntry>,
        score: u32,
        home_runs: u32,
        longest_hit_feet: u32,
    }

    /// Plays a round in Hard from one seed, swinging early, on time and late, with loads and
    /// without, letting some pitches go, with the figures drawn. It is paused with the sixth pitch
    /// on its way, and `then` is picked there.
    fn round_played_with(pick: Pick, then: Pick) -> PlayedRound {
        use crate::presentation::figures::FiguresPlugin;
        use bevy::prelude::{Assets, Mesh, StandardMaterial};
        // Steps from the pitch's ideal contact, and how long the load was held.
        const SWINGS: [Option<(i64, Option<u64>)>; 7] = [
            Some((0, None)),
            Some((-3, Some(12))),
            None,
            Some((2, Some(60))),
            Some((0, Some(40))),
            Some((9, None)),
            Some((-6, None)),
        ];
        let mut app = build_app();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_plugins(FiguresPlugin)
            .insert_resource(FixedRoundSeed(11));
        app.world_mut().remove_resource::<PitchScript>();
        app.world_mut().resource_mut::<PlayerSettings>().difficulty = Difficulty::Hard;
        pick(&mut app.world_mut().resource_mut::<PlayerSettings>());
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();

        let mut played = PlayedRound {
            ball: Vec::new(),
            pitches: Vec::new(),
            flights: Vec::new(),
            swings: Vec::new(),
            score: 0,
            home_runs: 0,
            longest_hit_feet: 0,
        };
        for thrown in 0.. {
            assert!(thrown < 40, "the round ends");
            run_fixed_until(&mut app, RoundState::PitchInFlight);
            if thrown == 5 {
                app.world_mut().write_message(PauseRequested);
                app.update();
                assert_eq!(state(&app), RoundState::Paused);
                then(&mut app.world_mut().resource_mut::<PlayerSettings>());
                app.update();
                app.world_mut().write_message(PauseRequested);
                app.update();
                assert_eq!(state(&app), RoundState::PitchInFlight);
            }
            let launched = step(&app);
            let ideal = pitch_in_flight(&app).ideal_contact_step() as i64;
            let swing = SWINGS[thrown % SWINGS.len()]
                .map(|(offset, held)| (launched + (ideal + offset) as u64, held));
            while !matches!(state(&app), RoundState::Ready | RoundState::Complete) {
                if let Some((at, held)) = swing
                    && step(&app) == at
                    && state(&app) == RoundState::PitchInFlight
                {
                    app.world_mut().write_message(SwingRequested {
                        fixed_step: at,
                        load_started_step: held.map(|held| at - held),
                    });
                }
                app.update();
                app.world_mut().run_schedule(FixedUpdate);
                played.ball.push((step(&app), ball(&app)));
                if let Some(cue) = hit_cue(&app)
                    && played.flights.last() != Some(&cue)
                {
                    played.flights.push(cue);
                }
                if let Some(pitch) = snapshot(&app).last_pitch
                    && played.pitches.last() != Some(&pitch)
                {
                    played.pitches.push(pitch);
                }
            }
            if state(&app) == RoundState::Complete {
                break;
            }
        }
        app.update();
        let end = snapshot(&app);
        played.swings = end.swing_log;
        (played.score, played.home_runs) = (end.score, end.home_runs);
        played.longest_hit_feet = end.longest_hit_feet;
        played
    }

    #[test]
    fn one_round_is_the_same_with_every_bat_and_with_the_bat_changed_in_the_middle() {
        let default: Bat = Default::default();
        let first = round_played_with(pick_bat(default), pick_bat(default));
        assert_eq!(first.swings.len(), 10);
        let hits = first.swings.iter().filter(|swing| swing.points > 0).count();
        assert!(
            hits >= 3,
            "the round has hits to compare: {:?}",
            first.swings
        );
        assert!(first.flights.len() >= hits);
        assert!(first.pitches.len() > 10, "and pitches let go");

        let woods = WoodColor::ALL.map(|color| (BatMaterial::Wood, color, default.2, default.3));
        let metals = AluminumColor::ALL.into_iter().flat_map(|color| {
            AluminumShape::ALL.map(|shape| (BatMaterial::Aluminum, default.1, color, shape))
        });
        let red = (
            BatMaterial::Aluminum,
            default.1,
            AluminumColor::Red,
            AluminumShape::TwoPiece,
        );
        for bat in woods.into_iter().chain(metals) {
            assert!(
                round_played_with(pick_bat(bat), pick_bat(bat)) == first,
                "{bat:?}"
            );
        }
        let changed = |from, to| round_played_with(pick_bat(from), pick_bat(to));
        assert!(changed(default, red) == first, "to red metal");
        assert!(changed(red, default) == first, "to wood");
    }

    // --- Spec 013 T026: every team color and skin tone plays the same (FR-009, SC-001) ---

    #[test]
    fn one_round_is_the_same_in_every_color_and_with_both_changed_in_the_middle() {
        let (blue, light) = (TeamColor::Blue, SkinTone::Light);
        let played = |from: (TeamColor, SkinTone), to: (TeamColor, SkinTone)| {
            round_played_with(pick_colors(from.0, from.1), pick_colors(to.0, to.1))
        };
        let first = played((blue, light), (blue, light));
        assert_eq!(first.swings.len(), 10);
        assert!(first.score > 0 && first.pitches.len() > 10);
        for team in TeamColor::ALL {
            assert!(played((team, light), (team, light)) == first, "{team:?}");
        }
        for skin in SkinTone::ALL {
            assert!(played((blue, skin), (blue, skin)) == first, "{skin:?}");
        }
        let other = (TeamColor::Red, SkinTone::Dark);
        assert!(
            played((blue, light), other) == first,
            "changed while paused"
        );
        assert!(played(other, (blue, light)) == first, "and back");
    }
}
