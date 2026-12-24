use bevy::camera::ScalingMode;
use bevy::math::Vec3Swizzles;
use bevy::prelude::*;
use bevy::ui::IsDefaultUiCamera;

use crate::app::{
    BallPresentation, ContactKind, FigureCues, GameRulesSet, HitFlightCue, Outcome,
    PITCH_CONTACT_POSITION, PresentationSnapshot, RuleClock,
};
use crate::game::pitching::Hand;
use crate::platform::persistence::{
    CameraHeight, CameraView, PlayerSettings, SystemMotionPreference,
};
use crate::presentation::animation::ball_scene_position;
use crate::presentation::figures::{reflected, smoothstep};
use crate::presentation::plate_view::{
    PLATE_VIEW_SHAKE_SCALE, PlateViewInputs, PlateViewPose, REFERENCE_ASPECT,
};
use crate::presentation::stadium::{FENCE_CENTER_RADIUS, FIELD_GROWTH, FIELD_UNITS_PER_FOOT};

const CONTACT_SHAKE_SECONDS: f32 = 0.3;
const CONTACT_SHAKE_INTENSITY: f32 = 0.12;
const HOME_RUN_SHAKE_INTENSITY: f32 = 0.35;

/// How much more of the field the waiting side view shows than in v0.7.0, so the bigger infield
/// fits (spec 014 research R5).
pub const SIDE_VIEW_SHARE: f32 = 1.35;
// Widened about the batter's middle, one unit up, which stays at the same place on the screen.
const CAMERA_POSITION: Vec3 = Vec3::new(
    -28.0 * SIDE_VIEW_SHARE,
    1.0 + 20.5 * SIDE_VIEW_SHARE,
    -0.5 * SIDE_VIEW_SHARE,
);
const CAMERA_LOOK_AT: Vec3 = Vec3::new(0.0, 1.0 + 4.5 * SIDE_VIEW_SHARE, 8.5 * SIDE_VIEW_SHARE);
const FIELD_VIEW_SIZE: Vec2 = Vec2::new(38.0 * SIDE_VIEW_SHARE, 25.0 * SIDE_VIEW_SHARE);
/// Feet from home where the side view starts to zoom out for a hit, and where it is all the way out.
const SIDE_ZOOM_FEET: (f32, f32) = (20.0, 180.0);
/// How far behind the side camera things are still drawn: a high ball by the near foul line is
/// closer to the first-base side than the camera is.
const SIDE_VIEW_BEHIND: f32 = 2.0 * FENCE_CENTER_RADIUS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
pub struct GameplayCamera;

#[derive(Debug, Default, Resource)]
struct CameraShake {
    remaining: f32,
    intensity: f32,
    previous_results: usize,
}

pub struct GameplayCameraPlugin;

impl Plugin for GameplayCameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CameraShake>();
        app.init_resource::<PlayerSettings>();
        app.init_resource::<SystemMotionPreference>();
        app.init_resource::<RuleClock>();
        app.init_resource::<FigureCues>();
        app.init_resource::<PresentationSnapshot>();
        app.add_systems(Startup, spawn_gameplay_camera);
        app.add_systems(
            Update,
            (trigger_camera_shake, update_gameplay_camera)
                .chain()
                .after(GameRulesSet),
        );
    }
}

fn trigger_camera_shake(snapshot: Res<PresentationSnapshot>, mut shake: ResMut<CameraShake>) {
    let results = snapshot.results_recorded();
    let has_new_result = results > shake.previous_results;
    shake.previous_results = results;
    let Some(last) = snapshot
        .last_result
        .filter(|last| has_new_result && last.outcome != Outcome::Miss)
    else {
        return;
    };

    shake.remaining = CONTACT_SHAKE_SECONDS;
    shake.intensity = if last.outcome == Outcome::HomeRun {
        HOME_RUN_SHAKE_INTENSITY
    } else {
        CONTACT_SHAKE_INTENSITY
    };
}

#[allow(clippy::too_many_arguments)]
fn update_gameplay_camera(
    time: Res<Time>,
    settings: Res<PlayerSettings>,
    system_preference: Res<SystemMotionPreference>,
    ball: Res<BallPresentation>,
    clock: Res<RuleClock>,
    cues: Res<FigureCues>,
    snapshot: Option<Res<PresentationSnapshot>>,
    hit: Option<Res<HitFlightCue>>,
    mut shake: ResMut<CameraShake>,
    mut camera_query: Query<(&mut Transform, &mut Projection, &Camera), With<GameplayCamera>>,
) {
    shake.remaining = (shake.remaining - time.delta_secs()).max(0.0);
    let shake_disabled = !settings.effective_camera_shake(system_preference.prefers_reduced_motion);

    let Ok((mut transform, mut projection, camera)) = camera_query.single_mut() else {
        return;
    };
    let viewport = camera
        .logical_viewport_size()
        .filter(|viewport| viewport.min_element() > 0.0);
    let aspect = viewport.map_or(REFERENCE_ASPECT, |viewport| viewport.x / viewport.y);
    let shake_offset = camera_shake_offset(shake.remaining, shake.intensity, shake_disabled);
    // The plate view's pose is worked out from the rule step and the app's cues alone (R2), so a
    // paused game's camera holds still. The replay's position comes from the cue's start step and the
    // rule clock, the same position `FlightReplay` publishes.
    let plate = PlateViewInputs {
        step: clock.step(),
        meet_step: cues
            .contact
            .filter(|contact| contact.kind == ContactKind::Contact)
            .map(|contact| contact.meet_step),
        hit: hit.as_deref(),
        reduced_motion: settings.effective_reduced_motion(system_preference.prefers_reduced_motion),
        height: settings.camera_height,
    };
    let view = gameplay_view_for(
        settings.camera_view,
        *ball,
        plate,
        aspect,
        shake_offset,
        snapshot.map_or(Hand::Right, |snapshot| snapshot.match_up.batter),
    );
    if *transform != view.transform {
        *transform = view.transform;
    }

    match view.plate_pose {
        None => {
            if !matches!(*projection, Projection::Orthographic(_)) {
                *projection = Projection::Orthographic(gameplay_camera_projection());
            }
            let zoom = side_view_zoom(*ball);
            if let Projection::Orthographic(orthographic) = &*projection
                && orthographic.scale != zoom
                && let Projection::Orthographic(orthographic) = &mut *projection
            {
                orthographic.scale = zoom;
            }
            if let Projection::Orthographic(orthographic) = &*projection
                && let Some(viewport) = viewport
            {
                let origin = camera_viewport_origin(viewport);
                if orthographic.viewport_origin != origin
                    && let Projection::Orthographic(orthographic) = &mut *projection
                {
                    orthographic.viewport_origin = origin;
                }
            }
        }
        Some(pose) => {
            let wanted = pose.projection(aspect);
            let current_fov = match &*projection {
                Projection::Perspective(perspective) => Some(perspective.fov),
                _ => None,
            };
            if current_fov != Some(wanted.fov) {
                *projection = Projection::Perspective(wanted);
            }
        }
    }
}

/// One frame of the gameplay camera: its transform (shake included), and the plate view's pose
/// for its perspective projection, or `None` for the side view's orthographic one.
#[derive(Debug, Clone, Copy, PartialEq)]
struct GameplayView {
    transform: Transform,
    plate_pose: Option<PlateViewPose>,
}

/// A right-handed batter's view; see `gameplay_view_for`.
#[cfg(test)]
fn gameplay_view(
    view: CameraView,
    ball: BallPresentation,
    plate: PlateViewInputs,
    aspect: f32,
    shake_offset: Vec3,
) -> GameplayView {
    gameplay_view_for(view, ball, plate, aspect, shake_offset, Hand::Right)
}

/// Picks the chosen view's pose (spec 005 research R1). The side view is exactly as in spec 004:
/// its fixed pose, its tracking pan, and the shake offset in world axes, all mirrored for a
/// left-handed `batter` so it faces the batter's front (spec 011 research R3). The plate view takes
/// its shot from `plate` (the pitch shot, the follow, the return, or the reduced-motion still) and
/// applies the shake along its own right and up axes, scaled by `PLATE_VIEW_SHAKE_SCALE` (R8); it is
/// on the pitch line, the same for either hand.
fn gameplay_view_for(
    view: CameraView,
    ball: BallPresentation,
    plate: PlateViewInputs,
    aspect: f32,
    shake_offset: Vec3,
    batter: Hand,
) -> GameplayView {
    match view {
        CameraView::Side => {
            let mut transform = side_view_transform(batter);
            transform.translation +=
                camera_tracking_offset_for(ball, batter) + batter.point(shake_offset);
            GameplayView {
                transform,
                plate_pose: None,
            }
        }
        CameraView::Plate => {
            let pose = plate.pose(aspect);
            let mut transform = pose.transform();
            transform.translation += (transform.right() * shake_offset.x
                + transform.up() * shake_offset.y)
                * PLATE_VIEW_SHAKE_SCALE;
            GameplayView {
                transform,
                plate_pose: Some(pose),
            }
        }
    }
}

#[cfg(test)]
fn camera_tracking_offset(ball: BallPresentation) -> Vec3 {
    camera_tracking_offset_for(ball, Hand::Right)
}

/// How far the side view pans to keep a hit in view, from its spot for `batter`.
fn camera_tracking_offset_for(ball: BallPresentation, batter: Hand) -> Vec3 {
    if !matches!(ball, BallPresentation::Flight { .. }) {
        return Vec3::ZERO;
    }

    let rotation = side_view_transform(batter).rotation;
    let size = FIELD_VIEW_SIZE * side_view_zoom(ball);
    let position = rotation.inverse() * (ball_scene_position(ball) - batter.point(CAMERA_LOOK_AT));
    // Let contact play out in the infield before panning to keep the hit below the HUD. The
    // lower limit leaves room for the landing marker, which sits on the grass below the ball.
    let framed_position = position.truncate().clamp(
        Vec2::new(-size.x * 0.3, -size.y * 0.38),
        Vec2::new(size.x * 0.3, size.y * 0.15),
    );
    rotation * (position.truncate() - framed_position).extend(0.0)
}

/// How much of the field the side view shows with a ball in play at `point`, against v0.7.0: the
/// waiting view's share by the infield, then smoothly out to the field's growth, so a hit crosses
/// the screen as it did (spec 014 research R5). By the distance from home along the ground only, so
/// a bounce or a pause changes nothing.
pub fn side_zoom(point: Vec3) -> f32 {
    SIDE_VIEW_SHARE + (FIELD_GROWTH - SIDE_VIEW_SHARE) * way_out(point)
}

/// How far out a hit at `point` is: 0 by the infield, where the side view starts to zoom, to 1 where
/// it ends.
pub fn way_out(point: Vec3) -> f32 {
    let feet = (point - PITCH_CONTACT_POSITION).xz().length() / FIELD_UNITS_PER_FOOT;
    let (near, far) = SIDE_ZOOM_FEET;
    smoothstep((feet - near) / (far - near))
}

/// The side view's projection scale: 1 for the waiting view, more as a hit leaves the infield.
fn side_view_zoom(ball: BallPresentation) -> f32 {
    match ball {
        BallPresentation::Flight { .. } => side_zoom(ball_scene_position(ball)) / SIDE_VIEW_SHARE,
        _ => 1.0,
    }
}

/// Shake offset; `disabled` is true when the camera shake setting is off or reduced motion is
/// effective.
pub fn camera_shake_offset(remaining: f32, intensity: f32, disabled: bool) -> Vec3 {
    if disabled || remaining <= 0.0 {
        return Vec3::ZERO;
    }

    let decay = (remaining / CONTACT_SHAKE_SECONDS).clamp(0.0, 1.0);
    let phase = remaining * 90.0;
    Vec3::new(phase.sin(), (phase * 1.3).cos(), 0.0) * intensity * decay
}

pub fn gameplay_camera_transform() -> Transform {
    Transform::from_translation(CAMERA_POSITION).looking_at(CAMERA_LOOK_AT, Vec3::Y)
}

/// The side view's resting pose for `batter`: today's on the first-base side for a right-hander,
/// its reflection on the third-base side for a left-hander, so it always faces the batter's front.
pub fn side_view_transform(batter: Hand) -> Transform {
    match batter {
        Hand::Right => gameplay_camera_transform(),
        Hand::Left => reflected(gameplay_camera_transform()),
    }
}

/// A view with no ball in play, to draw it once while loading (`prepare.rs`).
pub fn resting_view(view: CameraView, height: CameraHeight) -> (Transform, Projection) {
    match view {
        CameraView::Side => (
            gameplay_camera_transform(),
            Projection::Orthographic(gameplay_camera_projection()),
        ),
        CameraView::Plate => {
            let pose = PlateViewPose::pitch_shot(height, REFERENCE_ASPECT);
            let projection = Projection::Perspective(pose.projection(REFERENCE_ASPECT));
            (pose.transform(), projection)
        }
    }
}

fn gameplay_camera_projection() -> OrthographicProjection {
    OrthographicProjection {
        scaling_mode: ScalingMode::AutoMin {
            min_width: FIELD_VIEW_SIZE.x,
            min_height: FIELD_VIEW_SIZE.y,
        },
        near: -SIDE_VIEW_BEHIND,
        ..OrthographicProjection::default_3d()
    }
}

fn camera_viewport_origin(viewport: Vec2) -> Vec2 {
    let view_height = FIELD_VIEW_SIZE
        .y
        .max(FIELD_VIEW_SIZE.x * viewport.y / viewport.x);
    // Keep the bottom of the field fixed; portrait's extra space belongs above it for the HUD.
    Vec2::new(0.5, FIELD_VIEW_SIZE.y * 0.5 / view_height)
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
        // Not the camera that draws the other view while loading (`prepare.rs`).
        IsDefaultUiCamera,
        Projection::Orthographic(gameplay_camera_projection()),
        gameplay_camera_transform(),
    ));
}

#[cfg(test)]
mod tests {
    use bevy::camera::CameraProjection;
    use bevy::prelude::*;

    use super::{
        CAMERA_POSITION, CameraShake, GameplayCamera, SIDE_VIEW_SHARE, ball_scene_position,
        camera_shake_offset, camera_tracking_offset, camera_viewport_origin,
        gameplay_camera_projection, gameplay_camera_transform, gameplay_view, gameplay_view_for,
        side_view_zoom, side_zoom, spawn_gameplay_camera, update_gameplay_camera,
    };
    use crate::app::{BallPresentation, PITCH_CONTACT_POSITION, PITCH_RELEASE_POSITION};
    use crate::game::ball_flight::{CONTACT_ORIGIN_FEET, fence_feet, simulate_flight};
    use crate::game::hitting::HitType;
    use crate::game::pitching::Hand;
    use crate::game::swing::SwingResult;
    use crate::platform::persistence::{
        BallFlight, CameraHeight, CameraView, PlayerSettings, SystemMotionPreference,
    };
    use crate::presentation::animation::{flight_scene_position, landing_marker_position};
    use crate::presentation::figures::{FigureKind, figure_points};
    use crate::presentation::plate_view::{
        PLATE_VIEW_SHAKE_SCALE, PlateViewInputs, PlateViewPose, REFERENCE_ASPECT, pitch_eye,
    };
    use crate::presentation::stadium::FIELD_GROWTH;
    use crate::presentation::stadium::{StadiumPart, spawn_stadium};
    use bevy::camera::ScalingMode;

    #[test]
    fn reduced_motion_disables_camera_shake() {
        assert_ne!(camera_shake_offset(0.2, 0.35, false), Vec3::ZERO);
        assert_eq!(camera_shake_offset(0.2, 0.35, true), Vec3::ZERO);
        assert_eq!(camera_shake_offset(0.0, 0.35, false), Vec3::ZERO);
    }

    #[test]
    fn infield_view_keeps_players_and_bases_visible_with_a_readable_pitch() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_systems(Startup, spawn_stadium);
        app.update();

        let world = app.world_mut();
        let mut parts = world.query::<(&StadiumPart, &Mesh3d, &Transform)>();
        let meshes = world.resource::<Assets<Mesh>>();
        let view_from_world = gameplay_camera_transform().to_matrix().inverse();

        for (width, height, min_pitch_fraction) in [
            (960.0, 540.0, 0.24),
            (1280.0, 720.0, 0.24),
            (1920.0, 1080.0, 0.24),
            (2560.0, 1440.0, 0.24),
            (1000.0, 525.0, 0.23),
            (390.0, 844.0, 0.28),
            (1024.0, 768.0, 0.28),
        ] {
            let viewport = Vec2::new(width, height);
            let clip_from_world = viewport_projection(viewport) * view_from_world;
            let mut min = Vec2::splat(f32::INFINITY);
            let mut max = Vec2::splat(f32::NEG_INFINITY);
            for (part, mesh, pose) in parts.iter(world) {
                // All the bases show on PC shapes; on squarer screens second base is just past the
                // edge, and held upright the game asks for the phone to be turned (spec 014 R2).
                let squarer = width < height * 1.5;
                if matches!(
                    part,
                    StadiumPart::Field | StadiumPart::Fence | StadiumPart::Chalk
                ) || (squarer && *part == StadiumPart::Base)
                {
                    continue;
                }
                let clip_from_local = clip_from_world * pose.to_matrix();
                let vertices = meshes
                    .get(&mesh.0)
                    .unwrap()
                    .attribute(Mesh::ATTRIBUTE_POSITION)
                    .unwrap()
                    .as_float3()
                    .unwrap();
                for &vertex in vertices {
                    let ndc = clip_from_local.project_point3(vertex.into()).truncate();
                    min = min.min(ndc);
                    max = max.max(ndc);
                }
            }
            assert!(
                min.cmpge(Vec2::splat(-0.985)).all() && max.cmple(Vec2::splat(0.985)).all(),
                "{viewport}: infield bounds {min} to {max}"
            );

            for kind in FigureKind::ALL {
                for point in figure_points(kind, kind.anchor(), &kind.starting_pose()) {
                    let ndc = clip_from_world.project_point3(point);
                    assert!(
                        ndc.truncate().abs().cmple(Vec2::splat(0.985)).all(),
                        "{viewport}: the {kind:?} in its starting pose leaves the view at {ndc}"
                    );
                }
            }

            let batter = clip_from_world.project_point3(PITCH_CONTACT_POSITION);
            let pitcher = clip_from_world.project_point3(PITCH_RELEASE_POSITION);
            assert!(
                (pitcher.x - batter.x) * 0.5 >= min_pitch_fraction / SIDE_VIEW_SHARE,
                "{viewport}: leave enough space to see the pitch travel right to left"
            );
        }
        assert_eq!(
            camera_tracking_offset(BallPresentation::Pitch {
                position: PITCH_CONTACT_POSITION,
                spin: Quat::IDENTITY,
            }),
            Vec3::ZERO
        );
        assert_eq!(
            camera_tracking_offset(BallPresentation::Waiting),
            Vec3::ZERO
        );
    }

    /// Hits that reach every part of the field, as the paths the rules fly.
    fn hits_everywhere() -> Vec<Vec<Vec3>> {
        let mut paths = Vec::new();
        for spray in (-60..=60).step_by(10) {
            for launch_deg in [2.0, 12.0, 25.0, 40.0, 60.0, 80.0] {
                for speed in [60.0, 110.0, 168.0] {
                    let launch = crate::game::hitting::Launch::new(
                        spray as f32,
                        launch_deg,
                        speed,
                        1_500.0,
                        0.0,
                        false,
                        false,
                    );
                    paths.push(simulate_flight(&launch).unwrap().path);
                }
            }
        }
        paths
    }

    fn in_flight(point: Vec3) -> BallPresentation {
        BallPresentation::Flight {
            offset_feet: point - CONTACT_ORIGIN_FEET,
            spin: Quat::IDENTITY,
        }
    }

    #[test]
    fn the_waiting_side_view_shows_a_third_more_with_the_batter_in_the_same_place() {
        for viewport in [
            Vec2::new(1280.0, 720.0),
            Vec2::new(1024.0, 768.0),
            Vec2::new(844.0, 390.0),
        ] {
            // v0.7.0's camera: its place, where it looked, and the 38 x 25 units it showed.
            let mut old = OrthographicProjection {
                scaling_mode: ScalingMode::AutoMin {
                    min_width: 38.0,
                    min_height: 25.0,
                },
                viewport_origin: camera_viewport_origin(viewport),
                ..OrthographicProjection::default_3d()
            };
            old.update(viewport.x, viewport.y);
            let old_pose = Transform::from_xyz(-28.0, 21.5, -0.5)
                .looking_at(Vec3::new(0.0, 5.5, 8.5), Vec3::Y);
            let old = old.get_clip_from_view() * old_pose.to_matrix().inverse();
            let now =
                viewport_projection(viewport) * gameplay_camera_transform().to_matrix().inverse();

            let batter = Vec3::Y;
            let place = |view: Mat4, point: Vec3| view.project_point3(point).truncate();
            assert!(place(old, batter).distance(place(now, batter)) < 1e-4);
            for along in [Vec3::X, Vec3::Y, Vec3::Z] {
                let was = place(old, batter + along) - place(old, batter);
                let is = place(now, batter + along) - place(now, batter);
                assert!((was / 1.35).distance(is) < 1e-4, "{viewport} {along}");
            }
        }
    }

    #[test]
    fn the_side_view_zooms_out_smoothly_with_the_balls_distance_from_home() {
        for ball in [
            BallPresentation::Waiting,
            BallPresentation::Pitch {
                position: PITCH_RELEASE_POSITION,
                spin: Quat::IDENTITY,
            },
        ] {
            assert_eq!(side_view_zoom(ball), 1.0);
        }
        let at = |spray: f32, feet: f32, up: f32| {
            side_zoom(flight_scene_position(Vec3::new(
                spray.sin() * feet,
                up,
                spray.cos() * feet,
            )))
        };
        for spray in [-0.9, -0.3, 0.0, 0.6] {
            for up in [-3.0, 0.0, 90.0] {
                assert!((at(spray, 0.0, up) - 1.35).abs() < 1e-5);
                assert!((at(spray, 20.0, up) - 1.35).abs() < 1e-5);
                for feet in [180.0, 325.0, 540.0] {
                    assert!((at(spray, feet, up) - FIELD_GROWTH).abs() < 1e-5);
                }
                for feet in 0..400 {
                    let (near, far) = (at(spray, feet as f32, up), at(0.0, feet as f32 + 1.0, 0.0));
                    assert!(far >= near - 1e-5, "never back in as the ball goes out");
                }
            }
        }
        // The hardest hit there is, shown at the start's three path points a step.
        for path in hits_everywhere() {
            for points in path.windows(4) {
                let zoom =
                    |point: Vec3| side_zoom(flight_scene_position(point - CONTACT_ORIGIN_FEET));
                let step = (zoom(points[3]) - zoom(points[0])).abs();
                assert!(step <= 0.04, "a jump of {step}");
            }
        }
    }

    #[test]
    fn the_side_view_shows_the_whole_of_every_hit_from_either_side() {
        for viewport in [
            Vec2::new(1280.0, 720.0),
            Vec2::new(1024.0, 768.0),
            Vec2::new(844.0, 390.0),
        ] {
            for path in hits_everywhere() {
                for &point in path.iter().step_by(5).chain(path.last()) {
                    let ball = in_flight(point);
                    let mirrored = in_flight(Hand::Left.point(point));
                    let seen = [(ball, Hand::Right), (mirrored, Hand::Left)].map(|(ball, hand)| {
                        let view = gameplay_view_for(
                            CameraView::Side,
                            ball,
                            PlateViewInputs::default(),
                            viewport.x / viewport.y,
                            Vec3::ZERO,
                            hand,
                        );
                        (zoomed_projection(viewport, ball) * view.transform.to_matrix().inverse())
                            .project_point3(ball_scene_position(ball))
                    });
                    let [right, left] = seen;
                    assert!(
                        right.x.abs() < 0.95 && right.y.abs() < 0.95,
                        "{viewport}: {point} is off the screen at {right}"
                    );
                    assert!(
                        (0.0..=1.0).contains(&right.z),
                        "{viewport}: {point} is behind the camera at {right}"
                    );
                    assert!(
                        (right.x + left.x).abs() < 1e-3 && (right.y - left.y).abs() < 1e-3,
                        "{viewport}: {point} is not mirrored: {right} and {left}"
                    );
                }
            }
        }
    }

    #[test]
    fn camera_tracks_a_home_run_without_losing_the_ball() {
        let hit = SwingResult::resolve(6, 72, 72, 57..=87, 0);
        assert!(hit.is_home_run());
        let path = simulate_flight(&hit.launch()).unwrap().path;

        for viewport in [Vec2::new(1280.0, 720.0), Vec2::new(390.0, 844.0)] {
            let mut max_tracking_distance: f32 = 0.0;
            for &point in &path {
                let offset_feet = point - CONTACT_ORIGIN_FEET;
                let offset = camera_tracking_offset(BallPresentation::Flight {
                    offset_feet,
                    spin: Quat::IDENTITY,
                });
                max_tracking_distance = max_tracking_distance.max(offset.length());
                let mut transform = gameplay_camera_transform();
                transform.translation += offset;
                let clip_from_world =
                    zoomed_projection(viewport, in_flight(point)) * transform.to_matrix().inverse();
                let ndc = clip_from_world.project_point3(flight_scene_position(offset_feet));
                assert!(ndc.x.abs() < 0.9 && ndc.y > -0.95 && ndc.y < 0.5, "{ndc}");
            }
            assert!(
                max_tracking_distance > 20.0,
                "follow the hit into the outfield"
            );
        }
    }

    #[test]
    fn landings_on_the_foul_lines_at_the_fence_stay_in_view() {
        for spray_deg in [45.0_f32, -45.0, 0.0] {
            let spray = spray_deg.to_radians();
            let toward = Vec3::new(spray.sin(), 0.0, spray.cos());
            let landing = toward * fence_feet(toward.xz());
            let offset_feet = landing - CONTACT_ORIGIN_FEET;
            let tracking = camera_tracking_offset(BallPresentation::Flight {
                offset_feet,
                spin: Quat::IDENTITY,
            });

            for viewport in [
                Vec2::new(1280.0, 720.0),
                Vec2::new(960.0, 540.0),
                Vec2::new(390.0, 844.0),
            ] {
                let mut transform = gameplay_camera_transform();
                transform.translation += tracking;
                let clip_from_world = zoomed_projection(viewport, in_flight(landing))
                    * transform.to_matrix().inverse();
                for (what, point) in [
                    ("landing marker", landing_marker_position(landing)),
                    ("ball", flight_scene_position(offset_feet)),
                ] {
                    let ndc = clip_from_world.project_point3(point);
                    assert!(
                        ndc.x.abs() < 0.95 && ndc.y.abs() < 0.95,
                        "{spray_deg}° at {viewport}: {what} off screen at {ndc}"
                    );
                }
            }
        }
    }

    /// The four landscape viewports the figures must stay inside (research R12).
    const FIGURE_VIEWPORTS: [Vec2; 4] = [
        Vec2::new(960.0, 540.0),
        Vec2::new(1280.0, 720.0),
        Vec2::new(1920.0, 1080.0),
        Vec2::new(2560.0, 1440.0),
    ];

    #[test]
    fn the_batter_at_full_reach_and_full_lean_back_stays_in_view() {
        use crate::app::{PITCH_WINDOW_END, PITCH_WINDOW_START, meet_contact_step, new_pitch};
        use crate::presentation::figures::{
            BATTER_FOLLOW_THROUGH_STEPS, batter_contact_pose, batter_follow_through,
        };

        let pitch = new_pitch(0);
        let anchor = FigureKind::Batter.anchor();
        // Every contact in the window, from the bat at full reach out front (window start) to the
        // full lean back (window end), through the follow-through with the bat out.
        let mut poses = Vec::new();
        for step in PITCH_WINDOW_START..=PITCH_WINDOW_END {
            let contact = batter_contact_pose(pitch.position_at(meet_contact_step(&pitch, step)));
            for since in 0..=BATTER_FOLLOW_THROUGH_STEPS {
                poses.push((step, since, batter_follow_through(&contact, since as f32)));
            }
        }

        for viewport in FIGURE_VIEWPORTS {
            let clip_from_world =
                viewport_projection(viewport) * gameplay_camera_transform().to_matrix().inverse();
            for (step, since, pose) in &poses {
                for point in figure_points(FigureKind::Batter, anchor, pose) {
                    let ndc = clip_from_world.project_point3(point);
                    assert!(
                        ndc.truncate().abs().cmple(Vec2::splat(0.985)).all(),
                        "{viewport}: the batter's swing at step {step}, {since} steps on, \
                         leaves the view at {ndc}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_catcher_and_the_reactions_stay_in_view() {
        use crate::presentation::animation::flight_scene_position;
        use crate::presentation::figures::{
            MAX_REACTION_TURN, catcher_pose, pitcher_anchor, pitcher_pose, turned_toward,
        };

        // The catcher crouched, rising, and risen and turned toward hits across the field; the
        // pitcher turned to follow them.
        let mut figures = Vec::new();
        for spray_deg in [-50.0_f32, 0.0, 50.0] {
            let spray = spray_deg.to_radians();
            let landing = flight_scene_position(
                Vec3::new(spray.sin(), 0.0, spray.cos()) * 300.0 - CONTACT_ORIGIN_FEET,
            );
            for rise in [0.0, 0.5, 1.0] {
                let pose = catcher_pose(rise);
                let anchor = turned_toward(
                    FigureKind::Catcher.anchor(),
                    &pose,
                    landing,
                    MAX_REACTION_TURN,
                    rise,
                );
                figures.push((FigureKind::Catcher, anchor, pose));
            }
            let pose = pitcher_pose(400.0);
            let anchor = turned_toward(pitcher_anchor(), &pose, landing, MAX_REACTION_TURN, 1.0);
            figures.push((FigureKind::Pitcher, anchor, pose));
        }

        for viewport in FIGURE_VIEWPORTS {
            let clip_from_world =
                viewport_projection(viewport) * gameplay_camera_transform().to_matrix().inverse();
            for (kind, anchor, pose) in &figures {
                for point in figure_points(*kind, *anchor, pose) {
                    let ndc = clip_from_world.project_point3(point);
                    assert!(
                        ndc.truncate().abs().cmple(Vec2::splat(0.985)).all(),
                        "{viewport}: the {kind:?} leaves the view at {ndc}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_side_view_keeps_its_spec_004_pose_tracking_and_shake() {
        let shake = Vec3::new(0.2, -0.1, 0.0);
        let hit = SwingResult::resolve(6, 72, 72, 57..=87, 0);
        let path = simulate_flight(&hit.launch()).unwrap().path;
        let balls = [
            BallPresentation::Waiting,
            BallPresentation::Pitch {
                position: PITCH_RELEASE_POSITION,
                spin: Quat::IDENTITY,
            },
            BallPresentation::Flight {
                offset_feet: path[path.len() / 2] - CONTACT_ORIGIN_FEET,
                spin: Quat::IDENTITY,
            },
        ];
        for ball in balls {
            for aspect in [REFERENCE_ASPECT, 4.0 / 3.0] {
                let view = gameplay_view(
                    CameraView::Side,
                    ball,
                    PlateViewInputs::default(),
                    aspect,
                    shake,
                );
                assert_eq!(view.plate_pose, None, "orthographic");
                let expected = gameplay_camera_transform().rotation;
                assert_eq!(view.transform.rotation, expected);
                assert_eq!(
                    view.transform.translation,
                    CAMERA_POSITION + (camera_tracking_offset(ball) + shake),
                    "{ball:?}"
                );
            }
        }
    }

    #[test]
    fn the_plate_view_starts_from_the_still_pitch_shot_with_scaled_shake() {
        let heights = CameraHeight::ALL.into_iter();
        for (height, aspect) in heights.flat_map(|at| [(at, REFERENCE_ASPECT), (at, 4.0 / 3.0)]) {
            let inputs = PlateViewInputs {
                height,
                ..PlateViewInputs::default()
            };
            let pose = PlateViewPose::pitch_shot(height, aspect);
            let still = gameplay_view(
                CameraView::Plate,
                BallPresentation::Pitch {
                    position: PITCH_CONTACT_POSITION,
                    spin: Quat::IDENTITY,
                },
                inputs,
                aspect,
                Vec3::ZERO,
            );
            assert_eq!(still.plate_pose, Some(pose));
            assert_eq!(still.transform, pose.transform());

            let shake = Vec3::new(0.3, -0.2, 0.0);
            let shaken = gameplay_view(
                CameraView::Plate,
                BallPresentation::Waiting,
                inputs,
                aspect,
                shake,
            );
            let offset = shaken.transform.translation - pitch_eye(height);
            let base = pose.transform();
            assert!((offset.dot(*base.right()) - shake.x * PLATE_VIEW_SHAKE_SCALE).abs() < 1e-5);
            assert!((offset.dot(*base.up()) - shake.y * PLATE_VIEW_SHAKE_SCALE).abs() < 1e-5);
            assert!(
                offset.dot(*base.forward()).abs() < 1e-5,
                "never along the view"
            );
            assert_eq!(shaken.transform.rotation, base.rotation);
        }
    }

    #[test]
    fn the_camera_takes_the_chosen_views_projection_each_frame() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<CameraShake>()
            .init_resource::<SystemMotionPreference>()
            .init_resource::<crate::app::RuleClock>()
            .init_resource::<crate::app::FigureCues>()
            .insert_resource(BallPresentation::Waiting)
            .insert_resource(PlayerSettings::default())
            .add_systems(Startup, spawn_gameplay_camera)
            .add_systems(Update, update_gameplay_camera);

        let camera = |app: &mut App| {
            app.update();
            let world = app.world_mut();
            let mut query =
                world.query_filtered::<(&Transform, &Projection), With<GameplayCamera>>();
            let (transform, projection) = query.single(world).unwrap();
            (*transform, projection.clone())
        };

        let (transform, projection) = camera(&mut app);
        assert_eq!(
            transform,
            PlateViewPose::pitch_shot(CameraHeight::default(), REFERENCE_ASPECT).transform()
        );
        assert!(
            matches!(projection, Projection::Perspective(_)),
            "the plate view is the default"
        );

        app.world_mut().resource_mut::<PlayerSettings>().camera_view = CameraView::Side;
        let (transform, projection) = camera(&mut app);
        assert_eq!(transform, gameplay_camera_transform());
        assert!(matches!(projection, Projection::Orthographic(_)));

        app.world_mut().resource_mut::<PlayerSettings>().camera_view = CameraView::Plate;
        let (_, projection) = camera(&mut app);
        let Projection::Perspective(perspective) = projection else {
            panic!("switching back gives the perspective projection again");
        };
        assert!(
            (perspective.fov
                - PlateViewPose::pitch_shot(CameraHeight::default(), REFERENCE_ASPECT)
                    .vertical_fov_deg
                    .to_radians())
            .abs()
                < 1e-6
        );
    }

    #[test]
    fn the_plate_view_follows_the_hit_from_the_rule_clock_and_the_cues() {
        use crate::app::{ContactCue, ContactKind, FlightDisplay, HitFlightCue, ReplayPace};
        use crate::presentation::plate_view::FOLLOW_HOLD_STEPS;

        let hit = SwingResult::resolve(6, 72, 72, 57..=87, 0);
        let path = simulate_flight(&hit.launch()).unwrap().path;
        let display = FlightDisplay::new(PITCH_CONTACT_POSITION, &path, hit.landing());
        let cue = HitFlightCue::new(
            &display,
            &path,
            500,
            ReplayPace::new(
                BallFlight::default(),
                HitType::from_launch_deg(hit.launch().launch_deg()),
                &path,
            ),
        );
        let contact = ContactCue {
            step: 500,
            meet_step: 500,
            point: PITCH_CONTACT_POSITION,
            kind: ContactKind::Contact,
            load_held: 0,
        };

        // Mid-follow, the view is the plate view's pose for that step.
        let step = 500 + FOLLOW_HOLD_STEPS + 40;
        let inputs = PlateViewInputs {
            step,
            meet_step: Some(500),
            hit: Some(&cue),
            reduced_motion: false,
            height: CameraHeight::default(),
        };
        let expected = inputs.pose(REFERENCE_ASPECT);
        assert_ne!(
            expected,
            PlateViewPose::pitch_shot(CameraHeight::default(), REFERENCE_ASPECT),
            "moved"
        );
        let view = gameplay_view(
            CameraView::Plate,
            BallPresentation::Waiting,
            inputs,
            REFERENCE_ASPECT,
            Vec3::ZERO,
        );
        assert_eq!(view.plate_pose, Some(expected));
        assert_eq!(view.transform, expected.transform());
        assert_eq!(contact.meet_step, 500);
    }

    #[test]
    fn the_camera_reads_the_rule_clock_and_the_apps_cues_during_a_hit() {
        use bevy::app::FixedUpdate;

        use crate::app::{
            AssetsReady, FigureCues, HitFlightCue, Initialization, PITCH_IDEAL_CONTACT_STEP,
            RuleClock, build_app,
        };
        use crate::game::state::RoundState;
        use crate::game::{StartRound, SwingRequested};

        let mut app = build_app();
        app.add_plugins(super::GameplayCameraPlugin);
        // Shake off, so the camera's transform is exactly the pose.
        app.insert_resource(PlayerSettings {
            camera_shake: false,
            ..PlayerSettings::default()
        });
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();
        let state = |app: &App| app.world().resource::<Initialization>().state();
        let step = |app: &App| app.world().resource::<RuleClock>().step();
        while state(&app) != RoundState::PitchInFlight {
            app.world_mut().run_schedule(FixedUpdate);
        }
        let swing = step(&app) + PITCH_IDEAL_CONTACT_STEP;
        while step(&app) < swing {
            app.world_mut().run_schedule(FixedUpdate);
        }
        app.world_mut().write_message(SwingRequested {
            fixed_step: swing,
            load_started_step: None,
        });
        app.update();

        let mut moved = false;
        for _ in 0..80 {
            app.world_mut().run_schedule(FixedUpdate);
            app.update();
            let world = app.world_mut();
            let cue = world
                .get_resource::<HitFlightCue>()
                .cloned()
                .expect("a hit");
            let inputs = PlateViewInputs {
                step: world.resource::<RuleClock>().step(),
                meet_step: world.resource::<FigureCues>().contact.map(|c| c.meet_step),
                hit: Some(&cue),
                reduced_motion: false,
                height: CameraHeight::default(),
            };
            let expected = inputs.pose(REFERENCE_ASPECT).transform();
            let mut query = world.query_filtered::<&Transform, With<GameplayCamera>>();
            let transform = *query.single(world).unwrap();
            assert!(transform.translation.distance(expected.translation) < 1e-5);
            let turned = transform.forward().angle_between(*expected.forward());
            assert!(turned < 1e-3, "{turned}");
            moved |= transform
                != PlateViewPose::pitch_shot(CameraHeight::default(), REFERENCE_ASPECT).transform();
        }
        assert!(moved, "the camera follows the hit");
    }

    /// Spec 005 US3: at any step of a follow, either view gives its own pose with the ball in
    /// view, and the side view's pose is the pre-feature one (its fixed pose plus tracking).
    #[test]
    fn switching_views_mid_follow_gives_each_views_pose_with_the_ball_in_view() {
        use crate::app::{FlightDisplay, HitFlightCue, PITCH_IDEAL_CONTACT_STEP, ReplayPace};
        use crate::presentation::plate_view::test_view::ScreenView;

        // A home run, a pulled fly ball, and a sliced line drive.
        let hits = [
            SwingResult::resolve(6, 72, 72, 57..=87, 0),
            SwingResult::resolve(3, 64, PITCH_IDEAL_CONTACT_STEP, 57..=87, 7),
            SwingResult::resolve(9, 80, PITCH_IDEAL_CONTACT_STEP, 57..=87, 11),
        ];
        let meet = 500;
        for hit in hits {
            let path = simulate_flight(&hit.launch()).unwrap().path;
            let display = FlightDisplay::new(PITCH_CONTACT_POSITION, &path, hit.landing());
            let cue = HitFlightCue::new(
                &display,
                &path,
                meet,
                ReplayPace::new(
                    BallFlight::default(),
                    HitType::from_launch_deg(hit.launch().launch_deg()),
                    &path,
                ),
            );
            for step in meet..=cue.replay_end_step() {
                let position = cue.position_at(step);
                let offset_feet = display.shown(&path, position) - CONTACT_ORIGIN_FEET;
                let ball = BallPresentation::Flight {
                    offset_feet,
                    spin: Quat::IDENTITY,
                };
                let ball_point = flight_scene_position(offset_feet);
                assert!(ball_point.distance(cue.shown_at(position)) < 1e-4);
                let inputs = PlateViewInputs {
                    step,
                    meet_step: Some(meet),
                    hit: Some(&cue),
                    reduced_motion: false,
                    height: CameraHeight::default(),
                };
                for viewport in [Vec2::new(1280.0, 720.0), Vec2::new(1024.0, 768.0)] {
                    let aspect = viewport.x / viewport.y;

                    let plate = gameplay_view(CameraView::Plate, ball, inputs, aspect, Vec3::ZERO);
                    let pose = inputs.pose(aspect);
                    assert_eq!(plate.plate_pose, Some(pose));
                    assert_eq!(plate.transform, pose.transform());
                    assert!(
                        ScreenView::new(&pose, viewport).in_view(ball_point),
                        "plate view at step {step}, {viewport}: the ball leaves the view"
                    );

                    let side = gameplay_view(CameraView::Side, ball, inputs, aspect, Vec3::ZERO);
                    assert_eq!(side.plate_pose, None);
                    let mut before_feature = gameplay_camera_transform();
                    before_feature.translation += camera_tracking_offset(ball);
                    assert_eq!(side.transform, before_feature, "step {step}");
                    let clip_from_world =
                        viewport_projection(viewport) * side.transform.to_matrix().inverse();
                    let ndc = clip_from_world.project_point3(ball_point);
                    assert!(
                        ndc.truncate().abs().cmple(Vec2::splat(0.985)).all(),
                        "side view at step {step}, {viewport}: the ball leaves the view at {ndc}"
                    );
                }
            }
        }
    }

    /// Flipping the setting every frame during a real hit: each frame's camera is the chosen
    /// view's pose for that frame, with no lag or blend carried over from the other view.
    #[test]
    fn flipping_the_view_every_frame_of_a_hit_never_carries_the_other_views_pose() {
        use bevy::app::FixedUpdate;

        use crate::app::{
            AssetsReady, FigureCues, HitFlightCue, Initialization, PITCH_IDEAL_CONTACT_STEP,
            RuleClock, build_app,
        };
        use crate::game::state::RoundState;
        use crate::game::{StartRound, SwingRequested};

        let mut app = build_app();
        app.add_plugins(super::GameplayCameraPlugin);
        app.insert_resource(PlayerSettings {
            camera_shake: false,
            ..PlayerSettings::default()
        });
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();
        let state = |app: &App| app.world().resource::<Initialization>().state();
        let step = |app: &App| app.world().resource::<RuleClock>().step();
        while state(&app) != RoundState::PitchInFlight {
            app.world_mut().run_schedule(FixedUpdate);
        }
        let swing = step(&app) + PITCH_IDEAL_CONTACT_STEP;
        while step(&app) < swing {
            app.world_mut().run_schedule(FixedUpdate);
        }
        app.world_mut().write_message(SwingRequested {
            fixed_step: swing,
            load_started_step: None,
        });
        app.update();

        let mut views_seen = [false; 2];
        for frame in 0..120 {
            let view = if frame % 3 == 0 {
                CameraView::Side
            } else {
                CameraView::Plate
            };
            app.world_mut().resource_mut::<PlayerSettings>().camera_view = view;
            app.world_mut().run_schedule(FixedUpdate);
            app.update();
            let world = app.world_mut();
            let cue = world
                .get_resource::<HitFlightCue>()
                .cloned()
                .expect("a hit");
            let ball = *world.resource::<BallPresentation>();
            let mut query =
                world.query_filtered::<(&Transform, &Projection), With<GameplayCamera>>();
            let (transform, projection) = query.single(world).unwrap();
            let (transform, projection) = (*transform, projection.clone());
            match view {
                CameraView::Side => {
                    views_seen[0] = true;
                    let mut expected = gameplay_camera_transform();
                    expected.translation += camera_tracking_offset(ball);
                    assert_eq!(transform, expected, "frame {frame}");
                    assert!(matches!(projection, Projection::Orthographic(_)));
                }
                CameraView::Plate => {
                    views_seen[1] = true;
                    let world = app.world();
                    let inputs = PlateViewInputs {
                        step: world.resource::<RuleClock>().step(),
                        meet_step: world.resource::<FigureCues>().contact.map(|c| c.meet_step),
                        hit: Some(&cue),
                        reduced_motion: false,
                        height: CameraHeight::default(),
                    };
                    let expected = inputs.pose(REFERENCE_ASPECT).transform();
                    assert!(
                        transform.translation.distance(expected.translation) < 1e-5,
                        "frame {frame}"
                    );
                    assert!(transform.forward().angle_between(*expected.forward()) < 1e-3);
                    assert!(matches!(projection, Projection::Perspective(_)));
                }
            }
        }
        assert_eq!(views_seen, [true, true]);
    }

    // --- Spec 009 T016: the saved height, live ---

    /// What a change of height must leave alone (FR-009).
    fn round_facts(app: &App) -> (crate::game::state::RoundState, u32, u32, u32, u64) {
        use crate::app::{Initialization, PresentationSnapshot, RuleClock};
        let world = app.world();
        let snapshot = world.resource::<PresentationSnapshot>();
        (
            world.resource::<Initialization>().state(),
            snapshot.swing_number,
            snapshot.score,
            snapshot.home_runs,
            world.resource::<RuleClock>().step(),
        )
    }

    fn drawn_camera(app: &mut App) -> (Transform, Projection) {
        let world = app.world_mut();
        let mut query = world.query_filtered::<(&Transform, &Projection), With<GameplayCamera>>();
        let (transform, projection) = query.single(world).unwrap();
        (*transform, projection.clone())
    }

    /// Steps through the heights on the frame now, leaving the one it started with: each shows on
    /// the next frame, as the pose that height gives for this step, with the ball in view.
    fn check_every_height_now(app: &mut App, moment: &str) {
        use crate::app::{ContactKind, FigureCues, HitFlightCue};
        use crate::presentation::animation::ball_scene_position;
        use crate::presentation::plate_view::test_view::ScreenView;

        let before = round_facts(app);
        let first = app.world().resource::<PlayerSettings>().camera_height;
        let mut height = first;
        loop {
            height = height.next();
            app.world_mut()
                .resource_mut::<PlayerSettings>()
                .camera_height = height;
            app.update();
            assert_eq!(round_facts(app), before, "{moment}: {height:?}");
            let (transform, projection) = drawn_camera(app);
            let world = app.world();
            let inputs = PlateViewInputs {
                step: before.4,
                meet_step: world
                    .resource::<FigureCues>()
                    .contact
                    .filter(|contact| contact.kind == ContactKind::Contact)
                    .map(|contact| contact.meet_step),
                hit: world.get_resource::<HitFlightCue>(),
                reduced_motion: false,
                height,
            };
            let pose = inputs.pose(REFERENCE_ASPECT);
            assert_eq!(transform, pose.transform(), "{moment}: {height:?}");
            let Projection::Perspective(perspective) = projection else {
                panic!("{moment}: the plate view's projection");
            };
            assert_eq!(perspective.fov, pose.vertical_fov_deg.to_radians());
            let ball = *world.resource::<BallPresentation>();
            if ball != BallPresentation::Waiting {
                let view = ScreenView::new(&pose, Vec2::new(1280.0, 720.0));
                let ball = ball_scene_position(ball);
                assert!(view.in_view(ball), "{moment}: {height:?} loses the ball");
            }
            if height == first {
                break;
            }
        }
    }

    #[test]
    fn a_change_of_height_shows_at_once_and_leaves_the_round_alone() {
        use crate::app::{
            AssetsReady, HitFlightCue, Initialization, PITCH_IDEAL_CONTACT_STEP, RuleClock,
            build_app,
        };
        use crate::game::{PauseRequested, StartRound, SwingRequested, state::RoundState};

        let mut app = build_app();
        app.add_plugins(super::GameplayCameraPlugin);
        // Shake off, so the camera's transform is exactly the pose.
        app.insert_resource(PlayerSettings {
            camera_shake: false,
            ..PlayerSettings::default()
        });
        app.world_mut().write_message(AssetsReady);
        app.update();
        check_every_height_now(&mut app, "the title");
        app.world_mut().write_message(StartRound);
        app.update();
        let state = |app: &App| app.world().resource::<Initialization>().state();
        let pause = |app: &mut App| {
            app.world_mut().write_message(PauseRequested);
            app.update();
        };
        while state(&app) != RoundState::PitchInFlight {
            app.world_mut().run_schedule(FixedUpdate);
            app.update();
            check_every_height_now(&mut app, "the windup");
        }
        for step in 0..PITCH_IDEAL_CONTACT_STEP {
            app.world_mut().run_schedule(FixedUpdate);
            app.update();
            check_every_height_now(&mut app, &format!("pitch step {step}"));
        }
        pause(&mut app);
        assert_eq!(state(&app), RoundState::Paused);
        check_every_height_now(&mut app, "paused in a pitch");
        pause(&mut app);
        assert_eq!(state(&app), RoundState::PitchInFlight);

        let fixed_step = app.world().resource::<RuleClock>().step();
        app.world_mut().write_message(SwingRequested {
            fixed_step,
            load_started_step: None,
        });
        app.update();
        let mut steps = 0;
        while state(&app) == RoundState::Result {
            check_every_height_now(&mut app, &format!("hit step {steps}"));
            if steps == 60 {
                assert!(app.world().get_resource::<HitFlightCue>().is_some());
                pause(&mut app);
                check_every_height_now(&mut app, "paused in a hit");
                pause(&mut app);
            }
            app.world_mut().run_schedule(FixedUpdate);
            app.update();
            steps += 1;
        }
        assert!(
            steps > 100,
            "the whole hit, back to the pitch shot: {steps}"
        );
    }

    #[test]
    fn the_side_view_is_the_same_at_every_height() {
        let shake = Vec3::new(0.2, -0.1, 0.0);
        let side = |height| {
            let inputs = PlateViewInputs {
                height,
                ..PlateViewInputs::default()
            };
            let ball = BallPresentation::Waiting;
            gameplay_view(CameraView::Side, ball, inputs, REFERENCE_ASPECT, shake)
        };
        for height in CameraHeight::ALL {
            assert_eq!(side(height), side(CameraHeight::High), "{height:?}");
            assert_eq!(side(height).transform.translation, CAMERA_POSITION + shake);
        }
    }

    fn viewport_projection(viewport: Vec2) -> Mat4 {
        zoomed_projection(viewport, BallPresentation::Waiting)
    }

    /// The side view's projection with `ball` in play.
    fn zoomed_projection(viewport: Vec2, ball: BallPresentation) -> Mat4 {
        let mut projection = gameplay_camera_projection();
        projection.scale = side_view_zoom(ball);
        projection.viewport_origin = camera_viewport_origin(viewport);
        projection.update(viewport.x, viewport.y);
        projection.get_clip_from_view()
    }

    // --- Spec 008 T029: a pitch let go moves nothing ---

    #[test]
    fn the_camera_neither_shakes_nor_follows_after_a_pitch_let_go() {
        use crate::app::{
            AssetsReady, Initialization, PITCH_IDEAL_CONTACT_STEP, READY_DWELL_STEPS, RuleClock,
            build_app,
        };
        use crate::game::{StartRound, SwingRequested, state::RoundState};
        for camera_view in [CameraView::Plate, CameraView::Side] {
            let mut app = build_app();
            app.add_plugins(super::GameplayCameraPlugin);
            app.world_mut().resource_mut::<PlayerSettings>().camera_view = camera_view;
            app.world_mut().write_message(AssetsReady);
            app.update();
            app.world_mut().write_message(StartRound);
            app.update();
            let state = |app: &App| app.world().resource::<Initialization>().state();
            let step = |app: &mut App| {
                app.world_mut().run_schedule(FixedUpdate);
                app.update();
            };
            let pose = |app: &mut App| {
                let mut query = app
                    .world_mut()
                    .query_filtered::<&Transform, With<GameplayCamera>>();
                *query.single(app.world()).unwrap()
            };
            let still = pose(&mut app);
            for _ in 0..READY_DWELL_STEPS + PITCH_IDEAL_CONTACT_STEP {
                step(&mut app);
            }
            let fixed_step = app.world().resource::<RuleClock>().step();
            app.world_mut().write_message(SwingRequested {
                fixed_step,
                load_started_step: None,
            });
            app.update();
            assert!(app.world().resource::<CameraShake>().remaining > 0.0);
            while state(&app) != RoundState::PitchInFlight {
                step(&mut app);
            }

            app.world_mut().resource_mut::<CameraShake>().remaining = 0.0;
            let mut results = 0;
            while state(&app) != RoundState::PitchInFlight || results == 0 {
                step(&mut app);
                results += u32::from(state(&app) == RoundState::Result);
                let shake = app.world().resource::<CameraShake>().remaining;
                assert_eq!(shake, 0.0, "{camera_view:?}: no shake");
                let moved = pose(&mut app).translation.distance(still.translation);
                assert!(moved < 1e-3, "{camera_view:?}: moved {moved}");
            }
        }
    }

    // --- Spec 011 T008: the views for a left-handed batter (contracts/mirror-figures.md) ---

    use crate::game::pitching::mirror_point;
    use crate::presentation::figures::{FigurePose, Joint, batter_stance};

    #[test]
    fn the_side_view_faces_the_batters_front_for_both_hands() {
        let side = |hand| {
            let ball = BallPresentation::Waiting;
            let inputs = PlateViewInputs::default();
            gameplay_view_for(
                CameraView::Side,
                ball,
                inputs,
                REFERENCE_ASPECT,
                Vec3::ZERO,
                hand,
            )
            .transform
        };
        assert_eq!(side(Hand::Right), gameplay_camera_transform(), "today's");
        let (right, left) = (side(Hand::Right), side(Hand::Left));
        assert_eq!(
            left.translation,
            mirror_point(right.translation),
            "the mirror of its spot"
        );
        assert!(left.forward().distance(mirror_point(*right.forward())) < 1e-5);
        assert!(left.up().y > 0.5, "upright");
        let mut facing = Vec::new();
        for (hand, camera) in [(Hand::Right, right), (Hand::Left, left)] {
            let batter = FigurePose {
                anchor: FigureKind::Batter.anchor(),
                pose: batter_stance(),
                hand,
            };
            let spine = batter.joints()[Joint::Spine.index()];
            let chest = spine.rotation * Vec3::Z;
            let toward_camera = (camera.translation - spine.translation).normalize();
            let seen = chest.dot(toward_camera);
            assert!(
                seen > 0.3,
                "{hand:?}: the chest is turned {seen} toward the camera"
            );
            facing.push(seen);
        }
        assert!((facing[0] - facing[1]).abs() < 1e-4, "{facing:?}");
    }

    #[test]
    fn the_side_view_follows_a_hit_as_the_mirror_for_a_left_handed_batter() {
        let hit = SwingResult::resolve(6, 72, 72, 57..=87, 0);
        let path = simulate_flight(&hit.launch()).unwrap().path;
        for &point in &path {
            let offset_feet = point - CONTACT_ORIGIN_FEET;
            let ball = |offset_feet| BallPresentation::Flight {
                offset_feet,
                spin: Quat::IDENTITY,
            };
            let view = |ball, hand| {
                let inputs = PlateViewInputs::default();
                let shake = Vec3::new(0.1, -0.05, 0.0);
                gameplay_view_for(
                    CameraView::Side,
                    ball,
                    inputs,
                    REFERENCE_ASPECT,
                    shake,
                    hand,
                )
                .transform
            };
            let right = view(ball(offset_feet), Hand::Right);
            let left = view(ball(mirror_point(offset_feet)), Hand::Left);
            assert!(
                left.translation.distance(mirror_point(right.translation)) < 1e-3,
                "{offset_feet}: {} vs {}",
                left.translation,
                right.translation
            );
        }
    }

    #[test]
    fn the_plate_follow_and_still_views_are_the_same_for_both_hands() {
        for height in CameraHeight::ALL {
            for reduced_motion in [false, true] {
                for step in [0, 150, 222, 400] {
                    let inputs = PlateViewInputs {
                        step,
                        meet_step: Some(222),
                        reduced_motion,
                        height,
                        ..PlateViewInputs::default()
                    };
                    let view = |hand| {
                        let ball = BallPresentation::Waiting;
                        let shake = Vec3::new(0.2, 0.1, 0.0);
                        gameplay_view_for(
                            CameraView::Plate,
                            ball,
                            inputs,
                            REFERENCE_ASPECT,
                            shake,
                            hand,
                        )
                    };
                    assert_eq!(view(Hand::Left), view(Hand::Right), "{height:?} {step}");
                }
            }
        }
    }

    #[test]
    fn the_drawn_side_view_takes_the_rounds_batter() {
        use crate::app::{AssetsReady, build_app};
        use crate::game::{PauseRequested, ReturnToTitle, StartRound};
        let mut app = build_app();
        app.add_plugins(super::GameplayCameraPlugin);
        app.insert_resource(PlayerSettings {
            camera_view: CameraView::Side,
            camera_shake: false,
            batter_hand: Hand::Left,
            ..PlayerSettings::default()
        });
        app.world_mut().write_message(AssetsReady);
        app.update();
        let x = |app: &mut App| drawn_camera(app).0.translation.x;
        assert_eq!(
            x(&mut app),
            -CAMERA_POSITION.x,
            "the title shows the batter to come"
        );
        app.world_mut().write_message(StartRound);
        app.update();
        assert_eq!(
            x(&mut app),
            -CAMERA_POSITION.x,
            "a left-handed batter's round"
        );
        app.world_mut().write_message(PauseRequested);
        app.update();
        app.world_mut().resource_mut::<PlayerSettings>().batter_hand = Hand::Right;
        app.update();
        assert_eq!(
            x(&mut app),
            -CAMERA_POSITION.x,
            "the round keeps its batter"
        );
        app.world_mut().write_message(ReturnToTitle);
        app.update();
        assert_eq!(x(&mut app), CAMERA_POSITION.x, "the next round's batter");
    }
}
