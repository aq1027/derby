use bevy::prelude::*;

use crate::app::PresentationSnapshot;
use crate::platform::persistence::{PlayerSettings, SystemMotionPreference};

const CONTACT_SHAKE_SECONDS: f32 = 0.3;
const CONTACT_SHAKE_INTENSITY: f32 = 0.12;
const HOME_RUN_SHAKE_INTENSITY: f32 = 0.35;

const CAMERA_POSITION: Vec3 = Vec3::new(-16.0, 12.0, 26.0);
const CAMERA_LOOK_AT: Vec3 = Vec3::new(0.0, 3.0, 16.0);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
pub struct GameplayCamera;

#[derive(Debug, Default, Resource)]
struct CameraShake {
    remaining: f32,
    intensity: f32,
    previous_swing_number: u32,
}

pub struct GameplayCameraPlugin;

impl Plugin for GameplayCameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CameraShake>();
        app.init_resource::<PlayerSettings>();
        app.init_resource::<SystemMotionPreference>();
        app.add_systems(Startup, spawn_gameplay_camera);
        app.add_systems(
            Update,
            (
                toggle_reduced_motion,
                trigger_camera_shake,
                apply_camera_shake,
            )
                .chain(),
        );
    }
}

fn toggle_reduced_motion(
    keyboard: Res<ButtonInput<KeyCode>>,
    system_preference: Res<SystemMotionPreference>,
    mut settings: ResMut<PlayerSettings>,
) {
    if keyboard.just_pressed(KeyCode::KeyV) {
        let effective = settings.effective_reduced_motion(system_preference.prefers_reduced_motion);
        settings.reduced_motion = Some(!effective);
    }
}

fn trigger_camera_shake(snapshot: Res<PresentationSnapshot>, mut shake: ResMut<CameraShake>) {
    let has_new_result = snapshot.swing_number > shake.previous_swing_number;
    shake.previous_swing_number = snapshot.swing_number;
    if !has_new_result || matches!(snapshot.timing_label, "Miss" | "None") {
        return;
    }

    shake.remaining = CONTACT_SHAKE_SECONDS;
    shake.intensity = if snapshot.is_home_run {
        HOME_RUN_SHAKE_INTENSITY
    } else {
        CONTACT_SHAKE_INTENSITY
    };
}

fn apply_camera_shake(
    time: Res<Time>,
    settings: Res<PlayerSettings>,
    system_preference: Res<SystemMotionPreference>,
    mut shake: ResMut<CameraShake>,
    mut camera_query: Query<&mut Transform, With<GameplayCamera>>,
) {
    shake.remaining = (shake.remaining - time.delta_secs()).max(0.0);
    let reduced_motion =
        settings.effective_reduced_motion(system_preference.prefers_reduced_motion);

    if let Ok(mut transform) = camera_query.single_mut() {
        transform.translation =
            CAMERA_POSITION + camera_shake_offset(shake.remaining, shake.intensity, reduced_motion);
    }
}

pub fn camera_shake_offset(remaining: f32, intensity: f32, reduced_motion: bool) -> Vec3 {
    if reduced_motion || remaining <= 0.0 {
        return Vec3::ZERO;
    }

    let decay = (remaining / CONTACT_SHAKE_SECONDS).clamp(0.0, 1.0);
    let phase = remaining * 90.0;
    Vec3::new(phase.sin(), (phase * 1.3).cos(), 0.0) * intensity * decay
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
    use bevy::math::Vec3;

    use super::{camera_shake_offset, gameplay_camera_transform};

    #[test]
    fn reduced_motion_disables_camera_shake() {
        assert_ne!(camera_shake_offset(0.2, 0.35, false), Vec3::ZERO);
        assert_eq!(camera_shake_offset(0.2, 0.35, true), Vec3::ZERO);
        assert_eq!(camera_shake_offset(0.0, 0.35, false), Vec3::ZERO);
    }

    #[test]
    fn camera_is_positioned_for_stable_full_field_view() {
        let transform = gameplay_camera_transform();
        assert_eq!(transform.translation.x, -16.0);
        assert_eq!(transform.translation.y, 12.0);
        assert_eq!(transform.translation.z, 26.0);
    }
}
