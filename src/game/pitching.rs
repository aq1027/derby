//! What the pitcher throws: the round's difficulty, the types of pitch, and where a pitch crosses
//! the plate (spec 008 data-model.md). `pitch.rs` turns a plan into a path.

use bevy::math::Vec3;

use super::hitting::HitRng;
use super::pitch::PITCH_CONTACT_POSITION;

/// Half the strike zone's width and height, in scene units (spec 008 research R1). The zone is
/// centered on `PITCH_CONTACT_POSITION`.
pub const ZONE_HALF_WIDTH: f32 = 0.3;
pub const ZONE_HALF_HEIGHT: f32 = 0.4;

/// Rule steps the ideal swing moves at the zone's inner or outer edge (spec 008 research R4).
pub const LOCATION_SHIFT_STEPS: f32 = 4.0;

/// Where Starter's pitches cross, from inner to outer, all at middle height (spec 008 research R1).
const STARTER_SPOTS: [f32; 3] = [0.5, 0.0, -0.5];

/// Keeps the pitcher's draws apart from the hits' draws in a round with the same seed.
const PITCHER_SALT: u64 = 0x5049_5443_4845_5221;

/// How hard a round's pitches are; fixed for the round.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Difficulty {
    #[default]
    Starter,
}

impl Difficulty {
    /// Rule steps a four-seam fastball takes from the release to the plate.
    pub const fn fastball_steps(self) -> u64 {
        match self {
            Difficulty::Starter => 72,
        }
    }

    /// The speed shown for a four-seam fastball.
    pub const fn fastball_mph(self) -> u32 {
        match self {
            Difficulty::Starter => 85,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Difficulty::Starter => "Starter",
        }
    }

    /// The one line that describes the mode on the title.
    pub const fn title_line(self) -> &'static str {
        match self {
            Difficulty::Starter => "One speed, three spots",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PitchType {
    FourSeam,
}

impl PitchType {
    /// The name shown once the pitch is over.
    pub const fn name(self) -> &'static str {
        match self {
            PitchType::FourSeam => "Four-seam fastball",
        }
    }

    /// Speed as a share of the mode's four-seam fastball (spec 008 research R2).
    pub const fn speed_ratio(self) -> f32 {
        match self {
            PitchType::FourSeam => 1.0,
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

    /// The scene point the pitch crosses the plate at.
    pub fn target(self) -> Vec3 {
        PITCH_CONTACT_POSITION + Vec3::new(ZONE_HALF_WIDTH * self.u, ZONE_HALF_HEIGHT * self.v, 0.0)
    }

    /// Rule steps the ideal swing moves from the moment the ball is at the plate: sooner for an
    /// inner pitch, later for an outer one, and no further past the zone's edges.
    pub fn ideal_shift(self) -> i64 {
        -(LOCATION_SHIFT_STEPS * self.u.clamp(-1.0, 1.0)).round() as i64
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

/// The pitcher's next pitch. Draws in a fixed order (contracts/pitch-model.md `Draw order`).
pub fn choose(difficulty: Difficulty, rng: &mut HitRng) -> PitchPlan {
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
    }
}

#[cfg(test)]
mod tests {
    use bevy::math::Vec3;

    use super::{Difficulty, Location, PitchPlan, PitchType, choose, pitch_rng};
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
        assert_eq!(Difficulty::Starter.fastball_steps(), 72);
        assert_eq!(Difficulty::Starter.fastball_mph(), 85);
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
                let plan = choose(Difficulty::Starter, &mut pitch_rng(seed, pitch));
                assert_eq!(plan.kind, PitchType::FourSeam);
                assert!(plan.location.is_strike());
                assert_eq!(plan.location.v(), 0.0, "middle height");
                let spot = [0.0, 0.5, -0.5]
                    .iter()
                    .position(|&u| u == plan.location.u())
                    .expect("one of the three spots");
                thrown[spot] += 1;
                let pitch = Pitch::new(1, Difficulty::Starter, plan);
                assert_eq!(pitch.plate_step(), 72, "today's speed at every spot");
            }
        }
        assert_eq!(thrown.iter().sum::<u32>(), 10_000);
        for count in thrown {
            assert!(count >= 2_500, "each spot at least 25%: {thrown:?}");
        }
    }

    #[test]
    fn the_same_seed_and_pitch_count_give_the_same_pitch() {
        let round = |seed| -> Vec<PitchPlan> {
            (0..30)
                .map(|pitch| choose(Difficulty::Starter, &mut pitch_rng(seed, pitch)))
                .collect()
        };
        for seed in 0..50 {
            assert_eq!(round(seed), round(seed), "seed {seed}");
        }
        assert_ne!(round(1), round(2), "another seed, another round");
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
}
