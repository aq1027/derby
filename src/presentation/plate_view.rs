//! The plate view (spec 005): a perspective camera from low behind home plate.
//!
//! The pitch shot shows the plate centered, the batter in the left box, and the pitcher in the
//! distance; on a hit the camera rises above home and turns to follow the ball, then eases back
//! before the next windup. Every pose is a pure function of the rule step and the app's cues, so a
//! paused game's camera holds still and a switch of views shows the right shot at once (research
//! R1, R2). The starting values below come from research R3-R8 and are tuned in the owner's browser
//! check, provided every check in contracts/plate-view.md still passes.

use std::ops::RangeInclusive;

use bevy::math::Vec3Swizzles;
use bevy::prelude::*;

use crate::app::{CATCHER_GLOVE_DEPTH, HitFlightCue};
use crate::platform::persistence::CameraHeight;
use crate::presentation::animation::landing_marker_under;
use crate::presentation::figures::smoothstep;
use crate::presentation::stadium::FIELD_GROWTH;

/// The pitch shot's eye: on the pitch line behind the plate, as high as the player picks (R3,
/// spec 009 research R4). High is about the batter's eye height.
pub const fn pitch_eye(height: CameraHeight) -> Vec3 {
    match height {
        CameraHeight::High => Vec3::new(0.0, 1.8, -5.5),
        CameraHeight::Middle => Vec3::new(0.0, 1.45, -5.5),
        CameraHeight::Low => Vec3::new(0.0, 1.1, -5.5),
    }
}
/// Where the pitch shot faces: aimed so the zone stays at the same place on the screen at every
/// height, and the plate clears the bottom HUD band (R3, spec 009 research R4).
pub const fn pitch_look_at(height: CameraHeight) -> Vec3 {
    match height {
        CameraHeight::High => Vec3::new(0.0, 0.5, 5.0),
        CameraHeight::Middle => Vec3::new(0.0, 0.9, 5.0),
        CameraHeight::Low => Vec3::new(0.0, 1.2, 5.0),
    }
}
/// The pitch shot's vertical field of view, in degrees, at the 16:9 reference aspect (R3).
pub const PITCH_FOV_DEG: f32 = 38.0;
/// Below this aspect the vertical field of view widens to keep the 16:9 horizontal view (R3).
pub const REFERENCE_ASPECT: f32 = 16.0 / 9.0;
/// Depth past the plate where an unhit ball is hidden: the catcher's glove, which every late swing
/// meets the ball in front of (spec 009 research R8).
pub const PLATE_VIEW_BALL_EXIT_DEPTH: f32 = CATCHER_GLOVE_DEPTH;
/// The tallest an unhit ball may be drawn, as a share of the screen height (R4, FR-002a).
pub const MAX_BALL_SCREEN_FRACTION: f32 = 0.25;
/// Rule steps the pitch shot holds after the bat meets the ball, before the follow begins (R5).
pub const FOLLOW_HOLD_STEPS: u64 = 1;
/// The quickest the eye rises from the pitch eye to the follow eye, in rule steps (R5).
const FOLLOW_RISE_STEPS_MIN: u64 = 50;
/// The most the eye may move in one step of the rise, kept under `MAX_EYE_STEP` (spec 009 research
/// R6).
const FOLLOW_RISE_EYE_STEP: f32 = 0.148;
/// Rule steps the eye takes to rise from the pitch eye to the follow eye: longer from a lower
/// camera, which has further to climb (spec 009 research R6). The eased rise is fastest halfway, at
/// 1.5 times its average speed.
pub fn follow_rise_steps(height: CameraHeight) -> u64 {
    let distance = pitch_eye(height).distance(FOLLOW_EYE);
    FOLLOW_RISE_STEPS_MIN.max((1.5 * distance / FOLLOW_RISE_EYE_STEP).ceil() as u64)
}
/// The follow's eye: above and behind home plate, never out over the field (R5).
pub const FOLLOW_EYE: Vec3 = Vec3::new(0.0, 6.0, -8.0);
/// Shown flight points averaged for the follow's aim, so bounces do not jolt the turn (R5).
pub const FOLLOW_AIM_LAG_POINTS: usize = 9;
/// Share of the gap between the view and the aim the follow's turn closes each step (R5).
pub const FOLLOW_TURN_GAIN: f32 = 0.18;
/// The most the follow's turn speed may change in one rule step while the ball has room, in
/// degrees per step (R5).
pub const FOLLOW_TURN_ACCEL_DEG: f32 = 0.3;
/// The most the follow's turn speed may change in one rule step as the ball nears the screen's
/// edge, in degrees per step (R5).
pub const FOLLOW_URGENT_TURN_ACCEL_DEG: f32 = 6.0;
/// The follow's top turn speed while the ball has room, in degrees per step; it rises to
/// `MAX_TURN_STEP_DEG` as the ball nears the edge (R5).
pub const FOLLOW_CALM_TURN_DEG: f32 = 2.0;
/// How far from the screen's center, as a share of the half-screen, the ball may be before the
/// follow starts to hurry (R5).
pub const FOLLOW_CALM_EDGE: f32 = 0.3;
/// Path indices before the landing that the follow starts framing the landing marker too, so it
/// is in view when it appears (R5).
pub const FOLLOW_MARKER_LEAD_POINTS: usize = 90;
/// Share of the gap to the framing field of view the follow's zoom closes each step (R5).
pub const FOLLOW_ZOOM_GAIN: f32 = 0.2;
/// The most the follow's zoom speed may change in one rule step, in degrees per step (R5).
pub const FOLLOW_ZOOM_ACCEL_DEG: f32 = 0.1;
/// The narrowest follow field of view, in degrees, reached at `FOLLOW_ZOOM_FAR_DISTANCE` (R5).
pub const FOLLOW_MIN_FOV_DEG: f32 = 24.0;
/// Aim distance, in scene units, at and inside which the follow keeps the pitch field of view (R5).
pub const FOLLOW_ZOOM_NEAR_DISTANCE: f32 = 10.0;
/// Aim distance, in scene units, at and beyond which the follow uses `FOLLOW_MIN_FOV_DEG` (R5).
pub const FOLLOW_ZOOM_FAR_DISTANCE: f32 = 50.0 * FIELD_GROWTH;
/// The steepest the follow looks up, in degrees, so a pop-up keeps the horizon in view (R5).
pub const FOLLOW_MAX_ELEVATION_DEG: f32 = 65.0;
/// Until the rise ends the followed ball stays this far inside the screen's edges, as a share of
/// the screen; a hard-hit ball outruns any smooth turn at first (R5).
pub const FOLLOW_SCREEN_MARGIN: f32 = 0.05;
/// Where the followed ball stays once the rise ends, as screen fractions from the top-left
/// corner (R5, R10).
pub const FOLLOW_BAND: Rect = Rect {
    min: Vec2::new(0.10, 0.25),
    max: Vec2::new(0.90, 0.80),
};
/// Where the follow keeps the landing marker: anywhere on the screen but its very edges, so a short
/// pop-up's bounce and its mark do not need a wide view between them (spec 014 research R4).
const MARKER_BAND: Rect = Rect {
    min: Vec2::splat(0.05),
    max: Vec2::splat(0.95),
};
/// Rule steps the camera takes to ease back to the pitch shot once the ball is at rest (R6).
pub const RETURN_STEPS: u64 = 66;
/// The most the eye may move in one rule step, in scene units (R5, SC-004).
pub const MAX_EYE_STEP: f32 = 0.15;
/// The most the view direction may turn in one rule step, in degrees (R5, SC-004).
pub const MAX_TURN_STEP_DEG: f32 = 4.0;
/// The most the field of view may change in one rule step, in degrees (R5, SC-004).
pub const MAX_FOV_STEP_DEG: f32 = 0.5;
/// The reduced-motion hit shot's eye: still, raised, behind home (R7), as much further back than in
/// v0.7.0 as the field is bigger, so the longest hit fits (spec 014 research R5).
pub const REDUCED_MOTION_EYE: Vec3 = Vec3::new(0.0, 20.0, -72.0);
/// Where that eye was on v0.7.0's field, whose size of ball its shot keeps.
pub const REDUCED_MOTION_EYE_V070: Vec3 = Vec3::new(0.0, 12.0, -35.0);
/// The vertical fields of view, in degrees, the reduced-motion shot may fit itself into (R7).
pub const REDUCED_MOTION_FOV_RANGE: RangeInclusive<f32> = 24.0..=75.0;
/// Camera shake in the plate view, as a share of the side view's offset (R8).
pub const PLATE_VIEW_SHAKE_SCALE: f32 = 0.5;
/// The ball's drawn radius at the plate in the plate view, in scene units: about 1.4 times a real
/// ball's beside the players. The owner picked it by playing (spec 014 research R10).
pub const PLATE_VIEW_BALL_RADIUS: f32 = 0.052;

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
    /// The still pitch shot from `height` for a window of the given aspect (width over height) (R3).
    pub fn pitch_shot(height: CameraHeight, aspect: f32) -> Self {
        Self {
            eye: pitch_eye(height),
            look_at: pitch_look_at(height),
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

/// Which plate view shot applies (data-model.md `PlateShot`): worked out each frame, never stored.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PlateShot {
    /// The still pitch shot: also misses, no-swings, the title, and menus.
    Pitch,
    /// Rising from the pitch shot and following the hit; `rise` runs from 0 to 1.
    Follow { rise: f32 },
    /// Easing back to the pitch shot once the ball is at rest; `back` runs from 0 to 1.
    Return { back: f32 },
    /// With reduced motion: one still raised shot of the whole hit.
    ReducedStill,
}

/// The rule state a plate view pose is worked out from each frame (R2). Nothing is kept between
/// frames, so the same inputs always give the same pose.
#[derive(Debug, Clone, Copy, Default)]
pub struct PlateViewInputs<'a> {
    /// The rule step now (`RuleClock`).
    pub step: u64,
    /// The rule step the bat met the ball, for a hit (`FigureCues.contact.meet_step`).
    pub meet_step: Option<u64>,
    /// The hit's shown flight, from its resolution to the next pre-pitch pause.
    pub hit: Option<&'a HitFlightCue>,
    /// Whether reduced motion is in effect (the setting or the system preference).
    pub reduced_motion: bool,
    /// The height the player picked: where the pitch shot sits, a follow starts and a return ends.
    pub height: CameraHeight,
}

impl PlateViewInputs<'_> {
    /// The shot for these inputs (data-model.md `PlateShot` transitions).
    pub fn shot(&self) -> PlateShot {
        let (Some(hit), Some(meet)) = (self.hit, self.meet_step) else {
            return PlateShot::Pitch;
        };
        let hold_end = meet + FOLLOW_HOLD_STEPS;
        if self.step < hold_end {
            return PlateShot::Pitch;
        }
        if self.reduced_motion {
            return PlateShot::ReducedStill;
        }
        let end = hit.replay_end_step();
        if self.step < end {
            PlateShot::Follow {
                rise: rise_at(self.height, hold_end, self.step),
            }
        } else {
            PlateShot::Return {
                back: smoothstep((self.step - end) as f32 / RETURN_STEPS as f32),
            }
        }
    }

    /// The pose to draw for a window of the given aspect.
    pub fn pose(&self, aspect: f32) -> PlateViewPose {
        let (Some(hit), Some(meet)) = (self.hit, self.meet_step) else {
            return PlateViewPose::pitch_shot(self.height, aspect);
        };
        match self.shot() {
            PlateShot::Pitch => PlateViewPose::pitch_shot(self.height, aspect),
            PlateShot::Follow { .. } => follow_pose(hit, meet, self.height, self.step, aspect),
            PlateShot::Return { back } if back >= 1.0 => {
                PlateViewPose::pitch_shot(self.height, aspect)
            }
            PlateShot::Return { back } => {
                let from = follow_pose(hit, meet, self.height, hit.replay_end_step(), aspect);
                eased_between(&from, &PlateViewPose::pitch_shot(self.height, aspect), back)
            }
            PlateShot::ReducedStill => reduced_motion_pose(hit, aspect),
        }
    }
}

fn rise_at(height: CameraHeight, hold_end: u64, step: u64) -> f32 {
    smoothstep(step.saturating_sub(hold_end) as f32 / follow_rise_steps(height) as f32)
}

/// The follow at rule `step`: the pitch shot until the contact hold ends, then the tracking
/// camera's pose for that step, held once the ball is at rest.
fn follow_pose(
    hit: &HitFlightCue,
    meet: u64,
    height: CameraHeight,
    step: u64,
    aspect: f32,
) -> PlateViewPose {
    let hold_end = meet + FOLLOW_HOLD_STEPS;
    let last = step.min(hit.replay_end_step());
    if last < hold_end {
        return PlateViewPose::pitch_shot(height, aspect);
    }
    follow_track(hit, meet, height, aspect)
        .nth((last - hold_end) as usize)
        .expect("the track runs to the replay's end")
}

/// The follow's poses for every rule step from the end of the contact hold to the replay's end
/// (R5). The camera starts in the pitch shot at `height`; its eye eases up and back to `FOLLOW_EYE`
/// over `follow_rise_steps`, while it turns toward the lagged ball and zooms by the ball's distance,
/// widening to keep the ball (and the landing marker once it shows) inside the band. Its turn
/// and zoom speeds are limited and change gradually, so no step jumps (SC-004). Worked out from
/// the hold's end each time, so the pose is a pure function of the step and the cues (R2).
pub fn follow_track(
    hit: &HitFlightCue,
    meet: u64,
    height: CameraHeight,
    aspect: f32,
) -> impl Iterator<Item = PlateViewPose> + '_ {
    let hold_end = meet + FOLLOW_HOLD_STEPS;
    let pitch = PlateViewPose::pitch_shot(height, aspect);
    let (yaw, elevation) = heading_and_elevation(pitch.look_at - pitch.eye);
    let mut tracker = Tracker {
        height,
        yaw,
        elevation,
        turn: Vec2::ZERO,
        fov: pitch.vertical_fov_deg,
        zoom: 0.0,
    };
    let steps = hit.replay_end_step().saturating_sub(hold_end) + 1;
    (0..steps).map(move |k| {
        let step = hold_end + k;
        if k > 0 {
            tracker.advance(hit, hold_end, step, aspect);
        }
        tracker.pose(hold_end, step)
    })
}

/// The tracking camera between steps: the height it rises from, its heading and elevation
/// (radians), its turn speed (degrees per step, across and up), its vertical field of view, and
/// its zoom speed (degrees per step).
#[derive(Debug, Clone, Copy)]
struct Tracker {
    height: CameraHeight,
    yaw: f32,
    elevation: f32,
    turn: Vec2,
    fov: f32,
    zoom: f32,
}

impl Tracker {
    fn direction(&self) -> Vec3 {
        direction_from(self.yaw, self.elevation)
    }

    fn pose(&self, hold_end: u64, step: u64) -> PlateViewPose {
        let eye = follow_eye(self.height, hold_end, step);
        PlateViewPose {
            eye,
            look_at: eye + self.direction() * 10.0,
            vertical_fov_deg: self.fov,
        }
    }

    /// The smallest field of view that shows `point` inside `band` from here.
    fn fitted_fov(&self, eye: Vec3, point: Vec3, band: Rect, aspect: f32) -> f32 {
        fitted_vertical_fov_deg(eye, self.direction(), &[point], band, aspect)
    }

    /// How near `ball` is to the screen's edge in the current view: 0 with room to spare, 1 at
    /// the edge or behind the eye.
    fn urgency(&self, eye: Vec3, ball: Vec3, aspect: f32) -> f32 {
        let (right, up, forward) = view_axes(self.direction());
        let offset = ball - eye;
        let depth = offset.dot(forward);
        if depth <= 1e-3 {
            return 1.0;
        }
        let tan = (self.fov.to_radians() * 0.5).tan();
        let across = (offset.dot(right) / (depth * tan * aspect)).abs();
        let upward = (offset.dot(up) / (depth * tan)).abs();
        smoothstep((across.max(upward) - FOLLOW_CALM_EDGE) / (1.0 - FOLLOW_CALM_EDGE))
    }

    /// Moves the camera on to rule `step`: turned toward where the aim is now and going, and
    /// zoomed toward the field of view that frames the ball.
    fn advance(&mut self, hit: &HitFlightCue, hold_end: u64, step: u64, aspect: f32) {
        let eye = follow_eye(self.height, hold_end, step);
        let (aim_yaw, aim_elevation) = heading_and_elevation(follow_aim(hit, step) - eye);
        let (was_yaw, was_elevation) = heading_and_elevation(
            follow_aim(hit, step - 1) - follow_eye(self.height, hold_end, step - 1),
        );
        let across = self.elevation.cos();
        let leading = Vec2::new(
            wrapped(aim_yaw - was_yaw) * across,
            aim_elevation - was_elevation,
        );
        let error = Vec2::new(
            wrapped(aim_yaw - self.yaw) * across,
            aim_elevation.min(FOLLOW_MAX_ELEVATION_DEG.to_radians()) - self.elevation,
        );
        // Calm while the ball has room on screen; quick as it nears an edge.
        let urgency = self.urgency(eye, hit.shown_at(hit.position_at(step)), aspect);
        let top_speed = FOLLOW_CALM_TURN_DEG
            + (MAX_TURN_STEP_DEG * LIMIT_SHARE - FOLLOW_CALM_TURN_DEG) * urgency;
        let accel = FOLLOW_TURN_ACCEL_DEG
            + (FOLLOW_URGENT_TURN_ACCEL_DEG - FOLLOW_TURN_ACCEL_DEG) * urgency;
        let wanted =
            ((leading + error * FOLLOW_TURN_GAIN).map(f32::to_degrees)).clamp_length_max(top_speed);
        self.turn += (wanted - self.turn).clamp_length_max(accel);
        self.yaw += self.turn.x.to_radians() / across.max(0.1);
        self.elevation =
            (self.elevation + self.turn.y.to_radians()).min(FOLLOW_MAX_ELEVATION_DEG.to_radians());

        // Zoom by the aim's distance as the camera rises, widening to frame the ball.
        let rise = rise_at(self.height, hold_end, step);
        let distance = follow_aim(hit, step).distance(eye);
        let far = ((distance - FOLLOW_ZOOM_NEAR_DISTANCE)
            / (FOLLOW_ZOOM_FAR_DISTANCE - FOLLOW_ZOOM_NEAR_DISTANCE))
            .clamp(0.0, 1.0);
        let zoomed = PITCH_FOV_DEG + (FOLLOW_MIN_FOV_DEG - PITCH_FOV_DEG) * far * rise;
        let ball = hit.shown_at(hit.position_at(step));
        let to_the_ball = self.fitted_fov(eye, ball, FOLLOW_BAND, aspect);
        let mut wanted_fov = widened_vertical_fov_deg(zoomed, aspect).max(to_the_ball);
        if hit.position_at(step) + FOLLOW_MARKER_LEAD_POINTS as f32 >= hit.landing_index as f32 {
            let mark = landing_marker_point(hit);
            wanted_fov = wanted_fov.max(self.fitted_fov(eye, mark, MARKER_BAND, aspect));
        }
        let wanted_zoom = ((wanted_fov - self.fov) * FOLLOW_ZOOM_GAIN).clamp(
            -MAX_FOV_STEP_DEG * LIMIT_SHARE,
            MAX_FOV_STEP_DEG * LIMIT_SHARE,
        );
        self.zoom += (wanted_zoom - self.zoom).clamp(-FOLLOW_ZOOM_ACCEL_DEG, FOLLOW_ZOOM_ACCEL_DEG);
        self.fov += self.zoom;
    }
}

/// The share of each per-step limit the follow aims to use, leaving room for rounding.
const LIMIT_SHARE: f32 = 0.98;

/// The follow's eye at rule `step`: eased from the pitch eye up and back to `FOLLOW_EYE`.
fn follow_eye(height: CameraHeight, hold_end: u64, step: u64) -> Vec3 {
    pitch_eye(height).lerp(FOLLOW_EYE, rise_at(height, hold_end, step))
}

/// Where the follow aims at rule `step`: the mean of the shown ball over the last
/// `FOLLOW_AIM_LAG_POINTS` path points, so bounces do not jolt the camera.
fn follow_aim(hit: &HitFlightCue, step: u64) -> Vec3 {
    let position = hit.position_at(step);
    let count = (position as usize + 1).min(FOLLOW_AIM_LAG_POINTS);
    let sum: Vec3 = (0..count)
        .rev()
        .map(|back| hit.shown_at(position - back as f32))
        .sum();
    sum / count as f32
}

/// A direction's heading (radians from +Z toward +X) and elevation (radians above the horizon).
fn heading_and_elevation(direction: Vec3) -> (f32, f32) {
    (
        direction.x.atan2(direction.z),
        direction.y.atan2(direction.xz().length()),
    )
}

fn direction_from(yaw: f32, elevation: f32) -> Vec3 {
    Vec3::new(
        yaw.sin() * elevation.cos(),
        elevation.sin(),
        yaw.cos() * elevation.cos(),
    )
}

/// An angle wrapped into -π to π.
fn wrapped(angle: f32) -> f32 {
    (angle + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

/// The camera's right, up, and forward axes for a view direction, with +Y up and no roll.
fn view_axes(direction: Vec3) -> (Vec3, Vec3, Vec3) {
    let right = direction.cross(Vec3::Y).normalize();
    (right, right.cross(direction), direction)
}

/// Screen fractions of the band edges, inset slightly so a fitted point sits inside the band.
const FIT_INSET: f32 = 0.03;

/// The smallest vertical field of view, in degrees, that puts every point inside `band`
/// for an eye looking along `direction`; 0 when every point fits at any field of view.
fn fitted_vertical_fov_deg(
    eye: Vec3,
    direction: Vec3,
    points: &[Vec3],
    band: Rect,
    aspect: f32,
) -> f32 {
    let (right, up, forward) = view_axes(direction);
    // The band as normalized device coordinates: x across, y up.
    let half_width = 1.0 - 2.0 * (band.min.x + FIT_INSET);
    let top = 1.0 - 2.0 * (band.min.y + FIT_INSET);
    let bottom = 2.0 * (band.max.y - FIT_INSET) - 1.0;
    let mut tan = 0.0_f32;
    for &point in points {
        let offset = point - eye;
        let depth = offset.dot(forward).max(1e-3);
        let (x, y) = (offset.dot(right) / depth, offset.dot(up) / depth);
        tan = tan.max(x.abs() / (half_width * aspect));
        tan = tan.max(if y > 0.0 { y / top } else { -y / bottom });
    }
    (2.0 * tan.atan()).to_degrees()
}

/// `from` eased toward `to` by `t`: the eye along a line, the view direction along the arc
/// between them, and the field of view linearly (R6).
fn eased_between(from: &PlateViewPose, to: &PlateViewPose, t: f32) -> PlateViewPose {
    let from_direction = (from.look_at - from.eye).normalize();
    let to_direction = (to.look_at - to.eye).normalize();
    let eye = from.eye.lerp(to.eye, t);
    // The arc between two directions this close is taken as no turn at all, which would leave the
    // whole turn to the last step.
    let direction = if from_direction.dot(to_direction) > 0.9999 {
        from_direction.lerp(to_direction, t).normalize()
    } else {
        let turn = Quat::from_rotation_arc(from_direction, to_direction);
        Quat::IDENTITY.slerp(turn, t) * from_direction
    };
    let distance = from.look_at.distance(from.eye) * (1.0 - t) + to.look_at.distance(to.eye) * t;
    PlateViewPose {
        eye,
        look_at: eye + direction * distance,
        vertical_fov_deg: from.vertical_fov_deg + (to.vertical_fov_deg - from.vertical_fov_deg) * t,
    }
}

/// The reduced-motion still: from `REDUCED_MOTION_EYE`, aimed so the whole shown path and the
/// landing marker sit inside the band, with the field of view fitted to them (R7).
fn reduced_motion_pose(hit: &HitFlightCue, aspect: f32) -> PlateViewPose {
    let eye = REDUCED_MOTION_EYE;
    let mut points = hit.shown.clone();
    points.push(landing_marker_point(hit));

    // Aim across at the middle of the points' headings and up so the band's uneven top and
    // bottom margins are filled alike.
    let heading = |point: &Vec3| (point.x - eye.x).atan2(point.z - eye.z);
    let elevation = |point: &Vec3| {
        let offset = *point - eye;
        offset.y.atan2(offset.xz().length())
    };
    let (mut left, mut right) = (f32::INFINITY, f32::NEG_INFINITY);
    let (mut low, mut high) = (f32::INFINITY, f32::NEG_INFINITY);
    for point in &points {
        left = left.min(heading(point));
        right = right.max(heading(point));
        low = low.min(elevation(point));
        high = high.max(elevation(point));
    }
    let top = 1.0 - 2.0 * FOLLOW_BAND.min.y;
    let bottom = 2.0 * FOLLOW_BAND.max.y - 1.0;
    let (mut below, mut above) = (low, high);
    for _ in 0..40 {
        let middle = (below + above) * 0.5;
        if (high - middle).tan() / top > (middle - low).tan() / bottom {
            below = middle;
        } else {
            above = middle;
        }
    }
    let (yaw, pitch) = ((left + right) * 0.5, (below + above) * 0.5);
    let direction = Vec3::new(
        yaw.sin() * pitch.cos(),
        pitch.sin(),
        yaw.cos() * pitch.cos(),
    );
    let fov = fitted_vertical_fov_deg(eye, direction, &points, FOLLOW_BAND, aspect);
    PlateViewPose {
        eye,
        look_at: eye + direction * 10.0,
        vertical_fov_deg: fov.clamp(
            *REDUCED_MOTION_FOV_RANGE.start(),
            *REDUCED_MOTION_FOV_RANGE.end(),
        ),
    }
}

/// Where the landing marker is drawn for a hit: on the grass under the shown landing point.
pub fn landing_marker_point(hit: &HitFlightCue) -> Vec3 {
    landing_marker_under(hit.shown_at(hit.landing_index as f32))
}

/// Projection helpers shared by the plate view's framing tests.
#[cfg(test)]
pub(crate) mod test_view {
    use bevy::camera::CameraProjection;
    use bevy::prelude::*;

    use super::PlateViewPose;
    use crate::game::pitching::Difficulty;
    use crate::platform::persistence::CameraView;
    use crate::presentation::figures::{Pose, batter_load_pose, batter_stance};

    /// The pitch shot's checked windows: four 16:9 sizes and a 4:3 one (contracts/plate-view.md).
    pub const PITCH_SHOT_VIEWPORTS: [Vec2; 5] = [
        Vec2::new(960.0, 540.0),
        Vec2::new(1280.0, 720.0),
        Vec2::new(1920.0, 1080.0),
        Vec2::new(2560.0, 1440.0),
        Vec2::new(1024.0, 768.0),
    ];
    /// Phones held sideways, as the interface's own checks use (`layout_support::SCREENS`).
    pub const PHONE_VIEWPORTS: [Vec2; 3] = [
        Vec2::new(844.0, 390.0),
        Vec2::new(863.0, 360.0),
        Vec2::new(740.0, 360.0),
    ];
    /// A point counts as in view when it sits this far inside the screen's edges.
    pub const EDGE_MARGIN: f32 = 0.0075;
    pub use super::PLATE_VIEW_BALL_RADIUS as BALL_RADIUS;

    /// How big v0.7.0 drew a ball `offset_feet` from the contact point, for spec 014 to keep
    /// (SC-005): its radius as a share of the side view's height, or of its distance from the
    /// follow's eye.
    pub fn v070_ball_size(view: CameraView, offset_feet: Vec3) -> f32 {
        match view {
            CameraView::Side => 0.14 / 25.0,
            CameraView::Plate => {
                let drawn_at = Vec3::new(0.0, 1.1, -0.2) + offset_feet * (50.0 / 325.0);
                0.08 / drawn_at.distance(Vec3::new(0.0, 6.0, -8.0))
            }
        }
    }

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

    /// The outline of a convex part's corners on the screen, in order round it.
    pub fn outline(corners: &[Vec2]) -> Vec<Vec2> {
        let mut sorted = corners.to_vec();
        sorted.sort_by(|a, b| (a.x, a.y).partial_cmp(&(b.x, b.y)).expect("finite"));
        let half = |points: &mut dyn Iterator<Item = Vec2>| {
            let mut chain: Vec<Vec2> = Vec::new();
            for point in points {
                while let [.., a, b] = chain[..]
                    && (b - a).perp_dot(point - b) <= 0.0
                {
                    chain.pop();
                }
                chain.push(point);
            }
            chain.pop();
            chain
        };
        let mut chain = half(&mut sorted.iter().copied());
        chain.extend(half(&mut sorted.iter().rev().copied()));
        chain
    }

    /// How far `point` is from a part's `outline`, its inside included; 0 on or inside it.
    pub fn distance_to_outline(point: Vec2, outline: &[Vec2]) -> f32 {
        let mut nearest = f32::INFINITY;
        let mut inside = true;
        for (index, &start) in outline.iter().enumerate() {
            let along = outline[(index + 1) % outline.len()] - start;
            inside &= along.perp_dot(point - start) >= 0.0;
            let t = ((point - start).dot(along) / along.length_squared()).clamp(0.0, 1.0);
            nearest = nearest.min(point.distance(start + along * t));
        }
        if inside { 0.0 } else { nearest }
    }

    /// The stance and every load length of a mode, past the latest change of pose.
    pub fn waiting_poses(difficulty: Difficulty) -> Vec<Pose> {
        let parts = difficulty.load_parts();
        let loads = (0..=parts.over_from() + 12).map(|held| batter_load_pose(held, parts));
        std::iter::once(batter_stance()).chain(loads).collect()
    }
}

#[cfg(test)]
mod tests {
    use std::ops::{Range, RangeInclusive};

    use bevy::prelude::*;

    use crate::game::pitch::Pitch;
    use crate::game::pitching::{
        Difficulty, Location, PitchPlan, PitchType, ZONE_HALF_HEIGHT, ZONE_HALF_WIDTH,
        places_outside,
    };

    use super::test_view::{
        BALL_RADIUS, PHONE_VIEWPORTS, PITCH_SHOT_VIEWPORTS, ScreenView, distance_to_outline,
        outline, waiting_poses,
    };
    use super::{PITCH_FOV_DEG, PlateViewPose, REFERENCE_ASPECT, pitch_eye, pitch_look_at};
    use crate::app::{
        PITCH_CONTACT_POSITION, PITCH_WINDOW_END, PITCH_WINDOW_START, meet_contact_step, new_pitch,
    };
    use crate::platform::persistence::{BallFlight, CameraHeight};
    use crate::presentation::figures::{
        BAT_LENGTH, BATTER_FOLLOW_THROUGH_STEPS, FigureKind, HEAD_CENTER, Joint,
        PITCHER_FOLLOW_THROUGH_STEPS, Pose, RELEASE_STEP, Side, ankle_position, bat_point,
        batter_contact_pose, batter_follow_through, batter_load_pose, batter_stance,
        drawn::batter_parts, drawn::v0_6_0_batter_parts, figure_points, forward_kinematics,
        hand_position, pitcher_anchor, pitcher_pose,
    };
    use crate::presentation::stadium::{
        BATTERS_BOX_CENTER, BATTERS_BOX_SIZE, HOME_PLATE_HEIGHT, HOME_PLATE_POINTS,
    };
    use crate::presentation::theme::zones;

    fn pitch_shot_view(height: CameraHeight, viewport: Vec2) -> ScreenView {
        ScreenView::new(
            &PlateViewPose::pitch_shot(height, viewport.x / viewport.y),
            viewport,
        )
    }

    /// Every camera height in each of `viewports` (spec 009 T011).
    fn at_each_height(
        viewports: impl IntoIterator<Item = Vec2> + Clone,
    ) -> impl Iterator<Item = (CameraHeight, Vec2)> {
        CameraHeight::ALL.into_iter().flat_map(move |height| {
            let viewports = viewports.clone().into_iter();
            viewports.map(move |viewport| (height, viewport))
        })
    }

    /// The pitch shot's checked windows, phones included.
    fn framing_viewports() -> impl Iterator<Item = Vec2> + Clone {
        PITCH_SHOT_VIEWPORTS.into_iter().chain(PHONE_VIEWPORTS)
    }

    /// The batter's poses up to and through swings at the middle pitch, and whether each belongs
    /// to a late swing.
    fn batter_poses_through_the_swing() -> Vec<(Pose, bool)> {
        let pitch = new_pitch(0);
        let mut poses = vec![(batter_stance(), false)];
        for held in 0..=Difficulty::Starter.load_parts().over_from() + 12 {
            let pose = batter_load_pose(held, Difficulty::Starter.load_parts());
            poses.push((pose, false));
        }
        for step in PITCH_WINDOW_START..=PITCH_WINDOW_END {
            let contact = batter_contact_pose(pitch.position_at(meet_contact_step(&pitch, step)));
            let late = step > PITCH_IDEAL_CONTACT_STEP;
            for since in 0..=BATTER_FOLLOW_THROUGH_STEPS {
                poses.push((batter_follow_through(&contact, since as f32), late));
            }
        }
        poses
    }

    /// Rough solid parts of a posed batter, as capsules (start, end, radius), bat included.
    fn batter_capsules(pose: &Pose) -> Vec<(Vec3, Vec3, f32)> {
        let anchor = FigureKind::Batter.anchor();
        let joints = forward_kinematics(anchor, pose);
        let mut capsules = body_capsules(anchor, pose);
        capsules.push((
            bat_point(&joints, 0.0),
            bat_point(&joints, BAT_LENGTH),
            0.08,
        ));
        capsules
    }

    /// The same for any figure's body.
    fn body_capsules(anchor: Transform, pose: &Pose) -> Vec<(Vec3, Vec3, f32)> {
        let joints = forward_kinematics(anchor, pose);
        let at = |joint: Joint| joints[joint.index()].translation;
        let head = joints[Joint::Neck.index()].transform_point(HEAD_CENTER);
        let mut capsules = vec![
            (at(Joint::Pelvis), at(Joint::Neck), 0.25),
            (head, head, 0.2),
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
        for (height, viewport) in at_each_height(framing_viewports()) {
            let view = pitch_shot_view(height, viewport);
            let lift = Vec3::Y * HOME_PLATE_HEIGHT;
            for corner in HOME_PLATE_POINTS {
                assert!(
                    view.in_view(corner + lift),
                    "{height:?} {viewport}: plate corner {corner}"
                );
            }
            let center = HOME_PLATE_POINTS.iter().sum::<Vec3>() / 5.0 + lift;
            let centered = view.screen(center).unwrap();
            assert!(
                (centered.x - 0.5).abs() <= 0.02,
                "{height:?} {viewport}: plate at {centered}"
            );

            let half = Vec3::new(BATTERS_BOX_SIZE.x, 0.0, BATTERS_BOX_SIZE.y) * 0.5;
            for side in [-1.0, 1.0] {
                let box_center = BATTERS_BOX_CENTER * Vec3::new(side, 1.0, 1.0);
                for corner in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
                    let point = box_center + half * Vec3::new(corner.0, 0.0, corner.1) + lift;
                    assert!(
                        view.in_view(point),
                        "{height:?} {viewport}: box corner {point}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_pitch_shot_shows_the_whole_windup_and_every_batter_pose() {
        let batter = batter_poses_through_the_swing();
        for (height, viewport) in at_each_height(framing_viewports()) {
            let view = pitch_shot_view(height, viewport);
            for step in 0..=RELEASE_STEP + PITCHER_FOLLOW_THROUGH_STEPS {
                let pose = pitcher_pose(step as f32);
                for point in figure_points(FigureKind::Pitcher, pitcher_anchor(), &pose) {
                    assert!(
                        view.in_view(point),
                        "{height:?} {viewport}: pitcher at step {step}: {point}"
                    );
                }
            }
            for (index, (pose, late)) in batter.iter().enumerate() {
                for point in figure_points(FigureKind::Batter, FigureKind::Batter.anchor(), pose) {
                    // On the latest swings the batter leans far back, and the front foot comes down
                    // to the screen's very edge: no margin there (spec 009 research R4).
                    let seen = if *late {
                        view.screen(point)
                            .is_some_and(|at| Rect::new(0.0, 0.0, 1.0, 1.0).contains(at))
                    } else {
                        view.in_view(point)
                    };
                    assert!(seen, "{height:?} {viewport}: batter pose {index}: {point}");
                }
            }
        }
    }

    #[test]
    fn the_pitch_is_seen_the_whole_way_in_and_grows_as_it_comes() {
        let pitch = new_pitch(0);
        let deepest = pitch.position_at(PITCH_WINDOW_END);
        let mut blockers = vec![batter_stance()];
        for held in 0..=Difficulty::Starter.load_parts().over_from() + 12 {
            blockers.push(batter_load_pose(held, Difficulty::Starter.load_parts()));
        }
        let blockers: Vec<_> = blockers.iter().map(batter_capsules).collect();

        for (height, viewport) in at_each_height(framing_viewports()) {
            let view = pitch_shot_view(height, viewport);
            for step in 0..=PITCH_WINDOW_END {
                let ball = pitch.position_at(step);
                let at = view.screen(ball).expect("in front of the eye");
                assert!(
                    view.in_view(ball),
                    "{height:?} {viewport}: ball at step {step}: {at}"
                );
                let in_meter = (zones::METER_TOP / 100.0..=zones::METER_BOTTOM / 100.0)
                    .contains(&at.y)
                    && (0.30..=0.70).contains(&at.x);
                assert!(
                    !in_meter,
                    "{height:?} {viewport}: ball in the meter zone at step {step}: {at}"
                );
                for (pose, capsules) in blockers.iter().enumerate() {
                    for &(start, end, radius) in capsules {
                        assert!(
                            segment_distance(pitch_eye(height), ball, start, end) > radius,
                            "{height:?} {viewport}: load pose {pose} covers the ball at step {step}"
                        );
                    }
                }
            }
            let release = view.drawn_height(pitch.position_at(0), BALL_RADIUS);
            let late = view.drawn_height(deepest, BALL_RADIUS);
            assert!(
                late >= release * 1.5,
                "{height:?} {viewport}: {release} to {late}"
            );
        }
    }

    /// Spec 008 T037, T058 (contracts/pitch-view.md `Checks`): every type over the zone, and in Hard
    /// where it misses the zone, from the release
    /// until it crosses the plate, at 16:9, 4:3 and a phone's shape.
    #[test]
    fn every_pitch_is_seen_the_whole_way_to_the_plate() {
        let views: Vec<_> = at_each_height(framing_viewports())
            .map(|(height, viewport)| (height, viewport, pitch_shot_view(height, viewport)))
            .collect();
        // Off the hand, which holds the ball at the release itself.
        let off_the_hand = 4;
        let pitcher: Vec<_> = (0..=PITCHER_FOLLOW_THROUGH_STEPS)
            .map(|since| {
                let pose = pitcher_pose((RELEASE_STEP + since) as f32);
                body_capsules(pitcher_anchor(), &pose)
            })
            .collect();
        let spots = [-1.0, -0.5, 0.0, 0.5, 1.0];
        for difficulty in Difficulty::ALL {
            let parts = difficulty.load_parts();
            let batter: Vec<_> = (0..=parts.over_from() + 12)
                .step_by(6)
                .map(|held| batter_capsules(&batter_load_pose(held, parts)))
                .collect();
            let kinds: &[PitchType] = match difficulty {
                Difficulty::Starter => &[PitchType::FourSeam],
                Difficulty::Medium | Difficulty::Hard => &PitchType::ALL,
            };
            for &kind in kinds {
                let outside = match difficulty {
                    Difficulty::Hard => places_outside(kind),
                    _ => Vec::new(),
                };
                let strikes = spots
                    .iter()
                    .flat_map(|u| spots.map(|v| Location::new(*u, v).expect("finite")));
                for location in strikes.chain(outside) {
                    let pitch = Pitch::new(0, difficulty, PitchPlan { kind, location });
                    for step in 0..=pitch.plate_step() {
                        let ball = pitch.position_at(step);
                        let context = format!("{difficulty:?} {kind:?} {location:?} step {step}");
                        for (height, viewport, view) in &views {
                            let at = view.screen(ball).expect("in front of the eye");
                            assert!(view.in_view(ball), "{height:?} {viewport} {context}: {at}");
                            let radius = view.drawn_height(ball, BALL_RADIUS) * 0.5;
                            // The top edge of a high curveball's hump is 1.1% of the screen into
                            // the callout zone, which is empty until the swing.
                            assert!(
                                at.y - radius > zones::CALLOUT_BOTTOM / 100.0 - 0.015
                                    && at.y + radius < zones::METER_TOP / 100.0,
                                "{height:?} {viewport} {context}: in the callout or meter zone, {at}"
                            );
                        }
                        // What hides the ball depends only on where the eye is.
                        for height in CameraHeight::ALL {
                            let eye = pitch_eye(height);
                            for &(start, end, radius) in batter.iter().flatten() {
                                assert!(
                                    segment_distance(eye, ball, start, end) > radius,
                                    "{height:?} {context}: behind the batter"
                                );
                            }
                            if step >= off_the_hand {
                                let pose = (step as usize).min(pitcher.len() - 1);
                                for &(start, end, radius) in &pitcher[pose] {
                                    assert!(
                                        segment_distance(eye, ball, start, end) > radius,
                                        "{height:?} {context}: behind the pitcher"
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// Past the plate, the lowest pitches of Medium and Hard leave the bottom of a 16:9 screen by the
    /// last moment a swing can meet them. They always have at High; a lower camera shows more of them,
    /// and Low at least the ball's top edge every time (spec 009 research R4).
    #[test]
    fn the_latest_contact_is_seen_better_the_lower_the_camera() {
        let spots = [-1.0, -0.5, 0.0, 0.5, 1.0];
        for viewport in framing_viewports() {
            let views = CameraHeight::ALL.map(|height| pitch_shot_view(height, viewport));
            for kind in PitchType::ALL {
                let strikes = spots
                    .iter()
                    .flat_map(|u| spots.map(|v| Location::new(*u, v).expect("finite")));
                for location in strikes.chain(places_outside(kind)) {
                    let pitch = Pitch::new(0, Difficulty::Hard, PitchPlan { kind, location });
                    let ball = pitch.position_at(*pitch.valid_window().end());
                    let context = format!("{viewport} {kind:?} {location:?}");
                    // How far below the screen the ball's center and its top edge are.
                    let [high, middle, low] = views.each_ref().map(|view| {
                        let at = view.screen(ball).expect("in front of the eye");
                        assert!((0.0..=1.0).contains(&at.x) && at.y > 0.0, "{context}: {at}");
                        let radius = view.drawn_height(ball, BALL_RADIUS) * 0.5;
                        (at.y.max(1.0) - 1.0, at.y - radius)
                    });
                    assert!(middle.0 <= high.0 && low.0 <= middle.0, "{context}");
                    // The lowest changeup's top edge is right at the bottom of a 16:9 screen.
                    assert!(
                        low.1 < 1.001,
                        "{context}: all of it is below the screen at Low"
                    );
                }
            }
        }
    }

    // --- Spec 009 T003: clear space between the batter and the zone ---

    /// The gap's checked window (contracts/batter-and-boxes.md), in pixels.
    const GAP_VIEWPORT: Vec2 = Vec2::new(1280.0, 720.0);

    /// Every drawn part of the waiting batter, its bat included, as outlines in pixels.
    fn waiting_outlines(view: &ScreenView, difficulty: Difficulty) -> Vec<Vec<Vec2>> {
        waiting_poses(difficulty)
            .iter()
            .flat_map(batter_parts)
            .map(|part| {
                let points: Vec<Vec2> = part.iter().map(|&point| pixels(view, point)).collect();
                outline(&points)
            })
            .collect()
    }

    fn pixels(view: &ScreenView, point: Vec3) -> Vec2 {
        view.screen(point).expect("in front of the eye") * GAP_VIEWPORT
    }

    /// The ball the gaps are measured in: v0.7.0's drawn one, so a smaller ball asks for no less space.
    const GAP_BALL_RADIUS: f32 = 0.08;

    /// That ball's width at the plate, in pixels.
    fn ball_width_at_the_plate(view: &ScreenView) -> f32 {
        view.drawn_height(PITCH_CONTACT_POSITION, GAP_BALL_RADIUS) * GAP_VIEWPORT.y
    }

    /// SC-001: at least two ball widths between the zone's inside edge and the batter or bat.
    #[test]
    fn the_waiting_batter_leaves_two_balls_of_space_beside_the_zone() {
        for height in CameraHeight::ALL {
            check_the_space_beside_the_zone(height);
        }
    }

    fn check_the_space_beside_the_zone(height: CameraHeight) {
        let view = pitch_shot_view(height, GAP_VIEWPORT);
        let ball = ball_width_at_the_plate(&view);
        // The batter stands to the left on the screen. The edge leans a little with the view.
        let edge = [-ZONE_HALF_HEIGHT, ZONE_HALF_HEIGHT]
            .map(|up| PITCH_CONTACT_POSITION + Vec3::new(ZONE_HALF_WIDTH, up, 0.0))
            .map(|corner| pixels(&view, corner).x)
            .into_iter()
            .fold(f32::INFINITY, f32::min);
        for difficulty in Difficulty::ALL {
            let nearest = waiting_outlines(&view, difficulty)
                .iter()
                .flatten()
                .map(|corner| corner.x)
                .fold(f32::NEG_INFINITY, f32::max);
            let gap = (edge - nearest) / ball;
            assert!(
                gap >= 2.0,
                "{height:?} {difficulty:?}: only {gap} balls of space"
            );
        }
    }

    /// SC-002: no strike touches the waiting batter or bat on the screen before it crosses the
    /// plate. Hard's inside balls come closer than any strike at their height, and do not touch
    /// either. The heights are compared apart since the batter is nearest at the shin and the cap.
    #[test]
    fn no_pitch_touches_the_waiting_batter_before_it_crosses_the_plate() {
        std::thread::scope(|scope| {
            for height in CameraHeight::ALL {
                scope.spawn(move || check_no_pitch_touches_the_waiting_batter(height));
            }
        });
    }

    fn check_no_pitch_touches_the_waiting_batter(height: CameraHeight) {
        let view = pitch_shot_view(height, GAP_VIEWPORT);
        let spots = [-1.0, -0.5, 0.0, 0.5, 1.0];
        let heights = spots.into_iter().chain([-0.95, 0.95]);
        let mut strikes: Vec<_> = heights
            .flat_map(|v| spots.map(|u| Location::new(u, v).expect("finite")))
            .map(|location| (location, f32::INFINITY))
            .collect();
        let mut inside_balls = Vec::new();
        for difficulty in Difficulty::ALL {
            let batter = outlines_once(&view, difficulty, batter_parts);
            let clearance = |kind: PitchType, location: Location| {
                let pitch = Pitch::new(0, difficulty, PitchPlan { kind, location });
                space_to(&view, &batter, &pitch)
            };
            let kinds: &[PitchType] = match difficulty {
                Difficulty::Starter => &[PitchType::FourSeam],
                Difficulty::Medium | Difficulty::Hard => &PitchType::ALL,
            };
            for &kind in kinds {
                for (location, nearest) in &mut strikes {
                    let gap = clearance(kind, *location);
                    assert!(
                        gap > 0.0,
                        "{height:?} {difficulty:?} {kind:?} {location:?} touches"
                    );
                    *nearest = nearest.min(gap);
                }
                if difficulty == Difficulty::Hard {
                    for location in places_outside(kind) {
                        let gap = clearance(kind, location);
                        assert!(gap > 0.0, "{height:?} {kind:?} {location:?} touches");
                        if location.u() > 1.0 {
                            inside_balls.push((gap, kind, location));
                        }
                    }
                }
            }
        }
        assert!(!inside_balls.is_empty());
        for (gap, kind, location) in inside_balls {
            let strike = strikes
                .iter()
                .filter(|(strike, _)| strike.v() == location.v())
                .map(|(_, nearest)| *nearest)
                .fold(f32::INFINITY, f32::min);
            assert!(
                gap < strike,
                "{height:?} {kind:?} {location:?}: {gap} balls, no closer than a strike's {strike}"
            );
        }
    }

    // --- Spec 013 T006: the rounded batter covers no more than v0.6.0's (research R3) ---

    /// The outlines of a batter's parts in every waiting and loading pose, each pose once, with the
    /// rectangle round each.
    fn outlines_once(
        view: &ScreenView,
        difficulty: Difficulty,
        parts: impl Fn(&Pose) -> Vec<Vec<Vec3>>,
    ) -> Vec<(Rect, Vec<Vec2>)> {
        let mut poses = waiting_poses(difficulty);
        poses.dedup();
        let on_screen = |part: Vec<Vec3>| {
            let points: Vec<Vec2> = part.iter().map(|&point| pixels(view, point)).collect();
            let around = Rect::from_corners(points[0], points[0]);
            let around = points.iter().fold(around, |rect, &at| rect.union_point(at));
            (around, outline(&points))
        };
        poses.iter().flat_map(parts).map(on_screen).collect()
    }

    /// The least clear space between a pitch and those outlines on its way to the plate, in widths of
    /// `GAP_BALL_RADIUS`'s ball there.
    fn space_to(view: &ScreenView, batter: &[(Rect, Vec<Vec2>)], pitch: &Pitch) -> f32 {
        let mut least = f32::INFINITY;
        for step in 0..=pitch.plate_step() {
            let ball = pitch.position_at(step);
            let at = pixels(view, ball);
            let width = view.drawn_height(ball, GAP_BALL_RADIUS) * GAP_VIEWPORT.y;
            for (around, part) in batter {
                // Most parts are too far away to matter, which their rectangle tells.
                if at.distance(at.clamp(around.min, around.max)) / width - 0.5 < least {
                    least = least.min(distance_to_outline(at, part) / width - 0.5);
                }
            }
        }
        least
    }

    /// FR-012, SC-003, for each mode, beside the zone and for each pitch by itself: at least as much clear
    /// space as v0.6.0's batter leaves, or two balls of it.
    #[test]
    fn the_waiting_batter_hides_no_more_than_v0_6_0s() {
        std::thread::scope(|scope| {
            for height in CameraHeight::ALL {
                for difficulty in Difficulty::ALL {
                    scope.spawn(move || check_it_hides_no_more(height, difficulty));
                }
            }
        });
    }

    fn check_it_hides_no_more(height: CameraHeight, difficulty: Difficulty) {
        /// Float noise, in widths of the ball.
        const SAME: f32 = 1e-3;
        /// Spec 009's clear space beside the zone. A pitch that far away is not hidden at all.
        const CLEAR: f32 = 2.0;
        let view = pitch_shot_view(height, GAP_VIEWPORT);
        let now = outlines_once(&view, difficulty, batter_parts);
        let before = outlines_once(&view, difficulty, v0_6_0_batter_parts);
        // The batter stands to the left of the zone on the screen.
        let nearest = |batter: &[(Rect, Vec<Vec2>)]| {
            let edges = batter.iter().map(|(around, _)| around.max.x);
            edges.fold(f32::NEG_INFINITY, f32::max) / ball_width_at_the_plate(&view)
        };
        let (new, old) = (nearest(&now), nearest(&before));
        let context = format!("{height:?} {difficulty:?}");
        assert!(
            new <= old + SAME,
            "{context}: {} nearer the zone",
            new - old
        );

        let spots = [-1.0, -0.5, 0.0, 0.5, 1.0];
        let zone = spots.map(|u| spots.map(|v| Location::new(u, v).expect("finite")));
        let kinds: &[PitchType] = match difficulty {
            Difficulty::Starter => &[PitchType::FourSeam],
            Difficulty::Medium | Difficulty::Hard => &PitchType::ALL,
        };
        for &kind in kinds {
            let mut locations = zone.concat();
            if difficulty == Difficulty::Hard {
                locations.extend(places_outside(kind));
            }
            for location in locations {
                let pitch = Pitch::new(0, difficulty, PitchPlan { kind, location });
                let new = space_to(&view, &now, &pitch);
                let old = space_to(&view, &before, &pitch);
                assert!(
                    new >= old.min(CLEAR) - SAME,
                    "{context} {kind:?} {location:?}: {new} balls of space, not {old}"
                );
            }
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
        for height in CameraHeight::ALL {
            for aspect in [REFERENCE_ASPECT, 21.0 / 9.0, 32.0 / 9.0] {
                let pose = PlateViewPose::pitch_shot(height, aspect);
                assert_eq!(pose.eye, pitch_eye(height));
                assert_eq!(pose.look_at, pitch_look_at(height));
                assert_eq!(pose.vertical_fov_deg, PITCH_FOV_DEG, "{height:?} {aspect}");
            }
        }
    }

    /// Spec 009 T014 (data-model.md `CameraHeight`).
    #[test]
    fn a_lower_camera_takes_longer_to_rise() {
        assert_eq!(CameraHeight::ALL.map(follow_rise_steps), [50, 53, 56]);
    }

    /// Spec 009 T011 (contracts/camera-height.md `The view`): only the height and the aim differ.
    #[test]
    fn every_height_is_on_the_pitch_line_as_far_back_and_each_is_lower() {
        assert_eq!(pitch_eye(CameraHeight::High), Vec3::new(0.0, 1.8, -5.5));
        assert_eq!(pitch_look_at(CameraHeight::High), Vec3::new(0.0, 0.5, 5.0));
        for height in CameraHeight::ALL {
            let (eye, aim) = (pitch_eye(height), pitch_look_at(height));
            assert_eq!((eye.x, eye.z), (0.0, -5.5), "{height:?}");
            assert_eq!((aim.x, aim.z), (0.0, 5.0), "{height:?}");
        }
        for pair in CameraHeight::ALL.windows(2) {
            assert!(
                pitch_eye(pair[0]).y - pitch_eye(pair[1]).y > 0.3,
                "{pair:?}"
            );
        }
    }

    #[test]
    fn narrow_windows_widen_the_vertical_view_to_keep_the_16_9_width() {
        for height in CameraHeight::ALL {
            let pitch_shot = |aspect| PlateViewPose::pitch_shot(height, aspect);
            let reference_width =
                horizontal_half_tan(&pitch_shot(REFERENCE_ASPECT), REFERENCE_ASPECT);
            let mut previous = PITCH_FOV_DEG;
            for aspect in [16.0 / 10.0, 4.0 / 3.0, 1.0, 390.0 / 844.0] {
                let pose = pitch_shot(aspect);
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
                assert_eq!(pitch_shot(bad).vertical_fov_deg, PITCH_FOV_DEG);
            }
        }
    }

    // --- Spec 009 T012: low strikes end nearer the zone from a lower camera (SC-004) ---

    /// Every strike at the zone's bottom edge, over every type, mode and column: how far below the
    /// zone its center is when it reaches the catcher, in pixels at 1280x720.
    fn drops_below_the_zone(height: CameraHeight) -> Vec<(String, f32)> {
        let view = pitch_shot_view(height, GAP_VIEWPORT);
        let edge = PITCH_CONTACT_POSITION - Vec3::Y * ZONE_HALF_HEIGHT;
        let edge = pixels(&view, edge).y;
        let mut drops = Vec::new();
        for difficulty in Difficulty::ALL {
            let kinds: &[PitchType] = match difficulty {
                Difficulty::Starter => &[PitchType::FourSeam],
                Difficulty::Medium | Difficulty::Hard => &PitchType::ALL,
            };
            for &kind in kinds {
                for u in [-1.0, -0.5, 0.0, 0.5, 1.0] {
                    let location = Location::new(u, -1.0).expect("finite");
                    let pitch = Pitch::new(0, difficulty, PitchPlan { kind, location });
                    let drop = pixels(&view, pitch.glove_point()).y - edge;
                    drops.push((format!("{difficulty:?} {kind:?} {u}"), drop));
                }
            }
        }
        drops
    }

    #[test]
    fn low_strikes_end_nearer_the_zone_the_lower_the_camera() {
        let high = drops_below_the_zone(CameraHeight::High);
        for (height, least, average) in [
            (CameraHeight::Middle, 0.10, 0.14),
            (CameraHeight::Low, 0.20, 0.30),
        ] {
            let mut cuts = Vec::new();
            for ((pitch, from), (_, to)) in high.iter().zip(drops_below_the_zone(height)) {
                assert!(*from > 0.0, "{pitch}: below the zone at High");
                let cut = 1.0 - to / from;
                assert!(cut >= least, "{height:?} {pitch}: cut by only {cut}");
                cuts.push(cut);
            }
            let mean = cuts.iter().sum::<f32>() / cuts.len() as f32;
            let most = cuts.iter().copied().fold(0.0, f32::max);
            println!("{height:?}: cut by {mean} on average, {most} at most");
            assert!(mean >= average, "{height:?}: cut by only {mean} on average");
        }
    }

    // --- Spec 005 T015, T016: the follow, the return, and the reduced-motion still ---

    use super::{
        FOLLOW_BAND, FOLLOW_HOLD_STEPS, FOLLOW_MAX_ELEVATION_DEG, FOLLOW_SCREEN_MARGIN,
        MAX_EYE_STEP, MAX_FOV_STEP_DEG, MAX_TURN_STEP_DEG, PlateShot, PlateViewInputs,
        REDUCED_MOTION_EYE, REDUCED_MOTION_FOV_RANGE, RETURN_STEPS, eased_between,
        follow_rise_steps, follow_track,
    };
    use crate::app::{
        FlightDisplay, HitFlightCue, PITCH_IDEAL_CONTACT_STEP, READY_DWELL_STEPS,
        RESULT_LINGER_STEPS, ReplayPace,
    };
    use crate::game::ball_flight::simulate_flight;
    use crate::game::hitting::{HitType, LoadState};
    use crate::game::swing::SwingResult;
    use crate::presentation::animation::landing_marker_position;
    use crate::presentation::figures::{WINDUP_START_STEP, smoothstep};

    /// The follow's checked window shapes: 16:9 and 4:3 (contracts/plate-view.md `Follow`).
    const FOLLOW_VIEWPORTS: [Vec2; 2] = [Vec2::new(1280.0, 720.0), Vec2::new(1024.0, 768.0)];

    /// One swept hit: the app's own cue for it, when the bat met the ball, where its landing
    /// marker is drawn, and when the next windup starts.
    struct SweptHit {
        cue: HitFlightCue,
        meet: u64,
        marker: Vec3,
        next_windup: u64,
        context: String,
    }

    impl SweptHit {
        fn inputs(
            &self,
            height: CameraHeight,
            step: u64,
            reduced_motion: bool,
        ) -> PlateViewInputs<'_> {
            PlateViewInputs {
                step,
                meet_step: Some(self.meet),
                hit: Some(&self.cue),
                reduced_motion,
                height,
            }
        }

        fn ball_at(&self, step: u64) -> Vec3 {
            self.cue.shown_at(self.cue.position_at(step))
        }

        fn landing_step(&self) -> u64 {
            self.cue.replay_start_step + self.cue.pace.step_of(self.cue.landing_index)
        }
    }

    /// Every contact step of the window across 200 seeds, loaded and not, at each Ball flight in
    /// turn, as the app builds it:
    /// pressed at `contact_step` after a launch at step 1000, resolved on the press's step.
    fn swept_hits() -> Vec<SweptHit> {
        let window = PITCH_WINDOW_START..=PITCH_WINDOW_END;
        let hits: Vec<_> = BallFlight::ALL
            .into_iter()
            .flat_map(|flight| swept_hits_over(flight, 0..200, window.clone()))
            .collect();
        assert!(hits.len() >= 3 * 200 * 31 * 9 / 10, "{} hits", hits.len());
        hits
    }

    /// The sweep's hits for some of its seeds and contact steps.
    fn swept_hits_over(
        flight: BallFlight,
        seeds: Range<u64>,
        contact_steps: RangeInclusive<u64>,
    ) -> Vec<SweptHit> {
        let window = PITCH_WINDOW_START..=PITCH_WINDOW_END;
        let mut hits = Vec::new();
        for seed in seeds {
            for contact_step in contact_steps.clone() {
                let load = if seed % 2 == 0 {
                    LoadState::None
                } else {
                    LoadState::Perfect
                };
                let result = SwingResult::resolve_loaded(
                    seed % 10 + 1,
                    contact_step,
                    load,
                    PITCH_IDEAL_CONTACT_STEP,
                    window.clone(),
                    seed,
                );
                let Some(path) = simulate_flight(&result.launch()).map(|flight| flight.path) else {
                    continue;
                };
                let pitch = new_pitch(0);
                let met = meet_contact_step(&pitch, contact_step);
                let press = 1000 + contact_step;
                let meet = press + (met - contact_step);
                let display = FlightDisplay::new(pitch.position_at(met), &path, result.landing());
                // record_result: the replay starts once the ball has come on to the bat.
                let pace = ReplayPace::new(
                    flight,
                    HitType::from_launch_deg(result.launch().launch_deg()),
                    &path,
                );
                let cue = HitFlightCue::new(&display, &path, meet, pace);
                let dwell = pace.end_step() + RESULT_LINGER_STEPS + (met - contact_step);
                hits.push(SweptHit {
                    marker: landing_marker_position(result.landing().expect("a hit lands")),
                    next_windup: press + dwell + WINDUP_START_STEP,
                    cue,
                    meet,
                    context: format!("seed {seed}, contact {contact_step}"),
                });
            }
        }
        hits
    }

    /// Spec 009 T002 (FR-007): High is exactly the camera of v0.2.0. The pitch shot's value is of
    /// that release's numbers. The hits' was recorded again for spec 010, whose glide shows the
    /// flight slower and gives the return 6 more steps; before the glide went in, the follow still
    /// gave v0.2.0's value. It was recorded twice more for spec 014: for the bigger field, and for
    /// the harder hits of the real fence. The follow is taken at the ideal contact step, which the
    /// bat meets with no wait wherever the batter stands.
    #[test]
    fn the_high_camera_is_exactly_the_recorded_one() {
        struct Recorded(u64);
        impl Recorded {
            fn add(&mut self, pose: &PlateViewPose) {
                let values = [pose.eye.to_array(), pose.look_at.to_array()].concat();
                for value in values.into_iter().chain([pose.vertical_fov_deg]) {
                    for byte in value.to_bits().to_le_bytes() {
                        self.0 ^= u64::from(byte);
                        self.0 = self.0.wrapping_mul(0x0100_0000_01B3);
                    }
                }
            }
        }

        let phone = 844.0 / 390.0;
        let hits = swept_hits_over(
            BallFlight::Natural,
            0..20,
            PITCH_IDEAL_CONTACT_STEP..=PITCH_IDEAL_CONTACT_STEP,
        );
        assert!(hits.len() >= 18, "{} hits", hits.len());
        let [mut pitches, mut follows] = [(); 2].map(|()| Recorded(0xCBF2_9CE4_8422_2325));
        let high = CameraHeight::High;
        for aspect in [REFERENCE_ASPECT, 4.0 / 3.0, phone] {
            pitches.add(&PlateViewPose::pitch_shot(high, aspect));
            for hit in &hits {
                for (_, pose) in hit.poses(high, aspect) {
                    follows.add(&pose);
                }
            }
        }
        assert_eq!(
            pitches.0, 0x94cb_cf5f_b3cb_59bd,
            "High moved: {:#x}",
            pitches.0
        );
        assert_eq!(
            follows.0, 0xae72_0240_267b_86dd,
            "the follow moved: {:#x}",
            follows.0
        );
    }

    /// The angle between two directions, exact for small ones too: `Vec3::angle_between` takes an
    /// arc cosine, which rounds a hundredth of a degree to nothing or to three (spec 010 R5).
    fn angle_between(from: Vec3, to: Vec3) -> f32 {
        from.cross(to).length().atan2(from.dot(to))
    }

    fn direction(pose: &PlateViewPose) -> Vec3 {
        (pose.look_at - pose.eye).normalize()
    }

    fn in_band(view: &ScreenView, point: Vec3) -> bool {
        view.screen(point)
            .is_some_and(|at| FOLLOW_BAND.contains(at))
    }

    fn in_margin(view: &ScreenView, point: Vec3) -> bool {
        view.screen(point).is_some_and(|at| {
            at.cmpge(Vec2::splat(FOLLOW_SCREEN_MARGIN)).all()
                && at.cmple(Vec2::splat(1.0 - FOLLOW_SCREEN_MARGIN)).all()
        })
    }

    impl SweptHit {
        fn hold_end(&self) -> u64 {
            self.meet + FOLLOW_HOLD_STEPS
        }

        /// Until the rise ends the ball must be on screen with a margin; after it, in the band.
        fn framed(&self, height: CameraHeight, view: &ScreenView, step: u64) -> bool {
            let ball = self.ball_at(step);
            if step < self.hold_end() + follow_rise_steps(height) {
                in_margin(view, ball)
            } else {
                in_band(view, ball)
            }
        }

        /// Every pose from the contact to the return's end, built from one walk of the follow's
        /// track the way `PlateViewInputs::pose` builds each (checked against it below).
        fn poses(&self, height: CameraHeight, aspect: f32) -> Vec<(u64, PlateViewPose)> {
            let pitch = PlateViewPose::pitch_shot(height, aspect);
            let track: Vec<_> = follow_track(&self.cue, self.meet, height, aspect).collect();
            let end = self.cue.replay_end_step();
            let from = track.last().copied().unwrap_or(pitch);
            (self.meet..=end + RETURN_STEPS)
                .map(|step| {
                    let pose = if step < self.hold_end() {
                        pitch
                    } else if step < end {
                        track[(step - self.hold_end()) as usize]
                    } else {
                        let back = smoothstep((step - end) as f32 / RETURN_STEPS as f32);
                        if back >= 1.0 {
                            pitch
                        } else {
                            eased_between(&from, &pitch, back)
                        }
                    };
                    (step, pose)
                })
                .collect()
        }
    }

    /// Per-step changes of eye, view direction (degrees), and field of view over a move.
    fn step_changes(poses: &[PlateViewPose]) -> [Vec<f32>; 3] {
        let mut changes = [Vec::new(), Vec::new(), Vec::new()];
        for pair in poses.windows(2) {
            changes[0].push(pair[0].eye.distance(pair[1].eye));
            changes[1].push(angle_between(direction(&pair[0]), direction(&pair[1])).to_degrees());
            changes[2].push((pair[0].vertical_fov_deg - pair[1].vertical_fov_deg).abs());
        }
        changes
    }

    #[derive(Default)]
    struct Failures {
        count: usize,
        shown: Vec<String>,
    }

    impl Failures {
        fn add(&mut self, message: String) {
            self.count += 1;
            if self.shown.len() < 12 {
                self.shown.push(message);
            }
        }

        fn check(self, what: &str) {
            assert!(
                self.count == 0,
                "{what}: {} failures, first:\n{}",
                self.count,
                self.shown.join("\n")
            );
        }
    }

    #[test]
    fn the_sweep_poses_are_the_poses_the_camera_draws() {
        let hits = swept_hits();
        for hit in hits.iter().step_by(311) {
            for (height, viewport) in at_each_height(FOLLOW_VIEWPORTS) {
                let aspect = viewport.x / viewport.y;
                for (step, pose) in hit.poses(height, aspect) {
                    let drawn = hit.inputs(height, step, false).pose(aspect);
                    assert!(drawn.eye.distance(pose.eye) < 1e-5, "{}", hit.context);
                    assert!(
                        direction(&drawn).angle_between(direction(&pose)) < 1e-4,
                        "{}: step {}",
                        hit.context,
                        step - hit.meet
                    );
                    assert!((drawn.vertical_fov_deg - pose.vertical_fov_deg).abs() < 1e-4);
                }
            }
        }
    }

    #[test]
    fn the_follow_keeps_the_ball_framed_and_the_marker_in_view() {
        let hits = swept_hits();
        let mut failures = Failures::default();
        for hit in &hits {
            for (height, viewport) in at_each_height(FOLLOW_VIEWPORTS) {
                let end = hit.cue.replay_end_step();
                for (step, pose) in hit.poses(height, viewport.x / viewport.y) {
                    if step > end {
                        break;
                    }
                    let view = ScreenView::new(&pose, viewport);
                    if !hit.framed(height, &view, step) {
                        failures.add(format!(
                            "{} {height:?} {viewport}: step {} ball at {:?}",
                            hit.context,
                            step - hit.meet,
                            view.screen(hit.ball_at(step))
                        ));
                    }
                    if step >= hit.landing_step() && !view.in_view(hit.marker) {
                        failures.add(format!(
                            "{} {height:?} {viewport}: step {} marker at {:?}",
                            hit.context,
                            step - hit.meet,
                            view.screen(hit.marker)
                        ));
                    }
                }
            }
        }
        failures.check("framing");
    }

    #[test]
    fn the_follow_holds_the_pitch_shot_then_stays_at_home() {
        let hits = swept_hits();
        let mut failures = Failures::default();
        for hit in &hits {
            for (height, viewport) in at_each_height(FOLLOW_VIEWPORTS) {
                let aspect = viewport.x / viewport.y;
                let pitch = PlateViewPose::pitch_shot(height, aspect);
                for (step, pose) in hit.poses(height, aspect) {
                    if step <= hit.hold_end()
                        && (pose.eye != pitch.eye
                            || direction(&pose).angle_between(direction(&pitch)) > 1e-4
                            || pose.vertical_fov_deg != pitch.vertical_fov_deg)
                    {
                        failures.add(format!(
                            "{} {height:?}: hold step {}",
                            hit.context,
                            step - hit.meet
                        ));
                    }
                    if pose.eye.z > pitch_eye(height).z + 1e-4 || pose.eye.x.abs() > 0.01 {
                        failures.add(format!("{} {height:?}: eye at {}", hit.context, pose.eye));
                    }
                }
            }
        }
        failures.check("hold and eye");
    }

    #[test]
    fn every_follow_and_return_is_smooth() {
        let hits = swept_hits();
        let limits = [MAX_EYE_STEP, MAX_TURN_STEP_DEG, MAX_FOV_STEP_DEG];
        let names = ["eye", "turn", "fov"];
        let mut failures = Failures::default();
        let mut worst = [0.0_f32; 3];
        let mut worst_share = [0.0_f32; 3];
        for hit in &hits {
            for (height, viewport) in at_each_height(FOLLOW_VIEWPORTS) {
                let poses = hit.poses(height, viewport.x / viewport.y);
                let end = hit.cue.replay_end_step();
                let at = |step: u64| (step - hit.meet) as usize;
                let moves = [
                    ("follow", at(hit.hold_end().min(end)), at(end)),
                    ("return", at(end), at(end + RETURN_STEPS)),
                ];
                for (name, from, to) in moves {
                    let poses: Vec<_> = poses[from..=to].iter().map(|(_, pose)| *pose).collect();
                    for (quantity, changes) in step_changes(&poses).iter().enumerate() {
                        let summed: f32 = changes.iter().sum();
                        let largest = changes.iter().copied().fold(0.0, f32::max);
                        worst[quantity] = worst[quantity].max(largest);
                        if largest > limits[quantity] {
                            failures.add(format!(
                                "{} {height:?} {viewport} {name}: {} step {largest}",
                                hit.context, names[quantity]
                            ));
                        }
                        if summed > 0.0 {
                            worst_share[quantity] = worst_share[quantity].max(largest / summed);
                        }
                        if largest > summed * 0.1 + 1e-4 {
                            failures.add(format!(
                                "{} {height:?} {viewport} {name}: {} step {largest} of {summed}",
                                hit.context, names[quantity]
                            ));
                        }
                    }
                }
            }
        }
        println!("worst steps {worst:?}, worst shares {worst_share:?}");
        failures.check("smoothness");
    }

    #[test]
    fn a_straight_up_pop_up_stays_framed_under_the_elevation_cap() {
        use crate::presentation::stadium::FIELD_UNITS_PER_FOOT;
        // Straight up from the contact point to 150 feet and back down by the plate,
        // under gravity, one point per flight step.
        let contact = Vec3::new(0.0, 1.1, -0.2);
        let gravity =
            crate::game::ball_flight::GRAVITY_FEET_PER_SECOND_SQUARED * FIELD_UNITS_PER_FOOT;
        let rise_speed = (2.0 * gravity * 150.0 * FIELD_UNITS_PER_FOOT).sqrt();
        let points = (2.0 * rise_speed / gravity * 120.0) as usize;
        let shown: Vec<_> = (0..=points)
            .map(|index| {
                let t = index as f32 / 120.0;
                let up = (rise_speed * t - 0.5 * gravity * t * t).max(0.0);
                contact + Vec3::new(0.0, up, 0.3 * index as f32 / points as f32)
            })
            .collect();
        let hit = SweptHit {
            marker: Vec3::new(0.0, 0.13, 0.1),
            next_windup: u64::MAX,
            cue: HitFlightCue {
                landing_index: shown.len() - 1,
                pace: ReplayPace::new(BallFlight::default(), HitType::PopUp, &shown),
                shown,
                replay_start_step: 100,
            },
            meet: 100,
            context: "pop-up".into(),
        };
        for (height, viewport) in at_each_height(FOLLOW_VIEWPORTS) {
            let mut capped = false;
            for (step, pose) in hit.poses(height, viewport.x / viewport.y) {
                if step > hit.cue.replay_end_step() {
                    break;
                }
                let elevation = direction(&pose).y.asin().to_degrees();
                assert!(elevation <= FOLLOW_MAX_ELEVATION_DEG + 1e-3, "{elevation}");
                capped |= elevation > FOLLOW_MAX_ELEVATION_DEG - 1e-3;
                let view = ScreenView::new(&pose, viewport);
                assert!(
                    hit.framed(height, &view, step),
                    "{height:?} {viewport}: step {step} ball at {:?}",
                    view.screen(hit.ball_at(step))
                );
                if step >= hit.landing_step() {
                    assert!(view.in_view(hit.marker));
                }
            }
            assert!(capped, "{viewport}: the cap holds the camera at some point");
        }
    }

    #[test]
    fn the_return_ends_before_the_next_windup_without_changing_rule_timing() {
        assert_eq!(READY_DWELL_STEPS, 150);
        assert_eq!(RESULT_LINGER_STEPS, 90);
        let hits = swept_hits();
        let longest = hits
            .iter()
            .max_by_key(|hit| hit.cue.shown.len())
            .expect("hits");
        assert!(
            longest.cue.replay_end_step() + RETURN_STEPS <= longest.next_windup,
            "{}: the return ends at {} after the windup at {}",
            longest.context,
            longest.cue.replay_end_step() + RETURN_STEPS,
            longest.next_windup
        );
        for hit in &hits {
            let end = hit.cue.replay_end_step();
            assert!(end + RETURN_STEPS <= hit.next_windup, "{}", hit.context);
            for (height, viewport) in at_each_height(FOLLOW_VIEWPORTS) {
                let aspect = viewport.x / viewport.y;
                assert!(
                    matches!(hit.inputs(height, end, false).shot(), PlateShot::Return { back } if back == 0.0)
                        || end < hit.meet + FOLLOW_HOLD_STEPS,
                    "{}: the return begins at the replay's end",
                    hit.context
                );
                assert_eq!(
                    hit.inputs(height, end + RETURN_STEPS, false).pose(aspect),
                    PlateViewPose::pitch_shot(height, aspect),
                    "{} {height:?}: back at the pitch shot",
                    hit.context
                );
            }
        }
    }

    #[test]
    fn reduced_motion_cuts_to_one_still_shot_of_the_whole_hit() {
        let hits = swept_hits();
        let range = REDUCED_MOTION_FOV_RANGE;
        let mut failures = Failures::default();
        for hit in hits.iter().step_by(7) {
            for (height, viewport) in at_each_height(FOLLOW_VIEWPORTS) {
                let aspect = viewport.x / viewport.y;
                let hold_end = hit.meet + FOLLOW_HOLD_STEPS;
                assert_eq!(
                    hit.inputs(height, hold_end - 1, true).pose(aspect),
                    PlateViewPose::pitch_shot(height, aspect),
                    "{}: the contact hold first",
                    hit.context
                );
                let still = hit.inputs(height, hold_end, true).pose(aspect);
                assert_eq!(still.eye, REDUCED_MOTION_EYE);
                for step in [hold_end + 1, hit.cue.replay_end_step(), hit.next_windup] {
                    assert_eq!(
                        hit.inputs(height, step, true).pose(aspect),
                        still,
                        "{}",
                        hit.context
                    );
                }
                if !range.contains(&still.vertical_fov_deg) {
                    failures.add(format!(
                        "{} {height:?}: fov {}",
                        hit.context, still.vertical_fov_deg
                    ));
                }
                let view = ScreenView::new(&still, viewport);
                for &point in hit.cue.shown.iter().chain([&hit.marker]) {
                    if !in_band(&view, point) {
                        failures.add(format!(
                            "{} {height:?} {viewport}: {point} at {:?}",
                            hit.context,
                            view.screen(point)
                        ));
                        break;
                    }
                }
            }
        }
        failures.check("reduced motion");
    }

    #[test]
    fn the_pose_is_the_same_for_the_same_inputs_and_the_pitch_shot_without_a_hit() {
        let hits = swept_hits();
        let hit = &hits[hits.len() / 2];
        for height in CameraHeight::ALL {
            for step in hit.meet..hit.cue.replay_end_step() + RETURN_STEPS {
                for reduced_motion in [false, true] {
                    let inputs = hit.inputs(height, step, reduced_motion);
                    assert_eq!(inputs.pose(REFERENCE_ASPECT), inputs.pose(REFERENCE_ASPECT));
                }
            }
            // After a restart, the title, or the next pre-pitch pause the app clears the cues.
            for (meet_step, step) in [
                (None, 0),
                (None, hit.meet + 40),
                (Some(hit.meet), hit.meet + 40),
            ] {
                let inputs = PlateViewInputs {
                    step,
                    meet_step,
                    hit: None,
                    reduced_motion: false,
                    height,
                };
                assert_eq!(inputs.shot(), PlateShot::Pitch);
                assert_eq!(
                    inputs.pose(4.0 / 3.0),
                    PlateViewPose::pitch_shot(height, 4.0 / 3.0)
                );
            }
        }
    }

    // --- Spec 014 T004: what stays where it was in v0.7.0 (SC-004) ---

    /// The left, top, right and bottom edges of `points` on a 1280x720 screen, in pixels.
    fn edges_on_screen(view: &ScreenView, points: &[Vec3]) -> [f32; 4] {
        let screen = Vec2::new(1280.0, 720.0);
        let seen = points
            .iter()
            .map(|&point| view.screen(point).expect("in front") * screen);
        let (low, high) = seen.fold((Vec2::INFINITY, Vec2::NEG_INFINITY), |(low, high), at| {
            (low.min(at), high.max(at))
        });
        [low.x, low.y, high.x, high.y]
    }

    /// Where the batter, the pitcher, the plate and the zone were in v0.7.0, at each height.
    const V070_WAITING: [(CameraHeight, [[f32; 4]; 4]); 3] = [
        (
            CameraHeight::High,
            [
                [380.04, 107.10, 487.52, 555.34],
                [636.61, 201.21, 676.49, 317.00],
                [582.77, 558.71, 697.23, 596.40],
                [580.78, 290.22, 699.22, 445.36],
            ],
        ),
        (
            CameraHeight::Middle,
            [
                [382.89, 114.26, 487.52, 561.90],
                [636.62, 255.61, 676.34, 370.59],
                [581.58, 573.06, 698.42, 604.72],
                [580.71, 295.34, 699.29, 452.50],
            ],
        ),
        (
            CameraHeight::Low,
            [
                [386.26, 113.10, 488.03, 556.39],
                [636.63, 300.05, 676.28, 414.75],
                [580.70, 575.73, 699.30, 600.47],
                [580.77, 291.10, 699.23, 448.93],
            ],
        ),
    ];

    /// Spec 014 T028: from the set to the release, the pitcher and the ball in its hand are in the
    /// picture and clear of the batter, whichever hands they use. The other two pairs of hands are
    /// these two in a mirror.
    #[test]
    fn the_pitcher_and_the_release_are_seen_past_the_batter() {
        use crate::game::pitching::mirror_point;
        let batter: Vec<_> = Difficulty::ALL
            .into_iter()
            .flat_map(waiting_poses)
            .step_by(6)
            .flat_map(|pose| batter_capsules(&pose))
            .collect();
        let anchor = pitcher_anchor();
        let mut seen = 0;
        for step in (0..=RELEASE_STEP).step_by(5).chain([RELEASE_STEP]) {
            let pose = pitcher_pose(step as f32);
            let joints = forward_kinematics(anchor, &pose);
            let mut points = vec![
                joints[Joint::Neck.index()].transform_point(HEAD_CENTER),
                joints[Joint::Pelvis.index()].translation,
                crate::presentation::figures::pitcher_ball_position(anchor, &pose, step as f32),
            ];
            for side in Side::BOTH {
                points.push(hand_position(&joints, side));
                points.push(ankle_position(&joints, side));
            }
            if step == RELEASE_STEP {
                points.push(crate::app::PITCH_RELEASE_POSITION);
            }
            for (index, right) in points.into_iter().enumerate() {
                for point in [right, mirror_point(right)] {
                    let context = format!("step {step}, point {index}: {point}");
                    for (height, viewport) in at_each_height(framing_viewports()) {
                        let view = pitch_shot_view(height, viewport);
                        assert!(view.in_view(point), "{height:?} {viewport} {context}");
                    }
                    for height in CameraHeight::ALL {
                        for &(start, end, radius) in &batter {
                            assert!(
                                segment_distance(pitch_eye(height), point, start, end) > radius,
                                "{height:?} {context}: behind the batter"
                            );
                        }
                    }
                    seen += 1;
                }
            }
        }
        assert!(seen > 300, "{seen} points");
    }

    /// The pitcher is the one that moves: back with the mound, so it looks smaller (spec 014 FR-019).
    #[test]
    fn while_waiting_everything_near_home_is_where_it_was_in_v0_7_0() {
        let zone = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(u, v)| {
            PITCH_CONTACT_POSITION + Vec3::new(ZONE_HALF_WIDTH * u, ZONE_HALF_HEIGHT * v, 0.0)
        });
        let now = V070_WAITING.map(|(height, _)| {
            let pose = PlateViewPose::pitch_shot(height, REFERENCE_ASPECT);
            let view = ScreenView::new(&pose, Vec2::new(1280.0, 720.0));
            let figure = |kind: FigureKind| {
                edges_on_screen(
                    &view,
                    &figure_points(kind, kind.anchor(), &kind.starting_pose()),
                )
            };
            [
                figure(FigureKind::Batter),
                figure(FigureKind::Pitcher),
                edges_on_screen(&view, &HOME_PLATE_POINTS),
                edges_on_screen(&view, &zone),
            ]
        });
        for ((height, was), now) in V070_WAITING.into_iter().zip(now) {
            for (what, (was, now)) in ["batter", "pitcher", "plate", "zone"]
                .into_iter()
                .zip(was.into_iter().zip(now))
            {
                if what == "pitcher" {
                    let tall = |edges: [f32; 4]| edges[3] - edges[1];
                    let middle = |edges: [f32; 4]| (edges[0] + edges[2]) / 2.0;
                    let share = tall(now) / tall(was);
                    assert!((0.6..0.8).contains(&share), "{height:?}: {share} as tall");
                    assert!((middle(now) - middle(was)).abs() <= 10.0, "{height:?}");
                    continue;
                }
                for (was, now) in was.into_iter().zip(now) {
                    assert!(
                        (was - now).abs() <= 1.0,
                        "{height:?} {what}: {was} is {now}"
                    );
                }
            }
        }
    }
}
