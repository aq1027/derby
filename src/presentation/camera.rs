use bevy::prelude::*;

const CAMERA_POSITION: Vec3 = Vec3::new(-16.0, 12.0, 26.0);
const CAMERA_LOOK_AT: Vec3 = Vec3::new(0.0, 3.0, 16.0);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
pub struct GameplayCamera;

pub struct GameplayCameraPlugin;

impl Plugin for GameplayCameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_gameplay_camera);
    }
}

pub fn gameplay_camera_transform() -> Transform {
    Transform::from_translation(CAMERA_POSITION).looking_at(CAMERA_LOOK_AT, Vec3::Y)
}

pub fn spawn_gameplay_camera(
    mut commands: Commands,
    existing: Query<Entity, With<GameplayCamera>>,
) {
    if !existing.is_empty() {
        return;
    }

    commands.spawn((
        GameplayCamera,
        Camera3d::default(),
        gameplay_camera_transform(),
    ));
}

#[cfg(test)]
mod tests {
    use super::gameplay_camera_transform;

    #[test]
    fn camera_is_positioned_for_stable_full_field_view() {
        let transform = gameplay_camera_transform();
        assert_eq!(transform.translation.x, -16.0);
        assert_eq!(transform.translation.y, 12.0);
        assert_eq!(transform.translation.z, 26.0);
    }
}
