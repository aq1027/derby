//! The batter's bat (spec 012 contracts/bat-look.md): a turned shape, made in code from a short list
//! of widths along the bat.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

/// How far the knob goes below the bottom hand's end of the bat, in lengths of the bat.
pub const KNOB_DEPTH: f32 = 0.05;
/// The knob's radius where it is widest.
pub const KNOB_RADIUS: f32 = 0.042;
/// Where the grip part ends and the body begins.
pub const GRIP_END: f32 = 0.30;

/// Where the knob has narrowed to the handle.
const KNOB_END: f32 = -0.016;
/// The handle's radius at the grip part's end, where the taper starts from.
const HANDLE_RADIUS: f32 = 0.027;
const BARREL_RADIUS: f32 = 0.055;
const TAPER_START: f32 = 0.34;
const TAPER_END: f32 = 0.70;
/// Where the barrel starts to close.
const ROUNDING_START: f32 = 0.95;

const TAPER_STEPS: usize = 10;
const ROUNDING_STEPS: usize = 6;
/// Flat sides round the bat. A multiple of four, so the bat is its own mirror image.
const SIDES: u32 = 20;
/// Two neighbouring slopes closer than this (cosine of the angle between them, about 40 degrees)
/// are shaded as one smooth surface; others keep their edge.
const SMOOTH_BELOW: f32 = 0.76;

/// One point of a shape list (data-model.md `Bat look`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Width {
    /// Along the bat, from the bottom hand's end (0) to the barrel's (1).
    pub along: f32,
    pub radius: f32,
}

const fn width(along: f32, radius: f32) -> Width {
    Width { along, radius }
}

/// The one-piece bat, from the knob to the rounded end.
pub fn one_piece() -> Vec<Width> {
    let mut widths = vec![
        width(-KNOB_DEPTH, 0.0),
        width(-KNOB_DEPTH, 0.030),
        width(-0.046, 0.038),
        width(-0.040, KNOB_RADIUS),
        width(-0.030, KNOB_RADIUS),
        width(-0.022, 0.036),
        width(KNOB_END, 0.029),
        width(0.0, 0.026),
        width(0.15, 0.025),
        width(GRIP_END, HANDLE_RADIUS),
        width(TAPER_START, HANDLE_RADIUS),
    ];
    widths.extend((1..=TAPER_STEPS).map(|step| {
        let share = step as f32 / TAPER_STEPS as f32;
        width(
            TAPER_START + (TAPER_END - TAPER_START) * share,
            HANDLE_RADIUS + (BARREL_RADIUS - HANDLE_RADIUS) * share * share * (3.0 - 2.0 * share),
        )
    }));
    widths.push(width(ROUNDING_START, BARREL_RADIUS));
    widths.extend((1..ROUNDING_STEPS).map(|step| {
        let (sin, cos) = (step as f32 / ROUNDING_STEPS as f32 * FRAC_PI_2).sin_cos();
        width(
            ROUNDING_START + (1.0 - ROUNDING_START) * sin,
            BARREL_RADIUS * cos,
        )
    }));
    widths.push(width(1.0, 0.0));
    widths
}

/// The bat's two meshes, along +Z of the `Grip` joint: the grip part, knob included, and the body.
pub fn bat_meshes(widths: &[Width]) -> [Mesh; 2] {
    let cut = widths
        .iter()
        .position(|width| width.along >= GRIP_END)
        .expect("a bat is longer than its grip");
    let slopes = slopes(widths);
    [
        turned(&widths[..=cut], &slopes[..cut]),
        turned(&widths[cut..], &slopes[cut..]),
    ]
}

/// The outward direction (away from the middle line, along the bat) at both ends of each stretch
/// between two widths, blended with its neighbour's where the surface is smooth.
fn slopes(widths: &[Width]) -> Vec<[Vec2; 2]> {
    let flat: Vec<Vec2> = widths
        .windows(2)
        .map(|pair| {
            let along = pair[1].along - pair[0].along;
            let out = pair[1].radius - pair[0].radius;
            Vec2::new(along, -out).normalize()
        })
        .collect();
    let blend = |own: Vec2, other: Option<&Vec2>| match other {
        Some(other) if own.dot(*other) > SMOOTH_BELOW => (own + other).normalize(),
        _ => own,
    };
    (0..flat.len())
        .map(|at| {
            let before = at.checked_sub(1).and_then(|before| flat.get(before));
            [blend(flat[at], before), blend(flat[at], flat.get(at + 1))]
        })
        .collect()
}

/// Spins a list of widths round the bat's middle line. The mesh has a `Cuboid`'s attributes and
/// index type, so it draws with the graphics program the figures already use (research R3).
fn turned(widths: &[Width], slopes: &[[Vec2; 2]]) -> Mesh {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    for (pair, slope) in widths.windows(2).zip(slopes) {
        let first = positions.len() as u32;
        for side in 0..=SIDES {
            // The last side is the first again, to the last digit, so the seam is closed.
            let (sin, cos) = ((side % SIDES) as f32 / SIDES as f32 * TAU).sin_cos();
            for (width, out) in pair.iter().zip(slope) {
                positions.push([cos * width.radius, sin * width.radius, width.along]);
                normals.push([cos * out.x, sin * out.x, out.y]);
            }
        }
        for side in 0..SIDES {
            let corner = first + side * 2;
            // A stretch that starts or ends on the middle line has one triangle to a side.
            if pair[0].radius > 0.0 {
                indices.extend([corner, corner + 2, corner + 1]);
            }
            if pair[1].radius > 0.0 {
                indices.extend([corner + 1, corner + 2, corner + 3]);
            }
        }
    }
    let uvs = vec![[0.0_f32, 0.0]; positions.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(indices))
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::presentation::figures::{
        BAT_BARREL_THICKNESS, BAT_BOTTOM_HAND, BAT_HANDLE_SHARE, BAT_HANDLE_THICKNESS, BAT_LENGTH,
        HAND_SIZE,
    };

    fn points(mesh: &Mesh, attribute: bevy::mesh::MeshVertexAttribute) -> Vec<Vec3> {
        let values = mesh.attribute(attribute).expect("the attribute");
        let values = values.as_float3().expect("three numbers");
        values.iter().map(|&value| value.into()).collect()
    }

    fn triangles(mesh: &Mesh) -> Vec<[usize; 3]> {
        let indices: Vec<usize> = mesh.indices().expect("indices").iter().collect();
        indices.chunks(3).map(|t| [t[0], t[1], t[2]]).collect()
    }

    /// The radius of the shape at a distance along the bat: the widest, where the list has two.
    fn radius_at(widths: &[Width], along: f32) -> f32 {
        widths
            .windows(2)
            .filter(|pair| (pair[0].along..=pair[1].along).contains(&along))
            .map(|pair| {
                let length = pair[1].along - pair[0].along;
                if length == 0.0 {
                    return pair[0].radius.max(pair[1].radius);
                }
                let share = (along - pair[0].along) / length;
                pair[0].radius + (pair[1].radius - pair[0].radius) * share
            })
            .fold(0.0, f32::max)
    }

    // --- Spec 012 T002: the shape list (data-model.md `Bat look`) ---

    #[test]
    fn the_shape_runs_from_the_knob_to_a_closed_end_and_never_goes_back() {
        let widths = one_piece();
        assert_eq!(widths[0], width(-KNOB_DEPTH, 0.0));
        assert_eq!(*widths.last().unwrap(), width(BAT_LENGTH, 0.0));
        for pair in widths.windows(2) {
            assert!(pair[0].along <= pair[1].along, "{pair:?}");
        }
        // Closed in the middle too: the bat is one piece from end to end.
        assert!(widths[1..widths.len() - 1].iter().all(|w| w.radius > 0.0));
    }

    #[test]
    fn past_the_knob_the_shape_is_inside_todays_two_boxes() {
        let widths = one_piece();
        for step in 0..=2_000 {
            let along = KNOB_END + (BAT_LENGTH - KNOB_END) * step as f32 / 2_000.0;
            let thickness = if along <= BAT_LENGTH * BAT_HANDLE_SHARE {
                BAT_HANDLE_THICKNESS
            } else {
                BAT_BARREL_THICKNESS
            };
            let radius = radius_at(&widths, along);
            assert!(radius <= thickness * 0.5 + 1e-6, "{along}: {radius}");
        }
    }

    #[test]
    fn the_knob_shows_below_the_bottom_hand_and_is_narrower_than_it() {
        let widths = one_piece();
        let widest = widths
            .iter()
            .filter(|width| width.along < 0.0)
            .map(|width| width.radius)
            .fold(0.0, f32::max);
        assert_eq!(widest, KNOB_RADIUS);
        assert!(widest > HANDLE_RADIUS, "it stands out from the handle");
        assert!(widest < HAND_SIZE * 0.5);
        // Past the hand's lower side.
        const { assert!(-KNOB_DEPTH < BAT_BOTTOM_HAND - HAND_SIZE * 0.5) };
    }

    /// Steeper than any smooth taper: a lip (contracts/bat-look.md `Shape`).
    fn steps_in(widths: &[Width]) -> usize {
        widths
            .windows(2)
            .filter(|pair| pair[0].along >= KNOB_END && pair[1].along <= ROUNDING_START)
            .filter(|pair| {
                let rise = pair[1].radius - pair[0].radius;
                rise.abs() > 0.3 * (pair[1].along - pair[0].along)
            })
            .count()
    }

    #[test]
    fn the_one_piece_bat_swells_with_no_step() {
        let widths = one_piece();
        assert_eq!(steps_in(&widths), 0);
        let taper: Vec<_> = widths
            .iter()
            .filter(|width| (GRIP_END..=TAPER_END).contains(&width.along))
            .collect();
        assert!(
            taper
                .windows(2)
                .all(|pair| pair[0].radius <= pair[1].radius)
        );
    }

    // --- Spec 012 T002: the mesh ---

    /// Every edge has a triangle on both sides, over the two parts together.
    #[test]
    fn the_two_parts_together_are_closed_and_face_outward() {
        let meshes = bat_meshes(&one_piece());
        let mut edges: HashMap<[[i32; 3]; 2], i32> = HashMap::new();
        let mut volume = 0.0;
        for mesh in &meshes {
            let positions = points(mesh, Mesh::ATTRIBUTE_POSITION);
            let normals = points(mesh, Mesh::ATTRIBUTE_NORMAL);
            for corners in triangles(mesh) {
                let at = corners.map(|corner| positions[corner]);
                let facing = (at[1] - at[0]).cross(at[2] - at[0]);
                assert!(facing.length() > 0.0, "a triangle with no size: {at:?}");
                volume += at[0].dot(at[1].cross(at[2])) / 6.0;
                for corner in corners {
                    assert!((normals[corner].length() - 1.0).abs() < 1e-4);
                    assert!(normals[corner].dot(facing) > 0.0, "{at:?}");
                }
                let key = at.map(|point| (point * 1e5).round().as_ivec3().to_array());
                for (from, to) in [(0, 1), (1, 2), (2, 0)] {
                    // An edge used once each way comes to 0.
                    let (edge, way) = if key[from] < key[to] {
                        ([key[from], key[to]], 1)
                    } else {
                        ([key[to], key[from]], -1)
                    };
                    *edges.entry(edge).or_default() += way;
                }
            }
        }
        assert!(edges.values().all(|&ways| ways == 0), "a gap in the bat");
        assert!(volume > 0.0, "inside out");
    }

    /// A left-handed batter holds the same mesh (spec 011 research R2).
    #[test]
    fn each_part_is_its_own_mirror_image() {
        for mesh in &bat_meshes(&one_piece()) {
            let positions = points(mesh, Mesh::ATTRIBUTE_POSITION);
            for position in &positions {
                let mirror = Vec3::new(-position.x, position.y, position.z);
                assert!(
                    positions.iter().any(|other| other.distance(mirror) < 1e-6),
                    "{position}"
                );
            }
        }
    }

    /// The same graphics program as the boxes, so nothing is built at the first pitch (research R3).
    #[test]
    fn the_bat_has_a_boxs_layout() {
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
        for mesh in &bat_meshes(&one_piece()) {
            assert_eq!(layout(mesh), layout(&cuboid));
            assert_eq!(mesh.asset_usage, cuboid.asset_usage);
        }
    }

    /// The parts meet where the grip ends, whatever the two are made of.
    #[test]
    fn the_grip_part_ends_where_the_body_begins() {
        let [grip, body] = bat_meshes(&one_piece()).map(|mesh| {
            let along = points(&mesh, Mesh::ATTRIBUTE_POSITION)
                .into_iter()
                .map(|point| point.z);
            along.fold((f32::MAX, f32::MIN), |(low, high), z| {
                (low.min(z), high.max(z))
            })
        });
        assert_eq!(grip, (-KNOB_DEPTH, GRIP_END));
        assert_eq!(body, (GRIP_END, BAT_LENGTH));
    }
}
