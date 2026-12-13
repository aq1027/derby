use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

use bevy::asset::RenderAssetUsages;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;

use crate::app::{PITCH_CONTACT_POSITION, PITCH_RELEASE_POSITION, SCENE_UNITS_PER_FOOT};
use crate::game::ball_flight::DEFAULT_FENCE_DISTANCE_FEET;

pub const FENCE_RADIUS: f32 = DEFAULT_FENCE_DISTANCE_FEET * SCENE_UNITS_PER_FOOT;
const FENCE_HEIGHT: f32 = 8.0 * SCENE_UNITS_PER_FOOT;
const ARC_SEGMENTS: usize = 64;
const BASE_PATH: f32 = 90.0 * SCENE_UNITS_PER_FOOT;
const BASE_CORNER: f32 = BASE_PATH * std::f32::consts::FRAC_1_SQRT_2;
const HOME: Vec3 = Vec3::new(0.0, 0.0, PITCH_CONTACT_POSITION.z);
const MOUND: Vec3 = Vec3::new(0.0, 0.0, PITCH_RELEASE_POSITION.z);
/// The mound: a low disc, its center raised this much.
const MOUND_CENTER_HEIGHT: f32 = 0.15;
const MOUND_THICKNESS: f32 = 0.22;
/// The center of the mound's top, where the pitcher stands.
pub const MOUND_TOP: Vec3 = Vec3::new(
    MOUND.x,
    MOUND_CENTER_HEIGHT + MOUND_THICKNESS * 0.5,
    MOUND.z,
);
const BASES: [Vec3; 3] = [
    Vec3::new(-BASE_CORNER, 0.0, HOME.z + BASE_CORNER),
    Vec3::new(0.0, 0.0, HOME.z + 2.0 * BASE_CORNER),
    Vec3::new(BASE_CORNER, 0.0, HOME.z + BASE_CORNER),
];

const BASE_SIZE: f32 = 0.6;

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
        Transform::from_xyz(-20.0, 40.0, -10.0).looking_at(MOUND, Vec3::Y),
    ));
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

    let mut perimeter = arc_points(HOME, FENCE_RADIUS + 4.0, -0.86, 0.86);
    perimeter.extend(arc_points(HOME, 5.0, FRAC_PI_2, 3.0 * FRAC_PI_2));
    commands.spawn((
        StadiumPart::Field,
        Mesh3d(meshes.add(fan_mesh(HOME, &perimeter))),
        MeshMaterial3d(grass.clone()),
        Transform::default(),
    ));

    for band in 0..5 {
        let inner = band as f32 * 10.0;
        commands.spawn((
            StadiumPart::Field,
            Mesh3d(meshes.add(ring_mesh(inner, inner + 5.0, -FRAC_PI_4, FRAC_PI_4))),
            MeshMaterial3d(mowed_grass.clone()),
            Transform::from_xyz(0.0, 0.01, 0.0),
        ));
    }

    // The dirt arc keeps its regulation center even though the gameplay mound sits farther back.
    let mut infield_arc = vec![HOME];
    infield_arc.extend(arc_points(
        HOME + Vec3::Z * 60.5 * SCENE_UNITS_PER_FOOT,
        14.5,
        -1.26,
        1.26,
    ));
    commands.spawn((
        StadiumPart::Field,
        Mesh3d(meshes.add(fan_mesh(HOME, &infield_arc))),
        MeshMaterial3d(dirt.clone()),
        Transform::from_xyz(0.0, 0.02, 0.0),
    ));
    let infield_center = HOME + Vec3::Z * BASE_CORNER;
    let inset = BASE_CORNER - 1.1;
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
        Transform::from_xyz(0.0, 0.04, 0.0),
    ));

    commands.spawn((
        StadiumPart::Field,
        Mesh3d(meshes.add(ring_mesh(
            FENCE_RADIUS - 2.3,
            FENCE_RADIUS,
            -FRAC_PI_4,
            FRAC_PI_4,
        ))),
        MeshMaterial3d(dirt.clone()),
        Transform::from_xyz(0.0, 0.03, 0.0),
    ));
    commands.spawn((
        StadiumPart::Field,
        Mesh3d(meshes.add(Cylinder::new(1.7, 0.06))),
        MeshMaterial3d(dirt.clone()),
        Transform::from_translation(HOME + Vec3::Y * 0.05),
    ));
    commands.spawn((
        StadiumPart::Mound,
        Mesh3d(meshes.add(Cylinder::new(9.0 * SCENE_UNITS_PER_FOOT, MOUND_THICKNESS))),
        MeshMaterial3d(dirt.clone()),
        Transform::from_translation(MOUND + Vec3::Y * MOUND_CENTER_HEIGHT),
    ));
    commands.spawn((
        StadiumPart::Plate,
        Mesh3d(meshes.add(Cuboid::new(0.65, 0.04, RUBBER_DEPTH))),
        MeshMaterial3d(white.clone()),
        // The rubber sits under the pitcher's pivot foot, just behind it.
        Transform::from_translation(Vec3::new(0.0, 0.28, pitcher_rubber_z())),
    ));

    let home_plate = [
        HOME + Vec3::new(-0.3, 0.0, 0.3),
        HOME + Vec3::new(0.3, 0.0, 0.3),
        HOME + Vec3::new(0.3, 0.0, 0.0),
        HOME + Vec3::new(0.0, 0.0, -0.3),
        HOME + Vec3::new(-0.3, 0.0, 0.0),
    ];
    commands.spawn((
        StadiumPart::Plate,
        Mesh3d(meshes.add(fan_mesh(HOME, &home_plate))),
        MeshMaterial3d(white.clone()),
        Transform::from_xyz(0.0, 0.1, 0.0),
    ));
    let base_mesh = meshes.add(Cuboid::new(BASE_SIZE, 0.12, BASE_SIZE));
    for position in BASES {
        commands.spawn((
            StadiumPart::Base,
            Mesh3d(base_mesh.clone()),
            MeshMaterial3d(white.clone()),
            Transform::from_translation(base_center(position) + Vec3::Y * 0.12)
                .with_rotation(Quat::from_rotation_y(FRAC_PI_4)),
        ));
    }

    let chalk_mesh = meshes.add(Cuboid::new(0.09, 0.025, FENCE_RADIUS));
    for angle in [-FRAC_PI_4, FRAC_PI_4] {
        let direction = Vec3::new(angle.sin(), 0.0, angle.cos());
        commands.spawn((
            StadiumPart::Chalk,
            Mesh3d(chalk_mesh.clone()),
            MeshMaterial3d(white.clone()),
            Transform::from_translation(HOME + direction * FENCE_RADIUS * 0.5 + Vec3::Y * 0.1)
                .with_rotation(Quat::from_rotation_y(angle)),
        ));
        commands.spawn((
            StadiumPart::Fence,
            Mesh3d(meshes.add(Cylinder::new(0.09, 6.0))),
            MeshMaterial3d(yellow.clone()),
            Transform::from_translation(HOME + direction * FENCE_RADIUS + Vec3::Y * 3.0),
        ));
    }
    let box_mesh = meshes.add(Cuboid::new(0.8, 0.025, 1.3));
    let box_interior = meshes.add(Cuboid::new(0.66, 0.03, 1.16));
    for x in [-0.85, 0.85] {
        commands.spawn((
            StadiumPart::Chalk,
            Mesh3d(box_mesh.clone()),
            MeshMaterial3d(white.clone()),
            Transform::from_translation(HOME + Vec3::new(x, 0.1, -0.2)),
        ));
        commands.spawn((
            StadiumPart::Field,
            Mesh3d(box_interior.clone()),
            MeshMaterial3d(dirt.clone()),
            Transform::from_translation(HOME + Vec3::new(x, 0.12, -0.2)),
        ));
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

fn ring_mesh(inner: f32, outer: f32, start: f32, end: f32) -> Mesh {
    let inside = arc_points(HOME, inner, start, end);
    let outside = arc_points(HOME, outer, start, end);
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
    let points = arc_points(HOME, FENCE_RADIUS, -FRAC_PI_4, FRAC_PI_4);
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
            assert!((pair[0].distance(pair[1]) / SCENE_UNITS_PER_FOOT - 90.0).abs() < 0.001);
        }
        let pitching_distance = HOME.distance(MOUND) / SCENE_UNITS_PER_FOOT;
        assert!((pitching_distance - crate::app::PITCHING_DISTANCE_FEET).abs() < 0.001);
        assert!(pitching_distance >= 60.5);
        assert!(MOUND.z > HOME.z && MOUND.z < BASES[1].z);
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
        let points = arc_points(HOME, FENCE_RADIUS, -FRAC_PI_4, FRAC_PI_4);
        for point in &points {
            assert!((point.distance(HOME) / SCENE_UNITS_PER_FOOT - 325.0).abs() < 0.001);
        }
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
    fn the_pitcher_and_its_rubber_stand_on_the_mound() {
        let anchor = crate::presentation::figures::pitcher_anchor().translation;
        let radius = 9.0 * SCENE_UNITS_PER_FOOT;
        assert!(anchor.xz().distance(MOUND.xz()) < radius - 0.2, "{anchor}");
        assert!(
            pitcher_rubber_z() + RUBBER_DEPTH < MOUND.z + radius,
            "on the mound"
        );
        assert!(pitcher_rubber_z() > MOUND.z, "behind the mound's center");
    }
}
