use bevy::prelude::*;

const FIELD_WIDTH: f32 = 64.0;
const FIELD_DEPTH: f32 = 84.0;
const FIELD_THICKNESS: f32 = 0.1;
const MOUND_HEIGHT: f32 = 0.45;
const MOUND_SIZE: f32 = 1.8;
const PLATE_WIDTH: f32 = 0.55;
const PLATE_DEPTH: f32 = 0.45;
const FENCE_RADIUS: f32 = 44.0;
const FENCE_HEIGHT: f32 = 3.2;
const FENCE_SEGMENTS: usize = 11;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
pub enum StadiumPart {
    Field,
    Fence,
    Mound,
    Plate,
    Batter,
    Pitcher,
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
        Transform::from_xyz(-20.0, 40.0, -10.0).looking_at(Vec3::new(0.0, 0.0, 16.0), Vec3::Y),
    ));
}

pub fn spawn_stadium(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let field_mesh = meshes.add(Cuboid::new(FIELD_WIDTH, FIELD_THICKNESS, FIELD_DEPTH));
    let infield_mesh = meshes.add(Cuboid::new(22.0, FIELD_THICKNESS * 2.0, 22.0));
    let fence_mesh = meshes.add(build_fence_mesh());
    let mound_mesh = meshes.add(Cuboid::new(MOUND_SIZE, MOUND_HEIGHT, MOUND_SIZE));
    let plate_mesh = meshes.add(Cuboid::new(PLATE_WIDTH, 0.08, PLATE_DEPTH));
    let batter_mesh = meshes.add(Cuboid::new(0.5, 1.7, 0.5));
    let pitcher_mesh = meshes.add(Cuboid::new(0.5, 1.8, 0.5));

    let grass_material = materials.add(Color::srgb(0.16, 0.45, 0.21));
    let dirt_material = materials.add(Color::srgb(0.54, 0.40, 0.28));
    let fence_material = materials.add(Color::srgb(0.31, 0.35, 0.39));
    let mound_material = materials.add(Color::srgb(0.60, 0.49, 0.35));
    let plate_material = materials.add(Color::srgb(0.94, 0.94, 0.92));
    let batter_material = materials.add(Color::srgb(0.08, 0.15, 0.71));
    let pitcher_material = materials.add(Color::srgb(0.72, 0.17, 0.10));

    commands.spawn((
        StadiumPart::Field,
        Mesh3d(field_mesh.clone()),
        MeshMaterial3d(grass_material),
        Transform::from_xyz(0.0, -FIELD_THICKNESS * 0.5, 16.0),
    ));

    commands.spawn((
        StadiumPart::Field,
        Mesh3d(infield_mesh),
        MeshMaterial3d(dirt_material),
        Transform::from_xyz(0.0, 0.0, 8.0),
    ));

    commands.spawn((
        StadiumPart::Fence,
        Mesh3d(fence_mesh),
        MeshMaterial3d(fence_material),
        Transform::default(),
    ));

    commands.spawn((
        StadiumPart::Mound,
        Mesh3d(mound_mesh),
        MeshMaterial3d(mound_material),
        Transform::from_xyz(0.0, MOUND_HEIGHT * 0.5, 18.5),
    ));

    commands.spawn((
        StadiumPart::Plate,
        Mesh3d(plate_mesh),
        MeshMaterial3d(plate_material),
        Transform::from_xyz(0.0, 0.05, -0.3),
    ));

    commands.spawn((
        StadiumPart::Batter,
        Mesh3d(batter_mesh),
        MeshMaterial3d(batter_material),
        Transform::from_xyz(-0.8, 0.85, -0.9),
    ));

    commands.spawn((
        StadiumPart::Pitcher,
        Mesh3d(pitcher_mesh),
        MeshMaterial3d(pitcher_material),
        Transform::from_xyz(0.0, 0.9, 18.0),
    ));
}

fn build_fence_mesh() -> Mesh {
    let segment_transform = |segment: usize| {
        let progress = segment as f32 / (FENCE_SEGMENTS - 1) as f32;
        let angle = -0.95 + (1.90 * progress);
        let x = angle.sin() * FENCE_RADIUS;
        let z = angle.cos() * FENCE_RADIUS + 6.0;
        Transform::from_xyz(x, FENCE_HEIGHT * 0.5, z).with_rotation(Quat::from_rotation_y(-angle))
    };

    let mut combined = Cuboid::new(4.2, FENCE_HEIGHT, 0.35).mesh().build();
    combined.transform_by(segment_transform(0));
    for segment in 1..FENCE_SEGMENTS {
        let mut part = Cuboid::new(4.2, FENCE_HEIGHT, 0.35).mesh().build();
        part.transform_by(segment_transform(segment));
        combined
            .merge(&part)
            .expect("fence segment meshes share the same vertex layout");
    }
    combined
}
