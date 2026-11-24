use bevy::prelude::*;

use crate::game::{PitchResolved, StartRound, SwingRequested};
use crate::presentation::stadium::StadiumPart;

const PITCH_DURATION_STEPS: u64 = 72;
const SWING_FEEDBACK_STEPS: u64 = 12;
const FLIGHT_DURATION_STEPS: u64 = 90;

const PITCH_RELEASE_POSITION: Vec3 = Vec3::new(0.0, 2.0, 18.0);
const PITCH_CONTACT_POSITION: Vec3 = Vec3::new(0.0, 1.1, -0.2);
const FLIGHT_DIRECTION: Vec3 = Vec3::new(0.0, 0.65, 1.0);

#[derive(Debug, Default, Resource)]
pub struct AnimationTimeline {
    fixed_step: u64,
    pitch_start_step: Option<u64>,
    swing_step: Option<u64>,
    resolved_step: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
pub struct BallVisual;

pub struct GameplayAnimationPlugin;

impl Plugin for GameplayAnimationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AnimationTimeline>();
        app.add_systems(Startup, spawn_ball_visual);
        app.add_systems(
            FixedUpdate,
            (
                advance_timeline_step,
                synchronize_timeline_from_events,
                update_pitch_phase,
            ),
        );
        app.add_systems(Update, (animate_ball_visual, animate_batter_swing));
    }
}

pub fn spawn_ball_visual(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        BallVisual,
        Mesh3d(meshes.add(Sphere::new(0.12))),
        MeshMaterial3d(materials.add(Color::WHITE)),
        Transform::from_translation(PITCH_RELEASE_POSITION),
    ));
}

fn advance_timeline_step(mut timeline: ResMut<AnimationTimeline>) {
    timeline.fixed_step += 1;
}

fn synchronize_timeline_from_events(
    mut timeline: ResMut<AnimationTimeline>,
    mut start_round_events: MessageReader<StartRound>,
    mut swing_events: MessageReader<SwingRequested>,
    mut resolved_events: MessageReader<PitchResolved>,
) {
    if start_round_events.read().next().is_some() {
        timeline.pitch_start_step = Some(timeline.fixed_step);
        timeline.swing_step = None;
        timeline.resolved_step = None;
    }

    for swing in swing_events.read() {
        timeline.swing_step = Some(swing.fixed_step);
    }

    if resolved_events.read().next().is_some() {
        timeline.resolved_step = Some(timeline.fixed_step);
    }
}

fn update_pitch_phase(mut timeline: ResMut<AnimationTimeline>) {
    let Some(pitch_start) = timeline.pitch_start_step else {
        return;
    };

    if timeline.resolved_step.is_none()
        && timeline.fixed_step.saturating_sub(pitch_start) >= PITCH_DURATION_STEPS
    {
        timeline.resolved_step = Some(timeline.fixed_step);
    }
}

fn animate_ball_visual(
    timeline: Res<AnimationTimeline>,
    mut ball_query: Query<&mut Transform, With<BallVisual>>,
) {
    let mut ball_transform = match ball_query.single_mut() {
        Ok(transform) => transform,
        Err(_) => return,
    };

    let Some(pitch_start) = timeline.pitch_start_step else {
        ball_transform.translation = PITCH_RELEASE_POSITION;
        return;
    };

    let pitch_progress = normalized_step_progress(
        timeline.fixed_step.saturating_sub(pitch_start),
        PITCH_DURATION_STEPS,
    );

    if timeline.resolved_step.is_none() {
        ball_transform.translation = pitch_position(pitch_progress);
        return;
    }

    let flight_progress = normalized_step_progress(
        timeline
            .fixed_step
            .saturating_sub(timeline.resolved_step.expect("checked above")),
        FLIGHT_DURATION_STEPS,
    );
    ball_transform.translation = flight_position(flight_progress);
}

fn animate_batter_swing(
    timeline: Res<AnimationTimeline>,
    mut stadium_query: Query<(&StadiumPart, &mut Transform)>,
) {
    for (stadium_part, mut transform) in &mut stadium_query {
        if *stadium_part != StadiumPart::Batter {
            continue;
        }

        let is_swinging = timeline.swing_step.is_some_and(|swing_step| {
            timeline.fixed_step >= swing_step
                && timeline.fixed_step.saturating_sub(swing_step) <= SWING_FEEDBACK_STEPS
        });

        if is_swinging {
            transform.rotation = Quat::from_rotation_y(-0.35);
            transform.translation.x = -0.95;
        } else {
            transform.rotation = Quat::IDENTITY;
            transform.translation.x = -0.8;
        }
    }
}

pub fn normalized_step_progress(elapsed_steps: u64, duration_steps: u64) -> f32 {
    if duration_steps == 0 {
        return 1.0;
    }

    (elapsed_steps as f32 / duration_steps as f32).clamp(0.0, 1.0)
}

pub fn pitch_position(progress: f32) -> Vec3 {
    PITCH_RELEASE_POSITION.lerp(PITCH_CONTACT_POSITION, progress.clamp(0.0, 1.0))
}

pub fn flight_position(progress: f32) -> Vec3 {
    let bounded = progress.clamp(0.0, 1.0);
    let gravity_drop = bounded * bounded * 6.0;
    let displacement = FLIGHT_DIRECTION * (44.0 * bounded);
    PITCH_CONTACT_POSITION + displacement - Vec3::Y * gravity_drop
}

#[cfg(test)]
mod tests {
    use super::{flight_position, normalized_step_progress, pitch_position};

    #[test]
    fn fixed_step_progress_is_bounded() {
        assert_eq!(normalized_step_progress(0, 60), 0.0);
        assert_eq!(normalized_step_progress(30, 60), 0.5);
        assert_eq!(normalized_step_progress(120, 60), 1.0);
    }

    #[test]
    fn pitch_path_moves_toward_plate() {
        let start = pitch_position(0.0);
        let midpoint = pitch_position(0.5);
        let end = pitch_position(1.0);

        assert!(midpoint.z < start.z);
        assert!(end.z < midpoint.z);
    }

    #[test]
    fn flight_path_progresses_downfield() {
        let start = flight_position(0.0);
        let midpoint = flight_position(0.5);
        let end = flight_position(1.0);

        assert!(midpoint.z > start.z);
        assert!(end.z > midpoint.z);
    }
}
