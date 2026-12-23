//! The players' bodies (spec 013 contracts/players-look.md): smooth, rounded parts, made in code
//! from short lists of rings, as the bat is made from its widths (research R1).

use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;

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
}
