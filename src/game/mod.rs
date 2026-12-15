pub mod ball_flight;
pub mod hitting;
pub mod pitch;
pub mod pitching;
pub mod scoring;
pub mod state;
pub mod swing;

use bevy::app::{App, Plugin};
use bevy::math::Vec3;
use bevy::prelude::Message;

pub struct CoreGamePlugin;

impl Plugin for CoreGamePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<StartRound>();
        app.add_message::<SwingRequested>();
        app.add_message::<PitchResolved>();
        app.add_message::<PauseRequested>();
        app.add_message::<RestartRound>();
        app.add_message::<ReturnToTitle>();
        app.add_message::<SuspendRequested>();
    }
}

#[derive(Debug, Clone, Copy, Message)]
pub struct StartRound;

#[derive(Debug, Clone, Copy, Message)]
pub struct SwingRequested {
    /// Rule-clock step of the swing.
    pub fixed_step: u64,
    /// Rule-clock step at which the held load control went down; `None` if not held at the swing.
    pub load_started_step: Option<u64>,
}

impl SwingRequested {
    /// The load start the rules may use: one later than the swing is treated as no load.
    pub fn valid_load_start(&self) -> Option<u64> {
        self.load_started_step
            .filter(|&started| started <= self.fixed_step)
    }
}

#[derive(Debug, Clone, Copy, Message)]
pub struct PitchResolved {
    pub pitch_id: u64,
}

#[derive(Debug, Clone, Copy, Message)]
pub struct PauseRequested;

#[derive(Debug, Clone, Copy, Message)]
pub struct RestartRound;

#[derive(Debug, Clone, Copy, Message)]
pub struct ReturnToTitle;

/// Pause-only request used by browser visibility loss; unlike `PauseRequested` it never resumes.
#[derive(Debug, Clone, Copy, Message)]
pub struct SuspendRequested;

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Feet(f32);

impl Feet {
    pub const ZERO: Self = Self(0.0);

    pub fn from_value(value: f32) -> Self {
        Self(if value.is_finite() {
            value.max(0.0)
        } else {
            0.0
        })
    }

    pub fn value(self) -> f32 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NormalizedDirection(Vec3);

impl NormalizedDirection {
    pub fn try_from_vec(vector: Vec3) -> Option<Self> {
        if !vector.is_finite() || vector.length_squared() <= f32::EPSILON {
            return None;
        }

        Some(Self(vector.normalize()))
    }

    pub fn value(self) -> Vec3 {
        self.0
    }
}

pub fn clamp_nonnegative(value: f32, maximum: f32) -> f32 {
    if !value.is_finite() || maximum <= 0.0 {
        return 0.0;
    }

    value.clamp(0.0, maximum)
}

#[cfg(test)]
mod tests {
    use bevy::math::Vec3;

    use super::{Feet, NormalizedDirection, SwingRequested, clamp_nonnegative};

    #[test]
    fn a_load_started_after_the_swing_counts_as_no_load() {
        let swing = |load_started_step| SwingRequested {
            fixed_step: 100,
            load_started_step,
        };
        assert_eq!(swing(None).valid_load_start(), None);
        assert_eq!(swing(Some(40)).valid_load_start(), Some(40));
        assert_eq!(swing(Some(100)).valid_load_start(), Some(100));
        assert_eq!(swing(Some(101)).valid_load_start(), None);
    }

    #[test]
    fn clamps_invalid_numeric_inputs() {
        assert_eq!(Feet::from_value(-5.0).value(), 0.0);
        assert_eq!(Feet::from_value(f32::NAN).value(), 0.0);
        assert_eq!(clamp_nonnegative(500.0, 400.0), 400.0);
    }

    #[test]
    fn accepts_only_normalizable_directions() {
        let direction = NormalizedDirection::try_from_vec(Vec3::new(3.0, 0.0, 4.0));
        assert!(direction.is_some());
        assert!((direction.expect("validated").value().length() - 1.0).abs() < f32::EPSILON);
        assert!(NormalizedDirection::try_from_vec(Vec3::ZERO).is_none());
        assert!(NormalizedDirection::try_from_vec(Vec3::splat(f32::NAN)).is_none());
    }
}
