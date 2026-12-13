//! The plate view (spec 005): a perspective camera from low behind home plate.
//!
//! The pitch shot shows the plate centered, the batter in the left box, and the pitcher in the
//! distance; on a hit the camera rises above home and turns to follow the ball, then eases back
//! before the next windup. Every pose is a pure function of the rule step and the app's cues, so a
//! paused game's camera holds still and a switch of views shows the right shot at once (research
//! R1, R2). The starting values below come from research R3-R8 and are tuned in the owner's browser
//! check, provided every check in contracts/plate-view.md still passes.

use std::ops::RangeInclusive;

use bevy::prelude::*;

/// The pitch shot's eye: on the pitch line, about the batter's eye height, behind the plate (R3).
pub const PITCH_EYE: Vec3 = Vec3::new(0.0, 1.8, -6.5);
/// Where the pitch shot faces; tilts down about 6° so the plate clears the bottom HUD band (R3).
pub const PITCH_LOOK_AT: Vec3 = Vec3::new(0.0, 0.5, 5.0);
/// The pitch shot's vertical field of view, in degrees, at the 16:9 reference aspect (R3).
pub const PITCH_FOV_DEG: f32 = 38.0;
/// Below this aspect the vertical field of view widens to keep the 16:9 horizontal view (R3).
pub const REFERENCE_ASPECT: f32 = 16.0 / 9.0;
/// Depth past the plate where an unhit ball, already below the screen, is hidden (R4).
pub const PLATE_VIEW_BALL_EXIT_DEPTH: f32 = -4.6;
/// The tallest an unhit ball may be drawn, as a share of the screen height (R4, FR-002a).
pub const MAX_BALL_SCREEN_FRACTION: f32 = 0.25;
/// Rule steps the pitch shot holds after the bat meets the ball, before the follow begins (R5).
pub const FOLLOW_HOLD_STEPS: u64 = 6;
/// Rule steps the eye takes to rise from the pitch eye to the follow eye (R5).
pub const FOLLOW_RISE_STEPS: u64 = 48;
/// The follow's eye: above and behind home plate, never out over the field (R5).
pub const FOLLOW_EYE: Vec3 = Vec3::new(0.0, 6.0, -8.0);
/// Shown flight points averaged for the follow's aim, so the turn lags the ball smoothly (R5).
pub const FOLLOW_AIM_LAG_POINTS: usize = 24;
/// The narrowest follow field of view, in degrees, reached at `FOLLOW_ZOOM_FAR_DISTANCE` (R5).
pub const FOLLOW_MIN_FOV_DEG: f32 = 24.0;
/// Aim distance, in scene units, at and inside which the follow keeps the pitch field of view (R5).
pub const FOLLOW_ZOOM_NEAR_DISTANCE: f32 = 10.0;
/// Aim distance, in scene units, at and beyond which the follow uses `FOLLOW_MIN_FOV_DEG` (R5).
pub const FOLLOW_ZOOM_FAR_DISTANCE: f32 = 50.0;
/// The steepest the follow looks up, in degrees, so a pop-up keeps the horizon in view (R5).
pub const FOLLOW_MAX_ELEVATION_DEG: f32 = 55.0;
/// Where the followed ball stays, as screen fractions from the top-left corner (R5, R10).
pub const FOLLOW_BAND: Rect = Rect {
    min: Vec2::new(0.10, 0.25),
    max: Vec2::new(0.90, 0.80),
};
/// Rule steps the camera takes to ease back to the pitch shot once the ball is at rest (R6).
pub const RETURN_STEPS: u64 = 60;
/// The most the eye may move in one rule step, in scene units (R5, SC-004).
pub const MAX_EYE_STEP: f32 = 0.15;
/// The most the view direction may turn in one rule step, in degrees (R5, SC-004).
pub const MAX_TURN_STEP_DEG: f32 = 1.5;
/// The most the field of view may change in one rule step, in degrees (R5, SC-004).
pub const MAX_FOV_STEP_DEG: f32 = 0.5;
/// The reduced-motion hit shot's eye: still, raised, behind home (R7).
pub const REDUCED_MOTION_EYE: Vec3 = Vec3::new(0.0, 8.0, -9.0);
/// The vertical fields of view, in degrees, the reduced-motion shot may fit itself into (R7).
pub const REDUCED_MOTION_FOV_RANGE: RangeInclusive<f32> = 24.0..=60.0;
/// Camera shake in the plate view, as a share of the side view's offset (R8).
pub const PLATE_VIEW_SHAKE_SCALE: f32 = 0.5;

/// What the plate view draws for one frame (data-model.md `PlateViewPose`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlateViewPose {
    /// Camera position, in scene units.
    pub eye: Vec3,
    /// The point the camera faces; up is +Y.
    pub look_at: Vec3,
    /// Vertical field of view in degrees, after the narrow-window widening.
    pub vertical_fov_deg: f32,
}

impl PlateViewPose {
    /// The still pitch shot for a window of the given aspect (width over height) (R3).
    pub fn pitch_shot(aspect: f32) -> Self {
        Self {
            eye: PITCH_EYE,
            look_at: PITCH_LOOK_AT,
            vertical_fov_deg: widened_vertical_fov_deg(PITCH_FOV_DEG, aspect),
        }
    }

    /// The camera transform: at `eye`, facing `look_at`, with +Y up.
    pub fn transform(&self) -> Transform {
        Transform::from_translation(self.eye).looking_at(self.look_at, Vec3::Y)
    }

    /// The perspective projection for a window of the given aspect.
    pub fn projection(&self, aspect: f32) -> PerspectiveProjection {
        PerspectiveProjection {
            fov: self.vertical_fov_deg.to_radians(),
            aspect_ratio: aspect,
            ..default()
        }
    }
}

/// The vertical field of view that keeps a 16:9 window's horizontal view when the window is
/// narrower than 16:9; wider windows keep `reference_fov_deg` (R3).
pub fn widened_vertical_fov_deg(reference_fov_deg: f32, aspect: f32) -> f32 {
    if !(aspect.is_finite() && aspect > 0.0) || aspect >= REFERENCE_ASPECT {
        return reference_fov_deg;
    }
    let half_width = (reference_fov_deg.to_radians() * 0.5).tan() * REFERENCE_ASPECT;
    (2.0 * (half_width / aspect).atan()).to_degrees()
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use super::{PITCH_EYE, PITCH_FOV_DEG, PITCH_LOOK_AT, PlateViewPose, REFERENCE_ASPECT};

    fn horizontal_half_tan(pose: &PlateViewPose, aspect: f32) -> f32 {
        (pose.vertical_fov_deg.to_radians() * 0.5).tan() * aspect
    }

    #[test]
    fn the_pose_looks_from_its_eye_to_its_target_with_y_up() {
        let pose = PlateViewPose {
            eye: Vec3::new(1.0, 2.0, -3.0),
            look_at: Vec3::new(0.0, 6.0, 20.0),
            vertical_fov_deg: 30.0,
        };
        let transform = pose.transform();
        assert_eq!(transform.translation, pose.eye);
        let toward = (pose.look_at - pose.eye).normalize();
        assert!(transform.forward().dot(toward) > 0.999_99);
        assert!(transform.right().y.abs() < 1e-5, "no roll");
        assert!(transform.up().y > 0.0);

        let projection = pose.projection(16.0 / 9.0);
        assert!((projection.fov - 30.0_f32.to_radians()).abs() < 1e-6);
        assert_eq!(projection.aspect_ratio, 16.0 / 9.0);
    }

    #[test]
    fn the_pitch_shot_uses_its_constants_at_16_9_and_wider() {
        for aspect in [REFERENCE_ASPECT, 21.0 / 9.0, 32.0 / 9.0] {
            let pose = PlateViewPose::pitch_shot(aspect);
            assert_eq!(pose.eye, PITCH_EYE);
            assert_eq!(pose.look_at, PITCH_LOOK_AT);
            assert_eq!(pose.vertical_fov_deg, PITCH_FOV_DEG, "{aspect}");
        }
    }

    #[test]
    fn narrow_windows_widen_the_vertical_view_to_keep_the_16_9_width() {
        let reference = PlateViewPose::pitch_shot(REFERENCE_ASPECT);
        let reference_width = horizontal_half_tan(&reference, REFERENCE_ASPECT);
        let mut previous = PITCH_FOV_DEG;
        for aspect in [16.0 / 10.0, 4.0 / 3.0, 1.0, 390.0 / 844.0] {
            let pose = PlateViewPose::pitch_shot(aspect);
            assert!(
                pose.vertical_fov_deg > previous,
                "{aspect}: widens as it narrows"
            );
            assert!(pose.vertical_fov_deg < 180.0);
            assert!(
                (horizontal_half_tan(&pose, aspect) - reference_width).abs() < 1e-4,
                "{aspect}: the horizontal view matches 16:9"
            );
            previous = pose.vertical_fov_deg;
        }
        for bad in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            assert_eq!(
                PlateViewPose::pitch_shot(bad).vertical_fov_deg,
                PITCH_FOV_DEG
            );
        }
    }
}
