use std::ops::RangeInclusive;

use bevy::math::Vec3;

use super::ball_flight::simulate_flight;
use super::hitting::{
    self, Contact, FieldZone, HitRng, HitType, Launch, LoadTiming, is_fair_spray, spray_deg_of,
};
use super::scoring::calculate_points;
use super::{Feet, clamp_nonnegative};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimingClass {
    Early,
    Ideal,
    Late,
    Foul,
    Miss,
}

/// Everything a resolved pitch produced. Invariants: a miss has no launch, distance, points, hit
/// type, zone, or landing; a foul is never a home run and has no zone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwingResult {
    timing_class: TimingClass,
    contact_offset: i64,
    launch: Launch,
    distance: Feet,
    is_home_run: bool,
    points: u32,
    hit_type: Option<HitType>,
    zone: Option<FieldZone>,
    fair: bool,
    load_timing: LoadTiming,
    landing: Option<Vec3>,
}

impl SwingResult {
    pub fn new(
        timing_class: TimingClass,
        contact_offset: i64,
        launch: Launch,
        distance: Feet,
        is_home_run: bool,
        points: u32,
    ) -> Self {
        let is_contact = timing_class != TimingClass::Miss;
        let fair = is_contact && timing_class != TimingClass::Foul;

        Self {
            timing_class,
            contact_offset,
            launch: if is_contact { launch } else { Launch::NONE },
            distance: if is_contact { distance } else { Feet::ZERO },
            is_home_run: fair && is_home_run,
            points: if fair { points } else { 0 },
            hit_type: is_contact.then(|| HitType::from_launch_deg(launch.launch_deg())),
            zone: None,
            fair,
            load_timing: LoadTiming::None,
            landing: None,
        }
    }

    /// Records where the ball is judged (flight frame, feet): its first ground contact, or the
    /// fence point for a home run. A ball landing outside the lines is foul, with no zone, home
    /// run, or points. Ignored for a miss.
    pub fn with_landing(mut self, landing: Vec3) -> Self {
        if self.timing_class != TimingClass::Miss && landing.is_finite() {
            let spray = spray_deg_of(landing);
            self.landing = Some(landing);
            self.fair = self.fair && is_fair_spray(spray);
            self.zone = if self.fair {
                FieldZone::from_spray_deg(spray)
            } else {
                None
            };
            if !self.fair {
                self.is_home_run = false;
                self.points = 0;
            }
        }
        self
    }

    pub fn with_load_timing(mut self, load_timing: LoadTiming) -> Self {
        self.load_timing = load_timing;
        self
    }

    /// Resolves a swing. `pitch_number` (1 to 10 within the round) and the round `seed` choose
    /// the pitch's random stream, so the same inputs always give the same result.
    pub fn resolve(
        pitch_number: u64,
        contact_step: u64,
        ideal_contact_step: u64,
        valid_window: RangeInclusive<u64>,
        seed: u64,
    ) -> Self {
        let Some(contact) = Contact::new(contact_step, ideal_contact_step, &valid_window) else {
            return Self::new(
                TimingClass::Miss,
                contact_step as i64 - ideal_contact_step as i64,
                Launch::NONE,
                Feet::ZERO,
                false,
                0,
            );
        };

        let contact_offset = contact.offset;
        let timing_class = if contact.forced_foul {
            TimingClass::Foul
        } else if contact.in_ideal_band {
            TimingClass::Ideal
        } else if contact_offset < 0 {
            TimingClass::Early
        } else {
            TimingClass::Late
        };

        let ideal_bonus = 1.0 - (contact_offset.abs() as f32 / 36.0);
        let seed_variation = (pitch_number % 7) as f32 * 0.5;
        let launch_speed = match timing_class {
            TimingClass::Ideal => 115.0 + seed_variation / 2.0,
            TimingClass::Early | TimingClass::Late => 75.0 + 30.0 * ideal_bonus,
            TimingClass::Foul => 70.0,
            TimingClass::Miss => 0.0,
        };
        // Spec 001 vertical launch per timing class (early low, late high), kept until US2's
        // launch model replaces it. The vectors are the old (lateral, vertical, forward) launches.
        let (lateral, vertical): (f32, f32) = match timing_class {
            TimingClass::Early => (-0.2, 0.5),
            TimingClass::Late => (0.25, 0.9),
            TimingClass::Foul => (1.2, 0.6),
            TimingClass::Ideal | TimingClass::Miss => (0.0, 0.72),
        };
        let launch_deg = vertical.atan2(lateral.hypot(1.0)).to_degrees();
        let mut rng = HitRng::for_pitch(seed, pitch_number);
        let spray = hitting::spray_deg(&contact, &mut rng);
        let launch = Launch::new(
            spray,
            launch_deg,
            clamp_nonnegative(launch_speed, 130.0),
            0.0,
            0.0,
            false,
        );
        let flight = simulate_flight(launch.exit_speed(), launch.direction()).map(|(f, _)| f);
        let (distance, flight_home_run) = flight.map_or((0.0, false), |flight| {
            (flight.distance().value(), flight.is_home_run())
        });
        let distance = Feet::from_value(distance.min(600.0));
        let points = calculate_points(distance, flight_home_run);

        let result = Self::new(
            timing_class,
            contact_offset,
            launch,
            distance,
            flight_home_run,
            points,
        );
        match flight.and_then(|flight| flight.landing()) {
            Some(landing) => result.with_landing(landing),
            None => result,
        }
    }

    pub fn timing_class(&self) -> TimingClass {
        self.timing_class
    }

    pub fn contact_offset(&self) -> i64 {
        self.contact_offset
    }

    pub fn launch(&self) -> Launch {
        self.launch
    }

    pub fn distance(&self) -> Feet {
        self.distance
    }

    pub fn is_home_run(&self) -> bool {
        self.is_home_run
    }

    pub fn points(&self) -> u32 {
        self.points
    }

    /// `None` for a miss.
    pub fn hit_type(&self) -> Option<HitType> {
        self.hit_type
    }

    /// `None` for a miss or a foul.
    pub fn zone(&self) -> Option<FieldZone> {
        self.zone
    }

    /// `false` for a miss or a foul.
    pub fn fair(&self) -> bool {
        self.fair
    }

    pub fn load_timing(&self) -> LoadTiming {
        self.load_timing
    }

    pub fn sweet_spot(&self) -> bool {
        self.launch.sweet_spot()
    }

    /// First ground contact in the flight frame (feet), for the landing marker.
    pub fn landing(&self) -> Option<Vec3> {
        self.landing
    }
}

#[cfg(test)]
mod tests {
    use super::{SwingResult, TimingClass};
    use crate::game::hitting::{FieldZone, LoadTiming, spray_deg_of};

    #[test]
    fn classifies_early_ideal_and_late_contact() {
        assert_eq!(
            SwingResult::resolve(1, 50, 60, 45..=75, 0).timing_class(),
            TimingClass::Early
        );
        assert_eq!(
            SwingResult::resolve(2, 60, 60, 45..=75, 0).timing_class(),
            TimingClass::Ideal
        );
        assert_eq!(
            SwingResult::resolve(3, 70, 60, 45..=75, 0).timing_class(),
            TimingClass::Late
        );
    }

    #[test]
    fn maps_ideal_edge_and_miss_timing_bands() {
        let ideal_early_edge = SwingResult::resolve(1, 54, 60, 45..=75, 0);
        let ideal_late_edge = SwingResult::resolve(1, 66, 60, 45..=75, 0);
        let early_contact = SwingResult::resolve(1, 53, 60, 45..=75, 0);
        let late_contact = SwingResult::resolve(1, 67, 60, 45..=75, 0);
        let early_miss = SwingResult::resolve(1, 44, 60, 45..=75, 0);
        let late_miss = SwingResult::resolve(1, 76, 60, 45..=75, 0);

        assert_eq!(ideal_early_edge.timing_class(), TimingClass::Ideal);
        assert_eq!(ideal_late_edge.timing_class(), TimingClass::Ideal);
        assert_eq!(early_contact.timing_class(), TimingClass::Early);
        assert_eq!(late_contact.timing_class(), TimingClass::Late);
        assert!(early_contact.distance().value() > 0.0);
        assert!(late_contact.distance().value() > 0.0);
        assert_eq!(early_miss.timing_class(), TimingClass::Miss);
        assert_eq!(late_miss.timing_class(), TimingClass::Miss);
        assert_eq!(early_miss.distance().value(), 0.0);
        assert_eq!(late_miss.distance().value(), 0.0);
        assert_eq!(early_miss.points(), 0);
        assert_eq!(late_miss.points(), 0);
    }

    #[test]
    fn resolves_fouls_and_misses_without_home_runs() {
        let foul = SwingResult::resolve(4, 45, 60, 45..=75, 0);
        let miss = SwingResult::resolve(5, 44, 60, 45..=75, 0);

        assert_eq!(foul.timing_class(), TimingClass::Foul);
        assert!(!foul.is_home_run());
        assert!(!foul.fair());
        assert_eq!(foul.zone(), None);
        assert!(foul.landing().is_some());
        assert_eq!(miss.timing_class(), TimingClass::Miss);
        assert_eq!(miss.distance().value(), 0.0);
        assert_eq!(miss.hit_type(), None);
        assert_eq!(miss.zone(), None);
        assert_eq!(miss.landing(), None);
        assert!(!miss.fair());
    }

    #[test]
    fn a_fair_hit_records_its_type_zone_and_landing() {
        let ideal = SwingResult::resolve(1, 60, 60, 45..=75, 0);

        assert!(ideal.fair());
        assert!(ideal.hit_type().is_some());
        assert_eq!(ideal.zone(), Some(FieldZone::Center));
        assert_eq!(ideal.load_timing(), LoadTiming::None);
        assert!(!ideal.sweet_spot());
        let landing = ideal.landing().expect("a hit lands");
        assert!(ideal.is_home_run());
        assert!(
            (landing.length() - 325.0).abs() < 0.01,
            "a home run is judged where it crosses the fence"
        );

        let single = SwingResult::resolve(1, 67, 60, 45..=75, 0);
        let landing = single.landing().expect("a hit lands");
        assert!(!single.is_home_run());
        assert_eq!(landing.y, 0.0);
        assert!(
            (landing.length() - single.distance().value()).abs() < 0.01,
            "a ball in the park is judged where it first lands"
        );
    }

    #[test]
    fn bounds_result_distance_and_launch_speed() {
        let result = SwingResult::resolve(6, 60, 60, 45..=75, 0);

        assert!(result.distance().value() <= 600.0);
        assert!(result.launch().exit_speed() <= 130.0);
    }

    #[test]
    fn flight_outcome_rewards_ideal_timing() {
        let ideal = SwingResult::resolve(1, 60, 60, 45..=75, 0);
        let early = SwingResult::resolve(1, 53, 60, 45..=75, 0);
        let late = SwingResult::resolve(1, 67, 60, 45..=75, 0);

        assert!(ideal.is_home_run());
        assert!(ideal.points() > early.points().max(late.points()));
        assert!(!early.is_home_run());
        assert!(!late.is_home_run());
        assert!(ideal.distance() > early.distance());
        assert!(ideal.distance() > late.distance());
    }

    #[test]
    fn early_contact_is_pulled_left_and_late_contact_pushed_right() {
        for seed in 0..10 {
            let spray = |step| {
                spray_deg_of(
                    SwingResult::resolve(1, step, 60, 45..=75, seed)
                        .landing()
                        .unwrap(),
                )
            };
            let (early, ideal, late) = (spray(52), spray(60), spray(68));
            assert!(
                early > 9.0,
                "seed {seed}: early lands left of center, got {early}"
            );
            assert!(
                ideal.abs() < 27.0,
                "seed {seed}: ideal stays between the gaps, got {ideal}"
            );
            assert!(
                late < -9.0,
                "seed {seed}: late lands right of center, got {late}"
            );
        }
    }

    #[test]
    fn a_ball_landing_foul_scores_nothing() {
        // Late contact near the window end is aimed at the right-field line; some seeds land foul.
        let foul = (0..200)
            .map(|seed| SwingResult::resolve(1, 75, 60, 45..=75, seed))
            .find(|result| !result.fair())
            .expect("some late swings slice foul");
        assert_eq!(foul.timing_class(), TimingClass::Late);
        assert_eq!(foul.points(), 0);
        assert_eq!(foul.zone(), None);
        assert!(!foul.is_home_run());
        assert!(spray_deg_of(foul.landing().unwrap()) < -45.0);
    }
}
