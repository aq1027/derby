use std::ops::RangeInclusive;

use bevy::math::Vec3;

use super::ball_flight::simulate_flight;
use super::scoring::calculate_points;
use super::{Feet, NormalizedDirection, clamp_nonnegative};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimingClass {
    Early,
    Ideal,
    Late,
    Foul,
    Miss,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwingResult {
    timing_class: TimingClass,
    contact_offset: i64,
    launch_speed: f32,
    launch_direction: NormalizedDirection,
    distance: Feet,
    is_home_run: bool,
    points: u32,
}

impl SwingResult {
    pub fn new(
        timing_class: TimingClass,
        contact_offset: i64,
        launch_speed: f32,
        launch_direction: NormalizedDirection,
        distance: Feet,
        is_home_run: bool,
        points: u32,
    ) -> Self {
        let is_contact = timing_class != TimingClass::Miss;
        let distance = if is_contact { distance } else { Feet::ZERO };

        Self {
            timing_class,
            contact_offset,
            launch_speed: if is_contact {
                clamp_nonnegative(launch_speed, 130.0)
            } else {
                0.0
            },
            launch_direction,
            distance,
            is_home_run: is_contact && timing_class != TimingClass::Foul && is_home_run,
            points: if is_contact { points } else { 0 },
        }
    }

    pub fn resolve(
        pitch_id: u64,
        contact_step: u64,
        ideal_contact_step: u64,
        valid_window: RangeInclusive<u64>,
    ) -> Self {
        if !valid_window.contains(&contact_step) {
            return Self::new(
                TimingClass::Miss,
                contact_step as i64 - ideal_contact_step as i64,
                0.0,
                NormalizedDirection::try_from_vec(Vec3::Z).expect("constant direction is valid"),
                Feet::ZERO,
                false,
                0,
            );
        }

        let contact_offset = contact_step as i64 - ideal_contact_step as i64;
        let timing_class = if contact_step == *valid_window.start() {
            TimingClass::Foul
        } else if contact_offset.abs() <= 6 {
            TimingClass::Ideal
        } else if contact_offset < 0 {
            TimingClass::Early
        } else {
            TimingClass::Late
        };

        let ideal_bonus = 1.0 - (contact_offset.abs() as f32 / 36.0);
        let seed_variation = (pitch_id % 7) as f32 * 0.5;
        let launch_speed = match timing_class {
            TimingClass::Ideal => 115.0 + seed_variation / 2.0,
            TimingClass::Early | TimingClass::Late => 75.0 + 30.0 * ideal_bonus,
            TimingClass::Foul => 70.0,
            TimingClass::Miss => 0.0,
        };
        // Early contact is pulled low, late contact is sliced high; fouls leave the fair angle.
        let (lateral, vertical) = match timing_class {
            TimingClass::Early => (-0.2, 0.5),
            TimingClass::Late => (0.25, 0.9),
            TimingClass::Foul => (1.2, 0.6),
            TimingClass::Ideal | TimingClass::Miss => (0.0, 0.72),
        };
        let direction = NormalizedDirection::try_from_vec(Vec3::new(lateral, vertical, 1.0))
            .expect("contact launch vector is non-zero");
        let launch_speed = clamp_nonnegative(launch_speed, 130.0);
        let (distance, flight_home_run) = simulate_flight(launch_speed, direction)
            .map_or((0.0, false), |(flight, _)| {
                (flight.distance().value(), flight.is_home_run())
            });
        let distance = Feet::from_value(distance.min(600.0));
        let is_home_run = timing_class != TimingClass::Foul && flight_home_run;
        let points = calculate_points(distance, is_home_run);

        Self::new(
            timing_class,
            contact_offset,
            launch_speed,
            direction,
            distance,
            is_home_run,
            points,
        )
    }

    pub fn timing_class(&self) -> TimingClass {
        self.timing_class
    }

    pub fn contact_offset(&self) -> i64 {
        self.contact_offset
    }

    pub fn launch_speed(&self) -> f32 {
        self.launch_speed
    }

    pub fn launch_direction(&self) -> NormalizedDirection {
        self.launch_direction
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
}

#[cfg(test)]
mod tests {
    use super::{SwingResult, TimingClass};

    #[test]
    fn classifies_early_ideal_and_late_contact() {
        assert_eq!(
            SwingResult::resolve(1, 50, 60, 45..=75).timing_class(),
            TimingClass::Early
        );
        assert_eq!(
            SwingResult::resolve(2, 60, 60, 45..=75).timing_class(),
            TimingClass::Ideal
        );
        assert_eq!(
            SwingResult::resolve(3, 70, 60, 45..=75).timing_class(),
            TimingClass::Late
        );
    }

    #[test]
    fn maps_ideal_edge_and_miss_timing_bands() {
        let ideal_early_edge = SwingResult::resolve(1, 54, 60, 45..=75);
        let ideal_late_edge = SwingResult::resolve(1, 66, 60, 45..=75);
        let early_contact = SwingResult::resolve(1, 53, 60, 45..=75);
        let late_contact = SwingResult::resolve(1, 67, 60, 45..=75);
        let early_miss = SwingResult::resolve(1, 44, 60, 45..=75);
        let late_miss = SwingResult::resolve(1, 76, 60, 45..=75);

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
        let foul = SwingResult::resolve(4, 45, 60, 45..=75);
        let miss = SwingResult::resolve(5, 44, 60, 45..=75);

        assert_eq!(foul.timing_class(), TimingClass::Foul);
        assert!(!foul.is_home_run());
        assert_eq!(miss.timing_class(), TimingClass::Miss);
        assert_eq!(miss.distance().value(), 0.0);
    }

    #[test]
    fn bounds_result_distance_and_launch_speed() {
        let result = SwingResult::resolve(6, 60, 60, 45..=75);

        assert!(result.distance().value() <= 600.0);
        assert!(result.launch_speed() <= 130.0);
    }

    #[test]
    fn flight_outcome_rewards_ideal_timing() {
        let ideal = SwingResult::resolve(1, 60, 60, 45..=75);
        let early = SwingResult::resolve(1, 53, 60, 45..=75);
        let late = SwingResult::resolve(1, 67, 60, 45..=75);

        assert!(ideal.is_home_run());
        assert!(!early.is_home_run());
        assert!(!late.is_home_run());
        assert!(ideal.distance() > early.distance());
        assert!(ideal.distance() > late.distance());
        assert_ne!(early.launch_direction(), late.launch_direction());
    }
}
