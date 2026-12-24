use std::ops::RangeInclusive;

use bevy::math::Vec3;

use super::pitching::{Difficulty, Location, MatchUp, PitchPlan};

/// Scene units a foot of the field, the mound and a hit is drawn as: the players' own scale, at
/// which 1.9 units are 6 ft (spec 014 research R1). The rules of hits work in feet.
#[allow(clippy::approx_constant, reason = "a measured scale, not 1/pi")]
pub const FIELD_UNITS_PER_FOOT: f32 = 0.318;
/// From the plate to the pitcher's rubber, as on a real field (spec 014 FR-019).
pub const PITCHING_DISTANCE_FEET: f32 = 60.5;
/// How far in front of the rubber the pitcher's arm lets the ball go, in scene units.
const RELEASE_AHEAD_OF_RUBBER: f32 = 1.08;
pub const PITCH_RELEASE_POSITION: Vec3 = Vec3::new(
    0.0,
    2.0,
    PITCH_CONTACT_POSITION.z + PITCHING_DISTANCE_FEET * FIELD_UNITS_PER_FOOT
        - RELEASE_AHEAD_OF_RUBBER,
);
/// The middle of the strike zone, at the plate.
pub const PITCH_CONTACT_POSITION: Vec3 = Vec3::new(0.0, 1.1, -0.2);

/// Depth (scene Z) of the catcher's glove (spec 004 research R8): behind the deepest in-window
/// contact point, so unhit pitches carry on to it and are held there, never hit after the catch.
pub const CATCHER_GLOVE_DEPTH: f32 = -2.75;
const _: () = assert!(
    CATCHER_GLOVE_DEPTH < -2.60,
    "the glove is behind the deepest contact point (FR-017)"
);

/// The way from the plate to the glove, as a share of the way from the release to the plate.
const GLOVE_SHARE: f32 = (PITCH_CONTACT_POSITION.z - CATCHER_GLOVE_DEPTH)
    / (PITCH_RELEASE_POSITION.z - PITCH_CONTACT_POSITION.z);

/// Rule steps a swing may be from the ideal step and still meet the ball.
pub const CONTACT_WINDOW_STEPS: u64 = 15;
/// Rule steps after the ideal step until a pitch is let go (spec 008 research R8).
pub const LET_GO_STEPS: u64 = 30;
/// The lowest a pitched ball's center gets, in scene units: one that falls farther after the plate
/// skids into the mitt (spec 008 research R2).
pub const PITCH_HEIGHT_MIN: f32 = 0.12;

/// One thrown pitch: the path, speed and timing its plan gives it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pitch {
    id: u64,
    /// What the pitcher chose, in the pitcher's terms: as if right-handed (spec 011). The path
    /// below is already in the world.
    plan: PitchPlan,
    /// The round's batter and pitcher.
    match_up: MatchUp,
    mph: u32,
    /// From the release to where it crosses the plate.
    to_plate: Vec3,
    /// How far the ball breaks off a straight line by the time it is at the plate.
    bend: Vec3,
    elapsed_steps: u64,
    plate_step: u64,
    /// Rule steps from the plate to the glove.
    glove_steps: f32,
    ideal_contact_step: u64,
    window_start: u64,
    window_end: u64,
    let_go_step: u64,
    has_been_swung: bool,
}

impl Pitch {
    /// A right-handed pitcher's pitch to a right-handed batter: every pitch before spec 011.
    pub fn new(id: u64, difficulty: Difficulty, plan: PitchPlan) -> Self {
        Self::for_match_up(id, difficulty, plan, MatchUp::RIGHT_AGAINST_RIGHT)
    }

    /// The pitch `plan` gives in `match_up` (spec 011 contracts/mirror-rules.md `The pitch`): the
    /// right-hander's path, mirrored across the pitch line for a left-handed pitcher, with the same
    /// speed and timing. The ideal moment comes from the location in the batter's terms.
    pub fn for_match_up(
        id: u64,
        difficulty: Difficulty,
        plan: PitchPlan,
        match_up: MatchUp,
    ) -> Self {
        let ratio = plan.kind.speed_ratio();
        let plate_step = (difficulty.fastball_steps() as f32 / ratio).round() as u64;
        let batter_location = batter_location(plan, match_up);
        let ideal_contact_step = plate_step.saturating_add_signed(batter_location.ideal_shift());
        let mut pitch = Self {
            id,
            plan,
            match_up,
            mph: (difficulty.fastball_mph() as f32 * ratio).round() as u32,
            to_plate: match_up.pitcher.location(plan.location).target() - PITCH_RELEASE_POSITION,
            bend: match_up.pitcher.point(plan.kind.bend()),
            elapsed_steps: 0,
            plate_step,
            glove_steps: difficulty.fastball_glove_steps() / ratio,
            ideal_contact_step,
            window_start: ideal_contact_step - CONTACT_WINDOW_STEPS,
            window_end: ideal_contact_step,
            let_go_step: ideal_contact_step + LET_GO_STEPS,
            has_been_swung: false,
        };
        // The bat never meets a ball that is already in the glove.
        while pitch.window_end < ideal_contact_step + CONTACT_WINDOW_STEPS
            && pitch.position_at(pitch.window_end + 1).z > CATCHER_GLOVE_DEPTH
        {
            pitch.window_end += 1;
        }
        pitch
    }

    pub fn id(&self) -> u64 {
        self.id
    }

    /// What the pitcher chose, in the pitcher's terms.
    pub fn plan(&self) -> PitchPlan {
        self.plan
    }

    pub fn match_up(&self) -> MatchUp {
        self.match_up
    }

    /// Where the pitch really crosses: the plan's location, mirrored for a left-handed pitcher.
    pub fn location(&self) -> Location {
        self.match_up.pitcher.location(self.plan.location)
    }

    /// Where the pitch crosses as the batter sees it, as if right-handed: + is inside to this
    /// batter.
    pub fn batter_location(&self) -> Location {
        batter_location(self.plan, self.match_up)
    }

    /// The speed shown once the pitch is over.
    pub fn mph(&self) -> u32 {
        self.mph
    }

    pub fn elapsed_steps(&self) -> u64 {
        self.elapsed_steps
    }

    /// The step the ball crosses the plate.
    pub fn plate_step(&self) -> u64 {
        self.plate_step
    }

    /// The step of a perfectly timed swing: sooner inside, later outside.
    pub fn ideal_contact_step(&self) -> u64 {
        self.ideal_contact_step
    }

    /// The steps a swing can meet the ball at; it closes before the ball reaches the glove.
    pub fn valid_window(&self) -> RangeInclusive<u64> {
        self.window_start..=self.window_end
    }

    /// The last step a swing at this pitch still counts.
    pub fn let_go_step(&self) -> u64 {
        self.let_go_step
    }

    pub fn has_been_swung(&self) -> bool {
        self.has_been_swung
    }

    pub fn position_at(&self, fixed_step: u64) -> Vec3 {
        let (step, plate) = (fixed_step as f32, self.plate_step as f32);
        self.position_along(if step <= plate {
            step / plate
        } else {
            1.0 + (step - plate) / self.glove_steps * GLOVE_SHARE
        })
    }

    /// The ball `share` of the way from the release to the plate, over 1 past it: on the straight
    /// line to the target, plus the bend, which is none at the release and at the plate and grows
    /// with the square of the way, so most of it shows late (spec 008 research R2).
    fn position_along(&self, share: f32) -> Vec3 {
        let mut position =
            PITCH_RELEASE_POSITION + self.to_plate * share + self.bend * (share * share - share);
        position.y = position.y.max(PITCH_HEIGHT_MIN);
        position
    }

    /// Where the ball crosses the plate: the world location's target.
    pub fn crossing(&self) -> Vec3 {
        self.location().target()
    }

    /// The last whole step before the ball reaches the catcher's glove.
    pub fn glove_step(&self) -> u64 {
        self.plate_step + self.glove_steps as u64
    }

    /// Where the ball reaches the catcher's glove. No pitch bends toward or away from the plate.
    pub fn glove_point(&self) -> Vec3 {
        self.position_along(1.0 + GLOVE_SHARE)
    }

    pub fn advance(&mut self) {
        self.elapsed_steps += 1;
    }

    /// Whether the pitch was let go: no swing up to `let_go_step`, which comes after the window.
    pub fn is_expired(&self) -> bool {
        self.elapsed_steps > self.let_go_step && !self.has_been_swung
    }

    pub fn try_swing(&mut self, fixed_step: u64) -> bool {
        if self.has_been_swung || !self.valid_window().contains(&fixed_step) {
            return false;
        }

        self.has_been_swung = true;
        true
    }
}

/// The plan's location in the batter's terms: mirrored for a left-handed pitcher into the world,
/// then for a left-handed batter out of it.
fn batter_location(plan: PitchPlan, match_up: MatchUp) -> Location {
    let world = match_up.pitcher.location(plan.location);
    match_up.batter.location(world)
}

#[cfg(test)]
mod tests {
    use super::{
        CATCHER_GLOVE_DEPTH, PITCH_CONTACT_POSITION, PITCH_RELEASE_POSITION, Pitch, PitchPlan,
    };
    use crate::game::pitching::{Difficulty, Location, PitchType, places_outside};

    /// When Starter's fastball is at the plate; the owner picked it by playing (spec 014 T033).
    const PLATE: u64 = Difficulty::Starter.fastball_steps();

    fn starter(u: f32, v: f32) -> Pitch {
        let plan = PitchPlan {
            kind: PitchType::FourSeam,
            location: Location::new(u, v).expect("finite"),
        };
        Pitch::new(1, Difficulty::Starter, plan)
    }

    #[test]
    fn the_middle_starter_fastball_is_timed_by_when_it_is_at_the_plate() {
        let pitch = Pitch::new(7, Difficulty::Starter, PitchPlan::MIDDLE_FASTBALL);
        assert_eq!(pitch.id(), 7);
        assert_eq!(pitch.plan(), PitchPlan::MIDDLE_FASTBALL);
        assert_eq!(pitch.mph(), 85);
        assert_eq!(pitch.plate_step(), PLATE);
        assert_eq!(pitch.ideal_contact_step(), PLATE);
        assert_eq!(pitch.valid_window(), PLATE - 15..=PLATE + 15);
        assert_eq!(pitch.let_go_step(), PLATE + 30);
        assert_eq!(pitch.crossing(), PITCH_CONTACT_POSITION);
    }

    #[test]
    fn a_pitch_flies_from_the_release_through_its_target_to_the_glove() {
        for (u, v) in [(0.0, 0.0), (1.0, 1.0), (-1.0, -1.0), (0.5, 0.0)] {
            let pitch = starter(u, v);
            let context = format!("({u}, {v})");
            assert_eq!(pitch.position_at(0), PITCH_RELEASE_POSITION, "{context}");
            let at_plate = pitch.position_at(pitch.plate_step());
            assert!(at_plate.distance(pitch.crossing()) < 1e-5, "{context}");
            let glove = pitch.glove_point();
            assert!((glove.z - CATCHER_GLOVE_DEPTH).abs() < 1e-5, "{context}");
            assert!(
                pitch.position_at(*pitch.valid_window().end()).z > glove.z,
                "{context}: the window closes before the catch"
            );
        }
    }

    #[test]
    fn the_timing_follows_the_location() {
        // Inner pitches are hit sooner; an outer one's window is cut short by the glove.
        let inner = starter(1.0, 0.0);
        assert_eq!(inner.ideal_contact_step(), PLATE - 4);
        assert_eq!(inner.valid_window(), PLATE - 19..=PLATE + 11);
        assert_eq!(inner.let_go_step(), PLATE + 26);
        let outer = starter(-1.0, 0.0);
        assert_eq!(outer.ideal_contact_step(), PLATE + 4);
        assert_eq!(outer.valid_window(), PLATE - 11..=PLATE + 15);
        assert_eq!(outer.let_go_step(), PLATE + 34);
    }

    /// A pitch can still be swung at for 0.25 seconds after its ideal moment, past the window's
    /// end; only then was it let go (FR-003).
    #[test]
    fn a_pitch_expires_only_after_its_let_go_step() {
        for (u, let_go) in [(0.0, PLATE + 30), (0.5, PLATE + 28), (-0.5, PLATE + 32)] {
            let mut pitch = starter(u, 0.0);
            assert_eq!(pitch.let_go_step(), let_go, "u {u}");
            for _ in 0..let_go {
                assert!(!pitch.is_expired(), "u {u}: step {}", pitch.elapsed_steps());
                pitch.advance();
            }
            assert!(!pitch.is_expired(), "u {u}: the last step still counts");
            pitch.advance();
            assert!(pitch.is_expired(), "u {u}");
        }
    }

    // --- Spec 008 T015: the ideal moment and the window over the zone ---

    /// Locations from -1 to +1 in tenths, both ways.
    fn zone_grid() -> impl Iterator<Item = (f32, f32)> {
        (-10..=10).flat_map(|u| (-10..=10).map(move |v| (u as f32 / 10.0, v as f32 / 10.0)))
    }

    #[test]
    fn the_ideal_moment_is_sooner_inside_and_later_outside_by_at_most_four_steps() {
        for (u, v) in zone_grid() {
            let pitch = starter(u, v);
            let shift = pitch.ideal_contact_step() as i64 - pitch.plate_step() as i64;
            let context = format!("({u}, {v}): {shift}");
            assert!(shift.abs() <= 4, "{context}");
            if u >= 0.2 {
                assert!(shift < 0, "{context}: sooner inside");
            } else if u <= -0.2 {
                assert!(shift > 0, "{context}: later outside");
            }
            assert_eq!(
                shift,
                starter(u, 0.0).ideal_contact_step() as i64 - PLATE as i64,
                "{context}: height does not move it"
            );
            if u < 1.0 {
                let inner = starter(u + 0.1, v);
                assert!(
                    inner.ideal_contact_step() <= pitch.ideal_contact_step(),
                    "{context}"
                );
            }
        }
    }

    #[test]
    fn the_window_never_reaches_the_glove_and_keeps_the_good_contact_band() {
        for (u, v) in zone_grid() {
            let pitch = starter(u, v);
            let (window, ideal) = (pitch.valid_window(), pitch.ideal_contact_step());
            let context = format!("({u}, {v}): {window:?}");
            assert!(
                pitch.position_at(*window.end()).z > CATCHER_GLOVE_DEPTH,
                "{context}"
            );
            assert!(*window.end() >= ideal + 6, "{context}");
            assert!(*window.end() <= ideal + 15, "{context}");
            assert_eq!(*window.start(), ideal - 15, "{context}");
            assert!(pitch.let_go_step() > *window.end(), "{context}");
        }
        assert_eq!(starter(0.0, 0.0).valid_window(), PLATE - 15..=PLATE + 15);
    }

    // --- Spec 008 T033: every pitch type's path (FR-011, FR-018a) ---

    fn medium(kind: PitchType, u: f32, v: f32) -> Pitch {
        let plan = PitchPlan {
            kind,
            location: Location::new(u, v).expect("finite"),
        };
        Pitch::new(1, Difficulty::Medium, plan)
    }

    /// Every pitch Medium and Hard can throw: each type over the whole zone, and in Hard where the
    /// type misses it (T058).
    fn every_pitch() -> impl Iterator<Item = (Pitch, String)> {
        PitchType::ALL.into_iter().flat_map(|kind| {
            let strikes = || zone_grid().map(|(u, v)| Location::new(u, v).expect("finite"));
            let medium = strikes().map(|location| (Difficulty::Medium, location));
            let hard = strikes()
                .chain(places_outside(kind))
                .map(|location| (Difficulty::Hard, location));
            medium
                .chain(hard)
                .map(move |(difficulty, location)| {
                    let plan = PitchPlan { kind, location };
                    (
                        Pitch::new(1, difficulty, plan),
                        format!("{difficulty:?} {plan:?}"),
                    )
                })
                .collect::<Vec<_>>()
        })
    }

    /// Degrees between the directions two pitches leave the hand in.
    fn angle_between_releases(a: &Pitch, b: &Pitch) -> f32 {
        let leaving = |pitch: &Pitch| pitch.position_at(1) - PITCH_RELEASE_POSITION;
        leaving(a).angle_between(leaving(b)).to_degrees()
    }

    #[test]
    fn every_type_takes_its_own_time_and_shows_its_own_speed() {
        // (type, its share of the fastball's speed in hundredths, and the mph Medium and Hard show)
        for (kind, share, medium, hard) in [
            (PitchType::FourSeam, 100, 91, 97),
            (PitchType::TwoSeam, 97, 88, 94),
            (PitchType::Slider, 88, 80, 85),
            (PitchType::Changeup, 84, 76, 81),
            (PitchType::Curveball, 78, 71, 76),
        ] {
            for (difficulty, expected) in [(Difficulty::Medium, medium), (Difficulty::Hard, hard)] {
                let location = Location::MIDDLE;
                let pitch = Pitch::new(1, difficulty, PitchPlan { kind, location });
                assert_eq!(pitch.mph(), expected, "{difficulty:?} {kind:?}");
                let steps = (difficulty.fastball_steps() * 100 + share / 2) / share;
                assert_eq!(pitch.plate_step(), steps, "{difficulty:?} {kind:?}");
            }
        }
    }

    #[test]
    fn every_type_arrives_at_its_target_and_stays_above_the_ground() {
        for (pitch, context) in every_pitch() {
            assert_eq!(pitch.position_at(0), PITCH_RELEASE_POSITION, "{context}");
            let at_plate = pitch.position_at(pitch.plate_step());
            assert!(at_plate.distance(pitch.crossing()) < 1e-5, "{context}");
            for step in 0..=pitch.let_go_step() {
                let ball = pitch.position_at(step);
                assert!(ball.y >= 0.12, "{context}, step {step}: {ball}");
                assert!(ball.is_finite(), "{context}, step {step}");
            }
            let glove = pitch.glove_point();
            assert!((glove.z - CATCHER_GLOVE_DEPTH).abs() < 1e-5, "{context}");
            assert!(glove.y >= 0.12, "{context}: {glove}");
        }
    }

    #[test]
    fn every_type_bends_its_own_way_off_a_straight_line() {
        for (kind, across, down) in [
            (PitchType::FourSeam, 0.0, 0.0),
            (PitchType::TwoSeam, 0.35, 0.15),
            (PitchType::Slider, -0.60, 0.30),
            (PitchType::Changeup, 0.15, 0.60),
            (PitchType::Curveball, 0.0, 2.00),
        ] {
            let pitch = medium(kind, 0.0, 0.0);
            let plate = pitch.plate_step() as f32;
            // The release direction carried on: the break is what is left at the plate.
            let carried = pitch.position_at(0).lerp(pitch.position_at(1), plate);
            let broke = pitch.crossing() - carried;
            // One step in has already bent by 1 / plate of it.
            let share = 1.0 - 1.0 / plate;
            assert!((broke.x - across * share).abs() < 0.01, "{kind:?}: {broke}");
            assert!((broke.y + down * share).abs() < 0.01, "{kind:?}: {broke}");
        }
    }

    #[test]
    fn the_curveball_rises_first_and_the_changeup_leaves_like_a_fastball() {
        for (u, v) in zone_grid() {
            let fastball = medium(PitchType::FourSeam, u, v);
            let changeup = medium(PitchType::Changeup, u, v);
            let angle = angle_between_releases(&fastball, &changeup);
            assert!(angle < 3.5, "({u}, {v}): {angle}");
        }
        let curveball = medium(PitchType::Curveball, 0.0, 0.0);
        let top = (0..=curveball.plate_step())
            .map(|step| curveball.position_at(step).y)
            .fold(f32::MIN, f32::max);
        let rise = top - PITCH_RELEASE_POSITION.y;
        assert!((0.1..0.3).contains(&rise), "rises {rise} first");
        let angle = angle_between_releases(&curveball, &medium(PitchType::FourSeam, 0.0, 0.0));
        // It was 8 to 12 before the mound moved back: the same bend over a longer way (spec 014).
        assert!((5.0..8.0).contains(&angle), "a loopy {angle} degrees");
    }

    #[test]
    fn every_window_closes_before_the_glove_and_keeps_the_good_contact_band() {
        for (pitch, context) in every_pitch() {
            let (window, ideal) = (pitch.valid_window(), pitch.ideal_contact_step());
            let context = format!("{context}: {window:?}");
            let shift = ideal as i64 - pitch.plate_step() as i64;
            assert!(shift.abs() <= 4, "{context}");
            assert_eq!(*window.start(), ideal - 15, "{context}");
            assert!(*window.end() >= ideal + 6, "{context}");
            assert!(*window.end() <= ideal + 15, "{context}");
            assert!(
                pitch.position_at(*window.end()).z > CATCHER_GLOVE_DEPTH,
                "{context}"
            );
        }
    }

    // --- Spec 011 T004: the pitch keeps its match-up (contracts/mirror-rules.md `The pitch`) ---

    use crate::game::pitching::{Hand, MatchUp};

    fn match_ups() -> [MatchUp; 4] {
        [Hand::Right, Hand::Left]
            .map(|batter| [Hand::Right, Hand::Left].map(|pitcher| MatchUp { batter, pitcher }))
            .concat()
            .try_into()
            .expect("four")
    }

    #[test]
    fn right_against_right_is_the_pitch_of_before() {
        for (pitch, context) in every_pitch() {
            let plan = pitch.plan();
            for difficulty in [Difficulty::Medium, Difficulty::Hard] {
                let before = Pitch::new(1, difficulty, plan);
                let now = Pitch::for_match_up(1, difficulty, plan, MatchUp::RIGHT_AGAINST_RIGHT);
                assert_eq!(now, before, "{context}");
                assert_eq!(now.match_up(), MatchUp::RIGHT_AGAINST_RIGHT, "{context}");
                assert_eq!(now.location(), plan.location, "{context}");
                assert_eq!(now.batter_location(), plan.location, "{context}");
            }
        }
    }

    #[test]
    fn the_location_is_mirrored_by_the_pitchers_hand_then_the_batters() {
        for (u, v) in [(1.0, 0.0), (-0.5, 0.5), (1.3, -0.25), (0.0, 0.0)] {
            let location = Location::new(u, v).expect("finite");
            let plan = PitchPlan {
                kind: PitchType::Slider,
                location,
            };
            for match_up in match_ups() {
                let pitch = Pitch::for_match_up(3, Difficulty::Hard, plan, match_up);
                let context = format!("({u}, {v}) {match_up:?}");
                assert_eq!(
                    pitch.plan(),
                    plan,
                    "{context}: the plan stays in the pitcher's terms"
                );
                assert_eq!(pitch.match_up(), match_up, "{context}");
                let world = match match_up.pitcher {
                    Hand::Right => location,
                    Hand::Left => location.mirrored(),
                };
                assert_eq!(pitch.location(), world, "{context}");
                let batters = match match_up.batter {
                    Hand::Right => world,
                    Hand::Left => world.mirrored(),
                };
                assert_eq!(pitch.batter_location(), batters, "{context}");
                // With the hands the same, the batter sees the plan's own side.
                if match_up.same_hands() {
                    assert_eq!(pitch.batter_location(), location, "{context}");
                } else {
                    assert_eq!(pitch.batter_location(), location.mirrored(), "{context}");
                }
            }
        }
    }

    #[test]
    fn the_ideal_moment_follows_the_location_in_the_batters_terms() {
        // On the first-base side (-X): away from a right-hander, inside to a left-hander.
        let plan = PitchPlan {
            kind: PitchType::FourSeam,
            location: Location::new(-1.0, 0.0).expect("finite"),
        };
        let against = |batter| {
            let match_up = MatchUp {
                batter,
                pitcher: Hand::Right,
            };
            Pitch::for_match_up(1, Difficulty::Starter, plan, match_up)
        };
        assert_eq!(
            against(Hand::Right).ideal_contact_step(),
            PLATE + 4,
            "later outside"
        );
        assert_eq!(
            against(Hand::Left).ideal_contact_step(),
            PLATE - 4,
            "sooner inside"
        );
        for match_up in match_ups() {
            let pitch = Pitch::for_match_up(1, Difficulty::Starter, plan, match_up);
            let shift = pitch.ideal_contact_step() as i64 - pitch.plate_step() as i64;
            assert_eq!(shift, pitch.batter_location().ideal_shift(), "{match_up:?}");
            assert_eq!(
                *pitch.valid_window().start(),
                pitch.ideal_contact_step() - 15
            );
        }
    }

    // --- Spec 011 T015: a left-handed pitcher's pitch is the mirror (SC-003, FR-014) ---

    use super::FIELD_UNITS_PER_FOOT;
    use crate::game::hitting::HitRng;
    use crate::game::pitching::{PitcherRead, choose, mirror_point, pitch_rng};

    /// The other hand.
    fn other(hand: Hand) -> Hand {
        match hand {
            Hand::Right => Hand::Left,
            Hand::Left => Hand::Right,
        }
    }

    /// Every plan each difficulty can choose: Starter's and Medium's over the zone, and Hard's in
    /// and out of it.
    fn every_plan() -> Vec<(Difficulty, PitchPlan)> {
        let strikes = || zone_grid().map(|(u, v)| Location::new(u, v).expect("finite"));
        let starter = strikes().map(|location| {
            let kind = PitchType::FourSeam;
            (Difficulty::Starter, PitchPlan { kind, location })
        });
        let others = PitchType::ALL.into_iter().flat_map(|kind| {
            let medium = strikes().map(move |location| (Difficulty::Medium, location));
            let hard = strikes()
                .chain(places_outside(kind))
                .map(|location| (Difficulty::Hard, location));
            medium
                .chain(hard)
                .map(move |(difficulty, location)| (difficulty, PitchPlan { kind, location }))
                .collect::<Vec<_>>()
        });
        starter.chain(others).collect()
    }

    #[test]
    fn a_left_handed_pitchers_pitch_is_the_mirror_of_a_right_handers() {
        let inch = FIELD_UNITS_PER_FOOT / 12.0;
        let mut steps = 0;
        for (difficulty, plan) in every_plan() {
            for batter in [Hand::Right, Hand::Left] {
                let right = MatchUp {
                    batter,
                    pitcher: Hand::Right,
                };
                // The same pitch thrown from the other side to the batter on the other side.
                let left = MatchUp {
                    batter: other(batter),
                    pitcher: Hand::Left,
                };
                let right = Pitch::for_match_up(1, difficulty, plan, right);
                let left = Pitch::for_match_up(1, difficulty, plan, left);
                let context = format!("{difficulty:?} {plan:?}, {batter:?} batter");
                assert_eq!(left.mph(), right.mph(), "{context}");
                assert_eq!(left.plate_step(), right.plate_step(), "{context}");
                assert_eq!(
                    left.ideal_contact_step(),
                    right.ideal_contact_step(),
                    "{context}"
                );
                assert_eq!(left.valid_window(), right.valid_window(), "{context}");
                assert_eq!(left.let_go_step(), right.let_go_step(), "{context}");
                assert_eq!(left.glove_step(), right.glove_step(), "{context}");
                assert_eq!(left.location(), right.location().mirrored(), "{context}");
                assert_eq!(left.batter_location(), right.batter_location(), "{context}");
                for step in 0..=left.glove_step() + 1 {
                    let (mirror, ball) = (
                        mirror_point(right.position_at(step)),
                        left.position_at(step),
                    );
                    assert!(
                        mirror.distance(ball) <= inch,
                        "{context}, step {step}: {ball} vs the mirror {mirror}"
                    );
                    steps += 1;
                }
                let glove = mirror_point(right.glove_point());
                assert!(glove.distance(left.glove_point()) <= inch, "{context}");
                let crossing = mirror_point(right.crossing());
                assert!(crossing.distance(left.crossing()) <= inch, "{context}");
            }
        }
        assert!(steps > 100_000, "{steps} steps checked");
    }

    #[test]
    fn every_pitch_crosses_where_its_world_location_says() {
        for (difficulty, plan) in every_plan() {
            for match_up in match_ups() {
                let pitch = Pitch::for_match_up(1, difficulty, plan, match_up);
                let context = format!("{difficulty:?} {plan:?} {match_up:?}");
                let target = pitch.location().target();
                assert!(pitch.crossing().distance(target) < 1e-5, "{context}");
                let at_plate = pitch.position_at(pitch.plate_step());
                assert!(
                    at_plate.distance(target) < 1e-5,
                    "{context}: {at_plate} vs {target}"
                );
            }
        }
    }

    /// One Hard round to the tenth swing in `match_up`. The player swings at what looks like a
    /// strike to them, early or late by chance, and the pitcher's read takes each pitch as the
    /// app does: its plan, in the pitcher's terms.
    fn hard_round(seed: u64, match_up: MatchUp) -> Vec<Pitch> {
        let (mut read, mut pitches, mut swings) = (PitcherRead::default(), Vec::new(), 0);
        while swings < 10 {
            let thrown = pitches.len() as u32;
            let plan = choose(Difficulty::Hard, &read, &mut pitch_rng(seed, thrown));
            let pitch = Pitch::for_match_up(u64::from(thrown), Difficulty::Hard, plan, match_up);
            let mut player = HitRng::for_pitch(!seed, u64::from(thrown));
            let swings_at = if pitch.batter_location().is_strike() {
                0.8
            } else {
                0.3
            };
            let swung = player.uniform() < swings_at;
            let offset = (player.uniform() * 19.0) as i64 - 9;
            read.record(pitch.plan(), swung.then_some(offset));
            swings += u32::from(swung);
            pitches.push(pitch);
        }
        pitches
    }

    #[test]
    fn hard_throws_the_same_to_every_match_up_and_each_miss_suits_its_break() {
        let (mut pitches, mut misses) = (0, 0);
        for seed in 0..250 {
            let rounds = match_ups().map(|match_up| hard_round(seed, match_up));
            let plans = |round: &[Pitch]| round.iter().map(Pitch::plan).collect::<Vec<_>>();
            for round in &rounds[1..] {
                assert_eq!(
                    plans(round),
                    plans(&rounds[0]),
                    "seed {seed}: the same pitches"
                );
            }
            for pitch in rounds.iter().flatten() {
                pitches += 1;
                let world = pitch.location();
                if world.is_strike() {
                    continue;
                }
                misses += 1;
                let context = format!("seed {seed} {:?} {:?}", pitch.match_up(), pitch.plan());
                // The break in the world: what is left at the plate of the release direction.
                let plate = pitch.plate_step() as f32;
                let carried = pitch.position_at(0).lerp(pitch.position_at(1), plate);
                let broke = pitch.position_at(pitch.plate_step()) - carried;
                let (u, v) = (world.u(), world.v());
                match pitch.plan().kind {
                    PitchType::TwoSeam | PitchType::Slider => assert!(
                        u.abs() >= 1.0 && u.signum() == broke.x.signum(),
                        "{context}: misses at {u} and breaks {broke}"
                    ),
                    PitchType::Changeup | PitchType::Curveball => {
                        assert!(v <= -1.0, "{context}: misses low")
                    }
                    PitchType::FourSeam => assert!(v > -1.0, "{context}: never low"),
                }
            }
        }
        assert!(pitches >= 4 * 2_000, "{pitches} pitches");
        assert!(misses >= pitches / 5, "{misses} misses of {pitches}");
    }

    // --- Spec 014 T027: the mound moves back (contracts/mound-and-timing.md) ---

    /// Adds the bytes of `values` to an FNV-1a hash.
    fn hash_in(hash: &mut u64, values: impl IntoIterator<Item = u64>) {
        for byte in values.into_iter().flat_map(u64::to_le_bytes) {
            *hash ^= u64::from(byte);
            *hash = hash.wrapping_mul(0x0100_0000_01B3);
        }
    }

    /// Where each pitch crosses, its speed shown, and how early and late it may be hit, recorded
    /// from v0.7.0 before the mound moved. A pitch from further away is faster on its way in, and
    /// would be in the glove sooner; it must not take late swings away (FR-021).
    #[test]
    fn every_pitch_crosses_and_can_be_hit_as_in_v0_7_0() {
        let mut hash = 0xCBF2_9CE4_8422_2325_u64;
        for (difficulty, plan) in every_plan() {
            for match_up in match_ups() {
                let pitch = Pitch::for_match_up(1, difficulty, plan, match_up);
                let context = format!("{difficulty:?} {plan:?} {match_up:?}");
                let at_plate = pitch.position_at(pitch.plate_step());
                assert!(at_plate.distance(pitch.crossing()) < 0.01, "{context}");
                let ideal = pitch.ideal_contact_step();
                let window = pitch.valid_window();
                hash_in(
                    &mut hash,
                    pitch
                        .crossing()
                        .to_array()
                        .map(|value| value.to_bits().into()),
                );
                hash_in(
                    &mut hash,
                    [
                        u64::from(pitch.mph()),
                        ideal.wrapping_sub(pitch.plate_step()),
                        ideal - window.start(),
                        window.end() - ideal,
                        pitch.let_go_step() - ideal,
                    ],
                );
            }
        }
        assert_eq!(hash, 0x81a0_ae60_012b_d9cd, "{hash:#018x}");
    }

    /// The same steps early or late, the same swing gives the same hit as before the mound moved,
    /// recorded then (FR-021).
    #[test]
    fn a_swing_as_early_or_late_gives_the_hit_it_gave_before_the_mound_moved() {
        use crate::game::hitting::LoadState;
        use crate::game::swing::SwingResult;
        let mut hash = 0xCBF2_9CE4_8422_2325_u64;
        let mut swings = 0;
        for (index, (difficulty, plan)) in every_plan().into_iter().step_by(7).enumerate() {
            let match_up = match_ups()[index % 4];
            let pitch = Pitch::for_match_up(1, difficulty, plan, match_up);
            for (load, offset) in [LoadState::None, LoadState::Perfect, LoadState::Over]
                .into_iter()
                .flat_map(|load| (-17_i64..=17).map(move |offset| (load, offset)))
            {
                let step = pitch.ideal_contact_step().saturating_add_signed(offset);
                let seed = index as u64 * 41 + (offset + 17) as u64;
                let result = SwingResult::resolve_pitch(seed % 10 + 1, step, load, &pitch, seed);
                let launch = result.launch();
                hash_in(
                    &mut hash,
                    [
                        launch.exit_speed().to_bits().into(),
                        launch.launch_deg().to_bits().into(),
                        launch.spray_deg().to_bits().into(),
                        result.points().into(),
                    ],
                );
                swings += 1;
            }
        }
        assert!(swings > 50_000, "{swings} swings");
        assert_eq!(hash, 0xfc47_9e1a_e0b3_384d, "{hash:#018x}");
    }

    /// Spec 008 T003: the middle Starter fastball must keep this path bit for bit (FR-010).
    /// Recorded again when spec 014 moved the mound back and set its time.
    #[test]
    fn todays_pitch_path_is_pinned() {
        let pitch = crate::app::new_pitch(0);
        let mut hash = 0xCBF2_9CE4_8422_2325_u64;
        for step in 0..=120 {
            for value in pitch.position_at(step).to_array() {
                for byte in value.to_bits().to_le_bytes() {
                    hash ^= u64::from(byte);
                    hash = hash.wrapping_mul(0x0100_0000_01B3);
                }
            }
        }
        assert_eq!(
            hash, 0x9c45_b115_7a28_a50c,
            "today's pitch path changed: {hash:#x}"
        );
    }
}
