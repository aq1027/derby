use bevy::math::Vec3;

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
        Feet::from_value(Vec3::new(self.position.x, 0.0, self.position.z).length())
    }

    pub fn advance(&mut self) -> bool {
        if self.landed {
            return false;
        }

        self.velocity.y -= GRAVITY_FEET_PER_SECOND_SQUARED * FIXED_STEP_SECONDS;
        self.position += self.velocity * FIXED_STEP_SECONDS;
        self.elapsed_steps += 1;

        if self.distance().value() >= DEFAULT_FENCE_DISTANCE_FEET
            && self.position.y >= HOME_RUN_HEIGHT_FEET
        {
            self.crossed_fence = true;
        }

        if self.position.y <= 0.0 || self.elapsed_steps >= MAX_FLIGHT_STEPS {
            self.position.y = self.position.y.max(0.0);
            self.landed = true;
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
    use bevy::math::Vec3;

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
}
