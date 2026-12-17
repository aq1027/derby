//! Draws everything once behind the page's loading screen, so that nothing is drawn for the first
//! time during play (spec 010 research R8).
//!
//! A browser finishes building a graphics program when it is first used, which can hold the game up:
//! the first hit brings the streak, the flash and the landing marker, and the side view draws
//! everything another way. While the game loads, small stand-ins for whatever is hidden are drawn in
//! front of the camera, in the plate view and then in the side view, and removed again.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use bevy::camera::visibility::NoFrustumCulling;
use bevy::prelude::*;
use bevy::render::render_resource::PipelineCache;
use bevy::render::{Render, RenderApp, RenderSystems};

use crate::app::{Initialization, track_game_asset_loading};
use crate::game::state::RoundState;
use crate::platform::{page, persistence::CameraView};
use crate::presentation::camera::GameplayCamera;
use crate::presentation::figures::strip_mesh;

/// The longest preparing may take, in seconds; then the game goes on without it.
const PREPARE_LIMIT_SECONDS: f32 = 10.0;
/// Frames in a row a view is drawn with nothing left to build before it counts as prepared.
const SETTLED_FRAMES: u32 = 4;
/// Frames drawn of the title, or of the load failure, before the page shows the game.
const READY_FRAMES: u32 = 3;
/// How far in front of the camera the stand-ins are, how far apart, and their size, in scene units.
const STAND_IN_DISTANCE: f32 = 8.0;
const STAND_IN_SPACING: f32 = 0.02;
const STAND_IN_SCALE: f32 = 0.02;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Stage {
    #[default]
    Plate,
    Side,
    Done,
}

/// How far preparing has come. The game leaves `Loading` only once it is done.
#[derive(Resource, Debug, Default)]
pub struct Preparing {
    stage: Stage,
    /// Frames since the start; the stand-ins are put up on the second, when what is hidden is known.
    frames: u32,
    /// Frames in a row with nothing left to build.
    settled: u32,
    seconds: f32,
}

impl Preparing {
    pub fn is_done(&self) -> bool {
        self.stage == Stage::Done
    }

    /// The view to draw whatever the settings say, while preparing.
    pub fn view(&self) -> Option<CameraView> {
        match self.stage {
            Stage::Plate => Some(CameraView::Plate),
            Stage::Side => Some(CameraView::Side),
            Stage::Done => None,
        }
    }
}

/// Whether the renderer has built every graphics program asked of it, told from the render world.
#[derive(Resource, Clone)]
struct RendererIdle(Arc<AtomicBool>);

/// Drawn in place of something hidden.
#[derive(Component, Debug)]
struct StandIn;

pub struct PreparePlugin;

impl Plugin for PreparePlugin {
    fn build(&self, app: &mut App) {
        // Idle unless the renderer says otherwise: without one there is nothing to wait for.
        let idle = RendererIdle(Arc::new(AtomicBool::new(true)));
        app.init_resource::<Preparing>()
            .insert_resource(idle.clone())
            .add_systems(Update, prepare.before(track_game_asset_loading))
            .add_systems(Last, tell_the_page);
        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app
                .insert_resource(idle)
                .add_systems(Render, report_idle.in_set(RenderSystems::Cleanup));
        }
    }
}

fn report_idle(cache: Res<PipelineCache>, idle: Res<RendererIdle>) {
    let done = cache.waiting_pipelines().next().is_none();
    idle.0.store(done, Ordering::Relaxed);
}

type Hideable<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        Option<&'static Mesh3d>,
        &'static MeshMaterial3d<StandardMaterial>,
    ),
    Without<StandIn>,
>;

#[allow(clippy::too_many_arguments)]
fn prepare(
    mut commands: Commands,
    mut preparing: ResMut<Preparing>,
    time: Res<Time<Real>>,
    idle: Res<RendererIdle>,
    cameras: Query<Entity, With<GameplayCamera>>,
    drawn: Hideable,
    visibility: Query<&Visibility>,
    parents: Query<&ChildOf>,
    stand_ins: Query<Entity, With<StandIn>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    if preparing.is_done() {
        return;
    }
    preparing.frames += 1;
    preparing.seconds += time.delta_secs();
    if preparing.frames == 2
        && let Ok(camera) = cameras.single()
    {
        let is_hidden = |entity: Entity| {
            std::iter::once(entity)
                .chain(parents.iter_ancestors(entity))
                .any(|entity| visibility.get(entity) == Ok(&Visibility::Hidden))
        };
        let hidden = drawn.iter().filter(|(entity, ..)| is_hidden(*entity));
        for (index, (_, mesh, material)) in hidden.enumerate() {
            // The streak and the pitch's path have no shape until there is something to show. Both
            // are strips then.
            let mesh = mesh
                .filter(|mesh| {
                    meshes
                        .get(&mesh.0)
                        .is_some_and(|mesh| mesh.count_vertices() > 0)
                })
                .cloned()
                .unwrap_or_else(|| {
                    let strip = [[Vec3::ZERO, Vec3::Y], [Vec3::X, Vec3::X + Vec3::Y]];
                    Mesh3d(meshes.add(strip_mesh(&strip)))
                });
            commands.spawn((
                StandIn,
                ChildOf(camera),
                mesh,
                material.clone(),
                NoFrustumCulling,
                Transform::from_xyz(index as f32 * STAND_IN_SPACING, 0.0, -STAND_IN_DISTANCE)
                    .with_scale(Vec3::splat(STAND_IN_SCALE)),
            ));
        }
        return;
    }

    if idle.0.load(Ordering::Relaxed) {
        preparing.settled += 1;
    } else {
        preparing.settled = 0;
    }
    if preparing.seconds >= PREPARE_LIMIT_SECONDS {
        warn!("Preparing took too long; the game goes on without it");
        preparing.stage = Stage::Done;
    } else if preparing.settled > SETTLED_FRAMES {
        preparing.settled = 0;
        preparing.stage = match preparing.stage {
            Stage::Plate => Stage::Side,
            Stage::Side | Stage::Done => Stage::Done,
        };
    }
    if preparing.is_done() {
        for stand_in in &stand_ins {
            commands.entity(stand_in).despawn();
        }
    }
}

/// Takes the page's loading screen away once the title, or the load failure, has been drawn.
fn tell_the_page(
    initialization: Res<Initialization>,
    preparing: Res<Preparing>,
    mut frames: Local<u32>,
) {
    if *frames >= READY_FRAMES
        || !preparing.is_done()
        || initialization.state() == RoundState::Loading
    {
        return;
    }
    *frames += 1;
    if *frames == READY_FRAMES {
        page::mark_ready();
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::time::Duration;

    use bevy::prelude::*;
    use bevy::time::TimeUpdateStrategy;

    use super::{
        PREPARE_LIMIT_SECONDS, PreparePlugin, Preparing, RendererIdle, SETTLED_FRAMES, StandIn,
    };
    use crate::app::{PresentationSnapshot, RuleClock, build_app};
    use crate::platform::persistence::{CameraView, PlayerSettings};
    use crate::presentation::animation::{ContactFlash, GameplayAnimationPlugin, MarkerShape};
    use crate::presentation::camera::{GameplayCamera, GameplayCameraPlugin};
    use crate::presentation::figures::{FiguresPlugin, SwingStreak};
    use crate::presentation::pitch_view::PitchViewPlugin;
    use crate::presentation::stadium::StadiumPlugin;

    /// The game's whole scene, loading, with a renderer that is idle or not.
    fn loading_app(idle: bool) -> App {
        let mut app = build_app();
        app.add_plugins(AssetPlugin::default())
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<AudioSource>()
            .add_plugins((
                StadiumPlugin,
                GameplayCameraPlugin,
                FiguresPlugin,
                GameplayAnimationPlugin,
                PitchViewPlugin,
                PreparePlugin,
            ));
        set_idle(&app, idle);
        app
    }

    fn set_idle(app: &App, idle: bool) {
        let resource = app.world().resource::<RendererIdle>();
        resource.0.store(idle, std::sync::atomic::Ordering::Relaxed);
    }

    fn count<T: Component>(app: &mut App) -> usize {
        let world = app.world_mut();
        world.query_filtered::<(), With<T>>().iter(world).count()
    }

    fn done(app: &App) -> bool {
        app.world().resource::<Preparing>().is_done()
    }

    fn material_of<T: Component>(app: &mut App) -> Vec<AssetId<StandardMaterial>> {
        let world = app.world_mut();
        world
            .query_filtered::<&MeshMaterial3d<StandardMaterial>, With<T>>()
            .iter(world)
            .map(|material| material.0.id())
            .collect()
    }

    #[test]
    fn everything_hidden_gets_one_stand_in_with_a_shape_in_front_of_the_camera() {
        let mut app = loading_app(true);
        app.update();
        assert_eq!(count::<StandIn>(&mut app), 0, "what is hidden shows first");
        app.update();

        let world = app.world_mut();
        let hidden = world
            .query_filtered::<(Entity, &MeshMaterial3d<StandardMaterial>), Without<StandIn>>()
            .iter(world)
            .map(|(entity, material)| (entity, material.0.id()))
            .collect::<Vec<_>>();
        let mut expected: Vec<_> = hidden
            .into_iter()
            .filter(|(entity, _)| {
                let mut at = Some(*entity);
                while let Some(entity) = at {
                    if world.get::<Visibility>(entity) == Some(&Visibility::Hidden) {
                        return true;
                    }
                    at = world.get::<ChildOf>(entity).map(ChildOf::parent);
                }
                false
            })
            .map(|(_, material)| material)
            .collect();
        let mut drawn = material_of::<StandIn>(&mut app);
        expected.sort();
        drawn.sort();
        assert_eq!(drawn, expected);

        let drawn: HashSet<_> = drawn.into_iter().collect();
        for (name, material) in [
            ("streak", material_of::<SwingStreak>(&mut app)),
            ("flash", material_of::<ContactFlash>(&mut app)),
            ("marker", material_of::<MarkerShape>(&mut app)),
        ] {
            assert!(!material.is_empty(), "{name}");
            assert!(material.iter().all(|id| drawn.contains(id)), "{name}");
        }

        let world = app.world_mut();
        let camera = world
            .query_filtered::<Entity, With<GameplayCamera>>()
            .single(world)
            .unwrap();
        let stand_ins: Vec<_> = world
            .query_filtered::<(&Mesh3d, &ChildOf, &Transform), With<StandIn>>()
            .iter(world)
            .map(|(mesh, parent, transform)| (mesh.0.clone(), parent.parent(), *transform))
            .collect();
        let meshes = world.resource::<Assets<Mesh>>();
        for (mesh, parent, transform) in stand_ins {
            assert!(meshes.get(&mesh).unwrap().count_vertices() > 0);
            assert_eq!(parent, camera);
            assert!(transform.translation.z < -1.0 && transform.translation.x.abs() < 2.0);
        }
    }

    #[test]
    fn it_shows_both_views_then_leaves_nothing_behind_and_changes_nothing() {
        let mut app = loading_app(true);
        app.world_mut().resource_mut::<PlayerSettings>().camera_view = CameraView::Side;
        let settings = *app.world().resource::<PlayerSettings>();
        let snapshot = app.world().resource::<PresentationSnapshot>().clone();
        let mut views = Vec::new();
        for _ in 0..100 {
            app.update();
            if done(&app) {
                break;
            }
            let world = app.world_mut();
            let projection = world
                .query_filtered::<&Projection, With<GameplayCamera>>()
                .single(world)
                .unwrap();
            views.push(matches!(projection, Projection::Perspective(_)));
        }
        assert!(done(&app), "in a few frames");
        let plate = views.iter().filter(|plate| **plate).count();
        assert!(plate as u32 > SETTLED_FRAMES, "{views:?}");
        assert!((views.len() - plate) as u32 > SETTLED_FRAMES, "{views:?}");
        assert!(views.is_sorted_by(|first, then| first >= then), "{views:?}");

        app.update();
        assert_eq!(count::<StandIn>(&mut app), 0);
        assert_eq!(app.world().resource::<Preparing>().view(), None);
        assert_eq!(*app.world().resource::<PlayerSettings>(), settings);
        assert_eq!(*app.world().resource::<PresentationSnapshot>(), snapshot);
        assert_eq!(app.world().resource::<RuleClock>().step(), 0);
    }

    #[test]
    fn it_waits_for_the_renderer_but_never_for_long() {
        let mut app = loading_app(false);
        for _ in 0..50 {
            app.update();
        }
        assert!(!done(&app), "the renderer is still building");
        set_idle(&app, true);
        for _ in 0..50 {
            app.update();
        }
        assert!(done(&app));

        let mut stuck = loading_app(false);
        stuck.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            500,
        )));
        let updates = (PREPARE_LIMIT_SECONDS / 0.5) as usize;
        for _ in 0..updates - 1 {
            stuck.update();
        }
        assert!(!done(&stuck));
        for _ in 0..3 {
            stuck.update();
        }
        assert!(
            done(&stuck),
            "after {PREPARE_LIMIT_SECONDS} s at the latest"
        );
        assert_eq!(count::<StandIn>(&mut stuck), 0);
    }
}
