//! What is drawn of a pitch besides the ball (spec 008 contracts/pitch-view.md): the box marking
//! the strike zone before the windup, the laces that turn with the ball, and the review of a pitch
//! that was not hit: the box, a ring where the ball crossed, and the line of its path. Until the
//! pitch resolves only the laces follow it, so nothing names it early (FR-013), and everything
//! reads the rule clock, so it holds still while the game is paused.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::app::{
    BallPresentation, FigureCues, GameRulesSet, Initialization, PITCH_CONTACT_POSITION,
    PitchReview, PresentationSnapshot, RuleClock,
};
use crate::game::pitch::Pitch;
use crate::game::pitching::{Hand, ZONE_HALF_HEIGHT, ZONE_HALF_WIDTH};
use crate::game::state::RoundState;
use crate::platform::persistence::{
    CameraHeight, CameraView, PlayerSettings, SystemMotionPreference,
};
use crate::presentation::animation::{BALL_RADIUS, BallVisual};
use crate::presentation::camera::side_view_transform;
use crate::presentation::figures::{WINDUP_START_STEP, strip_mesh};
use crate::presentation::plate_view::{PLATE_VIEW_BALL_RADIUS, pitch_eye};

/// Rule steps the box takes to fade once the windup starts (research R13).
pub const ZONE_BOX_FADE_STEPS: u64 = 60;
/// The box's opacity while it is fully shown.
pub const ZONE_BOX_ALPHA: f32 = 0.85;
/// Width of the box's strips, in scene units: about 3 px in a window 540 px high.
pub const ZONE_BOX_STRIP_WIDTH: f32 = 0.02;

/// The box marking the strike zone at the plate; its strips are its children.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
pub struct ZoneBox;

/// One side of the box.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
struct ZoneBoxStrip;

/// How far the laces stand off the ball's middle, as a share of its radius: just proud of it, so
/// no part sinks in between the points of their curve.
pub const LACE_LIFT: f32 = 1.02;
/// Width of the laces as a share of the ball's radius, wide enough to read at the release.
pub const LACE_WIDTH: f32 = 0.24;
/// How far the laces' curve swings between the ball's two halves; 0 would be a flat ring.
const LACE_SWING: f32 = 0.22;
const LACE_POINTS: usize = 96;
const LACE_COLOR: Color = Color::srgb(0.62, 0.03, 0.03);

/// The ring and the path line: warmer than the white box, and different shapes from it.
const REVIEW_COLOR: Color = Color::srgb(1.0, 0.82, 0.15);
/// Thickness of the ring, in scene units.
pub const REVIEW_RING_WIDTH: f32 = 0.02;
/// Width of the path line in the plate view as a share of its distance from the eye, so it looks
/// about as thick all along: some 3 px in a window 540 px high.
pub const PATH_LINE_WIDTH: f32 = 0.0035;
/// The same in the side view, in scene units.
pub const SIDE_PATH_LINE_WIDTH: f32 = 0.06;
const PATH_LINE_POINTS: u64 = 48;

/// The ball's red laces, a child of the ball that turns with the pitch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
pub struct BallLaces;

/// The ring where the reviewed pitch crossed the plate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
pub struct ReviewRing;

/// The line of the reviewed pitch's path, and the pitch, view and camera height it was built for.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Component)]
pub struct ReviewPath {
    built_for: Option<(u64, CameraView, CameraHeight)>,
}

pub struct PitchViewPlugin;

impl Plugin for PitchViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerSettings>();
        app.init_resource::<SystemMotionPreference>();
        app.add_systems(Startup, (spawn_zone_box, spawn_review));
        app.add_systems(
            Update,
            (
                (update_zone_box, update_review).after(GameRulesSet),
                (add_laces, turn_laces).chain().after(GameRulesSet),
            ),
        );
    }
}

/// The pitch to review: the last one, if it was not hit, once its ball has crossed the plate and
/// until the next pre-pitch pause. The results screen covers it.
fn reviewed_pitch<'a>(
    snapshot: &'a PresentationSnapshot,
    cues: &FigureCues,
    state: RoundState,
) -> Option<&'a PitchReview> {
    snapshot
        .last_pitch
        .as_ref()
        .filter(|_| cues.passed.is_some() && state != RoundState::Complete)
}

/// A point of a baseball's seam on a ball of radius 1, `around` from 0 to 1. Turned about X, the
/// four-seam fastball's spin, the seam passes four times a turn.
fn seam_point(around: f32) -> Vec3 {
    let t = around * TAU;
    let (a, b) = (1.0 - LACE_SWING, LACE_SWING);
    Vec3::new(
        2.0 * (a * b).sqrt() * (2.0 * t).sin(),
        a * t.cos() + b * (3.0 * t).cos(),
        a * t.sin() - b * (3.0 * t).sin(),
    )
}

/// The laces' ribbon lying on the ball: pairs of points on its two edges.
fn lace_edges() -> Vec<[Vec3; 2]> {
    (0..=LACE_POINTS)
        .map(|index| {
            let around = index as f32 / LACE_POINTS as f32;
            let middle = seam_point(around);
            let along = seam_point(around + 1e-3) - seam_point(around - 1e-3);
            let across = middle.cross(along).normalize() * LACE_WIDTH * 0.5;
            [middle - across, middle + across]
                .map(|edge| edge.normalize() * LACE_LIFT * BALL_RADIUS)
        })
        .collect()
}

/// Gives the ball its laces as soon as it is spawned.
fn add_laces(
    mut commands: Commands,
    balls: Query<Entity, Added<BallVisual>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for ball in &balls {
        commands.spawn((
            BallLaces,
            Mesh3d(meshes.add(strip_mesh(&lace_edges()))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: LACE_COLOR,
                unlit: true,
                cull_mode: None,
                ..default()
            })),
            Transform::default(),
            ChildOf(ball),
        ));
    }
}

/// Turns the laces as the ball is shown turning, pitched or hit.
fn turn_laces(ball: Res<BallPresentation>, mut laces: Query<&mut Transform, With<BallLaces>>) {
    let turned = match *ball {
        BallPresentation::Waiting => Quat::IDENTITY,
        BallPresentation::Pitch { spin, .. } | BallPresentation::Flight { spin, .. } => spin,
    };
    for mut transform in &mut laces {
        transform.set_if_neq(Transform::from_rotation(turned));
    }
}

/// The direction from `point` to the eye in `view`, the plate view's at `height` or the side view's
/// for `batter`, and how wide the path line is there.
fn line_of_sight(view: CameraView, height: CameraHeight, batter: Hand, point: Vec3) -> (Vec3, f32) {
    match view {
        CameraView::Plate => {
            let to_eye = pitch_eye(height) - point;
            (to_eye.normalize(), to_eye.length() * PATH_LINE_WIDTH)
        }
        // The side view has no perspective.
        CameraView::Side => (*side_view_transform(batter).back(), SIDE_PATH_LINE_WIDTH),
    }
}

/// The line of `pitch` from its release to the plate, facing the eye in `view` (the plate view's at
/// `height`): pairs of points on its two edges.
fn path_edges(pitch: &Pitch, view: CameraView, height: CameraHeight) -> Vec<[Vec3; 2]> {
    let last = pitch.plate_step();
    let mut points: Vec<Vec3> = (0..PATH_LINE_POINTS)
        .map(|index| pitch.position_at(index * last / PATH_LINE_POINTS))
        .collect();
    points.push(pitch.crossing());
    let mut side = Vec3::X;
    (0..points.len())
        .map(|index| {
            let along = points[(index + 1).min(points.len() - 1)] - points[index.saturating_sub(1)];
            let batter = pitch.match_up().batter;
            let (to_eye, width) = line_of_sight(view, height, batter, points[index]);
            // Square to both the path and the line of sight, and kept from flipping over where the
            // ball comes nearly straight at the eye.
            let across = along.cross(to_eye).normalize_or(side);
            side = if across.dot(side) < 0.0 {
                -across
            } else {
                across
            };
            let half = side * width * 0.5;
            [points[index] - half, points[index] + half]
        })
        .collect()
}

fn spawn_review(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let material = materials.add(StandardMaterial {
        base_color: REVIEW_COLOR,
        unlit: true,
        cull_mode: None,
        // Over the box where the two touch.
        depth_bias: 10.0,
        ..default()
    });
    commands.spawn((
        ReviewRing,
        Mesh3d(meshes.add(Annulus::new(
            PLATE_VIEW_BALL_RADIUS - REVIEW_RING_WIDTH,
            PLATE_VIEW_BALL_RADIUS,
        ))),
        MeshMaterial3d(material.clone()),
        Transform::from_translation(PITCH_CONTACT_POSITION),
        Visibility::Hidden,
    ));
    commands.spawn((
        ReviewPath::default(),
        MeshMaterial3d(material),
        Transform::default(),
        Visibility::Hidden,
    ));
}

type RingQuery<'w, 's> = Query<
    'w,
    's,
    (&'static mut Transform, &'static mut Visibility),
    (With<ReviewRing>, Without<ReviewPath>),
>;

/// Shows the ring and the path line for the reviewed pitch. The line is built once for each pitch,
/// view and camera height; the side view shows the line only.
#[allow(clippy::too_many_arguments)]
fn update_review(
    mut commands: Commands,
    snapshot: Res<PresentationSnapshot>,
    cues: Res<FigureCues>,
    initialization: Res<Initialization>,
    settings: Res<PlayerSettings>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut rings: RingQuery,
    mut paths: Query<(Entity, &mut ReviewPath, &mut Visibility)>,
) {
    let review = reviewed_pitch(&snapshot, &cues, initialization.state());
    let view = settings.camera_view;
    let shown = |shown: bool| {
        if shown {
            Visibility::Visible
        } else {
            Visibility::Hidden
        }
    };
    for (mut transform, mut visibility) in &mut rings {
        visibility.set_if_neq(shown(review.is_some() && view == CameraView::Plate));
        if let Some(review) = review {
            transform.set_if_neq(Transform::from_translation(review.path.crossing()));
        }
    }
    for (entity, mut path, mut visibility) in &mut paths {
        visibility.set_if_neq(shown(review.is_some()));
        let Some(review) = review else {
            continue;
        };
        let wanted = Some((review.path.id(), view, settings.camera_height));
        if path.built_for != wanted {
            path.built_for = wanted;
            // The old mesh goes with its last handle.
            commands
                .entity(entity)
                .insert(Mesh3d(meshes.add(strip_mesh(&path_edges(
                    &review.path,
                    view,
                    settings.camera_height,
                )))));
        }
    }
}

/// The box's opacity `pause_step` rule steps into the pre-pitch pause, counting on through the
/// pitch and its result; `None` outside a round. Shown for the set, fading over the windup's first
/// steps, or gone as the windup starts with reduced motion.
pub fn zone_box_alpha(pause_step: Option<u64>, reduced_motion: bool) -> f32 {
    let Some(step) = pause_step else {
        return 0.0;
    };
    if reduced_motion {
        return if step < WINDUP_START_STEP {
            ZONE_BOX_ALPHA
        } else {
            0.0
        };
    }
    let faded = step
        .saturating_sub(WINDUP_START_STEP)
        .min(ZONE_BOX_FADE_STEPS);
    ZONE_BOX_ALPHA * (1.0 - faded as f32 / ZONE_BOX_FADE_STEPS as f32)
}

/// Center and size of the box's four strips around the zone's middle. Their outside edges are the
/// zone's, and the sides fit between the top and the bottom.
fn zone_box_strips() -> [(Vec2, Vec2); 4] {
    let half = Vec2::new(ZONE_HALF_WIDTH, ZONE_HALF_HEIGHT);
    let inset = half - Vec2::splat(ZONE_BOX_STRIP_WIDTH * 0.5);
    let level = Vec2::new(half.x * 2.0, ZONE_BOX_STRIP_WIDTH);
    let upright = Vec2::new(ZONE_BOX_STRIP_WIDTH, (half.y - ZONE_BOX_STRIP_WIDTH) * 2.0);
    [
        (Vec2::new(0.0, inset.y), level),
        (Vec2::new(0.0, -inset.y), level),
        (Vec2::new(inset.x, 0.0), upright),
        (Vec2::new(-inset.x, 0.0), upright),
    ]
}

fn spawn_zone_box(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let material = materials.add(StandardMaterial {
        base_color: Color::WHITE.with_alpha(ZONE_BOX_ALPHA),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        // The plate view looks at the back of these flat shapes.
        cull_mode: None,
        ..default()
    });
    commands
        .spawn((
            ZoneBox,
            Transform::from_translation(PITCH_CONTACT_POSITION),
            Visibility::Hidden,
        ))
        .with_children(|zone| {
            for (center, size) in zone_box_strips() {
                zone.spawn((
                    ZoneBoxStrip,
                    Mesh3d(meshes.add(Rectangle::from_size(size))),
                    MeshMaterial3d(material.clone()),
                    Transform::from_translation(center.extend(0.0)),
                ));
            }
        });
}

/// Shows the box in the plate view at the opacity the pre-pitch pause gives it, and in full while
/// a pitch is reviewed.
#[allow(clippy::too_many_arguments)]
fn update_zone_box(
    clock: Res<RuleClock>,
    cues: Res<FigureCues>,
    snapshot: Res<PresentationSnapshot>,
    initialization: Res<Initialization>,
    settings: Res<PlayerSettings>,
    system_motion: Res<SystemMotionPreference>,
    mut boxes: Query<&mut Visibility, With<ZoneBox>>,
    strips: Query<&MeshMaterial3d<StandardMaterial>, With<ZoneBoxStrip>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Ok(mut visibility) = boxes.single_mut() else {
        return;
    };
    let pause_step = cues
        .pause_started_step
        .map(|started| clock.step().saturating_sub(started));
    let reduced_motion = settings.effective_reduced_motion(system_motion.prefers_reduced_motion);
    let alpha = if reviewed_pitch(&snapshot, &cues, initialization.state()).is_some() {
        ZONE_BOX_ALPHA
    } else {
        zone_box_alpha(pause_step, reduced_motion)
    };
    if settings.camera_view != CameraView::Plate || alpha <= 0.0 {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    }
    // The strips share one material.
    if let Some(handle) = strips.iter().next()
        && let Some(current) = materials.get(&handle.0)
        && current.base_color.alpha() != alpha
        && let Some(mut current) = materials.get_mut(&handle.0)
    {
        current.base_color.set_alpha(alpha);
    }
    visibility.set_if_neq(Visibility::Visible);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{AssetsReady, Initialization, build_app};
    use crate::game::state::RoundState;
    use crate::game::{PauseRequested, StartRound};
    use crate::presentation::figures::RELEASE_STEP;

    #[test]
    fn the_box_shows_for_the_set_and_is_gone_before_the_release() {
        for step in 0..=WINDUP_START_STEP {
            assert_eq!(zone_box_alpha(Some(step), false), ZONE_BOX_ALPHA, "{step}");
        }
        let gone = WINDUP_START_STEP + ZONE_BOX_FADE_STEPS;
        assert_eq!(gone, 90);
        for step in WINDUP_START_STEP..gone {
            let drop = zone_box_alpha(Some(step), false) - zone_box_alpha(Some(step + 1), false);
            assert!(drop > 0.0 && drop < 0.05, "an even fade at {step}: {drop}");
        }
        for step in gone..RELEASE_STEP + 400 {
            assert_eq!(zone_box_alpha(Some(step), false), 0.0, "{step}");
        }
        assert_eq!(zone_box_alpha(None, false), 0.0, "no box outside a round");
    }

    #[test]
    fn with_reduced_motion_the_box_goes_at_once_when_the_windup_starts() {
        for step in 0..WINDUP_START_STEP {
            assert_eq!(zone_box_alpha(Some(step), true), ZONE_BOX_ALPHA, "{step}");
        }
        for step in WINDUP_START_STEP..RELEASE_STEP {
            assert_eq!(zone_box_alpha(Some(step), true), 0.0, "{step}");
        }
        assert_eq!(zone_box_alpha(None, true), 0.0);
    }

    #[test]
    fn the_strips_outline_the_strike_zone_without_overlapping() {
        let strips = zone_box_strips();
        let bounds = strips
            .iter()
            .map(|(center, size)| Rect::from_center_size(*center, *size))
            .reduce(|all, strip| all.union(strip))
            .unwrap();
        let zone = Vec2::new(ZONE_HALF_WIDTH, ZONE_HALF_HEIGHT);
        assert!((bounds.max - zone).abs().max_element() < 1e-6);
        assert!((bounds.min + zone).abs().max_element() < 1e-6);
        // A strip drawn over another would show a brighter corner.
        for (index, (center, size)) in strips.iter().enumerate() {
            assert!(size.min_element() == ZONE_BOX_STRIP_WIDTH);
            let strip = Rect::from_center_size(*center, *size);
            for (other_center, other_size) in &strips[index + 1..] {
                let shared = strip.intersect(Rect::from_center_size(*other_center, *other_size));
                assert!(shared.width() * shared.height() < 1e-9);
            }
        }
    }

    /// The headless app with the box added, in a round in the plate view.
    fn app_with_box(settings: PlayerSettings) -> App {
        let mut app = build_app();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .insert_resource(settings)
            .add_plugins(PitchViewPlugin);
        app.world_mut().write_message(AssetsReady);
        app.update();
        assert_eq!(drawn_alpha(&mut app), None, "no box on the title");
        app.world_mut().write_message(StartRound);
        app.update();
        app
    }

    /// The drawn box's opacity; `None` while it is hidden.
    fn drawn_alpha(app: &mut App) -> Option<f32> {
        let world = app.world_mut();
        let (visibility, transform) = world
            .query_filtered::<(&Visibility, &Transform), With<ZoneBox>>()
            .single(world)
            .expect("the box is spawned");
        assert_eq!(transform.translation, PITCH_CONTACT_POSITION);
        if *visibility == Visibility::Hidden {
            return None;
        }
        let handles: Vec<_> = world
            .query_filtered::<&MeshMaterial3d<StandardMaterial>, With<ZoneBoxStrip>>()
            .iter(world)
            .map(|material| material.0.clone())
            .collect();
        assert_eq!(handles.len(), 4);
        let materials = world.resource::<Assets<StandardMaterial>>();
        let alphas: Vec<f32> = handles
            .iter()
            .map(|handle| materials.get(handle).unwrap().base_color.alpha())
            .collect();
        assert!(alphas.iter().all(|alpha| *alpha == alphas[0]));
        Some(alphas[0])
    }

    fn run_steps(app: &mut App, steps: u64) {
        for _ in 0..steps {
            app.world_mut().run_schedule(FixedUpdate);
        }
        app.update();
    }

    fn pause_steps(app: &App) -> u64 {
        let world = app.world();
        world.resource::<RuleClock>().step()
            - world
                .resource::<FigureCues>()
                .pause_started_step
                .expect("in a round")
    }

    #[test]
    fn the_drawn_box_follows_the_pause_and_freezes_while_paused() {
        let mut app = app_with_box(PlayerSettings::default());
        assert_eq!(drawn_alpha(&mut app), Some(ZONE_BOX_ALPHA));
        while pause_steps(&app) < 60 {
            run_steps(&mut app, 1);
        }
        let fading = zone_box_alpha(Some(pause_steps(&app)), false);
        assert!(fading > 0.0 && fading < ZONE_BOX_ALPHA);
        assert_eq!(drawn_alpha(&mut app), Some(fading));

        app.world_mut().write_message(PauseRequested);
        app.update();
        assert_eq!(
            app.world().resource::<Initialization>().state(),
            RoundState::Paused
        );
        run_steps(&mut app, 200);
        assert_eq!(drawn_alpha(&mut app), Some(fading), "frozen while paused");
        app.world_mut().write_message(PauseRequested);
        app.update();

        while pause_steps(&app) < 90 {
            run_steps(&mut app, 1);
        }
        assert_eq!(drawn_alpha(&mut app), None);
        // Nothing on the pitch, and back for the next one, let go here.
        while app.world().resource::<Initialization>().state() != RoundState::PitchInFlight {
            run_steps(&mut app, 1);
        }
        while app.world().resource::<Initialization>().state() == RoundState::PitchInFlight {
            assert_eq!(drawn_alpha(&mut app), None);
            run_steps(&mut app, 1);
        }
        while app.world().resource::<Initialization>().state() != RoundState::Ready {
            run_steps(&mut app, 1);
        }
        assert_eq!(drawn_alpha(&mut app), Some(ZONE_BOX_ALPHA));
    }

    #[test]
    fn the_box_is_drawn_in_the_plate_view_only() {
        let mut app = app_with_box(PlayerSettings::default());
        for (view, shown) in [(CameraView::Side, false), (CameraView::Plate, true)] {
            app.world_mut().resource_mut::<PlayerSettings>().camera_view = view;
            app.update();
            assert_eq!(drawn_alpha(&mut app).is_some(), shown, "{view:?}");
        }
    }

    #[test]
    fn the_drawn_box_skips_the_fade_with_reduced_motion() {
        let mut app = app_with_box(PlayerSettings {
            reduced_motion: Some(true),
            ..PlayerSettings::default()
        });
        assert_eq!(drawn_alpha(&mut app), Some(ZONE_BOX_ALPHA));
        while pause_steps(&app) < WINDUP_START_STEP {
            run_steps(&mut app, 1);
        }
        assert_eq!(drawn_alpha(&mut app), None);
    }

    // --- Spec 008 T047: the laces ---

    use crate::game::pitching::{Difficulty, Location, PitchPlan, PitchType};

    #[test]
    fn the_laces_sit_just_proud_of_the_ball_in_both_views() {
        use crate::presentation::animation::ball_scale;
        let edges = lace_edges();
        for view in [CameraView::Side, CameraView::Plate] {
            let (scale, ball) = (ball_scale(view), BALL_RADIUS * ball_scale(view));
            let triangles = edges.windows(2).flat_map(|pair| {
                [
                    [pair[0][0], pair[0][1], pair[1][0]],
                    [pair[0][1], pair[1][1], pair[1][0]],
                ]
            });
            for triangle in triangles {
                let corners = triangle.map(|corner| corner * scale);
                let middle = corners.iter().sum::<Vec3>() / 3.0;
                for point in corners.into_iter().chain([
                    middle,
                    (corners[0] + corners[1]) * 0.5,
                    (corners[1] + corners[2]) * 0.5,
                    (corners[2] + corners[0]) * 0.5,
                ]) {
                    let lift = point.length() / ball;
                    assert!(lift > 1.002 && lift < 1.03, "{view:?}: {lift}");
                }
            }
        }
        // It closes on itself.
        assert!(edges[0][0].distance(edges[LACE_POINTS][0]) < 1e-4);
    }

    #[test]
    fn a_four_seam_shows_four_seams_a_turn_and_a_sideways_turn_two() {
        let crossings = |height: fn(Vec3) -> f32| {
            let samples: Vec<f32> = (0..4_000)
                .map(|index| height(seam_point((index as f32 + 0.37) / 4_000.0)))
                .collect();
            (0..samples.len())
                .filter(|index| {
                    samples[*index].signum() != samples[(index + 1) % samples.len()].signum()
                })
                .count()
        };
        assert_eq!(crossings(|point| point.x), 4);
        assert_eq!(crossings(|point| point.y), 2);
    }

    #[test]
    fn the_drawn_laces_turn_with_each_pitch_and_freeze_while_paused() {
        let mut app = app_with_box(PlayerSettings::default());
        app.world_mut().spawn(BallVisual);
        app.update();
        let turn = |app: &mut App| {
            let world = app.world_mut();
            world
                .query_filtered::<&Transform, With<BallLaces>>()
                .single(world)
                .expect("the ball's laces")
                .rotation
        };
        assert_eq!(turn(&mut app), Quat::IDENTITY, "held still in the glove");
        run_to(&mut app, RoundState::PitchInFlight);
        let mut previous = turn(&mut app);
        for _ in 0..10 {
            run_steps(&mut app, 1);
            let now = turn(&mut app);
            let BallPresentation::Pitch { spin, .. } = *app.world().resource::<BallPresentation>()
            else {
                panic!("in flight");
            };
            assert_eq!(now, spin);
            assert!(now.angle_between(previous) > 0.1, "it turns every step");
            previous = now;
        }
        app.world_mut().write_message(PauseRequested);
        app.update();
        run_steps(&mut app, 50);
        assert_eq!(turn(&mut app), previous, "frozen while paused");
    }

    #[test]
    fn the_drawn_laces_keep_turning_on_a_hit_ball_and_freeze_while_paused() {
        use crate::app::PITCH_IDEAL_CONTACT_STEP;
        let mut app = app_with_box(PlayerSettings::default());
        app.world_mut().spawn(BallVisual);
        app.update();
        run_to(&mut app, RoundState::PitchInFlight);
        run_steps(&mut app, PITCH_IDEAL_CONTACT_STEP);
        swing(&mut app);
        let turn = |app: &mut App| {
            let world = app.world_mut();
            world
                .query_filtered::<&Transform, With<BallLaces>>()
                .single(world)
                .expect("the ball's laces")
                .rotation
        };
        while !matches!(
            *app.world().resource::<BallPresentation>(),
            BallPresentation::Flight { .. }
        ) {
            run_steps(&mut app, 1);
        }
        let mut previous = turn(&mut app);
        for _ in 0..10 {
            run_steps(&mut app, 1);
            let now = turn(&mut app);
            assert!(now.angle_between(previous) > 0.03, "it turns every step");
            previous = now;
        }
        app.world_mut().write_message(PauseRequested);
        app.update();
        run_steps(&mut app, 50);
        assert_eq!(turn(&mut app), previous, "frozen while paused");
    }

    // --- Spec 008 T048: the review (contracts/pitch-view.md `Timeline`) ---

    use crate::game::SwingRequested;

    fn state(app: &App) -> RoundState {
        app.world().resource::<Initialization>().state()
    }

    fn run_to(app: &mut App, wanted: RoundState) {
        let mut steps = 0;
        while state(app) != wanted {
            run_steps(app, 1);
            steps += 1;
            assert!(steps < 5_000, "never {wanted:?}");
        }
    }

    fn swing(app: &mut App) {
        let fixed_step = app.world().resource::<RuleClock>().step();
        app.world_mut().write_message(SwingRequested {
            fixed_step,
            load_started_step: None,
        });
    }

    /// Whether the box, the ring and the path line are drawn.
    fn review_shown(app: &mut App) -> (bool, bool, bool) {
        let zone = drawn_alpha(app).is_some();
        let world = app.world_mut();
        let ring = *world
            .query_filtered::<&Visibility, With<ReviewRing>>()
            .single(world)
            .expect("a ring");
        let path = *world
            .query_filtered::<&Visibility, With<ReviewPath>>()
            .single(world)
            .expect("a path line");
        (zone, ring != Visibility::Hidden, path != Visibility::Hidden)
    }

    const NONE: (bool, bool, bool) = (false, false, false);
    const ALL: (bool, bool, bool) = (true, true, true);

    #[test]
    fn a_pitch_let_go_is_reviewed_until_the_next_pause() {
        let mut app = app_with_box(PlayerSettings::default());
        run_to(&mut app, RoundState::PitchInFlight);
        while state(&app) == RoundState::PitchInFlight {
            assert_eq!(review_shown(&mut app), NONE, "nothing before it resolves");
            run_steps(&mut app, 1);
        }
        let review = app.world().resource::<PresentationSnapshot>().last_pitch;
        let review = review.expect("a review");
        while state(&app) == RoundState::Result {
            assert_eq!(review_shown(&mut app), ALL);
            assert_eq!(drawn_alpha(&mut app), Some(ZONE_BOX_ALPHA));
            let world = app.world_mut();
            let ring = world
                .query_filtered::<&Transform, With<ReviewRing>>()
                .single(world)
                .unwrap();
            assert_eq!(ring.translation, review.path.crossing());
            run_steps(&mut app, 1);
        }
        assert_eq!(state(&app), RoundState::Ready);
        assert_eq!(review_shown(&mut app), (true, false, false), "the box only");
    }

    #[test]
    fn an_early_miss_waits_for_the_ball_and_a_paused_review_stays() {
        let mut app = app_with_box(PlayerSettings::default());
        run_to(&mut app, RoundState::PitchInFlight);
        run_steps(&mut app, 10);
        swing(&mut app);
        app.update();
        run_to(&mut app, RoundState::Result);
        let mut waited = 0;
        while app.world().resource::<FigureCues>().passed.is_none() {
            assert_eq!(review_shown(&mut app), NONE, "the ball is on its way");
            run_steps(&mut app, 1);
            waited += 1;
        }
        assert!(waited > 30, "an early miss: {waited}");
        assert_eq!(review_shown(&mut app), ALL);
        app.world_mut().write_message(PauseRequested);
        app.update();
        run_steps(&mut app, 300);
        assert_eq!(state(&app), RoundState::Paused);
        assert_eq!(review_shown(&mut app), ALL, "held while paused");
        // The side view shows the line alone.
        app.world_mut().resource_mut::<PlayerSettings>().camera_view = CameraView::Side;
        app.update();
        assert_eq!(review_shown(&mut app), (false, false, true));
    }

    #[test]
    fn a_hit_is_not_reviewed() {
        let mut app = app_with_box(PlayerSettings::default());
        run_to(&mut app, RoundState::PitchInFlight);
        run_steps(&mut app, crate::app::PITCH_IDEAL_CONTACT_STEP - 1);
        swing(&mut app);
        app.update();
        run_to(&mut app, RoundState::Result);
        let review = app.world().resource::<PresentationSnapshot>().last_pitch;
        let swing = review.and_then(|review| review.swing).expect("a swing");
        assert_ne!(swing.outcome, crate::app::Outcome::Miss);
        while state(&app) == RoundState::Result {
            assert_eq!(review_shown(&mut app), NONE);
            run_steps(&mut app, 1);
        }
    }

    #[test]
    fn the_path_line_is_built_once_for_each_pitch_view_and_height() {
        let mut app = app_with_box(PlayerSettings::default());
        let line = |app: &mut App| {
            let world = app.world_mut();
            world
                .query_filtered::<&Mesh3d, With<ReviewPath>>()
                .single(world)
                .expect("a line")
                .0
                .id()
        };
        run_to(&mut app, RoundState::Result);
        let mut first = line(&mut app);
        run_steps(&mut app, 20);
        assert_eq!(line(&mut app), first, "kept for the whole review");
        // Spec 009 T016: a new height shows on the next frame, and goes on showing.
        for height in [CameraHeight::Low, CameraHeight::High] {
            app.world_mut()
                .resource_mut::<PlayerSettings>()
                .camera_height = height;
            app.update();
            assert_ne!(line(&mut app), first, "built again to face {height:?}");
            first = line(&mut app);
            app.update();
            assert_eq!(line(&mut app), first, "and kept");
            assert_eq!(review_shown(&mut app), ALL, "{height:?}");
        }
        app.world_mut().resource_mut::<PlayerSettings>().camera_view = CameraView::Side;
        app.update();
        assert_ne!(line(&mut app), first, "built again to face the side view");
        let side = line(&mut app);
        run_to(&mut app, RoundState::Ready);
        run_to(&mut app, RoundState::Result);
        assert_ne!(line(&mut app), side, "and for the next pitch");
    }

    #[test]
    fn the_path_line_looks_about_as_thick_all_along_in_both_views() {
        for kind in PitchType::ALL {
            for (across, up) in [(-1.0, 1.0), (0.0, 0.0), (1.0, -1.0)] {
                let location = Location::new(across, up).expect("finite");
                let pitch = Pitch::new(1, Difficulty::Medium, PitchPlan { kind, location });
                let plate = CameraHeight::ALL.map(|height| (CameraView::Plate, height));
                let side = CameraHeight::ALL.map(|height| (CameraView::Side, height));
                for (view, height) in plate.into_iter().chain(side) {
                    let context = format!("{kind:?} {across},{up} {view:?} {height:?}");
                    let edges = path_edges(&pitch, view, height);
                    if view == CameraView::Side {
                        let high = path_edges(&pitch, view, CameraHeight::High);
                        assert_eq!(edges, high, "{context}: the height changes nothing here");
                    }
                    let middle = |pair: &[Vec3; 2]| (pair[0] + pair[1]) * 0.5;
                    let (first, last) = (middle(&edges[0]), middle(&edges[edges.len() - 1]));
                    assert!(first.distance(pitch.position_at(0)) < 1e-4, "{context}");
                    assert!(last.distance(pitch.crossing()) < 1e-4, "{context}");
                    let mut previous = edges[0][1] - edges[0][0];
                    for pair in &edges {
                        let (to_eye, wanted) =
                            line_of_sight(view, height, Hand::Right, middle(pair));
                        let width = pair[1] - pair[0];
                        let seen = width.reject_from(to_eye).length();
                        assert!((seen / wanted - 1.0).abs() < 0.02, "{context}: {seen}");
                        assert!(width.dot(previous) > 0.0, "{context}: it never flips over");
                        previous = width;
                    }
                }
            }
        }
    }
}
