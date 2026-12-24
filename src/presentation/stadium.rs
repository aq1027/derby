use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

use bevy::asset::RenderAssetUsages;
use bevy::math::Vec3Swizzles;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;

use crate::app::{PITCH_CONTACT_POSITION, PITCH_UNITS_PER_FOOT};
use crate::game::ball_flight::{FENCE_CENTER_FEET, fence_feet};

/// Scene units a foot of the field and of a hit is drawn as: the players' own scale, at which 1.9
/// units are 6 ft (spec 014 research R1). Drawing only: the rules work in feet.
#[allow(clippy::approx_constant, reason = "a measured scale, not 1/pi")]
pub const FIELD_UNITS_PER_FOOT: f32 = 0.318;

/// How many times bigger the field is drawn than in v0.7.0, whose sizes on the screen the hits and
/// the views keep (spec 014 research R4, R5).
pub const FIELD_GROWTH: f32 = FIELD_UNITS_PER_FOOT / (50.0 / 325.0);

/// The fence at its deepest, in center.
pub const FENCE_CENTER_RADIUS: f32 = feet(FENCE_CENTER_FEET);
/// Width of the warning track in front of the fence.
const WARNING_TRACK_WIDTH: f32 = feet(14.95);
/// Bands of grass mowed the other way between home and the fence, each as wide as the gap to the
/// next, shaped like the fence.
const MOWED_BANDS: u32 = 5;
pub const FENCE_HEIGHT: f32 = feet(8.0);
const FOUL_POLE_HEIGHT: f32 = feet(39.0);
const ARC_SEGMENTS: usize = 64;
const BASE_PATH: f32 = feet(90.0);
const BASE_CORNER: f32 = BASE_PATH * std::f32::consts::FRAC_1_SQRT_2;
const HOME: Vec3 = Vec3::new(0.0, 0.0, PITCH_CONTACT_POSITION.z);
/// How far out the grass is drawn between the foul lines: past where the rules end every flight.
const GROUND_RADIUS: f32 = feet(620.0);
/// A length on the field, in scene units.
const fn feet(length: f32) -> f32 {
    length * FIELD_UNITS_PER_FOOT
}
/// Height of the mound's flat top above the field, where the pitcher and the rubber stand.
pub const MOUND_TOP_HEIGHT: f32 = 0.26;
/// The mound's half-widths: across the pitch line (X) and along it (Z). An oval, a little
/// longer toward home than it is wide.
pub const MOUND_RADII: Vec2 = Vec2::new(9.0 * PITCH_UNITS_PER_FOOT, 10.0 * PITCH_UNITS_PER_FOOT);
/// Share of the mound's radius that is its flat top; beyond it the slope eases down to meet the
/// field with no lip.
const MOUND_PLATEAU_SHARE: f32 = 0.30;
const _: () = assert!(MOUND_RADII.y > MOUND_RADII.x, "an oval, longer toward home");
/// The rubber sits this far behind the mound's center, as on a regulation mound.
const RUBBER_BEHIND_CENTER: f32 = 1.5 * PITCH_UNITS_PER_FOOT;
/// Rings and segments of the mound's mesh.
const MOUND_RINGS: u32 = 24;
const MOUND_SEGMENTS: u32 = 64;
/// The batter's box for a right-handed batter: centered on the plate along the pitch line, off
/// to the +X side; and its size (width across, length along the pitch line), a real box's 4 by 6
/// feet at the batter's scale, its inside line at 0.45 (spec 009 research R3).
pub const BATTERS_BOX_CENTER: Vec3 = Vec3::new(1.085, 0.0, PITCH_CONTACT_POSITION.z);
pub const BATTERS_BOX_SIZE: Vec2 = Vec2::new(1.27, 1.91);
/// Home plate's five corners on the field, its point toward the catcher.
pub const HOME_PLATE_POINTS: [Vec3; 5] = [
    Vec3::new(-0.3, 0.0, HOME.z + 0.3),
    Vec3::new(0.3, 0.0, HOME.z + 0.3),
    Vec3::new(0.3, 0.0, HOME.z),
    Vec3::new(0.0, 0.0, HOME.z - 0.3),
    Vec3::new(-0.3, 0.0, HOME.z),
];
/// Heights of the flat ground layers. Each sits just above the one it overlaps so it never
/// flickers through, and the gaps are small enough that every layer and marking reads as part
/// of the ground from the plate view's low camera (owner's spec 005 US1 browser check).
const MOWED_GRASS_HEIGHT: f32 = 0.004;
const INFIELD_DIRT_HEIGHT: f32 = 0.008;
const WARNING_TRACK_HEIGHT: f32 = 0.012;
const INFIELD_GRASS_HEIGHT: f32 = 0.016;
/// The dirt circle around home plate.
const HOME_DIRT_HEIGHT: f32 = 0.02;
/// Chalk: the foul lines and the batter's boxes, painted flat on the dirt and grass.
pub const CHALK_HEIGHT: f32 = 0.024;
/// Height home plate is drawn at: just above the dirt and the chalk around it.
pub const HOME_PLATE_HEIGHT: f32 = 0.03;
/// Radius of the dirt circle around home plate, clear of the boxes' far corners, 2.07 from home
/// (spec 009 research R3).
const HOME_DIRT_RADIUS: f32 = feet(13.0);
/// Width of the foul lines' chalk.
const FOUL_LINE_WIDTH: f32 = 0.09;
/// Width of the batter's boxes' chalk outline.
const BOX_LINE_WIDTH: f32 = 0.07;
/// How far from home the foul lines start: on the front chalk of the batter's boxes, where they
/// come out of them. As on a real field, they are not drawn through the boxes.
const FOUL_LINE_START: f32 = (BATTERS_BOX_SIZE.y - BOX_LINE_WIDTH) * 0.5 * std::f32::consts::SQRT_2;
const BASES: [Vec3; 3] = [
    Vec3::new(-BASE_CORNER, 0.0, HOME.z + BASE_CORNER),
    Vec3::new(0.0, 0.0, HOME.z + 2.0 * BASE_CORNER),
    Vec3::new(BASE_CORNER, 0.0, HOME.z + BASE_CORNER),
];

/// 18 in, a real base's width since 2023.
const BASE_SIZE: f32 = 0.48;
/// The bases' height; they sit on the infield dirt.
const BASE_HEIGHT: f32 = 0.12;

/// First and third base sit in fair territory with their outside edge on the foul line and
/// back corner on the base point; second base is centered on its point.
fn base_center(corner: Vec3) -> Vec3 {
    if corner.x == 0.0 {
        return corner;
    }
    corner - Vec3::X * corner.x.signum() * BASE_SIZE * std::f32::consts::FRAC_1_SQRT_2
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
pub enum StadiumPart {
    Field,
    Fence,
    Mound,
    Plate,
    Base,
    Chalk,
}

pub struct StadiumPlugin;

impl Plugin for StadiumPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.75, 0.82, 1.0),
            brightness: 350.0,
            ..default()
        });
        app.add_systems(Startup, (spawn_stadium, spawn_stadium_lights));
    }
}

fn spawn_stadium_lights(mut commands: Commands) {
    commands.spawn((
        DirectionalLight {
            illuminance: 12_000.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(-20.0, 40.0, -10.0).looking_at(mound_center(), Vec3::Y),
    ));
}

/// The grass's edge round home: far out between the foul lines, and close behind the plate.
fn ground_outline() -> Vec<Vec3> {
    let mut outline = arc_points(HOME, GROUND_RADIUS, -0.86, 0.86);
    outline.extend(arc_points(HOME, feet(32.5), FRAC_PI_2, 3.0 * FRAC_PI_2));
    outline
}

pub fn spawn_stadium(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let grass = materials.add(Color::srgb(0.16, 0.40, 0.18));
    let mowed_grass = materials.add(Color::srgb(0.19, 0.45, 0.21));
    let dirt = materials.add(Color::srgb(0.62, 0.43, 0.27));
    let white = materials.add(Color::srgb(0.96, 0.96, 0.91));
    let fence = materials.add(Color::srgb(0.08, 0.23, 0.21));
    let yellow = materials.add(Color::srgb(0.95, 0.74, 0.12));

    commands.spawn((
        StadiumPart::Field,
        Mesh3d(meshes.add(fan_mesh(HOME, &ground_outline()))),
        MeshMaterial3d(grass.clone()),
        Transform::default(),
    ));

    for band in 0..MOWED_BANDS {
        let edge = |half: u32| half as f32 / (2 * MOWED_BANDS) as f32;
        let (inner, outer) = (edge(2 * band), edge(2 * band + 1));
        commands.spawn((
            StadiumPart::Field,
            Mesh3d(meshes.add(fence_ring_mesh(
                |fence| fence * inner,
                |fence| fence * outer,
            ))),
            MeshMaterial3d(mowed_grass.clone()),
            Transform::from_xyz(0.0, MOWED_GRASS_HEIGHT, 0.0),
        ));
    }

    // The dirt arc keeps its regulation center even though the gameplay mound sits farther back.
    let mut infield_arc = vec![HOME];
    infield_arc.extend(arc_points(
        HOME + Vec3::Z * feet(60.5),
        feet(94.25),
        -1.26,
        1.26,
    ));
    commands.spawn((
        StadiumPart::Field,
        Mesh3d(meshes.add(fan_mesh(HOME, &infield_arc))),
        MeshMaterial3d(dirt.clone()),
        Transform::from_xyz(0.0, INFIELD_DIRT_HEIGHT, 0.0),
    ));
    let infield_center = HOME + Vec3::Z * BASE_CORNER;
    let inset = BASE_CORNER - feet(7.15);
    let diamond = [
        infield_center - Vec3::Z * inset,
        infield_center - Vec3::X * inset,
        infield_center + Vec3::Z * inset,
        infield_center + Vec3::X * inset,
    ];
    commands.spawn((
        StadiumPart::Field,
        Mesh3d(meshes.add(fan_mesh(infield_center, &diamond))),
        MeshMaterial3d(mowed_grass),
        Transform::from_xyz(0.0, INFIELD_GRASS_HEIGHT, 0.0),
    ));

    commands.spawn((
        StadiumPart::Field,
        Mesh3d(meshes.add(fence_ring_mesh(
            |fence| fence - WARNING_TRACK_WIDTH,
            |fence| fence,
        ))),
        MeshMaterial3d(dirt.clone()),
        Transform::from_xyz(0.0, WARNING_TRACK_HEIGHT, 0.0),
    ));
    commands.spawn((
        StadiumPart::Field,
        Mesh3d(meshes.add(fan_mesh(
            HOME,
            &arc_points(HOME, HOME_DIRT_RADIUS, 0.0, std::f32::consts::TAU),
        ))),
        MeshMaterial3d(dirt.clone()),
        Transform::from_xyz(0.0, HOME_DIRT_HEIGHT, 0.0),
    ));
    commands.spawn((
        StadiumPart::Mound,
        Mesh3d(meshes.add(mound_mesh())),
        MeshMaterial3d(dirt.clone()),
        Transform::from_translation(mound_center()),
    ));
    commands.spawn((
        StadiumPart::Plate,
        Mesh3d(meshes.add(Cuboid::new(0.65, 0.04, RUBBER_DEPTH))),
        MeshMaterial3d(white.clone()),
        // The rubber sits under the pitcher's pivot foot, just behind it.
        Transform::from_translation(Vec3::new(0.0, MOUND_TOP_HEIGHT + 0.02, pitcher_rubber_z())),
    ));

    commands.spawn((
        StadiumPart::Plate,
        Mesh3d(meshes.add(fan_mesh(HOME, &HOME_PLATE_POINTS))),
        MeshMaterial3d(white.clone()),
        Transform::from_xyz(0.0, HOME_PLATE_HEIGHT, 0.0),
    ));
    let base_mesh = meshes.add(Cuboid::new(BASE_SIZE, BASE_HEIGHT, BASE_SIZE));
    for position in BASES {
        commands.spawn((
            StadiumPart::Base,
            Mesh3d(base_mesh.clone()),
            MeshMaterial3d(white.clone()),
            Transform::from_translation(
                base_center(position) + Vec3::Y * (INFIELD_DIRT_HEIGHT + BASE_HEIGHT * 0.5),
            )
            .with_rotation(Quat::from_rotation_y(FRAC_PI_4)),
        ));
    }

    let line_end = feet(fence_feet(Vec2::ONE));
    let line_length = line_end - FOUL_LINE_START;
    let chalk_mesh = meshes.add(strip_mesh(Vec2::new(FOUL_LINE_WIDTH, line_length) * 0.5));
    for angle in [-FRAC_PI_4, FRAC_PI_4] {
        let direction = Vec3::new(angle.sin(), 0.0, angle.cos());
        commands.spawn((
            StadiumPart::Chalk,
            Mesh3d(chalk_mesh.clone()),
            MeshMaterial3d(white.clone()),
            Transform::from_translation(
                HOME + direction * (FOUL_LINE_START + line_length * 0.5) + Vec3::Y * CHALK_HEIGHT,
            )
            .with_rotation(Quat::from_rotation_y(angle)),
        ));
        commands.spawn((
            StadiumPart::Fence,
            Mesh3d(meshes.add(Cylinder::new(0.09, FOUL_POLE_HEIGHT))),
            MeshMaterial3d(yellow.clone()),
            Transform::from_translation(
                HOME + direction * line_end + Vec3::Y * FOUL_POLE_HEIGHT * 0.5,
            ),
        ));
    }
    // Each batter's box is a chalk outline of four flat strips on the dirt around home.
    let half = BATTERS_BOX_SIZE * 0.5;
    let inset = BOX_LINE_WIDTH * 0.5;
    let side_line = meshes.add(strip_mesh(Vec2::new(inset, half.y)));
    let end_line = meshes.add(strip_mesh(Vec2::new(half.x, inset)));
    for side in [-1.0, 1.0] {
        let center = BATTERS_BOX_CENTER * Vec3::new(side, 1.0, 1.0) + Vec3::Y * CHALK_HEIGHT;
        for (mesh, offset) in [
            (&side_line, Vec3::X * (half.x - inset)),
            (&side_line, Vec3::NEG_X * (half.x - inset)),
            (&end_line, Vec3::Z * (half.y - inset)),
            (&end_line, Vec3::NEG_Z * (half.y - inset)),
        ] {
            commands.spawn((
                StadiumPart::Chalk,
                Mesh3d(mesh.clone()),
                MeshMaterial3d(white.clone()),
                Transform::from_translation(center + offset),
            ));
        }
    }

    commands.spawn((
        StadiumPart::Fence,
        Mesh3d(meshes.add(build_fence_mesh())),
        MeshMaterial3d(fence),
        Transform::default(),
    ));
}

/// Depth of the pitching rubber's center: behind the pitcher's pivot (right) foot in the set.
fn pitcher_rubber_z() -> f32 {
    use crate::presentation::figures::{FigureKind, Side, ankle_position, forward_kinematics};
    let pitcher = FigureKind::Pitcher;
    let joints = forward_kinematics(pitcher.anchor(), &pitcher.starting_pose());
    ankle_position(&joints, Side::Right).z + RUBBER_DEPTH * 0.5
}

/// The rubber's depth along the pitch line.
const RUBBER_DEPTH: f32 = 0.18;

/// The mound's center on the field, placed so the rubber is `RUBBER_BEHIND_CENTER` behind it.
pub fn mound_center() -> Vec3 {
    Vec3::new(0.0, 0.0, pitcher_rubber_z() - RUBBER_BEHIND_CENTER)
}

/// The mound's height `offset` (X, Z) from its center: the flat top, then a smoothstep slope
/// that meets the field level and flat at the oval's edge, so there is no lip.
pub fn mound_height(offset: Vec2) -> f32 {
    let reach = (offset / MOUND_RADII).length();
    let slope = ((reach - MOUND_PLATEAU_SHARE) / (1.0 - MOUND_PLATEAU_SHARE)).clamp(0.0, 1.0);
    MOUND_TOP_HEIGHT * (1.0 - slope * slope * (3.0 - 2.0 * slope))
}

/// The highest the ground is within `reach` of `point`: the mound's surface, or 0 off it.
pub fn ground_height(point: Vec3, reach: f32) -> f32 {
    let from_center = (point - mound_center()).xz();
    mound_height(from_center - from_center.clamp_length_max(reach))
}

/// The mound's upward surface normal `offset` from its center.
fn mound_normal(offset: Vec2) -> Vec3 {
    let step = 1e-3;
    let dx = (mound_height(offset + Vec2::X * step) - mound_height(offset - Vec2::X * step))
        / (2.0 * step);
    let dz = (mound_height(offset + Vec2::Y * step) - mound_height(offset - Vec2::Y * step))
        / (2.0 * step);
    Vec3::new(-dx, 1.0, -dz).normalize()
}

/// The mound as a smooth oval: rings out from the center over `mound_height`.
fn mound_mesh() -> Mesh {
    let mut positions = vec![Vec3::Y * mound_height(Vec2::ZERO)];
    let mut normals = vec![Vec3::Y];
    for ring in 1..=MOUND_RINGS {
        let reach = ring as f32 / MOUND_RINGS as f32;
        for segment in 0..MOUND_SEGMENTS {
            let angle = std::f32::consts::TAU * segment as f32 / MOUND_SEGMENTS as f32;
            let offset = Vec2::new(angle.cos(), angle.sin()) * MOUND_RADII * reach;
            positions.push(Vec3::new(offset.x, mound_height(offset), offset.y));
            normals.push(mound_normal(offset));
        }
    }
    let vertex =
        |ring: u32, segment: u32| 1 + (ring - 1) * MOUND_SEGMENTS + segment % MOUND_SEGMENTS;
    let mut indices = Vec::new();
    for segment in 0..MOUND_SEGMENTS {
        indices.extend([0, vertex(1, segment + 1), vertex(1, segment)]);
    }
    for ring in 1..MOUND_RINGS {
        for segment in 0..MOUND_SEGMENTS {
            let (a, b) = (vertex(ring, segment), vertex(ring, segment + 1));
            let (c, d) = (vertex(ring + 1, segment), vertex(ring + 1, segment + 1));
            indices.extend([a, b, c, b, d, c]);
        }
    }
    let uvs: Vec<[f32; 2]> = positions.iter().map(|point| [point.x, point.z]).collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(bevy::mesh::Indices::U32(indices))
}

fn arc_points(center: Vec3, radius: f32, start: f32, end: f32) -> Vec<Vec3> {
    (0..=ARC_SEGMENTS)
        .map(|segment| {
            let angle = start + (end - start) * segment as f32 / ARC_SEGMENTS as f32;
            center + Vec3::new(angle.sin(), 0.0, angle.cos()) * radius
        })
        .collect()
}

fn surface_mesh(vertices: Vec<Vec3>) -> Mesh {
    let normals = vec![[0.0, 1.0, 0.0]; vertices.len()];
    let uvs: Vec<_> = vertices.iter().map(|point| [point.x, point.z]).collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vertices)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
}

/// A flat, upward-facing rectangle centered on the origin, `half_size` across X and along Z.
fn strip_mesh(half_size: Vec2) -> Mesh {
    let (x, z) = (half_size.x, half_size.y);
    fan_mesh(
        Vec3::ZERO,
        &[
            Vec3::new(-x, 0.0, z),
            Vec3::new(x, 0.0, z),
            Vec3::new(x, 0.0, -z),
            Vec3::new(-x, 0.0, -z),
        ],
    )
}

fn fan_mesh(center: Vec3, perimeter: &[Vec3]) -> Mesh {
    let mut vertices = Vec::with_capacity(perimeter.len() * 3);
    for index in 0..perimeter.len() {
        vertices.extend([
            center,
            perimeter[index],
            perimeter[(index + 1) % perimeter.len()],
        ]);
    }
    surface_mesh(vertices)
}

/// Points from the right-field line round to the left-field line, `edge` of the fence's distance
/// from home. The fence is where the rules judge it.
fn fence_arc(edge: impl Fn(f32) -> f32) -> Vec<Vec3> {
    arc_points(Vec3::ZERO, 1.0, -FRAC_PI_4, FRAC_PI_4)
        .into_iter()
        .map(|direction| HOME + direction * edge(feet(fence_feet(direction.xz()))))
        .collect()
}

/// The ground between the lines from the `inner` to the `outer` edge, as in `fence_arc`.
fn fence_ring_mesh(inner: impl Fn(f32) -> f32, outer: impl Fn(f32) -> f32) -> Mesh {
    let (inside, outside) = (fence_arc(inner), fence_arc(outer));
    let mut vertices = Vec::with_capacity(ARC_SEGMENTS * 6);
    for index in 0..ARC_SEGMENTS {
        vertices.extend([
            inside[index],
            outside[index],
            outside[index + 1],
            inside[index],
            outside[index + 1],
            inside[index + 1],
        ]);
    }
    surface_mesh(vertices)
}

fn build_fence_mesh() -> Mesh {
    let points = fence_arc(|fence| fence);
    let mut combined = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    for pair in points.windows(2) {
        let delta = pair[1] - pair[0];
        let mut segment = Cuboid::new(delta.length() + 0.02, FENCE_HEIGHT, 0.18)
            .mesh()
            .build();
        segment.transform_by(
            Transform::from_translation((pair[0] + pair[1]) * 0.5 + Vec3::Y * FENCE_HEIGHT * 0.5)
                .with_rotation(Quat::from_rotation_y(-delta.z.atan2(delta.x))),
        );
        if combined.count_vertices() == 0 {
            combined = segment;
        } else {
            combined
                .merge(&segment)
                .expect("fence segment meshes share the same vertex layout");
        }
    }
    combined
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    #[test]
    fn diamond_uses_regulation_distances_and_the_mound_sits_inside_it() {
        let diamond = [HOME, BASES[0], BASES[1], BASES[2], HOME];
        for pair in diamond.windows(2) {
            assert!((pair[0].distance(pair[1]) / FIELD_UNITS_PER_FOOT - 90.0).abs() < 0.001);
        }
        let release = Vec3::new(0.0, 0.0, crate::app::PITCH_RELEASE_POSITION.z);
        let pitching_distance = HOME.distance(release) / PITCH_UNITS_PER_FOOT;
        assert!((pitching_distance - crate::app::PITCHING_DISTANCE_FEET).abs() < 0.001);
        assert!(pitching_distance >= 60.5);
        let mound = mound_center();
        assert!(mound.z > HOME.z && mound.z + MOUND_RADII.y < BASES[1].z);
    }

    #[test]
    fn the_field_is_drawn_at_the_players_scale() {
        // Spec 014: 1.9 units are a 6 ft player (research R1).
        let picked = 318.0 / 1_000.0;
        assert_eq!(FIELD_UNITS_PER_FOOT, picked);
        let feet = |units: f32| units / picked;
        let square = [HOME, BASES[0], BASES[1], BASES[2]];
        for corner in 0..4 {
            let to = |next: usize| square[(corner + next) % 4] - square[corner];
            assert!((feet(to(1).length()) - 90.0).abs() < 0.01);
            assert!(to(1).dot(to(3)).abs() < 1e-3, "square at corner {corner}");
        }
        assert!((BASE_SIZE - 0.48).abs() < 1e-6);
        assert!((feet(HOME_DIRT_RADIUS) - 13.0).abs() < 0.01);
        assert!((feet(FENCE_HEIGHT) - 8.0).abs() < 0.01);
    }

    #[test]
    fn the_ground_reaches_past_every_flight_in_fair_territory() {
        let ground = fan_mesh(HOME, &ground_outline());
        let corners = ground
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        for degrees in -45..=45 {
            let angle = (degrees as f32).to_radians();
            let point =
                Vec2::new(angle.sin(), angle.cos()) * 600.0 * FIELD_UNITS_PER_FOOT + HOME.xz();
            let covered = corners.as_chunks::<3>().0.iter().any(|triangle| {
                let [a, b, c] = triangle.map(|corner| Vec3::from(corner).xz());
                let sides =
                    [(a, b), (b, c), (c, a)].map(|(from, to)| (to - from).perp_dot(point - from));
                sides.iter().all(|side| *side >= 0.0) || sides.iter().all(|side| *side <= 0.0)
            });
            assert!(covered, "no ground 600 ft out at {degrees} degrees");
        }
    }

    #[test]
    fn what_stands_at_the_plate_and_the_mound_is_where_it_was_in_v0_7_0() {
        let old = 50.0 / 325.0;
        assert_eq!(HOME, Vec3::new(0.0, 0.0, -0.2));
        assert_eq!(MOUND_RADII, Vec2::new(9.0 * old, 10.0 * old));
        assert!((pitcher_rubber_z() - 12.418462).abs() < 1e-4);
        assert!((mound_center().z - (pitcher_rubber_z() - 1.5 * old)).abs() < 1e-4);
        assert_eq!(
            BATTERS_BOX_CENTER,
            Vec3::new(1.085, 0.0, PITCH_CONTACT_POSITION.z)
        );
        assert_eq!(BATTERS_BOX_SIZE, Vec2::new(1.27, 1.91));
    }

    #[test]
    fn corner_bags_sit_in_fair_territory_with_outside_edges_on_the_foul_lines() {
        let rotation = Quat::from_rotation_y(FRAC_PI_4);
        for (corner, line_angle) in [(BASES[0], -FRAC_PI_4), (BASES[2], FRAC_PI_4)] {
            let line = Vec3::new(line_angle.sin(), 0.0, line_angle.cos());
            // Positive distance is toward fair territory (the infield side of the line).
            let fair_side = Vec3::new(-line.x.signum(), 0.0, 0.0);
            let fair_normal = (fair_side - line * fair_side.dot(line)).normalize();
            let center = base_center(corner);
            let bag_corners = [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)]
                .map(|(x, z)| center + rotation * Vec3::new(x, 0.0, z) * BASE_SIZE * 0.5);
            let distances = bag_corners.map(|point| (point - HOME).dot(fair_normal));
            assert_eq!(distances.iter().filter(|d| d.abs() < 1e-4).count(), 2);
            assert!(distances.iter().all(|&d| d > -1e-4));
            assert!(
                bag_corners
                    .iter()
                    .any(|point| point.distance(corner) < 1e-4),
                "a bag corner marks the 90-foot point"
            );
        }
        assert_eq!(base_center(BASES[1]), BASES[1]);
    }

    #[test]
    fn fence_follows_the_scoring_radius_between_both_foul_lines() {
        let points = fence_arc(|fence| fence);
        let away = |point: Vec3| point.distance(HOME) / FIELD_UNITS_PER_FOOT;
        for point in &points {
            assert!((away(*point) - fence_feet((*point - HOME).xz())).abs() < 0.001);
        }
        // Spec 014 US2: 330 ft at both lines, 400 in center.
        assert!((away(points[0]) - 330.0).abs() < 0.01);
        assert!((away(points[ARC_SEGMENTS / 2]) - 400.0).abs() < 0.01);
        assert!((away(points[ARC_SEGMENTS]) - 330.0).abs() < 0.01);
        for point in [points[0], points[ARC_SEGMENTS]] {
            assert!((point.x.abs() - (point.z - HOME.z)).abs() < 0.001);
        }
        let mesh = build_fence_mesh();
        assert_eq!(mesh.count_vertices(), ARC_SEGMENTS * 24);
    }

    #[test]
    fn spawned_field_surfaces_face_up() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_systems(Startup, spawn_stadium);
        app.update();

        let meshes = app.world().resource::<Assets<Mesh>>();
        for (_, mesh) in meshes.iter() {
            let Some(VertexAttributeValues::Float32x3(normals)) =
                mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
            else {
                panic!("stadium mesh must have normals");
            };
            if !normals.iter().all(|normal| *normal == [0.0, 1.0, 0.0]) {
                continue;
            }
            let Some(VertexAttributeValues::Float32x3(vertices)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("stadium mesh must have 3D positions");
            };
            for [a, b, c] in vertices.as_chunks::<3>().0 {
                assert!(
                    (Vec3::from(*b) - Vec3::from(*a))
                        .cross(Vec3::from(*c) - Vec3::from(*a))
                        .y
                        >= -0.001
                );
            }
        }
    }

    #[test]
    fn markings_lie_flat_on_the_ground_with_home_plate_just_above() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_systems(Startup, spawn_stadium);
        app.update();

        let world = app.world_mut();
        let mut parts = world.query::<(&StadiumPart, &Mesh3d, &Transform)>();
        let meshes = world.resource::<Assets<Mesh>>();
        let mut chalk = 0;
        for (part, mesh, pose) in parts.iter(world) {
            let heights: Vec<f32> = meshes
                .get(&mesh.0)
                .unwrap()
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap()
                .iter()
                .map(|&vertex| pose.transform_point(vertex.into()).y)
                .collect();
            let (low, high) = heights
                .iter()
                .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), &y| {
                    (lo.min(y), hi.max(y))
                });
            match part {
                StadiumPart::Chalk => {
                    chalk += 1;
                    assert!(
                        high - low < 1e-5,
                        "chalk is painted flat, not a raised slab"
                    );
                    assert!((low - CHALK_HEIGHT).abs() < 1e-5, "chalk at {low}");
                }
                StadiumPart::Field => {
                    assert!(
                        high - low < 1e-5 && high < CHALK_HEIGHT,
                        "ground layer at {high}"
                    );
                }
                _ => {}
            }
        }
        assert_eq!(chalk, 2 + 2 * 4, "two foul lines and two four-sided boxes");
        const {
            assert!(
                HOME_PLATE_HEIGHT > CHALK_HEIGHT && HOME_PLATE_HEIGHT - HOME_DIRT_HEIGHT <= 0.015
            )
        };
    }

    /// Spec 009 T004 (FR-002, FR-003): both boxes are real size, mirrored, and all their chalk lies
    /// on the home dirt. Measured on what is spawned.
    #[test]
    fn the_batters_boxes_are_real_size_and_lie_on_the_home_dirt() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_systems(Startup, spawn_stadium);
        app.update();

        let world = app.world_mut();
        let mut parts = world.query::<(&StadiumPart, &Mesh3d, &Transform)>();
        let meshes = world.resource::<Assets<Mesh>>();
        // The dirt is drawn as a fan, whose straight edges pass a little inside the circle.
        let dirt = HOME_DIRT_RADIUS * (std::f32::consts::PI / ARC_SEGMENTS as f32).cos();
        let mut boxes = [None::<Rect>; 2];
        for (part, mesh, pose) in parts.iter(world) {
            // Not the foul lines, the only turned chalk: they run on out to the fence.
            if !matches!(part, StadiumPart::Chalk) || pose.rotation != Quat::IDENTITY {
                continue;
            }
            let vertices = meshes.get(&mesh.0).unwrap();
            let vertices = vertices.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
            for &vertex in vertices.as_float3().unwrap() {
                let corner = pose.transform_point(vertex.into());
                let from_home = (corner - HOME).with_y(0.0).length();
                assert!(from_home < dirt, "chalk corner {corner} is off the dirt");
                let at = Vec2::new(corner.x.abs(), corner.z);
                let side = &mut boxes[usize::from(corner.x > 0.0)];
                *side = Some(side.map_or(Rect::from_corners(at, at), |all| all.union_point(at)));
            }
        }
        for (side, chalk) in boxes.into_iter().enumerate() {
            let chalk = chalk.expect("a box on each side");
            let near = |a: f32, b: f32| (a - b).abs() < 1e-4;
            assert!(near(chalk.width(), 1.27), "box {side}: {chalk:?}");
            assert!(near(chalk.height(), 1.91), "box {side}: {chalk:?}");
            assert!(near(chalk.min.x, 0.45), "box {side}: inside line");
            assert!(near(chalk.center().y, HOME.z), "box {side}: {chalk:?}");
        }
    }

    /// Spec 014 US1 playtest: as on a real field, the foul lines start at the boxes' outside edge
    /// and are not drawn through them. They meet the box's chalk with no gap.
    #[test]
    fn the_foul_lines_start_at_the_batters_boxes_and_reach_the_fence() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_systems(Startup, spawn_stadium);
        app.update();

        let world = app.world_mut();
        let mut parts = world.query::<(&StadiumPart, &Mesh3d, &Transform)>();
        let meshes = world.resource::<Assets<Mesh>>();
        let half = BATTERS_BOX_SIZE * 0.5;
        let mut lines = 0;
        for (part, mesh, pose) in parts.iter(world) {
            if !matches!(part, StadiumPart::Chalk) || pose.rotation == Quat::IDENTITY {
                continue;
            }
            lines += 1;
            let vertices = meshes.get(&mesh.0).unwrap();
            let vertices = vertices.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
            let mut corners: Vec<Vec3> = vertices
                .as_float3()
                .unwrap()
                .iter()
                .map(|&vertex| pose.transform_point(vertex.into()) - HOME)
                .collect();
            corners.sort_by(|a, b| a.xz().length().total_cmp(&b.xz().length()));
            let near = corners[0].z.min(corners[1].z);
            assert!(near >= half.y - BOX_LINE_WIDTH, "{near} is inside the box");
            for corner in &corners[..2] {
                assert!(corner.z <= half.y, "a gap at {corner}");
                let across = corner.x.abs() - BATTERS_BOX_CENTER.x;
                assert!(across.abs() < half.x, "{corner} misses the box's front");
            }
            let far = corners[corners.len() - 1].xz().length();
            let fence = feet(fence_feet(Vec2::ONE));
            assert!((far - fence).abs() < 0.01, "ends at {far}");
        }
        assert_eq!(lines, 2);
    }

    #[test]
    fn the_pitcher_and_its_rubber_stand_on_the_mound() {
        use crate::presentation::figures::{
            ANKLE_HEIGHT, FigureKind, RELEASE_STEP, Side, ankle_position, forward_kinematics,
            pitcher_pose,
        };
        let mound = mound_center();
        let rubber = pitcher_rubber_z();
        assert!(
            (rubber - mound.z - RUBBER_BEHIND_CENTER).abs() < 1e-5,
            "the rubber is 1.5 feet behind the mound's center"
        );
        let offset = |point: Vec3| Vec2::new(point.x - mound.x, point.z - mound.z);
        assert_eq!(
            mound_height(offset(Vec3::new(0.0, 0.0, rubber))),
            MOUND_TOP_HEIGHT,
            "on the flat top"
        );
        // Every foot is on or above the mound through the whole windup, never in it.
        let anchor = FigureKind::Pitcher.anchor();
        for step in 0..=RELEASE_STEP + 40 {
            let joints = forward_kinematics(anchor, &pitcher_pose(step as f32));
            for side in Side::BOTH {
                let ankle = ankle_position(&joints, side);
                let surface = mound_height(offset(ankle));
                assert!(
                    ankle.y - ANKLE_HEIGHT >= surface - 0.03,
                    "step {step}: {side:?} foot sinks {} into the mound",
                    surface - (ankle.y - ANKLE_HEIGHT)
                );
            }
        }
    }

    #[test]
    fn the_mound_slopes_smoothly_down_to_the_field_with_no_lip() {
        for angle in [0.0_f32, 0.7, 1.6, 2.5, 3.9] {
            let direction = Vec2::new(angle.cos(), angle.sin()) * MOUND_RADII;
            assert_eq!(
                mound_height(direction),
                0.0,
                "level with the field at the edge"
            );
            assert!(
                mound_height(direction * 0.98) < 0.002,
                "and flat as it gets there"
            );
            let mut previous = MOUND_TOP_HEIGHT;
            for tenth in 0..=100 {
                let height = mound_height(direction * tenth as f32 / 100.0);
                assert!(height <= previous + 1e-6, "never rises toward the edge");
                assert!(previous - height < 0.02, "no step: {previous} to {height}");
                previous = height;
            }
        }
    }
}
