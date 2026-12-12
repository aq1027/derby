use bevy::math::{Vec3, Vec3Swizzles};

use super::hitting::{is_fair_spray, spray_deg_of};
use super::{Feet, NormalizedDirection};

pub const GRAVITY_FEET_PER_SECOND_SQUARED: f32 = 32.174;
pub const DEFAULT_FENCE_DISTANCE_FEET: f32 = 325.0;
const FIXED_STEP_SECONDS: f32 = 1.0 / 120.0;
const MAX_FLIGHT_STEPS: u32 = 2_000;
pub const HOME_RUN_HEIGHT_FEET: f32 = 8.0;
pub const CONTACT_ORIGIN_FEET: Vec3 = Vec3::new(0.0, 3.0, 0.0);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BallFlight {
    position: Vec3,
    velocity: Vec3,
    elapsed_steps: u32,
    crossed_fence: bool,
    landed: bool,
    /// First ground contact, or the fence point (at ground level) for a ball leaving the field.
    landing: Option<Vec3>,
}

impl BallFlight {
    pub fn new(
        origin: Vec3,
        launch_speed: f32,
        launch_direction: NormalizedDirection,
    ) -> Option<Self> {
        if !origin.is_finite() || !launch_speed.is_finite() || launch_speed <= 0.0 {
            return None;
        }

        Some(Self {
            position: origin,
            velocity: launch_direction.value() * launch_speed,
            elapsed_steps: 0,
            crossed_fence: false,
            landed: false,
            landing: None,
        })
    }

    pub fn position(&self) -> Vec3 {
        self.position
    }

    pub fn is_complete(&self) -> bool {
        self.landed
    }

    pub fn is_home_run(&self) -> bool {
        self.crossed_fence
    }

    pub fn distance(&self) -> Feet {
        Feet::from_value(self.position.xz().length())
    }

    /// Where the ball is judged: its first ground contact, or where it crossed the fence for a
    /// home run (FR-009, FR-010). `None` until then.
    pub fn landing(&self) -> Option<Vec3> {
        self.landing
    }

    /// Spray angle of the landing point (of the ball now, before it lands), in degrees.
    pub fn landing_spray_deg(&self) -> f32 {
        spray_deg_of(self.landing.unwrap_or(self.position))
    }

    /// Whether the landing point is in fair territory; on the line is fair.
    pub fn fair(&self) -> bool {
        is_fair_spray(self.landing_spray_deg())
    }

    pub fn advance(&mut self) -> bool {
        if self.landed {
            return false;
        }

        let before = self.position;
        self.velocity.y -= GRAVITY_FEET_PER_SECOND_SQUARED * FIXED_STEP_SECONDS;
        self.position += self.velocity * FIXED_STEP_SECONDS;
        self.elapsed_steps += 1;

        // The fence is judged once, where the ball crosses it.
        let (was, now) = (before.xz().length(), self.position.xz().length());
        if self.landing.is_none()
            && was < DEFAULT_FENCE_DISTANCE_FEET
            && now >= DEFAULT_FENCE_DISTANCE_FEET
        {
            let share = (DEFAULT_FENCE_DISTANCE_FEET - was) / (now - was);
            let crossing = before.lerp(self.position, share);
            if crossing.y >= HOME_RUN_HEIGHT_FEET {
                self.crossed_fence = true;
                self.landing = Some(Vec3::new(crossing.x, 0.0, crossing.z));
            }
        }

        if self.position.y <= 0.0 {
            // End exactly where the path meets the ground, not one step below it.
            let share = before.y / (before.y - self.position.y);
            self.position = before.lerp(self.position, share.clamp(0.0, 1.0));
            self.position.y = 0.0;
            self.landed = true;
        } else if self.elapsed_steps >= MAX_FLIGHT_STEPS {
            self.landed = true;
        }
        if self.landed && self.landing.is_none() {
            self.landing = Some(Vec3::new(self.position.x, 0.0, self.position.z));
        }

        true
    }
}

/// Simulates a contact launch from the plate to landing, returning the final flight and its per-step path.
pub fn simulate_flight(
    launch_speed: f32,
    launch_direction: NormalizedDirection,
) -> Option<(BallFlight, Vec<Vec3>)> {
    let mut flight = BallFlight::new(CONTACT_ORIGIN_FEET, launch_speed, launch_direction)?;
    let mut path = vec![flight.position()];
    while flight.advance() {
        path.push(flight.position());
    }

    Some((flight, path))
}

#[cfg(test)]
mod tests {
    use bevy::math::{Vec3, Vec3Swizzles};

    use super::{BallFlight, simulate_flight};
    use crate::game::NormalizedDirection;

    #[test]
    fn completes_with_bounded_distance() {
        let direction = NormalizedDirection::try_from_vec(Vec3::new(0.0, 0.7, 1.0)).unwrap();
        let mut flight = BallFlight::new(Vec3::new(0.0, 3.0, 0.0), 115.0, direction).unwrap();

        for _ in 0..2_001 {
            if flight.is_complete() {
                break;
            }
            flight.advance();
        }

        assert!(flight.is_complete());
        assert!(flight.distance().value() <= 1_000.0);
    }

    #[test]
    fn marks_a_high_fence_crossing_as_home_run() {
        let direction = NormalizedDirection::try_from_vec(Vec3::new(0.0, 0.8, 1.0)).unwrap();
        let mut flight = BallFlight::new(Vec3::new(0.0, 3.0, 0.0), 120.0, direction).unwrap();

        while !flight.is_complete() {
            flight.advance();
        }

        assert!(flight.is_home_run());
    }

    #[test]
    fn simulated_path_ends_at_the_landed_flight() {
        let direction = NormalizedDirection::try_from_vec(Vec3::new(0.0, 0.7, 1.0)).unwrap();
        let (flight, path) = simulate_flight(100.0, direction).unwrap();

        assert!(flight.is_complete());
        assert_eq!(path.last().copied(), Some(flight.position()));
        assert!(simulate_flight(0.0, direction).is_none());
    }

    // --- US1: fair or foul where the ball lands (FR-009, FR-010) ---

    use crate::game::hitting::{FieldZone, Launch, spray_deg_of};

    fn fly(spray_deg: f32, launch_deg: f32, speed: f32) -> BallFlight {
        let launch = Launch::new(spray_deg, launch_deg, speed, 0.0, 0.0, false);
        simulate_flight(launch.exit_speed(), launch.direction())
            .unwrap()
            .0
    }

    #[test]
    fn a_landing_on_either_foul_line_is_fair() {
        for line in [45.0, -45.0] {
            let flight = fly(line, 30.0, 80.0);
            assert!(!flight.is_home_run());
            assert!((flight.landing_spray_deg() - line).abs() < 1e-3);
            assert!(flight.fair(), "{line}° is on the line");
        }
        assert!(!fly(45.5, 30.0, 80.0).fair());
        assert!(!fly(-45.5, 30.0, 80.0).fair());
    }

    #[test]
    fn landing_zones_follow_the_landing_spray() {
        let zone = |spray| FieldZone::from_spray_deg(fly(spray, 30.0, 80.0).landing_spray_deg());
        assert_eq!(zone(45.0), Some(FieldZone::LeftLine));
        assert_eq!(zone(27.0), Some(FieldZone::LeftCenter));
        assert_eq!(zone(9.0), Some(FieldZone::Center));
        assert_eq!(zone(0.0), Some(FieldZone::Center));
        assert_eq!(zone(-9.0), Some(FieldZone::Center));
        assert_eq!(zone(-27.0), Some(FieldZone::RightCenter));
        assert_eq!(zone(-45.0), Some(FieldZone::RightLine));
        assert_eq!(zone(60.0), None);
    }

    #[test]
    fn a_ball_that_lands_records_its_first_ground_contact() {
        let flight = fly(-20.0, 30.0, 80.0);
        let landing = flight.landing().expect("the ball landed");
        assert_eq!(landing.y, 0.0);
        assert!((flight.distance().value() - landing.xz().length()).abs() < 1e-3);
        assert!((spray_deg_of(landing) + 20.0).abs() < 1e-3);
    }

    #[test]
    fn a_fence_crossing_is_judged_at_the_crossing() {
        let flight = fly(30.0, 30.0, 140.0);
        assert!(flight.is_home_run());
        let landing = flight
            .landing()
            .expect("a home run records the fence point");
        assert!(
            (landing.xz().length() - 325.0).abs() < 0.01,
            "landing at the fence, not where the ball later comes down: {landing}"
        );
        assert!(flight.distance().value() > 325.0);
        assert!((flight.landing_spray_deg() - 30.0).abs() < 1e-3);
        assert!(flight.fair());
    }
}
