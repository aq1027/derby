use std::ops::RangeInclusive;

use bevy::math::Vec3;

#[derive(Debug, Clone, PartialEq)]
pub struct Pitch {
    id: u64,
    release_position: Vec3,
    velocity: Vec3,
    elapsed_steps: u64,
    ideal_contact_step: u64,
    valid_window: RangeInclusive<u64>,
    has_been_swung: bool,
}

impl Pitch {
    pub fn new(
        id: u64,
        release_position: Vec3,
        velocity: Vec3,
        ideal_contact_step: u64,
        valid_window: RangeInclusive<u64>,
    ) -> Option<Self> {
        if !release_position.is_finite()
            || !velocity.is_finite()
            || velocity.length_squared() <= f32::EPSILON
            || valid_window.is_empty()
            || !valid_window.contains(&ideal_contact_step)
        {
            return None;
        }

        Some(Self {
            id,
            release_position,
            velocity,
            elapsed_steps: 0,
            ideal_contact_step,
            valid_window,
            has_been_swung: false,
        })
    }

    pub fn id(&self) -> u64 {
        self.id
    }

    pub fn elapsed_steps(&self) -> u64 {
        self.elapsed_steps
    }

    pub fn release_position(&self) -> Vec3 {
        self.release_position
    }

    pub fn velocity(&self) -> Vec3 {
        self.velocity
    }

    pub fn ideal_contact_step(&self) -> u64 {
        self.ideal_contact_step
    }

    pub fn valid_window(&self) -> &RangeInclusive<u64> {
        &self.valid_window
    }

    pub fn has_been_swung(&self) -> bool {
        self.has_been_swung
    }

    pub fn advance(&mut self) {
        self.elapsed_steps += 1;
    }

    pub fn try_swing(&mut self, fixed_step: u64) -> bool {
        if self.has_been_swung || !self.valid_window.contains(&fixed_step) {
            return false;
        }

        self.has_been_swung = true;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::Pitch;
    use bevy::math::Vec3;

    #[test]
    fn rejects_invalid_windows_and_vectors() {
        assert!(Pitch::new(1, Vec3::ZERO, Vec3::ZERO, 10, 5..=15).is_none());
        assert!(Pitch::new(2, Vec3::ZERO, Vec3::X, 20, 5..=15).is_none());
    }
}
