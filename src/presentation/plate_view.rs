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
pub const PITCH_EYE: Vec3 = Vec3::new(0.0, 1.8, -5.5);
/// Where the pitch shot faces; tilts down about 6° so the plate clears the bottom HUD band (R3).
pub const PITCH_LOOK_AT: Vec3 = Vec3::new(0.0, 0.5, 5.0);
/// The pitch shot's vertical field of view, in degrees, at the 16:9 reference aspect (R3).
pub const PITCH_FOV_DEG: f32 = 38.0;
/// Below this aspect the vertical field of view widens to keep the 16:9 horizontal view (R3).
pub const REFERENCE_ASPECT: f32 = 16.0 / 9.0;
/// Depth past the plate where an unhit ball, already below the screen, is hidden (R4).
pub const PLATE_VIEW_BALL_EXIT_DEPTH: f32 = -5.0;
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
/// The ball's drawn radius in the plate view, in scene units: about 4.3 times a real ball's,
/// still readable at the release, where the side view's larger ball read as a softball up close
/// (owner's US1 browser check).
pub const PLATE_VIEW_BALL_RADIUS: f32 = 0.08;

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

/// Projection helpers shared by the plate view's framing tests.
#[cfg(test)]
pub(crate) mod test_view {
    use bevy::camera::CameraProjection;
    use bevy::prelude::*;

    use super::PlateViewPose;

    /// The pitch shot's checked windows: four 16:9 sizes and a 4:3 one (contracts/plate-view.md).
    pub const PITCH_SHOT_VIEWPORTS: [Vec2; 5] = [
        Vec2::new(960.0, 540.0),
        Vec2::new(1280.0, 720.0),
        Vec2::new(1920.0, 1080.0),
        Vec2::new(2560.0, 1440.0),
        Vec2::new(1024.0, 768.0),
    ];
    /// A point counts as in view when it sits this far inside the screen's edges.
    pub const EDGE_MARGIN: f32 = 0.0075;
    pub use super::PLATE_VIEW_BALL_RADIUS as BALL_RADIUS;

    /// A pose seen in a window: projects scene points to screen fractions from the top-left.
    pub struct ScreenView {
        clip_from_world: Mat4,
        view_from_world: Mat4,
    }

    impl ScreenView {
        pub fn new(pose: &PlateViewPose, viewport: Vec2) -> Self {
            let mut projection = pose.projection(viewport.x / viewport.y);
            projection.update(viewport.x, viewport.y);
            let view_from_world = pose.transform().to_matrix().inverse();
            Self {
                clip_from_world: projection.get_clip_from_view() * view_from_world,
                view_from_world,
            }
        }

        /// Screen fractions (x across, y down) of a point, or `None` behind the eye.
        pub fn screen(&self, point: Vec3) -> Option<Vec2> {
            if self.view_from_world.transform_point3(point).z >= 0.0 {
                return None;
            }
            let ndc = self.clip_from_world.project_point3(point);
            Some(Vec2::new((ndc.x + 1.0) * 0.5, (1.0 - ndc.y) * 0.5))
        }

        pub fn in_view(&self, point: Vec3) -> bool {
            self.screen(point).is_some_and(|at| {
                at.cmpge(Vec2::splat(EDGE_MARGIN)).all()
                    && at.cmple(Vec2::splat(1.0 - EDGE_MARGIN)).all()
            })
        }

        /// The drawn height of a ball of `radius` at `center`, as a share of the screen height.
        pub fn drawn_height(&self, center: Vec3, radius: f32) -> f32 {
            let distance = -self.view_from_world.transform_point3(center).z;
            // The projection's Y scale is clip_from_view[1][1]; NDC spans 2 per screen height.
            let scale = (self.clip_from_world * self.view_from_world.inverse())
                .y_axis
                .y;
            radius * 2.0 * scale / distance * 0.5
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use super::test_view::{BALL_RADIUS, PITCH_SHOT_VIEWPORTS, ScreenView};
    use super::{PITCH_EYE, PITCH_FOV_DEG, PITCH_LOOK_AT, PlateViewPose, REFERENCE_ASPECT};
    use crate::app::{PITCH_WINDOW_END, PITCH_WINDOW_START, meet_contact_step, new_pitch};
    use crate::game::hitting::{LOAD_FADE_STEPS, LOAD_FULL_STEPS, LOAD_HOLD_STEPS};
    use crate::presentation::figures::{
        BAT_LENGTH, BATTER_FOLLOW_THROUGH_STEPS, FigureKind, HEAD_CENTER, Joint,
        PITCHER_FOLLOW_THROUGH_STEPS, Pose, RELEASE_STEP, Side, ankle_position, bat_point,
        batter_contact_pose, batter_follow_through, batter_load_pose, batter_stance, figure_points,
        forward_kinematics, hand_position, pitcher_anchor, pitcher_pose,
    };
    use crate::presentation::stadium::{
        BATTERS_BOX_CENTER, BATTERS_BOX_SIZE, HOME_PLATE_HEIGHT, HOME_PLATE_POINTS,
    };
    use crate::presentation::theme::zones;

    fn pitch_shot_view(viewport: Vec2) -> ScreenView {
        ScreenView::new(
            &PlateViewPose::pitch_shot(viewport.x / viewport.y),
            viewport,
        )
    }

    fn batter_poses_through_the_swing() -> Vec<Pose> {
        let pitch = new_pitch(0);
        let mut poses = vec![batter_stance()];
        for held in 0..=LOAD_FULL_STEPS + LOAD_HOLD_STEPS + LOAD_FADE_STEPS + 12 {
            poses.push(batter_load_pose(held));
        }
        for step in PITCH_WINDOW_START..=PITCH_WINDOW_END {
            let contact = batter_contact_pose(pitch.position_at(meet_contact_step(&pitch, step)));
            for since in 0..=BATTER_FOLLOW_THROUGH_STEPS {
                poses.push(batter_follow_through(&contact, since as f32));
            }
        }
        poses
    }

    /// Rough solid parts of a posed batter, as capsules (start, end, radius), bat included.
    fn batter_capsules(pose: &Pose) -> Vec<(Vec3, Vec3, f32)> {
        let joints = forward_kinematics(FigureKind::Batter.anchor(), pose);
        let at = |joint: Joint| joints[joint.index()].translation;
        let head = joints[Joint::Neck.index()].transform_point(HEAD_CENTER);
        let mut capsules = vec![
            (at(Joint::Pelvis), at(Joint::Neck), 0.25),
            (head, head, 0.2),
            (
                bat_point(&joints, 0.0),
                bat_point(&joints, BAT_LENGTH),
                0.08,
            ),
        ];
        for side in Side::BOTH {
            capsules.push((at(side.shoulder()), at(side.elbow()), 0.11));
            capsules.push((at(side.elbow()), hand_position(&joints, side), 0.11));
            capsules.push((at(side.hip()), at(side.knee()), 0.13));
            capsules.push((at(side.knee()), ankle_position(&joints, side), 0.13));
        }
        capsules
    }

    /// The least distance between segment `a0`-`a1` and segment `b0`-`b1`, by sampling `b`.
    fn segment_distance(a0: Vec3, a1: Vec3, b0: Vec3, b1: Vec3) -> f32 {
        (0..=24)
            .map(|i| {
                let point = b0.lerp(b1, i as f32 / 24.0);
                let along = a1 - a0;
                let t = ((point - a0).dot(along) / along.length_squared()).clamp(0.0, 1.0);
                point.distance(a0 + along * t)
            })
            .fold(f32::INFINITY, f32::min)
    }

    #[test]
    fn the_pitch_shot_centers_the_plate_with_both_boxes_in_view() {
        for viewport in PITCH_SHOT_VIEWPORTS {
            let view = pitch_shot_view(viewport);
            let lift = Vec3::Y * HOME_PLATE_HEIGHT;
            for corner in HOME_PLATE_POINTS {
                assert!(
                    view.in_view(corner + lift),
                    "{viewport}: plate corner {corner}"
                );
            }
            let center = HOME_PLATE_POINTS.iter().sum::<Vec3>() / 5.0 + lift;
            let centered = view.screen(center).unwrap();
            assert!(
                (centered.x - 0.5).abs() <= 0.02,
                "{viewport}: plate at {centered}"
            );

            let half = Vec3::new(BATTERS_BOX_SIZE.x, 0.0, BATTERS_BOX_SIZE.y) * 0.5;
            for side in [-1.0, 1.0] {
                let box_center = BATTERS_BOX_CENTER * Vec3::new(side, 1.0, 1.0);
                for corner in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
                    let point = box_center + half * Vec3::new(corner.0, 0.0, corner.1) + lift;
                    assert!(view.in_view(point), "{viewport}: box corner {point}");
                }
            }
        }
    }

    #[test]
    fn the_pitch_shot_shows_the_whole_windup_and_every_batter_pose() {
        let batter = batter_poses_through_the_swing();
        for viewport in PITCH_SHOT_VIEWPORTS {
            let view = pitch_shot_view(viewport);
            for step in 0..=RELEASE_STEP + PITCHER_FOLLOW_THROUGH_STEPS {
                let pose = pitcher_pose(step as f32);
                for point in figure_points(FigureKind::Pitcher, pitcher_anchor(), &pose) {
                    assert!(
                        view.in_view(point),
                        "{viewport}: pitcher at step {step}: {point}"
                    );
                }
            }
            for (index, pose) in batter.iter().enumerate() {
                for point in figure_points(FigureKind::Batter, FigureKind::Batter.anchor(), pose) {
                    assert!(
                        view.in_view(point),
                        "{viewport}: batter pose {index}: {point}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_pitch_is_seen_the_whole_way_in_and_grows_as_it_comes() {
        let pitch = new_pitch(0);
        let deepest = pitch.position_at(PITCH_WINDOW_END);
        let mut blockers = vec![batter_stance()];
        for held in 0..=LOAD_FULL_STEPS + LOAD_HOLD_STEPS + LOAD_FADE_STEPS + 12 {
            blockers.push(batter_load_pose(held));
        }
        let blockers: Vec<_> = blockers.iter().map(batter_capsules).collect();

        for viewport in PITCH_SHOT_VIEWPORTS {
            let view = pitch_shot_view(viewport);
            for step in 0..=PITCH_WINDOW_END {
                let ball = pitch.position_at(step);
                let at = view.screen(ball).expect("in front of the eye");
                assert!(view.in_view(ball), "{viewport}: ball at step {step}: {at}");
                let in_meter = (zones::METER_TOP / 100.0..=zones::METER_BOTTOM / 100.0)
                    .contains(&at.y)
                    && (0.30..=0.70).contains(&at.x);
                assert!(
                    !in_meter,
                    "{viewport}: ball in the meter zone at step {step}: {at}"
                );
                for (pose, capsules) in blockers.iter().enumerate() {
                    for &(start, end, radius) in capsules {
                        assert!(
                            segment_distance(PITCH_EYE, ball, start, end) > radius,
                            "{viewport}: load pose {pose} covers the ball at step {step}"
                        );
                    }
                }
            }
            let release = view.drawn_height(pitch.position_at(0), BALL_RADIUS);
            let late = view.drawn_height(deepest, BALL_RADIUS);
            assert!(late >= release * 1.5, "{viewport}: {release} to {late}");
        }
    }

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
