//! Player figures (spec 004): the pitcher, the batter, and the catcher.
//!
//! Each figure is a small hierarchy of rigid parts on joints, built in code: the rounded parts are in
//! `body.rs` (spec 013 contracts/players-look.md). Poses come from pure functions of rule steps:
//! keyframe tables sampled with smoothstep easing, a forward-kinematics pass that gives the world
//! position of any joint or bat point, and a two-bone solve that puts hands on the bat or glove
//! and feet on the ground (research R2). Because every pose is a function of the rule clock and
//! the cues the app publishes after the rules run (`FigureCues`), figures freeze with the game and
//! can be unit tested without rendering. Nothing here changes a rule result.
//!
//! Figure-local frame: +Y up, +Z the way the figure faces, +X its left side.
//!
//! Every figure is posed in right-handed terms. A left-handed one is drawn as its reflection across
//! the pitch line: its anchor and each joint's transform reflected, with the same meshes (spec 011
//! research R2).

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};

use crate::app::{
    CONTACT_HEIGHT_MIN, ContactCue, ContactKind, FigureCues, PITCH_CONTACT_POSITION,
    PresentationSnapshot, RuleClock,
};
use crate::game::ball_flight::CONTACT_ORIGIN_FEET;
use crate::game::hitting::{LoadParts, LoadState};
use crate::game::pitch::Pitch;
use crate::game::pitching::{Difficulty, Hand, MatchUp, mirror_point};
use crate::platform::persistence::{
    AluminumShape, CameraView, PlayerSettings, SystemMotionPreference,
};
use crate::presentation::animation::flight_scene_position;
use crate::presentation::bat::{BatLook, Finish, bat_meshes, one_piece, two_piece};
use crate::presentation::body::{self, Look, Stuff};
use crate::presentation::input::LoadControl;

// --- Part sizes (contracts/figures.md `Build`; scene units) ---

/// Head cube edge.
pub const HEAD_SIZE: f32 = 0.28;
/// Upper arm length, shoulder to elbow.
pub const UPPER_ARM_LENGTH: f32 = 0.30;
/// Forearm length, elbow to wrist.
pub const FOREARM_LENGTH: f32 = 0.28;
/// Hand cube edge.
pub const HAND_SIZE: f32 = 0.12;
/// Thigh length, hip to knee.
pub const THIGH_LENGTH: f32 = 0.42;
/// Shin length, knee to ankle.
pub const SHIN_LENGTH: f32 = 0.42;
/// Foot block: width, height, depth.
pub const FOOT_SIZE: Vec3 = Vec3::new(0.16, 0.08, 0.26);
/// Bat length, knob to end.
pub const BAT_LENGTH: f32 = 1.0;
/// Thickness of the box the round handle is measured by (`bat.rs` draws it inside).
pub const BAT_HANDLE_THICKNESS: f32 = 0.06;
/// Thickness of the box the round barrel is measured by.
pub const BAT_BARREL_THICKNESS: f32 = 0.11;
/// Share of the bat's length that is handle; the rest is barrel.
pub const BAT_HANDLE_SHARE: f32 = 0.4;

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

/// Pants on every figure.
pub const PANTS_COLOR: Color = Color::srgb(0.86, 0.86, 0.82);
/// Shoes and gloves.
pub const DARK_COLOR: Color = Color::srgb(0.13, 0.10, 0.09);
/// Batting gloves: off-white, clear of the black grip and of every wood (spec 013 research R4).
pub const BATTING_GLOVE_COLOR: Color = Color::srgb(0.88, 0.88, 0.85);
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

/// The batter's spine stands this far off the pitch line, level with the ideal contact point:
/// the nearest spot with two ball widths of clear space beside the zone (spec 009 research R1).
pub const BATTER_SPINE_OFF_PITCH_LINE: f32 = 1.03;
/// The bat's knob sits this far out from the spine's axis at contact.
pub const BAT_GRIP_OUT: f32 = 0.30;
/// The grip above the spine joint at contact.
pub const BAT_GRIP_UP: f32 = 0.16;
/// Largest bat angle from square the arc reaches, where the bat is long enough (`most_turn`). Out
/// front the batter stays in the box and the ball comes on to the bat. Late, the body leans back.
pub const MAX_BAT_ANGLE: f32 = 50.0 * PI / 180.0;
/// The bat's start behind the batter, where the swing streak begins.
pub const STREAK_START_ANGLE: f32 = -110.0 * PI / 180.0;
/// The natural stride's range along the pitch line (toward the pitcher is positive). The
/// forward limit keeps the front foot inside the batter's box.
pub const NATURAL_STRIDE_MIN: f32 = -0.30;
pub const NATURAL_STRIDE_MAX: f32 = 0.22;
/// The pelvis drops this much per unit of lean back.
pub const LUNGE_DROP_PER_UNIT: f32 = 0.10;

// --- Reactions and idle motion (research R11) ---

/// Most the pitcher turns to follow a hit.
pub const MAX_REACTION_TURN: f32 = 150.0 * PI / 180.0;
/// Most the batter turns its head and shoulders to watch a hit after the follow-through.
pub const MAX_WATCH_TURN: f32 = 90.0 * PI / 180.0;
/// Share of the batter's watch turn taken by the shoulders (spine); the head turns the rest.
pub const WATCH_SPINE_SHARE: f32 = 0.35;
/// Idle breathing bob: frequency and height.
pub const IDLE_BOB_HZ: f32 = 0.5;
pub const IDLE_BOB_AMPLITUDE: f32 = 0.01;

// --- The catcher (research R8; data-model.md `CatcherState`) ---

/// Depth (scene Z) of the catcher's pelvis, on the pitch line far enough behind the mitt that
/// the mitt is held out clear of the chest.
pub const CATCHER_PELVIS_DEPTH: f32 = -3.30;
/// The catcher's mitt: wide and tall, thin along the forearm, so its face looks down the arm at
/// the pitcher (width, thickness along the forearm, height).
pub const CATCHER_MITT_SIZE: Vec3 = Vec3::new(0.30, 0.10, 0.30);
/// The mitt's center, in the glove forearm's frame: at the end of the forearm, in place of the
/// hand.
pub const CATCHER_MITT_CENTER: Vec3 =
    Vec3::new(0.0, -(FOREARM_LENGTH + CATCHER_MITT_SIZE.y * 0.5), 0.0);
/// How far a caught ball's center sits past the mitt's face, so the drawn ball rests on the pocket's
/// floor.
pub const CATCHER_MITT_BALL_SEAT: f32 = 0.01;
/// Where a caught ball's center sits, in the glove forearm's frame.
pub const CATCHER_MITT_POCKET: Vec3 = Vec3::new(
    0.0,
    -(FOREARM_LENGTH + CATCHER_MITT_SIZE.y + CATCHER_MITT_BALL_SEAT),
    0.0,
);
/// Mitt leather: brown, so it reads apart from the dark shoes and the red sleeves.
pub const MITT_COLOR: Color = Color::srgb(0.48, 0.27, 0.12);
/// How far the pelvis drops from standing into the crouch.
pub const CATCHER_CROUCH_DROP: f32 = 0.48;
/// The crouch's forward lean, in degrees; the head tilts back as much to watch the pitcher.
pub const CATCHER_CROUCH_LEAN_DEG: f32 = 8.0;
/// Ankles in the crouch, figure-local: wide, a little ahead of the hips.
pub const CATCHER_CROUCH_FEET: [Vec3; 2] = [
    Vec3::new(0.27, ANKLE_HEIGHT, 0.08),
    Vec3::new(-0.27, ANKLE_HEIGHT, 0.08),
];
/// The mitt arm's elbow bend in the crouch (spine frame): down and out to the glove side, so
/// the forearm points ahead and the mitt's face looks at the pitcher.
pub const CATCHER_MITT_ELBOW: Vec3 = Vec3::new(0.3, -1.0, 0.0);
/// The bare (right) hand in the crouch, figure-local: tucked by the right thigh.
pub const CATCHER_BARE_HAND_CROUCH: Vec3 = Vec3::new(-0.30, 0.52, 0.12);
/// How far the pelvis sits below standing once the catcher has risen.
pub const CATCHER_RISE_DROP: f32 = 0.04;
/// Ankles once risen, figure-local.
pub const CATCHER_RISE_FEET: [Vec3; 2] = [
    Vec3::new(0.16, ANKLE_HEIGHT, 0.02),
    Vec3::new(-0.16, ANKLE_HEIGHT, -0.02),
];
/// The mitt's pocket once risen, in the spine's frame: held up in front of the chest.
pub const CATCHER_RISE_MITT: Vec3 = Vec3::new(0.12, 0.30, 0.55);
/// The bare hand by the side once risen, figure-local.
pub const CATCHER_BARE_HAND_RISE: Vec3 = Vec3::new(-0.33, 0.62, 0.04);
/// How far the mitt's pocket may be from the ball before the catcher's body shifts to it.
pub const CATCHER_MITT_TOLERANCE: f32 = 0.005;
/// Corrections of that shift; a few settle it for every strike.
const CATCHER_SHIFT_PASSES: usize = 6;
/// The lowest the crouching catcher's hips get, reaching for a pitch far below the zone.
pub const CATCHER_HIPS_MIN: f32 = 0.25;
/// How far the chest bows for each unit the hips would have sunk below that.
const CATCHER_BOW_DEG_PER_UNIT: f32 = 250.0;
const CATCHER_BOW_PASSES: usize = 24;
/// Where the catcher stands: under the pelvis, facing the pitcher (+Z).
pub const CATCHER_ANCHOR: Vec3 = Vec3::new(0.0, 0.0, CATCHER_PELVIS_DEPTH);
const _: () = assert!(
    CATCHER_PELVIS_DEPTH < crate::app::CATCHER_GLOVE_DEPTH,
    "the catcher's body is behind its glove"
);

// --- Anchors (data-model.md `FigureKind`) ---

/// The batter's feet: in the +X box, the spine level with the ideal contact point.
pub const BATTER_ANCHOR: Vec3 =
    Vec3::new(BATTER_SPINE_OFF_PITCH_LINE, 0.13, PITCH_CONTACT_POSITION.z);
const _: () = assert!(
    BATTER_ANCHOR.x > 0.0,
    "the batter is posed in right-handed terms (+X box); a left-hander is drawn reflected"
);

// --- Joints and poses (data-model.md `Joint`, `Pose`) ---

/// A figure's joints, parents before children. `Grip` holds the batter's bat; the other figures
/// carry it but have nothing on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
pub enum Joint {
    Pelvis,
    Spine,
    Neck,
    ShoulderL,
    ElbowL,
    ShoulderR,
    ElbowR,
    HipL,
    KneeL,
    HipR,
    KneeR,
    Grip,
}

impl Joint {
    pub const COUNT: usize = 12;
    /// Every joint, each after its parent.
    pub const ALL: [Joint; Joint::COUNT] = [
        Joint::Pelvis,
        Joint::Spine,
        Joint::Neck,
        Joint::ShoulderL,
        Joint::ElbowL,
        Joint::ShoulderR,
        Joint::ElbowR,
        Joint::HipL,
        Joint::KneeL,
        Joint::HipR,
        Joint::KneeR,
        Joint::Grip,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    /// The joint this one hangs from; `None` for the pelvis, which hangs from the anchor.
    pub fn parent(self) -> Option<Joint> {
        match self {
            Joint::Pelvis => None,
            Joint::Spine | Joint::HipL | Joint::HipR => Some(Joint::Pelvis),
            Joint::Neck | Joint::ShoulderL | Joint::ShoulderR | Joint::Grip => Some(Joint::Spine),
            Joint::ElbowL => Some(Joint::ShoulderL),
            Joint::ElbowR => Some(Joint::ShoulderR),
            Joint::KneeL => Some(Joint::HipL),
            Joint::KneeR => Some(Joint::HipR),
        }
    }

    /// Rest translation in the parent's frame (the anchor's for the pelvis). The grip's
    /// translation comes from the pose instead.
    pub fn rest_offset(self) -> Vec3 {
        match self {
            Joint::Pelvis => Vec3::Y * PELVIS_HEIGHT,
            Joint::Spine => SPINE_OFFSET,
            Joint::Neck => NECK_OFFSET,
            Joint::ShoulderL => SHOULDER_OFFSET,
            Joint::ShoulderR => mirror(SHOULDER_OFFSET),
            Joint::ElbowL | Joint::ElbowR => Vec3::NEG_Y * UPPER_ARM_LENGTH,
            Joint::HipL => HIP_OFFSET,
            Joint::HipR => mirror(HIP_OFFSET),
            Joint::KneeL | Joint::KneeR => Vec3::NEG_Y * THIGH_LENGTH,
            Joint::Grip => Vec3::ZERO,
        }
    }
}

/// Reflects a figure-local point to the other side.
const fn mirror(point: Vec3) -> Vec3 {
    Vec3::new(-point.x, point.y, point.z)
}

/// A figure's left or right side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Side {
    Left,
    Right,
}

impl Side {
    pub const BOTH: [Side; 2] = [Side::Left, Side::Right];

    /// +1 on the left (+X), -1 on the right.
    pub fn sign(self) -> f32 {
        match self {
            Side::Left => 1.0,
            Side::Right => -1.0,
        }
    }

    pub fn index(self) -> usize {
        match self {
            Side::Left => 0,
            Side::Right => 1,
        }
    }

    pub fn shoulder(self) -> Joint {
        match self {
            Side::Left => Joint::ShoulderL,
            Side::Right => Joint::ShoulderR,
        }
    }

    pub fn elbow(self) -> Joint {
        match self {
            Side::Left => Joint::ElbowL,
            Side::Right => Joint::ElbowR,
        }
    }

    pub fn hip(self) -> Joint {
        match self {
            Side::Left => Joint::HipL,
            Side::Right => Joint::HipR,
        }
    }

    pub fn knee(self) -> Joint {
        match self {
            Side::Left => Joint::KneeL,
            Side::Right => Joint::KneeR,
        }
    }
}

/// A rotation per joint plus the translations the joints' rotations cannot give: the root offset
/// (the batter's stride and lunge, the catcher's rise), the grip's place in the spine's frame,
/// and where each ankle is planted (figure-local). Limbs that reach a target are solved into the
/// rotations by `reach_with_arm` and `plant_feet`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub joints: [Quat; Joint::COUNT],
    /// Pelvis offset from its rest place, figure-local.
    pub root: Vec3,
    /// Grip joint translation in the spine's frame.
    pub grip: Vec3,
    /// Ankle targets, figure-local, `[left, right]`.
    pub feet: [Vec3; 2],
}

/// Feet under the hips, legs straight.
pub const REST_FEET: [Vec3; 2] = [
    Vec3::new(HIP_OFFSET.x, ANKLE_HEIGHT, 0.0),
    Vec3::new(-HIP_OFFSET.x, ANKLE_HEIGHT, 0.0),
];

impl Pose {
    /// Standing straight, arms down, feet under the hips.
    pub const REST: Pose = Pose {
        joints: [Quat::IDENTITY; Joint::COUNT],
        root: Vec3::ZERO,
        grip: Vec3::ZERO,
        feet: REST_FEET,
    };

    pub fn rotation(&self, joint: Joint) -> Quat {
        self.joints[joint.index()]
    }

    pub fn set(&mut self, joint: Joint, rotation: Quat) {
        self.joints[joint.index()] = rotation;
    }

    /// This pose with one joint's rotation replaced.
    pub fn with(mut self, joint: Joint, rotation: Quat) -> Self {
        self.set(joint, rotation);
        self
    }

    /// Blends `a` toward `b`: each joint slerped, translations lerped; `t` clamped to [0, 1].
    pub fn lerp(a: &Pose, b: &Pose, t: f32) -> Pose {
        if t <= 0.0 {
            return *a;
        }
        if t >= 1.0 {
            return *b;
        }
        let mut joints = a.joints;
        for (joint, target) in joints.iter_mut().zip(b.joints) {
            // Equal keys stay exact, so a held pose is the same pose.
            if *joint != target {
                *joint = joint.slerp(target, t).normalize();
            }
        }
        Pose {
            joints,
            root: a.root.lerp(b.root, t),
            grip: a.grip.lerp(b.grip, t),
            feet: [a.feet[0].lerp(b.feet[0], t), a.feet[1].lerp(b.feet[1], t)],
        }
    }

    /// Every value finite and every joint rotation a unit quaternion.
    pub fn is_valid(&self) -> bool {
        self.joints
            .iter()
            .all(|rotation| rotation.is_finite() && rotation.is_normalized())
            && self.root.is_finite()
            && self.grip.is_finite()
            && self.feet.iter().all(|foot| foot.is_finite())
    }
}

// --- Keyframe tables (data-model.md `Keyframe table`) ---

/// Smoothstep easing of `t`, clamped to [0, 1].
pub fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Poses at strictly increasing steps; sampling eases between the two around a step.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyframeTable {
    keys: Vec<(f32, Pose)>,
}

impl KeyframeTable {
    /// `None` if there are no keys or the steps do not strictly increase.
    pub fn new(keys: Vec<(f32, Pose)>) -> Option<Self> {
        let increasing = keys.windows(2).all(|pair| pair[0].0 < pair[1].0);
        (!keys.is_empty() && increasing).then_some(Self { keys })
    }

    /// The pose at `step`: the first key before its step, the last after its step, and a
    /// smoothstep blend of the two keys around it in between.
    pub fn sample(&self, step: f32) -> Pose {
        let next = self.keys.partition_point(|(key_step, _)| *key_step <= step);
        if next == 0 {
            return self.keys[0].1;
        }
        let (from_step, from) = &self.keys[next - 1];
        let Some((to_step, to)) = self.keys.get(next) else {
            return *from;
        };
        Pose::lerp(
            from,
            to,
            smoothstep((step - from_step) / (to_step - from_step)),
        )
    }
}

// --- Kinematics (research R2, contracts/figures.md `Arm solve`) ---

/// A joint's translation in its parent's frame for `pose`.
pub fn local_translation(joint: Joint, pose: &Pose) -> Vec3 {
    match joint {
        Joint::Pelvis => joint.rest_offset() + pose.root,
        Joint::Grip => pose.grip,
        _ => joint.rest_offset(),
    }
}

/// World transform of every joint, indexed by `Joint::index`, for a figure at `anchor`.
pub fn forward_kinematics(anchor: Transform, pose: &Pose) -> [Transform; Joint::COUNT] {
    let mut world = [anchor; Joint::COUNT];
    for joint in Joint::ALL {
        let parent = joint
            .parent()
            .map_or(anchor, |parent| world[parent.index()]);
        let local = Transform::from_translation(local_translation(joint, pose))
            .with_rotation(pose.rotation(joint));
        world[joint.index()] = parent.mul_transform(local);
    }
    world
}

/// Center of a hand.
pub fn hand_position(joints: &[Transform; Joint::COUNT], side: Side) -> Vec3 {
    joints[side.elbow().index()].transform_point(Vec3::NEG_Y * HAND_REACH)
}

/// An ankle.
pub fn ankle_position(joints: &[Transform; Joint::COUNT], side: Side) -> Vec3 {
    joints[side.knee().index()].transform_point(Vec3::NEG_Y * SHIN_LENGTH)
}

/// The point `along` units from the knob down the bat's centerline.
pub fn bat_point(joints: &[Transform; Joint::COUNT], along: f32) -> Vec3 {
    joints[Joint::Grip.index()].transform_point(Vec3::Z * along)
}

/// The point on the bat's centerline nearest `target`.
pub fn bat_point_nearest(joints: &[Transform; Joint::COUNT], target: Vec3) -> Vec3 {
    let grip = joints[Joint::Grip.index()];
    let along = grip.rotation.inverse() * (target - grip.translation);
    bat_point(joints, along.z.clamp(0.0, BAT_LENGTH))
}

/// Rotations for a two-bone chain whose bones, at rest, hang along -Y: the first local to the
/// chain root's parent frame, the second local to the first bone. They put the chain's end on
/// `target` (in the parent frame, relative to the chain root), with the middle joint bending
/// toward `hint`. A target out of reach straightens the chain toward it.
pub fn two_bone_solve(target: Vec3, upper: f32, lower: f32, hint: Vec3) -> (Quat, Quat) {
    let length = target.length();
    let direction = if length > 1e-6 {
        target / length
    } else {
        Vec3::NEG_Y
    };
    // Keep the middle joint off its two singular points: folded flat and fully straight.
    let distance = length.clamp((upper - lower).abs() + 1e-4, upper + lower - 1e-5);
    let cos_root = ((upper * upper + distance * distance - lower * lower)
        / (2.0 * upper * distance))
        .clamp(-1.0, 1.0);
    let bend = hint - direction * hint.dot(direction);
    let bend = if bend.length_squared() > 1e-10 {
        bend.normalize()
    } else {
        direction.any_orthonormal_vector()
    };
    let upper_direction = direction * cos_root + bend * (1.0 - cos_root * cos_root).sqrt();
    let lower_direction = (direction * distance - upper_direction * upper).normalize();
    let first = Quat::from_rotation_arc(Vec3::NEG_Y, upper_direction);
    let second =
        Quat::from_rotation_arc(Vec3::NEG_Y, (first.inverse() * lower_direction).normalize());
    (first, second)
}

/// Solves one arm so its hand reaches `target` (figure-local); the elbow bends toward `hint`,
/// given in the spine's frame.
pub fn reach_with_arm(pose: &mut Pose, side: Side, target: Vec3, hint: Vec3) {
    let spine = forward_kinematics(Transform::IDENTITY, pose)[Joint::Spine.index()];
    let shoulder = side.shoulder();
    let local = spine.rotation.inverse() * (target - spine.translation) - shoulder.rest_offset();
    let (upper, lower) = two_bone_solve(local, UPPER_ARM_LENGTH, HAND_REACH, hint);
    pose.set(shoulder, upper);
    pose.set(side.elbow(), lower);
}

/// Solves both legs so each ankle is on its target in `pose.feet`, knees bending forward.
pub fn plant_feet(pose: &mut Pose) {
    let pelvis = forward_kinematics(Transform::IDENTITY, pose)[Joint::Pelvis.index()];
    for side in Side::BOTH {
        let hip = side.hip();
        let local = pelvis.rotation.inverse() * (pose.feet[side.index()] - pelvis.translation)
            - hip.rest_offset();
        let (thigh, shin) = two_bone_solve(local, THIGH_LENGTH, SHIN_LENGTH, Vec3::Z);
        pose.set(hip, thigh);
        pose.set(side.knee(), shin);
    }
}

// --- Rotation helpers (figure-local; limbs hang along -Y at rest) ---

/// Swings a hanging limb forward (+Z) by `degrees`; negative swings it back.
pub fn flex(degrees: f32) -> Quat {
    Quat::from_rotation_x(-degrees.to_radians())
}

/// Bends a knee: the shin folds back by `degrees`.
pub fn bend(degrees: f32) -> Quat {
    Quat::from_rotation_x(degrees.to_radians())
}

/// Raises a hanging limb out to its own side by `degrees`.
pub fn abduct(side: Side, degrees: f32) -> Quat {
    Quat::from_rotation_z(side.sign() * degrees.to_radians())
}

/// Turns about the vertical, toward the figure's left for positive `degrees`.
pub fn turn(degrees: f32) -> Quat {
    Quat::from_rotation_y(degrees.to_radians())
}

/// Leans forward by `degrees`.
pub fn lean(degrees: f32) -> Quat {
    Quat::from_rotation_x(degrees.to_radians())
}

/// Points the bat (the grip's +Z) along `direction`, given in the spine's frame.
pub fn aim_bat(direction: Vec3) -> Quat {
    Quat::from_rotation_arc(Vec3::Z, direction.normalize())
}

/// Solves an arm toward a target given in the spine's frame.
pub fn reach_from_spine(pose: &mut Pose, side: Side, spine_target: Vec3, hint: Vec3) {
    let spine = forward_kinematics(Transform::IDENTITY, pose)[Joint::Spine.index()];
    reach_with_arm(pose, side, spine.transform_point(spine_target), hint);
}

// --- Starting poses (contracts/figure-timeline.md; data-model.md `FigureKind`) ---

/// The bottom (left) hand's place along the bat, from the knob.
pub const BAT_BOTTOM_HAND: f32 = 0.04;
/// The top (right) hand's place along the bat.
pub const BAT_TOP_HAND: f32 = 0.14;

/// Elbow bend directions (spine frame, `[left, right]`) through the swing: both elbows down.
pub const SWING_ELBOWS: [Vec3; 2] = [Vec3::new(0.4, -1.0, -0.3), Vec3::new(-0.4, -1.0, -0.3)];
/// Elbow bend directions in the stance and the load, in the figure's axes (x toward the
/// pitcher, y up, z toward the plate), `[left, right]`: the front (left) elbow down in front
/// of the chest, the back (right) elbow cocked straight back toward the backstop and up.
pub const LOAD_ELBOWS: [Vec3; 2] = [Vec3::new(0.0, -1.0, 0.25), Vec3::new(-1.0, 0.8, 0.3)];

/// Puts both hands on the bat, the left by the knob and the right just above it, each elbow
/// bending toward its hint (spine frame, `[left, right]`).
pub fn grip_bat_with(pose: &mut Pose, elbows: [Vec3; 2]) {
    let joints = forward_kinematics(Transform::IDENTITY, pose);
    for (side, along) in [(Side::Left, BAT_BOTTOM_HAND), (Side::Right, BAT_TOP_HAND)] {
        let target = bat_point(&joints, along);
        reach_with_arm(pose, side, target, elbows[side.index()]);
    }
}

/// Puts both hands on the bat with the swing's elbows.
pub fn grip_bat(pose: &mut Pose) {
    grip_bat_with(pose, SWING_ELBOWS);
}

/// Re-plants the feet and puts both hands back on the bat, after a blend or a change to the
/// body, so limbs never slide off their targets.
fn settle_batter(mut pose: Pose) -> Pose {
    plant_feet(&mut pose);
    grip_bat(&mut pose);
    pose
}

/// `settle_batter` for the stance and the load, with the back elbow cocked back.
fn settle_load(mut pose: Pose) -> Pose {
    plant_feet(&mut pose);
    let spine = forward_kinematics(Transform::IDENTITY, &pose)[Joint::Spine.index()].rotation;
    grip_bat_with(&mut pose, LOAD_ELBOWS.map(|hint| spine.inverse() * hint));
    pose
}

/// The batter's stance, both feet down along the pitch line.
const BATTER_STANCE_FEET: [Vec3; 2] = [
    Vec3::new(0.30, ANKLE_HEIGHT, 0.02),
    Vec3::new(-0.30, ANKLE_HEIGHT, -0.02),
];
/// The batter's head turn toward the pitcher, from the way its hips face.
const BATTER_HEAD_TO_PITCHER: f32 = 55.0;

/// One batter key pose for the stance and the load, by body placement and bat.
struct BatterKey {
    root: Vec3,
    feet: [Vec3; 2],
    /// Pelvis turn, the spine's turn on top of it, and the forward lean, in degrees.
    pelvis_turn: f32,
    spine_turn: f32,
    lean: f32,
    /// The knob, from the back (right) shoulder, in the figure's axes (x toward the pitcher,
    /// y up, z toward the plate).
    knob: Vec3,
    /// The bat's direction, in the figure's axes.
    bat: Vec3,
}

impl BatterKey {
    fn pose(&self) -> Pose {
        let mut pose = Pose::REST;
        pose.root = self.root;
        pose.feet = self.feet;
        pose.set(Joint::Pelvis, turn(self.pelvis_turn));
        pose.set(Joint::Spine, turn(self.spine_turn) * lean(self.lean));
        // The head keeps watching the pitcher however the body coils.
        pose.set(
            Joint::Neck,
            turn(BATTER_HEAD_TO_PITCHER - self.pelvis_turn - self.spine_turn) * lean(-8.0),
        );
        let joints = forward_kinematics(Transform::IDENTITY, &pose);
        let spine = joints[Joint::Spine.index()];
        let knob = joints[Joint::ShoulderR.index()].translation + self.knob;
        pose.grip = spine.rotation.inverse() * (knob - spine.translation);
        pose.set(Joint::Grip, aim_bat(spine.rotation.inverse() * self.bat));
        settle_load(pose)
    }
}

/// The batter waiting: knees bent, feet apart along the pitch line, bat up over the back
/// shoulder, head turned to the pitcher.
pub fn batter_stance() -> Pose {
    BatterKey {
        root: Vec3::new(0.0, -0.08, 0.0),
        feet: BATTER_STANCE_FEET,
        pelvis_turn: -10.0,
        spine_turn: -18.0,
        lean: 14.0,
        knob: Vec3::new(-0.06, -0.02, 0.12),
        bat: Vec3::new(0.38, 0.86, -0.36),
    }
    .pose()
}

/// The pitcher's set: feet together, ball and glove at the chest.
pub fn pitcher_set() -> Pose {
    pitcher_pose(0.0)
}

// --- The pitcher's windup (contracts/figure-timeline.md; research R3, R4) ---

/// The throwing hand at the release, figure-local: up and forward of the throwing shoulder,
/// at the release height above the mound. The anchor is placed so this lands exactly on
/// `PITCH_RELEASE_POSITION` (research R4).
pub const RELEASE_HAND: Vec3 = Vec3::new(
    -0.28,
    crate::app::PITCH_RELEASE_POSITION.y - MOUND_TOP_HEIGHT,
    0.95,
);
/// The ball sits this far into the glove's pocket, in the glove forearm's frame.
pub const GLOVE_POCKET: Vec3 = Vec3::new(0.0, -HAND_REACH, 0.04);

/// Where an arm's hand goes in a keyframe; each carries the elbow's bend hint (spine frame).
#[derive(Debug, Clone, Copy)]
enum HandGoal {
    /// In the spine's frame.
    Spine(Vec3, Vec3),
    /// Figure-local.
    Figure(Vec3, Vec3),
}

/// One pitcher keyframe, described by its body placement and hand goals.
struct PitcherKey {
    root: Vec3,
    feet: [Vec3; 2],
    /// Pelvis turn, the spine's turn on top of it, and the forward lean, in degrees.
    pelvis_turn: f32,
    spine_turn: f32,
    lean: f32,
    glove: HandGoal,
    throwing: HandGoal,
}

const GLOVE_ELBOW: Vec3 = Vec3::new(1.0, -1.0, 0.0);
const THROWING_ELBOW: Vec3 = Vec3::new(-1.0, -1.0, 0.0);

impl PitcherKey {
    fn pose(&self) -> Pose {
        let mut pose = Pose::REST;
        pose.root = self.root;
        pose.feet = self.feet;
        pose.set(Joint::Pelvis, turn(self.pelvis_turn));
        pose.set(Joint::Spine, turn(self.spine_turn) * lean(self.lean));
        // The head keeps facing home.
        pose.set(
            Joint::Neck,
            turn(-(self.pelvis_turn + self.spine_turn) * 0.85) * lean(-self.lean * 0.5),
        );
        for (side, goal) in [(Side::Left, self.glove), (Side::Right, self.throwing)] {
            match goal {
                HandGoal::Spine(target, hint) => reach_from_spine(&mut pose, side, target, hint),
                HandGoal::Figure(target, hint) => reach_with_arm(&mut pose, side, target, hint),
            }
        }
        plant_feet(&mut pose);
        pose
    }
}

/// An ankle target `lift` above the ground.
fn foot(x: f32, lift: f32, z: f32) -> Vec3 {
    Vec3::new(x, ANKLE_HEIGHT + lift, z)
}

/// Both hands together at the chest, `height` above the spine joint, ball in the glove.
fn hands_together(height: f32) -> (HandGoal, HandGoal) {
    (
        HandGoal::Spine(Vec3::new(0.03, height, 0.25), GLOVE_ELBOW),
        HandGoal::Spine(Vec3::new(-0.03, height + 0.01, 0.21), THROWING_ELBOW),
    )
}

/// The windup's keyframes (contracts/figure-timeline.md), in figure-local terms: +Z is toward
/// home, the glove side is +X. The pitcher turns its glove side to home, lifts the front leg,
/// strides and cocks the arm, then opens up and whips the hand through the release point.
fn build_pitcher_table() -> KeyframeTable {
    let (set_glove, set_throw) = hands_together(0.30);
    let (rock_glove, rock_throw) = hands_together(0.45);
    let (lift_glove, lift_throw) = hands_together(0.32);
    let (break_glove, break_throw) = hands_together(0.28);
    let set = || PitcherKey {
        root: Vec3::new(0.0, -0.02, 0.0),
        feet: [foot(0.13, 0.0, 0.04), foot(-0.13, 0.0, -0.04)],
        pelvis_turn: 0.0,
        spine_turn: 0.0,
        lean: 0.0,
        glove: set_glove,
        throwing: set_throw,
    };
    let keys = [
        (0, set()),
        (SET_END_STEP, set()),
        (
            55,
            PitcherKey {
                root: Vec3::new(0.0, -0.04, -0.06),
                feet: [foot(0.10, 0.0, -0.10), foot(-0.13, 0.0, -0.04)],
                pelvis_turn: -30.0,
                spine_turn: 0.0,
                lean: -5.0,
                glove: rock_glove,
                throwing: rock_throw,
            },
        ),
        (
            LEG_LIFT_PEAK_STEP,
            PitcherKey {
                root: Vec3::new(0.0, 0.0, -0.02),
                feet: [foot(-0.38, 0.44, 0.10), foot(0.0, 0.0, -0.08)],
                pelvis_turn: -90.0,
                spine_turn: 0.0,
                lean: 0.0,
                glove: lift_glove,
                throwing: lift_throw,
            },
        ),
        (
            HANDS_BREAK_STEP,
            PitcherKey {
                root: Vec3::new(0.0, -0.05, 0.08),
                feet: [foot(0.05, 0.27, 0.45), foot(0.0, 0.0, -0.08)],
                pelvis_turn: -90.0,
                spine_turn: 0.0,
                lean: 0.0,
                glove: break_glove,
                throwing: break_throw,
            },
        ),
        (
            ARM_COCK_STEP,
            PitcherKey {
                root: Vec3::new(0.05, -0.24, 0.40),
                feet: [foot(0.20, 0.0, 0.88), foot(0.0, 0.0, -0.06)],
                pelvis_turn: -45.0,
                spine_turn: -45.0,
                lean: -8.0,
                glove: HandGoal::Spine(Vec3::new(0.80, 0.50, 0.05), Vec3::NEG_Y),
                throwing: HandGoal::Spine(
                    Vec3::new(-0.575, 0.82, -0.05),
                    Vec3::new(-1.0, -0.6, 0.0),
                ),
            },
        ),
        (
            RELEASE_STEP,
            PitcherKey {
                root: Vec3::new(0.0, -0.20, 0.45),
                feet: [foot(0.22, 0.0, 0.85), foot(-0.08, 0.0, 0.12)],
                pelvis_turn: 0.0,
                spine_turn: 10.0,
                lean: 30.0,
                glove: HandGoal::Spine(Vec3::new(0.14, 0.28, 0.22), GLOVE_ELBOW),
                throwing: HandGoal::Figure(RELEASE_HAND, Vec3::new(-1.0, -0.5, -0.3)),
            },
        ),
        (
            RELEASE_STEP + 15,
            PitcherKey {
                root: Vec3::new(0.0, -0.26, 0.60),
                feet: [foot(0.22, 0.0, 0.85), foot(-0.12, 0.22, 0.45)],
                pelvis_turn: 25.0,
                spine_turn: 20.0,
                lean: 45.0,
                glove: HandGoal::Spine(Vec3::new(0.20, 0.25, 0.10), GLOVE_ELBOW),
                throwing: HandGoal::Spine(Vec3::new(0.35, 0.02, 0.32), Vec3::new(-1.0, -0.5, 0.3)),
            },
        ),
        (
            RELEASE_STEP + PITCHER_FOLLOW_THROUGH_STEPS,
            PitcherKey {
                root: Vec3::new(0.0, -0.18, 0.72),
                feet: [foot(0.26, 0.0, 0.82), foot(-0.26, 0.0, 0.70)],
                pelvis_turn: 0.0,
                spine_turn: 0.0,
                lean: 18.0,
                glove: HandGoal::Spine(Vec3::new(0.14, 0.12, 0.33), GLOVE_ELBOW),
                throwing: HandGoal::Spine(Vec3::new(-0.14, 0.12, 0.33), THROWING_ELBOW),
            },
        ),
    ];
    KeyframeTable::new(
        keys.into_iter()
            .map(|(step, key)| (step as f32, key.pose()))
            .collect(),
    )
    .expect("the windup's steps strictly increase")
}

fn pitcher_table() -> &'static KeyframeTable {
    static TABLE: std::sync::OnceLock<KeyframeTable> = std::sync::OnceLock::new();
    TABLE.get_or_init(build_pitcher_table)
}

/// The pitcher's pose `pause_step` steps into the pre-pitch pause: the set, the windup, the
/// release at `RELEASE_STEP`, then the follow-through into the fielding stance, held after.
/// Legs are re-planted after blending so the feet never slide.
pub fn pitcher_pose(pause_step: f32) -> Pose {
    let mut pose = pitcher_table().sample(pause_step);
    plant_feet(&mut pose);
    pose
}

/// Where the ball is drawn before the release: in the glove until the hands break, then in the
/// throwing hand (world, for the pitcher at `anchor`).
pub fn pitcher_ball_position(anchor: Transform, pose: &Pose, pause_step: f32) -> Vec3 {
    let joints = forward_kinematics(anchor, pose);
    if pause_step < HANDS_BREAK_STEP as f32 {
        joints[Joint::ElbowL.index()].transform_point(GLOVE_POCKET)
    } else {
        hand_position(&joints, Side::Right)
    }
}

// --- The batter's load (research R9; data-model.md `BatterState` Stance and Load) ---

/// A perfect load: hands back, front knee lifted, shoulders turned in.
pub fn batter_coil() -> Pose {
    BatterKey {
        root: Vec3::new(-0.06, -0.12, 0.0),
        feet: [
            Vec3::new(0.20, ANKLE_HEIGHT + 0.10, 0.04),
            BATTER_STANCE_FEET[1],
        ],
        pelvis_turn: -25.0,
        spine_turn: -20.0,
        lean: 14.0,
        knob: Vec3::new(-0.08, 0.02, 0.12),
        bat: Vec3::new(0.50, 0.80, -0.32),
    }
    .pose()
}

/// The batter's key poses, built once.
struct BatterKeys {
    stance: Pose,
    coil: Pose,
}

fn batter_keys() -> &'static BatterKeys {
    static KEYS: std::sync::OnceLock<BatterKeys> = std::sync::OnceLock::new();
    KEYS.get_or_init(|| BatterKeys {
        stance: batter_stance(),
        coil: batter_coil(),
    })
}

/// The batter's pose after holding the load control for `held` rule steps with the mode's load
/// `parts`: the same `LoadState::from_held` the gauge reads, so the pose changes stage on the gauge's frame.
/// A tap blends the stance into the coil; perfect and over hold the coil (spec 007 research R9).
pub fn batter_load_pose(held: u64, parts: LoadParts) -> Pose {
    let keys = batter_keys();
    match LoadState::from_held(held, parts) {
        LoadState::None => keys.stance,
        LoadState::Tap { fraction } => {
            settle_load(Pose::lerp(&keys.stance, &keys.coil, smoothstep(fraction)))
        }
        LoadState::Perfect | LoadState::Over => keys.coil,
    }
}

/// What the batter's load control is doing this frame.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum BatterLoad {
    /// No load held.
    #[default]
    Stance,
    /// The load held for `held` rule steps.
    Held { held: u64 },
    /// Let go `since` steps ago after holding it for `held` steps; easing back to the stance.
    Released { held: u64, since: u64 },
}

/// The batter's pose for its load: the stance, the load pose, or the ease back to the stance
/// over `LOAD_RELEASE_EASE_STEPS` after the load is let go.
pub fn batter_pose(load: BatterLoad, parts: LoadParts) -> Pose {
    match load {
        BatterLoad::Stance => batter_keys().stance,
        BatterLoad::Held { held } => batter_load_pose(held, parts),
        BatterLoad::Released { held, since } => {
            let back = since as f32 / LOAD_RELEASE_EASE_STEPS as f32;
            settle_load(Pose::lerp(
                &batter_load_pose(held, parts),
                &batter_keys().stance,
                smoothstep(back),
            ))
        }
    }
}

/// Follows the input layer's load tracking (`LoadControl`, which the gauge reads too) and
/// remembers a let-go load long enough to ease out of it.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct BatterLoadTracker {
    /// Steps the current load has been held, if one is.
    held: Option<u64>,
    /// The step a load was let go and how long it had been held.
    released: Option<(u64, u64)>,
}

impl BatterLoadTracker {
    /// The batter's load at rule step `step`, given the step the held load went down.
    pub fn update(&mut self, started: Option<u64>, step: u64) -> BatterLoad {
        if let Some(started) = started {
            let held = step.saturating_sub(started);
            self.held = Some(held);
            self.released = None;
            return BatterLoad::Held { held };
        }
        if let Some(held) = self.held.take() {
            self.released = Some((step, held));
        }
        match self.released {
            Some((at, held)) if step >= at && step - at < LOAD_RELEASE_EASE_STEPS => {
                BatterLoad::Released {
                    held,
                    since: step - at,
                }
            }
            _ => {
                self.released = None;
                BatterLoad::Stance
            }
        }
    }
}

// --- The batter's swing (research R5, R6; data-model.md `BatterState` Swing) ---

/// Most the batter leans toward the plate for an outer pitch, and away from it for an inner one
/// (spec 008 research R11).
pub const LEAN_OUT_MAX: f32 = 0.45;
pub const LEAN_IN_MAX: f32 = 0.20;
/// Contact below this height, in scene units, makes the batter crouch as well, by up to
/// `LOW_CROUCH_MAX` at the lowest contact (`CONTACT_HEIGHT_MIN`).
pub const LOW_CROUCH_FROM: f32 = 0.9;
pub const LOW_CROUCH_MAX: f32 = 0.3;

/// Share of the contact's depth (along the pitch line) the natural stride follows, within
/// `NATURAL_STRIDE_MIN..=NATURAL_STRIDE_MAX`. None at the ideal contact, which stays square.
pub const STRIDE_FOLLOW: f32 = 0.25;
/// The pelvis drops this much in every swing, before any lean-back drop: knees bent, low.
pub const SWING_ROOT_DROP: f32 = 0.16;
/// Share of the body's turn taken by the pelvis; the spine turns the rest, so the shoulders face
/// the bat.
pub const PELVIS_TURN_SHARE: f32 = 0.4;
/// The spine's forward lean at contact, in degrees.
pub const SWING_LEAN_DEG: f32 = 20.0;
/// The head's downward tilt watching the bat meet the ball, in degrees.
pub const SWING_HEAD_DOWN_DEG: f32 = 15.0;
/// The least distance between the ball's middle and the bat's as a missed chase swings through:
/// both are drawn clearly apart.
pub const MISS_CLEARANCE: f32 = 0.3;
/// How far over the ball a missed chase swings, or under it from this height up.
const CHASE_OFF: f32 = 0.6;
const CHASE_UNDER_FROM: f32 = 1.0;
/// Share of the leg's whole length a stretch for a far outside pitch may use.
const STRETCH_LEG_SHARE: f32 = 0.995;
/// The front foot plants this far ahead of the pelvis on a stride or a lunge, and on a lean
/// back the back foot sets as far behind it.
pub const STRIDE_FOOT_LEAD: f32 = 0.35;
/// Most the pelvis gets ahead of or behind a foot before the foot slides with it.
pub const FOOT_MAX_LAG: f32 = 0.45;

/// The batter at the moment the bat meets the ball (or swings square on a miss).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContactPose {
    pub pose: Pose,
    /// The bat's heading round the batter from square: positive toward the pull side (early
    /// contact), negative late. Within `±MAX_BAT_ANGLE`.
    pub bat_angle: f32,
    /// The bat's tilt above level at contact; negative is down.
    pub bat_tilt: f32,
}

/// The natural stride for a contact `depth` along the pitch line from the batter's anchor.
fn natural_stride(depth: f32) -> f32 {
    (STRIDE_FOLLOW * depth).clamp(NATURAL_STRIDE_MIN, NATURAL_STRIDE_MAX)
}

/// Feet for a pelvis `along` the pitch line from its rest place: each stays in the stance
/// unless the pelvis gets more than `FOOT_MAX_LAG` from it; the front foot plants ahead on a
/// stride and the back foot sets behind on a lean back.
fn swing_feet(along: f32) -> [Vec3; 2] {
    let [front, back] = BATTER_STANCE_FEET;
    let front_x = (along + STRIDE_FOOT_LEAD)
        .max(front.x)
        .min(along + FOOT_MAX_LAG);
    let back_x = (along - STRIDE_FOOT_LEAD)
        .min(back.x)
        .max(along - FOOT_MAX_LAG);
    [
        Vec3::new(front_x, front.y, front.z),
        Vec3::new(back_x, back.y, back.z),
    ]
}

/// A horizontal heading round the batter, figure-local: 0 straight across the plate (+Z),
/// positive toward the pitcher (+X).
fn heading(angle: f32) -> Vec3 {
    Vec3::new(angle.sin(), 0.0, angle.cos())
}

/// The swing's body: turned by `body_turn` (radians) about a pelvis at `root`, the hips taking
/// `pelvis_share` of it, leaning forward `lean_deg`, feet set for the stride.
fn swing_body(root: Vec3, body_turn: f32, pelvis_share: f32, lean_deg: f32) -> Pose {
    let mut pose = Pose::REST;
    pose.root = root;
    pose.feet = swing_feet(root.x);
    pose.set(
        Joint::Pelvis,
        Quat::from_rotation_y(body_turn * pelvis_share),
    );
    pose.set(
        Joint::Spine,
        Quat::from_rotation_y(body_turn * (1.0 - pelvis_share)) * lean(lean_deg),
    );
    pose
}

/// A swing pose at contact: the body turned by `body_turn`, the knob at `knob` from the spine
/// joint and the bat along `bat` (both figure-local), hands on the bat, head down on the ball.
fn swing_pose(root: Vec3, body_turn: f32, knob: Vec3, bat: Vec3) -> Pose {
    let mut pose = swing_body(root, body_turn, PELVIS_TURN_SHARE, SWING_LEAN_DEG);
    pose.set(Joint::Neck, lean(SWING_HEAD_DOWN_DEG));
    let spine = forward_kinematics(Transform::IDENTITY, &pose)[Joint::Spine.index()];
    let to_spine = spine.rotation.inverse();
    pose.grip = to_spine * knob;
    pose.set(Joint::Grip, aim_bat(to_spine * bat));
    settle_batter(pose)
}

/// The spine joint, figure-local, for a pelvis offset by `root` (the pelvis's turn does not
/// move it).
fn spine_joint(root: Vec3) -> Vec3 {
    Vec3::Y * PELVIS_HEIGHT + root + SPINE_OFFSET
}

/// How far the batter leans toward the plate for contact at `point` (world): the pitch's distance
/// outside today's line, so the swing keeps its shape; negative is away, for an inner pitch.
fn swing_lean(point: Vec3) -> f32 {
    // World +X is the batter's side of the plate.
    (PITCH_CONTACT_POSITION.x - point.x).clamp(-LEAN_IN_MAX, LEAN_OUT_MAX)
}

/// How far the batter crouches for contact at height `y`: nothing from `LOW_CROUCH_FROM` up.
fn low_crouch(y: f32) -> f32 {
    let share = (LOW_CROUCH_FROM - y) / (LOW_CROUCH_FROM - CONTACT_HEIGHT_MIN);
    LOW_CROUCH_MAX * share.clamp(0.0, 1.0)
}

/// The farthest from the spine's line, across the ground, that the end of the bat meets a ball at
/// height `y` (world): the bat's length, less what it spends going up or down from the knob, which
/// comes down with the crouch for that height (spec 009 research R2).
pub fn sweep_reach(y: f32) -> f32 {
    let square = Vec3::NEG_Y * (SWING_ROOT_DROP + low_crouch(y));
    let knob = BATTER_ANCHOR.y + spine_joint(square).y + BAT_GRIP_UP;
    let off_level = y - knob;
    BAT_GRIP_OUT
        + (BAT_LENGTH * BAT_LENGTH - off_level * off_level)
            .max(0.0)
            .sqrt()
}

/// The farthest from square the bat turns, either way, and still meets a ball at height `y` (world)
/// that is `off_line` from the spine's line.
fn most_turn(off_line: f32, y: f32) -> f32 {
    (off_line / sweep_reach(y))
        .min(1.0)
        .acos()
        .min(MAX_BAT_ANGLE)
}

/// How much lower the pelvis has to come for both legs to reach their feet from `root`, the hips
/// turned by `turn`: nothing unless the batter stretches for a pitch well outside the zone.
fn stretch_drop(root: Vec3, turn: f32) -> f32 {
    let feet = swing_feet(root.x);
    let hips = Quat::from_rotation_y(turn);
    let leg = (THIGH_LENGTH + SHIN_LENGTH) * STRETCH_LEG_SHARE;
    Side::BOTH
        .map(|side| {
            let foot = feet[side.index()];
            let hip = Vec3::Y * PELVIS_HEIGHT + root + hips * side.hip().rest_offset();
            let across = (hip - foot).with_y(0.0).length();
            let reach = (leg * leg - across * across).max(0.0).sqrt();
            hip.y - foot.y - reach
        })
        .into_iter()
        .fold(0.0, f32::max)
}

/// How far ahead of the batter's anchor, along the pitch line, the bat can meet a ball at `point`
/// (world) with the batter in the box: as far round as the bat reaches at the ball's height
/// (`most_turn`) from the longest natural stride, the batter leaning to the pitch. A ball met
/// earlier than this comes on along its pitch to this point and meets the bat there.
pub fn batter_reach_ahead(point: Vec3) -> f32 {
    let off_line =
        BATTER_SPINE_OFF_PITCH_LINE + (PITCH_CONTACT_POSITION.x - point.x) - swing_lean(point);
    NATURAL_STRIDE_MAX + off_line * most_turn(off_line, point.y).tan()
}

/// The batter's pose with the bat on `point` (world), where the bat meets the ball (research
/// R5). The bat sweeps a near-horizontal arc about the spine, which stands
/// `BATTER_SPINE_OFF_PITCH_LINE` off the pitch line: at heading θ it crosses the line
/// `BATTER_SPINE_OFF_PITCH_LINE * tan θ` along it, and the contact slides toward the bat's end.
/// Within `most_turn` that is the whole reach, with only a natural stride for the look. The batter
/// never lunges out of the box: a point further out front is met at `batter_reach_ahead`. Past
/// the arc behind, the heading caps and the body leans back by the remainder: a late swing at a
/// pitch farther off turns less and leans back more.
///
/// The batter also leans to an inner or outer pitch and crouches for a low one (spec 008 research
/// R11). Both belong to the contact, so nothing before the swing shows where the pitch is going.
pub fn batter_contact_pose(point: Vec3) -> ContactPose {
    let anchor = FigureKind::Batter.anchor();
    let mut target = anchor.rotation.inverse() * (point - anchor.translation);
    target.x = target.x.min(batter_reach_ahead(point));
    let lean = swing_lean(point);
    let off_line = (target.z - lean).max(BAT_GRIP_OUT);
    let stride = natural_stride(target.x);
    let mut bat_angle = ((target.x - stride) / off_line).atan();
    let mut along = stride;
    let most_turn = most_turn(off_line, point.y);
    if bat_angle.abs() > most_turn {
        bat_angle = most_turn.copysign(bat_angle);
        along = target.x - off_line * bat_angle.tan();
    }
    let lunge = (along - stride).abs();
    let drop = SWING_ROOT_DROP + LUNGE_DROP_PER_UNIT * lunge + low_crouch(point.y);
    let mut root = Vec3::new(along, -drop, lean);
    root.y -= stretch_drop(root, bat_angle * PELVIS_TURN_SHARE);
    let knob = heading(bat_angle) * BAT_GRIP_OUT + Vec3::Y * BAT_GRIP_UP;
    let bat = target - spine_joint(root) - knob;
    ContactPose {
        pose: swing_pose(root, bat_angle, knob, bat),
        bat_angle,
        bat_tilt: (bat.y / bat.length()).asin(),
    }
}

/// A miss: the square swing at an ideal contact, which crosses the pitch line well in front of
/// or behind a ball at least 15 steps off the ideal (research R6, FR-011).
pub fn batter_miss_pose() -> ContactPose {
    batter_contact_pose(PITCH_CONTACT_POSITION)
}

/// A missed chase can be timed well, with the ball (world, at the press) right by the bat. The swing
/// then goes over a low ball or under a high one, and leans back from an inside one, by enough to
/// see (spec 008 research R11).
pub fn batter_chase_pose(ball: Vec3) -> ContactPose {
    let middle = PITCH_CONTACT_POSITION;
    let height = if ball.y > CHASE_UNDER_FROM {
        middle.y.min(ball.y - CHASE_OFF)
    } else {
        middle.y.max(ball.y + CHASE_OFF)
    };
    let back = ball.x.clamp(middle.x, middle.x + LEAN_IN_MAX);
    batter_contact_pose(Vec3::new(back, height, middle.z))
}

/// One follow-through key after contact: the body's turn (radians) and forward lean (degrees),
/// and the knob and the bat's direction in the spine's frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwingKey {
    /// Share of the follow-through (after easing out) at which the key is reached.
    pub at: f32,
    pub body_turn: f32,
    pub lean: f32,
    pub knob: Vec3,
    pub bat: Vec3,
}

/// The follow-through after contact: the arms extend toward the pitcher, the bat comes up over
/// the front shoulder, and the finish wraps it behind the head with the hands high by the front
/// shoulder and the chest square to the pitcher.
pub const FOLLOW_THROUGH_KEYS: [SwingKey; 4] = [
    // Extension: arms long toward the pitcher, the bat level out front.
    SwingKey {
        at: 0.40,
        body_turn: 75.0 * PI / 180.0,
        lean: 16.0,
        knob: Vec3::new(0.05, 0.22, 0.28),
        bat: Vec3::new(0.45, 0.05, 0.89),
    },
    // Rolling over: the bat comes up past the front shoulder.
    SwingKey {
        at: 0.72,
        body_turn: 92.0 * PI / 180.0,
        lean: 12.0,
        knob: Vec3::new(0.20, 0.48, 0.24),
        bat: Vec3::new(0.40, 0.90, -0.17),
    },
    // Over the shoulder: the hands near their height, the bat pointing up and back.
    SwingKey {
        at: 0.87,
        body_turn: 97.0 * PI / 180.0,
        lean: 13.0,
        knob: Vec3::new(0.28, 0.60, 0.28),
        bat: Vec3::new(0.25, 0.62, -0.74),
    },
    // The finish: hands high by the front shoulder, the bat wrapped behind the head.
    SwingKey {
        at: 1.0,
        body_turn: 100.0 * PI / 180.0,
        lean: 14.0,
        knob: Vec3::new(0.22, 0.58, 0.12),
        bat: Vec3::new(-0.55, -0.30, -0.78),
    },
];

/// Share of the body's turn the hips take at the finish: they open fully to the pitcher.
pub const FINISH_PELVIS_TURN_SHARE: f32 = 0.85;
/// At the finish the back foot pivots: it slides this far toward the front foot and its heel
/// comes up this much.
pub const FINISH_BACK_FOOT_SLIDE: f32 = 0.18;
pub const FINISH_BACK_HEEL_LIFT: f32 = 0.07;

/// The pose for a follow-through key, the head turned to watch the ball go out toward the field.
/// The hips open and the back foot pivots as the key goes on (`key.at`).
fn follow_through_pose(root: Vec3, key: &SwingKey) -> Pose {
    let share = PELVIS_TURN_SHARE + (FINISH_PELVIS_TURN_SHARE - PELVIS_TURN_SHARE) * key.at;
    let mut pose = swing_body(root, key.body_turn, share, key.lean);
    let back = &mut pose.feet[Side::Right.index()];
    back.x += FINISH_BACK_FOOT_SLIDE * key.at;
    back.y += FINISH_BACK_HEEL_LIFT * key.at;
    let watch = (FRAC_PI_2 - key.body_turn).clamp(-FRAC_PI_2, FRAC_PI_2);
    pose.set(Joint::Neck, Quat::from_rotation_y(watch) * lean(-5.0));
    pose.grip = key.knob;
    pose.set(Joint::Grip, aim_bat(key.bat));
    settle_batter(pose)
}

/// The contact pose as a follow-through key.
fn contact_key(contact: &ContactPose) -> SwingKey {
    SwingKey {
        at: 0.0,
        body_turn: contact.bat_angle,
        lean: SWING_LEAN_DEG,
        knob: contact.pose.grip,
        bat: contact.pose.rotation(Joint::Grip) * Vec3::Z,
    }
}

/// The follow-through `since` rule steps after the bat meets the ball: from the contact pose
/// through `FOLLOW_THROUGH_KEYS` over `BATTER_FOLLOW_THROUGH_STEPS`, easing out, then holding the
/// finish. The feet stay planted.
pub fn batter_follow_through(contact: &ContactPose, since: f32) -> Pose {
    let t = (since / BATTER_FOLLOW_THROUGH_STEPS as f32).clamp(0.0, 1.0);
    if t <= 0.0 {
        return contact.pose;
    }
    let u = 1.0 - (1.0 - t) * (1.0 - t);
    let mut from = contact_key(contact);
    let mut key = FOLLOW_THROUGH_KEYS[FOLLOW_THROUGH_KEYS.len() - 1];
    for next in FOLLOW_THROUGH_KEYS {
        if u <= next.at {
            let share = ((u - from.at) / (next.at - from.at)).clamp(0.0, 1.0);
            let bat = Quat::from_rotation_arc(from.bat.normalize(), next.bat.normalize())
                .slerp(Quat::IDENTITY, 1.0 - share)
                * from.bat.normalize();
            key = SwingKey {
                at: u,
                body_turn: from.body_turn + (next.body_turn - from.body_turn) * share,
                lean: from.lean + (next.lean - from.lean) * share,
                knob: from.knob.lerp(next.knob, share),
                bat,
            };
            break;
        }
        from = next;
    }
    // The batter comes back upright from a lean as the swing finishes; kept to the end, a lean away
    // from an inner pitch would pull the front foot off its spot.
    let root = contact.pose.root;
    follow_through_pose(root.with_z(root.z * (1.0 - u)), &key)
}

// --- The swing streak (research R6) ---

/// Segments along the streak's arc.
pub const STREAK_SEGMENTS: usize = 16;

/// The swing streak's ribbon, figure-local: pairs of (barrel start, bat end) as the contact
/// pose's bat swings about the spine's vertical axis from `STREAK_START_ANGLE` round to the
/// contact heading, where it lies on the bat.
pub fn swing_streak(contact: &ContactPose) -> Vec<[Vec3; 2]> {
    let joints = forward_kinematics(Transform::IDENTITY, &contact.pose);
    let spine = joints[Joint::Spine.index()].translation;
    let inner = bat_point(&joints, BAT_LENGTH * BAT_HANDLE_SHARE) - spine;
    let outer = bat_point(&joints, BAT_LENGTH) - spine;
    (0..=STREAK_SEGMENTS)
        .map(|segment| {
            let t = segment as f32 / STREAK_SEGMENTS as f32;
            let angle = STREAK_START_ANGLE + (contact.bat_angle - STREAK_START_ANGLE) * t;
            let round = Quat::from_rotation_y(angle - contact.bat_angle);
            [spine + round * inner, spine + round * outer]
        })
        .collect()
}

/// The streak's opacity `since` steps after the swing: `STREAK_COLOR`'s, fading to none over
/// `SWING_STREAK_STEPS`.
pub fn streak_alpha(since: u64) -> f32 {
    let left = 1.0 - since as f32 / SWING_STREAK_STEPS as f32;
    STREAK_COLOR.alpha() * left.max(0.0)
}

/// A triangle strip through pairs of edge points, such as the streak's; its normals point up, so
/// it is for unlit materials.
pub(crate) fn strip_mesh(streak: &[[Vec3; 2]]) -> Mesh {
    let positions: Vec<[f32; 3]> = streak
        .iter()
        .flat_map(|pair| pair.map(|point| point.to_array()))
        .collect();
    let normals = vec![[0.0, 1.0, 0.0]; positions.len()];
    let mut indices = Vec::new();
    for segment in 0..streak.len().saturating_sub(1) as u32 {
        let (a, b, c, d) = (
            2 * segment,
            2 * segment + 1,
            2 * segment + 2,
            2 * segment + 3,
        );
        indices.extend([a, b, c, b, d, c]);
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_indices(Indices::U32(indices))
}

/// The translucent ribbon drawn along the swing's path for a few steps after the press.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
pub struct SwingStreak;

// --- Figures (data-model.md `FigureKind`) ---

/// Height of the mound's top, where the pitcher stands (stadium.rs builds the mound).
pub const MOUND_TOP_HEIGHT: f32 = crate::presentation::stadium::MOUND_TOP_HEIGHT;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FigureKind {
    Pitcher,
    Batter,
    Catcher,
}

impl FigureKind {
    pub const COUNT: usize = 3;
    pub const ALL: [FigureKind; FigureKind::COUNT] =
        [FigureKind::Pitcher, FigureKind::Batter, FigureKind::Catcher];

    pub fn index(self) -> usize {
        self as usize
    }

    /// The hand wearing a glove, if any.
    pub fn glove_side(self) -> Option<Side> {
        match self {
            FigureKind::Pitcher | FigureKind::Catcher => Some(Side::Left),
            FigureKind::Batter => None,
        }
    }

    pub fn holds_bat(self) -> bool {
        self == FigureKind::Batter
    }

    /// Where the figure stands and which way it faces.
    pub fn anchor(self) -> Transform {
        match self {
            FigureKind::Pitcher => pitcher_anchor(),
            // Facing the plate (-X): its left side, and front shoulder, is toward the pitcher.
            FigureKind::Batter => {
                Transform::from_translation(BATTER_ANCHOR).with_rotation(turn(-90.0))
            }
            // Facing the pitcher (+Z): its left side, and glove, is toward the batter's box.
            FigureKind::Catcher => Transform::from_translation(CATCHER_ANCHOR),
        }
    }

    /// The pose at each pre-pitch pause's start, a restart, and a new round (FR-012).
    pub fn starting_pose(self) -> Pose {
        match self {
            FigureKind::Pitcher => pitcher_set(),
            FigureKind::Batter => batter_stance(),
            FigureKind::Catcher => catcher_crouch(),
        }
    }
}

// --- The catcher's poses (research R8, R11; contracts/figure-timeline.md `Catcher`) ---

/// Where an unhit pitch is caught (world): the pitch past the plate at the catcher's glove depth,
/// or the middle pitch there while the glove waits for one.
pub fn catch_point(passed: Option<&Pitch>) -> Vec3 {
    passed.map_or_else(
        || crate::app::new_pitch(0).glove_point(),
        Pitch::glove_point,
    )
}

/// Where the catcher holds its glove's pocket (world) `since_release` rule steps after `passed`
/// was released: from the middle as the ball crosses the plate, along with the ball, to its catch
/// point (spec 008 contracts/pitch-view.md `Figures`).
pub fn glove_target(passed: &Pitch, since_release: u64) -> Vec3 {
    let plate = PITCH_CONTACT_POSITION.z;
    let past_plate = plate - passed.position_at(since_release).z;
    let share = past_plate / (plate - crate::app::CATCHER_GLOVE_DEPTH);
    catch_point(None).lerp(catch_point(Some(passed)), share.clamp(0.0, 1.0))
}

/// The catcher's mitt pocket, where a caught ball sits (world, for joints posed at an anchor).
pub fn mitt_pocket(joints: &[Transform; Joint::COUNT]) -> Vec3 {
    joints[Side::Left.elbow().index()].transform_point(CATCHER_MITT_POCKET)
}

/// Solves the catcher's glove arm so the mitt's pocket lands on `pocket` (figure-local). The
/// pocket is past the hand along the forearm, so the hand's target is corrected a few times.
fn reach_with_mitt(pose: &mut Pose, pocket: Vec3, hint: Vec3) {
    let mut hand = pocket;
    for _ in 0..8 {
        reach_with_arm(pose, Side::Left, hand, hint);
        let reached = mitt_pocket(&forward_kinematics(Transform::IDENTITY, pose));
        hand += pocket - reached;
    }
    reach_with_arm(pose, Side::Left, hand, hint);
}

/// The waiting crouch: the glove's pocket on the middle pitch's catch point.
pub fn catcher_crouch() -> Pose {
    static CROUCH: std::sync::OnceLock<Pose> = std::sync::OnceLock::new();
    *CROUCH.get_or_init(|| catcher_crouch_reaching(catch_point(None)))
}

/// The crouch: low behind the plate, glove up with its pocket on `pocket` (world). The body shifts
/// toward a catch that is further than the arm reaches.
pub fn catcher_crouch_reaching(pocket: Vec3) -> Pose {
    let mut pose = Pose::REST;
    pose.root = Vec3::new(0.0, -CATCHER_CROUCH_DROP, 0.0);
    pose.feet = CATCHER_CROUCH_FEET;
    pose.set(Joint::Spine, lean(CATCHER_CROUCH_LEAN_DEG));
    pose.set(Joint::Neck, lean(-CATCHER_CROUCH_LEAN_DEG));
    plant_feet(&mut pose);
    let anchor = FigureKind::Catcher.anchor();
    let catch = anchor.rotation.inverse() * (pocket - anchor.translation);
    reach_with_mitt(&mut pose, catch, CATCHER_MITT_ELBOW);
    for _ in 0..CATCHER_SHIFT_PASSES {
        let short = catch - mitt_pocket(&forward_kinematics(Transform::IDENTITY, &pose));
        let excess = short.length() - CATCHER_MITT_TOLERANCE;
        if excess <= 0.0 {
            break;
        }
        pose.root += short.normalize() * excess;
        plant_feet(&mut pose);
        reach_with_mitt(&mut pose, catch, CATCHER_MITT_ELBOW);
    }
    // For a pitch in the dirt the hips stop at `CATCHER_HIPS_MIN` and the chest goes down instead.
    let sunk = CATCHER_HIPS_MIN - (PELVIS_HEIGHT + pose.root.y);
    if sunk > 0.0 {
        pose.root.y += sunk;
        let bow = CATCHER_CROUCH_LEAN_DEG + CATCHER_BOW_DEG_PER_UNIT * sunk;
        pose.set(Joint::Spine, lean(bow));
        pose.set(Joint::Neck, lean(-bow));
        for _ in 0..CATCHER_BOW_PASSES {
            plant_feet(&mut pose);
            reach_with_mitt(&mut pose, catch, CATCHER_MITT_ELBOW);
            let short = catch - mitt_pocket(&forward_kinematics(Transform::IDENTITY, &pose));
            if short.length() <= CATCHER_MITT_TOLERANCE {
                break;
            }
            pose.root += short.with_y(0.0);
        }
    }
    reach_with_arm(
        &mut pose,
        Side::Right,
        CATCHER_BARE_HAND_CROUCH,
        THROWING_ELBOW,
    );
    pose
}

/// Risen to watch a hit: standing, glove at the chest.
pub fn catcher_risen() -> Pose {
    let mut pose = Pose::REST;
    pose.root = Vec3::new(0.0, -CATCHER_RISE_DROP, 0.0);
    pose.feet = CATCHER_RISE_FEET;
    plant_feet(&mut pose);
    let spine = forward_kinematics(Transform::IDENTITY, &pose)[Joint::Spine.index()];
    reach_with_mitt(
        &mut pose,
        spine.transform_point(CATCHER_RISE_MITT),
        CATCHER_MITT_ELBOW,
    );
    reach_with_arm(
        &mut pose,
        Side::Right,
        CATCHER_BARE_HAND_RISE,
        THROWING_ELBOW,
    );
    pose
}

/// The catcher `rise` of the way (0 to 1, eased) from the crouch to risen, feet planted.
pub fn catcher_pose(rise: f32) -> Pose {
    if rise <= 0.0 {
        return catcher_crouch();
    }
    let mut pose = Pose::lerp(&catcher_crouch(), &catcher_risen(), smoothstep(rise));
    plant_feet(&mut pose);
    pose
}

// --- Reactions and idle motion (research R11; contracts/figure-timeline.md) ---

/// The signed turn (radians, about the vertical; positive toward the figure's left) from
/// `facing` to `toward`, using only their horizontal parts, capped at `max`.
pub fn reaction_turn(facing: Vec3, toward: Vec3, max: f32) -> f32 {
    let (facing, toward) = (facing.xz(), toward.xz());
    if facing.length_squared() < 1e-10 || toward.length_squared() < 1e-10 {
        return 0.0;
    }
    // About +Y, Z turns toward X: the cross product's Y part is z1 x2 - x1 z2.
    let cross = facing.y * toward.x - facing.x * toward.y;
    cross.atan2(facing.dot(toward)).clamp(-max, max)
}

/// `anchor` turned toward the point `target` (world) by `share` of a turn capped at `max`,
/// pivoting about the figure's pelvis so it turns in place.
pub fn turned_toward(
    anchor: Transform,
    pose: &Pose,
    target: Vec3,
    max: f32,
    share: f32,
) -> Transform {
    let pelvis = forward_kinematics(anchor, pose)[Joint::Pelvis.index()].translation;
    let angle = reaction_turn(anchor.rotation * Vec3::Z, target - pelvis, max) * share;
    let mut turned = anchor;
    turned.rotate_around(pelvis, Quat::from_rotation_y(angle));
    turned
}

/// Turns a joint by `angle` about the vertical, keeping its parent where it is.
fn yaw_joint(pose: &mut Pose, joint: Joint, angle: f32) {
    let parent = joint.parent().map_or(Quat::IDENTITY, |parent| {
        forward_kinematics(Transform::IDENTITY, pose)[parent.index()].rotation
    });
    let local = parent.inverse() * Quat::from_rotation_y(angle) * parent * pose.rotation(joint);
    pose.set(joint, local.normalize());
}

/// The batter's head and shoulders turned `share` of the way to watch the ball come down at
/// `target` (world), at most `MAX_WATCH_TURN`. Arms, hands, and bat are on the spine, so they
/// turn with the shoulders and stay on the bat.
pub fn watch_ball(pose: &mut Pose, anchor: Transform, target: Vec3, share: f32) {
    let joints = forward_kinematics(anchor, pose);
    let head = joints[Joint::Neck.index()];
    let angle = reaction_turn(
        head.rotation * Vec3::Z,
        target - head.translation,
        MAX_WATCH_TURN,
    ) * share;
    yaw_joint(pose, Joint::Spine, angle * WATCH_SPINE_SHARE);
    yaw_joint(pose, Joint::Neck, angle * (1.0 - WATCH_SPINE_SHARE));
}

/// The idle breathing bob's height `idle_steps` rule steps after a figure settles; it starts
/// from zero so it never jumps.
pub fn idle_bob(idle_steps: f32) -> f32 {
    let seconds = idle_steps / crate::app::FIXED_UPDATE_HZ as f32;
    IDLE_BOB_AMPLITUDE * (std::f32::consts::TAU * IDLE_BOB_HZ * seconds).sin()
}

/// `pose` raised by `bob` with the feet re-planted. Hands on the spine (the bat, the glove)
/// rise with it.
fn bobbed(mut pose: Pose, bob: f32) -> Pose {
    if bob == 0.0 {
        return pose;
    }
    pose.root.y += bob;
    plant_feet(&mut pose);
    pose
}

/// On the mound, facing home (-Z), placed so the throwing hand at the release keyframe is
/// exactly at `PITCH_RELEASE_POSITION` (research R4).
pub fn pitcher_anchor() -> Transform {
    static ANCHOR: std::sync::OnceLock<Transform> = std::sync::OnceLock::new();
    *ANCHOR.get_or_init(|| {
        let facing = turn(180.0);
        let release = pitcher_table().sample(RELEASE_STEP as f32);
        let hand = hand_position(
            &forward_kinematics(Transform::IDENTITY, &release),
            Side::Right,
        );
        Transform::from_translation(crate::app::PITCH_RELEASE_POSITION - facing * hand)
            .with_rotation(facing)
    })
}

/// Points that bound a posed figure: every joint, the hands, the ankles, the head's top, and
/// the bat's ends for the batter.
pub fn figure_points(kind: FigureKind, anchor: Transform, pose: &Pose) -> Vec<Vec3> {
    let joints = forward_kinematics(anchor, pose);
    let mut points: Vec<Vec3> = joints.iter().map(|joint| joint.translation).collect();
    for side in Side::BOTH {
        points.push(hand_position(&joints, side));
        points.push(ankle_position(&joints, side));
    }
    points.push(joints[Joint::Neck.index()].transform_point(HEAD_CENTER + Vec3::Y * HEAD_SIZE));
    if kind.holds_bat() {
        points.push(bat_point(&joints, BAT_LENGTH));
    }
    if kind == FigureKind::Catcher {
        points.push(mitt_pocket(&joints));
    }
    points
}

/// The boxes the bat is measured by, as (size, center) from the `Grip` joint: the knob, the handle
/// and the barrel. The drawn bat is round and inside them (spec 012 research R1), which its own test
/// checks; the batter's outline is measured by the parts themselves (`drawn`).
#[cfg(test)]
fn bat_boxes() -> [(Vec3, Vec3); 3] {
    use crate::presentation::bat::{KNOB_DEPTH, KNOB_RADIUS};
    let handle = BAT_LENGTH * BAT_HANDLE_SHARE;
    let along = |thickness: f32, from: f32, to: f32| {
        let size = Vec3::new(thickness, thickness, to - from);
        (size, Vec3::Z * (from + to) * 0.5)
    };
    [
        along(KNOB_RADIUS * 2.0, -KNOB_DEPTH, 0.0),
        along(BAT_HANDLE_THICKNESS, 0.0, handle),
        along(BAT_BARREL_THICKNESS, handle, BAT_LENGTH),
    ]
}

/// A transform reflected across the pitch line, x = 0: the translation mirrored, and the rotation
/// turned the other way, so it stays a proper rotation (spec 011 data-model.md `Figure poses`).
pub fn reflected(transform: Transform) -> Transform {
    let rotation = transform.rotation;
    Transform {
        translation: mirror_point(transform.translation),
        rotation: Quat::from_xyzw(rotation.x, -rotation.y, -rotation.z, rotation.w),
        scale: transform.scale,
    }
}

/// A figure's anchor and pose for the current frame, in right-handed terms, and the hand it is
/// drawn with: a left-handed figure is their reflection.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FigurePose {
    pub anchor: Transform,
    pub pose: Pose,
    pub hand: Hand,
}

impl FigurePose {
    fn reflected_for_hand(&self, transform: Transform) -> Transform {
        match self.hand {
            Hand::Right => transform,
            Hand::Left => reflected(transform),
        }
    }

    /// Where the figure stands and which way it faces, as drawn.
    pub fn drawn_anchor(&self) -> Transform {
        self.reflected_for_hand(self.anchor)
    }

    /// `joint`'s transform in its parent's frame, as drawn.
    pub fn drawn_local(&self, joint: Joint) -> Transform {
        let local = Transform::from_translation(local_translation(joint, &self.pose))
            .with_rotation(self.pose.rotation(joint));
        self.reflected_for_hand(local)
    }

    /// Every joint in the world, as drawn: a reflected chain is the reflection of the chain.
    pub fn joints(&self) -> [Transform; Joint::COUNT] {
        forward_kinematics(self.anchor, &self.pose).map(|joint| self.reflected_for_hand(joint))
    }
}

/// The batter's current swing (data-model.md `BatterState` Swing and Finish).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BatterSwing {
    /// The resolved swing the app published.
    pub cue: ContactCue,
    /// The pose at the press: solved to the contact point, or square for a miss.
    pub contact: ContactPose,
    /// Rule steps since the press.
    pub since_press: u64,
    /// Rule steps since the bat met the ball; the contact pose holds until then.
    pub since: u64,
    /// The batter's hand; `contact` is in right-handed terms.
    pub hand: Hand,
}

impl BatterSwing {
    /// A right-handed batter's swing for a published cue at rule step `step`.
    pub fn new(cue: ContactCue, step: u64) -> Self {
        Self::for_hand(cue, step, Hand::Right)
    }

    /// `hand`'s swing for a published cue at rule step `step`: the ball it meets is taken into
    /// right-handed terms, where the swing is posed.
    pub fn for_hand(cue: ContactCue, step: u64, hand: Hand) -> Self {
        let point = hand.point(cue.point);
        let contact = match cue.kind {
            ContactKind::Contact => batter_contact_pose(point),
            ContactKind::Miss => batter_miss_pose(),
            ContactKind::MissedChase => batter_chase_pose(point),
        };
        Self {
            cue,
            contact,
            since_press: step.saturating_sub(cue.step),
            since: step.saturating_sub(cue.meet_step),
            hand,
        }
    }

    /// The contact pose at the press, then the follow-through and the finish.
    pub fn pose(&self) -> Pose {
        batter_follow_through(&self.contact, self.since as f32)
    }
}

/// Every figure's anchor and pose for the current frame, read by the drawing systems.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct FigurePoses {
    pub figures: [FigurePose; FigureKind::COUNT],
    /// Where the ball is drawn while the pitcher holds it (glove, then throwing hand).
    pub pitcher_ball: Vec3,
    /// The catcher's glove pocket, where a caught ball is drawn.
    pub catcher_ball: Vec3,
    /// The batter's swing, from the press until the next pre-pitch pause.
    pub swing: Option<BatterSwing>,
}

impl Default for FigurePoses {
    fn default() -> Self {
        let figures = FigureKind::ALL.map(|kind| FigurePose {
            anchor: kind.anchor(),
            pose: kind.starting_pose(),
            hand: Hand::Right,
        });
        let pitcher = figures[FigureKind::Pitcher.index()];
        let catcher = figures[FigureKind::Catcher.index()];
        Self {
            figures,
            pitcher_ball: pitcher_ball_position(pitcher.anchor, &pitcher.pose, 0.0),
            catcher_ball: mitt_pocket(&forward_kinematics(catcher.anchor, &catcher.pose)),
            swing: None,
        }
    }
}

/// What the figures follow this frame besides the app's cues.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct FigureInputs {
    /// The rule clock's step.
    pub step: u64,
    /// The batter's load control.
    pub load: BatterLoad,
    /// The round's mode, whose load parts the batter follows.
    pub difficulty: Difficulty,
    /// Where the current pitch's hit comes down (world), if the bat met it.
    pub hit_landing: Option<Vec3>,
    /// Reduced motion is in effect: no idle bob and no reactions (FR-014).
    pub reduced_motion: bool,
    /// The round's batter and pitcher (spec 011).
    pub match_up: MatchUp,
}

/// Every figure's pose for this frame: a pure function of the cues, the inputs, and the swing
/// already shown in `previous`, so it freezes with the rule clock and can be tested without
/// rendering. The windup, the load pose, the swing, and the catch play whatever the motion
/// setting; the idle bob and the reactions to a hit only without reduced motion (research R11).
pub fn pose_figures(
    previous: &FigurePoses,
    cues: &FigureCues,
    inputs: &FigureInputs,
) -> FigurePoses {
    let mut next = previous.clone();
    let step = inputs.step;
    let pause = cues
        .pause_started_step
        .map_or(0.0, |started| step.saturating_sub(started) as f32);
    let lively = !inputs.reduced_motion;

    // An accepted swing shows from the first frame drawn after the press: the rules resolve it
    // earlier in the same frame and publish the cue (FR-009). It holds until the cue clears at
    // the next pre-pitch pause.
    let batter_hand = inputs.match_up.batter;
    next.swing = cues.contact.map(|cue| match previous.swing {
        Some(swing) if swing.cue == cue && swing.hand == batter_hand => BatterSwing {
            since_press: step.saturating_sub(cue.step),
            since: step.saturating_sub(cue.meet_step),
            ..swing
        },
        _ => BatterSwing::for_hand(cue, step, batter_hand),
    });
    // Reactions start when the bat meets a hit ball: where it comes down, and steps since.
    let reaction = inputs
        .hit_landing
        .zip(next.swing)
        .filter(|_| lively)
        .map(|(landing, swing)| (landing, swing.since as f32));
    let react_share = |delay: f32| {
        reaction.map_or(0.0, |(_, since)| {
            smoothstep((since - delay) / REACTION_TURN_STEPS as f32)
        })
    };

    // The pitcher: the windup and release, then the fielding stance; turns to follow a hit.
    // Posed in right-handed terms, so the hit it follows is taken into them, and the ball it
    // holds is reflected out of them with it (spec 011 contracts/mirror-figures.md `Posing`).
    let pitcher_hand = inputs.match_up.pitcher;
    let settled = (RELEASE_STEP + PITCHER_FOLLOW_THROUGH_STEPS) as f32;
    let mut pose = pitcher_pose(pause);
    if lively && pause >= settled {
        pose = bobbed(pose, idle_bob(pause - settled));
    }
    let mut anchor = pitcher_anchor();
    if let Some((landing, _)) = reaction {
        let landing = pitcher_hand.point(landing);
        anchor = turned_toward(anchor, &pose, landing, MAX_REACTION_TURN, react_share(0.0));
    }
    next.pitcher_ball = pitcher_hand.point(pitcher_ball_position(anchor, &pose, pause));
    next.figures[FigureKind::Pitcher.index()] = FigurePose {
        anchor,
        pose,
        hand: pitcher_hand,
    };

    let load_parts = inputs.difficulty.load_parts();
    // The batter: the stance and the load, or the swing; watches a hit after the follow-through.
    // Posed in right-handed terms, so the hit it watches is taken into them.
    let anchor = FigureKind::Batter.anchor();
    let pose = match next.swing {
        Some(swing) => {
            let mut pose = swing.pose();
            let finish = BATTER_FOLLOW_THROUGH_STEPS as f32;
            let finished = swing.since as f32 - finish;
            if lively && finished >= 0.0 {
                pose = bobbed(pose, idle_bob(finished));
                if let Some((landing, _)) = reaction {
                    let landing = batter_hand.point(landing);
                    watch_ball(&mut pose, anchor, landing, react_share(finish));
                }
            }
            pose
        }
        None if lively && inputs.load == BatterLoad::Stance => {
            bobbed(batter_pose(inputs.load, load_parts), idle_bob(pause))
        }
        None => batter_pose(inputs.load, load_parts),
    };
    next.figures[FigureKind::Batter.index()] = FigurePose {
        anchor,
        pose,
        hand: batter_hand,
    };

    // The catcher: crouched with the glove in the middle until the ball is past the plate, then
    // moving it to the catch; rises and turns to watch a hit.
    let rise = react_share(0.0);
    let mut pose = match cues.passed.zip(cues.release_step) {
        Some((pitch, release)) => {
            catcher_crouch_reaching(glove_target(&pitch, step.saturating_sub(release)))
        }
        None => catcher_pose(rise),
    };
    if lively {
        pose = bobbed(pose, idle_bob(pause));
    }
    let mut anchor = FigureKind::Catcher.anchor();
    if let Some((landing, _)) = reaction {
        anchor = turned_toward(anchor, &pose, landing, MAX_REACTION_TURN, rise);
    }
    next.catcher_ball = mitt_pocket(&forward_kinematics(anchor, &pose));
    // Always from the ball where it really is: its mitt reaches for the real pitch.
    next.figures[FigureKind::Catcher.index()] = FigurePose {
        anchor,
        pose,
        hand: Hand::Right,
    };

    next
}

/// Steps into the current pre-pitch pause, counting on through the pitch and its result; 0
/// outside a round. A function of the rule clock, so it freezes while the game is paused.
pub fn pause_step(cues: &FigureCues, clock: &RuleClock) -> f32 {
    cues.pause_started_step
        .map_or(0.0, |started| clock.step().saturating_sub(started) as f32)
}

impl FigurePoses {
    pub fn get(&self, kind: FigureKind) -> &FigurePose {
        &self.figures[kind.index()]
    }
}

/// A figure's root entity, placed at its anchor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
pub struct Figure(pub FigureKind);

/// Systems that work out the figures' poses; drawing that reads `FigurePoses` runs after it.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FigurePoseSet;

/// One joint of one figure; its transform comes from that figure's pose.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
pub struct FigureJoint {
    pub figure: FigureKind,
    pub joint: Joint,
}

pub struct FiguresPlugin;

impl Plugin for FiguresPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FigurePoses>();
        app.add_systems(Startup, spawn_figures);
        app.init_resource::<FigureCues>();
        app.init_resource::<RuleClock>();
        app.init_resource::<LoadControl>();
        app.init_resource::<BatterLoadTracker>();
        app.init_resource::<PresentationSnapshot>();
        app.init_resource::<PlayerSettings>();
        app.init_resource::<SystemMotionPreference>();
        app.add_systems(
            Update,
            (
                update_figure_poses,
                (apply_figure_poses, show_the_side_for_the_hand),
                update_swing_streak,
            )
                .chain()
                .in_set(FigurePoseSet)
                .after(crate::app::GameRulesSet),
        );
        app.add_systems(Update, show_catcher_for_view);
        // After the settings change, which is before the rules, so a new bat or
        // color shows on that frame.
        app.add_systems(
            Update,
            (show_picked_bat, show_picked_colors).after(crate::app::GameRulesSet),
        );
    }
}

/// A part with a side, such as the batter's ear flap: its mesh for a right-handed figure and, for a
/// left-handed one, the reflected twin (spec 013 research R2).
#[derive(Debug, Clone, Component)]
struct SidedPart {
    figure: FigureKind,
    right: Handle<Mesh>,
    left: Handle<Mesh>,
}

/// Draws each part with a side for the hand its figure has now.
fn show_the_side_for_the_hand(
    poses: Res<FigurePoses>,
    mut parts: Query<(&SidedPart, &mut Mesh3d)>,
) {
    if !poses.is_changed() {
        return;
    }
    for (part, mut drawn) in &mut parts {
        let mesh = match poses.get(part.figure).hand {
            Hand::Right => &part.right,
            Hand::Left => &part.left,
        };
        drawn.set_if_neq(Mesh3d(mesh.clone()));
    }
}

/// What a drawn part is made of, and whose it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Component)]
struct WornPart {
    figure: FigureKind,
    stuff: Stuff,
}

/// The material of every finish the figures can have, for every team color and skin tone, made with the
/// figures, so that changing a color makes nothing new (spec 013 research R5).
#[derive(Resource)]
struct FigureMaterials(Vec<(Finish, Handle<StandardMaterial>)>);

impl FigureMaterials {
    fn new(materials: &mut Assets<StandardMaterial>) -> Self {
        let mut made: Vec<(Finish, Handle<StandardMaterial>)> = Vec::new();
        for look in Look::all() {
            for finish in Stuff::ALL.map(|stuff| stuff.finish(look)) {
                if !made.iter().any(|(other, _)| *other == finish) {
                    made.push((finish, materials.add(finish.material())));
                }
            }
        }
        Self(made)
    }

    /// What `part` is drawn with under these settings.
    fn of(&self, part: WornPart, settings: &PlayerSettings) -> &Handle<StandardMaterial> {
        let finish = part.stuff.finish(Look::of(part.figure, settings));
        let made = self.0.iter().find(|(other, _)| *other == finish);
        &made.expect("every finish is made").1
    }
}

/// Puts the settings' team color and skin tone on the players, at once, in a round too
/// (contracts/players-look.md `Colors`). Only what the parts point at changes.
fn show_picked_colors(
    settings: Res<PlayerSettings>,
    materials: Res<FigureMaterials>,
    mut parts: Query<(&WornPart, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    if !settings.is_changed() {
        return;
    }
    for (part, mut drawn) in &mut parts {
        drawn.set_if_neq(MeshMaterial3d(materials.of(*part, &settings).clone()));
    }
}

/// The two parts of the batter's bat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
pub enum BatPart {
    /// The handle, knob included.
    Grip,
    Body,
}

/// Every bat's meshes and materials, made with the figures, so that changing the bat makes nothing
/// new (spec 012 research R3).
#[derive(Resource)]
struct BatParts {
    /// The grip part, the same for both shapes.
    grip: Handle<Mesh>,
    one_piece: Handle<Mesh>,
    two_piece: Handle<Mesh>,
    /// Each look's materials, for the grip part and the body.
    materials: Vec<(BatLook, [Handle<StandardMaterial>; 2])>,
}

impl BatParts {
    fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        // The tape is the same on every aluminum bat, and wood is the same from end to end.
        let mut made: Vec<(Finish, Handle<StandardMaterial>)> = Vec::new();
        let mut material = |finish: Finish| {
            if let Some((_, handle)) = made.iter().find(|(other, _)| *other == finish) {
                return handle.clone();
            }
            let handle = materials.add(finish.material());
            made.push((finish, handle.clone()));
            handle
        };
        let [grip, one_piece] = bat_meshes(&one_piece());
        let [_, two_piece] = bat_meshes(&two_piece());
        Self {
            grip: meshes.add(grip),
            one_piece: meshes.add(one_piece),
            two_piece: meshes.add(two_piece),
            materials: BatLook::all()
                .into_iter()
                .map(|look| (look, look.finishes().map(&mut material)))
                .collect(),
        }
    }

    /// What `part` of a bat is drawn with.
    fn of(&self, look: BatLook, part: BatPart) -> (&Handle<Mesh>, &Handle<StandardMaterial>) {
        let mesh = match (part, look) {
            (BatPart::Grip, _) => &self.grip,
            (BatPart::Body, BatLook::Aluminum(_, AluminumShape::TwoPiece)) => &self.two_piece,
            (BatPart::Body, _) => &self.one_piece,
        };
        let (_, materials) = self
            .materials
            .iter()
            .find(|(other, _)| *other == look)
            .expect("every look is made");
        (mesh, &materials[part as usize])
    }
}

/// Puts the settings' bat in the batter's hands, at once, in a round too (contracts/bat-look.md
/// `Changing it`). Only what the two parts point at changes.
fn show_picked_bat(
    settings: Res<PlayerSettings>,
    bats: Res<BatParts>,
    mut parts: Query<(&BatPart, &mut Mesh3d, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    if !settings.is_changed() {
        return;
    }
    let look = BatLook::of(&settings);
    for (part, mut drawn_mesh, mut drawn_material) in &mut parts {
        let (mesh, material) = bats.of(look, *part);
        drawn_mesh.set_if_neq(Mesh3d(mesh.clone()));
        drawn_material.set_if_neq(MeshMaterial3d(material.clone()));
    }
}

pub fn spawn_figures(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    poses: Res<FigurePoses>,
) {
    let bats = BatParts::new(&mut meshes, &mut materials);
    let colors = FigureMaterials::new(&mut materials);
    for kind in FigureKind::ALL {
        let joints = spawn_joints(&mut commands, kind, poses.get(kind));
        hang_parts(&mut commands, kind, &joints, &mut meshes, &colors);
        if kind.holds_bat() {
            hang_bat(&mut commands, joints[Joint::Grip.index()], &bats);
        }
    }
    commands.insert_resource(bats);
    commands.insert_resource(colors);
    commands.spawn((
        SwingStreak,
        Mesh3d(meshes.add(strip_mesh(&[]))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: STREAK_COLOR,
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            double_sided: true,
            cull_mode: None,
            ..default()
        })),
        FigureKind::Batter.anchor(),
        Visibility::Hidden,
    ));
}

/// Puts up a figure's root and its joints, with nothing on them yet.
fn spawn_joints(
    commands: &mut Commands,
    kind: FigureKind,
    posed: &FigurePose,
) -> [Entity; Joint::COUNT] {
    let root = commands
        .spawn((Figure(kind), posed.anchor, Visibility::default()))
        .id();
    let mut joints = [root; Joint::COUNT];
    for joint in Joint::ALL {
        let parent = joint.parent().map_or(root, |parent| joints[parent.index()]);
        joints[joint.index()] = commands
            .spawn((
                FigureJoint {
                    figure: kind,
                    joint,
                },
                Transform::from_translation(local_translation(joint, &posed.pose))
                    .with_rotation(posed.pose.rotation(joint)),
                Visibility::default(),
                ChildOf(parent),
            ))
            .id();
    }
    joints
}

/// Hangs the figure's rounded parts on its joints, all their meshes and the reflected twins made now, so
/// that nothing is made during play (spec 013 research R5). They have the default colors until
/// `show_picked_colors` runs, before anything is drawn.
fn hang_parts(
    commands: &mut Commands,
    kind: FigureKind,
    joints: &[Entity; Joint::COUNT],
    meshes: &mut Assets<Mesh>,
    materials: &FigureMaterials,
) {
    let settings = PlayerSettings::default();
    for part in body::parts(kind) {
        let skin = body::skin(&part.shapes);
        let twin = part
            .has_side
            .then(|| meshes.add(body::mirrored(skin.clone())));
        let mesh = meshes.add(skin);
        let worn = WornPart {
            figure: kind,
            stuff: part.stuff,
        };
        let mut drawn = commands.spawn((
            worn,
            Mesh3d(mesh.clone()),
            MeshMaterial3d(materials.of(worn, &settings).clone()),
            Transform::IDENTITY,
            ChildOf(joints[part.joint.index()]),
        ));
        if let Some(left) = twin {
            drawn.insert(SidedPart {
                figure: kind,
                right: mesh,
                left,
            });
        }
    }
}

/// Puts the bat's two parts in the batter's hands. Both are drawn from the bottom hand's end of the bat
/// (spec 012 contracts/bat-look.md). The default bat, until `show_picked_bat` runs, before anything is
/// drawn.
fn hang_bat(commands: &mut Commands, grip: Entity, bats: &BatParts) {
    let look = BatLook::of(&PlayerSettings::default());
    for part in [BatPart::Grip, BatPart::Body] {
        let (mesh, material) = bats.of(look, part);
        commands.spawn((
            part,
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::IDENTITY,
            ChildOf(grip),
        ));
    }
}

/// Works out every figure's pose for this frame from the rule clock and the app's cues.
#[allow(clippy::too_many_arguments)]
fn update_figure_poses(
    cues: Res<FigureCues>,
    clock: Res<RuleClock>,
    load: Res<LoadControl>,
    snapshot: Res<PresentationSnapshot>,
    settings: Res<PlayerSettings>,
    system_motion: Res<SystemMotionPreference>,
    mut load_tracker: ResMut<BatterLoadTracker>,
    mut poses: ResMut<FigurePoses>,
) {
    let inputs = FigureInputs {
        step: clock.step(),
        load: load_tracker.update(load.started_step(), clock.step()),
        difficulty: snapshot.difficulty,
        hit_landing: hit_landing(&cues, &snapshot),
        reduced_motion: settings.effective_reduced_motion(system_motion.prefers_reduced_motion),
        match_up: snapshot.match_up,
    };
    let next = pose_figures(&poses, &cues, &inputs);
    poses.set_if_neq(next);
}

/// Where the current pitch's hit comes down (world), if the bat met it: its scored landing, or
/// straight out to center if it has none.
fn hit_landing(cues: &FigureCues, snapshot: &PresentationSnapshot) -> Option<Vec3> {
    cues.contact
        .filter(|cue| cue.kind == ContactKind::Contact)?;
    let landing = snapshot
        .last_result
        .and_then(|result| result.landing)
        .map_or(Vec3::Z * 400.0, |landing| landing - CONTACT_ORIGIN_FEET);
    Some(flight_scene_position(landing))
}

/// Writes each figure's anchor and joint transforms from its pose.
fn apply_figure_poses(
    poses: Res<FigurePoses>,
    mut figures: Query<(&Figure, &mut Transform), Without<FigureJoint>>,
    mut joints: Query<(&FigureJoint, &mut Transform), Without<Figure>>,
) {
    if !poses.is_changed() {
        return;
    }
    for (figure, mut transform) in &mut figures {
        transform.set_if_neq(poses.get(figure.0).drawn_anchor());
    }
    for (joint, mut transform) in &mut joints {
        transform.set_if_neq(poses.get(joint.figure).drawn_local(joint.joint));
    }
}

/// Whether the catcher figure, body and mitt, is drawn: in the side view only. In the plate view
/// it crouches between the eye and the plate, so it is hidden (spec 005 research R4).
pub fn catcher_drawn(view: CameraView) -> bool {
    view == CameraView::Side
}

/// Hides or shows the catcher for the chosen view, at once when the view changes.
fn show_catcher_for_view(
    settings: Res<PlayerSettings>,
    mut figures: Query<(&Figure, &mut Visibility)>,
) {
    let visibility = if catcher_drawn(settings.camera_view) {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for (figure, mut figure_visibility) in &mut figures {
        if figure.0 == FigureKind::Catcher {
            figure_visibility.set_if_neq(visibility);
        }
    }
}

/// Shows the swing streak for `SWING_STREAK_STEPS` after a press, fading, rebuilt for each
/// swing.
fn update_swing_streak(
    poses: Res<FigurePoses>,
    mut built_for: Local<Option<(ContactCue, Hand)>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut streaks: Query<
        (
            &Mesh3d,
            &MeshMaterial3d<StandardMaterial>,
            &mut Visibility,
            &mut Transform,
        ),
        With<SwingStreak>,
    >,
) {
    let Ok((mesh, material, mut visibility, mut transform)) = streaks.single_mut() else {
        return;
    };
    let Some(swing) = poses
        .swing
        .filter(|swing| swing.since_press < SWING_STREAK_STEPS)
    else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    if *built_for != Some((swing.cue, swing.hand)) {
        *built_for = Some((swing.cue, swing.hand));
        // Figure-local, so a left-hander's is reflected with the batter's anchor.
        let mut streak = swing_streak(&swing.contact);
        if swing.hand == Hand::Left {
            for pair in &mut streak {
                *pair = pair.map(mirror_point);
            }
        }
        // The handle is live (the streak holds it), so the insert cannot fail.
        let _ = meshes.insert(mesh.id(), strip_mesh(&streak));
    }
    transform.set_if_neq(poses.get(FigureKind::Batter).drawn_anchor());
    let alpha = streak_alpha(swing.since_press);
    if let Some(current) = materials.get(&material.0)
        && current.base_color.alpha() != alpha
        && let Some(mut current) = materials.get_mut(&material.0)
    {
        current.base_color.set_alpha(alpha);
    }
    visibility.set_if_neq(Visibility::Visible);
}

/// The figures' parts as they are really drawn, for the tests that measure or look at them (spec 013
/// research R3, R9).
#[cfg(test)]
pub(crate) mod drawn {
    use std::sync::OnceLock;

    use super::*;

    // The sizes of v0.6.0's blocks that no pose uses.

    /// Torso block: width, height, depth.
    pub const TORSO_SIZE: Vec3 = Vec3::new(0.40, 0.55, 0.24);
    /// Pelvis block: width, height, depth.
    pub const PELVIS_BLOCK_SIZE: Vec3 = Vec3::new(0.38, 0.18, 0.22);
    /// Thickness of both arm blocks.
    pub const ARM_THICKNESS: f32 = 0.15;
    /// Thickness of both leg blocks.
    pub const LEG_THICKNESS: f32 = 0.18;
    /// Glove block on the glove hand: width, height, depth.
    pub const GLOVE_SIZE: Vec3 = Vec3::new(0.18, 0.18, 0.08);
    /// Cap block: width, height, depth.
    pub const CAP_SIZE: Vec3 = Vec3::new(0.30, 0.08, 0.34);

    /// One drawn part, in the frame of the joint it hangs on.
    pub struct DrawnPart {
        pub joint: Joint,
        pub points: Vec<Vec3>,
        /// The way each point faces.
        pub facings: Vec<Vec3>,
        pub triangles: Vec<[usize; 3]>,
        pub finish: Finish,
    }

    impl DrawnPart {
        /// Whether `point` is inside the part, by how much of the way round it the part's skin goes.
        /// Shapes joined into one part may overlap.
        pub fn holds(&self, point: Vec3) -> bool {
            let turns: f32 = self
                .triangles
                .iter()
                .map(|corners| {
                    let [a, b, c] = corners.map(|corner| self.points[corner] - point);
                    let (x, y, z) = (a.length(), b.length(), c.length());
                    let across = x * y * z + a.dot(b) * z + b.dot(c) * x + c.dot(a) * y;
                    2.0 * a.dot(b.cross(c)).atan2(across)
                })
                .sum();
            turns > std::f32::consts::TAU
        }

        /// Whether the part holds the whole ball of `radius` round `center`.
        pub fn holds_ball(&self, center: Vec3, radius: f32) -> bool {
            const AROUND: u32 = 100;
            (0..AROUND).all(|step| {
                // Evenly spread over the ball: each a golden angle on from the last.
                let up = 1.0 - (2 * step + 1) as f32 / AROUND as f32;
                let (sin, cos) = (step as f32 * 2.399_963).sin_cos();
                let out = Vec3::new(cos, 0.0, sin) * (1.0 - up * up).sqrt();
                self.holds(center + (out + Vec3::Y * up) * radius)
            })
        }

        /// The radius of the largest ball round `center` that the part holds.
        pub fn ball_at(&self, center: Vec3) -> f32 {
            let (mut inside, mut outside) = (0.0, 0.5);
            for _ in 0..14 {
                let radius = (inside + outside) * 0.5;
                if self.holds_ball(center, radius) {
                    inside = radius;
                } else {
                    outside = radius;
                }
            }
            inside
        }

        /// Whether the part comes to within `radius` of `center`.
        pub fn reaches(&self, center: Vec3, radius: f32) -> bool {
            self.points.iter().any(|at| at.distance(center) <= radius) || self.holds(center)
        }

        /// Whether `other` has the same points as this part reflected to the other side.
        pub fn is_mirrored_by(&self, other: &DrawnPart) -> bool {
            let has = |points: &[Vec3], at: Vec3| points.iter().any(|p| p.distance(at) < 1e-5);
            let within = |a: &DrawnPart, b: &DrawnPart| {
                a.points.iter().all(|&at| has(&b.points, mirror_point(at)))
            };
            self.joint == other.joint && within(self, other) && within(other, self)
        }
    }

    /// Every part of a figure, the batter's bat included, read once from the figures the game makes.
    pub fn parts_of(kind: FigureKind) -> &'static [DrawnPart] {
        static PARTS: OnceLock<[Vec<DrawnPart>; FigureKind::COUNT]> = OnceLock::new();
        let parts = PARTS.get_or_init(|| {
            let mut app = tests::app_with_figures();
            FigureKind::ALL.map(|kind| read_parts(&mut app, kind))
        });
        &parts[kind.index()]
    }

    /// The figure's parts as `app` draws them now.
    pub fn read_parts(app: &mut App, kind: FigureKind) -> Vec<DrawnPart> {
        let world = app.world_mut();
        let mut parts = world.query::<(
            &Mesh3d,
            &MeshMaterial3d<StandardMaterial>,
            &Transform,
            &ChildOf,
        )>();
        let meshes = world.resource::<Assets<Mesh>>();
        let materials = world.resource::<Assets<StandardMaterial>>();
        let on_a_joint = parts
            .iter(world)
            .filter_map(|(mesh, material, at, parent)| {
                let joint = world.get::<FigureJoint>(parent.parent())?;
                (joint.figure == kind).then_some((joint.joint, mesh, material, at))
            });
        on_a_joint
            .map(|(joint, mesh, material, at)| {
                let mesh = meshes.get(&mesh.0).expect("the part's mesh");
                let values = |attribute| {
                    let values = mesh.attribute(attribute).expect("the attribute");
                    let values = values.as_float3().expect("three numbers");
                    values.iter().map(|&value| Vec3::from(value))
                };
                let corners: Vec<usize> = mesh.indices().expect("triangles").iter().collect();
                let material = materials.get(&material.0).expect("the part's material");
                DrawnPart {
                    joint,
                    points: values(Mesh::ATTRIBUTE_POSITION)
                        .map(|point| at.transform_point(point))
                        .collect(),
                    facings: values(Mesh::ATTRIBUTE_NORMAL)
                        .map(|facing| at.rotation * facing)
                        .collect(),
                    triangles: corners.chunks(3).map(|t| [t[0], t[1], t[2]]).collect(),
                    finish: Finish {
                        color: material.base_color,
                        metallic: material.metallic,
                        roughness: material.perceptual_roughness,
                        reflectance: material.reflectance,
                    },
                }
            })
            .collect()
    }

    /// The points of each drawn part of the posed batter, bat included (world).
    pub fn batter_parts(pose: &Pose) -> Vec<Vec<Vec3>> {
        let joints = forward_kinematics(FigureKind::Batter.anchor(), pose);
        parts_of(FigureKind::Batter)
            .iter()
            .map(|part| {
                let joint = joints[part.joint.index()];
                let points = part.points.iter();
                points.map(|&point| joint.transform_point(point)).collect()
            })
            .collect()
    }

    /// The same for the batter as v0.6.0 drew it: the corners of its blocks, and its round bat.
    pub fn v0_6_0_batter_parts(pose: &Pose) -> Vec<Vec<Vec3>> {
        static PARTS: OnceLock<Vec<(Joint, Vec<Vec3>)>> = OnceLock::new();
        let joints = forward_kinematics(FigureKind::Batter.anchor(), pose);
        PARTS
            .get_or_init(v0_6_0_batter)
            .iter()
            .map(|(joint, points)| {
                let joint = joints[joint.index()];
                let points = points.iter();
                points.map(|&point| joint.transform_point(point)).collect()
            })
            .collect()
    }

    fn v0_6_0_batter() -> Vec<(Joint, Vec<Vec3>)> {
        let cap = HEAD_CENTER + Vec3::new(0.0, (HEAD_SIZE + CAP_SIZE.y) * 0.5, 0.03);
        let mut blocks = vec![
            (Joint::Pelvis, PELVIS_BLOCK_SIZE, Vec3::ZERO),
            (Joint::Spine, TORSO_SIZE, Vec3::Y * TORSO_SIZE.y * 0.5),
            (Joint::Neck, Vec3::splat(HEAD_SIZE), HEAD_CENTER),
            (Joint::Neck, CAP_SIZE, cap),
        ];
        let foot = Vec3::new(0.0, -SHIN_LENGTH - ANKLE_HEIGHT * 0.5, 0.05);
        for side in Side::BOTH {
            for (joint, thickness, length) in [
                (side.shoulder(), ARM_THICKNESS, UPPER_ARM_LENGTH),
                (side.elbow(), ARM_THICKNESS, FOREARM_LENGTH),
                (side.hip(), LEG_THICKNESS, THIGH_LENGTH),
                (side.knee(), LEG_THICKNESS, SHIN_LENGTH),
            ] {
                let size = Vec3::new(thickness, length, thickness);
                blocks.push((joint, size, Vec3::NEG_Y * length * 0.5));
            }
            let hand = Vec3::NEG_Y * HAND_REACH;
            blocks.push((side.elbow(), Vec3::splat(HAND_SIZE), hand));
            blocks.push((side.knee(), FOOT_SIZE, foot));
        }
        let corners = |size: Vec3, at: Vec3| {
            (0..8)
                .map(|corner| {
                    let sign = |bit: usize| if corner >> bit & 1 == 0 { -0.5 } else { 0.5 };
                    at + size * Vec3::new(sign(0), sign(1), sign(2))
                })
                .collect()
        };
        let blocks = blocks
            .into_iter()
            .map(|(joint, size, at)| (joint, corners(size, at)));
        let bat = bat_meshes(&one_piece())
            .map(|part| (Joint::Grip, points(&part, Mesh::ATTRIBUTE_POSITION)));
        blocks.chain(bat).collect()
    }

    use crate::presentation::bat::tests::points;
}

#[cfg(test)]
mod tests {
    use super::drawn::{GLOVE_SIZE, TORSO_SIZE};
    use super::*;

    const EPSILON: f32 = 1e-4;

    fn near(a: Vec3, b: Vec3, tolerance: f32) -> bool {
        a.distance(b) <= tolerance
    }

    fn turned(root: Vec3, angle: f32) -> Pose {
        let mut pose = Pose::REST;
        pose.root = root;
        pose.set(Joint::Spine, Quat::from_rotation_y(angle));
        pose.set(Joint::ElbowL, Quat::from_rotation_x(-angle));
        pose
    }

    // --- T003: poses and keyframes ---

    #[test]
    fn lerp_clamps_t_slerps_joints_and_lerps_translations() {
        let a = turned(Vec3::ZERO, 0.0);
        let b = turned(Vec3::new(0.4, -0.2, 0.0), 1.2);
        assert_eq!(Pose::lerp(&a, &b, -1.0), a);
        assert_eq!(Pose::lerp(&a, &b, 2.0), b);
        let half = Pose::lerp(&a, &b, 0.5);
        assert!(near(half.root, Vec3::new(0.2, -0.1, 0.0), EPSILON));
        let expected = a
            .rotation(Joint::Spine)
            .slerp(b.rotation(Joint::Spine), 0.5);
        assert!(half.rotation(Joint::Spine).angle_between(expected) < EPSILON);
        assert!(
            (half
                .rotation(Joint::Spine)
                .angle_between(a.rotation(Joint::Spine))
                - 0.6)
                .abs()
                < EPSILON
        );
    }

    #[test]
    fn a_pose_is_valid_only_when_finite_with_unit_rotations() {
        assert!(Pose::REST.is_valid());
        assert!(turned(Vec3::X, 0.7).is_valid());
        let mut nan = Pose::REST;
        nan.root.y = f32::NAN;
        assert!(!nan.is_valid());
        let mut foot = Pose::REST;
        foot.feet[1].z = f32::INFINITY;
        assert!(!foot.is_valid());
        let stretched = Pose::REST.with(Joint::KneeL, Quat::from_xyzw(0.0, 0.0, 0.0, 2.0));
        assert!(!stretched.is_valid());
    }

    #[test]
    fn keyframes_hold_outside_and_smoothstep_between() {
        let a = turned(Vec3::ZERO, 0.0);
        let b = turned(Vec3::new(1.0, 0.0, 0.0), 1.0);
        let c = turned(Vec3::new(1.0, 1.0, 0.0), 0.5);
        let table = KeyframeTable::new(vec![(10.0, a), (20.0, b), (40.0, c)]).unwrap();
        assert_eq!(table.sample(0.0), a, "holds the first before its step");
        assert_eq!(table.sample(10.0), a);
        assert_eq!(table.sample(20.0), b);
        assert_eq!(table.sample(40.0), c);
        assert_eq!(table.sample(99.0), c, "holds the last after its step");
        assert!(near(
            table.sample(15.0).root,
            Vec3::new(0.5, 0.0, 0.0),
            EPSILON
        ));
        let quarter = table.sample(12.5).root.x;
        assert!((quarter - smoothstep(0.25)).abs() < EPSILON, "{quarter}");
        assert!(quarter < 0.25, "eased, not linear");
    }

    #[test]
    fn keyframe_steps_must_strictly_increase() {
        let pose = Pose::REST;
        assert!(KeyframeTable::new(Vec::new()).is_none());
        assert!(KeyframeTable::new(vec![(5.0, pose), (5.0, pose)]).is_none());
        assert!(KeyframeTable::new(vec![(5.0, pose), (4.0, pose)]).is_none());
        assert!(KeyframeTable::new(vec![(5.0, pose)]).is_some());
    }

    // --- T005: kinematics ---

    #[test]
    fn rest_pose_joints_and_hands_follow_the_offsets() {
        let anchor = Transform::from_xyz(2.0, 0.5, -1.0);
        let joints = forward_kinematics(anchor, &Pose::REST);
        let shoulder =
            anchor.translation + Vec3::Y * PELVIS_HEIGHT + SPINE_OFFSET + SHOULDER_OFFSET;
        assert!(near(
            joints[Joint::ShoulderL.index()].translation,
            shoulder,
            EPSILON
        ));
        let hand = shoulder - Vec3::Y * (UPPER_ARM_LENGTH + HAND_REACH);
        assert!(near(hand_position(&joints, Side::Left), hand, EPSILON));
        for side in Side::BOTH {
            let ankle = ankle_position(&joints, side);
            let expected = anchor.translation + REST_FEET[side.index()];
            assert!(near(ankle, expected, EPSILON), "{side:?} {ankle}");
        }
    }

    #[test]
    fn forward_kinematics_follows_the_anchor_root_and_rotations() {
        // Facing -X, as the batter does: the figure's left (+X) is world +Z.
        let anchor = Transform::from_xyz(1.0, 0.0, 0.0)
            .with_rotation(Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2));
        let mut pose = Pose::REST;
        pose.root = Vec3::new(0.5, -0.1, 0.0);
        // The left arm raised straight out to the side.
        pose.set(
            Joint::ShoulderL,
            Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
        );
        pose.grip = Vec3::new(0.0, 0.2, 0.3);
        pose.set(Joint::Grip, Quat::from_rotation_x(0.3));
        let joints = forward_kinematics(anchor, &pose);

        let spine = Vec3::new(1.0, PELVIS_HEIGHT - 0.1 + SPINE_OFFSET.y, 0.5);
        assert!(near(
            joints[Joint::Spine.index()].translation,
            spine,
            EPSILON
        ));
        let shoulder = spine + Vec3::new(0.0, SHOULDER_OFFSET.y, SHOULDER_OFFSET.x);
        let reach = UPPER_ARM_LENGTH + HAND_REACH;
        assert!(near(
            hand_position(&joints, Side::Left),
            shoulder + Vec3::Z * reach,
            EPSILON
        ));
        // The bat leaves the grip forward (world -X), tilted down by 0.3 rad.
        let knob = spine + Vec3::new(-0.3, 0.2, 0.0);
        let end = knob + Vec3::new(-0.3_f32.cos(), -0.3_f32.sin(), 0.0) * BAT_LENGTH;
        assert!(near(bat_point(&joints, 0.0), knob, EPSILON));
        assert!(near(bat_point(&joints, BAT_LENGTH), end, EPSILON));
        let beside = (knob + end) * 0.5 + Vec3::Z * 0.2;
        assert!(near(
            bat_point_nearest(&joints, beside),
            (knob + end) * 0.5,
            EPSILON
        ));
    }

    #[test]
    fn the_arm_solve_reaches_targets_in_range() {
        let pose = turned(Vec3::new(0.2, -0.1, 0.0), 0.6);
        let shoulder_of = |pose: &Pose, side: Side| {
            forward_kinematics(Transform::IDENTITY, pose)[side.shoulder().index()].translation
        };
        for side in Side::BOTH {
            let shoulder = shoulder_of(&pose, side);
            for offset in [
                Vec3::new(0.0, -0.3, 0.3),
                Vec3::new(-0.2, 0.1, 0.4),
                Vec3::new(0.1, 0.4, 0.2),
                Vec3::new(0.0, -0.05, 0.08),
            ] {
                let target = shoulder + offset;
                let mut solved = pose;
                reach_with_arm(&mut solved, side, target, Vec3::new(0.0, -1.0, -1.0));
                assert!(solved.is_valid());
                let joints = forward_kinematics(Transform::IDENTITY, &solved);
                let hand = hand_position(&joints, side);
                assert!(
                    near(hand, target, 1e-3),
                    "{side:?} {offset}: {hand} vs {target}"
                );
                let elbow = joints[side.elbow().index()].translation;
                assert!((elbow.distance(shoulder) - UPPER_ARM_LENGTH).abs() < EPSILON);
            }
        }
    }

    #[test]
    fn an_arm_straightens_toward_a_target_out_of_reach() {
        let mut pose = Pose::REST;
        let shoulder =
            forward_kinematics(Transform::IDENTITY, &pose)[Joint::ShoulderR.index()].translation;
        let direction = Vec3::new(-1.0, 0.5, 1.0).normalize();
        reach_with_arm(
            &mut pose,
            Side::Right,
            shoulder + direction * 3.0,
            Vec3::NEG_Y,
        );
        let joints = forward_kinematics(Transform::IDENTITY, &pose);
        let hand = hand_position(&joints, Side::Right);
        let reach = UPPER_ARM_LENGTH + HAND_REACH;
        assert!(near(hand, shoulder + direction * reach, 1e-3), "{hand}");
    }

    #[test]
    fn feet_are_planted_on_their_targets_with_knees_forward() {
        let mut pose = Pose::REST;
        pose.root = Vec3::new(0.25, -0.2, 0.05);
        pose.feet = [
            Vec3::new(0.45, ANKLE_HEIGHT, 0.1),
            Vec3::new(-0.2, ANKLE_HEIGHT, -0.05),
        ];
        plant_feet(&mut pose);
        let joints = forward_kinematics(Transform::IDENTITY, &pose);
        for side in Side::BOTH {
            assert!(near(
                ankle_position(&joints, side),
                pose.feet[side.index()],
                1e-3
            ));
            let hip = joints[side.hip().index()].translation;
            let knee = joints[side.knee().index()].translation;
            let ankle = pose.feet[side.index()];
            assert!(
                knee.z > (hip.z + ankle.z) * 0.5,
                "{side:?}: the knee bends forward"
            );
        }
    }

    // --- T007: starting poses ---

    /// Ankles on their targets and, for the batter, both hands on the bat.
    fn assert_limbs_reach(kind: FigureKind, pose: &Pose, context: &str) {
        assert!(pose.is_valid(), "{context}: invalid pose");
        let joints = forward_kinematics(Transform::IDENTITY, pose);
        for side in Side::BOTH {
            let ankle = ankle_position(&joints, side);
            assert!(
                near(ankle, pose.feet[side.index()], 2e-3),
                "{context}: {side:?} foot off its target ({ankle} vs {})",
                pose.feet[side.index()]
            );
        }
        if kind.holds_bat() {
            for (side, along) in [(Side::Left, BAT_BOTTOM_HAND), (Side::Right, BAT_TOP_HAND)] {
                let hand = hand_position(&joints, side);
                assert!(
                    near(hand, bat_point(&joints, along), 2e-3),
                    "{context}: {side:?} hand off the bat"
                );
            }
        }
    }

    #[test]
    fn starting_poses_are_valid_with_feet_planted_and_hands_on_the_bat() {
        for kind in FigureKind::ALL {
            assert_limbs_reach(kind, &kind.starting_pose(), &format!("{kind:?}"));
        }
    }

    #[test]
    fn the_batter_faces_the_plate_with_its_front_shoulder_to_the_pitcher() {
        let anchor = FigureKind::Batter.anchor();
        assert!((anchor.rotation * Vec3::Z).distance(Vec3::NEG_X) < EPSILON);
        assert!((anchor.rotation * Vec3::X).distance(Vec3::Z) < EPSILON);
        let pitcher = FigureKind::Pitcher.anchor();
        assert!((pitcher.rotation * Vec3::Z).distance(Vec3::NEG_Z) < EPSILON);
        assert!((pitcher.translation.y - MOUND_TOP_HEIGHT).abs() < EPSILON);
    }

    // --- T010: the windup and the release ---

    #[test]
    fn the_throwing_hand_is_at_the_release_point_at_the_release() {
        let anchor = FigureKind::Pitcher.anchor();
        let pose = pitcher_pose(RELEASE_STEP as f32);
        let hand = hand_position(&forward_kinematics(anchor, &pose), Side::Right);
        let release = crate::app::PITCH_RELEASE_POSITION;
        assert!(hand.distance(release) <= 0.01, "{hand} vs {release}");
        assert!(
            pitcher_ball_position(anchor, &pose, RELEASE_STEP as f32).distance(release) <= 0.01,
            "the ball leaves from the hand"
        );
        assert!(
            (anchor.translation.y - MOUND_TOP_HEIGHT).abs() < EPSILON,
            "on the mound"
        );
    }

    #[test]
    fn the_windup_follows_the_timeline() {
        let anchor = FigureKind::Pitcher.anchor();
        let set = pitcher_pose(0.0);
        for step in 0..=SET_END_STEP {
            assert_eq!(pitcher_pose(step as f32), set, "set at {step}");
        }
        assert_ne!(
            pitcher_pose(WINDUP_START_STEP as f32 + 5.0),
            set,
            "the windup moves"
        );

        // The front (left) knee is highest at the leg lift's peak.
        let knee_height = |step: u64| {
            forward_kinematics(anchor, &pitcher_pose(step as f32))[Joint::KneeL.index()]
                .translation
                .y
        };
        let peak = knee_height(LEG_LIFT_PEAK_STEP);
        for step in 0..=RELEASE_STEP + PITCHER_FOLLOW_THROUGH_STEPS {
            assert!(knee_height(step) <= peak + EPSILON, "{step}");
        }
        assert!(peak > knee_height(0) + 0.3, "a real leg lift");

        // The ball sits in the glove, then moves to the throwing hand at the break.
        for step in [
            0,
            50,
            HANDS_BREAK_STEP - 1,
            HANDS_BREAK_STEP,
            120,
            RELEASE_STEP,
        ] {
            let pose = pitcher_pose(step as f32);
            let joints = forward_kinematics(anchor, &pose);
            let ball = pitcher_ball_position(anchor, &pose, step as f32);
            let holder = if step < HANDS_BREAK_STEP {
                Side::Left
            } else {
                Side::Right
            };
            assert!(
                ball.distance(hand_position(&joints, holder)) < HAND_SIZE + GLOVE_SIZE.z,
                "{step}: the ball is in the {holder:?} hand"
            );
        }

        // The follow-through ends in the fielding stance, which then holds.
        let fielding = pitcher_pose((RELEASE_STEP + PITCHER_FOLLOW_THROUGH_STEPS) as f32);
        assert_eq!(pitcher_pose(1_000.0), fielding);
    }

    #[test]
    fn every_windup_pose_is_valid_with_feet_planted() {
        for step in 0..=RELEASE_STEP + PITCHER_FOLLOW_THROUGH_STEPS + 10 {
            let pose = pitcher_pose(step as f32);
            assert_limbs_reach(FigureKind::Pitcher, &pose, &format!("windup step {step}"));
            assert_eq!(pose, pitcher_pose(step as f32), "the same pose every time");
        }
    }

    // --- T014: the pitcher follows the rule clock ---

    /// The headless app with the figures added.
    pub(super) fn app_with_figures() -> App {
        use crate::app::{AssetsReady, build_app};
        use crate::game::StartRound;
        let mut app = build_app();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_plugins(FiguresPlugin);
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();
        app
    }

    fn drawn_joint(app: &mut App, figure: FigureKind, joint: Joint) -> Transform {
        let mut query = app.world_mut().query::<(&FigureJoint, &Transform)>();
        *query
            .iter(app.world())
            .find(|(candidate, _)| **candidate == FigureJoint { figure, joint })
            .expect("the joint is spawned")
            .1
    }

    // --- Spec 013 T003: the parts that are really drawn (research R3) ---

    /// The bat is round, so it is measured by the boxes it is inside (spec 012 T003).
    #[test]
    fn the_drawn_bat_is_inside_the_boxes_it_is_measured_by() {
        let bat: Vec<_> = drawn::parts_of(FigureKind::Batter)
            .iter()
            .filter(|part| part.joint == Joint::Grip && part.finish.color != BATTING_GLOVE_COLOR)
            .map(|part| &part.points)
            .collect();
        assert_eq!(bat.len(), 2, "the grip part and the body");
        for &point in bat.iter().copied().flatten() {
            let inside = bat_boxes().iter().any(|&(size, at)| {
                let limit = size * 0.5 + Vec3::splat(1e-6);
                (point - at).abs().cmple(limit).all()
            });
            assert!(inside, "outside the bat's boxes: {point}");
        }
        let across = |points: &[Vec3]| points.iter().map(|p| p.xy().length()).fold(0.0, f32::max);
        assert!(
            bat.iter()
                .all(|part| part.len() > 24 && across(part) > 0.02)
        );
    }

    #[test]
    fn the_drawn_pitcher_follows_the_rule_clock_and_freezes_while_paused() {
        use crate::game::PauseRequested;
        let mut app = app_with_figures();
        for _ in 0..70 {
            app.world_mut().run_schedule(FixedUpdate);
        }
        app.update();
        let expected = pitcher_pose(70.0);
        let poses = app.world().resource::<FigurePoses>().clone();
        assert_eq!(poses.get(FigureKind::Pitcher).pose, expected);
        let elbow = drawn_joint(&mut app, FigureKind::Pitcher, Joint::ElbowR);
        assert_eq!(elbow.rotation, expected.rotation(Joint::ElbowR));

        app.world_mut().write_message(PauseRequested);
        app.update();
        for _ in 0..200 {
            app.world_mut().run_schedule(FixedUpdate);
            app.update();
        }
        assert_eq!(
            drawn_joint(&mut app, FigureKind::Pitcher, Joint::ElbowR),
            elbow,
            "frozen while paused"
        );
        assert_eq!(
            app.world().resource::<FigurePoses>().pitcher_ball,
            poses.pitcher_ball
        );
    }

    // --- T017: the batter's contact solve ---

    use crate::app::{PITCH_IDEAL_CONTACT_STEP, PITCH_WINDOW_END, PITCH_WINDOW_START, new_pitch};
    use crate::game::hitting::IDEAL_BAND_STEPS;

    /// One ball radius, of the smaller of the two views' (contracts/figures.md, SC-003).
    const BALL_RADIUS: f32 = crate::presentation::plate_view::PLATE_VIEW_BALL_RADIUS;

    /// The pitched ball `step` steps after the launch.
    fn pitched_ball(step: u64) -> Vec3 {
        new_pitch(0).position_at(step)
    }

    fn window() -> std::ops::RangeInclusive<u64> {
        PITCH_WINDOW_START..=PITCH_WINDOW_END
    }

    fn in_ideal_band(step: u64) -> bool {
        (step as i64 - PITCH_IDEAL_CONTACT_STEP as i64).abs() <= IDEAL_BAND_STEPS
    }

    /// Where the bat meets the ball for a swing at `step`: where the ball is, or out front at the
    /// bat's reach for a very early hit.
    fn met_ball(step: u64) -> Vec3 {
        let pitch = new_pitch(0);
        pitch.position_at(crate::app::meet_contact_step(&pitch, step))
    }

    #[test]
    fn the_bat_meets_the_ball_at_every_contact_step() {
        let anchor = FigureKind::Batter.anchor();
        assert_eq!(window().count(), 31);
        for step in window() {
            let ball = met_ball(step);
            let contact = batter_contact_pose(ball);
            assert_limbs_reach(
                FigureKind::Batter,
                &contact.pose,
                &format!("contact {step}"),
            );
            let joints = forward_kinematics(anchor, &contact.pose);
            let on_bat = bat_point_nearest(&joints, ball);
            assert!(
                on_bat.distance(ball) <= BALL_RADIUS,
                "step {step}: bat {on_bat} vs ball {ball} ({})",
                on_bat.distance(ball)
            );
        }
    }

    #[test]
    fn only_very_early_hits_wait_for_the_ball_and_never_long() {
        use crate::game::pitching::{Difficulty, Location, PitchPlan, PitchType};
        for difficulty in Difficulty::ALL {
            let plan = PitchPlan {
                kind: PitchType::FourSeam,
                location: Location::new(0.0, 0.0).expect("finite"),
            };
            let pitch = Pitch::new(1, difficulty, plan);
            let ideal = pitch.ideal_contact_step();
            for step in pitch.valid_window() {
                // The pitch comes in faster from further back, so an early swing's ball is further
                // out than in v0.7.0 (spec 014): up to a tenth of a second for the earliest.
                let wait = crate::app::meet_contact_step(&pitch, step) - step;
                let most = match step {
                    step if step + 3 >= ideal => 0,
                    step if step + IDEAL_BAND_STEPS as u64 >= ideal => 3,
                    _ => 12,
                };
                assert!(wait <= most, "{difficulty:?}, step {step}: waits {wait}");
            }
            let start = *pitch.valid_window().start();
            let wait = crate::app::meet_contact_step(&pitch, start) - start;
            assert!(wait > 0, "the window's start is beyond the bat's reach");
        }
    }

    #[test]
    fn there_is_no_lunge_inside_the_ideal_band() {
        for step in window().filter(|&step| in_ideal_band(step)) {
            let contact = batter_contact_pose(met_ball(step));
            let stride = contact.pose.root.x;
            assert!(
                (NATURAL_STRIDE_MIN..=NATURAL_STRIDE_MAX).contains(&stride),
                "step {step}: root offset {stride} is a lunge"
            );
            assert!(contact.bat_angle.abs() < MAX_BAT_ANGLE, "step {step}");
        }
    }

    #[test]
    fn out_front_the_batter_stays_in_the_box_and_late_it_leans_back() {
        use crate::presentation::stadium::{BATTERS_BOX_CENTER, BATTERS_BOX_SIZE};
        let anchor = FigureKind::Batter.anchor();
        let box_front = BATTERS_BOX_CENTER.z + BATTERS_BOX_SIZE.y * 0.5;
        let mut previous_root = f32::INFINITY;
        for step in window() {
            let contact = batter_contact_pose(met_ball(step));
            assert!(
                contact.bat_angle.abs() <= MAX_BAT_ANGLE + EPSILON,
                "step {step}: {}",
                contact.bat_angle.to_degrees()
            );
            let root = contact.pose.root.x;
            assert!(
                root <= previous_root + EPSILON,
                "step {step}: later contact never moves the body forward"
            );
            previous_root = root;
            if step <= PITCH_IDEAL_CONTACT_STEP {
                assert!(
                    root <= NATURAL_STRIDE_MAX + EPSILON,
                    "step {step}: no lunge"
                );
                let joints = forward_kinematics(anchor, &contact.pose);
                for side in Side::BOTH {
                    let toe = ankle_position(&joints, side).z + FOOT_SIZE.z * 0.5;
                    assert!(
                        toe <= box_front,
                        "step {step}: {side:?} foot out of the box"
                    );
                }
            }
        }
        let early = batter_contact_pose(met_ball(PITCH_WINDOW_START));
        let late = batter_contact_pose(met_ball(PITCH_WINDOW_END));
        // The bat's length sets how far round it goes (spec 009 research R2). Out front the ball
        // is met on the first step it comes within reach, so the bat is within a step of that.
        let turn = |ball: Vec3| most_turn(BATTER_SPINE_OFF_PITCH_LINE, ball.y);
        let reached = met_ball(PITCH_WINDOW_START);
        assert!(turn(reached) < MAX_BAT_ANGLE);
        assert!(early.bat_angle <= turn(reached) + EPSILON);
        let pitch = new_pitch(0);
        let first = crate::app::meet_contact_step(&pitch, PITCH_WINDOW_START);
        let before = pitch.position_at(first - 1);
        assert!(
            (batter_contact_pose(before).bat_angle - turn(before)).abs() < EPSILON,
            "a step earlier the ball is past the bat's full reach"
        );
        let deepest = met_ball(PITCH_WINDOW_END);
        assert!((late.bat_angle + turn(deepest)).abs() < EPSILON);
        assert!(late.pose.root.x < -1.3, "lean back {}", late.pose.root.x);
    }

    #[test]
    fn early_contact_pulls_and_late_contact_goes_the_other_way() {
        for step in window() {
            let angle = batter_contact_pose(met_ball(step)).bat_angle;
            match step.cmp(&PITCH_IDEAL_CONTACT_STEP) {
                std::cmp::Ordering::Less => assert!(angle > 0.0, "early {step}: {angle}"),
                std::cmp::Ordering::Greater => assert!(angle < 0.0, "late {step}: {angle}"),
                std::cmp::Ordering::Equal => assert!(angle.abs() < 1e-3, "ideal: {angle}"),
            }
        }
    }

    #[test]
    fn a_miss_swings_square_and_well_clear_of_the_ball() {
        let anchor = FigureKind::Batter.anchor();
        let square = batter_miss_pose();
        assert!(square.bat_angle.abs() < 1e-3);
        assert_limbs_reach(FigureKind::Batter, &square.pose, "miss");
        let joints = forward_kinematics(anchor, &square.pose);
        let misses = (0..PITCH_WINDOW_START).chain(PITCH_WINDOW_END + 1..=PITCH_WINDOW_END + 60);
        for step in misses {
            let ball = pitched_ball(step);
            let gap = bat_point_nearest(&joints, ball).distance(ball);
            assert!(
                gap >= 1.0,
                "step {step}: the bat passes {gap} from the ball"
            );
        }
    }

    // --- Spec 008 T020: the batter meets every strike ---

    use crate::app::{meet_contact_step, met_point};
    use crate::game::pitch::Pitch;
    use crate::game::pitching::{Difficulty, Location, PitchPlan, PitchType, places_outside};

    /// Starter's fastball and every type in Hard, over the strike zone, its edges and corners
    /// included.
    fn strikes() -> impl Iterator<Item = Pitch> {
        let hard = PitchType::ALL.map(|kind| (Difficulty::Hard, kind));
        [(Difficulty::Starter, PitchType::FourSeam)]
            .into_iter()
            .chain(hard)
            .flat_map(|(difficulty, kind)| {
                (-4..=4).flat_map(move |u| {
                    (-4..=4).map(move |v| {
                        let location = Location::new(u as f32 / 4.0, v as f32 / 4.0);
                        let location = location.expect("finite");
                        Pitch::new(1, difficulty, PitchPlan { kind, location })
                    })
                })
            })
    }

    /// Recorded when spec 009 moved the batter off the plate, the one change it allows (SC-006);
    /// before that, from the code before the batter leaned. Recorded again for spec 014, whose faster
    /// pitch is met further out by an early swing; at the ideal moment nothing moved.
    #[test]
    fn a_middle_pitch_keeps_todays_contact_poses() {
        let mut hash = 0xCBF2_9CE4_8422_2325_u64;
        for step in window() {
            let contact = batter_contact_pose(met_ball(step));
            for byte in format!("{contact:?}").bytes() {
                hash ^= u64::from(byte);
                hash = hash.wrapping_mul(0x0100_0000_01B3);
            }
        }
        assert_eq!(
            hash, 0xdbce_2348_a761_14f4,
            "the middle pitch's poses changed: {hash:#x}"
        );
    }

    /// Both feet, whole, are inside the batter's box's lines on the ground.
    fn assert_feet_in_the_box(pose: &Pose, context: &str) {
        use crate::presentation::stadium::{BATTERS_BOX_CENTER, BATTERS_BOX_SIZE};
        let batters_box = Rect::from_center_size(BATTERS_BOX_CENTER.xz(), BATTERS_BOX_SIZE);
        let joints = forward_kinematics(FigureKind::Batter.anchor(), pose);
        for side in Side::BOTH {
            let shin = joints[side.knee().index()];
            let middle = Vec3::new(0.0, -SHIN_LENGTH - ANKLE_HEIGHT * 0.5, 0.05);
            for corner in 0..8 {
                let sign = |bit: usize| if corner >> bit & 1 == 0 { -0.5 } else { 0.5 };
                let offset = FOOT_SIZE * Vec3::new(sign(0), sign(1), sign(2));
                let at = shin.transform_point(middle + offset);
                assert!(
                    batters_box.contains(at.xz()),
                    "{context}: {side:?} foot out of the box at {at}"
                );
            }
        }
    }

    /// Spec 009 FR-004: the box holds the batter's feet while waiting. Swings up to the ideal step
    /// are checked with the strikes and the chases below; past it the batter leans back, and the
    /// back foot may step over the line.
    #[test]
    fn the_waiting_batters_feet_are_inside_the_box() {
        assert_feet_in_the_box(&batter_stance(), "stance");
        for difficulty in Difficulty::ALL {
            let parts = difficulty.load_parts();
            for held in 0..=parts.over_from() + 12 {
                let context = format!("{difficulty:?} load {held}");
                assert_feet_in_the_box(&batter_load_pose(held, parts), &context);
            }
        }
    }

    #[test]
    fn the_bat_meets_every_strike_with_limbs_in_reach_and_feet_planted() {
        let anchor = FigureKind::Batter.anchor();
        for pitch in strikes() {
            let location = pitch.plan().location;
            for step in pitch.valid_window() {
                let offset = step as i64 - pitch.ideal_contact_step() as i64;
                let context = format!("{:?} {location:?} offset {offset}", pitch.plan().kind);
                let ball = met_point(&pitch, meet_contact_step(&pitch, step));
                let contact = batter_contact_pose(ball);
                assert_limbs_reach(FigureKind::Batter, &contact.pose, &context);
                let joints = forward_kinematics(anchor, &contact.pose);
                let gap = bat_point_nearest(&joints, ball).distance(ball);
                if offset.abs() <= IDEAL_BAND_STEPS {
                    assert!(gap <= 0.05, "{context}: the bat is {gap} off");
                } else {
                    assert!(gap <= 0.1, "{context}: the bat is {gap} off");
                }
                // Spec 004's limits: no lunge out of the box, and the feet stay on their lines.
                if step <= pitch.ideal_contact_step() {
                    assert!(
                        contact.pose.root.x <= NATURAL_STRIDE_MAX + 1e-4,
                        "{context}: lunges {}",
                        contact.pose.root.x
                    );
                    assert_feet_in_the_box(&contact.pose, &context);
                }
                for (foot, stance) in contact.pose.feet.iter().zip(BATTER_STANCE_FEET) {
                    assert_eq!((foot.y, foot.z), (stance.y, stance.z), "{context}");
                }
                for since in 1..=BATTER_FOLLOW_THROUGH_STEPS {
                    let pose = batter_follow_through(&contact, since as f32);
                    let context = format!("{context}, {since} steps on");
                    assert_limbs_reach(FigureKind::Batter, &pose, &context);
                }
            }
        }
    }

    #[test]
    fn the_batter_leans_with_the_pitch_and_crouches_for_low_contact() {
        let root = |x: f32, y: f32| {
            let point = Vec3::new(x, y, PITCH_CONTACT_POSITION.z);
            batter_contact_pose(point).pose.root
        };
        let middle = root(0.0, 1.1);
        assert_eq!(middle.z, 0.0);
        // Figure-local +Z is toward the plate: out to an outer pitch, back from an inner one.
        assert!((root(-0.3, 1.1).z - 0.3).abs() < 1e-6);
        assert!((root(0.15, 1.1).z + 0.15).abs() < 1e-6);
        assert_eq!(root(-0.9, 1.1).z, LEAN_OUT_MAX);
        assert_eq!(root(0.9, 1.1).z, -LEAN_IN_MAX);
        assert_eq!(
            root(0.0, LOW_CROUCH_FROM).y,
            middle.y,
            "no crouch from there up"
        );
        assert_eq!(root(0.0, 1.5).y, middle.y);
        let lowest = root(0.0, crate::app::CONTACT_HEIGHT_MIN).y;
        assert!((lowest - (middle.y - LOW_CROUCH_MAX)).abs() < 1e-6);
        assert_eq!(root(0.0, 0.2).y, lowest, "and no lower");
    }

    // --- Spec 008 T058, T064: pitches outside the zone ---

    /// Every pitch Hard throws outside the zone.
    fn chased_pitches() -> impl Iterator<Item = Pitch> {
        PitchType::ALL.into_iter().flat_map(|kind| {
            places_outside(kind)
                .into_iter()
                .map(move |location| Pitch::new(1, Difficulty::Hard, PitchPlan { kind, location }))
        })
    }

    #[test]
    fn the_bat_reaches_every_chased_pitch_it_hits() {
        let anchor = FigureKind::Batter.anchor();
        for pitch in chased_pitches() {
            for step in pitch.valid_window() {
                let offset = step as i64 - pitch.ideal_contact_step() as i64;
                let context = format!("{:?} offset {offset}", pitch.plan());
                let ball = met_point(&pitch, meet_contact_step(&pitch, step));
                let contact = batter_contact_pose(ball);
                assert_limbs_reach(FigureKind::Batter, &contact.pose, &context);
                let lean = contact.pose.root.z;
                assert!((-LEAN_IN_MAX..=LEAN_OUT_MAX).contains(&lean), "{context}");
                let joints = forward_kinematics(anchor, &contact.pose);
                let gap = bat_point_nearest(&joints, ball).distance(ball);
                assert!(gap <= 0.25, "{context}: the bat is {gap} off");
                if offset <= 0 {
                    assert_feet_in_the_box(&contact.pose, &context);
                }
                for since in 1..=BATTER_FOLLOW_THROUGH_STEPS {
                    let pose = batter_follow_through(&contact, since as f32);
                    assert_limbs_reach(FigureKind::Batter, &pose, &context);
                }
            }
        }
    }

    /// A missed chase can be timed well, so the ball may be right at the bat: the swing goes over or
    /// under it, and the bat stays clear until it is up over the shoulder.
    #[test]
    fn a_missed_chase_swings_visibly_clear_of_the_ball() {
        let anchor = FigureKind::Batter.anchor();
        for pitch in chased_pitches() {
            for step in pitch.valid_window() {
                let offset = step as i64 - pitch.ideal_contact_step() as i64;
                let context = format!("{:?} offset {offset}", pitch.plan());
                let cue = ContactCue {
                    step,
                    meet_step: step,
                    point: crate::app::carried_pitch_position(&pitch, step),
                    kind: ContactKind::MissedChase,
                    load_held: 0,
                };
                for since in 0..=BATTER_FOLLOW_THROUGH_STEPS {
                    let pose = BatterSwing::new(cue, step + since).pose();
                    let context = format!("{context}, {since} steps on");
                    assert_limbs_reach(FigureKind::Batter, &pose, &context);
                    if since > 12 {
                        continue;
                    }
                    let joints = forward_kinematics(anchor, &pose);
                    let ball = crate::app::carried_pitch_position(&pitch, step + since);
                    let gap = bat_point_nearest(&joints, ball).distance(ball);
                    assert!(
                        gap >= MISS_CLEARANCE - 1e-3,
                        "{context}: {gap} from the ball"
                    );
                }
            }
        }
    }

    /// FR-013: the stance, the load and a miss are the same whatever was thrown.
    #[test]
    fn the_batter_shows_nothing_of_the_location_before_the_bat_meets_the_ball() {
        use crate::app::{PitchScript, READY_DWELL_STEPS};
        let mut apps = [0.5, -0.5].map(|u| {
            let mut app = app_with_figures();
            app.insert_resource(PitchScript(vec![PitchPlan {
                kind: PitchType::FourSeam,
                location: Location::new(u, 0.0).expect("finite"),
            }]));
            app
        });
        for step in 0..READY_DWELL_STEPS + PITCH_IDEAL_CONTACT_STEP {
            for app in &mut apps {
                step_and_draw(app, 1);
            }
            let [inner, outer] = [0, 1].map(|app: usize| drawn_batter(&apps[app]));
            assert_eq!(inner, outer, "step {step}");
        }
        let anchor = FigureKind::Batter.anchor();
        let joints = forward_kinematics(anchor, &batter_miss_pose().pose);
        for pitch in strikes().chain(chased_pitches()) {
            let window = pitch.valid_window();
            for step in (0..*window.start()).chain(window.end() + 1..=pitch.let_go_step()) {
                let ball = crate::app::carried_pitch_position(&pitch, step);
                let gap = bat_point_nearest(&joints, ball).distance(ball);
                assert!(gap >= 1.0, "a miss passes {gap} from the ball at {step}");
            }
        }
    }

    /// The closest the bat's centerline comes to the head's center.
    fn bat_to_head(joints: &[Transform; Joint::COUNT]) -> f32 {
        let head = joints[Joint::Neck.index()].transform_point(HEAD_CENTER);
        bat_point_nearest(joints, head).distance(head)
    }

    #[test]
    fn the_follow_through_wraps_the_bat_behind_the_head_and_holds_the_finish() {
        let clear = HEAD_SIZE * 0.5 + BAT_BARREL_THICKNESS * 0.5;
        for step in [
            PITCH_WINDOW_START,
            66,
            PITCH_IDEAL_CONTACT_STEP,
            79,
            PITCH_WINDOW_END,
        ] {
            let contact = batter_contact_pose(met_ball(step));
            assert_eq!(batter_follow_through(&contact, 0.0), contact.pose);
            for since in 1..=BATTER_FOLLOW_THROUGH_STEPS + 4 {
                let pose = batter_follow_through(&contact, since as f32);
                let context = format!("contact {step}, {since} steps on");
                assert_limbs_reach(FigureKind::Batter, &pose, &context);
                assert_eq!(pose.root, contact.pose.root, "{context}: no hop");
                let joints = forward_kinematics(Transform::IDENTITY, &pose);
                assert!(
                    bat_to_head(&joints) >= clear,
                    "{context}: the bat hits the head"
                );
            }
            let finish = batter_follow_through(&contact, BATTER_FOLLOW_THROUGH_STEPS as f32);
            assert_eq!(
                batter_follow_through(&contact, 500.0),
                finish,
                "the finish holds"
            );
            // The finish: hands up by the front shoulder, the bat's end behind the head.
            let joints = forward_kinematics(Transform::IDENTITY, &finish);
            let spine = joints[Joint::Spine.index()];
            let local = |point: Vec3| spine.rotation.inverse() * (point - spine.translation);
            let knob = local(bat_point(&joints, 0.0));
            let end = local(bat_point(&joints, BAT_LENGTH));
            assert!(
                knob.y > SHOULDER_OFFSET.y && knob.x > 0.0,
                "hands high, front side"
            );
            assert!(end.z < 0.0, "the bat wraps behind");
            let chest = spine.rotation * Vec3::Z;
            assert!(chest.x > 0.9, "square to the pitcher: {chest}");
        }
    }

    // --- T018: the load pose follows the gauge ---

    /// How far `pose`'s grip has gone from `from`'s toward `to`'s, 0 to 1.
    fn grip_progress(pose: &Pose, from: &Pose, to: &Pose) -> f32 {
        let span = to.grip - from.grip;
        (pose.grip - from.grip).dot(span) / span.length_squared()
    }

    #[test]
    fn the_load_pose_changes_stage_on_the_same_step_as_the_gauge() {
        let (stance, coil) = (batter_stance(), batter_coil());
        assert_ne!(stance, coil);
        for difficulty in Difficulty::ALL {
            let parts = difficulty.load_parts();
            let mut previous = 0.0;
            for held in 0..=130 {
                let pose = batter_load_pose(held, parts);
                let context = format!("{difficulty:?} held {held}");
                assert_limbs_reach(FigureKind::Batter, &pose, &context);
                let progress = match LoadState::from_held(held, parts) {
                    LoadState::None => {
                        assert_eq!(pose, stance, "{context}: stance before the load");
                        0.0
                    }
                    LoadState::Tap { .. } => {
                        assert!(pose != stance && pose != coil, "{context}: tap");
                        let progress = grip_progress(&pose, &stance, &coil);
                        assert!(progress > previous, "{context}: the pose keeps moving");
                        progress
                    }
                    LoadState::Perfect | LoadState::Over => {
                        assert_eq!(pose, coil, "{context}: perfect and over hold the coil");
                        1.0
                    }
                };
                assert!(progress >= previous, "{context}: the pose never goes back");
                previous = progress;
            }
            assert_eq!(
                batter_load_pose(parts.perfect_from(), parts),
                coil,
                "{difficulty:?}: perfect on the gauge's step"
            );
            assert_ne!(batter_load_pose(parts.perfect_from() - 1, parts), coil);
            assert_eq!(
                batter_load_pose(parts.over_from(), parts),
                coil,
                "{difficulty:?}: over keeps the coil"
            );
            assert_eq!(batter_load_pose(10_000, parts), coil, "over never sags");
        }
    }

    #[test]
    fn the_stance_holds_the_bat_up_toward_the_pitcher_with_the_back_elbow_out() {
        let clear = HEAD_SIZE * 0.5 + BAT_HANDLE_THICKNESS * 0.5;
        for held in 0..=130 {
            let pose = batter_load_pose(held, Difficulty::Starter.load_parts());
            let joints = forward_kinematics(Transform::IDENTITY, &pose);
            let context = format!("held {held}");
            assert!(
                bat_to_head(&joints) >= clear,
                "{context}: the bat is in the head"
            );
            let (knob, end) = (bat_point(&joints, 0.0), bat_point(&joints, BAT_LENGTH));
            assert!(end.y > knob.y + 0.7, "{context}: the bat is up");
            assert!(
                end.x > knob.x,
                "{context}: its top leans toward the pitcher"
            );
            let elbow = joints[Joint::ElbowR.index()].translation;
            let shoulder = joints[Joint::ShoulderR.index()].translation;
            let upper_arm = (elbow - shoulder).normalize();
            assert!(upper_arm.y > -0.2, "{context}: the back elbow is up");
            assert!(
                upper_arm.x < -0.7,
                "{context}: and cocked back toward the backstop"
            );
            let front = joints[Joint::ShoulderL.index()].translation;
            let bottom_hand = bat_point(&joints, BAT_BOTTOM_HAND);
            assert!(
                front.distance(bottom_hand) < UPPER_ARM_LENGTH + HAND_REACH - 0.03,
                "{context}: the front arm is bent across the chest, not stretched"
            );
        }
    }

    #[test]
    fn letting_go_of_the_load_eases_back_to_the_stance() {
        let mut tracker = BatterLoadTracker::default();
        assert_eq!(tracker.update(None, 10), BatterLoad::Stance);
        assert_eq!(tracker.update(Some(10), 10), BatterLoad::Held { held: 0 });
        assert_eq!(tracker.update(Some(10), 60), BatterLoad::Held { held: 50 });
        assert_eq!(
            tracker.update(None, 61),
            BatterLoad::Released { held: 50, since: 0 }
        );
        assert_eq!(
            tracker.update(None, 64),
            BatterLoad::Released { held: 50, since: 3 }
        );
        assert_eq!(
            tracker.update(None, 61 + LOAD_RELEASE_EASE_STEPS),
            BatterLoad::Stance
        );
        assert_eq!(tracker.update(None, 200), BatterLoad::Stance);
        // A clock that goes back (a restart) drops the ease.
        tracker.update(Some(300), 340);
        tracker.update(None, 341);
        assert_eq!(tracker.update(None, 5), BatterLoad::Stance);

        let parts = Difficulty::Starter.load_parts();
        let held = batter_load_pose(50, parts);
        assert_eq!(
            batter_pose(BatterLoad::Released { held: 50, since: 0 }, parts),
            held
        );
        let halfway = batter_pose(BatterLoad::Released { held: 50, since: 3 }, parts);
        assert_limbs_reach(FigureKind::Batter, &halfway, "easing back");
        let progress = grip_progress(&halfway, &held, &batter_stance());
        assert!(progress > 0.1 && progress < 0.9, "{progress}");
        assert_eq!(
            batter_pose(
                BatterLoad::Released {
                    held: 50,
                    since: LOAD_RELEASE_EASE_STEPS
                },
                parts
            ),
            batter_stance()
        );
    }

    #[test]
    fn the_drawn_batter_follows_the_held_load() {
        use crate::game::state::RoundState;
        use crate::presentation::input::{LoadButtons, LoadControl};
        let mut app = app_with_figures();
        for _ in 0..20 {
            app.world_mut().run_schedule(FixedUpdate);
        }
        let step = app.world().resource::<RuleClock>().step();
        let press = LoadButtons {
            just_pressed: true,
            held: true,
        };
        app.world_mut()
            .resource_mut::<LoadControl>()
            .update(press, RoundState::Ready, step);
        for _ in 0..30 {
            app.world_mut().run_schedule(FixedUpdate);
        }
        app.update();
        let held = app.world().resource::<RuleClock>().step() - step;
        assert_eq!(
            app.world()
                .resource::<FigurePoses>()
                .get(FigureKind::Batter)
                .pose,
            batter_load_pose(held, Difficulty::Starter.load_parts())
        );
    }

    // --- T023, T024: the drawn swing and its streak ---

    fn round_state(app: &App) -> crate::game::state::RoundState {
        app.world().resource::<crate::app::Initialization>().state()
    }

    fn rule_step(app: &App) -> u64 {
        app.world().resource::<RuleClock>().step()
    }

    /// Runs to the pitch and swings `contact_step` steps after the launch, drawing that frame.
    fn swing_in(app: &mut App, contact_step: u64) {
        use crate::game::{SwingRequested, state::RoundState};
        while round_state(app) != RoundState::PitchInFlight {
            app.world_mut().run_schedule(FixedUpdate);
        }
        let swing_step = rule_step(app) + contact_step;
        while rule_step(app) < swing_step {
            app.world_mut().run_schedule(FixedUpdate);
        }
        app.world_mut().write_message(SwingRequested {
            fixed_step: swing_step,
            load_started_step: None,
        });
        app.update();
    }

    fn drawn_batter(app: &App) -> Pose {
        app.world()
            .resource::<FigurePoses>()
            .get(FigureKind::Batter)
            .pose
    }

    fn streak_shown(app: &mut App) -> bool {
        let mut query = app
            .world_mut()
            .query_filtered::<&Visibility, With<SwingStreak>>();
        *query.single(app.world()).expect("one streak") != Visibility::Hidden
    }

    fn reduce_motion(app: &mut App) {
        app.world_mut()
            .resource_mut::<crate::platform::persistence::PlayerSettings>()
            .reduced_motion = Some(true);
    }

    fn step_and_draw(app: &mut App, steps: u64) {
        for _ in 0..steps {
            app.world_mut().run_schedule(FixedUpdate);
        }
        app.update();
    }

    #[test]
    fn the_drawn_batter_snaps_to_its_contact_pose_and_follows_through() {
        use crate::game::state::RoundState;
        let mut app = app_with_figures();
        // Reduced motion keeps the finish still; watching the hit is checked with the reactions.
        reduce_motion(&mut app);
        // Late enough that the ball is within reach at the press.
        let contact_step = PITCH_IDEAL_CONTACT_STEP - 3;
        swing_in(&mut app, contact_step);
        let contact = batter_contact_pose(met_ball(contact_step));
        assert_eq!(
            drawn_batter(&app),
            contact.pose,
            "the first frame after the press"
        );
        assert!(streak_shown(&mut app));

        step_and_draw(&mut app, 5);
        assert_eq!(drawn_batter(&app), batter_follow_through(&contact, 5.0));
        assert!(
            streak_shown(&mut app),
            "the streak lasts {SWING_STREAK_STEPS} steps"
        );
        step_and_draw(&mut app, SWING_STREAK_STEPS - 5);
        assert!(!streak_shown(&mut app), "then it is gone");

        step_and_draw(&mut app, 30);
        let finish = batter_follow_through(&contact, BATTER_FOLLOW_THROUGH_STEPS as f32);
        assert_eq!(drawn_batter(&app), finish, "the finish holds");

        while round_state(&app) != RoundState::Ready {
            app.world_mut().run_schedule(FixedUpdate);
        }
        app.update();
        assert_eq!(
            drawn_batter(&app),
            batter_stance(),
            "back in the stance for the next pitch"
        );
    }

    #[test]
    fn a_drawn_miss_swings_square() {
        let mut app = app_with_figures();
        swing_in(&mut app, 20);
        assert_eq!(drawn_batter(&app), batter_miss_pose().pose);
        step_and_draw(&mut app, 3);
        assert_eq!(
            drawn_batter(&app),
            batter_follow_through(&batter_miss_pose(), 3.0)
        );
    }

    #[test]
    fn the_streak_sweeps_from_behind_the_batter_to_the_bat_and_fades() {
        for step in [
            PITCH_WINDOW_START,
            PITCH_IDEAL_CONTACT_STEP,
            PITCH_WINDOW_END,
        ] {
            let contact = batter_contact_pose(pitched_ball(step));
            let streak = swing_streak(&contact);
            assert!(streak.len() >= 8, "a smooth arc");
            let joints = forward_kinematics(Transform::IDENTITY, &contact.pose);
            let [inner, outer] = *streak.last().unwrap();
            let barrel = bat_point(&joints, BAT_LENGTH * BAT_HANDLE_SHARE);
            assert!(near(inner, barrel, 1e-4));
            assert!(near(outer, bat_point(&joints, BAT_LENGTH), 1e-4));
            let spine = joints[Joint::Spine.index()].translation;
            let out = streak[0][1] - spine;
            let start_heading = out.x.atan2(out.z);
            assert!(
                (start_heading - STREAK_START_ANGLE).abs() < 0.02,
                "step {step}: starts behind the batter at {}",
                start_heading.to_degrees()
            );
        }
        assert_eq!(streak_alpha(0), STREAK_COLOR.alpha());
        assert!(streak_alpha(4) < streak_alpha(3) && streak_alpha(4) > 0.0);
        assert_eq!(streak_alpha(SWING_STREAK_STEPS), 0.0);
    }

    // --- T030: the catcher, reactions, and reduced motion ---

    #[test]
    fn the_catcher_crouches_with_its_glove_behind_the_deepest_contact() {
        let anchor = FigureKind::Catcher.anchor();
        let crouch = catcher_crouch();
        assert_limbs_reach(FigureKind::Catcher, &crouch, "crouch");
        let joints = forward_kinematics(anchor, &crouch);
        let pocket = mitt_pocket(&joints);
        let deepest = pitched_ball(PITCH_WINDOW_END);
        assert!(
            pocket.z < -2.60 && pocket.z < deepest.z,
            "glove at {pocket}"
        );
        assert!(
            near(pocket, catch_point(None), 0.01),
            "the pocket {pocket} is on the catch point {}",
            catch_point(None)
        );
        assert!((catch_point(None).z - crate::app::CATCHER_GLOVE_DEPTH).abs() < EPSILON);
        let pelvis = joints[Joint::Pelvis.index()].translation;
        assert!(pelvis.x.abs() < EPSILON, "on the pitch line");
        assert!((pelvis.z - CATCHER_PELVIS_DEPTH).abs() < EPSILON);
        assert!(pelvis.y < PELVIS_HEIGHT - 0.4, "low in the crouch");
        let head = joints[Joint::Neck.index()].transform_point(HEAD_CENTER);
        assert!(
            head.z < pocket.z,
            "the glove is held out in front of the face"
        );
        for rise in [0.0, 0.25, 0.5, 0.75, 1.0] {
            assert_limbs_reach(
                FigureKind::Catcher,
                &catcher_pose(rise),
                &format!("rise {rise}"),
            );
        }
        let risen = forward_kinematics(anchor, &catcher_risen())[Joint::Pelvis.index()];
        assert!(
            risen.translation.y > pelvis.y + 0.4,
            "stands up to watch a hit"
        );
    }

    /// The catcher's mitt's eight corners (figure-local) for `pose`.
    fn mitt_corners(pose: &Pose) -> Vec<Vec3> {
        let elbow = forward_kinematics(Transform::IDENTITY, pose)[Joint::ElbowL.index()];
        let half = CATCHER_MITT_SIZE * 0.5;
        let mut corners = Vec::new();
        for x in [-1.0, 1.0] {
            for y in [-1.0, 1.0] {
                for z in [-1.0, 1.0] {
                    corners.push(
                        elbow.transform_point(CATCHER_MITT_CENTER + half * Vec3::new(x, y, z)),
                    );
                }
            }
        }
        corners
    }

    /// Whether `point` (figure-local) is inside a box of `size` centered at `center` in `joint`'s
    /// frame, grown by `margin`.
    fn inside_part(
        pose: &Pose,
        joint: Joint,
        center: Vec3,
        size: Vec3,
        point: Vec3,
        margin: f32,
    ) -> bool {
        let frame = forward_kinematics(Transform::IDENTITY, pose)[joint.index()];
        let local = frame.rotation.inverse() * (point - frame.translation) - center;
        (local.abs() - size * 0.5).max_element() < margin
    }

    #[test]
    fn the_catchers_mitt_is_held_clear_of_its_body_facing_the_pitcher() {
        const CLEARANCE: f32 = 0.03;
        for rise in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let joints = forward_kinematics(Transform::IDENTITY, &catcher_pose(rise));
            let near = mitt_is_near(&joints, CLEARANCE);
            assert!(near.is_none(), "rise {rise}: the mitt is at {near:?}");
        }
        let crouch = catcher_crouch();
        let elbow =
            forward_kinematics(FigureKind::Catcher.anchor(), &crouch)[Joint::ElbowL.index()];
        let face = elbow.rotation * Vec3::NEG_Y;
        assert!(face.z > 0.7, "the mitt's face looks at the pitcher: {face}");
        // The caught ball sits in front of the mitt, clear of the chest.
        let ball = catch_point(None) - FigureKind::Catcher.anchor().translation;
        let joints = forward_kinematics(Transform::IDENTITY, &crouch);
        let spine = joints[Joint::Spine.index()].to_matrix().inverse();
        for part in drawn::parts_of(FigureKind::Catcher) {
            let chest = part.joint == Joint::Spine;
            assert!(!chest || !part.reaches(spine.transform_point3(ball), 0.14));
        }
    }

    // --- Spec 008 T012: the mitt goes to the pitch thrown ---

    #[test]
    fn the_mitt_waits_in_the_middle_then_meets_the_pitch_at_the_glove() {
        let posed = |passed: Option<Pitch>, since: u64| {
            let cues = FigureCues {
                pause_started_step: Some(0),
                release_step: Some(RELEASE_STEP),
                contact: None,
                passed,
            };
            let inputs = FigureInputs {
                step: RELEASE_STEP + since,
                reduced_motion: true,
                ..FigureInputs::default()
            };
            pose_figures(&FigurePoses::default(), &cues, &inputs)
        };
        let middle = catch_point(None);
        let spots = [-1.0, -0.5, 0.0, 0.5, 1.0];
        let strikes = spots.iter().flat_map(|&u| {
            spots.map(|v| {
                let location = Location::new(u, v).unwrap();
                let kind = PitchType::FourSeam;
                Pitch::new(1, Difficulty::Starter, PitchPlan { kind, location })
            })
        });
        // T058: the places Hard misses the zone as well, the lowest far below it.
        for pitch in strikes.chain(chased_pitches()) {
            let context = format!("{:?}", pitch.plan());
            let catch = catch_point(Some(&pitch));

            // Nothing is published before the plate, so the crouch is the waiting one.
            let mut previous = posed(None, pitch.plate_step());
            let waiting = previous.get(FigureKind::Catcher).pose;
            assert_eq!(waiting, catcher_crouch(), "{context}");
            let caught = (pitch.plate_step()..)
                .find(|&step| pitch.position_at(step).z <= catch.z)
                .unwrap();
            for since in pitch.plate_step() + 1..=caught + 1 {
                let poses = posed(Some(pitch), since);
                let moved = poses.catcher_ball.distance(previous.catcher_ball);
                // Only a pitch outside the zone takes the glove further.
                let most = if pitch.plan().location.is_strike() {
                    0.05
                } else {
                    0.1
                };
                assert!(moved < most, "{context}: jumps {moved} at {since}");
                let pose = poses.get(FigureKind::Catcher).pose;
                let hips = PELVIS_HEIGHT + pose.root.y;
                assert!(hips >= CATCHER_HIPS_MIN - 1e-4, "{context}: hips at {hips}");
                assert_limbs_reach(FigureKind::Catcher, &pose, &context);
                previous = poses;
            }
            let held = posed(Some(pitch), caught + 60);
            let pose = held.get(FigureKind::Catcher).pose;
            assert_eq!(pose, previous.get(FigureKind::Catcher).pose, "held still");
            assert!(
                near(held.catcher_ball, catch, 0.01),
                "{context}: the mitt is at {}, the ball at {catch}",
                held.catcher_ball
            );
            for corner in mitt_corners(&pose) {
                let torso = Vec3::Y * TORSO_SIZE.y * 0.5;
                assert!(
                    !inside_part(&pose, Joint::Spine, torso, TORSO_SIZE, corner, 0.0)
                        && !inside_part(
                            &pose,
                            Joint::Neck,
                            HEAD_CENTER,
                            Vec3::splat(HEAD_SIZE),
                            corner,
                            0.0
                        ),
                    "{context}: the mitt is in the body at {corner}"
                );
            }
            if pitch.plan() == PitchPlan::MIDDLE_FASTBALL {
                assert_eq!(catch, middle);
                assert_eq!(pose, waiting, "a middle pitch moves nothing");
            }
        }
    }

    #[test]
    fn reaction_turns_point_the_right_way_and_stop_at_the_cap() {
        let turn_of = |degrees: f32| Quat::from_rotation_y(degrees.to_radians()) * Vec3::Z;
        for degrees in [-170.0_f32, -90.0, -30.0, 0.0, 30.0, 90.0, 170.0] {
            let angle = reaction_turn(Vec3::Z, turn_of(degrees), PI);
            assert!((angle.to_degrees() - degrees).abs() < 1e-3, "{degrees}°");
            let capped = reaction_turn(Vec3::Z, turn_of(degrees), MAX_REACTION_TURN);
            assert!(capped.abs() <= MAX_REACTION_TURN + EPSILON);
        }
        assert_eq!(
            reaction_turn(Vec3::Z, Vec3::Y, PI),
            0.0,
            "no horizontal direction"
        );
    }

    /// A ball coming down `feet` from home at `spray_deg` (positive toward +X), in the scene.
    fn landing_at(spray_deg: f32, feet: f32) -> Vec3 {
        let spray = spray_deg.to_radians();
        crate::presentation::animation::flight_scene_position(
            Vec3::new(spray.sin(), 0.0, spray.cos()) * feet - CONTACT_ORIGIN_FEET,
        )
    }

    /// Cues for an ideal hit pressed at `press` in a pre-pitch pause that began at step 0.
    fn hit_cues(press: u64) -> FigureCues {
        FigureCues {
            pause_started_step: Some(0),
            release_step: Some(RELEASE_STEP),
            contact: Some(ContactCue {
                step: press,
                meet_step: press,
                point: pitched_ball(PITCH_IDEAL_CONTACT_STEP),
                kind: ContactKind::Contact,
                load_held: 0,
            }),
            passed: None,
        }
    }

    /// Poses every frame from the press to `step`, as the drawing does.
    fn posed_through(cues: &FigureCues, inputs: FigureInputs, from: u64) -> FigurePoses {
        let mut poses = FigurePoses::default();
        for step in from..=inputs.step {
            poses = pose_figures(&poses, cues, &FigureInputs { step, ..inputs });
        }
        poses
    }

    fn facing_change(poses: &FigurePoses, kind: FigureKind) -> f32 {
        let base = kind.anchor().rotation * Vec3::Z;
        let now = poses.get(kind).anchor.rotation * Vec3::Z;
        reaction_turn(base, now, PI).abs()
    }

    #[test]
    fn after_a_hit_the_pitcher_turns_at_most_150_degrees_and_the_others_react() {
        let press = RELEASE_STEP + PITCH_IDEAL_CONTACT_STEP;
        let cues = hit_cues(press);
        let done = press + BATTER_FOLLOW_THROUGH_STEPS + 2 * REACTION_TURN_STEPS;
        for spray in [-50.0_f32, -30.0, 0.0, 30.0, 50.0] {
            for feet in [40.0, 150.0, 400.0] {
                let landing = landing_at(spray, feet);
                let inputs = FigureInputs {
                    step: done,
                    hit_landing: Some(landing),
                    ..default()
                };
                let poses = posed_through(&cues, inputs, press);
                let context = format!("{spray}° {feet} ft");
                let pitcher_turn = facing_change(&poses, FigureKind::Pitcher);
                assert!(
                    pitcher_turn <= MAX_REACTION_TURN + EPSILON,
                    "{context}: the pitcher turns {}°",
                    pitcher_turn.to_degrees()
                );
                // Past the pitcher by the field's scale, not the pitch's (spec 014 research R4).
                if landing.z > pitcher_anchor().translation.z {
                    assert!(
                        pitcher_turn > 0.5,
                        "{context}: the pitcher turns to follow it"
                    );
                } else if spray == 0.0 {
                    assert!(
                        pitcher_turn < 15.0_f32.to_radians(),
                        "{context}: already about facing a ball in front"
                    );
                }
                let pitcher = poses.get(FigureKind::Pitcher);
                let pelvis = forward_kinematics(pitcher.anchor, &pitcher.pose)
                    [Joint::Pelvis.index()]
                .translation;
                let before = forward_kinematics(pitcher_anchor(), &pitcher.pose)
                    [Joint::Pelvis.index()]
                .translation;
                assert!(near(pelvis, before, 1e-3), "{context}: turns in place");

                let catcher = poses.get(FigureKind::Catcher);
                assert_limbs_reach(FigureKind::Catcher, &catcher.pose, &context);
                let risen = forward_kinematics(catcher.anchor, &catcher.pose);
                assert!(
                    risen[Joint::Pelvis.index()].translation.y
                        > forward_kinematics(catcher.anchor, &catcher_crouch())
                            [Joint::Pelvis.index()]
                        .translation
                        .y + 0.3,
                    "{context}: the catcher rises"
                );

                let batter = poses.get(FigureKind::Batter);
                assert_limbs_reach(FigureKind::Batter, &batter.pose, &context);
                let finish = poses.swing.unwrap().pose();
                let head_gap = |pose: &Pose| {
                    let head = forward_kinematics(batter.anchor, pose)[Joint::Neck.index()];
                    reaction_turn(head.rotation * Vec3::Z, landing - head.translation, PI).abs()
                };
                assert!(
                    head_gap(&batter.pose) < head_gap(&finish) - 0.05 || head_gap(&finish) < 0.05,
                    "{context}: the batter turns to watch it"
                );
            }
        }
    }

    #[test]
    fn reduced_motion_drops_the_bob_and_reactions_but_keeps_the_timing_motion() {
        let calm = |step, load, hit_landing| FigureInputs {
            step,
            load,
            difficulty: Difficulty::Starter,
            hit_landing,
            reduced_motion: true,
            ..default()
        };
        let lively = |inputs: FigureInputs| FigureInputs {
            reduced_motion: false,
            ..inputs
        };
        let cues = FigureCues {
            pause_started_step: Some(0),
            release_step: Some(RELEASE_STEP),
            contact: None,
            passed: None,
        };

        // The windup and release play in full either way, the same every pitch.
        for step in 0..=RELEASE_STEP + PITCHER_FOLLOW_THROUGH_STEPS {
            for inputs in [
                calm(step, BatterLoad::Stance, None),
                lively(calm(step, BatterLoad::Stance, None)),
            ] {
                let poses = pose_figures(&FigurePoses::default(), &cues, &inputs);
                assert_eq!(
                    poses.get(FigureKind::Pitcher).pose,
                    pitcher_pose(step as f32)
                );
                assert_eq!(poses.get(FigureKind::Pitcher).anchor, pitcher_anchor());
            }
        }

        // The load pose follows the gauge either way, in every mode.
        for difficulty in Difficulty::ALL {
            let parts = difficulty.load_parts();
            for held in [0, 20, parts.perfect_from(), parts.over_from() + 5] {
                let load = BatterLoad::Held { held };
                for inputs in [calm(160, load, None), lively(calm(160, load, None))] {
                    let inputs = FigureInputs {
                        difficulty,
                        ..inputs
                    };
                    let poses = pose_figures(&FigurePoses::default(), &cues, &inputs);
                    assert_eq!(
                        poses.get(FigureKind::Batter).pose,
                        batter_load_pose(held, parts)
                    );
                }
            }
        }

        // The idle bob: only with motion.
        let idle = (0.5 / IDLE_BOB_HZ * crate::app::FIXED_UPDATE_HZ as f32 * 0.5) as u64;
        let still = pose_figures(
            &FigurePoses::default(),
            &cues,
            &calm(idle, BatterLoad::Stance, None),
        );
        assert_eq!(still.get(FigureKind::Batter).pose, batter_stance());
        assert_eq!(still.get(FigureKind::Catcher).pose, catcher_crouch());
        assert!(
            near(still.catcher_ball, catch_point(None), 0.01),
            "the catch is still there"
        );
        let bobbing = pose_figures(
            &FigurePoses::default(),
            &cues,
            &lively(calm(idle, BatterLoad::Stance, None)),
        );
        for kind in [FigureKind::Batter, FigureKind::Catcher] {
            let rise = bobbing.get(kind).pose.root.y - still.get(kind).pose.root.y;
            assert!(
                (rise - IDLE_BOB_AMPLITUDE).abs() < 1e-4,
                "{kind:?} bobs {rise} at the top of the breath"
            );
            assert_limbs_reach(kind, &bobbing.get(kind).pose, "bobbing");
        }
        assert!(
            near(
                bobbing.catcher_ball,
                catch_point(None),
                IDLE_BOB_AMPLITUDE + 0.01
            ),
            "the glove barely moves"
        );

        // A hit: the swing plays either way; the reactions only with motion.
        let press = RELEASE_STEP + PITCH_IDEAL_CONTACT_STEP;
        let cues = hit_cues(press);
        let landing = Some(landing_at(20.0, 300.0));
        let done = press + BATTER_FOLLOW_THROUGH_STEPS + 2 * REACTION_TURN_STEPS;
        let at_press = pose_figures(
            &FigurePoses::default(),
            &cues,
            &calm(press, BatterLoad::Stance, landing),
        );
        let contact = batter_contact_pose(pitched_ball(PITCH_IDEAL_CONTACT_STEP));
        assert_eq!(at_press.get(FigureKind::Batter).pose, contact.pose);
        let still = posed_through(&cues, calm(done, BatterLoad::Stance, landing), press);
        assert_eq!(still.get(FigureKind::Pitcher).anchor, pitcher_anchor());
        assert_eq!(
            still.get(FigureKind::Catcher).anchor,
            FigureKind::Catcher.anchor()
        );
        assert_eq!(still.get(FigureKind::Catcher).pose, catcher_crouch());
        assert_eq!(
            still.get(FigureKind::Batter).pose,
            batter_follow_through(&contact, (done - press) as f32),
            "the finish holds"
        );
        let moving = posed_through(
            &cues,
            lively(calm(done, BatterLoad::Stance, landing)),
            press,
        );
        assert!(facing_change(&moving, FigureKind::Pitcher) > 0.5);
        assert!(facing_change(&moving, FigureKind::Catcher) > 0.01);
        assert_ne!(
            moving.get(FigureKind::Batter).pose,
            still.get(FigureKind::Batter).pose
        );
    }

    // --- Spec 005 T009: the catcher is hidden in the plate view ---

    #[test]
    fn the_catcher_is_hidden_in_the_plate_view_and_drawn_in_the_side_view() {
        assert!(!catcher_drawn(CameraView::Plate));
        assert!(catcher_drawn(CameraView::Side));

        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<FigurePoses>()
            .insert_resource(PlayerSettings::default())
            .add_systems(Startup, spawn_figures)
            .add_systems(Update, show_catcher_for_view);
        let shown = |app: &mut App| {
            app.update();
            let world = app.world_mut();
            let mut query = world.query::<(&Figure, &Visibility)>();
            let mut shown: Vec<_> = query
                .iter(world)
                .map(|(figure, visibility)| (figure.0, *visibility != Visibility::Hidden))
                .collect();
            shown.sort_by_key(|(kind, _)| kind.index());
            shown
        };

        let all = |catcher: bool| {
            FigureKind::ALL
                .into_iter()
                .map(|kind| (kind, kind != FigureKind::Catcher || catcher))
                .collect::<Vec<_>>()
        };
        assert_eq!(shown(&mut app), all(false), "the plate view is the default");
        app.world_mut().resource_mut::<PlayerSettings>().camera_view = CameraView::Side;
        assert_eq!(shown(&mut app), all(true), "drawn at once in the side view");
        app.world_mut().resource_mut::<PlayerSettings>().camera_view = CameraView::Plate;
        assert_eq!(shown(&mut app), all(false), "hidden at once again");
    }

    // --- Spec 011 T007: the left-handed batter (contracts/mirror-figures.md) ---

    use crate::game::pitching::{Hand, MatchUp, mirror_point};

    /// The batter's joints in the world for `hand`, posed in right-handed terms.
    fn batter_joints(hand: Hand, pose: &Pose) -> [Transform; Joint::COUNT] {
        FigurePose {
            anchor: FigureKind::Batter.anchor(),
            pose: *pose,
            hand,
        }
        .joints()
    }

    /// Whether `left` is `right` reflected across the pitch line.
    fn assert_reflected(left: Transform, right: Transform, context: &str) {
        let mirror = reflected(right);
        assert!(
            near(left.translation, mirror.translation, 1e-4),
            "{context}: at {} not {}",
            left.translation,
            mirror.translation
        );
        assert_same_turn(left.rotation, mirror.rotation, context);
    }

    /// Whether two rotations turn each axis to within 1e-4 of the same place. Not `angle_between`,
    /// whose `acos` of a dot product near 1 reads float noise as a thousandth of a radian.
    fn assert_same_turn(a: Quat, b: Quat, context: &str) {
        for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
            let apart = (a * axis).distance(b * axis);
            assert!(apart < 1e-4, "{context}: {axis} turned {apart} apart");
        }
    }

    /// A left-handed batter against Starter's pitches and every type in Hard over the zone, each
    /// the mirror of `strikes()`, from a right-handed pitcher.
    fn strikes_to_a_lefty() -> impl Iterator<Item = Pitch> {
        let match_up = MatchUp {
            batter: Hand::Left,
            pitcher: Hand::Right,
        };
        strikes().map(move |pitch| {
            let plan = PitchPlan {
                location: pitch.plan().location.mirrored(),
                ..pitch.plan()
            };
            Pitch::for_match_up(1, pitch_difficulty(&pitch), plan, match_up)
        })
    }

    /// The mode a pitch in `strikes()` or `chased_pitches()` was thrown in, by its speed.
    fn pitch_difficulty(pitch: &Pitch) -> Difficulty {
        Difficulty::ALL
            .into_iter()
            .find(|&difficulty| {
                Pitch::new(1, difficulty, pitch.plan()).plate_step() == pitch.plate_step()
            })
            .expect("a mode")
    }

    fn chases_to_a_lefty() -> impl Iterator<Item = Pitch> {
        let match_up = MatchUp {
            batter: Hand::Left,
            pitcher: Hand::Right,
        };
        chased_pitches().map(move |pitch| {
            let plan = PitchPlan {
                location: pitch.plan().location.mirrored(),
                ..pitch.plan()
            };
            Pitch::for_match_up(1, Difficulty::Hard, plan, match_up)
        })
    }

    /// Both feet inside the left-handed batter's box, the mirror of the right-hander's.
    fn assert_feet_in_the_first_base_box(pose: &Pose, context: &str) {
        use crate::presentation::stadium::{BATTERS_BOX_CENTER, BATTERS_BOX_SIZE};
        let center = mirror_point(BATTERS_BOX_CENTER);
        let batters_box = Rect::from_center_size(center.xz(), BATTERS_BOX_SIZE);
        let joints = batter_joints(Hand::Left, pose);
        for side in Side::BOTH {
            let shin = joints[side.knee().index()];
            let middle = Vec3::new(0.0, -SHIN_LENGTH - ANKLE_HEIGHT * 0.5, 0.05);
            for corner in 0..8 {
                let sign = |bit: usize| if corner >> bit & 1 == 0 { -0.5 } else { 0.5 };
                let offset = FOOT_SIZE * Vec3::new(sign(0), sign(1), sign(2));
                let at = shin.transform_point(middle + offset);
                assert!(
                    batters_box.contains(at.xz()),
                    "{context}: {side:?} foot out of the first-base box at {at}"
                );
            }
        }
    }

    #[test]
    fn a_reflection_mirrors_points_and_keeps_turns_proper() {
        let transform = Transform::from_translation(Vec3::new(1.2, 0.4, -0.3))
            .with_rotation(Quat::from_euler(EulerRot::YXZ, 0.7, -0.3, 0.2));
        let mirror = reflected(transform);
        assert_eq!(reflected(mirror), transform, "a mirror twice is no change");
        for point in [Vec3::ZERO, Vec3::X, Vec3::new(0.3, -0.8, 0.5)] {
            let expected = mirror_point(transform.transform_point(mirror_point(point)));
            assert!(
                near(mirror.transform_point(point), expected, 1e-5),
                "{point}"
            );
        }
        assert!(mirror.rotation.is_normalized());
        let right = FigurePose {
            anchor: FigureKind::Batter.anchor(),
            pose: batter_stance(),
            hand: Hand::Right,
        };
        assert_eq!(
            right.joints(),
            forward_kinematics(right.anchor, &right.pose)
        );
        assert_eq!(
            right.drawn_anchor(),
            right.anchor,
            "a right hand is drawn as posed"
        );
    }

    #[test]
    fn a_left_handed_batter_is_the_reflection_of_a_right_hander_to_the_last_joint() {
        let lefty = MatchUp {
            batter: Hand::Left,
            pitcher: Hand::Right,
        };
        let compare = |right: &FigurePoses, left: &FigurePoses, context: &str| {
            let (right, left) = (right.get(FigureKind::Batter), left.get(FigureKind::Batter));
            assert_eq!(
                (right.hand, left.hand),
                (Hand::Right, Hand::Left),
                "{context}"
            );
            assert_reflected(left.drawn_anchor(), right.drawn_anchor(), context);
            for (joint, (l, r)) in Joint::ALL
                .iter()
                .zip(left.joints().iter().zip(right.joints()))
            {
                assert_reflected(*l, r, &format!("{context}: {joint:?}"));
            }
        };
        // Waiting and loading.
        let cues = FigureCues {
            pause_started_step: Some(0),
            release_step: Some(RELEASE_STEP),
            contact: None,
            passed: None,
        };
        for difficulty in Difficulty::ALL {
            let parts = difficulty.load_parts();
            for load in [0, 20, parts.perfect_from(), parts.over_from() + 5]
                .map(|held| BatterLoad::Held { held })
                .into_iter()
                .chain([BatterLoad::Stance])
            {
                for reduced_motion in [false, true] {
                    let inputs = FigureInputs {
                        step: 97,
                        load,
                        difficulty,
                        reduced_motion,
                        ..default()
                    };
                    let left_inputs = FigureInputs {
                        match_up: lefty,
                        ..inputs
                    };
                    let right = pose_figures(&FigurePoses::default(), &cues, &inputs);
                    let left = pose_figures(&FigurePoses::default(), &cues, &left_inputs);
                    compare(&right, &left, &format!("{difficulty:?} {load:?}"));
                }
            }
        }
        // A hit, from the press through the follow-through to watching it come down, a miss and a
        // missed chase.
        let press = RELEASE_STEP + PITCH_IDEAL_CONTACT_STEP;
        for (contact_step, kind) in [
            (PITCH_WINDOW_START, ContactKind::Contact),
            (PITCH_IDEAL_CONTACT_STEP - 4, ContactKind::Contact),
            (PITCH_IDEAL_CONTACT_STEP, ContactKind::Contact),
            (PITCH_WINDOW_END, ContactKind::Contact),
            (20, ContactKind::Miss),
            (PITCH_IDEAL_CONTACT_STEP, ContactKind::MissedChase),
        ] {
            let right_cues = FigureCues {
                contact: Some(ContactCue {
                    step: press,
                    meet_step: press,
                    point: met_ball(contact_step),
                    kind,
                    load_held: 0,
                }),
                ..hit_cues(press)
            };
            let mut left_cues = right_cues;
            if let Some(cue) = left_cues.contact.as_mut() {
                cue.point = mirror_point(cue.point);
            }
            let landing = landing_at(25.0, 330.0);
            for since in [
                0,
                3,
                BATTER_FOLLOW_THROUGH_STEPS,
                BATTER_FOLLOW_THROUGH_STEPS + 40,
            ] {
                let inputs = FigureInputs {
                    step: press + since,
                    hit_landing: (kind == ContactKind::Contact).then_some(landing),
                    ..default()
                };
                let left_inputs = FigureInputs {
                    match_up: lefty,
                    hit_landing: inputs.hit_landing.map(mirror_point),
                    ..inputs
                };
                let right = posed_through(&right_cues, inputs, press);
                let left = posed_through(&left_cues, left_inputs, press);
                compare(
                    &right,
                    &left,
                    &format!("{kind:?} at {contact_step}, {since} on"),
                );
            }
        }
    }

    #[test]
    fn a_left_handed_batters_bat_meets_every_pitch_it_hits() {
        for pitch in strikes_to_a_lefty() {
            for step in pitch.valid_window() {
                let offset = step as i64 - pitch.ideal_contact_step() as i64;
                let context = format!("{:?} offset {offset}", pitch.location());
                let ball = met_point(&pitch, meet_contact_step(&pitch, step));
                let contact = batter_contact_pose(Hand::Left.point(ball));
                assert_limbs_reach(FigureKind::Batter, &contact.pose, &context);
                let joints = batter_joints(Hand::Left, &contact.pose);
                let gap = bat_point_nearest(&joints, ball).distance(ball);
                let most = if offset.abs() <= IDEAL_BAND_STEPS {
                    0.05
                } else {
                    0.1
                };
                assert!(gap <= most, "{context}: the bat is {gap} off");
                if step <= pitch.ideal_contact_step() {
                    assert_feet_in_the_first_base_box(&contact.pose, &context);
                }
            }
        }
        for pitch in chases_to_a_lefty() {
            for step in pitch.valid_window() {
                let offset = step as i64 - pitch.ideal_contact_step() as i64;
                let context = format!("{:?} offset {offset}", pitch.location());
                let ball = met_point(&pitch, meet_contact_step(&pitch, step));
                let contact = batter_contact_pose(Hand::Left.point(ball));
                let joints = batter_joints(Hand::Left, &contact.pose);
                let gap = bat_point_nearest(&joints, ball).distance(ball);
                assert!(gap <= 0.25, "{context}: the bat is {gap} off");
                if offset <= 0 {
                    assert_feet_in_the_first_base_box(&contact.pose, &context);
                }
            }
        }
    }

    /// FR-003: the batter's reach decides when an early hit meets the ball, and a left-hander
    /// reaches as far as a right-hander. A right-handed pitcher's straight pitch to the mirrored
    /// spot is the mirror pitch; a breaking one is the mirror only from a left-handed pitcher,
    /// checked for every match-up in the spec 011 T016 tests.
    #[test]
    fn an_early_hit_meets_the_ball_at_the_same_step_for_both_hands() {
        let lefties = strikes_to_a_lefty().chain(chases_to_a_lefty());
        let righties = strikes().chain(chased_pitches());
        let straight = |(_, right): &(Pitch, Pitch)| right.plan().kind == PitchType::FourSeam;
        let mut waited = 0;
        for (left, right) in lefties.zip(righties).filter(straight) {
            assert_eq!(left.valid_window(), right.valid_window());
            for step in right.valid_window() {
                let meet = meet_contact_step(&right, step);
                assert_eq!(
                    meet_contact_step(&left, step),
                    meet,
                    "{:?} at {step}",
                    right.plan()
                );
                waited += usize::from(meet > step);
            }
        }
        assert!(waited > 100, "early hits that wait for the ball: {waited}");
    }

    #[test]
    fn a_left_handed_miss_and_missed_chase_swing_clear_of_the_ball() {
        let square = batter_joints(Hand::Left, &batter_miss_pose().pose);
        for pitch in strikes_to_a_lefty().chain(chases_to_a_lefty()) {
            let window = pitch.valid_window();
            for step in (0..*window.start()).chain(window.end() + 1..=pitch.let_go_step()) {
                let ball = crate::app::carried_pitch_position(&pitch, step);
                let gap = bat_point_nearest(&square, ball).distance(ball);
                assert!(gap >= 1.0, "a miss passes {gap} from the ball at {step}");
            }
        }
        for pitch in chases_to_a_lefty() {
            for step in pitch.valid_window() {
                let cue = ContactCue {
                    step,
                    meet_step: step,
                    point: crate::app::carried_pitch_position(&pitch, step),
                    kind: ContactKind::MissedChase,
                    load_held: 0,
                };
                for since in 0..=12 {
                    let pose = BatterSwing::for_hand(cue, step + since, Hand::Left).pose();
                    let joints = batter_joints(Hand::Left, &pose);
                    let ball = crate::app::carried_pitch_position(&pitch, step + since);
                    let gap = bat_point_nearest(&joints, ball).distance(ball);
                    let context = format!("{:?} at {step}, {since} on", pitch.location());
                    assert!(
                        gap >= MISS_CLEARANCE - 1e-3,
                        "{context}: {gap} from the ball"
                    );
                }
            }
        }
    }

    #[test]
    fn the_left_handed_batter_waits_in_the_first_base_box() {
        assert_feet_in_the_first_base_box(&batter_stance(), "stance");
        for difficulty in Difficulty::ALL {
            let parts = difficulty.load_parts();
            for held in 0..=parts.over_from() + 12 {
                let context = format!("{difficulty:?} load {held}");
                assert_feet_in_the_first_base_box(&batter_load_pose(held, parts), &context);
            }
        }
        // Facing the plate, at the mirror of a right-hander's spot.
        let anchor = FigurePose {
            anchor: FigureKind::Batter.anchor(),
            pose: batter_stance(),
            hand: Hand::Left,
        }
        .drawn_anchor();
        assert!(near(
            anchor.translation,
            mirror_point(BATTER_ANCHOR),
            EPSILON
        ));
        assert!(
            (anchor.rotation * Vec3::Z).distance(Vec3::X) < EPSILON,
            "faces the plate"
        );
    }

    /// The headless app with the figures, a round started with `batter` at the plate.
    fn app_with_batter(batter: Hand, script: Option<Vec<PitchPlan>>) -> App {
        app_with_hands(batter, Hand::Right, script)
    }

    fn app_with_hands(batter: Hand, pitcher: Hand, script: Option<Vec<PitchPlan>>) -> App {
        use crate::app::{AssetsReady, PitchScript, build_app};
        use crate::game::StartRound;
        let mut app = build_app();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_plugins(FiguresPlugin);
        let mut settings = app.world_mut().resource_mut::<PlayerSettings>();
        settings.batter_hand = batter;
        settings.pitcher_hand = pitcher;
        if let Some(script) = script {
            app.insert_resource(PitchScript(script));
        }
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();
        app
    }

    #[test]
    fn a_left_handed_batter_shows_nothing_of_the_location_before_the_bat_meets_the_ball() {
        use crate::app::READY_DWELL_STEPS;
        let mut apps = [0.5, -0.5].map(|u| {
            let plan = PitchPlan {
                kind: PitchType::FourSeam,
                location: Location::new(u, 0.0).expect("finite"),
            };
            app_with_batter(Hand::Left, Some(vec![plan]))
        });
        for step in 0..READY_DWELL_STEPS + PITCH_IDEAL_CONTACT_STEP {
            for app in &mut apps {
                step_and_draw(app, 1);
            }
            let [inner, outer] = [0, 1].map(|app: usize| {
                *apps[app]
                    .world()
                    .resource::<FigurePoses>()
                    .get(FigureKind::Batter)
            });
            assert_eq!(inner.hand, Hand::Left, "step {step}");
            assert_eq!(inner, outer, "step {step}");
        }
    }

    /// The drawn figure's joints in the world, from the transforms the drawing holds.
    fn drawn_world_joints(app: &mut App, figure: FigureKind) -> [Transform; Joint::COUNT] {
        let mut roots = app.world_mut().query::<(&Figure, &Transform)>();
        let root = *roots
            .iter(app.world())
            .find(|(candidate, _)| candidate.0 == figure)
            .expect("the figure is spawned")
            .1;
        let mut world = [root; Joint::COUNT];
        for joint in Joint::ALL {
            let parent = joint.parent().map_or(root, |parent| world[parent.index()]);
            world[joint.index()] = parent * drawn_joint(app, figure, joint);
        }
        world
    }

    #[test]
    fn the_drawn_left_handed_batter_and_its_streak_are_the_reflection() {
        for hand in Hand::ALL {
            let mut app = app_with_batter(hand, None);
            step_and_draw(&mut app, 1);
            let posed = *app
                .world()
                .resource::<FigurePoses>()
                .get(FigureKind::Batter);
            assert_eq!(posed.hand, hand);
            let drawn = drawn_world_joints(&mut app, FigureKind::Batter);
            for (joint, (drawn, posed)) in Joint::ALL.iter().zip(drawn.iter().zip(posed.joints())) {
                assert!(
                    near(drawn.translation, posed.translation, 1e-4),
                    "{hand:?} {joint:?}"
                );
                assert_same_turn(
                    drawn.rotation,
                    posed.rotation,
                    &format!("{hand:?} {joint:?}"),
                );
            }

            swing_in(&mut app, PITCH_IDEAL_CONTACT_STEP);
            assert!(streak_shown(&mut app));
            let world = app.world_mut();
            let mut streaks = world.query_filtered::<(&Transform, &Mesh3d), With<SwingStreak>>();
            let (at, mesh) = streaks.single(world).expect("one streak");
            assert_eq!(
                *at,
                posed.drawn_anchor(),
                "{hand:?}: the streak sits on the batter"
            );
            let swing = world.resource::<FigurePoses>().swing.expect("a swing");
            let mesh = world.resource::<Assets<Mesh>>().get(&mesh.0).unwrap();
            let drawn: Vec<Vec3> = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap()
                .iter()
                .map(|&vertex| at.transform_point(vertex.into()))
                .collect();
            let anchor = FigureKind::Batter.anchor();
            let expected: Vec<Vec3> = swing_streak(&swing.contact)
                .into_iter()
                .flatten()
                .map(|point| hand.point(anchor.transform_point(point)))
                .collect();
            assert_eq!(drawn.len(), expected.len());
            for (drawn, expected) in drawn.iter().zip(&expected) {
                assert!(
                    near(*drawn, *expected, 1e-4),
                    "{hand:?}: {drawn} vs {expected}"
                );
            }
        }
    }

    /// Every part is its own mirror image, or a left-hander wears its reflected twin (spec 011 research
    /// R2; spec 013 contracts/players-look.md `Sides`).
    #[test]
    fn every_figure_part_is_its_own_mirror() {
        let [right, left] = [Hand::Right, Hand::Left].map(|hand| {
            let mut app = app_with_hands(hand, hand, None);
            FigureKind::ALL.map(|kind| drawn::read_parts(&mut app, kind))
        });
        let mut twins = Vec::new();
        for ((kind, right), left) in FigureKind::ALL.into_iter().zip(&right).zip(&left) {
            assert!(right.len() >= 16, "{kind:?}: {} parts", right.len());
            assert_eq!(right.len(), left.len(), "{kind:?}");
            for (right, left) in right.iter().zip(left) {
                assert!(right.is_mirrored_by(left), "{kind:?} {:?}", right.joint);
                if !right.is_mirrored_by(right) {
                    twins.push((kind, right.joint));
                }
            }
        }
        let expected = [
            (FigureKind::Pitcher, Joint::ElbowL),
            (FigureKind::Batter, Joint::Neck),
        ];
        assert_eq!(twins, expected, "the glove and the ear flap");
    }

    // --- Spec 013 T005: the rounded batter (contracts/players-look.md) ---

    /// The one part of the figure that hangs on `joint` and is made of `stuff`.
    fn worn(kind: FigureKind, joint: Joint, stuff: Stuff) -> &'static drawn::DrawnPart {
        let finish = stuff.finish(Look::of(kind, &PlayerSettings::default()));
        let mut found = drawn::parts_of(kind)
            .iter()
            .filter(|part| part.joint == joint && part.finish == finish);
        let part = found.next();
        let part = part.unwrap_or_else(|| panic!("{kind:?}: no {stuff:?} on {joint:?}"));
        assert!(
            found.next().is_none(),
            "{kind:?}: one {stuff:?} on {joint:?}"
        );
        part
    }

    /// The batting gloves' fists on the bat, the bottom hand's first.
    fn fists() -> [&'static drawn::DrawnPart; 2] {
        let mut fists: Vec<_> = drawn::parts_of(FigureKind::Batter)
            .iter()
            .filter(|part| part.joint == Joint::Grip && part.finish.color == BATTING_GLOVE_COLOR)
            .collect();
        fists.sort_by(|a, b| a.points[0].z.total_cmp(&b.points[0].z));
        fists.try_into().unwrap_or_else(|_| panic!("two fists"))
    }

    /// The batter waiting and loading, each pose once.
    fn poses_before_the_swing() -> Vec<Pose> {
        use crate::presentation::plate_view::test_view::waiting_poses;
        let mut poses: Vec<Pose> = Vec::new();
        for pose in Difficulty::ALL.into_iter().flat_map(waiting_poses) {
            if !poses.contains(&pose) {
                poses.push(pose);
            }
        }
        poses
    }

    /// The load, and every kind of swing the game allows at the edges and the middle of what it can
    /// reach, from the earliest to the latest: the contact, the follow-through and the finish.
    fn poses_all_through() -> Vec<Pose> {
        let mut contacts = vec![batter_miss_pose()];
        let reached = strikes().chain(chased_pitches()).filter(|pitch| {
            let location = pitch.plan().location;
            [location.u(), location.v()]
                .iter()
                .all(|at| at.abs() != 0.25 && at.abs() != 0.75)
        });
        for pitch in reached {
            let window = pitch.valid_window();
            let steps = window.clone().step_by(6).chain([*window.end()]);
            contacts.extend(steps.map(|step| {
                batter_contact_pose(met_point(&pitch, meet_contact_step(&pitch, step)))
            }));
            if pitch.plan().location.v() < -1.0 || pitch.plan().location.u() < -1.0 {
                let ball = pitch.position_at(pitch.ideal_contact_step());
                contacts.push(batter_chase_pose(ball));
            }
        }
        let mut poses = poses_before_the_swing();
        for contact in &contacts {
            let since = [0.0, 5.0, 11.0, BATTER_FOLLOW_THROUGH_STEPS as f32];
            poses.extend(since.map(|since| batter_follow_through(contact, since)));
        }
        poses
    }

    /// Elbows and knees: both parts hold the ball round the joint, and the balls are not the same size,
    /// or they would flicker. Shoulders, hips and the neck: the part that moves holds the ball, and the
    /// body reaches into it. None of these can change with the pose.
    #[test]
    fn every_joint_holds_together_however_it_bends() {
        for kind in FigureKind::ALL {
            let half_ball = |part: &drawn::DrawnPart, radius: f32, joint: &str| {
                let ball = part.ball_at(Vec3::ZERO);
                assert!(ball >= radius, "{kind:?} {joint}: a ball of only {ball}");
                ball
            };
            let jersey = worn(kind, Joint::Spine, Stuff::TeamCloth);
            let seat = worn(kind, Joint::Pelvis, Stuff::Pants);
            for side in Side::BOTH {
                let middle = Vec3::NEG_Y * UPPER_ARM_LENGTH;
                let upper = worn(kind, side.shoulder(), Stuff::Skin).ball_at(middle);
                let lower = half_ball(worn(kind, side.elbow(), Stuff::Skin), 0.040, "elbow");
                assert!(upper >= 0.040, "{kind:?} elbow: a ball of only {upper}");
                let apart = (upper - lower).abs();
                assert!(apart > 5e-4, "{kind:?} elbow: {upper} and {lower}");

                let middle = Vec3::NEG_Y * THIGH_LENGTH;
                let upper = worn(kind, side.hip(), Stuff::Pants).ball_at(middle);
                let lower = half_ball(worn(kind, side.knee(), Stuff::Pants), 0.060, "knee");
                assert!(upper >= 0.060, "{kind:?} knee: a ball of only {upper}");
                let apart = (upper - lower).abs();
                assert!(apart > 5e-4, "{kind:?} knee: {upper} and {lower}");

                let sleeve = worn(kind, side.shoulder(), Stuff::TeamCloth);
                let ball = half_ball(sleeve, 0.070, "shoulder");
                let shoulder = side.shoulder().rest_offset();
                let reached = jersey.reaches(shoulder, ball - 0.02);
                assert!(reached, "{kind:?} {side:?} shoulder");
                let ball = half_ball(worn(kind, side.hip(), Stuff::Pants), 0.085, "hip");
                let reached = seat.reaches(side.hip().rest_offset(), ball - 0.02);
                assert!(reached, "{kind:?} {side:?} hip");
            }
            let ball = half_ball(worn(kind, Joint::Neck, Stuff::Skin), 0.045, "neck");
            assert!(jersey.reaches(NECK_OFFSET, ball - 0.02), "{kind:?} neck");
        }
    }

    /// Every pose of the windup and the follow-through.
    fn windup() -> Vec<Pose> {
        (0..=RELEASE_STEP + PITCHER_FOLLOW_THROUGH_STEPS)
            .map(|step| pitcher_pose(step as f32))
            .collect()
    }

    /// The catcher waiting, on the way to every catch and at it, and rising to watch a hit.
    fn catches() -> Vec<Pose> {
        let waiting = catch_point(None);
        let caught = strikes().chain(chased_pitches());
        let mut poses: Vec<Pose> = caught
            .flat_map(|pitch| {
                let catch = catch_point(Some(&pitch));
                [waiting.lerp(catch, 0.5), catch].map(catcher_crouch_reaching)
            })
            .collect();
        poses.extend((0..=20).map(|rise| catcher_pose(rise as f32 / 20.0)));
        poses
    }

    /// The waist and the wrists turn about no ball, so they are measured in every pose.
    #[test]
    fn the_waists_hold_together_in_every_pose() {
        for (kind, poses, least) in [
            (FigureKind::Batter, poses_all_through(), 2000),
            (FigureKind::Pitcher, windup(), 180),
            (FigureKind::Catcher, catches(), 800),
        ] {
            assert!(poses.len() > least, "{kind:?}: {} poses", poses.len());
            let jersey = worn(kind, Joint::Spine, Stuff::TeamCloth);
            let bottom = jersey.points.iter().copied();
            let bottom = bottom.min_by(|a, b| a.y.total_cmp(&b.y)).expect("a jersey");
            let below =
                [Stuff::DarkLeather, Stuff::Pants].map(|stuff| worn(kind, Joint::Pelvis, stuff));
            // All the way round, a little in from the belt's upper edge.
            let edge = below[0].points.iter().copied();
            let top = edge.clone().map(|point| point.y).fold(f32::MIN, f32::max);
            let edge: Vec<Vec3> = edge
                .filter(|point| point.y > top - 1e-4 && point.xz().length() > 0.05)
                .map(|point| point * Vec3::new(0.80, 1.0, 0.80))
                .collect();
            assert!(edge.len() >= 20, "round the belt: {}", edge.len());
            in_every_pose(&poses, |joints, context| {
                let into = |joint: Joint| joints[joint.index()].to_matrix().inverse();
                let spine = joints[Joint::Spine.index()].to_matrix();
                let low = (into(Joint::Pelvis) * spine).transform_point3(bottom);
                let held = below.iter().any(|part| part.holds_ball(low, 0.02));
                assert!(held, "{kind:?}: the waist, {context}");
                let hips = joints[Joint::Pelvis.index()].to_matrix();
                for &point in edge.iter().step_by(3) {
                    let point = (into(Joint::Spine) * hips).transform_point3(point);
                    let held = jersey.holds(point);
                    assert!(held, "{kind:?}: the belt at {point}, {context}");
                }
            });
        }
    }

    #[test]
    fn the_batters_wrists_hold_together_in_every_pose() {
        let fists = fists();
        in_every_pose(&poses_all_through(), |joints, context| {
            for (side, fist) in Side::BOTH.into_iter().zip(fists) {
                let along = [BAT_BOTTOM_HAND, BAT_TOP_HAND][side.index()];
                let elbow = joints[side.elbow().index()].to_matrix();
                let to_bat = joints[Joint::Grip.index()].to_matrix().inverse() * elbow;
                let cuff = worn(FigureKind::Batter, side.elbow(), Stuff::BattingGlove);
                let hand = Vec3::Z * along;
                let points = cuff.points.iter();
                let deepest = points
                    .map(|&point| to_bat.transform_point3(point))
                    .min_by(|a, b| a.distance(hand).total_cmp(&b.distance(hand)));
                let held = fist.holds_ball(deepest.expect("a cuff"), 0.01);
                assert!(held, "the {side:?} wrist, {context}");
            }
        });
    }

    /// Runs `check` on the joints of every pose, a few poses at a time beside each other.
    fn in_every_pose(poses: &[Pose], check: impl Fn(&[Transform; Joint::COUNT], &str) + Sync) {
        std::thread::scope(|scope| {
            for (batch, poses) in poses.chunks(poses.len().div_ceil(8)).enumerate() {
                let check = &check;
                scope.spawn(move || {
                    for (at, pose) in poses.iter().enumerate() {
                        let joints = forward_kinematics(Transform::IDENTITY, pose);
                        check(&joints, &format!("pose {at} of batch {batch}"));
                    }
                });
            }
        });
    }

    // --- Spec 013 T012: the pitcher and the catcher (contracts/players-look.md) ---

    /// FR-001: a box has 24 points, four to a side.
    #[test]
    fn no_drawn_part_is_a_box() {
        for kind in FigureKind::ALL {
            for part in drawn::parts_of(kind) {
                let points = part.points.len();
                assert!(points > 100, "{kind:?} {:?}: {points} points", part.joint);
            }
        }
    }

    /// FR-006, FR-015: on the glove hand of either pitcher, thumb and all.
    #[test]
    fn the_pitchers_glove_is_on_the_glove_hand_for_either_hand() {
        let leather =
            Stuff::Leather.finish(Look::of(FigureKind::Pitcher, &PlayerSettings::default()));
        for hand in Hand::ALL {
            let mut app = app_with_hands(Hand::Right, hand, None);
            step_and_draw(&mut app, 1);
            let joints = drawn_world_joints(&mut app, FigureKind::Pitcher);
            let parts = drawn::read_parts(&mut app, FigureKind::Pitcher);
            let mut gloves = parts.iter().filter(|part| part.finish == leather);
            let glove = gloves.next().expect("a glove");
            assert!(gloves.next().is_none(), "one glove");
            assert!(!glove.is_mirrored_by(glove), "it has a thumb");
            // The pitcher faces home, so a right-hander's left arm is toward -X.
            let shoulder = glove.joint.parent().expect("on an elbow");
            let [glove_arm, middle] = [shoulder, Joint::Spine].map(|j| joints[j.index()]);
            let side = glove_arm.translation.x - middle.translation.x;
            let expected = if hand == Hand::Right { -1.0 } else { 1.0 };
            assert!(side * expected > 0.1, "{hand:?}: the glove is at {side}");
        }
    }

    /// FR-006, FR-007: a hollow where the ball goes, whose floor the drawn ball rests on and whose rim
    /// stands up round it.
    #[test]
    fn the_glove_and_the_mitt_have_a_pocket_where_the_ball_goes() {
        use crate::presentation::animation::BALL_RADIUS;
        for (kind, pocket, into) in [
            (FigureKind::Pitcher, GLOVE_POCKET, Vec3::NEG_Z),
            (FigureKind::Catcher, CATCHER_MITT_POCKET, Vec3::Y),
        ] {
            let leather = worn(kind, Joint::ElbowL, Stuff::Leather);
            let depths = (0..60).map(|step| step as f32 * 0.005);
            let floor = depths
                .into_iter()
                .find(|&at| leather.holds(pocket + into * at));
            let floor = floor.expect("a floor");
            assert!(
                (floor - BALL_RADIUS).abs() < 0.02,
                "{kind:?}: a floor {floor} away"
            );
            let above = pocket + into * (floor - 0.03);
            for turned in 0..12 {
                let turn = Quat::from_axis_angle(into, turned as f32 * PI / 6.0);
                let beside = turn * Vec3::X;
                let mut out = (1..=40).map(|step| above + beside * (step as f32 * 0.005));
                assert!(out.any(|at| leather.holds(at)), "{kind:?}: no rim {beside}");
            }
        }
    }

    /// Whether any point of the drawn mitt comes to within `margin` of the catcher's body or gear.
    fn mitt_is_near(joints: &[Transform; Joint::COUNT], margin: f32) -> Option<(Joint, Vec3)> {
        let mitt = worn(FigureKind::Catcher, Joint::ElbowL, Stuff::Leather);
        let elbow = joints[Joint::ElbowL.index()].to_matrix();
        let body = drawn::parts_of(FigureKind::Catcher).iter();
        body.filter(|part| matches!(part.joint, Joint::Spine | Joint::Neck))
            .find_map(|part| {
                let to_part = joints[part.joint.index()].to_matrix().inverse() * elbow;
                let points = mitt.points.iter().map(|&at| to_part.transform_point3(at));
                let near = points.into_iter().find(|&at| part.reaches(at, margin));
                near.map(|at| (part.joint, at))
            })
    }

    /// FR-007: clear of the chest protector, the mask, and what is under them.
    #[test]
    fn the_mitt_is_clear_of_the_catchers_gear_in_every_catch() {
        for (joint, stuff) in [
            (Joint::Spine, Stuff::DarkGear),
            (Joint::Neck, Stuff::DarkGear),
        ] {
            worn(FigureKind::Catcher, joint, stuff);
        }
        in_every_pose(&catches(), |joints, context| {
            let near = mitt_is_near(joints, 0.005);
            assert!(near.is_none(), "{context}: the mitt is at {near:?}");
        });
    }

    /// FR-003: at the finish the back arm folds across the body, and its elbow stays under the jersey.
    #[test]
    fn the_folded_arm_does_not_come_out_of_the_jerseys_back() {
        let jersey = worn(FigureKind::Batter, Joint::Spine, Stuff::TeamCloth);
        let sleeve = worn(FigureKind::Batter, Joint::ShoulderR, Stuff::TeamCloth);
        let arm = [Joint::ShoulderR, Joint::ElbowR]
            .map(|joint| worn(FigureKind::Batter, joint, Stuff::Skin));
        let mut under = 0;
        for step in [
            PITCH_WINDOW_START,
            PITCH_IDEAL_CONTACT_STEP,
            PITCH_WINDOW_END,
        ] {
            let contact = batter_contact_pose(met_ball(step));
            for since in 0..=BATTER_FOLLOW_THROUGH_STEPS {
                let pose = batter_follow_through(&contact, since as f32);
                let joints = forward_kinematics(Transform::IDENTITY, &pose);
                let to_spine = joints[Joint::Spine.index()].to_matrix().inverse();
                let shoulder = joints[Joint::ShoulderR.index()].to_matrix();
                let to_sleeve = (to_spine * shoulder).inverse();
                for part in arm {
                    let place = to_spine * joints[part.joint.index()].to_matrix();
                    let points = part.points.iter().map(|&at| place.transform_point3(at));
                    // Behind the chest, out to the armpit, where the sleeve goes in too.
                    for at in points.filter(|at| at.z < 0.0 && at.x.abs() < 0.20) {
                        let covered =
                            jersey.holds(at) || sleeve.holds(to_sleeve.transform_point3(at));
                        assert!(covered, "{step}, {since} steps on: out at {at}");
                        under += 1;
                    }
                }
            }
        }
        assert!(under > 100, "the arm folds in: {under} points");
    }

    #[test]
    fn the_batters_fists_are_closed_round_the_handle() {
        let handle = BAT_HANDLE_THICKNESS * 0.5;
        for (fist, along) in fists().into_iter().zip([BAT_BOTTOM_HAND, BAT_TOP_HAND]) {
            let hand = Vec3::Z * along;
            assert!(fist.holds_ball(hand, handle + 0.01), "round the handle");
            let low = fist.points.iter().copied().fold(Vec3::MAX, Vec3::min);
            let high = fist.points.iter().copied().fold(Vec3::MIN, Vec3::max);
            let middle = (low + high) * 0.5;
            assert!(near(middle, hand, 0.012), "at {middle}, not {hand}");
        }
    }

    /// FR-005: the ear flap is on the ear that faces the pitcher, who is toward +Z.
    #[test]
    fn the_ear_flap_is_on_the_pitchers_side_for_either_hand() {
        for hand in Hand::ALL {
            let mut app = app_with_batter(hand, None);
            step_and_draw(&mut app, 1);
            let parts = drawn::read_parts(&mut app, FigureKind::Batter);
            let neck = drawn_world_joints(&mut app, FigureKind::Batter)[Joint::Neck.index()];
            let mut flaps = parts
                .iter()
                .filter(|part| part.joint == Joint::Neck && !part.is_mirrored_by(part));
            let flap = flaps.next().expect("an ear flap");
            assert!(flaps.next().is_none(), "one ear flap");
            let middle = flap.points.iter().sum::<Vec3>() / flap.points.len() as f32;
            let other = neck.transform_point(mirror_point(middle));
            let ear = neck.transform_point(middle);
            assert!(ear.z > other.z + 0.05, "{hand:?}: {ear}, not {other}");
        }
    }

    /// FR-015: gear included, and in the world, as drawn.
    #[test]
    fn the_drawn_left_handers_are_reflections_gear_included() {
        for kind in [FigureKind::Batter, FigureKind::Pitcher] {
            let [right, left] = [Hand::Right, Hand::Left].map(|hand| {
                let mut app = app_with_hands(hand, hand, None);
                step_and_draw(&mut app, 1);
                let joints = drawn_world_joints(&mut app, kind);
                let parts = drawn::read_parts(&mut app, kind);
                let place = |part: &drawn::DrawnPart| -> Vec<Vec3> {
                    let joint = joints[part.joint.index()];
                    let points = part.points.iter();
                    points.map(|&point| joint.transform_point(point)).collect()
                };
                parts.iter().map(place).collect::<Vec<_>>()
            });
            assert_eq!(right.len(), left.len());
            assert!(right.len() >= 20, "{kind:?}: {} parts", right.len());
            for (right, left) in right.iter().zip(&left) {
                for (from, to) in [(right, left), (left, right)] {
                    for &point in from {
                        let mirror = mirror_point(point);
                        let found = to.iter().any(|&at| near(at, mirror, 1e-4));
                        assert!(found, "{kind:?}: {point}");
                    }
                }
            }
        }
    }

    /// How far the points of `part` stay from the surface of the bat with these widths.
    fn bat_clearance(
        joints: &[Transform; Joint::COUNT],
        widths: &[crate::presentation::bat::Width],
        part: &drawn::DrawnPart,
        counts: impl Fn(Vec3) -> bool,
    ) -> f32 {
        use crate::presentation::bat::{KNOB_DEPTH, radius_at};
        let grip = joints[Joint::Grip.index()].to_matrix();
        let to_bat = grip.inverse() * joints[part.joint.index()].to_matrix();
        let points = part.points.iter().map(|&at| to_bat.transform_point3(at));
        points
            .filter(|&at| counts(at))
            .map(|at| {
                let along = at.z.clamp(-KNOB_DEPTH, BAT_LENGTH);
                at.distance(Vec3::Z * along) - radius_at(widths, along)
            })
            .fold(f32::INFINITY, f32::min)
    }

    /// FR-014. The parts' points are at most about 0.035 apart, so 0.005 clear at each is clear
    /// between them too.
    #[test]
    fn no_bat_touches_the_batters_head_or_the_waiting_body() {
        use crate::presentation::bat::{one_piece, two_piece};
        const CLEAR: f32 = 0.005;
        let parts = drawn::parts_of(FigureKind::Batter);
        let waiting = poses_before_the_swing();
        let mut follow_through = Vec::new();
        for step in window() {
            let contact = batter_contact_pose(met_ball(step));
            let since = 1..=BATTER_FOLLOW_THROUGH_STEPS;
            follow_through.extend(since.map(|s| batter_follow_through(&contact, s as f32)));
        }
        let miss = batter_miss_pose();
        let since = 1..=BATTER_FOLLOW_THROUGH_STEPS;
        follow_through.extend(since.map(|s| batter_follow_through(&miss, s as f32)));
        // The hands hold the bat: what is in the fists is not counted.
        let out_of_the_hands = |at: Vec3| {
            [BAT_BOTTOM_HAND, BAT_TOP_HAND]
                .iter()
                .all(|&hand| at.distance(Vec3::Z * hand) > 0.075)
        };
        for widths in [one_piece(), two_piece()] {
            for (poses, what) in [(&waiting, "waiting"), (&follow_through, "following")] {
                for pose in poses {
                    let joints = forward_kinematics(Transform::IDENTITY, pose);
                    for part in parts {
                        let is_head = part.joint == Joint::Neck;
                        let is_body = what == "waiting" && part.joint != Joint::Grip;
                        if is_head || is_body {
                            let clear = bat_clearance(&joints, &widths, part, out_of_the_hands);
                            assert!(clear > CLEAR, "{what}: {clear} from {:?}", part.joint);
                        }
                    }
                }
            }
        }
    }

    /// FR-012: the feet that the box tests measure hold the whole drawn shoe, so the shoes are in the
    /// batter's box wherever those are, for either hand.
    #[test]
    fn the_drawn_shoes_are_inside_the_feet_the_box_tests_measure() {
        let middle = Vec3::new(0.0, -SHIN_LENGTH - ANKLE_HEIGHT * 0.5, 0.05);
        for side in Side::BOTH {
            let shoe = worn(FigureKind::Batter, side.knee(), Stuff::DarkLeather);
            assert!(shoe.points.len() > 100, "a rounded shoe");
            for &point in &shoe.points {
                let off = (point - middle).abs() - FOOT_SIZE * 0.5;
                assert!(off.max_element() < 1e-4, "{side:?}: {point}");
            }
        }
    }

    // --- Spec 012 T004: the bat follows the settings (contracts/bat-look.md) ---

    use crate::platform::persistence::BatMaterial;

    /// The drawn mesh and material of the bat's grip part and body.
    fn drawn_bat(app: &mut App) -> [(AssetId<Mesh>, AssetId<StandardMaterial>); 2] {
        let world = app.world_mut();
        let mut parts = world.query::<(&BatPart, &Mesh3d, &MeshMaterial3d<StandardMaterial>)>();
        [BatPart::Grip, BatPart::Body].map(|wanted| {
            let mut found = parts.iter(world).filter(|(part, ..)| **part == wanted);
            let (_, mesh, material) = found.next().expect("the bat's part");
            assert!(found.next().is_none(), "one {wanted:?}");
            (mesh.id(), material.id())
        })
    }

    /// How many meshes and materials there are.
    fn made(app: &App) -> (usize, usize) {
        let world = app.world();
        let meshes = world.resource::<Assets<Mesh>>().len();
        (meshes, world.resource::<Assets<StandardMaterial>>().len())
    }

    /// Checks that the drawn bat is `look`'s: the shape's two meshes in its two finishes.
    fn assert_bat_drawn(app: &mut App, look: BatLook, context: &str) {
        let drawn = drawn_bat(app);
        let world = app.world();
        let positions = |mesh: &Mesh| {
            let points = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
            points.as_float3().unwrap().to_vec()
        };
        for (((mesh, material), shape), finish) in drawn
            .into_iter()
            .zip(bat_meshes(&look.widths()))
            .zip(look.finishes())
        {
            let mesh = world.resource::<Assets<Mesh>>().get(mesh).unwrap();
            assert_eq!(positions(mesh), positions(&shape), "{context}: {look:?}");
            let material = world
                .resource::<Assets<StandardMaterial>>()
                .get(material)
                .unwrap();
            let shown = Finish {
                color: material.base_color,
                metallic: material.metallic,
                roughness: material.perceptual_roughness,
                reflectance: material.reflectance,
            };
            assert_eq!(shown, finish, "{context}: {look:?}");
        }
    }

    #[test]
    fn the_bat_follows_the_settings_on_the_next_frame_wherever_the_game_is() {
        use crate::app::{AssetsReady, build_app};
        use crate::game::state::RoundState;
        use crate::game::{PauseRequested, StartRound};
        for hand in Hand::ALL {
            let mut app = build_app();
            app.init_resource::<Assets<Mesh>>()
                .init_resource::<Assets<StandardMaterial>>()
                .add_plugins(FiguresPlugin);
            app.world_mut().resource_mut::<PlayerSettings>().batter_hand = hand;
            app.world_mut().write_message(AssetsReady);
            app.update();
            let all_made = made(&app);
            for state in [RoundState::Title, RoundState::Ready, RoundState::Paused] {
                match state {
                    RoundState::Ready => {
                        app.world_mut().write_message(StartRound);
                    }
                    RoundState::Paused => {
                        app.world_mut().write_message(PauseRequested);
                    }
                    _ => {}
                }
                app.update();
                assert_eq!(round_state(&app), state);
                for material in [BatMaterial::Aluminum, BatMaterial::Wood] {
                    app.world_mut().resource_mut::<PlayerSettings>().bat = material;
                    app.update();
                    let settings = *app.world().resource::<PlayerSettings>();
                    let context = format!("{hand:?} {state:?}");
                    assert_bat_drawn(&mut app, BatLook::of(&settings), &context);
                    assert_eq!(made(&app), all_made, "{context}: nothing new is made");
                }
            }
            // The round goes on with the bat changed, a swing included.
            app.world_mut().write_message(PauseRequested);
            app.world_mut().resource_mut::<PlayerSettings>().bat = BatMaterial::Aluminum;
            app.update();
            swing_in(&mut app, PITCH_IDEAL_CONTACT_STEP);
            let settings = *app.world().resource::<PlayerSettings>();
            assert_bat_drawn(&mut app, BatLook::of(&settings), "after a swing");
            assert_eq!(made(&app), all_made, "the swing");
        }
    }

    #[test]
    fn every_bat_draws_with_things_made_once() {
        let mut app = app_with_figures();
        let all_made = made(&app);
        let mut looks = Vec::new();
        let mut bodies = Vec::new();
        for look in BatLook::all() {
            look.pick(&mut app.world_mut().resource_mut::<PlayerSettings>());
            app.update();
            assert_bat_drawn(&mut app, look, "in turn");
            let [grip, body] = drawn_bat(&mut app);
            // Wood is one color from end to end; aluminum has its grip.
            let one_material = grip.1 == body.1;
            assert_eq!(one_material, matches!(look, BatLook::Wood(_)), "{look:?}");
            looks.push(body.1);
            bodies.push(body.0);
        }
        looks.sort();
        looks.dedup();
        bodies.sort();
        bodies.dedup();
        assert_eq!(looks.len(), 6 + 4, "each color its own material");
        assert_eq!(bodies.len(), 2, "one-piece and two-piece");
        assert_eq!(made(&app), all_made);
    }

    #[test]
    fn a_saved_aluminum_bat_is_drawn_from_the_first_frame() {
        use crate::app::build_app;
        let mut app = build_app();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_plugins(FiguresPlugin);
        app.world_mut().resource_mut::<PlayerSettings>().bat = BatMaterial::Aluminum;
        app.update();
        let settings = *app.world().resource::<PlayerSettings>();
        assert_bat_drawn(&mut app, BatLook::of(&settings), "the first frame");
    }

    // --- Spec 013 T019: the picked colors (contracts/players-look.md `Colors`) ---

    use crate::platform::persistence::{SkinTone, TeamColor};

    /// What every part of a figure is made of, by joint, and the finish it is drawn with.
    fn drawn_finishes(app: &mut App, kind: FigureKind) -> Vec<(Stuff, Finish)> {
        let world = app.world_mut();
        let mut parts = world.query::<(&WornPart, &MeshMaterial3d<StandardMaterial>, &ChildOf)>();
        let materials = world.resource::<Assets<StandardMaterial>>();
        let mut wanted: Vec<_> = body::parts(kind)
            .into_iter()
            .map(|part| (part.joint, part.stuff))
            .collect();
        let drawn = parts
            .iter(world)
            .filter(|(part, ..)| part.figure == kind)
            .map(|(part, material, parent)| {
                let joint = world.get::<FigureJoint>(parent.parent()).unwrap().joint;
                let at = wanted.iter().position(|each| *each == (joint, part.stuff));
                wanted.swap_remove(at.expect("a part of the figure"));
                let material = materials.get(&material.0).unwrap();
                let finish = Finish {
                    color: material.base_color,
                    metallic: material.metallic,
                    roughness: material.perceptual_roughness,
                    reflectance: material.reflectance,
                };
                (part.stuff, finish)
            })
            .collect();
        assert!(wanted.is_empty(), "{kind:?}: not drawn: {wanted:?}");
        drawn
    }

    /// Checks every part of all three figures against the picks in the settings.
    fn assert_colors_drawn(app: &mut App, context: &str) {
        let settings = *app.world().resource::<PlayerSettings>();
        let (team, skin) = (settings.team_color, settings.skin_tone);
        let today = Look::of(FigureKind::Batter, &PlayerSettings::default());
        let red = Color::srgb(0.72, 0.17, 0.10);
        let blue = Color::srgb(0.08, 0.15, 0.71);
        for kind in FigureKind::ALL {
            for (stuff, drawn) in drawn_finishes(app, kind) {
                let expected = match (stuff, kind) {
                    (Stuff::TeamCloth | Stuff::Shell | Stuff::Skin, FigureKind::Batter) => {
                        stuff.finish(Look { team, skin })
                    }
                    (Stuff::TeamCloth | Stuff::Shell, _) => Finish {
                        color: if team == TeamColor::Red { blue } else { red },
                        ..stuff.finish(today)
                    },
                    // The dark gear, the leather, the pants and the other team's skin stay.
                    _ => stuff.finish(today),
                };
                assert_eq!(
                    drawn, expected,
                    "{context}: {kind:?} {stuff:?} {team:?} {skin:?}"
                );
            }
        }
    }

    #[test]
    fn the_players_wear_the_picks_on_the_next_frame_wherever_the_game_is() {
        use crate::app::{AssetsReady, build_app};
        use crate::game::state::RoundState;
        use crate::game::{PauseRequested, StartRound};
        for hand in Hand::ALL {
            let mut app = build_app();
            app.init_resource::<Assets<Mesh>>()
                .init_resource::<Assets<StandardMaterial>>()
                .add_plugins(FiguresPlugin);
            app.world_mut().resource_mut::<PlayerSettings>().batter_hand = hand;
            app.world_mut().write_message(AssetsReady);
            app.update();
            let all_made = made(&app);
            for state in [RoundState::Title, RoundState::Ready, RoundState::Paused] {
                match state {
                    RoundState::Ready => {
                        app.world_mut().write_message(StartRound);
                    }
                    RoundState::Paused => {
                        app.world_mut().write_message(PauseRequested);
                    }
                    _ => {}
                }
                app.update();
                assert_eq!(round_state(&app), state);
                let context = format!("{hand:?} {state:?}");
                for Look { team, skin } in Look::all() {
                    let mut settings = app.world_mut().resource_mut::<PlayerSettings>();
                    (settings.team_color, settings.skin_tone) = (team, skin);
                    app.update();
                    assert_colors_drawn(&mut app, &context);
                }
                assert_eq!(made(&app), all_made, "{context}: nothing new is made");
            }
            // The round goes on in the new colors, a swing included.
            app.world_mut().write_message(PauseRequested);
            app.update();
            swing_in(&mut app, PITCH_IDEAL_CONTACT_STEP);
            assert_colors_drawn(&mut app, "after a swing");
            assert_eq!(made(&app), all_made, "the swing");
        }
    }

    #[test]
    fn each_pick_looks_like_no_other_and_saved_ones_show_from_the_first_frame() {
        let colors = |stuff: Stuff, looks: &[Look]| {
            let colors = looks
                .iter()
                .map(|look| stuff.finish(*look).color.to_srgba());
            colors.map(|color| color.to_vec3()).collect::<Vec<_>>()
        };
        let skin = SkinTone::default();
        let team = TeamColor::default();
        let teams = TeamColor::ALL.map(|team| Look { team, skin });
        let skins = SkinTone::ALL.map(|skin| Look { team, skin });
        for (stuff, looks) in [
            (Stuff::TeamCloth, &teams[..]),
            (Stuff::Shell, &teams[..]),
            (Stuff::Skin, &skins[..]),
        ] {
            let colors = colors(stuff, looks);
            for (index, color) in colors.iter().enumerate() {
                for other in &colors[index + 1..] {
                    assert!(color.distance(*other) > 0.15, "{stuff:?}: {color} {other}");
                }
            }
        }
        // From light to dark.
        let light = |look: &Look| Stuff::Skin.finish(*look).color.luminance();
        assert!(
            skins
                .windows(2)
                .all(|pair| light(&pair[0]) > light(&pair[1]))
        );

        let mut app = crate::app::build_app();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_plugins(FiguresPlugin);
        let mut settings = app.world_mut().resource_mut::<PlayerSettings>();
        (settings.team_color, settings.skin_tone) = (TeamColor::Red, SkinTone::Dark);
        app.update();
        assert_colors_drawn(&mut app, "the first frame");
    }

    /// The black grip is seen between the hands and the barrel, in every part of the swing.
    #[test]
    fn the_grip_shows_above_the_top_hand() {
        use crate::presentation::bat::GRIP_END;
        let contact = batter_contact_pose(pitched_ball(PITCH_IDEAL_CONTACT_STEP));
        for (name, pose) in [
            ("stance", batter_stance()),
            ("load", batter_coil()),
            ("contact", contact.pose),
            ("follow-through", batter_follow_through(&contact, 200.0)),
        ] {
            let joints = forward_kinematics(FigureKind::Batter.anchor(), &pose);
            let grip = joints[Joint::Grip.index()].to_matrix().inverse();
            let mut highest = f32::MIN;
            for side in Side::BOTH {
                let elbow = joints[side.elbow().index()];
                for corner in 0..8 {
                    let sign = |bit: usize| if corner >> bit & 1 == 0 { -0.5 } else { 0.5 };
                    let offset = Vec3::new(sign(0), sign(1), sign(2)) * HAND_SIZE;
                    let at = elbow.transform_point(Vec3::NEG_Y * HAND_REACH + offset);
                    highest = highest.max(grip.transform_point3(at).z);
                }
            }
            assert!(
                GRIP_END - highest > 0.03,
                "{name}: the hands reach {highest}, the grip {GRIP_END}"
            );
        }
    }

    // --- Spec 011 T016: the left-handed pitcher (contracts/mirror-figures.md) ---

    /// The other hand.
    fn other_hand(hand: Hand) -> Hand {
        match hand {
            Hand::Right => Hand::Left,
            Hand::Left => Hand::Right,
        }
    }

    fn every_match_up() -> Vec<MatchUp> {
        Hand::ALL
            .into_iter()
            .flat_map(|batter| Hand::ALL.map(|pitcher| MatchUp { batter, pitcher }))
            .collect()
    }

    /// The figures `step` steps into a pause that began at 0, with a hit landing at `hit` met at
    /// step 10 if there is one.
    fn posed_with(match_up: MatchUp, step: u64, lively: bool, hit: Option<Vec3>) -> FigurePoses {
        let cue = ContactCue {
            step: 10,
            meet_step: 10,
            point: PITCH_CONTACT_POSITION,
            kind: ContactKind::Contact,
            load_held: 0,
        };
        let cues = FigureCues {
            pause_started_step: Some(0),
            contact: hit.map(|_| cue),
            ..FigureCues::default()
        };
        let inputs = FigureInputs {
            step,
            reduced_motion: !lively,
            match_up,
            hit_landing: hit,
            ..FigureInputs::default()
        };
        pose_figures(&FigurePoses::default(), &cues, &inputs)
    }

    #[test]
    fn a_left_handed_pitcher_is_the_reflection_of_a_right_hander_to_the_last_joint() {
        let lefty = MatchUp {
            batter: Hand::Right,
            pitcher: Hand::Left,
        };
        let landing = Vec3::new(14.0, 0.0, 30.0);
        let end = RELEASE_STEP + PITCHER_FOLLOW_THROUGH_STEPS + 40;
        for step in (0..=end).step_by(5) {
            for lively in [false, true] {
                // A hit to the right-hander's left field is a hit to the left-hander's right.
                for hit in [None, Some(landing)] {
                    let right = posed_with(MatchUp::RIGHT_AGAINST_RIGHT, step, lively, hit);
                    let left = posed_with(lefty, step, lively, hit.map(mirror_point));
                    let (right_pose, left_pose) = (
                        right.get(FigureKind::Pitcher),
                        left.get(FigureKind::Pitcher),
                    );
                    let context = format!("step {step}, lively {lively}, hit {hit:?}");
                    assert_eq!(left_pose.hand, Hand::Left, "{context}");
                    assert_eq!(
                        left_pose.pose, right_pose.pose,
                        "{context}: posed right-handed"
                    );
                    let pairs = Joint::ALL
                        .iter()
                        .zip(left_pose.joints().into_iter().zip(right_pose.joints()));
                    for (joint, (left, right)) in pairs {
                        assert_reflected(left, right, &format!("{context} {joint:?}"));
                    }
                    let ball = mirror_point(right.pitcher_ball);
                    assert!(
                        near(left.pitcher_ball, ball, 1e-4),
                        "{context}: the ball it holds"
                    );
                }
            }
        }
    }

    #[test]
    fn a_left_handers_ball_is_in_the_left_hand_at_the_release_and_leaves_it_on_the_path() {
        let lefty = MatchUp {
            batter: Hand::Right,
            pitcher: Hand::Left,
        };
        let release = crate::app::PITCH_RELEASE_POSITION;
        let poses = posed_with(lefty, RELEASE_STEP, false, None);
        let joints = poses.get(FigureKind::Pitcher).joints();
        // The right-handed skeleton's throwing hand, reflected: the figure's left hand.
        let hand = hand_position(&joints, Side::Right);
        assert!(hand.distance(release) <= 0.01, "{hand} vs {release}");
        assert!(
            poses.pitcher_ball.distance(release) <= 0.01,
            "{}",
            poses.pitcher_ball
        );
        // Facing home, a right-hander's glove is on the first-base side; a left-hander's, on the
        // right hand, is on the third-base side.
        let right = posed_with(MatchUp::RIGHT_AGAINST_RIGHT, RELEASE_STEP, false, None);
        let glove_x = |poses: &FigurePoses| {
            poses.get(FigureKind::Pitcher).joints()[Side::Left.elbow().index()]
                .translation
                .x
        };
        assert!(
            glove_x(&right) * glove_x(&poses) < 0.0,
            "the glove on the other side"
        );
        // Before the hands break the ball sits in the glove, on the right hand.
        let early = |match_up| posed_with(match_up, 10, false, None).pitcher_ball;
        let (right_ball, left_ball) = (early(MatchUp::RIGHT_AGAINST_RIGHT), early(lefty));
        assert!(right_ball.x.abs() > 0.05, "{right_ball}");
        assert!(
            near(left_ball, mirror_point(right_ball), 1e-4),
            "{left_ball}"
        );
        // Every pitch leaves from that hand.
        for kind in PitchType::ALL {
            let plan = PitchPlan {
                kind,
                location: Location::MIDDLE,
            };
            let pitch = Pitch::for_match_up(1, Difficulty::Hard, plan, lefty);
            assert!(pitch.position_at(0).distance(hand) <= 0.01, "{kind:?}");
        }
    }

    #[test]
    fn with_the_hands_different_each_figure_follows_its_own_hand() {
        for match_up in every_match_up() {
            for step in [60, RELEASE_STEP, RELEASE_STEP + 30] {
                let poses = posed_with(match_up, step, true, None);
                let context = format!("{match_up:?} step {step}");
                assert_eq!(
                    poses.get(FigureKind::Batter).hand,
                    match_up.batter,
                    "{context}"
                );
                assert_eq!(
                    poses.get(FigureKind::Pitcher).hand,
                    match_up.pitcher,
                    "{context}"
                );
                assert_eq!(
                    poses.get(FigureKind::Catcher).hand,
                    Hand::Right,
                    "{context}"
                );
                // Each is posed as it would be with the other figure of its own hand.
                let batter = MatchUp {
                    pitcher: match_up.batter,
                    ..match_up
                };
                let pitcher = MatchUp {
                    batter: match_up.pitcher,
                    ..match_up
                };
                let alone = |match_up, kind| *posed_with(match_up, step, true, None).get(kind);
                assert_eq!(
                    *poses.get(FigureKind::Batter),
                    alone(batter, FigureKind::Batter),
                    "{context}"
                );
                assert_eq!(
                    *poses.get(FigureKind::Pitcher),
                    alone(pitcher, FigureKind::Pitcher),
                    "{context}"
                );
            }
        }
    }

    #[test]
    fn for_every_match_up_the_mitt_meets_an_unhit_pitch_where_it_really_is() {
        let posed = |pitch: Pitch, since: u64| {
            let cues = FigureCues {
                pause_started_step: Some(0),
                release_step: Some(RELEASE_STEP),
                contact: None,
                passed: Some(pitch),
            };
            let inputs = FigureInputs {
                step: RELEASE_STEP + since,
                reduced_motion: true,
                match_up: pitch.match_up(),
                ..FigureInputs::default()
            };
            pose_figures(&FigurePoses::default(), &cues, &inputs)
        };
        let plans = strikes()
            .chain(chased_pitches())
            .map(|pitch| (pitch_difficulty(&pitch), pitch.plan()));
        for (difficulty, plan) in plans.step_by(3) {
            for match_up in every_match_up() {
                let pitch = Pitch::for_match_up(1, difficulty, plan, match_up);
                let context = format!("{plan:?} {match_up:?}");
                let crossing = pitch.position_at(pitch.plate_step());
                assert!(
                    near(crossing, pitch.location().target(), 1e-4),
                    "{context}: crosses at {crossing}, really at {}",
                    pitch.location().target()
                );
                let held = posed(pitch, pitch.glove_step() + 60);
                assert!(
                    near(held.catcher_ball, pitch.glove_point(), 0.01),
                    "{context}: the mitt is at {}, the ball at {}",
                    held.catcher_ball,
                    pitch.glove_point()
                );
            }
        }
    }

    #[test]
    fn for_every_match_up_an_early_hit_meets_the_ball_at_the_same_step_as_its_mirror() {
        let plans = strikes()
            .chain(chased_pitches())
            .map(|pitch| (pitch_difficulty(&pitch), pitch.plan()));
        let mut waited = 0;
        for (difficulty, plan) in plans {
            for match_up in every_match_up() {
                let mirror = MatchUp {
                    batter: other_hand(match_up.batter),
                    pitcher: other_hand(match_up.pitcher),
                };
                let pitch = Pitch::for_match_up(1, difficulty, plan, match_up);
                let mirrored = Pitch::for_match_up(1, difficulty, plan, mirror);
                assert_eq!(pitch.valid_window(), mirrored.valid_window());
                for step in pitch.valid_window() {
                    let meet = meet_contact_step(&pitch, step);
                    assert_eq!(
                        meet_contact_step(&mirrored, step),
                        meet,
                        "{plan:?} {match_up:?} at {step}"
                    );
                    waited += usize::from(meet > step);
                }
            }
        }
        assert!(waited > 400, "early hits that wait for the ball: {waited}");
    }

    // --- Spec 013 T004: the sheet of poses (research R9) ---

    /// Draws every key pose of the three figures from two sides into one picture, without a browser, to
    /// look at while a shape is tuned: gaps, parts through each other, anything not like a person. Run
    /// it by hand; without `DERBY_SHEET` the picture is `derby-poses.bmp` in the system's temporary folder:
    ///
    /// ```sh
    /// DERBY_SHEET=~/derby-poses.bmp cargo test --lib the_sheet_of_poses -- --ignored
    /// ```
    #[test]
    #[ignore = "draws a picture to look at"]
    fn the_sheet_of_poses() {
        let rows = [
            (FigureKind::Batter, batter_key_poses()),
            (FigureKind::Pitcher, pitcher_key_poses()),
            (FigureKind::Catcher, catcher_key_poses()),
        ];
        // From ahead of the figure and a little to its left, and from its right.
        let sides = [Vec3::new(0.35, 0.25, 1.0), Vec3::new(-1.0, 0.25, 0.3)];
        let mut sheet = Sheet::new(UVec2::new(8, (rows.len() * sides.len()) as u32));
        for (row, (kind, poses)) in rows.iter().enumerate() {
            for (column, pose) in poses.iter().enumerate() {
                for (side, from) in sides.iter().enumerate() {
                    let cell = UVec2::new(column as u32, (row * sides.len() + side) as u32);
                    sheet.draw(cell, *kind, pose, *from);
                }
            }
        }
        let path = std::env::var_os("DERBY_SHEET").map_or_else(
            || std::env::temp_dir().join("derby-poses.bmp"),
            std::path::PathBuf::from,
        );
        std::fs::write(&path, sheet.bmp()).expect("the picture is written");
        println!("{}", path.display());
    }

    /// The stance, the deepest load, contact at the earliest, middle and latest moment, the arms long
    /// after it, the finish, and the turn to watch a hit.
    fn batter_key_poses() -> [Pose; 8] {
        let contact = |step| batter_contact_pose(met_ball(step));
        let middle = contact(PITCH_IDEAL_CONTACT_STEP);
        let finish = batter_follow_through(&middle, BATTER_FOLLOW_THROUGH_STEPS as f32);
        let mut watching = finish;
        let far_to_the_side = Vec3::new(-60.0, 0.0, 30.0);
        watch_ball(
            &mut watching,
            FigureKind::Batter.anchor(),
            far_to_the_side,
            1.0,
        );
        [
            batter_stance(),
            batter_coil(),
            contact(PITCH_WINDOW_START).pose,
            middle.pose,
            contact(PITCH_WINDOW_END).pose,
            batter_follow_through(&middle, 4.0),
            finish,
            watching,
        ]
    }

    /// The windup's keyframes after the set, to the fielding stance.
    fn pitcher_key_poses() -> [Pose; 8] {
        [
            SET_END_STEP,
            55,
            LEG_LIFT_PEAK_STEP,
            HANDS_BREAK_STEP,
            ARM_COCK_STEP,
            RELEASE_STEP,
            RELEASE_STEP + 15,
            RELEASE_STEP + PITCHER_FOLLOW_THROUGH_STEPS,
        ]
        .map(|step| pitcher_pose(step as f32))
    }

    /// The crouch, the lowest, the highest and the two widest catches, and rising to watch a hit.
    fn catcher_key_poses() -> [Pose; 8] {
        let catches: Vec<Vec3> = chased_pitches()
            .map(|pitch| catch_point(Some(&pitch)))
            .collect();
        let most = |way: Vec3| {
            let far = |a: &&Vec3, b: &&Vec3| a.dot(way).total_cmp(&b.dot(way));
            catcher_crouch_reaching(*catches.iter().max_by(far).expect("a pitch"))
        };
        [
            catcher_crouch(),
            most(Vec3::NEG_Y),
            most(Vec3::Y),
            most(Vec3::X),
            most(Vec3::NEG_X),
            catcher_pose(0.35),
            catcher_pose(0.65),
            catcher_risen(),
        ]
    }

    /// A picture in cells of one pose each, which keeps the nearest surface at each dot.
    struct Sheet {
        size: UVec2,
        /// Each dot's color, from 0 to 1, and how near the eye it is.
        dots: Vec<(Vec3, f32)>,
    }

    impl Sheet {
        /// Dots to a dot of the picture, each way, so that edges are smooth.
        const FINE: u32 = 2;
        const CELL: UVec2 = UVec2::new(290 * Self::FINE, 250 * Self::FINE);
        /// Dots to a unit of the figures.
        const SCALE: f32 = 92.0 * Self::FINE as f32;
        const GRASS: Vec3 = Vec3::new(0.36, 0.60, 0.40);

        fn new(cells: UVec2) -> Self {
            let size = cells * Self::CELL;
            Self {
                size,
                dots: vec![(Self::GRASS, f32::NEG_INFINITY); size.element_product() as usize],
            }
        }

        fn dot(&mut self, x: u32, y: u32) -> &mut (Vec3, f32) {
            &mut self.dots[(y * self.size.x + x) as usize]
        }

        /// Draws the posed figure in a cell, seen `from` a direction in the figure's own frame.
        fn draw(&mut self, cell: UVec2, kind: FigureKind, pose: &Pose, from: Vec3) {
            let anchor = kind.anchor();
            let eye = (anchor.rotation * from).normalize();
            let right = Vec3::Y.cross(eye).normalize();
            // Across the cell, up it, and nearness.
            let seen = Mat3::from_cols(right, eye.cross(right), eye).transpose();
            let middle =
                anchor.translation + anchor.rotation * pose.root.with_y(0.0) + Vec3::Y * 1.1;
            let corner = (cell * Self::CELL).as_vec2();
            let center = corner + Self::CELL.as_vec2() * 0.5;
            let place = |point: Vec3| {
                let at = seen * (point - middle) * Self::SCALE;
                Vec3::new(center.x + at.x, center.y - at.y, at.z)
            };
            let bounds = Rect::from_corners(corner, corner + Self::CELL.as_vec2());
            let joints = forward_kinematics(anchor, pose);
            for part in drawn::parts_of(kind) {
                let joint = joints[part.joint.index()];
                for triangle in &part.triangles {
                    let at =
                        triangle.map(|corner| place(joint.transform_point(part.points[corner])));
                    let facing = triangle.map(|corner| joint.rotation * part.facings[corner]);
                    self.fill(at, bounds, |shares| {
                        let facing =
                            facing[0] * shares.x + facing[1] * shares.y + facing[2] * shares.z;
                        lit(part.finish, facing.normalize(), eye)
                    });
                }
            }
        }

        /// Fills a triangle where it is the nearest so far. As in the game, one seen from behind is not
        /// drawn, so a part that is inside out shows.
        fn fill(&mut self, at: [Vec3; 3], bounds: Rect, color: impl Fn(Vec3) -> Vec3) {
            let [a, b, c] = at.map(Vec3::xy);
            // Down the picture is positive, so a triangle that faces the eye goes round the other way.
            let area = (b - a).perp_dot(c - a);
            if area >= 0.0 {
                return;
            }
            let low = a.min(b).min(c).max(bounds.min).floor().as_uvec2();
            let high = a.max(b).max(c).min(bounds.max).ceil().as_uvec2();
            for y in low.y..high.y {
                for x in low.x..high.x {
                    let dot = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                    let shares = Vec3::new(
                        (c - b).perp_dot(dot - b),
                        (a - c).perp_dot(dot - c),
                        (b - a).perp_dot(dot - a),
                    ) / area;
                    let near = shares.dot(Vec3::new(at[0].z, at[1].z, at[2].z));
                    let kept = self.dot(x, y);
                    if shares.min_element() >= 0.0 && near > kept.1 {
                        *kept = (color(shares), near);
                    }
                }
            }
        }

        /// The picture as an uncompressed `.bmp`: a header, then rows from the bottom up.
        fn bmp(mut self) -> Vec<u8> {
            const HEADER: u32 = 54;
            let UVec2 {
                x: width,
                y: height,
            } = self.size / Self::FINE;
            // Each row is a multiple of four bytes.
            let row = (width * 3).next_multiple_of(4);
            let size = HEADER + row * height;
            let mut file = b"BM".to_vec();
            for number in [size, 0, HEADER, 40, width, height] {
                file.extend(number.to_le_bytes());
            }
            // One layer of 24-bit colors, then six numbers that do not matter here.
            file.extend([1, 0, 24, 0]);
            file.extend([0; 24]);
            for y in (0..height).rev() {
                let start = file.len();
                for x in 0..width {
                    let mut sum = Vec3::ZERO;
                    for fine in 0..Self::FINE * Self::FINE {
                        let across = x * Self::FINE + fine % Self::FINE;
                        let down = y * Self::FINE + fine / Self::FINE;
                        sum += self.dot(across, down).0;
                    }
                    let color = sum / (Self::FINE * Self::FINE) as f32 * 255.0;
                    file.extend([color.z as u8, color.y as u8, color.x as u8]);
                }
                file.resize(start + row as usize, 0);
            }
            file
        }
    }

    /// About how the game lights a finish: the stadium's sun, and light from all round.
    fn lit(finish: Finish, facing: Vec3, eye: Vec3) -> Vec3 {
        let sun = Vec3::new(-0.38, 0.76, -0.53).normalize();
        let light = 0.38 + 0.70 * facing.dot(sun).max(0.0) + 0.10 * facing.y;
        let smooth = 1.0 - finish.roughness;
        let shine = facing.dot((sun + eye).normalize()).max(0.0);
        let shine = shine.powf(4.0 + 60.0 * smooth) * smooth * 0.8;
        (finish.color.to_srgba().to_vec3() * light + shine).clamp(Vec3::ZERO, Vec3::ONE)
    }
}
