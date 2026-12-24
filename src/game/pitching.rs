//! What the pitcher throws: the round's difficulty, the types of pitch, and where a pitch crosses
//! the plate (spec 008 data-model.md). `pitch.rs` turns a plan into a path.

use bevy::math::Vec3;

use super::hitting::{HitRng, LoadParts};
use super::pitch::PITCH_CONTACT_POSITION;

/// Half the strike zone's width and height, in scene units (spec 008 research R1). The zone is
/// centered on `PITCH_CONTACT_POSITION`.
pub const ZONE_HALF_WIDTH: f32 = 0.3;
pub const ZONE_HALF_HEIGHT: f32 = 0.4;

/// Rule steps the ideal swing moves at the zone's inner or outer edge (spec 008 research R4).
pub const LOCATION_SHIFT_STEPS: f32 = 4.0;

/// Where Starter's pitches cross, from inner to outer, all at middle height (spec 008 research R1).
const STARTER_SPOTS: [f32; 3] = [0.5, 0.0, -0.5];

/// How far from the middle Medium's pitches cross, in half zones, both ways (spec 008 research R1).
const MEDIUM_REACH: f32 = 0.92;
/// Share of Medium's pitches that are four-seam fastballs (spec 008 research R9).
const MEDIUM_FASTBALL_SHARE: f32 = 0.65;

// --- The Hard pitcher (spec 008 research R1, R9) ---

/// How far from the middle Hard's strikes cross, in half zones, both ways. An exponent under 1
/// pushes them toward the edges.
const HARD_REACH: f32 = 0.95;
const HARD_EDGE_EXPONENT: f32 = 0.7;
/// How far past the zone's edge Hard's other pitches cross, in half zones. One on the batter's side
/// is always `INNER_MISS` past it: farther in, the batter hides the ball.
const OUTSIDE_MIN: f32 = 0.3;
const OUTSIDE_MAX: f32 = 0.7;
const INNER_MISS: f32 = 0.3;
/// How often Hard throws each of `PitchType::ALL`, before it reads the player.
const HARD_WEIGHTS: [f32; PitchType::ALL.len()] = [35.0, 15.0, 20.0, 15.0, 15.0];
/// How many of the player's last swings, and chances to chase, the pitcher goes by.
const READ_SWINGS: usize = 5;
/// The fewest swings that show a habit in full; fewer count for less.
const READ_SURE_SWINGS: f32 = 3.0;
/// A swing this many steps off its ideal moment is as early or late as the pitcher reads.
const READ_FULL_STEPS: f32 = 8.0;
/// How much more often the pitcher throws slow pitches to a player who is always early, and
/// fastballs to one who is always late.
const READ_EARLY_GAIN: f32 = 1.2;
const READ_LATE_GAIN: f32 = 2.6;
/// What is left of the last pitch type's chance to come again.
const REPEAT_WEIGHT: f32 = 0.6;
const MAX_SAME_IN_A_ROW: usize = 3;
const MAX_OUTSIDE_IN_A_ROW: usize = 3;
/// The chance of a pitch outside the zone to a player who chases `CHASE_USUAL` of them, what always
/// chasing adds over never chasing, and the limits.
const OUTSIDE_CHANCE: f32 = 0.34;
const CHASE_USUAL: f32 = 0.3;
const CHASE_GAIN: f32 = 0.20;
const OUTSIDE_CHANCE_MIN: f32 = 0.30;
const OUTSIDE_CHANCE_MAX: f32 = 0.42;

/// Distance from the zone's middle, in half zones, where a pitch starts to be harder to drive: past
/// Starter's spots (spec 008 research R5).
pub const CORNER_FROM: f32 = 0.5;

/// Keeps the pitcher's draws apart from the hits' draws in a round with the same seed.
const PITCHER_SALT: u64 = 0x5049_5443_4845_5221;
/// Keeps the draws a pitch's location adds to a swing apart from the hit's own.
const SPOT_SALT: u64 = 0x5350_4F54_5350_4F54;

/// How hard a round's pitches are; fixed for the round.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Difficulty {
    #[default]
    Starter,
    Medium,
    Hard,
}

impl Difficulty {
    /// Every mode, easiest first, in the order of the variants.
    pub const ALL: [Self; 3] = [Self::Starter, Self::Medium, Self::Hard];

    /// Rule steps a four-seam fastball takes from the release to the plate (spec 014 research R7).
    pub const fn fastball_steps(self) -> u64 {
        match self {
            Difficulty::Starter => 78,
            Difficulty::Medium => 66,
            Difficulty::Hard => 54,
        }
    }

    /// Rule steps it takes from the plate on to the glove, which end how late it can be hit. They
    /// are v0.7.0's: a pitch from further back is faster on its way in, and slows to this once it
    /// is past the plate, or it would take late swings away (spec 014 FR-021).
    pub const fn fastball_glove_steps(self) -> f32 {
        match self {
            Difficulty::Starter => 15.9,
            Difficulty::Medium => 13.3,
            Difficulty::Hard => 11.9,
        }
    }

    /// The speed shown for a four-seam fastball.
    pub const fn fastball_mph(self) -> u32 {
        match self {
            Difficulty::Starter => 85,
            Difficulty::Medium => 91,
            Difficulty::Hard => 97,
        }
    }

    /// When a held load is perfect and when it is an overswing: the same for every pitch, so the
    /// load meter never gives one away (spec 008 research R7). Both follow the fastball's time, so a
    /// load begun at the same point of it is worth the same as in v0.7.0 (spec 014 research R7).
    pub const fn load_parts(self) -> LoadParts {
        let (perfect, over, of) = match self {
            Difficulty::Starter => (42, 84, 72),
            Difficulty::Medium => (36, 96, 60),
            Difficulty::Hard => (36, 96, 54),
        };
        let fastball = self.fastball_steps();
        LoadParts::new(perfect * fastball / of, over * fastball / of)
    }

    /// The mode `direction` (1 or -1) along the title's picker, wrapping around.
    pub fn stepped(self, direction: i32) -> Self {
        let count = Self::ALL.len() as i32;
        Self::ALL[(self as i32 + direction.signum()).rem_euclid(count) as usize]
    }

    pub const fn name(self) -> &'static str {
        match self {
            Difficulty::Starter => "Starter",
            Difficulty::Medium => "Medium",
            Difficulty::Hard => "Hard",
        }
    }

    /// The one line that describes the mode on the title.
    pub const fn title_line(self) -> &'static str {
        match self {
            Difficulty::Starter => "One speed, three spots",
            Difficulty::Medium => "Faster, with off-speed pitches",
            Difficulty::Hard => "Fastest, and some miss the zone",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PitchType {
    FourSeam,
    TwoSeam,
    Slider,
    Changeup,
    Curveball,
}

impl PitchType {
    pub const ALL: [Self; 5] = [
        Self::FourSeam,
        Self::TwoSeam,
        Self::Slider,
        Self::Changeup,
        Self::Curveball,
    ];
    /// What Medium mixes in with the four-seam fastball, equally often.
    const OTHERS: [Self; 4] = [Self::TwoSeam, Self::Slider, Self::Changeup, Self::Curveball];

    const fn is_fastball(self) -> bool {
        matches!(self, PitchType::FourSeam | PitchType::TwoSeam)
    }

    /// Slow enough to beat a swing that is out in front.
    const fn is_slow(self) -> bool {
        matches!(self, PitchType::Changeup | PitchType::Curveball)
    }

    /// The name shown once the pitch is over.
    pub const fn name(self) -> &'static str {
        match self {
            PitchType::FourSeam => "Four-seam fastball",
            PitchType::TwoSeam => "Two-seam fastball",
            PitchType::Slider => "Slider",
            PitchType::Changeup => "Changeup",
            PitchType::Curveball => "Curveball",
        }
    }

    /// Speed as a share of the mode's four-seam fastball (spec 008 research R2).
    pub const fn speed_ratio(self) -> f32 {
        match self {
            PitchType::FourSeam => 1.0,
            PitchType::TwoSeam => 0.97,
            PitchType::Slider => 0.88,
            PitchType::Changeup => 0.84,
            PitchType::Curveball => 0.78,
        }
    }

    /// How far the pitch breaks off a straight line by the time it is at the plate, in scene
    /// units: +X toward a right-handed batter, -Y down (spec 008 research R2).
    pub const fn bend(self) -> Vec3 {
        match self {
            PitchType::FourSeam => Vec3::ZERO,
            PitchType::TwoSeam => Vec3::new(0.35, -0.15, 0.0),
            PitchType::Slider => Vec3::new(-0.60, -0.30, 0.0),
            PitchType::Changeup => Vec3::new(0.15, -0.60, 0.0),
            PitchType::Curveball => Vec3::new(0.0, -2.00, 0.0),
        }
    }
}

/// Where a pitch crosses the plate, measured in half zones from the middle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Location {
    u: f32,
    v: f32,
}

impl Location {
    pub const MIDDLE: Self = Self { u: 0.0, v: 0.0 };

    /// `u` is +1 at the inner edge (the right-handed batter's side) and -1 at the outer edge; `v`
    /// is +1 at the top and -1 at the bottom. `None` unless both are finite.
    pub fn new(u: f32, v: f32) -> Option<Self> {
        (u.is_finite() && v.is_finite()).then_some(Self { u, v })
    }

    pub fn u(self) -> f32 {
        self.u
    }

    pub fn v(self) -> f32 {
        self.v
    }

    /// Whether the ball's center crosses inside the zone, its edges included.
    pub fn is_strike(self) -> bool {
        self.u.abs() <= 1.0 && self.v.abs() <= 1.0
    }

    /// How far past the zone's nearest edge the pitch crosses, in half zones; 0 for a strike.
    pub fn outside(self) -> f32 {
        (self.u.abs().max(self.v.abs()) - 1.0).max(0.0)
    }

    /// The scene point the pitch crosses the plate at.
    pub fn target(self) -> Vec3 {
        PITCH_CONTACT_POSITION + Vec3::new(ZONE_HALF_WIDTH * self.u, ZONE_HALF_HEIGHT * self.v, 0.0)
    }

    /// Rule steps the ideal swing moves from the moment the ball is at the plate: sooner for an
    /// inner pitch, later for an outer one, and no further past the zone's edges.
    pub fn ideal_shift(self) -> i64 {
        -(LOCATION_SHIFT_STEPS * self.u.clamp(-1.0, 1.0)).round() as i64
    }

    /// The same place across the pitch line: inside and outside swap, the height stays (spec 011).
    pub fn mirrored(self) -> Self {
        Self {
            u: -self.u,
            v: self.v,
        }
    }

    /// How close the pitch is to a corner of the zone: 0 within `CORNER_FROM` of the middle, rising
    /// smoothly to 1 at a corner and past it (spec 008 research R5).
    pub fn corner(self) -> f32 {
        let from_middle = self.u.hypot(self.v);
        let t = (from_middle - CORNER_FROM) / (std::f32::consts::SQRT_2 - CORNER_FROM);
        let t = t.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }
}

/// A point mirrored across the pitch line, x = 0 (spec 011 contracts/mirror-rules.md `Terms`).
pub fn mirror_point(point: Vec3) -> Vec3 {
    Vec3::new(-point.x, point.y, point.z)
}

/// A turning axis mirrored across the pitch line: a mirror turns things the other way, so the
/// components in the mirror's plane flip and the one across it stays.
pub fn mirror_axis(axis: Vec3) -> Vec3 {
    Vec3::new(axis.x, -axis.y, -axis.z)
}

/// The hand a batter bats or a pitcher throws with (spec 011 data-model.md `Hand`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Hand {
    #[default]
    Right,
    Left,
}

impl Hand {
    /// The Settings row's order; Left/Right wrap around.
    pub const ALL: [Self; 2] = [Self::Right, Self::Left];

    /// The factor on x that takes right-handed terms to this hand's: +1 for right, -1 for left.
    pub const fn sign(self) -> f32 {
        match self {
            Hand::Right => 1.0,
            Hand::Left => -1.0,
        }
    }

    pub fn stepped(self, direction: i32) -> Self {
        let count = Self::ALL.len() as i32;
        Self::ALL[(self as i32 + direction.signum()).rem_euclid(count) as usize]
    }

    pub const fn name(self) -> &'static str {
        match self {
            Hand::Right => "Right",
            Hand::Left => "Left",
        }
    }

    /// `point` taken between right-handed terms and this hand's: untouched for a right hand, bit for
    /// bit, and mirrored for a left one. The mirror is its own inverse, so this goes both ways.
    pub fn point(self, point: Vec3) -> Vec3 {
        match self {
            Hand::Right => point,
            Hand::Left => mirror_point(point),
        }
    }

    /// A turning axis taken between right-handed terms and this hand's, as `point` is.
    pub fn axis(self, axis: Vec3) -> Vec3 {
        match self {
            Hand::Right => axis,
            Hand::Left => mirror_axis(axis),
        }
    }

    /// A location taken between right-handed terms and this hand's, as `point` is.
    pub fn location(self, location: Location) -> Location {
        match self {
            Hand::Right => location,
            Hand::Left => location.mirrored(),
        }
    }
}

/// The two hands of a round, fixed from its start to its end (spec 011 data-model.md `Match-up`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MatchUp {
    /// Where the batter stands, the pull side, and which side of the plate is inside.
    pub batter: Hand,
    /// The throwing arm, and which way each pitch breaks.
    pub pitcher: Hand,
}

impl MatchUp {
    /// Every round before spec 011.
    pub const RIGHT_AGAINST_RIGHT: Self = Self {
        batter: Hand::Right,
        pitcher: Hand::Right,
    };

    /// Whether both bat and throw with the same hand. A pitch's side as the batter sees it flips
    /// when they differ.
    pub fn same_hands(self) -> bool {
        self.batter == self.pitcher
    }
}

/// What the pitcher decided to throw.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PitchPlan {
    pub kind: PitchType,
    pub location: Location,
}

impl PitchPlan {
    /// In Starter, the one pitch thrown before spec 008.
    pub const MIDDLE_FASTBALL: Self = Self {
        kind: PitchType::FourSeam,
        location: Location::MIDDLE,
    };
}

/// The random stream behind one pitch: from the round's seed and the pitches thrown before it, so
/// neither swings nor the hits' draws change what is thrown.
pub fn pitch_rng(round_seed: u64, pitches_thrown: u32) -> HitRng {
    HitRng::for_pitch(round_seed ^ PITCHER_SALT, u64::from(pitches_thrown))
}

/// The random stream for what a pitch's location adds to swing `swing_number` (1 to 10). Apart from
/// the hit's own stream, so that one keeps the draws it had before spec 008.
pub fn spot_rng(round_seed: u64, swing_number: u64) -> HitRng {
    HitRng::for_pitch(round_seed ^ SPOT_SALT, swing_number)
}

/// What the Hard pitcher remembers of this round (spec 008 data-model.md `PitcherRead`). Every list
/// is oldest first.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct PitcherRead {
    /// The last pitches' types, and whether each was outside the zone.
    kinds: Vec<PitchType>,
    outside: Vec<bool>,
    /// How early (to -1) or late (to +1) each of the player's last swings was.
    timing: Vec<f32>,
    /// Whether the player swung at each of the last pitches outside the zone.
    chases: Vec<bool>,
}

/// Adds `latest` to a list that keeps only its last `most` entries.
fn remember<T>(list: &mut Vec<T>, latest: T, most: usize) {
    if list.len() == most {
        list.remove(0);
    }
    list.push(latest);
}

impl PitcherRead {
    /// Remembers a pitch that just ended: `swing` is the swing's offset from its ideal step, in rule
    /// steps, or `None` for a pitch let go.
    pub fn record(&mut self, plan: PitchPlan, swing: Option<i64>) {
        let outside = !plan.location.is_strike();
        remember(&mut self.kinds, plan.kind, MAX_SAME_IN_A_ROW);
        remember(&mut self.outside, outside, MAX_OUTSIDE_IN_A_ROW);
        if let Some(offset) = swing {
            let timing = (offset as f32 / READ_FULL_STEPS).clamp(-1.0, 1.0);
            remember(&mut self.timing, timing, READ_SWINGS);
        }
        if outside {
            remember(&mut self.chases, swing.is_some(), READ_SWINGS);
        }
    }

    /// The player's habit: -1 for always early, +1 for always late, and near 0 until there are a
    /// few swings to go by.
    fn habit(&self) -> f32 {
        self.timing.iter().sum::<f32>() / (self.timing.len() as f32).max(READ_SURE_SWINGS)
    }

    /// How likely the pitcher is to throw `kind` next, against the other types.
    fn weight(&self, kind: PitchType) -> f32 {
        let habit = self.habit();
        let mut weight = HARD_WEIGHTS[kind as usize];
        if kind.is_slow() {
            weight *= 1.0 + READ_EARLY_GAIN * (-habit).max(0.0);
        }
        if kind.is_fastball() {
            weight *= 1.0 + READ_LATE_GAIN * habit.max(0.0);
        }
        if self.kinds.len() == MAX_SAME_IN_A_ROW && self.kinds.iter().all(|&last| last == kind) {
            0.0
        } else if self.kinds.last() == Some(&kind) {
            weight * REPEAT_WEIGHT
        } else {
            weight
        }
    }

    /// The next pitch's type, by `draw`.
    fn next_kind(&self, draw: f32) -> PitchType {
        let weights = PitchType::ALL.map(|kind| self.weight(kind));
        let mut left = draw * weights.iter().sum::<f32>();
        for (kind, weight) in PitchType::ALL.into_iter().zip(weights) {
            if left < weight {
                return kind;
            }
            left -= weight;
        }
        // Only rounding in the sum gets here.
        PitchType::Slider
    }

    /// The chance that the next pitch misses the zone.
    fn outside_chance(&self) -> f32 {
        if self.outside.len() == MAX_OUTSIDE_IN_A_ROW && self.outside.iter().all(|&out| out) {
            return 0.0;
        }
        let chased = if self.chases.is_empty() {
            CHASE_USUAL
        } else {
            let chased = self.chases.iter().filter(|&&chased| chased).count();
            chased as f32 / self.chases.len() as f32
        };
        (OUTSIDE_CHANCE + CHASE_GAIN * (chased - CHASE_USUAL))
            .clamp(OUTSIDE_CHANCE_MIN, OUTSIDE_CHANCE_MAX)
    }
}

/// Where a Hard strike crosses on one axis, from `draw`: anywhere in the zone, more often near its
/// edges.
fn hard_strike(draw: f32) -> f32 {
    let even = 2.0 * draw - 1.0;
    HARD_REACH * even.abs().powf(HARD_EDGE_EXPONENT).copysign(even)
}

/// Where a Hard pitch of `kind` that misses the zone crosses: off the side that suits its break.
/// `side` picks among a four-seam's three, `past` how far it misses and `along` where on that edge.
fn hard_miss(kind: PitchType, past: f32, along: f32, side: f32) -> Location {
    let past = 1.0 + OUTSIDE_MIN + (OUTSIDE_MAX - OUTSIDE_MIN) * past;
    let along = hard_strike(along);
    let away = Location { u: -past, v: along };
    let inside = Location {
        u: 1.0 + INNER_MISS,
        v: along,
    };
    let high = Location { u: along, v: past };
    let low = Location { u: along, v: -past };
    match kind {
        PitchType::FourSeam if side < 1.0 / 3.0 => high,
        PitchType::FourSeam if side < 2.0 / 3.0 => inside,
        PitchType::FourSeam | PitchType::Slider => away,
        PitchType::TwoSeam => inside,
        PitchType::Changeup | PitchType::Curveball => low,
    }
}

/// The pitcher's next pitch. Draws in a fixed order (contracts/pitch-model.md `Draw order`). Only
/// Hard goes by `read`.
pub fn choose(difficulty: Difficulty, read: &PitcherRead, rng: &mut HitRng) -> PitchPlan {
    match difficulty {
        Difficulty::Starter => {
            let spot = (rng.uniform() * STARTER_SPOTS.len() as f32) as usize;
            PitchPlan {
                kind: PitchType::FourSeam,
                location: Location {
                    u: STARTER_SPOTS[spot.min(STARTER_SPOTS.len() - 1)],
                    v: 0.0,
                },
            }
        }
        Difficulty::Medium => {
            let fastball = rng.uniform() < MEDIUM_FASTBALL_SHARE;
            let other = (rng.uniform() * PitchType::OTHERS.len() as f32) as usize;
            let mut across = || MEDIUM_REACH * (2.0 * rng.uniform() - 1.0);
            let location = Location {
                u: across(),
                v: across(),
            };
            PitchPlan {
                kind: if fastball {
                    PitchType::FourSeam
                } else {
                    PitchType::OTHERS[other.min(PitchType::OTHERS.len() - 1)]
                },
                location,
            }
        }
        Difficulty::Hard => {
            let kind = read.next_kind(rng.uniform());
            let outside = rng.uniform() < read.outside_chance();
            let [first, second, third] = std::array::from_fn(|_| rng.uniform());
            PitchPlan {
                kind,
                location: if outside {
                    hard_miss(kind, first, second, third)
                } else {
                    Location {
                        u: hard_strike(first),
                        v: hard_strike(second),
                    }
                },
            }
        }
    }
}

/// Where Hard's pitches of `kind` miss the zone (spec 008 research R1): a grid over every place the
/// pitcher can pick, its edges included.
#[cfg(test)]
pub(crate) fn places_outside(kind: PitchType) -> Vec<Location> {
    const ACROSS: [f32; 5] = [-0.95, -0.5, 0.0, 0.5, 0.95];
    let past = [1.3, 1.5, 1.7];
    let away = past.map(|u| ACROSS.map(|v| Location { u: -u, v }));
    let low = past.map(|v| ACROSS.map(|u| Location { u, v: -v }));
    let high = past.map(|v| ACROSS.map(|u| Location { u, v }));
    let inside = ACROSS.map(|v| Location { u: 1.3, v });
    match kind {
        PitchType::FourSeam => [away.concat(), high.concat(), inside.to_vec()].concat(),
        PitchType::TwoSeam => inside.to_vec(),
        PitchType::Slider => away.concat(),
        PitchType::Changeup | PitchType::Curveball => low.concat(),
    }
}

#[cfg(test)]
mod tests {
    use bevy::math::Vec3;

    use super::{
        Difficulty, Location, PitchPlan, PitchType, PitcherRead, choose, pitch_rng, places_outside,
    };
    use crate::game::hitting::HitRng;
    use crate::game::pitch::{PITCH_CONTACT_POSITION, Pitch};

    fn at(u: f32, v: f32) -> Location {
        Location::new(u, v).expect("finite")
    }

    #[test]
    fn the_middle_is_the_pitch_thrown_before_spec_008() {
        assert_eq!(PitchPlan::MIDDLE_FASTBALL.kind, PitchType::FourSeam);
        let middle = PitchPlan::MIDDLE_FASTBALL.location;
        assert_eq!(middle, Location::MIDDLE);
        assert_eq!(middle.target(), PITCH_CONTACT_POSITION, "bit for bit");
        assert_eq!(middle.ideal_shift(), 0);
        assert!(middle.is_strike());
        assert_eq!(Difficulty::default(), Difficulty::Starter);
        assert_eq!(Difficulty::Starter.fastball_mph(), 85);
    }

    #[test]
    fn modes_are_listed_in_order_and_step_around() {
        for (index, difficulty) in Difficulty::ALL.into_iter().enumerate() {
            assert_eq!(difficulty as usize, index);
            assert_eq!(difficulty.stepped(1).stepped(-1), difficulty);
        }
        assert_eq!(Difficulty::Starter.stepped(1), Difficulty::Medium);
        let last = Difficulty::ALL[Difficulty::ALL.len() - 1];
        assert_eq!(last.stepped(1), Difficulty::Starter);
        assert_eq!(Difficulty::Starter.stepped(-1), last);
    }

    #[test]
    fn locations_map_to_the_zone_and_the_ideal_swing() {
        // (u, v, target across, target height, ideal shift)
        for (u, v, x, y, shift) in [
            (1.0, 0.0, 0.3, 1.1, -4),
            (-1.0, 0.0, -0.3, 1.1, 4),
            (0.0, 1.0, 0.0, 1.5, 0),
            (0.0, -1.0, 0.0, 0.7, 0),
            // Starter's three spots.
            (0.5, 0.0, 0.15, 1.1, -2),
            (0.0, 0.0, 0.0, 1.1, 0),
            (-0.5, 0.0, -0.15, 1.1, 2),
        ] {
            let location = at(u, v);
            let expected = Vec3::new(x, y, PITCH_CONTACT_POSITION.z);
            assert!(
                location.target().distance(expected) < 1e-6,
                "({u}, {v}): {}",
                location.target()
            );
            assert_eq!(location.ideal_shift(), shift, "({u}, {v})");
            assert!(location.is_strike(), "({u}, {v}): the edges are strikes");
        }
    }

    #[test]
    fn past_the_edges_is_outside_and_shifts_no_further() {
        for (u, v) in [(1.3, 0.0), (-1.7, 0.0), (0.0, 1.3), (0.5, -1.3)] {
            assert!(!at(u, v).is_strike(), "({u}, {v})");
        }
        assert_eq!(at(1.7, 0.0).ideal_shift(), -4);
        assert_eq!(at(-1.7, 0.0).ideal_shift(), 4);
    }

    #[test]
    fn a_location_must_be_finite() {
        assert!(Location::new(f32::NAN, 0.0).is_none());
        assert!(Location::new(0.0, f32::INFINITY).is_none());
    }

    // --- Spec 008 T014: what the Starter pitcher throws ---

    #[test]
    fn starter_throws_fastballs_evenly_over_three_spots() {
        let mut thrown = [0_u32; 3];
        for seed in 0..500_u64 {
            for pitch in 0..20 {
                let plan = choose(
                    Difficulty::Starter,
                    &PitcherRead::default(),
                    &mut pitch_rng(seed, pitch),
                );
                assert_eq!(plan.kind, PitchType::FourSeam);
                assert!(plan.location.is_strike());
                assert_eq!(plan.location.v(), 0.0, "middle height");
                let spot = [0.0, 0.5, -0.5]
                    .iter()
                    .position(|&u| u == plan.location.u())
                    .expect("one of the three spots");
                thrown[spot] += 1;
                let pitch = Pitch::new(1, Difficulty::Starter, plan);
                let fastball = Difficulty::Starter.fastball_steps();
                assert_eq!(pitch.plate_step(), fastball, "one speed at every spot");
            }
        }
        assert_eq!(thrown.iter().sum::<u32>(), 10_000);
        for count in thrown {
            assert!(count >= 2_500, "each spot at least 25%: {thrown:?}");
        }
    }

    // --- Spec 008 T034: what the Medium pitcher throws ---

    #[test]
    fn medium_mixes_its_pitches_over_the_whole_zone() {
        let mut types = [0_u32; PitchType::ALL.len()];
        let mut ninths = [0_u32; 9];
        for seed in 0..500_u64 {
            for pitch in 0..20 {
                let plan = choose(
                    Difficulty::Medium,
                    &PitcherRead::default(),
                    &mut pitch_rng(seed, pitch),
                );
                assert!(plan.location.is_strike(), "{plan:?}");
                types[PitchType::ALL
                    .iter()
                    .position(|&kind| kind == plan.kind)
                    .expect("a listed type")] += 1;
                let third = |across: f32| ((across + 1.0) * 1.5) as usize;
                ninths[third(plan.location.u()) + 3 * third(plan.location.v())] += 1;
            }
        }
        assert_eq!(PitchType::ALL[0], PitchType::FourSeam);
        assert!((6_000..=7_000).contains(&types[0]), "fastballs: {types:?}");
        for count in &types[1..] {
            assert!(*count >= 500, "each other type at least 5%: {types:?}");
        }
        for count in ninths {
            assert!(count >= 500, "each ninth at least 5%: {ninths:?}");
        }
    }

    #[test]
    fn corner_is_zero_over_the_middle_and_one_in_the_corners() {
        for u in [-0.5, 0.0, 0.5] {
            assert_eq!(at(u, 0.0).corner(), 0.0, "Starter's spots lose nothing");
        }
        for (u, v) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
            assert!((at(u, v).corner() - 1.0).abs() < 1e-6, "({u}, {v})");
        }
        let toward_the_corner: Vec<f32> = (0..=20)
            .map(|step| at(step as f32 / 20.0, step as f32 / 20.0).corner())
            .collect();
        for pair in toward_the_corner.windows(2) {
            let rise = pair[1] - pair[0];
            assert!((0.0..0.15).contains(&rise), "{toward_the_corner:?}");
        }
        assert!(at(1.7, 1.7).corner() <= 1.0, "no further past the corner");
    }

    #[test]
    fn the_same_seed_and_pitch_count_give_the_same_pitch() {
        let round = |difficulty, seed| -> Vec<PitchPlan> {
            (0..30)
                .map(|pitch| {
                    choose(
                        difficulty,
                        &PitcherRead::default(),
                        &mut pitch_rng(seed, pitch),
                    )
                })
                .collect()
        };
        for difficulty in Difficulty::ALL {
            for seed in 0..50 {
                assert_eq!(round(difficulty, seed), round(difficulty, seed), "{seed}");
            }
            assert_ne!(round(difficulty, 1), round(difficulty, 2), "another round");
        }
    }

    #[test]
    fn the_pitchers_stream_is_not_the_hitting_stream() {
        for (seed, pitch) in [(0, 0), (7, 1), (0xC0FFEE, 9)] {
            assert_ne!(
                pitch_rng(seed, pitch).next_u64(),
                HitRng::for_pitch(seed, u64::from(pitch)).next_u64()
            );
        }
    }

    // --- Spec 008 T055: what the Hard pitcher throws (FR-018 to FR-020) ---

    /// A simulated player: how many steps from the ideal moment it swings, give or take one, and
    /// how often it swings at pitches outside the zone. It swings at four strikes in five.
    #[derive(Clone, Copy)]
    struct Habit {
        offset: i64,
        chases: f32,
    }

    const ON_TIME: Habit = Habit {
        offset: 0,
        chases: 0.35,
    };
    const EARLY: Habit = Habit {
        offset: -9,
        ..ON_TIME
    };
    const LATE: Habit = Habit {
        offset: 9,
        ..ON_TIME
    };
    const CHASER: Habit = Habit {
        chases: 1.0,
        ..ON_TIME
    };
    const PATIENT: Habit = Habit {
        chases: 0.0,
        ..ON_TIME
    };

    /// The pitches of one Hard round, up to the tenth swing.
    fn hard_round(seed: u64, habit: Habit) -> Vec<PitchPlan> {
        let (mut read, mut plans, mut swings) = (PitcherRead::default(), Vec::new(), 0);
        while swings < 10 {
            let thrown = plans.len() as u32;
            let plan = choose(Difficulty::Hard, &read, &mut pitch_rng(seed, thrown));
            let mut player = HitRng::for_pitch(!seed, u64::from(thrown));
            let swings_at = if plan.location.is_strike() {
                0.8
            } else {
                habit.chases
            };
            let swung = player.uniform() < swings_at;
            let offset = habit.offset + (player.uniform() * 3.0) as i64 - 1;
            read.record(plan, swung.then_some(offset));
            swings += u32::from(swung);
            plans.push(plan);
        }
        plans
    }

    fn hard_rounds(habit: Habit) -> Vec<Vec<PitchPlan>> {
        (0..1_000).map(|seed| hard_round(seed, habit)).collect()
    }

    /// The share of every pitch in `rounds` that `test` holds for.
    fn share(rounds: &[Vec<PitchPlan>], test: impl Fn(&PitchPlan) -> bool) -> f32 {
        let pitches: Vec<_> = rounds.iter().flatten().collect();
        pitches.iter().filter(|plan| test(plan)).count() as f32 / pitches.len() as f32
    }

    fn is_outside(plan: &PitchPlan) -> bool {
        !plan.location.is_strike()
    }

    fn is_slow(plan: &PitchPlan) -> bool {
        matches!(plan.kind, PitchType::Changeup | PitchType::Curveball)
    }

    fn is_fastball(plan: &PitchPlan) -> bool {
        matches!(plan.kind, PitchType::FourSeam | PitchType::TwoSeam)
    }

    /// The longest run of neighbours in `round` that `same` holds for.
    fn longest_run(round: &[PitchPlan], same: impl Fn(&PitchPlan, &PitchPlan) -> bool) -> usize {
        round.chunk_by(same).map(<[_]>::len).max().unwrap_or(0)
    }

    #[test]
    fn hard_misses_the_zone_about_a_third_of_the_time_and_never_four_times_running() {
        for habit in [ON_TIME, EARLY, LATE, CHASER, PATIENT] {
            let rounds = hard_rounds(habit);
            let outside = share(&rounds, is_outside);
            assert!((0.25..=0.40).contains(&outside), "{outside}");
            for round in &rounds {
                let balls: Vec<_> = round
                    .chunk_by(|a, b| is_outside(a) == is_outside(b))
                    .filter(|run| is_outside(&run[0]))
                    .map(<[_]>::len)
                    .collect();
                assert!(balls.iter().all(|&run| run <= 3), "{balls:?}");
                assert!(longest_run(round, |a, b| a.kind == b.kind) <= 3);
            }
        }
    }

    #[test]
    fn hard_can_open_with_anything_and_never_settles_on_one_pitch() {
        let rounds = hard_rounds(ON_TIME);
        let firsts: Vec<_> = rounds.iter().map(|round| round[0]).collect();
        assert!(firsts.iter().any(is_outside) && !firsts.iter().all(is_outside));
        for kind in PitchType::ALL {
            let first = firsts.iter().filter(|plan| plan.kind == kind).count();
            assert!(first >= 50, "{kind:?} opened {first} of 1,000 rounds");
        }
        // Even against the strongest habits, every type keeps coming.
        for habit in [EARLY, LATE] {
            let rounds = hard_rounds(habit);
            for kind in PitchType::ALL {
                let thrown = share(&rounds, |plan| plan.kind == kind);
                assert!((0.05..=0.60).contains(&thrown), "{kind:?}: {thrown}");
            }
        }
    }

    #[test]
    fn hards_strikes_cover_the_zone_and_its_misses_suit_the_pitch() {
        let rounds = hard_rounds(ON_TIME);
        let strikes: Vec<_> = rounds.iter().flatten().filter(|p| !is_outside(p)).collect();
        let mut ninths = [0_u32; 9];
        for plan in &strikes {
            let (u, v) = (plan.location.u(), plan.location.v());
            assert!(u.abs() <= 0.95 && v.abs() <= 0.95, "{plan:?}");
            let third = |across: f32| ((across + 1.0) * 1.5) as usize;
            ninths[third(u) + 3 * third(v)] += 1;
        }
        for count in ninths {
            let share = count as f32 / strikes.len() as f32;
            // Hard aims for the edges, so the middle gets the fewest.
            assert!(share >= 0.04, "each ninth at least 4%: {ninths:?}");
        }
        for plan in rounds.iter().flatten().filter(|plan| is_outside(plan)) {
            let (u, v, out) = (
                plan.location.u(),
                plan.location.v(),
                plan.location.outside(),
            );
            assert!((0.299..=0.701).contains(&out), "{plan:?}");
            let (inside, away) = (u >= 1.0, u <= -1.0);
            let (high, low) = (v >= 1.0, v <= -1.0);
            assert_eq!(
                [inside, away, high, low]
                    .iter()
                    .filter(|&&past| past)
                    .count(),
                1,
                "past one edge only: {plan:?}"
            );
            if inside {
                assert!(out < 0.301, "never farther in: {plan:?}");
            }
            assert!(
                match plan.kind {
                    PitchType::FourSeam => !low,
                    PitchType::TwoSeam => inside,
                    PitchType::Slider => away,
                    PitchType::Changeup | PitchType::Curveball => low,
                },
                "{plan:?}"
            );
            // The grid the path, view and figure tests check covers it.
            let grid = places_outside(plan.kind);
            assert!(
                grid.iter().any(|place| {
                    (place.u() - u).abs() <= 0.251 && (place.v() - v).abs() <= 0.251
                }),
                "{plan:?}"
            );
        }
    }

    #[test]
    fn hard_reacts_to_early_late_and_chasing_swings() {
        let on_time = hard_rounds(ON_TIME);
        let (slow, fast) = (share(&on_time, is_slow), share(&on_time, is_fastball));
        let against_early = share(&hard_rounds(EARLY), is_slow);
        assert!(
            against_early >= 1.3 * slow,
            "slow pitches: {against_early} against early, {slow} on time"
        );
        let against_late = share(&hard_rounds(LATE), is_fastball);
        assert!(
            against_late >= 1.3 * fast,
            "fastballs: {against_late} against late, {fast} on time"
        );
        let chased = share(&hard_rounds(CHASER), is_outside);
        let laid_off = share(&hard_rounds(PATIENT), is_outside);
        assert!(chased > laid_off + 0.03, "{chased} against {laid_off}");
    }

    #[test]
    fn the_same_hard_round_is_thrown_to_the_same_swings() {
        for seed in 0..50 {
            assert_eq!(hard_round(seed, EARLY), hard_round(seed, EARLY));
        }
        assert_ne!(hard_round(1, EARLY), hard_round(2, EARLY), "another round");
        assert_ne!(
            (0..50)
                .map(|seed| hard_round(seed, EARLY))
                .collect::<Vec<_>>(),
            (0..50)
                .map(|seed| hard_round(seed, LATE))
                .collect::<Vec<_>>(),
            "other swings"
        );
    }

    // --- Spec 011 T002: the hands and the mirror (data-model.md, contracts/mirror-rules.md) ---

    use super::{Hand, MatchUp, mirror_axis, mirror_point};

    #[test]
    fn both_hands_are_right_by_default() {
        assert_eq!(Hand::default(), Hand::Right);
        assert_eq!(
            MatchUp::default(),
            MatchUp {
                batter: Hand::Right,
                pitcher: Hand::Right,
            }
        );
        assert_eq!(MatchUp::RIGHT_AGAINST_RIGHT, MatchUp::default());
        assert!(MatchUp::default().same_hands());
        let crossed = MatchUp {
            batter: Hand::Left,
            pitcher: Hand::Right,
        };
        assert!(!crossed.same_hands());
    }

    #[test]
    fn a_hands_sign_is_plus_one_for_right_and_minus_one_for_left() {
        assert_eq!(Hand::Right.sign(), 1.0);
        assert_eq!(Hand::Left.sign(), -1.0);
        for hand in Hand::ALL {
            assert_eq!(hand.stepped(1).stepped(-1), hand, "{hand:?}");
            assert_ne!(
                hand.stepped(1),
                hand,
                "{hand:?}: two values, so a step changes it"
            );
        }
        assert_eq!(Hand::Right.name(), "Right");
        assert_eq!(Hand::Left.name(), "Left");
    }

    #[test]
    fn a_mirror_twice_is_no_change() {
        let points = [
            Vec3::new(0.3, 1.1, -0.2),
            Vec3::new(-28.0, 4.5, 3.0),
            Vec3::new(0.0, 2.0, 22.5),
            Vec3::new(-0.0, 0.12, -2.75),
        ];
        for point in points {
            let mirrored = mirror_point(point);
            assert_eq!(mirrored, Vec3::new(-point.x, point.y, point.z), "{point}");
            assert_eq!(mirror_point(mirrored), point, "{point}");
            let axis = mirror_axis(point);
            assert_eq!(axis, Vec3::new(point.x, -point.y, -point.z), "{point}");
            assert_eq!(mirror_axis(axis), point, "{point}");
            // A right hand leaves both untouched, bit for bit.
            assert_eq!(Hand::Right.point(point), point, "{point}");
            assert_eq!(Hand::Right.axis(point), point, "{point}");
            assert_eq!(Hand::Left.point(point), mirrored, "{point}");
            assert_eq!(Hand::Left.axis(point), axis, "{point}");
        }
        for (u, v) in [(1.0, 0.0), (-0.5, 0.25), (1.3, -1.7), (0.0, 0.0)] {
            let location = at(u, v);
            let mirrored = location.mirrored();
            assert_eq!((mirrored.u(), mirrored.v()), (-u, v), "({u}, {v})");
            assert_eq!(mirrored.mirrored(), location, "({u}, {v})");
            assert_eq!(Hand::Right.location(location), location, "({u}, {v})");
            assert_eq!(Hand::Left.location(location), mirrored, "({u}, {v})");
            assert_eq!(
                mirrored.target(),
                mirror_point(location.target()),
                "({u}, {v}): the pitch line is x = 0"
            );
        }
    }
}
