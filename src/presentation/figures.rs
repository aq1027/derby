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
pub const BATTER_ANCHOR: Vec3 =
    Vec3::new(BATTER_SPINE_OFF_PITCH_LINE, 0.13, PITCH_CONTACT_POSITION.z);
const _: () = assert!(BATTER_ANCHOR.x > 0.0, "the batter is right-handed (+X box)");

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
        let t = t.clamp(0.0, 1.0);
        let mut joints = a.joints;
        for (joint, target) in joints.iter_mut().zip(b.joints) {
            *joint = joint.slerp(target, t).normalize();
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

#[cfg(test)]
mod tests {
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
}
