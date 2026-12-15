//! What the plate view adds to a pitch (spec 008 contracts/pitch-view.md): the box marking the
//! strike zone, shown before the windup. It reads only the rule clock and the pause it belongs to,
//! so it says nothing about the pitch to come (FR-013) and holds still while the game is paused.

use bevy::prelude::*;

use crate::app::{FigureCues, GameRulesSet, PITCH_CONTACT_POSITION, RuleClock};
use crate::game::pitching::{ZONE_HALF_HEIGHT, ZONE_HALF_WIDTH};
use crate::platform::persistence::{CameraView, PlayerSettings, SystemMotionPreference};
use crate::presentation::figures::WINDUP_START_STEP;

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

pub struct PitchViewPlugin;

impl Plugin for PitchViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerSettings>();
        app.init_resource::<SystemMotionPreference>();
        app.add_systems(Startup, spawn_zone_box);
        app.add_systems(Update, update_zone_box.after(GameRulesSet));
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

/// Shows the box in the plate view at the opacity the pre-pitch pause gives it.
fn update_zone_box(
    clock: Res<RuleClock>,
    cues: Res<FigureCues>,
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
    let alpha = zone_box_alpha(pause_step, reduced_motion);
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
}
