use std::ops::RangeInclusive;

use bevy::math::Vec3;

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
        let distance = match timing_class {
            TimingClass::Ideal => 420.0 + seed_variation,
            TimingClass::Early | TimingClass::Late => 180.0 + 180.0 * ideal_bonus,
            TimingClass::Foul => 120.0,
            TimingClass::Miss => 0.0,
        };
        let launch_speed = match timing_class {
            TimingClass::Ideal => 115.0 + seed_variation / 2.0,
            TimingClass::Early | TimingClass::Late => 75.0 + 30.0 * ideal_bonus,
            TimingClass::Foul => 70.0,
            TimingClass::Miss => 0.0,
        };
        let lateral = match timing_class {
            TimingClass::Early => -0.2,
            TimingClass::Late => 0.25,
            TimingClass::Foul => 1.2,
            TimingClass::Ideal | TimingClass::Miss => 0.0,
        };
        let direction = NormalizedDirection::try_from_vec(Vec3::new(lateral, 0.72, 1.0))
            .expect("contact launch vector is non-zero");
        let distance = Feet::from_value(distance.min(600.0));
        let is_home_run = timing_class == TimingClass::Ideal && distance.value() >= 325.0;
        let points = if is_home_run {
            100
        } else if timing_class == TimingClass::Miss {
            0
        } else {
            (distance.value() / 4.0) as u32
        };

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
}
