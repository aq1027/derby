//! The players' bodies (spec 013 contracts/players-look.md): smooth, rounded parts, made in code
//! from short lists of rings, as the bat is made from its widths (research R1).

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;

use crate::game::pitching::Hand;
use crate::platform::persistence::{PlayerSettings, SkinTone, TeamColor};
use crate::presentation::bat::{Finish, PICTURE_EDGE_COLOR, PICTURE_EDGE_DOTS, picture};
use crate::presentation::figures::{
    BAT_BOTTOM_HAND, BAT_TOP_HAND, BATTING_GLOVE_COLOR, DARK_COLOR, FigureKind, HAND_REACH, Joint,
    MITT_COLOR, PANTS_COLOR, Pose, Side, THIGH_LENGTH, UPPER_ARM_LENGTH, abduct,
    forward_kinematics,
};

/// Flat sides round a shape. A multiple of four, so a shape on its joint's line is its own mirror
/// image, and its rings are as wide and as deep as they say.
const SIDES: u32 = 20;
/// Two neighbouring surfaces closer than this (cosine of the angle between them, about 40 degrees)
/// are shaded as one smooth surface; others keep their edge.
const SMOOTH_BELOW: f32 = 0.76;

// --- Rings and shapes (data-model.md `Ring and part`) ---

/// One level of a shape: an oval, whose front (+Z) and back (-Z) can be of different depths.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ring {
    /// Along the shape.
    pub height: f32,
    pub half_width: f32,
    pub front: f32,
    pub back: f32,
}

/// A ring with one depth for its front and back.
pub const fn ring(height: f32, half_width: f32, depth: f32) -> Ring {
    oval(height, half_width, depth, depth)
}

pub const fn oval(height: f32, half_width: f32, front: f32, back: f32) -> Ring {
    Ring {
        height,
        half_width,
        front,
        back,
    }
}

impl Ring {
    /// The depth on the side of the ring where `sin` is.
    fn depth(self, sin: f32) -> f32 {
        if sin < 0.0 { self.back } else { self.front }
    }

    fn point(self, side: u32) -> Vec3 {
        let (sin, cos) = round(side);
        Vec3::new(cos * self.half_width, self.height, sin * self.depth(sin))
    }

    fn is_inside(self, outer: Ring) -> bool {
        self.half_width < outer.half_width && self.front < outer.front && self.back < outer.back
    }
}

/// The sine and cosine of the way round to `side`. The last side is the first again, to the last
/// digit, so the seam is closed.
fn round(side: u32) -> (f32, f32) {
    ((side % SIDES) as f32 / SIDES as f32 * TAU).sin_cos()
}

/// An end of a shape, by its list of rings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    First,
    Last,
}

/// Rings from one end to the other, with a smooth skin over them, closed at both ends.
#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    pub rings: Vec<Ring>,
    /// Where it is in the joint's frame, after its turn.
    pub place: Vec3,
    pub turn: Quat,
    /// The end whose rings go back into the shape from its rim, such as a mitt's pocket.
    pub hollow: Option<End>,
}

impl Shape {
    /// A shape on its joint's line.
    pub fn new(rings: impl Into<Vec<Ring>>) -> Self {
        Self {
            rings: rings.into(),
            place: Vec3::ZERO,
            turn: Quat::IDENTITY,
            hollow: None,
        }
    }

    /// The shape moved by `by`.
    pub fn at(mut self, by: Vec3) -> Self {
        self.place += by;
        self
    }

    /// The shape turned where it is, about the point its heights are measured from.
    pub fn turned(mut self, by: Quat) -> Self {
        self.turn = by * self.turn;
        self
    }

    pub fn hollow(mut self, end: End) -> Self {
        self.hollow = Some(end);
        self
    }

    /// The rule of data-model.md `Ring and part` that the shape breaks, if any.
    pub fn check(&self) -> Result<(), &'static str> {
        let mut rings = self.rings.clone();
        if self.hollow == Some(End::First) {
            rings.reverse();
        }
        let [first, second, ..] = rings[..] else {
            return Err("a shape has at least two rings");
        };
        let sizes = |ring: &Ring| [ring.half_width, ring.front, ring.back];
        if !rings.iter().all(|ring| ring.height.is_finite())
            || !rings.iter().flat_map(sizes).all(|size| size > 0.0)
        {
            return Err("widths and depths are above 0");
        }
        // Heights from the closed end, toward the other.
        let way = (second.height - first.height).signum();
        for ring in &mut rings {
            ring.height = (ring.height - first.height) * way;
        }
        let last = rings.len() - 1;
        let rim = rings
            .windows(2)
            .position(|pair| pair[1].height <= pair[0].height)
            .unwrap_or(last);
        let (outside, inside) = (&rings[..=rim], &rings[rim..]);
        if self.hollow.is_none() {
            return if rim == last {
                Ok(())
            } else {
                Err("heights go one way only")
            };
        }
        if rim == 0 || rim == last || inside.windows(2).any(|p| p[1].height >= p[0].height) {
            return Err("a hollow goes up to its rim, then back into the shape");
        }
        const THROUGH: Result<(), &str> = Err("a hollow never comes out at the other side");
        let floor = rings[last].height;
        if floor <= 0.0 {
            return THROUGH;
        }
        let mut beside = rings
            .iter()
            .map(|ring| ring.height)
            .filter(|height| (floor..rings[rim].height).contains(height));
        if beside.any(|at| !ring_at(inside, at).is_inside(ring_at(outside, at))) {
            return THROUGH;
        }
        Ok(())
    }
}

/// The ring that the straight stretches between `rings` have at `height`, which is between two of them.
fn ring_at(rings: &[Ring], height: f32) -> Ring {
    let pair = rings
        .windows(2)
        .find(|pair| (pair[0].height - height) * (pair[1].height - height) <= 0.0)
        .expect("a height within the rings");
    let share = (height - pair[0].height) / (pair[1].height - pair[0].height);
    let between = |a: f32, b: f32| a + (b - a) * share;
    oval(
        height,
        between(pair[0].half_width, pair[1].half_width),
        between(pair[0].front, pair[1].front),
        between(pair[0].back, pair[1].back),
    )
}

// --- The skin (contracts/players-look.md `Shape`, `Sides`) ---

/// One mesh of the smooth skins over all the shapes. It has a `Cuboid`'s attributes and index type, so
/// it draws with the graphics program the figures already use (research R5).
pub fn skin(shapes: &[Shape]) -> Mesh {
    let mut surface = Surface::default();
    for shape in shapes {
        surface.cover(shape);
    }
    let uvs = vec![[0.0_f32, 0.0]; surface.positions.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, surface.positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, surface.normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(surface.indices))
}

/// The mesh reflected to the other side (X), for a part that a left-handed figure wears the other way
/// round. Its triangles are turned over too, so it still faces outward.
pub fn mirrored(mut mesh: Mesh) -> Mesh {
    for attribute in [Mesh::ATTRIBUTE_POSITION, Mesh::ATTRIBUTE_NORMAL] {
        let values = mesh.attribute_mut(attribute);
        let Some(VertexAttributeValues::Float32x3(values)) = values else {
            panic!("a part's points and directions are three numbers each");
        };
        for value in values {
            value[0] = -value[0];
        }
    }
    let Some(Indices::U32(indices)) = mesh.indices_mut() else {
        panic!("a part's triangles are listed");
    };
    for triangle in indices.as_chunks_mut::<3>().0 {
        triangle.swap(1, 2);
    }
    mesh
}

#[derive(Default)]
struct Surface {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    indices: Vec<u32>,
}

impl Surface {
    fn cover(&mut self, shape: &Shape) {
        debug_assert_eq!(shape.check(), Ok(()), "{shape:?}");
        let rings = &shape.rings;
        let last = rings.len() - 1;
        // Which way the outside goes: +1 up, -1 down. A hollow end goes the other way.
        let (from, to) = match shape.hollow {
            Some(End::First) => (last - 1, last),
            _ => (0, 1),
        };
        let way = (rings[to].height - rings[from].height).signum();
        // The directions out of the two flat ends.
        let ends = [Vec3::NEG_Y * way, Vec3::Y * way];

        for stretch in 0..last {
            let first = self.positions.len() as u32;
            for side in 0..=SIDES {
                let out = |stretch: usize, ring: usize| {
                    let pair = [rings[stretch], rings[stretch + 1]];
                    outward(rings[ring], pair, side) * way
                };
                let before = match stretch {
                    0 => ends[0],
                    _ => out(stretch - 1, stretch),
                };
                let after = match stretch + 1 {
                    ring if ring == last => ends[1],
                    ring => out(ring, ring),
                };
                for (ring, other) in [(stretch, before), (stretch + 1, after)] {
                    let own = out(stretch, ring);
                    self.point(shape, rings[ring].point(side), blended(own, other));
                }
            }
            for side in 0..SIDES {
                let corner = first + side * 2;
                self.triangle([corner, corner + 1, corner + 2], way);
                self.triangle([corner + 2, corner + 1, corner + 3], way);
            }
        }
        for (ring, end, order) in [(0, ends[0], way), (last, ends[1], -way)] {
            let middle = self.positions.len() as u32;
            let pair = [rings[ring.max(1) - 1], rings[ring.max(1)]];
            self.point(shape, Vec3::Y * rings[ring].height, end);
            for side in 0..=SIDES {
                let beside = outward(rings[ring], pair, side) * way;
                self.point(shape, rings[ring].point(side), blended(end, beside));
            }
            for side in 1..=SIDES {
                self.triangle([middle, middle + side, middle + side + 1], order);
            }
        }
    }

    /// Adds a point of `shape` and the direction it faces, in the joint's frame.
    fn point(&mut self, shape: &Shape, at: Vec3, facing: Vec3) {
        let at = shape.place + shape.turn * at;
        self.positions.push(at.to_array());
        self.normals.push((shape.turn * facing).to_array());
    }

    /// Adds a triangle that faces outward in this order if `order` is positive, or in the opposite one.
    fn triangle(&mut self, [a, b, c]: [u32; 3], order: f32) {
        self.indices
            .extend(if order > 0.0 { [a, b, c] } else { [a, c, b] });
    }
}

/// The direction out of the stretch between a `pair` of rings, at one `side` of the ring `at`, for a
/// shape that goes up. It is at right angles to the way round the ring and the way along the stretch.
fn outward(at: Ring, [from, to]: [Ring; 2], side: u32) -> Vec3 {
    let (sin, cos) = round(side);
    let depth = at.depth(sin);
    let rise = to.height - from.height;
    let wider = to.half_width - from.half_width;
    let deeper = to.depth(sin) - from.depth(sin);
    Vec3::new(
        depth * cos * rise,
        -(depth * wider * cos * cos + at.half_width * deeper * sin * sin),
        at.half_width * sin * rise,
    )
    .normalize()
}

/// A surface's direction, blended with its neighbour's where the two are smooth together.
fn blended(own: Vec3, other: Vec3) -> Vec3 {
    if own.dot(other) > SMOOTH_BELOW {
        (own + other).normalize()
    } else {
        own
    }
}

// --- What the parts are made of (research R4) ---

/// The picked colors a figure wears (data-model.md `Picks`, `Derived`). The same in every theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Look {
    pub team: TeamColor,
    pub skin: SkinTone,
}

impl Look {
    /// What the figure wears with these settings: the batter the picks, and the other team red, or blue
    /// against red.
    pub fn of(kind: FigureKind, settings: &PlayerSettings) -> Self {
        match kind {
            FigureKind::Batter => Self {
                team: settings.team_color,
                skin: settings.skin_tone,
            },
            FigureKind::Pitcher | FigureKind::Catcher => Self {
                team: if settings.team_color == TeamColor::Red {
                    TeamColor::Blue
                } else {
                    TeamColor::Red
                },
                skin: SkinTone::Light,
            },
        }
    }

    /// Every look there is.
    pub fn all() -> impl Iterator<Item = Self> {
        TeamColor::ALL
            .into_iter()
            .flat_map(|team| SkinTone::ALL.map(|skin| Self { team, skin }))
    }
}

fn team_color(team: TeamColor) -> Color {
    match team {
        TeamColor::Blue => Color::srgb(0.08, 0.15, 0.71),
        TeamColor::Red => Color::srgb(0.72, 0.17, 0.10),
        TeamColor::Green => Color::srgb(0.05, 0.38, 0.17),
        TeamColor::Purple => Color::srgb(0.32, 0.12, 0.55),
        TeamColor::Orange => Color::srgb(0.90, 0.40, 0.05),
        TeamColor::Black => Color::srgb(0.05, 0.05, 0.06),
    }
}

fn skin_color(skin: SkinTone) -> Color {
    match skin {
        SkinTone::Fair => Color::srgb(0.93, 0.76, 0.64),
        SkinTone::Light => Color::srgb(0.80, 0.60, 0.45),
        SkinTone::Tan => Color::srgb(0.66, 0.45, 0.30),
        SkinTone::Brown => Color::srgb(0.45, 0.28, 0.18),
        SkinTone::Dark => Color::srgb(0.26, 0.16, 0.11),
    }
}

/// What a part looks to be made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stuff {
    /// The jersey, sleeves, socks and cap.
    TeamCloth,
    /// The helmet: the team's color, hard and shiny.
    Shell,
    Skin,
    Pants,
    BattingGlove,
    /// Shoes and belt.
    DarkLeather,
    /// The pitcher's glove and the catcher's mitt.
    Leather,
    /// The catcher's mask, chest protector and shin guards.
    DarkGear,
}

impl Stuff {
    pub const ALL: [Stuff; 8] = [
        Stuff::TeamCloth,
        Stuff::Shell,
        Stuff::Skin,
        Stuff::Pants,
        Stuff::BattingGlove,
        Stuff::DarkLeather,
        Stuff::Leather,
        Stuff::DarkGear,
    ];

    /// How it takes the light, on a figure with this look.
    pub fn finish(self, look: Look) -> Finish {
        let (color, roughness, reflectance) = match self {
            Stuff::TeamCloth => (team_color(look.team), 0.85, 0.15),
            Stuff::Shell => (team_color(look.team), 0.25, 0.5),
            Stuff::Skin => (skin_color(look.skin), 0.7, 0.2),
            Stuff::Pants => (PANTS_COLOR, 0.9, 0.15),
            Stuff::BattingGlove => (BATTING_GLOVE_COLOR, 0.7, 0.2),
            Stuff::DarkLeather => (DARK_COLOR, 0.7, 0.2),
            Stuff::Leather => (MITT_COLOR, 0.8, 0.2),
            Stuff::DarkGear => (DARK_COLOR, 0.6, 0.2),
        };
        Finish {
            color,
            metallic: 0.0,
            roughness,
            reflectance,
        }
    }
}

// --- Parts (data-model.md `Ring and part`, `Figures`) ---

/// What hangs on one joint in one finish. Sizes are in the joint's frame: +Y up, +Z ahead and +X to
/// the figure's left.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub joint: Joint,
    pub shapes: Vec<Shape>,
    pub stuff: Stuff,
    /// Whether it is not its own mirror image, so that a left-handed figure wears its reflection.
    pub has_side: bool,
}

impl Part {
    fn new(joint: Joint, stuff: Stuff, shapes: impl Into<Vec<Shape>>) -> Self {
        Self {
            joint,
            shapes: shapes.into(),
            stuff,
            has_side: false,
        }
    }

    fn with_a_side(mut self) -> Self {
        self.has_side = true;
        self
    }
}

/// The figure's parts, right-handed. The parts that meet at a joint overlap by that joint's rule
/// (contracts/players-look.md `Shape`), so no pose opens a gap.
pub fn parts(kind: FigureKind) -> Vec<Part> {
    use Stuff::*;
    let mut parts = body();
    match kind {
        FigureKind::Batter => {
            parts.push(Part::new(Joint::Neck, Shell, [helmet(), brim()]));
            parts.push(Part::new(Joint::Neck, Shell, [ear_flap()]).with_a_side());
            for side in Side::BOTH {
                parts.push(Part::new(side.elbow(), Skin, [forearm()]));
                parts.push(Part::new(side.elbow(), BattingGlove, [cuff()]));
            }
            // The hands are on the bat, so they stay closed round it however the arms move.
            parts.extend([BAT_BOTTOM_HAND, BAT_TOP_HAND].map(|along| {
                let fist = fist().at(Vec3::Z * along);
                Part::new(Joint::Grip, BattingGlove, [fist])
            }));
        }
        FigureKind::Pitcher => parts.extend([
            Part::new(Joint::Neck, TeamCloth, cap()),
            Part::new(Joint::ElbowR, Skin, bare_forearm_and_hand()),
            Part::new(Joint::ElbowL, Skin, [gloved_forearm()]),
            Part::new(Joint::ElbowL, Leather, glove()).with_a_side(),
        ]),
        FigureKind::Catcher => {
            parts.extend([
                Part::new(Joint::Neck, Shell, [helmet()]),
                Part::new(Joint::Neck, DarkGear, mask()),
                Part::new(Joint::Spine, DarkGear, [chest_protector()]),
                Part::new(Joint::ElbowR, Skin, bare_forearm_and_hand()),
                Part::new(Joint::ElbowL, Skin, [gloved_forearm()]),
                Part::new(Joint::ElbowL, Leather, [mitt()]),
            ]);
            let guards = Side::BOTH.map(|side| Part::new(side.knee(), DarkGear, [shin_guard()]));
            parts.extend(guards);
        }
    }
    parts
}

/// What all three figures have: the body, the uniform, and the arms down to the elbows.
fn body() -> Vec<Part> {
    use Stuff::*;
    let mut parts = vec![
        Part::new(Joint::Pelvis, Pants, [seat()]),
        Part::new(Joint::Pelvis, DarkLeather, [belt()]),
        Part::new(Joint::Spine, TeamCloth, jersey()),
        Part::new(Joint::Neck, Skin, head()),
    ];
    for side in Side::BOTH {
        parts.extend([
            Part::new(side.shoulder(), TeamCloth, [sleeve()]),
            Part::new(side.shoulder(), Skin, [upper_arm()]),
            Part::new(side.hip(), Pants, [thigh()]),
            Part::new(side.knee(), Pants, [shin()]),
            Part::new(side.knee(), TeamCloth, [sock()]),
            Part::new(side.knee(), DarkLeather, [shoe()]),
        ]);
    }
    parts
}

/// Steps from the middle of a ball to its end.
const ROUND_STEPS: usize = 5;

/// The rings of the top half of a ball round `at`, from its end down to just above its middle.
fn round_top(at: f32, half_width: f32, depth: f32, up: f32) -> impl Iterator<Item = Ring> {
    (1..=ROUND_STEPS).map(move |step| {
        let (sin, cos) = (step as f32 / ROUND_STEPS as f32 * FRAC_PI_2).sin_cos();
        ring(at + up * cos, half_width * sin, depth * sin)
    })
}

/// A ball that can be longer one way than another.
fn ball(half_width: f32, half_height: f32, depth: f32) -> Shape {
    let rings: Vec<Ring> = (1..2 * ROUND_STEPS)
        .map(|step| {
            let (sin, cos) = (step as f32 / (2 * ROUND_STEPS) as f32 * PI).sin_cos();
            ring(half_height * cos, half_width * sin, depth * sin)
        })
        .collect();
    Shape::new(rings)
}

/// A limb hanging from the joint: a ball of radius `top` round it, the rings `between`, and a ball of
/// radius `bottom` round the joint at its other end.
fn limb(top: f32, between: &[Ring], bottom: f32, length: f32) -> Shape {
    let mut rings: Vec<Ring> = round_top(0.0, top, top, top).collect();
    rings.extend(between);
    let end: Vec<Ring> = round_top(0.0, bottom, bottom, bottom).collect();
    rings.extend(end.into_iter().rev().map(|each| Ring {
        height: -length - each.height,
        ..each
    }));
    Shape::new(rings)
}

// The head and what is on it: on the neck joint, whose ball the neck holds.

/// The head with its jaw, the neck, a nose and two ears. No eyes and no mouth (FR-004).
fn head() -> [Shape; 5] {
    let head = Shape::new([
        oval(0.292, 0.03, 0.03, 0.04),
        oval(0.28, 0.058, 0.06, 0.075),
        oval(0.25, 0.080, 0.088, 0.102),
        oval(0.20, 0.088, 0.100, 0.110),
        oval(0.15, 0.085, 0.100, 0.103),
        oval(0.105, 0.077, 0.098, 0.080),
        oval(0.07, 0.062, 0.095, 0.055),
        oval(0.05, 0.045, 0.085, 0.04),
        oval(0.042, 0.02, 0.05, 0.02),
    ]);
    let neck = Shape::new([
        ring(0.10, 0.052, 0.052),
        ring(0.03, 0.054, 0.055),
        ring(-0.03, 0.062, 0.062),
        ring(-0.05, 0.052, 0.052),
        ring(-0.062, 0.028, 0.028),
    ]);
    let nose = Shape::new([
        ring(0.030, 0.006, 0.010),
        ring(0.0, 0.012, 0.018),
        ring(-0.022, 0.017, 0.026),
        ring(-0.032, 0.012, 0.014),
    ])
    .at(Vec3::new(0.0, 0.165, 0.098));
    let ear = |x: f32| ball(0.012, 0.030, 0.019).at(Vec3::new(x, 0.165, -0.008));
    [head, neck, nose, ear(0.088), ear(-0.088)]
}

/// The helmet's shell.
fn helmet() -> Shape {
    const LOW: f32 = 0.035;
    let mut rings: Vec<Ring> = round_top(0.0, 0.106, 0.128, 0.118).collect();
    rings.push(ring(-LOW, 0.106, 0.128));
    rings.push(ring(-LOW - 0.002, 0.095, 0.115));
    Shape::new(rings).at(Vec3::new(0.0, 0.215, -0.004))
}

/// The helmet's brim.
fn brim() -> Shape {
    slab(0.006, 0.088, 0.131)
        .turned(Quat::from_rotation_x(0.16))
        .at(Vec3::new(0.0, 0.202, 0.062))
}

/// A thin, level slab with a round front, which goes back into what it is on.
fn slab(half_height: f32, half_width: f32, front: f32) -> Shape {
    const EDGE: f32 = 0.004;
    let edge = |height| oval(height, half_width - EDGE, front - EDGE + 0.001, 0.02);
    Shape::new([
        edge(half_height),
        oval(0.0, half_width, front, 0.02),
        edge(-half_height),
    ])
}

/// The pitcher's cap, closer to the head than a helmet, and its longer brim.
fn cap() -> [Shape; 2] {
    let mut rings: Vec<Ring> = round_top(0.0, 0.096, 0.112, 0.104).collect();
    rings.push(oval(-0.030, 0.097, 0.110, 0.118));
    rings.push(ring(-0.032, 0.085, 0.095));
    let crown = Shape::new(rings).at(Vec3::Y * 0.215);
    let brim = slab(0.006, 0.080, 0.150)
        .turned(Quat::from_rotation_x(0.20))
        .at(Vec3::new(0.0, 0.200, 0.060));
    [crown, brim]
}

/// The catcher's mask: bars round the face, from ear to ear and from the brow to the chin. Each is the
/// round front of a slab, whose back is in the head.
fn mask() -> [Shape; 7] {
    let across =
        |height, thick, half_width, front| slab(thick, half_width, front).at(Vec3::Y * height);
    let down = |x: f32| {
        slab(0.006, 0.120, 0.152)
            .turned(Quat::from_rotation_z(FRAC_PI_2))
            .at(Vec3::new(x, 0.115, 0.0))
    };
    [
        across(0.198, 0.016, 0.113, 0.142),
        across(0.150, 0.006, 0.108, 0.154),
        across(0.110, 0.006, 0.102, 0.152),
        across(0.072, 0.006, 0.092, 0.144),
        across(0.036, 0.015, 0.078, 0.128),
        down(0.034),
        down(-0.034),
    ]
}

/// The helmet's flap over the left ear, which a right-hander turns to the pitcher.
fn ear_flap() -> Shape {
    Shape::new([
        ring(0.05, 0.012, 0.050),
        ring(0.0, 0.014, 0.058),
        ring(-0.05, 0.013, 0.050),
        ring(-0.085, 0.010, 0.034),
        ring(-0.095, 0.004, 0.015),
    ])
    .turned(Quat::from_rotation_z(0.06))
    .at(Vec3::new(0.098, 0.175, 0.0))
}

// The body: on the spine joint, at the waist, and on the pelvis joint.

/// The jersey: the body, whose round bottom can turn and lean in the belt, and the shoulders from one
/// arm to the other. Its back is deep enough to cover the elbow that folds into it at the finish.
fn jersey() -> [Shape; 2] {
    let body = Shape::new([
        ring(0.585, 0.058, 0.060),
        oval(0.572, 0.080, 0.066, 0.072),
        oval(0.555, 0.135, 0.070, 0.080),
        oval(0.530, 0.215, 0.078, 0.084),
        oval(0.495, 0.275, 0.090, 0.092),
        oval(0.45, 0.285, 0.106, 0.112),
        oval(0.40, 0.262, 0.122, 0.128),
        oval(0.33, 0.224, 0.128, 0.136),
        oval(0.25, 0.194, 0.126, 0.134),
        oval(0.16, 0.166, 0.122, 0.128),
        oval(0.08, 0.152, 0.121, 0.126),
        // Inside the belt and the seat from here down.
        oval(0.01, 0.150, 0.121, 0.127),
        oval(-0.035, 0.142, 0.104, 0.120),
        oval(-0.065, 0.112, 0.082, 0.090),
        oval(-0.078, 0.060, 0.042, 0.042),
    ]);
    // Along the shoulders: its heights go from the right to the left.
    let shoulder = |x: f32, up: f32, depth: f32| ring(x, up, depth);
    let yoke = Shape::new([
        shoulder(0.330, 0.030, 0.030),
        shoulder(0.314, 0.050, 0.050),
        shoulder(0.285, 0.066, 0.064),
        shoulder(0.230, 0.071, 0.069),
        shoulder(0.120, 0.090, 0.072),
        shoulder(-0.120, 0.090, 0.072),
        shoulder(-0.230, 0.071, 0.069),
        shoulder(-0.285, 0.066, 0.064),
        shoulder(-0.314, 0.050, 0.050),
        shoulder(-0.330, 0.030, 0.030),
    ])
    .turned(Quat::from_rotation_z(-FRAC_PI_2))
    .at(Vec3::Y * 0.478);
    [body, yoke]
}

/// The catcher's chest protector: padded rolls over the front of the jersey, their backs in it.
fn chest_protector() -> Shape {
    let pad = |height, half_width, front| oval(height, half_width, front, 0.02);
    Shape::new([
        pad(0.545, 0.050, 0.085),
        pad(0.525, 0.120, 0.118),
        pad(0.480, 0.175, 0.138),
        pad(0.415, 0.190, 0.150),
        pad(0.400, 0.184, 0.140),
        pad(0.385, 0.190, 0.154),
        pad(0.305, 0.176, 0.160),
        pad(0.290, 0.168, 0.149),
        pad(0.275, 0.174, 0.161),
        pad(0.195, 0.156, 0.158),
        pad(0.180, 0.150, 0.147),
        pad(0.165, 0.154, 0.157),
        pad(0.070, 0.138, 0.153),
        pad(0.020, 0.115, 0.146),
        pad(0.005, 0.070, 0.100),
    ])
}

fn seat() -> Shape {
    Shape::new([
        ring(0.095, 0.145, 0.120),
        ring(0.075, 0.156, 0.132),
        oval(0.04, 0.168, 0.134, 0.138),
        oval(-0.02, 0.186, 0.130, 0.146),
        oval(-0.07, 0.185, 0.118, 0.138),
        oval(-0.11, 0.150, 0.094, 0.106),
        oval(-0.135, 0.080, 0.060, 0.060),
    ])
}

/// Nearly round, like the jersey's waist, so that the body can turn in it and not come through.
fn belt() -> Shape {
    Shape::new([
        ring(0.105, 0.150, 0.127),
        ring(0.104, 0.160, 0.137),
        ring(0.070, 0.163, 0.139),
        ring(0.069, 0.150, 0.127),
    ])
}

// The arms: the upper arm on the shoulder joint, the forearm and the glove's cuff on the elbow.

fn sleeve() -> Shape {
    let mut rings: Vec<Ring> = round_top(0.0, 0.076, 0.076, 0.076).collect();
    rings.extend([
        oval(-0.045, 0.081, 0.083, 0.081),
        oval(-0.10, 0.083, 0.090, 0.084),
        oval(-0.15, 0.081, 0.089, 0.082),
        oval(-0.215, 0.078, 0.084, 0.080),
        ring(-0.216, 0.056, 0.056),
    ]);
    Shape::new(rings)
}

/// The biceps is at the front, where the elbow folds, and shows below the sleeve.
fn upper_arm() -> Shape {
    let between = [
        oval(-0.10, 0.064, 0.070, 0.064),
        oval(-0.16, 0.065, 0.074, 0.066),
        oval(-0.225, 0.056, 0.064, 0.053),
        oval(-0.265, 0.050, 0.053, 0.048),
    ];
    limb(0.060, &between, 0.0455, UPPER_ARM_LENGTH)
}

/// Widest just below the elbow. Its ball there is a little smaller than the upper arm's, or the two would
/// flicker.
fn forearm() -> Shape {
    forearm_to(0.29)
}

/// The arm in a glove or a mitt ends in the leather, before the pocket.
fn gloved_forearm() -> Shape {
    forearm_to(0.235)
}

fn forearm_to(length: f32) -> Shape {
    let between = [
        ring(-0.03, 0.058, 0.056),
        ring(-0.07, 0.065, 0.062),
        ring(-0.12, 0.062, 0.059),
        ring(-0.18, 0.050, 0.048),
        ring(-0.24, 0.038, 0.037),
        ring(-0.27, 0.034, 0.034),
    ];
    let shown: Vec<Ring> = between
        .into_iter()
        .filter(|ring| -ring.height < length)
        .collect();
    limb(0.0440, &shown, 0.030, length)
}

/// The batting glove round the wrist.
fn cuff() -> Shape {
    Shape::new([
        ring(0.030, 0.034, 0.034),
        ring(0.029, 0.042, 0.042),
        ring(-0.010, 0.041, 0.040),
        ring(-0.050, 0.044, 0.038),
        ring(-0.070, 0.030, 0.030),
    ])
    .at(Vec3::NEG_Y * 0.265)
}

/// The forearm with a bare hand, its fingers a little closed and its thumb ahead.
fn bare_forearm_and_hand() -> [Shape; 3] {
    let hand = Shape::new([
        ring(-0.262, 0.030, 0.030),
        oval(-0.300, 0.029, 0.042, 0.036),
        oval(-0.340, 0.030, 0.048, 0.044),
        oval(-0.375, 0.028, 0.044, 0.044),
        oval(-0.400, 0.022, 0.034, 0.036),
        oval(-0.412, 0.012, 0.018, 0.020),
    ]);
    let thumb = ball(0.014, 0.036, 0.015)
        .turned(Quat::from_rotation_x(-0.45))
        .at(Vec3::new(0.0, -0.325, 0.052));
    [forearm(), hand, thumb]
}

/// The pitcher's glove, for the left hand: its hollow pocket opens ahead, where the ball is held, with
/// the fingers down the arm's line, the thumb outside, and the webbing between them.
fn glove() -> [Shape; 6] {
    // Seen from the ball, +Z here is toward the fingers.
    let palm = Shape::new([
        oval(-0.078, 0.050, 0.060, 0.040),
        oval(-0.070, 0.080, 0.100, 0.065),
        oval(-0.045, 0.104, 0.130, 0.085),
        oval(-0.005, 0.114, 0.142, 0.092),
        oval(0.030, 0.110, 0.140, 0.088),
        oval(0.042, 0.098, 0.128, 0.078),
        // The rim, then down into the pocket.
        oval(0.030, 0.084, 0.112, 0.066),
        oval(0.000, 0.070, 0.094, 0.054),
        oval(-0.028, 0.045, 0.062, 0.036),
        oval(-0.040, 0.015, 0.022, 0.012),
    ])
    .hollow(End::Last)
    .turned(Quat::from_rotation_x(FRAC_PI_2))
    .at(Vec3::NEG_Y * HAND_REACH);
    let finger = |x: f32, y: f32| ball(0.025, 0.052, 0.032).at(Vec3::new(x, y, 0.0));
    let thumb = ball(0.026, 0.070, 0.032)
        .turned(Quat::from_rotation_z(0.45))
        .at(Vec3::new(0.124, -0.405, 0.003));
    let webbing = ball(0.040, 0.050, 0.014).at(Vec3::new(0.074, -0.478, 0.010));
    [
        palm,
        finger(-0.070, -0.468),
        finger(-0.024, -0.494),
        finger(0.023, -0.494),
        thumb,
        webbing,
    ]
}

/// The catcher's round mitt, at the end of the forearm: its hollow pocket faces away from the arm, to
/// where the ball is caught.
fn mitt() -> Shape {
    let round = |height, radius| ring(height, radius, radius);
    Shape::new([
        round(-0.240, 0.060),
        round(-0.250, 0.098),
        round(-0.275, 0.132),
        round(-0.310, 0.151),
        round(-0.345, 0.156),
        round(-0.375, 0.150),
        round(-0.390, 0.134),
        // The rim, then down into the pocket.
        round(-0.382, 0.117),
        round(-0.360, 0.098),
        round(-0.332, 0.070),
        round(-0.315, 0.040),
        round(-0.310, 0.015),
    ])
    .hollow(End::Last)
}

/// A batting glove closed round the handle, which runs along +Z of the grip joint.
fn fist() -> Shape {
    Shape::new([
        ring(0.047, 0.026, 0.026),
        ring(0.044, 0.044, 0.046),
        ring(0.030, 0.050, 0.053),
        ring(0.0, 0.052, 0.055),
        ring(-0.030, 0.050, 0.053),
        ring(-0.044, 0.044, 0.046),
        ring(-0.047, 0.026, 0.026),
    ])
    .turned(Quat::from_rotation_x(FRAC_PI_2))
}

// The legs: the thigh on the hip joint, the rest on the knee.

/// The big muscle at the front and the one behind, narrowing to the knee.
fn thigh() -> Shape {
    let between = [
        oval(-0.06, 0.108, 0.112, 0.112),
        oval(-0.14, 0.106, 0.116, 0.108),
        oval(-0.22, 0.098, 0.108, 0.098),
        oval(-0.31, 0.083, 0.090, 0.083),
        oval(-0.38, 0.074, 0.077, 0.074),
    ];
    limb(0.104, &between, 0.0720, THIGH_LENGTH)
}

/// The pants below the knee, to where the sock shows. Its ball at the knee is a little smaller than the
/// thigh's, or the two would flicker.
fn shin() -> Shape {
    let mut rings: Vec<Ring> = round_top(0.0, 0.0700, 0.0700, 0.0700).collect();
    rings.extend([
        oval(-0.05, 0.070, 0.067, 0.073),
        oval(-0.12, 0.076, 0.065, 0.090),
        oval(-0.19, 0.073, 0.062, 0.086),
        oval(-0.27, 0.062, 0.058, 0.068),
        ring(-0.271, 0.045, 0.045),
    ]);
    Shape::new(rings)
}

fn sock() -> Shape {
    Shape::new([
        ring(-0.20, 0.050, 0.050),
        oval(-0.27, 0.054, 0.050, 0.060),
        oval(-0.35, 0.043, 0.042, 0.046),
        ring(-0.44, 0.038, 0.042),
        ring(-0.46, 0.030, 0.030),
    ])
}

/// The catcher's shin guard, from the cap over the knee to the ankle, its back in the leg.
fn shin_guard() -> Shape {
    let plate = |height, half_width, front| oval(height, half_width, front, 0.02);
    Shape::new([
        plate(0.075, 0.045, 0.050),
        plate(0.055, 0.070, 0.088),
        plate(0.000, 0.084, 0.104),
        plate(-0.050, 0.080, 0.096),
        plate(-0.065, 0.074, 0.084),
        plate(-0.080, 0.080, 0.092),
        plate(-0.190, 0.078, 0.086),
        plate(-0.320, 0.060, 0.068),
        plate(-0.390, 0.048, 0.064),
        plate(-0.405, 0.030, 0.040),
    ])
}

/// The shoe, from toe to heel: its rings are along the foot, their fronts down to the sole.
fn shoe() -> Shape {
    Shape::new([
        oval(0.130, 0.020, 0.024, 0.006),
        oval(0.122, 0.038, 0.032, 0.012),
        oval(0.090, 0.048, 0.037, 0.022),
        oval(0.040, 0.048, 0.038, 0.034),
        oval(-0.020, 0.041, 0.038, 0.040),
        oval(-0.080, 0.040, 0.038, 0.041),
        oval(-0.115, 0.034, 0.034, 0.036),
        oval(-0.128, 0.020, 0.022, 0.020),
    ])
    .turned(Quat::from_rotation_x(FRAC_PI_2))
    .at(Vec3::new(0.0, -0.462, 0.05))
}

// --- The picture (contracts/team-and-skin.md `The pictures`, research R7) ---

/// The batter's picture is a square of this many dots, enough to be sharp on a phone's fine screen.
pub const BATTER_PICTURE_DOTS: u32 = 240;
/// Looks to a dot, each way, so that slopes and curves are smooth.
const LOOKS: u32 = 2;
/// How far a right-hander is turned to show the ear flap, and how far the arms are from the sides.
const PICTURE_TURN: f32 = -0.65;
const PICTURE_ARMS_DEG: f32 = 6.0;
/// What the picture shows of the figure: its height above the feet at the top edge, how much from there
/// down, and what is in the middle.
const PICTURE_TOP: f32 = 1.975;
const PICTURE_SPAN: f32 = 0.66;
const PICTURE_MIDDLE: f32 = 0.0;

/// A picture of the batter's helmet, head and shoulders, on nothing. It is drawn from the same parts and
/// the same colors as the batter in the round, so the two cannot differ: of every triangle, the nearest.
pub fn batter_picture(look: Look, hand: Hand) -> Image {
    let across = (BATTER_PICTURE_DOTS * LOOKS) as usize;
    let edge = (PICTURE_EDGE_DOTS * LOOKS as f32) as usize;
    let scale = across as f32 / PICTURE_SPAN;
    // Room for the edge all round, below the chest too.
    let inside = edge..across - edge;

    let mut pose = Pose::REST;
    for side in Side::BOTH {
        pose.set(side.shoulder(), abduct(side, PICTURE_ARMS_DEG));
    }
    let view = Transform::from_rotation(Quat::from_rotation_y(PICTURE_TURN));
    let joints = forward_kinematics(view, &pose);
    let shown = |part: &Part| {
        let high = [
            Joint::Spine,
            Joint::Neck,
            Joint::ShoulderL,
            Joint::ShoulderR,
        ];
        high.contains(&part.joint)
    };
    let mut nearest = vec![f32::NEG_INFINITY; across * across];
    let mut colors = vec![Vec3::ZERO; across * across];
    for part in parts(FigureKind::Batter).iter().filter(|part| shown(part)) {
        let finish = part.stuff.finish(look);
        let joint = joints[part.joint.index()];
        let mut surface = Surface::default();
        for shape in &part.shapes {
            surface.cover(shape);
        }
        // Each point in looks from the picture's top left, and how near it is.
        let points: Vec<Vec3> = surface
            .positions
            .iter()
            .map(|&point| {
                let at = joint.transform_point(point.into());
                let right = (at.x - PICTURE_MIDDLE) * scale + across as f32 * 0.5;
                Vec3::new(right, (PICTURE_TOP - at.y) * scale, at.z)
            })
            .collect();
        for corners in surface.indices.as_chunks::<3>().0 {
            let corners = corners.map(|corner| corner as usize);
            let [a, b, c] = corners.map(|corner| points[corner]);
            let area = (b - a).truncate().perp_dot((c - a).truncate());
            if area.abs() < 1e-6 {
                continue;
            }
            let low = a.min(b).min(c);
            let high = a.max(b).max(c);
            let span = |low: f32, high: f32| {
                let from = (low.max(0.0) as usize).max(inside.start);
                from..(high.max(0.0) as usize + 1).min(inside.end)
            };
            for y in span(low.y, high.y) {
                for x in span(low.x, high.x) {
                    let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                    let share = |from: Vec3, to: Vec3| {
                        (from.truncate() - at).perp_dot(to.truncate() - at) / area
                    };
                    let shares = Vec3::new(share(b, c), share(c, a), share(a, b));
                    if shares.min_element() < 0.0 {
                        continue;
                    }
                    let near = shares.dot(Vec3::new(a.z, b.z, c.z));
                    let here = y * across + x;
                    if near > nearest[here] {
                        nearest[here] = near;
                        let facing = corners.map(|corner| Vec3::from(surface.normals[corner]));
                        let facing = Mat3::from_cols_array_2d(&facing.map(|f| f.to_array()));
                        colors[here] = lit(finish, joint.rotation * (facing * shares));
                    }
                }
            }
        }
    }

    let covered: Vec<bool> = nearest.iter().map(|near| near.is_finite()).collect();
    let edged = near_covered(&covered, across, edge);
    let mut dots = Vec::with_capacity((BATTER_PICTURE_DOTS * BATTER_PICTURE_DOTS * 4) as usize);
    for y in 0..BATTER_PICTURE_DOTS {
        for x in 0..BATTER_PICTURE_DOTS {
            // A left-hander is the reflection, as in the round.
            let x = match hand {
                Hand::Right => x,
                Hand::Left => BATTER_PICTURE_DOTS - 1 - x,
            };
            let (mut color, mut cover) = (Vec3::ZERO, 0.0);
            for look in 0..LOOKS * LOOKS {
                let across_to = x * LOOKS + look % LOOKS;
                let here = (y * LOOKS + look / LOOKS) as usize * across + across_to as usize;
                if covered[here] {
                    color += colors[here];
                } else if edged[here] {
                    color += PICTURE_EDGE_COLOR;
                } else {
                    continue;
                }
                cover += 1.0;
            }
            let color = (color / f32::max(cover, 1.0) * 255.0).round();
            let cover = (cover / (LOOKS * LOOKS) as f32 * 255.0).round();
            dots.extend([color.x as u8, color.y as u8, color.z as u8, cover as u8]);
        }
    }
    picture(UVec2::splat(BATTER_PICTURE_DOTS), dots)
}

/// The color, from 0 to 1, of a finish that faces `facing`, lit from the front and above.
fn lit(finish: Finish, facing: Vec3) -> Vec3 {
    let facing = facing.normalize_or_zero();
    let sun = Vec3::new(-0.30, 0.55, 0.78).normalize();
    let light = 0.5 + 0.55 * facing.dot(sun).max(0.0);
    // Halfway between the light and the eye: only the hard helmet shines.
    let halfway = (sun + Vec3::Z).normalize();
    let shine = facing.dot(halfway).max(0.0).powi(40) * 0.5 * (0.85 - finish.roughness).max(0.0);
    (finish.color.to_srgba().to_vec3() * light + shine).min(Vec3::ONE)
}

/// Which places of a square, `across` wide, are within `reach` of a covered one.
fn near_covered(covered: &[bool], across: usize, reach: usize) -> Vec<bool> {
    // How far along its own line each place is from a covered one, then the lines above and below.
    let mut along = vec![usize::MAX; covered.len()];
    for (line, far) in covered.chunks(across).zip(along.chunks_mut(across)) {
        let mut since = usize::MAX;
        for x in 0..across {
            since = if line[x] { 0 } else { since.saturating_add(1) };
            far[x] = since;
        }
        since = usize::MAX;
        for x in (0..across).rev() {
            since = if line[x] { 0 } else { since.saturating_add(1) };
            far[x] = far[x].min(since);
        }
    }
    (0..covered.len())
        .map(|here| {
            let (y, x) = (here / across, here % across);
            (y.saturating_sub(reach)..(y + reach + 1).min(across)).any(|line| {
                let far = along[line * across + x];
                far <= reach && far * far + line.abs_diff(y).pow(2) <= reach * reach
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::f32::consts::{FRAC_PI_2, PI};

    use super::*;
    use crate::presentation::bat::tests::{assert_closed_and_facing_outward, points, triangles};

    // --- Spec 013 T002: rings, shapes and the skin (contracts/players-look.md) ---

    /// A chest: deeper at the front, rounded at the top, flat at the bottom. From the top down.
    fn chest() -> Shape {
        Shape::new([
            ring(0.50, 0.05, 0.05),
            oval(0.48, 0.15, 0.09, 0.07),
            oval(0.40, 0.22, 0.13, 0.10),
            oval(0.20, 0.18, 0.12, 0.11),
            oval(0.05, 0.17, 0.12, 0.11),
        ])
    }

    fn ball(radius: f32) -> Shape {
        let rings: Vec<Ring> = (1..10)
            .map(|step| {
                let (sin, cos) = (step as f32 / 10.0 * PI).sin_cos();
                ring(-radius * cos, radius * sin, radius * sin)
            })
            .collect();
        Shape::new(rings)
    }

    /// A mitt with its pocket at the top.
    const CUP: [Ring; 6] = [
        ring(0.00, 0.08, 0.06),
        ring(0.03, 0.14, 0.10),
        oval(0.10, 0.15, 0.12, 0.11),
        // The rim, then down into the pocket.
        ring(0.12, 0.13, 0.09),
        ring(0.09, 0.10, 0.07),
        ring(0.05, 0.05, 0.04),
    ];

    /// The cup with its hollow at either end of the list, going up and going down.
    fn cups() -> [Shape; 4] {
        let mut reversed = CUP;
        reversed.reverse();
        let down = |rings: [Ring; 6]| {
            rings.map(|each| Ring {
                height: -each.height,
                ..each
            })
        };
        [
            Shape::new(CUP).hollow(End::Last),
            Shape::new(reversed).hollow(End::First),
            Shape::new(down(CUP)).hollow(End::Last),
            Shape::new(down(reversed)).hollow(End::First),
        ]
    }

    /// Each way to make a shape: down and up, with a hollow and without, moved and turned.
    fn shapes() -> Vec<Shape> {
        let mut upward = chest();
        upward.rings.reverse();
        let turned = chest()
            .turned(Quat::from_rotation_x(1.1) * Quat::from_rotation_z(0.4))
            .at(Vec3::new(0.3, -0.2, 0.1));
        let mut shapes = vec![chest(), upward, turned, ball(0.07)];
        shapes.extend(cups());
        shapes
    }

    /// How much room a closed mesh takes up; below 0 if it is inside out.
    fn volume(mesh: &Mesh) -> f32 {
        let positions = points(mesh, Mesh::ATTRIBUTE_POSITION);
        triangles(mesh)
            .into_iter()
            .map(|corners| corners.map(|corner| positions[corner]))
            .map(|[a, b, c]| a.dot(b.cross(c)) / 6.0)
            .sum()
    }

    #[test]
    fn a_shape_that_keeps_the_rules_passes() {
        for shape in shapes() {
            assert_eq!(shape.check(), Ok(()), "{shape:?}");
        }
    }

    #[test]
    fn a_shape_that_breaks_a_rule_is_caught() {
        let with = |mut shape: Shape, index: usize, ring: Ring| {
            shape.rings[index] = ring;
            shape
        };
        let cup = || Shape::new(CUP).hollow(End::Last);
        let broken = [
            ("no rings", Shape::new([])),
            ("one ring", Shape::new([ring(0.0, 0.1, 0.1)])),
            ("no width", with(chest(), 1, ring(0.48, 0.0, 0.1))),
            ("no front", with(chest(), 1, oval(0.48, 0.1, 0.0, 0.1))),
            ("no back", with(chest(), 1, oval(0.48, 0.1, 0.1, -0.1))),
            ("not a size", with(chest(), 1, ring(0.48, f32::NAN, 0.1))),
            ("not a height", with(chest(), 1, ring(f32::NAN, 0.1, 0.1))),
            ("back up", with(chest(), 2, ring(0.49, 0.2, 0.1))),
            ("no step", with(chest(), 1, ring(0.50, 0.2, 0.1))),
            ("a hollow not said", Shape::new(CUP)),
            ("a hollow only said", chest().hollow(End::Last)),
            (
                "a hollow at the wrong end",
                Shape::new(CUP).hollow(End::First),
            ),
            (
                "a hollow that turns again",
                with(cup(), 5, ring(0.10, 0.05, 0.04)),
            ),
            (
                "out at the other end",
                with(cup(), 5, ring(-0.01, 0.05, 0.04)),
            ),
            ("at the other end", with(cup(), 5, ring(0.0, 0.05, 0.04))),
            ("out at the side", with(cup(), 4, ring(0.09, 0.16, 0.07))),
            (
                "out at the front",
                with(cup(), 4, oval(0.09, 0.10, 0.13, 0.07)),
            ),
            // Between the rings: the pocket is narrow at both, the outside has a waist.
            ("out at a waist", with(cup(), 2, ring(0.07, 0.06, 0.05))),
        ];
        for (rule, shape) in broken {
            assert!(shape.check().is_err(), "{rule}");
        }
    }

    #[test]
    fn a_skin_is_closed_and_faces_outward() {
        for shape in shapes() {
            assert_closed_and_facing_outward(&[skin(std::slice::from_ref(&shape))]);
        }
    }

    #[test]
    fn a_skin_is_round_and_as_large_as_its_rings() {
        let positions = points(&skin(&[chest()]), Mesh::ATTRIBUTE_POSITION);
        let low = positions.iter().copied().fold(Vec3::MAX, Vec3::min);
        let high = positions.iter().copied().fold(Vec3::MIN, Vec3::max);
        assert!(low.distance(Vec3::new(-0.22, 0.05, -0.11)) < 1e-6, "{low}");
        assert!(high.distance(Vec3::new(0.22, 0.50, 0.13)) < 1e-6, "{high}");
        let mut round: Vec<IVec3> = positions
            .iter()
            .filter(|point| (point.y - 0.40).abs() < 1e-6)
            .map(|point| (point * 1e5).round().as_ivec3())
            .collect();
        round.sort_by_key(|point| point.to_array());
        round.dedup();
        assert_eq!(round.len(), 20, "sides round");
    }

    #[test]
    fn a_hollow_end_is_a_pocket() {
        let solid = volume(&skin(&[Shape::new(&CUP[..4])]));
        for cup in cups() {
            let mesh = skin(&[cup]);
            let left = volume(&mesh) / solid;
            assert!((0.5..0.9).contains(&left), "{left} of it is left");
            // The pocket's floor looks out of the pocket.
            let floor = points(&mesh, Mesh::ATTRIBUTE_POSITION)
                .into_iter()
                .zip(points(&mesh, Mesh::ATTRIBUTE_NORMAL))
                .find(|(at, _)| at.x == 0.0 && (at.y.abs() - 0.05).abs() < 1e-6)
                .expect("the middle of the floor");
            assert_eq!(floor.1, Vec3::Y * floor.0.y.signum());
        }
    }

    /// A ball's skin faces straight out all round, its two ends included, and a step keeps its edge.
    #[test]
    fn a_curve_is_smooth_and_a_step_keeps_its_edge() {
        let mesh = skin(&[ball(0.07)]);
        let positions = points(&mesh, Mesh::ATTRIBUTE_POSITION);
        for (at, facing) in positions.iter().zip(points(&mesh, Mesh::ATTRIBUTE_NORMAL)) {
            let off = facing.angle_between(*at).to_degrees();
            assert!(off < 10.0, "{at}: {off} degrees");
        }
        let hem = skin(&[Shape::new([ring(0.1, 0.07, 0.07), ring(0.0, 0.07, 0.07)])]);
        for facing in points(&hem, Mesh::ATTRIBUTE_NORMAL) {
            assert!(facing.y.abs() < 1e-6 || facing.y.abs() > 1.0 - 1e-6);
        }
    }

    #[test]
    fn a_shape_is_turned_and_then_moved() {
        let by = Vec3::new(0.3, -0.2, 0.1);
        let turn = Quat::from_rotation_x(FRAC_PI_2);
        let plain = points(&skin(&[chest()]), Mesh::ATTRIBUTE_POSITION);
        for shape in [chest().turned(turn).at(by), chest().at(by).turned(turn)] {
            let moved = points(&skin(&[shape]), Mesh::ATTRIBUTE_POSITION);
            for (from, to) in plain.iter().zip(&moved) {
                assert!((turn * from + by).distance(*to) < 1e-6);
            }
        }
    }

    #[test]
    fn several_shapes_join_into_one_mesh() {
        let shapes = shapes();
        let joined = skin(&shapes);
        assert_closed_and_facing_outward(std::slice::from_ref(&joined));
        let apart: Vec<Mesh> = shapes.into_iter().map(|shape| skin(&[shape])).collect();
        for attribute in [Mesh::ATTRIBUTE_POSITION, Mesh::ATTRIBUTE_NORMAL] {
            let each: Vec<Vec3> = apart
                .iter()
                .flat_map(|mesh| points(mesh, attribute))
                .collect();
            assert_eq!(points(&joined, attribute), each);
        }
        let room: f32 = apart.iter().map(volume).sum();
        assert!((volume(&joined) - room).abs() < 1e-6);
    }

    #[test]
    fn a_mirrored_mesh_is_the_reflection_and_still_faces_outward() {
        for shape in shapes() {
            let shape = shape.at(Vec3::X * 0.1);
            let mesh = skin(&[shape]);
            let other = mirrored(mesh.clone());
            assert_closed_and_facing_outward(std::slice::from_ref(&other));
            for attribute in [Mesh::ATTRIBUTE_POSITION, Mesh::ATTRIBUTE_NORMAL] {
                let reflected: Vec<Vec3> = points(&mesh, attribute)
                    .into_iter()
                    .map(|value| value.with_x(-value.x))
                    .collect();
                assert_eq!(points(&other, attribute), reflected);
            }
        }
    }

    /// So one mesh serves both hands (contracts/players-look.md `Sides`).
    #[test]
    fn a_shape_on_its_joints_line_is_its_own_mirror_image() {
        for shape in [chest(), ball(0.07), Shape::new(CUP).hollow(End::Last)] {
            let positions = points(&skin(&[shape]), Mesh::ATTRIBUTE_POSITION);
            for position in &positions {
                let mirror = position.with_x(-position.x);
                assert!(
                    positions.iter().any(|other| other.distance(mirror) < 1e-6),
                    "{position}"
                );
            }
        }
    }

    /// The same graphics program as the boxes and the bat, so nothing is built at the first pitch
    /// (research R5).
    #[test]
    fn a_skin_has_a_boxs_layout() {
        let layout = |mesh: &Mesh| {
            let mut attributes: Vec<_> = mesh
                .attributes()
                .map(|(attribute, _)| (attribute.name, attribute.format))
                .collect();
            attributes.sort_by_key(|(name, _)| *name);
            let wide = matches!(mesh.indices(), Some(Indices::U32(_)));
            (attributes, wide, mesh.primitive_topology())
        };
        let cuboid = Mesh::from(Cuboid::default());
        let mesh = skin(&shapes());
        for mesh in [mirrored(mesh.clone()), mesh] {
            assert_eq!(layout(&mesh), layout(&cuboid));
            assert_eq!(mesh.asset_usage, cuboid.asset_usage);
        }
    }
    // --- Spec 013 T007: the batter's parts ---

    #[test]
    fn every_shape_the_figures_are_made_of_keeps_the_rules() {
        for part in FigureKind::ALL.into_iter().flat_map(parts) {
            for shape in &part.shapes {
                assert_eq!(shape.check(), Ok(()), "{:?} {:?}", part.joint, part.stuff);
            }
            let mesh = skin(&part.shapes);
            assert_closed_and_facing_outward(&[mirrored(mesh.clone())]);
            assert_closed_and_facing_outward(&[mesh]);
        }
    }

    // --- Spec 013 T024: the picture (contracts/team-and-skin.md `The pictures`) ---

    /// The picture's dots, by row and column, as color (0 to 1) and cover.
    struct Dots(Vec<u8>);

    impl Dots {
        fn of(look: Look, hand: Hand) -> Self {
            let picture = batter_picture(look, hand);
            assert_eq!(picture.size(), UVec2::splat(BATTER_PICTURE_DOTS));
            Self(picture.data.expect("dots"))
        }

        fn at(&self, x: u32, y: u32) -> (Vec3, f32) {
            let start = ((y * BATTER_PICTURE_DOTS + x) * 4) as usize;
            let part = |offset: usize| f32::from(self.0[start + offset]) / 255.0;
            (Vec3::new(part(0), part(1), part(2)), part(3))
        }

        /// The dot where a point of the standing right-hander is seen.
        fn seen(&self, point: Vec3) -> Vec3 {
            let at = Quat::from_rotation_y(PICTURE_TURN) * point;
            let scale = BATTER_PICTURE_DOTS as f32 / PICTURE_SPAN;
            let right = (at.x - PICTURE_MIDDLE) * scale + BATTER_PICTURE_DOTS as f32 * 0.5;
            let (color, cover) = self.at(right as u32, ((PICTURE_TOP - at.y) * scale) as u32);
            assert_eq!(cover, 1.0, "{point}: on the batter");
            color
        }
    }

    #[test]
    fn the_picture_has_the_team_color_on_helmet_and_jersey_and_the_skin_on_the_face() {
        // The shell away from its shine, the cheek, and the chest.
        let neck = 0.97 + 0.09 + 0.55;
        let shell = Vec3::new(0.09, neck + 0.25, 0.05);
        let cheek = Vec3::new(0.05, neck + 0.09, 0.10);
        let chest = Vec3::new(0.06, neck - 0.20, 0.13);
        let is_in = |seen: Vec3, wanted: Color| {
            // The same color in more or less light.
            let wanted = wanted.to_srgba().to_vec3();
            let light = seen.dot(wanted) / wanted.dot(wanted);
            (seen - wanted * light).length() < 0.06 && (0.45..1.6).contains(&light)
        };
        for look in Look::all() {
            let dots = Dots::of(look, Hand::Right);
            for (place, wanted) in [
                (chest, team_color(look.team)),
                (shell, team_color(look.team)),
                (cheek, skin_color(look.skin)),
            ] {
                let seen = dots.seen(place);
                assert!(is_in(seen, wanted), "{look:?} at {place}: {seen}");
            }
        }
    }

    #[test]
    fn every_pick_has_its_own_picture_and_a_left_handers_is_the_reflection() {
        let drawn: Vec<_> = Look::all()
            .map(|look| (look, Dots::of(look, Hand::Right)))
            .collect();
        assert_eq!(drawn.len(), 6 * 5);
        for (index, (look, dots)) in drawn.iter().enumerate() {
            for (other, others) in &drawn[index + 1..] {
                assert!(dots.0 != others.0, "{look:?} and {other:?}");
            }
        }
        let (look, right) = &drawn[0];
        let left = Dots::of(*look, Hand::Left);
        assert!(left.0 != right.0, "the ear flap is on one side");
        for y in 0..BATTER_PICTURE_DOTS {
            for x in 0..BATTER_PICTURE_DOTS {
                let across = BATTER_PICTURE_DOTS - 1 - x;
                assert_eq!(left.at(x, y), right.at(across, y), "{x}, {y}");
            }
        }
        assert!(Dots::of(*look, Hand::Right).0 == right.0, "the same again");
    }

    #[test]
    fn the_lighter_edge_goes_all_round_the_picture() {
        let look = Look {
            team: TeamColor::Black,
            skin: SkinTone::Dark,
        };
        let dots = Dots::of(look, Hand::Right);
        let last = BATTER_PICTURE_DOTS - 1;
        let is_edge = |color: Vec3| (color - PICTURE_EDGE_COLOR).abs().max_element() < 0.01;
        let mut edge = 0;
        for y in 0..=last {
            for x in 0..=last {
                let (color, cover) = dots.at(x, y);
                let beside_nothing = (y.saturating_sub(1)..=(y + 1).min(last))
                    .flat_map(|y| (x.saturating_sub(1)..=(x + 1).min(last)).map(move |x| (x, y)))
                    .any(|(x, y)| dots.at(x, y).1 == 0.0);
                let outermost = [x, y].iter().any(|&at| at == 0 || at == last);
                if cover > 0.0 && (beside_nothing || outermost) {
                    assert!(is_edge(color), "{x}, {y}: {color}");
                    edge += 1;
                }
            }
        }
        assert!(edge > 500, "{edge} dots of edge");
    }
}
