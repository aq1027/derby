use bevy::prelude::*;

fn main() {
    let mut app = derby::app::build_render_app();
    app.add_systems(Startup, spawn_smoke_scene);
    app.run();
}

fn spawn_smoke_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::default())),
        MeshMaterial3d(materials.add(Color::srgb(0.12, 0.62, 0.28))),
        Transform::from_xyz(0.0, 0.5, 0.0),
    ));

    commands.spawn((
        DirectionalLight::default(),
        Transform::from_xyz(4.0, 8.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(-2.5, 2.5, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}
