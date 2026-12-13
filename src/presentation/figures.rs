//! Player figures (spec 004): the pitcher, the batter, and the catcher.
//!
//! Each figure is a small hierarchy of rigid blocks on joints, built in code from shared cuboid
//! meshes (research R1, contracts/figures.md). Poses come from pure functions of rule steps:
//! keyframe tables sampled with smoothstep easing, a forward-kinematics pass that gives the world
//! position of any joint or bat point, and a two-bone solve that puts hands on the bat or glove
//! and feet on the ground (research R2). Because every pose is a function of the rule clock and
//! the cues the app publishes after the rules run (`FigureCues`), figures freeze with the game and
//! can be unit tested without rendering. Nothing here changes a rule result.
//!
//! Figure-local frame: +Y up, +Z the way the figure faces, +X its left side.

use std::f32::consts::PI;

use bevy::prelude::*;

use crate::app::PITCH_CONTACT_POSITION;

// --- Part sizes (contracts/figures.md `Build`; scene units) ---

/// Head cube edge.
pub const HEAD_SIZE: f32 = 0.28;
/// Torso block: width, height, depth.
pub const TORSO_SIZE: Vec3 = Vec3::new(0.40, 0.55, 0.24);
/// Pelvis block: width, height, depth.
pub const PELVIS_BLOCK_SIZE: Vec3 = Vec3::new(0.38, 0.18, 0.22);
/// Upper arm length, shoulder to elbow.
pub const UPPER_ARM_LENGTH: f32 = 0.30;
/// Forearm length, elbow to wrist.
pub const FOREARM_LENGTH: f32 = 0.28;
/// Thickness of both arm blocks.
pub const ARM_THICKNESS: f32 = 0.15;
/// Hand cube edge.
pub const HAND_SIZE: f32 = 0.12;
/// Thigh length, hip to knee.
pub const THIGH_LENGTH: f32 = 0.42;
/// Shin length, knee to ankle.
pub const SHIN_LENGTH: f32 = 0.42;
/// Thickness of both leg blocks.
pub const LEG_THICKNESS: f32 = 0.18;
/// Foot block: width, height, depth.
pub const FOOT_SIZE: Vec3 = Vec3::new(0.16, 0.08, 0.26);
/// Bat length, knob to end.
pub const BAT_LENGTH: f32 = 1.0;
/// Bat handle thickness.
pub const BAT_HANDLE_THICKNESS: f32 = 0.06;
/// Bat barrel thickness.
pub const BAT_BARREL_THICKNESS: f32 = 0.11;
/// Share of the bat's length that is handle; the rest is barrel.
pub const BAT_HANDLE_SHARE: f32 = 0.4;
/// Glove block on the glove hand: width, height, depth.
pub const GLOVE_SIZE: Vec3 = Vec3::new(0.18, 0.18, 0.08);
/// Cap block: width, height, depth.
pub const CAP_SIZE: Vec3 = Vec3::new(0.30, 0.08, 0.34);

// --- Joint offsets (data-model.md `Joint`; parent frame, scene units) ---

/// Pelvis above the figure's anchor (its feet) in the rest pose.
pub const PELVIS_HEIGHT: f32 = 0.97;
/// Spine joint above the pelvis joint: the top of the pelvis block.
pub const SPINE_OFFSET: Vec3 = Vec3::new(0.0, 0.09, 0.0);
/// Neck joint above the spine joint: the top of the torso.
pub const NECK_OFFSET: Vec3 = Vec3::new(0.0, 0.55, 0.0);
/// Left shoulder from the spine joint; the right shoulder mirrors it in X.
pub const SHOULDER_OFFSET: Vec3 = Vec3::new(0.275, 0.48, 0.0);
/// Left hip from the pelvis joint; the right hip mirrors it in X.
pub const HIP_OFFSET: Vec3 = Vec3::new(0.11, -0.05, 0.0);
/// Elbow to the center of the hand: the forearm plus half a hand.
pub const HAND_REACH: f32 = FOREARM_LENGTH + HAND_SIZE * 0.5;
/// Ankle above the sole: the foot's height.
pub const ANKLE_HEIGHT: f32 = FOOT_SIZE.y;
/// Head center above the neck joint.
pub const HEAD_CENTER: Vec3 = Vec3::new(0.0, 0.16, 0.0);

// --- Colors (contracts/figures.md; fixed across themes, like the rest of the 3D scene) ---

/// Pitcher and catcher (the fielding side): today's pitcher red.
pub const FIELDING_TEAM_COLOR: Color = Color::srgb(0.72, 0.17, 0.10);
/// Batter: today's batter blue.
pub const BATTING_TEAM_COLOR: Color = Color::srgb(0.08, 0.15, 0.71);
/// Pants on every figure.
pub const PANTS_COLOR: Color = Color::srgb(0.86, 0.86, 0.82);
/// Head and hands.
pub const SKIN_COLOR: Color = Color::srgb(0.80, 0.60, 0.45);
/// Shoes and gloves.
pub const DARK_COLOR: Color = Color::srgb(0.13, 0.10, 0.09);
/// The bat.
pub const WOOD_COLOR: Color = Color::srgb(0.86, 0.71, 0.46);
/// The swing streak, before its fade.
pub const STREAK_COLOR: Color = Color::srgba(1.0, 1.0, 1.0, 0.45);

// --- Timeline (contracts/figure-timeline.md; 120 Hz rule steps) ---

/// Last step of the set position at the start of the pre-pitch pause.
pub const SET_END_STEP: u64 = 29;
/// First step of the windup.
pub const WINDUP_START_STEP: u64 = 30;
/// Front leg at its highest.
pub const LEG_LIFT_PEAK_STEP: u64 = 80;
/// Hands break: the ball moves from the glove to the throwing hand.
pub const HANDS_BREAK_STEP: u64 = 95;
/// Stride planted and the throwing arm fully cocked.
pub const ARM_COCK_STEP: u64 = 135;
/// The release: the rules' pitch launch, the first step of `PitchInFlight`; it must equal
/// `READY_DWELL_STEPS` (checked by a test).
pub const RELEASE_STEP: u64 = 150;
/// The pitcher's follow-through after the release, ending in the fielding stance.
pub const PITCHER_FOLLOW_THROUGH_STEPS: u64 = 30;
/// The batter's follow-through from the contact pose to the finish.
pub const BATTER_FOLLOW_THROUGH_STEPS: u64 = 18;
/// How long the swing streak shows, fading.
pub const SWING_STREAK_STEPS: u64 = 8;
/// Letting go of the load eases back to the stance over this many steps.
pub const LOAD_RELEASE_EASE_STEPS: u64 = 6;
/// The pitcher's reaction turn after a hit eases in over this many steps.
pub const REACTION_TURN_STEPS: u64 = 30;

const _: () = assert!(
    SET_END_STEP < WINDUP_START_STEP
        && WINDUP_START_STEP < LEG_LIFT_PEAK_STEP
        && LEG_LIFT_PEAK_STEP < HANDS_BREAK_STEP
        && HANDS_BREAK_STEP < ARM_COCK_STEP
        && ARM_COCK_STEP < RELEASE_STEP,
    "the windup's steps are in order"
);
const _: () = assert!(
    RELEASE_STEP - WINDUP_START_STEP == 120,
    "a fixed 1.0 s windup (research R3)"
);

// --- Swing geometry (research R5, R6) ---

/// The batter's spine stands this far off the pitch line, level with the ideal contact point.
pub const BATTER_SPINE_OFF_PITCH_LINE: f32 = 0.80;
/// The bat's knob sits this far out from the spine's axis at contact.
pub const BAT_GRIP_OUT: f32 = 0.30;
/// The grip above the spine joint at contact.
pub const BAT_GRIP_UP: f32 = 0.16;
/// Largest bat angle from square the arc reaches; past it the body lunges or leans back.
pub const MAX_BAT_ANGLE: f32 = 50.0 * PI / 180.0;
/// The bat's start behind the batter, where the swing streak begins.
pub const STREAK_START_ANGLE: f32 = -110.0 * PI / 180.0;
/// The bat's angle at the end of the follow-through.
pub const FINISH_BAT_ANGLE: f32 = 150.0 * PI / 180.0;
/// The natural stride's range along the pitch line (toward the pitcher is positive).
pub const NATURAL_STRIDE_MIN: f32 = -0.30;
pub const NATURAL_STRIDE_MAX: f32 = 0.40;
/// The pelvis drops this much per unit of lunge or lean back.
pub const LUNGE_DROP_PER_UNIT: f32 = 0.10;

// --- Reactions and idle motion (research R11) ---

/// Most the pitcher turns to follow a hit.
pub const MAX_REACTION_TURN: f32 = 150.0 * PI / 180.0;
/// Idle breathing bob: frequency and height.
pub const IDLE_BOB_HZ: f32 = 0.5;
pub const IDLE_BOB_AMPLITUDE: f32 = 0.01;

// --- Anchors (data-model.md `FigureKind`) ---

/// The batter's feet: in the +X box, the spine level with the ideal contact point.
pub const BATTER_ANCHOR: Vec3 = Vec3::new(
    BATTER_SPINE_OFF_PITCH_LINE,
    0.13,
    PITCH_CONTACT_POSITION.z,
);
const _: () = assert!(BATTER_ANCHOR.x > 0.0, "the batter is right-handed (+X box)");
