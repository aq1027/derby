use bevy::audio::Volume;
use bevy::prelude::*;

use crate::app::{
    BallPresentation, CATCHER_GLOVE_DEPTH, FigureCues, FlightReplay, GameAssets, GameRulesSet,
    HitFlightCue, Initialization, Outcome, PITCH_CONTACT_POSITION, PITCH_RELEASE_POSITION,
    PresentationSnapshot, RuleClock, SwingLogEntry,
};
use crate::game::ball_flight::CONTACT_ORIGIN_FEET;
use crate::game::hitting::HitType;
use crate::game::pitch::Pitch;
use crate::game::{SwingRequested, state::RoundState};
use crate::platform::persistence::{
    BatMaterial, CameraHeight, CameraView, PlayerSettings, SystemMotionPreference,
};
use crate::presentation::camera::{side_zoom, way_out};
use crate::presentation::figures::{FigurePoseSet, FigurePoses};
use crate::presentation::plate_view::{
    FOLLOW_EYE, PLATE_VIEW_BALL_EXIT_DEPTH, PLATE_VIEW_BALL_RADIUS, PlateShot, PlateViewInputs,
    REDUCED_MOTION_EYE, REDUCED_MOTION_EYE_V070, pitch_eye, pitch_look_at,
};
use crate::presentation::stadium::{FIELD_GROWTH, FIELD_UNITS_PER_FOOT, ground_height};
use crate::presentation::theme::{ActiveTheme, TimingKind};

/// Height of the ball's shadow: just above home plate, the highest flat marking on the ground.
const SHADOW_HEIGHT: f32 = 0.035;
/// The ball's radius in scene units in the side view until it is hit, about twice a real ball's
/// beside the players; the plate view draws it at `PLATE_VIEW_BALL_RADIUS`. The owner picked both by
/// playing (spec 014 research R10).
pub const BALL_RADIUS: f32 = 0.08;
/// How much bigger the side view draws a hit that is all the way out, where that view shows more.
const SIDE_VIEW_FAR_BALL: f32 = 2.0;
/// How much bigger the plate view draws a hit that is all the way out, on top of `plate_view_far_size`:
/// it is only a dot there.
const PLATE_VIEW_FAR_BALL: f32 = 1.385;
const CONTACT_FLASH_SECONDS: f32 = 0.18;
/// The contact flash's radius in the side view, before any scale.
const CONTACT_FLASH_RADIUS: f32 = 0.55;
/// The contact flash's radius in the plate view at `PITCH_CONTACT_POSITION`: two and a half balls
/// across (spec 009 research R12).
const PLATE_VIEW_FLASH_RADIUS: f32 = 0.2;
/// How long the plate view's contact flash lasts. The bat and the ball leave the contact point within
/// a few steps, and up close a flash that outlasts them hangs in the air in front of the camera.
const PLATE_VIEW_FLASH_SECONDS: f32 = 0.08;
/// A sweet spot's flash is this much larger and lasts this much longer (contracts/hit-readout.md).
pub const SWEET_SPOT_FLASH_SCALE: f32 = 1.6;
pub const SWEET_SPOT_FLASH_DURATION: f32 = 1.5;
/// Landing marker ring radii and height above the grass, in scene units.
const LANDING_MARKER_INNER_RADIUS: f32 = 0.45;
const LANDING_MARKER_OUTER_RADIUS: f32 = 0.7;
pub const LANDING_MARKER_HEIGHT: f32 = 0.13;
/// Line-drive dash length and width, in scene units.
const LANDING_MARKER_DASH_LENGTH: f32 = 1.5;
const LANDING_MARKER_DASH_WIDTH: f32 = 0.3;
/// Grounder dot radius, in scene units.
const LANDING_MARKER_DOT_RADIUS: f32 = 0.4;
/// Length and width of each arm of the foul X, in scene units.
const LANDING_MARKER_CROSS_LENGTH: f32 = 1.4;
const LANDING_MARKER_CROSS_WIDTH: f32 = 0.26;
/// The ball counts as landed within this many feet of the landing distance.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
pub struct BallVisual;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
struct BallShadow;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
pub(crate) struct ContactFlash;

/// Flat mark on the field where the last hit landed (contracts/hit-readout.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
pub struct LandingMarker;

/// The marker's shape, so the hit type reads without color (contracts/hit-readout.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
pub enum MarkerShape {
    /// Fly balls and pop-ups, where they first land.
    Ring,
    /// Line drives, where they first land.
    Dash,
    /// Grounders, where they stop.
    Dot,
    /// Fouls.
    Cross,
}

impl MarkerShape {
    pub const ALL: [Self; 4] = [Self::Ring, Self::Dash, Self::Dot, Self::Cross];

    /// The shape for a logged result; a foul shows an X whatever its hit type.
    pub fn of(entry: &SwingLogEntry) -> Self {
        if entry.outcome == Outcome::Foul {
            return Self::Cross;
        }
        match entry.hit_type {
            Some(HitType::LineDrive) => Self::Dash,
            Some(HitType::Grounder) => Self::Dot,
            Some(HitType::FlyBall | HitType::PopUp) | None => Self::Ring,
        }
    }
}

/// Whether the current result's ball has landed yet; reset by each new result.
#[derive(Debug, Default, Resource)]
pub(crate) struct LandingMarkerLatch {
    results: usize,
    landed: bool,
}

impl LandingMarkerLatch {
    /// Returns whether the marker shows: from the moment the last hit's replay reaches its
    /// landing index (`reached`) until the next pitch is thrown. Never for a miss or a pitch let go.
    pub(crate) fn update(
        &mut self,
        results: usize,
        last: Option<&SwingLogEntry>,
        reached: bool,
        state: RoundState,
    ) -> bool {
        if results != self.results {
            self.results = results;
            self.landed = false;
        }
        if last.and_then(|entry| entry.landing).is_none() {
            return false;
        }
        if reached {
            self.landed = true;
        }
        self.landed
            && matches!(
                state,
                RoundState::Result | RoundState::Paused | RoundState::Ready | RoundState::Complete
            )
    }
}

/// Contact flash timing. The result callout itself lives in `ui/hud.rs`.
#[derive(Debug, Default, Resource)]
struct TimingFeedback {
    flash_remaining: f32,
    flash: ContactFlashSpec,
    /// Where the flash plays: the contact point (contracts/contact-display.md).
    flash_at: Vec3,
    previous_results: usize,
}

/// How long and how large a result's contact flash is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContactFlashSpec {
    pub seconds: f32,
    /// Starting size, relative to the normal flash; it shrinks to nothing as it fades.
    pub scale: f32,
}

impl Default for ContactFlashSpec {
    fn default() -> Self {
        Self {
            seconds: CONTACT_FLASH_SECONDS,
            scale: 1.0,
        }
    }
}

impl ContactFlashSpec {
    /// The flash for a logged result, or `None` for a miss. A sweet spot flashes larger and
    /// longer, except with reduced motion, which keeps the normal flash (clarification 3).
    pub fn of(entry: &SwingLogEntry, reduced_motion: bool) -> Option<Self> {
        if !shows_contact_flash(entry.outcome) {
            return None;
        }
        if entry.sweet_spot && !reduced_motion {
            Some(Self {
                seconds: CONTACT_FLASH_SECONDS * SWEET_SPOT_FLASH_DURATION,
                scale: SWEET_SPOT_FLASH_SCALE,
            })
        } else {
            Some(Self::default())
        }
    }
}

/// What the bat did to the ball, as far as its sound goes (spec 012 contracts/bat-sounds.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HitSound {
    Ordinary,
    /// Plays in place of `Ordinary` for a sweet spot.
    SweetSpot,
    Foul,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoundCue {
    Pitch,
    Swing,
    /// The ball off a bat: wood cracks and aluminum pings.
    Bat(BatMaterial, HitSound),
}

impl SoundCue {
    /// Every sound the game loads. `web/service-worker.js` lists the same files.
    pub const ALL: [SoundCue; 8] = [
        SoundCue::Pitch,
        SoundCue::Swing,
        SoundCue::Bat(BatMaterial::Wood, HitSound::Ordinary),
        SoundCue::Bat(BatMaterial::Wood, HitSound::SweetSpot),
        SoundCue::Bat(BatMaterial::Wood, HitSound::Foul),
        SoundCue::Bat(BatMaterial::Aluminum, HitSound::Ordinary),
        SoundCue::Bat(BatMaterial::Aluminum, HitSound::SweetSpot),
        SoundCue::Bat(BatMaterial::Aluminum, HitSound::Foul),
    ];

    pub fn asset_path(self) -> &'static str {
        match self {
            SoundCue::Pitch => "audio/pitch.wav",
            SoundCue::Swing => "audio/swing.wav",
            SoundCue::Bat(BatMaterial::Wood, HitSound::Ordinary) => "audio/wood_hit.wav",
            SoundCue::Bat(BatMaterial::Wood, HitSound::SweetSpot) => "audio/wood_sweet.wav",
            SoundCue::Bat(BatMaterial::Wood, HitSound::Foul) => "audio/wood_foul.wav",
            SoundCue::Bat(BatMaterial::Aluminum, HitSound::Ordinary) => "audio/aluminum_hit.wav",
            SoundCue::Bat(BatMaterial::Aluminum, HitSound::SweetSpot) => "audio/aluminum_sweet.wav",
            SoundCue::Bat(BatMaterial::Aluminum, HitSound::Foul) => "audio/aluminum_foul.wav",
        }
    }
}

#[derive(Debug, Clone, Copy, Message)]
pub struct PlaySound(pub SoundCue);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
struct SoundEffect;

#[derive(Debug, Default)]
pub(crate) struct SoundCueTracker {
    previous_state: Option<RoundState>,
    previous_results: usize,
}

pub struct GameplayAnimationPlugin;

impl Plugin for GameplayAnimationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerSettings>();
        app.init_resource::<TimingFeedback>();
        app.init_resource::<LandingMarkerLatch>();
        app.add_message::<PlaySound>();
        app.add_systems(
            Startup,
            (
                spawn_ball_visual,
                spawn_timing_feedback_visuals,
                spawn_landing_marker,
            ),
        );
        app.add_systems(
            Update,
            (
                animate_ball_visual.after(FigurePoseSet),
                update_landing_marker,
                (trigger_timing_feedback, animate_timing_feedback).chain(),
            )
                .after(GameRulesSet),
        );
        app.add_systems(
            Update,
            (
                emit_sound_cues,
                preview_sound_change,
                silence_active_sounds_when_muted,
                play_sound_cues,
            )
                .chain()
                .after(GameRulesSet),
        );
    }
}

pub fn spawn_ball_visual(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        BallVisual,
        Mesh3d(meshes.add(Sphere::new(BALL_RADIUS))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 1.0, 0.9),
            emissive: LinearRgba::rgb(3.0, 3.0, 2.2),
            ..default()
        })),
        Transform::from_translation(PITCH_RELEASE_POSITION),
        Visibility::default(),
    ));

    commands.spawn((
        BallShadow,
        Mesh3d(meshes.add(Circle::new(0.22))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgba(0.0, 0.0, 0.0, 0.55),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        })),
        Transform::from_xyz(
            PITCH_RELEASE_POSITION.x,
            SHADOW_HEIGHT,
            PITCH_RELEASE_POSITION.z,
        )
        .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
        Visibility::default(),
    ));
}

fn spawn_timing_feedback_visuals(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        ContactFlash,
        Mesh3d(meshes.add(Sphere::new(CONTACT_FLASH_RADIUS))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 1.0, 1.0, 0.7),
            emissive: LinearRgba::rgb(6.0, 6.0, 6.0),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        })),
        Transform::from_translation(PITCH_CONTACT_POSITION),
        Visibility::Hidden,
    ));
}

#[allow(clippy::too_many_arguments)]
fn trigger_timing_feedback(
    snapshot: Res<PresentationSnapshot>,
    cues: Option<Res<FigureCues>>,
    theme: Option<Res<ActiveTheme>>,
    settings: Res<PlayerSettings>,
    system_motion: Option<Res<SystemMotionPreference>>,
    mut feedback: ResMut<TimingFeedback>,
    flash_query: Query<&MeshMaterial3d<StandardMaterial>, With<ContactFlash>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let results = snapshot.results_recorded();
    let has_new_result = results > feedback.previous_results;
    feedback.previous_results = results;
    let Some(last) = snapshot.last_result.filter(|_| has_new_result) else {
        return;
    };

    let prefers_reduced_motion = system_motion.is_some_and(|pref| pref.prefers_reduced_motion);
    let reduced_motion = settings.effective_reduced_motion(prefers_reduced_motion);
    let Some(mut flash) = ContactFlashSpec::of(&last, reduced_motion) else {
        feedback.flash_remaining = 0.0;
        return;
    };
    flash.seconds *= contact_flash_time_share(settings.camera_view);
    feedback.flash = flash;
    feedback.flash_remaining = flash.seconds;
    feedback.flash_at = cues
        .and_then(|cues| cues.contact)
        .map_or(PITCH_CONTACT_POSITION, |contact| contact.point);
    // The flash takes the same theme timing color as the result callout.
    let theme = theme.map_or(ActiveTheme::default(), |theme| *theme);
    let color = theme
        .tokens()
        .palette
        .timing
        .get(TimingKind::of(last.timing, last.outcome));
    if let Ok(material) = flash_query.single()
        && let Some(mut material) = materials.get_mut(&material.0)
    {
        material.base_color = color.with_alpha(0.7);
        material.emissive = LinearRgba::from(color) * 6.0;
    }
}

/// The contact flash's scale for a flash at `at` in the chosen view. The plate view's is small, and the
/// same size on the screen however near the camera the bat meets the ball (spec 009 research R12).
pub fn contact_flash_scale(view: CameraView, height: CameraHeight, at: Vec3) -> f32 {
    match view {
        CameraView::Side => 1.0,
        CameraView::Plate => {
            let eye = pitch_eye(height);
            let facing = pitch_look_at(height) - eye;
            let nearness = (at - eye).dot(facing) / (PITCH_CONTACT_POSITION - eye).dot(facing);
            PLATE_VIEW_FLASH_RADIUS / CONTACT_FLASH_RADIUS * nearness
        }
    }
}

/// The contact flash's time in the chosen view, as a share of the side view's.
fn contact_flash_time_share(view: CameraView) -> f32 {
    match view {
        CameraView::Side => 1.0,
        CameraView::Plate => PLATE_VIEW_FLASH_SECONDS / CONTACT_FLASH_SECONDS,
    }
}

fn animate_timing_feedback(
    time: Res<Time>,
    settings: Res<PlayerSettings>,
    mut feedback: ResMut<TimingFeedback>,
    mut flash_query: Query<(&mut Visibility, &mut Transform), With<ContactFlash>>,
) {
    let delta = time.delta_secs();
    feedback.flash_remaining = (feedback.flash_remaining - delta).max(0.0);

    if let Ok((mut visibility, mut transform)) = flash_query.single_mut() {
        if feedback.flash_remaining > 0.0 {
            *visibility = Visibility::Visible;
            transform.translation = feedback.flash_at;
            let flash = feedback.flash;
            let size = contact_flash_scale(
                settings.camera_view,
                settings.camera_height,
                feedback.flash_at,
            );
            transform.scale =
                Vec3::splat(size * flash.scale * feedback.flash_remaining / flash.seconds);
        } else {
            *visibility = Visibility::Hidden;
        }
    }
}

pub(crate) fn spawn_landing_marker(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.init_resource::<LandingMarkerLatch>();
    // One material for every shape, so a color change touches it once.
    let material = MeshMaterial3d(materials.add(StandardMaterial {
        unlit: true,
        ..default()
    }));
    let ring = meshes.add(Annulus::new(
        LANDING_MARKER_INNER_RADIUS,
        LANDING_MARKER_OUTER_RADIUS,
    ));
    let dash = meshes.add(Rectangle::new(
        LANDING_MARKER_DASH_LENGTH,
        LANDING_MARKER_DASH_WIDTH,
    ));
    let dot = meshes.add(Circle::new(LANDING_MARKER_DOT_RADIUS));
    let arm = meshes.add(Rectangle::new(
        LANDING_MARKER_CROSS_LENGTH,
        LANDING_MARKER_CROSS_WIDTH,
    ));
    let quarter = std::f32::consts::FRAC_PI_4;

    // Children lie in the parent's XY plane, which the parent turns flat onto the field.
    commands
        .spawn((
            LandingMarker,
            Transform::from_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
            Visibility::Hidden,
        ))
        .with_children(|marker| {
            marker.spawn((
                MarkerShape::Ring,
                Mesh3d(ring),
                material.clone(),
                Visibility::Hidden,
            ));
            marker.spawn((
                MarkerShape::Dash,
                Mesh3d(dash),
                material.clone(),
                Visibility::Hidden,
            ));
            marker.spawn((
                MarkerShape::Dot,
                Mesh3d(dot),
                material.clone(),
                Visibility::Hidden,
            ));
            for angle in [quarter, -quarter] {
                marker.spawn((
                    MarkerShape::Cross,
                    Mesh3d(arm.clone()),
                    material.clone(),
                    Transform::from_rotation(Quat::from_rotation_z(angle)),
                    Visibility::Hidden,
                ));
            }
        });
}

/// Shows, places, shapes, and colors the landing marker for the last result.
#[allow(clippy::too_many_arguments)]
pub(crate) fn update_landing_marker(
    snapshot: Res<PresentationSnapshot>,
    initialization: Res<Initialization>,
    replay: Option<Res<FlightReplay>>,
    theme: Option<Res<ActiveTheme>>,
    settings: Option<Res<PlayerSettings>>,
    preference: Option<Res<SystemMotionPreference>>,
    mut latch: ResMut<LandingMarkerLatch>,
    mut marker_query: Query<(&mut Visibility, &mut Transform), With<LandingMarker>>,
    mut shape_query: Query<
        (
            &MarkerShape,
            &mut Visibility,
            &MeshMaterial3d<StandardMaterial>,
        ),
        Without<LandingMarker>,
    >,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Ok((mut visibility, mut transform)) = marker_query.single_mut() else {
        return;
    };
    let last = snapshot.last_result;
    let visible = latch.update(
        snapshot.results_recorded(),
        last.as_ref(),
        replay.is_some_and(|replay| replay.has_landed()),
        initialization.state(),
    );
    visibility.set_if_neq(if visible {
        Visibility::Visible
    } else {
        Visibility::Hidden
    });
    let Some(entry) = last.filter(|_| visible) else {
        return;
    };
    let Some(landing) = entry.landing else {
        return;
    };
    let view = settings
        .as_ref()
        .map_or(CameraView::default(), |settings| settings.camera_view);
    transform.translation = landing_marker_position(landing);
    transform.scale = Vec3::splat(match view {
        CameraView::Side => side_zoom(transform.translation),
        CameraView::Plate => {
            let still = settings.is_some_and(|settings| {
                settings.effective_reduced_motion(
                    preference.is_some_and(|preference| preference.prefers_reduced_motion),
                )
            });
            plate_view_far_size(transform.translation, still)
        }
    });
    // The same theme timing role as the callout and flash; a ball ruled foul takes the foul role.
    let kind = if entry.outcome == Outcome::Foul {
        TimingKind::Foul
    } else {
        TimingKind::of(entry.timing, entry.outcome)
    };
    let theme = theme.map_or(ActiveTheme::default(), |theme| *theme);
    let color = theme.tokens().palette.timing.get(kind);
    let active = MarkerShape::of(&entry);
    for (shape, mut shape_visibility, material) in &mut shape_query {
        shape_visibility.set_if_neq(if *shape == active {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        // Only touch the material when the color changes, so it is not re-uploaded every frame.
        if materials
            .get(&material.0)
            .is_some_and(|current| current.base_color != color)
            && let Some(mut current) = materials.get_mut(&material.0)
        {
            current.base_color = color;
        }
    }
}

/// Scene position of the marker: under the landing point, just above the grass or the mound.
pub fn landing_marker_position(landing: Vec3) -> Vec3 {
    landing_marker_under(flight_scene_position(landing - CONTACT_ORIGIN_FEET))
}

/// The marker's place under a ball at `point` in the scene.
pub fn landing_marker_under(point: Vec3) -> Vec3 {
    // As wide as the marker is drawn by the mound, in either view.
    let reach = LANDING_MARKER_OUTER_RADIUS * 1.5;
    Vec3::new(
        point.x,
        LANDING_MARKER_HEIGHT + ground_height(point, reach),
        point.z,
    )
}

/// How much bigger the plate view draws a ball in play at `point`, its shadow and its landing mark:
/// by as much as the bigger field moved the point from the follow's eye, so it looks as big as it
/// did at the same distance in feet in v0.7.0, and never smaller than at the bat (spec 014 research
/// R4). `still` is the reduced-motion shot, whose eye is further back than it was.
fn plate_view_far_size(point: Vec3, still: bool) -> f32 {
    let was = PITCH_CONTACT_POSITION + (point - PITCH_CONTACT_POSITION) / FIELD_GROWTH;
    let (eye, eye_was) = if still {
        (REDUCED_MOTION_EYE, REDUCED_MOTION_EYE_V070)
    } else {
        (FOLLOW_EYE, FOLLOW_EYE)
    };
    (point.distance(eye) / was.distance(eye_was)).max(1.0)
}

/// A hit ball as it is drawn: the ball's center, its shadow's, and the scale of both.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrawnHit {
    pub ball: Vec3,
    pub shadow: Vec3,
    pub scale: f32,
}

/// How a ball in play at `point` is drawn in `view`: at the bat its own size, then growing on the way
/// out so it can still be seen, and never lower than on the grass or the mound. `still` is the plate
/// view's reduced-motion shot.
pub fn drawn_hit(view: CameraView, point: Vec3, still: bool) -> DrawnHit {
    let grown = |far: f32| ball_scale(view) * (1.0 + (far - 1.0) * way_out(point));
    let scale = match view {
        CameraView::Side => grown(SIDE_VIEW_FAR_BALL),
        CameraView::Plate => grown(PLATE_VIEW_FAR_BALL) * plate_view_far_size(point, still),
    };
    let radius = BALL_RADIUS * scale;
    let ground = ground_height(point, radius);
    DrawnHit {
        ball: point.with_y(point.y.max(ground + radius)),
        shadow: point.with_y(ground + SHADOW_HEIGHT),
        scale,
    }
}

/// Every result but a miss makes contact and flashes at the plate.
pub fn shows_contact_flash(outcome: Outcome) -> bool {
    outcome != Outcome::Miss
}

/// A drawn part's position and whether it is shown.
type DrawnPart = (&'static mut Transform, &'static mut Visibility);

#[allow(clippy::too_many_arguments)]
fn animate_ball_visual(
    ball: Res<BallPresentation>,
    settings: Option<Res<PlayerSettings>>,
    preference: Option<Res<SystemMotionPreference>>,
    hit: Option<Res<HitFlightCue>>,
    clock: Option<Res<RuleClock>>,
    cues: Option<Res<FigureCues>>,
    figures: Option<Res<FigurePoses>>,
    mut ball_query: Query<DrawnPart, (With<BallVisual>, Without<BallShadow>)>,
    mut shadow_query: Query<DrawnPart, (With<BallShadow>, Without<BallVisual>)>,
) {
    let Ok((mut ball_transform, mut ball_visibility)) = ball_query.single_mut() else {
        return;
    };
    let reduced_motion = settings.as_ref().is_some_and(|settings| {
        settings.effective_reduced_motion(
            preference.is_some_and(|preference| preference.prefers_reduced_motion),
        )
    });
    let view = settings.map_or(CameraView::default(), |settings| settings.camera_view);
    let cues = cues.map_or(FigureCues::default(), |cues| *cues);
    let step = clock.as_ref().map_or(0, |clock| clock.step());
    let since_release = clock
        .zip(cues.release_step)
        .and_then(|(clock, release)| clock.step().checked_sub(release));
    let passed = cues.passed.zip(since_release);
    let held = figures.map(|figures| (figures.pitcher_ball, figures.catcher_ball));
    let drawn = drawn_ball_position(*ball, view, held, passed);
    let visibility = if drawn.is_some() {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    ball_visibility.set_if_neq(visibility);
    let Some(ball_position) = drawn else {
        if let Ok((_, mut shadow_visibility)) = shadow_query.single_mut() {
            shadow_visibility.set_if_neq(Visibility::Hidden);
        }
        return;
    };
    // The shot the camera takes this step, so the ball is sized for it.
    let still = PlateViewInputs {
        step,
        meet_step: cues.contact.map(|contact| contact.meet_step),
        hit: hit.as_deref(),
        reduced_motion,
        ..default()
    }
    .shot()
        == PlateShot::ReducedStill;
    let hit = match *ball {
        BallPresentation::Flight { .. } => drawn_hit(view, ball_position, still),
        _ => DrawnHit {
            ball: ball_position,
            shadow: ball_position.with_y(SHADOW_HEIGHT),
            scale: pitched_ball_scale(view, ball_position),
        },
    };
    ball_transform.translation = hit.ball;
    ball_transform.scale = Vec3::splat(hit.scale);

    if let Ok((mut shadow_transform, mut shadow_visibility)) = shadow_query.single_mut() {
        shadow_visibility.set_if_neq(Visibility::Inherited);
        shadow_transform.translation = hit.shadow;
        shadow_transform.scale = Vec3::splat(hit.scale);
    }
}

/// Where the ball is drawn this frame, or `None` while it is hidden. `held` is the pitcher's and
/// the catcher's ball positions from the figures, and `since_release` the rule steps since this
/// pitch's release.
///
/// Before the release the ball is in the pitcher's glove, then the throwing hand
/// (contracts/figure-timeline.md); at the release the rules take it from the hand. An unhit
/// pitch held at the glove depth is drawn in the catcher's glove in the side view, which it moves
/// with (contracts/contact-display.md `Unhit pitches`); in the plate view, where the catcher is
/// not drawn, it disappears there until the next pre-pitch pause (spec 009 research R8). `passed`
/// is the pitch past the plate and the rule steps since its release.
pub fn drawn_ball_position(
    ball: BallPresentation,
    view: CameraView,
    held: Option<(Vec3, Vec3)>,
    passed: Option<(Pitch, u64)>,
) -> Option<Vec3> {
    match (ball, held) {
        (BallPresentation::Waiting, Some((pitcher_ball, _))) => Some(pitcher_ball),
        (BallPresentation::Pitch { position, .. }, held) if is_caught(position) => match view {
            CameraView::Side => Some(held.map_or(position, |(_, catcher_ball)| catcher_ball)),
            CameraView::Plate => {
                passed.and_then(|(pitch, since)| plate_view_unhit_ball(&pitch, since))
            }
        },
        (ball, _) => Some(ball_scene_position(ball)),
    }
}

/// The ball's (and its shadow's) scale for the chosen view, until it is hit: the plate view's ball is
/// smaller.
pub fn ball_scale(view: CameraView) -> f32 {
    match view {
        CameraView::Side => 1.0,
        CameraView::Plate => PLATE_VIEW_BALL_RADIUS / BALL_RADIUS,
    }
}

/// From the release to the plate in v0.7.0, in scene units (spec 014 research R7).
const V070_RELEASE_TO_PLATE: f32 = 75.0 * 50.0 / 325.0;

/// The scale of a ball held by the pitcher or on its way in at `point`. The mound is further back
/// than in v0.7.0, so the plate view draws the ball bigger there, by as much as it is further from
/// the eye: it grows on the way in as it did in v0.7.0, and is its own size from the plate on (spec 014
/// research R7).
pub fn pitched_ball_scale(view: CameraView, point: Vec3) -> f32 {
    let far = match view {
        CameraView::Side => 1.0,
        CameraView::Plate => {
            let plate = PITCH_CONTACT_POSITION.z;
            let out = point.z - plate;
            let was = out * V070_RELEASE_TO_PLATE / (PITCH_RELEASE_POSITION.z - plate);
            // The pitch shot's eye is as far behind the plate at every height.
            let eye = plate - pitch_eye(CameraHeight::default()).z;
            if out > 0.0 {
                (eye + out) / (eye + was)
            } else {
                1.0
            }
        }
    };
    ball_scale(view) * far
}

/// Where an unhit `pitch` is drawn in the plate view `since_release` rule steps after its release:
/// on its path, or `None` once it reaches `PLATE_VIEW_BALL_EXIT_DEPTH`, the catcher's glove, with no
/// fade (spec 009 research R8).
pub fn plate_view_unhit_ball(pitch: &Pitch, since_release: u64) -> Option<Vec3> {
    let position = pitch.position_at(since_release);
    (position.z > PLATE_VIEW_BALL_EXIT_DEPTH).then_some(position)
}

/// Whether a pitched ball has reached the catcher's glove, where the app holds it.
pub fn is_caught(position: Vec3) -> bool {
    position.z <= CATCHER_GLOVE_DEPTH + 1e-4
}

pub fn ball_scene_position(ball: BallPresentation) -> Vec3 {
    match ball {
        BallPresentation::Waiting => PITCH_RELEASE_POSITION,
        BallPresentation::Pitch { position, .. } => position,
        BallPresentation::Flight { offset_feet, .. } => flight_scene_position(offset_feet),
    }
}

pub fn flight_scene_position(offset_feet: Vec3) -> Vec3 {
    PITCH_CONTACT_POSITION + offset_feet * FIELD_UNITS_PER_FOOT
}

pub(crate) fn emit_sound_cues(
    initialization: Res<Initialization>,
    snapshot: Res<PresentationSnapshot>,
    settings: Res<PlayerSettings>,
    mut swing_events: MessageReader<SwingRequested>,
    mut tracker: Local<SoundCueTracker>,
    mut sound_writer: MessageWriter<PlaySound>,
) {
    let state = initialization.state();
    if state == RoundState::PitchInFlight
        && tracker.previous_state != Some(RoundState::PitchInFlight)
    {
        sound_writer.write(PlaySound(SoundCue::Pitch));
    }
    tracker.previous_state = Some(state);

    if swing_events.read().next().is_some() {
        sound_writer.write(PlaySound(SoundCue::Swing));
    }

    let results = snapshot.results_recorded();
    if results > tracker.previous_results
        && let Some(last) = snapshot.last_result
    {
        sound_writer.write_batch(result_sound_cue(&last, settings.bat).map(PlaySound));
    }
    tracker.previous_results = results;
}

/// Plays the picked bat's ordinary hit whenever the bat or the volume changes, so the player hears
/// what they chose; once when both change. Muted or 0% plays nothing, because `play_sound_cues`
/// drops silent cues.
pub(crate) fn preview_sound_change(
    settings: Res<PlayerSettings>,
    mut previous: Local<Option<(BatMaterial, u8)>>,
    mut sound_writer: MessageWriter<PlaySound>,
) {
    let now = (settings.bat, settings.volume_percent);
    if previous.replace(now).is_some_and(|before| before != now) {
        sound_writer.write(PlaySound(SoundCue::Bat(settings.bat, HitSound::Ordinary)));
    }
}

fn silence_active_sounds_when_muted(
    mut commands: Commands,
    settings: Res<PlayerSettings>,
    active_sounds: Query<Entity, With<SoundEffect>>,
) {
    if !settings.is_changed() || settings.playback_gain() > 0.0 {
        return;
    }

    for entity in &active_sounds {
        commands.entity(entity).despawn();
    }
}

fn play_sound_cues(
    mut commands: Commands,
    settings: Res<PlayerSettings>,
    assets: Option<Res<GameAssets>>,
    mut sound_events: MessageReader<PlaySound>,
) {
    // Muted, silent, or asset-less apps drain cues so audio never affects gameplay.
    let gain = settings.playback_gain();
    let Some(assets) = assets.filter(|_| gain > 0.0) else {
        sound_events.clear();
        return;
    };

    for PlaySound(cue) in sound_events.read() {
        if let Some(handle) = assets.sound(*cue) {
            commands.spawn((
                SoundEffect,
                AudioPlayer::new(handle),
                PlaybackSettings::DESPAWN.with_volume(Volume::Linear(gain)),
            ));
        }
    }
}

/// What a result sounds like off a bat of `material`: the hit, with a sweet spot's own sound in
/// place of the ordinary one. A home run has no sound of its own, so that the bat is heard
/// (spec 012 contracts/bat-sounds.md).
pub fn result_sound_cue(result: &SwingLogEntry, material: BatMaterial) -> Option<SoundCue> {
    let hit = match (result.outcome, result.sweet_spot) {
        (Outcome::Miss, _) => None,
        (Outcome::Foul, _) => Some(HitSound::Foul),
        (Outcome::HomeRun | Outcome::InPlay, false) => Some(HitSound::Ordinary),
        (Outcome::HomeRun | Outcome::InPlay, true) => Some(HitSound::SweetSpot),
    };
    hit.map(|hit| SoundCue::Bat(material, hit))
}

#[cfg(test)]
mod tests {
    use bevy::audio::PlaybackSettings;
    use bevy::math::Vec3;
    use bevy::prelude::*;

    use super::{
        HitSound, PlaySound, SoundCue, ball_scene_position, flight_scene_position, play_sound_cues,
        shows_contact_flash,
    };
    use crate::app::{
        AssetsReady, BallPresentation, GameAssets, GameRulesSet, Outcome, PITCH_CONTACT_POSITION,
        PITCH_IDEAL_CONTACT_STEP, PITCH_RELEASE_POSITION, READY_DWELL_STEPS, RuleClock,
        SwingLogEntry, build_app,
    };
    use crate::game::hitting::LoadTiming;
    use crate::game::swing::TimingClass;
    use crate::game::{StartRound, SwingRequested};
    use crate::platform::persistence::{
        AluminumColor, AluminumShape, BatMaterial, CameraView, PlayerSettings, WoodColor,
    };

    /// The wood bat's sounds, which the tests older than spec 012 hear.
    const CONTACT: SoundCue = SoundCue::Bat(BatMaterial::Wood, HitSound::Ordinary);
    const SWEET_SPOT: SoundCue = SoundCue::Bat(BatMaterial::Wood, HitSound::SweetSpot);
    const FOUL: SoundCue = SoundCue::Bat(BatMaterial::Wood, HitSound::Foul);

    /// What a result sounds like off the wood bat.
    fn result_sound_cues(result: &SwingLogEntry) -> Vec<SoundCue> {
        super::result_sound_cue(result, BatMaterial::Wood)
            .into_iter()
            .collect()
    }

    #[derive(Default, Resource)]
    struct CapturedSounds(Vec<SoundCue>);

    fn capture_sounds(mut events: MessageReader<PlaySound>, mut captured: ResMut<CapturedSounds>) {
        captured.0.extend(events.read().map(|event| event.0));
    }

    #[test]
    fn swing_cue_is_emitted_after_the_result_changes_state() {
        let mut app = build_app();
        app.add_message::<PlaySound>();
        app.init_resource::<CapturedSounds>();
        app.add_systems(
            Update,
            (super::emit_sound_cues.after(GameRulesSet), capture_sounds).chain(),
        );
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();
        for _ in 0..READY_DWELL_STEPS + PITCH_IDEAL_CONTACT_STEP {
            app.world_mut().run_schedule(FixedUpdate);
        }
        let fixed_step = app.world().resource::<RuleClock>().step();
        app.world_mut().write_message(SwingRequested {
            fixed_step,
            load_started_step: None,
        });
        app.update();

        let cues = &app.world().resource::<CapturedSounds>().0;
        assert!(cues.contains(&SoundCue::Swing));
        assert!(cues.contains(&CONTACT));
    }

    #[test]
    fn sound_cues_use_quiet_volume_and_respect_mute() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.init_resource::<PlayerSettings>();
        app.insert_resource(GameAssets {
            sounds: vec![(SoundCue::Pitch, Handle::default())],
            ..GameAssets::default()
        });
        app.add_message::<PlaySound>();
        app.add_systems(Update, play_sound_cues);

        app.world_mut().write_message(PlaySound(SoundCue::Pitch));
        app.update();
        let mut query = app.world_mut().query::<&PlaybackSettings>();
        let settings: Vec<_> = query.iter(app.world()).collect();
        assert_eq!(settings.len(), 1);
        assert!(
            (settings[0].volume.to_linear() - 0.1).abs() < 1e-6,
            "50% is spec 001's 0.1"
        );

        app.world_mut()
            .resource_mut::<PlayerSettings>()
            .volume_percent = 100;
        app.world_mut().write_message(PlaySound(SoundCue::Pitch));
        app.update();
        let loudest = query
            .iter(app.world())
            .map(|playback| playback.volume.to_linear())
            .fold(0.0_f32, f32::max);
        assert!((loudest - 0.2).abs() < 1e-6, "volume follows the setting");

        app.world_mut()
            .resource_mut::<PlayerSettings>()
            .sound_enabled = false;
        app.world_mut().write_message(PlaySound(SoundCue::Pitch));
        app.update();
        assert_eq!(query.iter(app.world()).count(), 2, "muted cues are dropped");

        let mut silent = app.world_mut().resource_mut::<PlayerSettings>();
        silent.sound_enabled = true;
        silent.volume_percent = 0;
        app.world_mut().write_message(PlaySound(SoundCue::Pitch));
        app.update();
        assert_eq!(query.iter(app.world()).count(), 2, "0% plays nothing");
    }

    #[test]
    fn volume_changes_preview_the_contact_cue_at_the_new_level() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.init_resource::<PlayerSettings>();
        app.insert_resource(GameAssets {
            sounds: vec![(CONTACT, Handle::default())],
            ..GameAssets::default()
        });
        app.add_message::<PlaySound>();
        app.add_systems(
            Update,
            (super::preview_sound_change, play_sound_cues).chain(),
        );
        let mut playback = app.world_mut().query::<&PlaybackSettings>();
        app.update();
        assert_eq!(
            playback.iter(app.world()).count(),
            0,
            "no cue on first load"
        );

        app.world_mut()
            .resource_mut::<PlayerSettings>()
            .volume_percent = 70;
        app.update();
        let levels: Vec<f32> = playback
            .iter(app.world())
            .map(|settings| settings.volume.to_linear())
            .collect();
        assert_eq!(levels.len(), 1);
        assert!((levels[0] - 0.14).abs() < 1e-6, "played at the new 70%");

        app.update();
        assert_eq!(playback.iter(app.world()).count(), 1, "once per change");

        let mut settings = app.world_mut().resource_mut::<PlayerSettings>();
        settings.sound_enabled = false;
        settings.volume_percent = 80;
        app.update();
        assert_eq!(playback.iter(app.world()).count(), 1, "muted stays silent");
    }

    #[test]
    fn only_contact_flashes() {
        assert!(!shows_contact_flash(Outcome::Miss));
        for outcome in [Outcome::InPlay, Outcome::Foul, Outcome::HomeRun] {
            assert!(shows_contact_flash(outcome), "{outcome:?}");
        }
    }

    #[test]
    fn result_sounds_distinguish_contact_foul_home_run_and_miss() {
        let entry = |timing, outcome| SwingLogEntry {
            swing_number: 1,
            timing,
            outcome,
            distance_feet: 0,
            points: 0,
            contact_offset: 0,
            hit_type: None,
            zone: None,
            load_timing: LoadTiming::None,
            sweet_spot: false,
            landing: None,
        };
        assert!(result_sound_cues(&entry(TimingClass::Miss, Outcome::Miss)).is_empty());
        assert_eq!(
            result_sound_cues(&entry(TimingClass::Foul, Outcome::Foul)),
            &[FOUL]
        );
        assert_eq!(
            result_sound_cues(&entry(TimingClass::Late, Outcome::InPlay)),
            &[CONTACT]
        );
        assert_eq!(
            result_sound_cues(&entry(TimingClass::Ideal, Outcome::HomeRun)),
            &[CONTACT],
            "a home run has no sound of its own (spec 012)"
        );
    }

    fn sweet(outcome: Outcome) -> SwingLogEntry {
        SwingLogEntry {
            swing_number: 1,
            timing: TimingClass::Ideal,
            outcome,
            distance_feet: 410,
            points: 200,
            contact_offset: 0,
            hit_type: Some(crate::game::hitting::HitType::FlyBall),
            zone: None,
            load_timing: LoadTiming::Perfect,
            sweet_spot: true,
            landing: None,
        }
    }

    #[test]
    fn a_sweet_spot_plays_its_own_sound_in_place_of_contact() {
        assert_eq!(result_sound_cues(&sweet(Outcome::HomeRun)), &[SWEET_SPOT]);
        assert_eq!(result_sound_cues(&sweet(Outcome::InPlay)), &[SWEET_SPOT]);
        assert_eq!(result_sound_cues(&sweet(Outcome::Foul)), &[FOUL]);
        for outcome in [Outcome::InPlay, Outcome::HomeRun] {
            assert!(
                !result_sound_cues(&sweet(outcome)).contains(&CONTACT),
                "{outcome:?}"
            );
        }
    }

    #[test]
    fn a_sweet_spot_flashes_larger_and_longer_unless_motion_is_reduced() {
        use super::{CONTACT_FLASH_SECONDS, ContactFlashSpec};
        let normal = ContactFlashSpec::default();
        assert_eq!(normal.scale, 1.0);
        assert_eq!(normal.seconds, CONTACT_FLASH_SECONDS);

        let big = ContactFlashSpec::of(&sweet(Outcome::InPlay), false).unwrap();
        assert!((big.scale - 1.6).abs() < 1e-6, "1.6 times larger");
        assert!(
            (big.seconds - CONTACT_FLASH_SECONDS * 1.5).abs() < 1e-6,
            "50% longer"
        );
        assert_eq!(
            ContactFlashSpec::of(&sweet(Outcome::InPlay), true),
            Some(normal),
            "reduced motion keeps the normal flash"
        );
        let plain = SwingLogEntry {
            sweet_spot: false,
            ..sweet(Outcome::InPlay)
        };
        assert_eq!(ContactFlashSpec::of(&plain, false), Some(normal));
        let miss = SwingLogEntry {
            sweet_spot: false,
            ..sweet(Outcome::Miss)
        };
        assert_eq!(ContactFlashSpec::of(&miss, false), None);
    }

    #[test]
    fn every_sound_cue_has_a_small_mono_wav_file() {
        use std::path::Path;
        let file = |cue: SoundCue| {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("assets")
                .join(cue.asset_path())
        };
        for cue in SoundCue::ALL {
            let bytes = std::fs::read(file(cue)).unwrap_or_else(|_| panic!("{cue:?}"));
            assert_eq!(&bytes[0..4], b"RIFF", "{cue:?}");
            assert_eq!(&bytes[8..12], b"WAVE", "{cue:?}");
            let channels = u16::from_le_bytes([bytes[22], bytes[23]]);
            let rate = u32::from_le_bytes([bytes[24], bytes[25], bytes[26], bytes[27]]);
            let bits = u16::from_le_bytes([bytes[34], bytes[35]]);
            assert_eq!((channels, rate, bits), (1, 22_050, 16), "{cue:?}");
        }
        let size = std::fs::metadata(file(SWEET_SPOT)).unwrap().len();
        assert!(size <= 30 * 1024, "research R9 budget: {size} bytes");
    }

    // --- Spec 012 T014: the bat's own sounds (contracts/bat-sounds.md) ---------------------------

    #[test]
    fn each_result_sounds_like_the_bat_that_hit_it() {
        use HitSound::{Foul, Ordinary, SweetSpot};
        let sounds = |outcome, sweet_spot, bat| -> Vec<SoundCue> {
            let entry = SwingLogEntry {
                sweet_spot,
                ..sweet(outcome)
            };
            super::result_sound_cue(&entry, bat).into_iter().collect()
        };
        for bat in BatMaterial::ALL {
            let hit = |kind| SoundCue::Bat(bat, kind);
            for (outcome, sweet_spot, expected) in [
                (Outcome::InPlay, false, vec![hit(Ordinary)]),
                (Outcome::InPlay, true, vec![hit(SweetSpot)]),
                (Outcome::HomeRun, false, vec![hit(Ordinary)]),
                (Outcome::HomeRun, true, vec![hit(SweetSpot)]),
                (Outcome::Foul, false, vec![hit(Foul)]),
                (Outcome::Foul, true, vec![hit(Foul)]),
                (Outcome::Miss, false, vec![]),
            ] {
                assert_eq!(
                    sounds(outcome, sweet_spot, bat),
                    expected,
                    "{bat:?} {outcome:?} sweet {sweet_spot}"
                );
            }
        }
    }

    #[test]
    fn a_hit_sounds_like_the_bat_in_the_settings_at_that_moment() {
        for (at_start, at_the_hit) in [
            (BatMaterial::Wood, BatMaterial::Aluminum),
            (BatMaterial::Aluminum, BatMaterial::Wood),
        ] {
            let mut app = build_app();
            app.add_message::<PlaySound>();
            app.init_resource::<CapturedSounds>();
            app.add_systems(
                Update,
                (super::emit_sound_cues.after(GameRulesSet), capture_sounds).chain(),
            );
            app.world_mut().resource_mut::<PlayerSettings>().bat = at_start;
            app.world_mut().write_message(AssetsReady);
            app.update();
            app.world_mut().write_message(StartRound);
            app.update();
            for _ in 0..READY_DWELL_STEPS + PITCH_IDEAL_CONTACT_STEP {
                app.world_mut().run_schedule(FixedUpdate);
            }
            // Changed with the pitch on its way, as from a pause.
            app.world_mut().resource_mut::<PlayerSettings>().bat = at_the_hit;
            let fixed_step = app.world().resource::<RuleClock>().step();
            app.world_mut().write_message(SwingRequested {
                fixed_step,
                load_started_step: None,
            });
            app.update();
            let bats: Vec<_> = app
                .world()
                .resource::<CapturedSounds>()
                .0
                .iter()
                .filter_map(|cue| match cue {
                    SoundCue::Bat(bat, _) => Some(*bat),
                    _ => None,
                })
                .collect();
            assert_eq!(bats, [at_the_hit], "one hit, off the bat held then");
        }
    }

    /// An app that hears what changing the settings plays, past the first frame.
    fn preview_app(settings: PlayerSettings) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(settings)
            .init_resource::<CapturedSounds>()
            .add_message::<PlaySound>()
            .add_systems(
                Update,
                (super::preview_sound_change, capture_sounds).chain(),
            );
        app.update();
        app
    }

    /// What `change` plays, over the frame it is made on and the next.
    fn heard_after(app: &mut App, change: impl FnOnce(&mut PlayerSettings)) -> Vec<SoundCue> {
        change(&mut app.world_mut().resource_mut::<PlayerSettings>());
        app.update();
        app.update();
        std::mem::take(&mut app.world_mut().resource_mut::<CapturedSounds>().0)
    }

    #[test]
    fn a_new_bat_or_volume_plays_the_picked_bats_ordinary_hit_once() {
        let hit = |bat| SoundCue::Bat(bat, HitSound::Ordinary);
        let mut app = preview_app(PlayerSettings {
            bat: BatMaterial::Aluminum,
            ..PlayerSettings::default()
        });
        assert_eq!(
            heard_after(&mut app, |_| {}),
            [],
            "the saved bat is read in silence"
        );
        assert_eq!(
            heard_after(&mut app, |settings| settings.volume_percent = 70),
            [hit(BatMaterial::Aluminum)]
        );
        assert_eq!(
            heard_after(&mut app, |settings| settings.bat = BatMaterial::Wood),
            [hit(BatMaterial::Wood)]
        );
        assert_eq!(
            heard_after(&mut app, |settings| settings.volume_percent = 60),
            [hit(BatMaterial::Wood)]
        );
        assert_eq!(
            heard_after(&mut app, |settings| {
                settings.bat = BatMaterial::Aluminum;
                settings.volume_percent = 50;
            }),
            [hit(BatMaterial::Aluminum)],
            "both at once play it once"
        );
    }

    #[test]
    fn a_new_color_or_shape_is_silent() {
        for bat in BatMaterial::ALL {
            let mut app = preview_app(PlayerSettings {
                bat,
                ..PlayerSettings::default()
            });
            assert_eq!(
                heard_after(&mut app, |settings| settings.wood_color = WoodColor::Black),
                []
            );
            assert_eq!(
                heard_after(&mut app, |settings| settings.aluminum_color =
                    AluminumColor::Red),
                []
            );
            assert_eq!(
                heard_after(&mut app, |settings| settings.aluminum_shape =
                    AluminumShape::TwoPiece),
                []
            );
        }
    }

    #[test]
    fn a_new_bat_plays_nothing_when_muted_or_at_zero() {
        for (sound_enabled, volume_percent) in [(false, 50), (true, 0)] {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .insert_resource(PlayerSettings {
                    sound_enabled,
                    volume_percent,
                    ..PlayerSettings::default()
                })
                .insert_resource(GameAssets {
                    sounds: SoundCue::ALL
                        .iter()
                        .map(|cue| (*cue, Handle::default()))
                        .collect(),
                    ..GameAssets::default()
                })
                .add_message::<PlaySound>()
                .add_systems(
                    Update,
                    (super::preview_sound_change, play_sound_cues).chain(),
                );
            app.update();
            let mut playing = app.world_mut().query::<&PlaybackSettings>();
            app.world_mut().resource_mut::<PlayerSettings>().bat = BatMaterial::Aluminum;
            app.update();
            assert_eq!(playing.iter(app.world()).count(), 0);
            // Heard again, the same change plays.
            let mut settings = app.world_mut().resource_mut::<PlayerSettings>();
            settings.sound_enabled = true;
            settings.volume_percent = 50;
            settings.bat = BatMaterial::Wood;
            app.update();
            assert_eq!(playing.iter(app.world()).count(), 1);
        }
    }

    // --- Spec 012 T015: the files (contracts/bat-sounds.md `The files`) --------------------------

    /// A sound file's samples, from -1 to 1. The header is the plain 44 bytes.
    fn samples(cue: SoundCue) -> Vec<f64> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join(cue.asset_path());
        let bytes = std::fs::read(&path).unwrap_or_else(|_| panic!("{path:?}"));
        assert!(bytes.len() <= 30 * 1024, "{cue:?}: {} bytes", bytes.len());
        assert_eq!(&bytes[36..40], b"data", "{cue:?}");
        bytes[44..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| f64::from(i16::from_le_bytes(*pair)) / 32_768.0)
            .collect()
    }

    const RATE: f64 = 22_050.0;

    fn level(samples: &[f64]) -> f64 {
        (samples.iter().map(|x| x * x).sum::<f64>() / samples.len() as f64).sqrt()
    }

    /// The level of the loudest 50 ms, in dB below full scale.
    fn loudest_50_ms(samples: &[f64]) -> f64 {
        let window = (0.05 * RATE) as usize;
        let loudest = samples.windows(window).map(level).fold(0.0, f64::max);
        20.0 * loudest.log10()
    }

    /// Seconds to the last 5 ms that are within 30 dB of the loudest 5 ms.
    fn rings_for(samples: &[f64]) -> f64 {
        let window = (0.005 * RATE) as usize;
        let levels: Vec<f64> = samples.chunks(window).map(level).collect();
        let floor = levels.iter().copied().fold(0.0, f64::max) * 10_f64.powf(-30.0 / 20.0);
        let last = levels.iter().rposition(|level| *level >= floor).unwrap();
        (last * window) as f64 / RATE
    }

    /// Seconds until the first sample at half the loudest one.
    fn starts_after(samples: &[f64]) -> f64 {
        let peak = samples.iter().fold(0.0_f64, |peak, x| peak.max(x.abs()));
        let first = samples.iter().position(|x| x.abs() >= peak / 2.0).unwrap();
        first as f64 / RATE
    }

    #[test]
    fn every_bat_sound_starts_at_once_and_is_as_loud_as_the_one_it_replaces() {
        for cue in SoundCue::ALL {
            let SoundCue::Bat(_, kind) = cue else {
                continue;
            };
            let samples = samples(cue);
            let start = starts_after(&samples);
            assert!(start <= 0.002, "{cue:?} starts after {start} s");
            let replaced = match kind {
                HitSound::Ordinary => -14.7,
                HitSound::SweetSpot => -14.4,
                HitSound::Foul => -8.7,
            };
            let loudness = loudest_50_ms(&samples);
            assert!(
                (loudness - replaced).abs() <= 3.0,
                "{cue:?}: {loudness:.1} dB for {replaced} dB"
            );
            let peak = samples.iter().fold(0.0_f64, |peak, x| peak.max(x.abs()));
            assert!(peak < 0.999, "{cue:?} is cut off at full scale");
        }
    }

    #[test]
    fn every_bat_sound_is_heard_over_the_whooshes() {
        for whoosh in [SoundCue::Pitch, SoundCue::Swing] {
            let quiet = loudest_50_ms(&samples(whoosh));
            for cue in SoundCue::ALL {
                if matches!(cue, SoundCue::Bat(..)) {
                    let hit = loudest_50_ms(&samples(cue));
                    assert!(
                        hit - quiet >= 3.0,
                        "{cue:?} is {hit:.1} dB, {whoosh:?} {quiet:.1} dB"
                    );
                }
            }
        }
    }

    #[test]
    fn aluminum_rings_at_least_twice_as_long_as_wood() {
        use HitSound::{Foul, Ordinary, SweetSpot};
        let wood = |kind| rings_for(&samples(SoundCue::Bat(BatMaterial::Wood, kind)));
        let aluminum = |kind| rings_for(&samples(SoundCue::Bat(BatMaterial::Aluminum, kind)));
        for kind in [Ordinary, SweetSpot] {
            assert!(wood(kind) <= 0.120, "wood {kind:?}: {} s", wood(kind));
            let ping = aluminum(kind);
            assert!(ping >= 2.0 * wood(kind), "aluminum {kind:?}: {ping} s");
        }
        assert!((0.40..=0.60).contains(&aluminum(Ordinary)));
        assert!(aluminum(Foul) > wood(Foul));
    }

    #[test]
    fn ball_pose_follows_rule_owned_presentation() {
        assert_eq!(
            ball_scene_position(BallPresentation::Waiting),
            PITCH_RELEASE_POSITION
        );
        let pitched = Vec3::new(0.0, 1.5, 9.0);
        assert_eq!(
            ball_scene_position(BallPresentation::Pitch {
                position: pitched,
                spin: Quat::IDENTITY
            }),
            pitched
        );
        assert_eq!(flight_scene_position(Vec3::ZERO), PITCH_CONTACT_POSITION);
    }

    #[test]
    fn fence_distance_flight_reaches_the_stadium_fence() {
        let at_fence = flight_scene_position(Vec3::new(0.0, 0.0, 325.0));
        let plate_to_fence = at_fence.z - PITCH_CONTACT_POSITION.z;
        assert!((plate_to_fence - 325.0 * 318.0 / 1_000.0).abs() < 0.01);
    }

    // --- Spec 014 T006: hits on the bigger field (contracts/hit-view.md) ---

    use super::{BALL_RADIUS, ball_scale, drawn_hit};
    use crate::game::ball_flight::{Flight, fence_feet, simulate_flight};
    use crate::game::hitting::Launch;
    use crate::presentation::camera::side_zoom;
    use crate::presentation::plate_view::{
        FOLLOW_EYE, PLATE_VIEW_BALL_RADIUS, REDUCED_MOTION_EYE, test_view::v070_ball_size,
    };
    use crate::presentation::stadium::{FENCE_HEIGHT, FIELD_UNITS_PER_FOOT, ground_height};

    /// Hits in every direction, at every height and speed.
    fn flights_everywhere() -> Vec<Flight> {
        let mut flights = Vec::new();
        for spray in (-70..=70).step_by(5) {
            for launch_deg in (-10..=80).step_by(6) {
                for speed in (40..=168).step_by(16) {
                    let launch = Launch::new(
                        spray as f32,
                        launch_deg as f32,
                        speed as f32,
                        1_500.0,
                        0.0,
                        false,
                        false,
                    );
                    flights.extend(simulate_flight(&launch));
                }
            }
        }
        flights
    }

    fn drawn_path(flight: &Flight) -> impl Iterator<Item = Vec3> + '_ {
        flight
            .path
            .iter()
            .map(|point| flight_scene_position(point - CONTACT_ORIGIN_FEET))
    }

    #[test]
    fn every_hit_is_drawn_on_the_side_of_the_fence_and_the_line_its_result_says() {
        let home = Vec3::new(0.0, 0.0, PITCH_CONTACT_POSITION.z);
        let (mut home_runs, mut fair, mut foul) = (0, 0, 0);
        for flight in flights_everywhere() {
            let landing = landing_marker_position(flight.landing) - home;
            let degrees = landing.x.atan2(landing.z).to_degrees().abs();
            if !flight.fair {
                foul += 1;
                assert!(degrees > 45.0 - 1e-3, "a foul comes down at {degrees}");
                continue;
            }
            assert!(degrees < 45.0 + 1e-3, "a fair ball comes down at {degrees}");
            // How far past the drawn fence a point is, in its own direction.
            let past_the_fence = |point: Vec3| {
                let from_home = (point - home).xz();
                from_home.length() - fence_feet(from_home) * FIELD_UNITS_PER_FOOT
            };
            if flight.crossed_fence {
                home_runs += 1;
                let over = drawn_path(&flight)
                    .find(|&point| past_the_fence(point) >= -1e-2)
                    .expect("a home run reaches the fence");
                assert!(
                    over.y >= FENCE_HEIGHT,
                    "a home run through the fence at {over}"
                );
            } else {
                fair += 1;
                for point in drawn_path(&flight) {
                    assert!(past_the_fence(point) <= 1e-2, "past the fence: {point}");
                }
            }
        }
        assert!(
            home_runs > 50 && fair > 500 && foul > 500,
            "{home_runs} {fair} {foul}"
        );
    }

    /// How big the plate view draws the ball on its way in, against v0.7.0's: the owner's pick (spec
    /// 014 research R10).
    const SHARE_OF_V070: f32 = 0.65;

    /// Spec 014 T031: the ball grows on its way in just as when the mound was closer.
    #[test]
    fn a_pitch_looks_the_same_share_of_v0_7_0s_all_the_way_in() {
        use super::pitched_ball_scale;
        let (eye, plate, release) = (-5.5, -0.2, 75.0 * 50.0 / 325.0);
        let pitch = crate::app::new_pitch(0);
        let mut bigger = 0.0;
        for step in 0..=pitch.glove_step() {
            let point = pitch.position_at(step);
            let scale = pitched_ball_scale(CameraView::Plate, point);
            let share = step as f32 / pitch.plate_step() as f32;
            let looks = BALL_RADIUS * scale / (point.z - eye);
            if share <= 1.0 {
                let was = 0.08 / (plate + release * (1.0 - share) - eye);
                assert!(
                    (looks / was - SHARE_OF_V070).abs() < 1e-3,
                    "step {step}: {looks}"
                );
            } else {
                assert!((BALL_RADIUS * scale - PLATE_VIEW_BALL_RADIUS).abs() < 1e-6);
            }
            assert!(looks > bigger, "step {step}: it only grows");
            bigger = looks;
            let side = pitched_ball_scale(CameraView::Side, point);
            assert_eq!(side, ball_scale(CameraView::Side));
        }
    }

    /// On the screen, at the same feet: the size the owner picked near the bat, and less of a cut far
    /// out, where the ball is small already (spec 014 research R10).
    #[test]
    fn a_hit_is_a_set_share_of_v0_7_0s_size_near_the_bat_and_far_out() {
        for view in [CameraView::Side, CameraView::Plate] {
            let at_the_bat = ball_scale(view);
            let (near, far) = match view {
                CameraView::Side => (0.423, 0.553),
                CameraView::Plate => (SHARE_OF_V070, 0.9),
            };
            let expected = |feet: i32, share: f32| match feet {
                0..=20 => (share / near - 1.0).abs() < 0.01,
                180.. => (share / far - 1.0).abs() < 0.01,
                _ => (near * 0.99..=far * 1.01).contains(&share),
            };
            let bat = drawn_hit(view, PITCH_CONTACT_POSITION, false);
            assert!(
                (bat.scale - at_the_bat).abs() < 1e-5,
                "{view:?}: {}",
                bat.scale
            );
            assert_eq!(bat.ball, PITCH_CONTACT_POSITION);

            for degrees in (-45..=45).step_by(5) {
                let spray = (degrees as f32).to_radians();
                for feet in (0..=600).step_by(5) {
                    for up in [-3.0, 5.0, 20.0, 60.0, 120.0] {
                        let offset =
                            Vec3::new(spray.sin(), 0.0, spray.cos()) * feet as f32 + Vec3::Y * up;
                        let point = flight_scene_position(offset);
                        let drawn = drawn_hit(view, point, false);
                        let radius = BALL_RADIUS * drawn.scale;
                        let size = match view {
                            CameraView::Side => radius / (25.0 * side_zoom(point)),
                            CameraView::Plate => radius / point.distance(FOLLOW_EYE),
                        };
                        let share = size / v070_ball_size(view, offset);
                        let context =
                            format!("{view:?} {degrees} deg, {feet} ft, up {up}: {share}");
                        assert!(drawn.scale >= at_the_bat, "{context}");
                        // Closer to the eye than the bat is, it is not drawn smaller to match.
                        let closer = view == CameraView::Plate
                            && super::plate_view_far_size(point, false) == 1.0;
                        assert!(
                            expected(feet, share) || closer && share >= near * 0.99,
                            "{context}"
                        );

                        // The reduced-motion still, from where its eye was in v0.7.0.
                        if view == CameraView::Plate {
                            let was = PITCH_CONTACT_POSITION + offset * (50.0 / 325.0);
                            let size = 0.08 / was.distance(Vec3::new(0.0, 12.0, -35.0));
                            let still = drawn_hit(view, point, true);
                            let now =
                                BALL_RADIUS * still.scale / point.distance(REDUCED_MOTION_EYE);
                            assert!(expected(feet, now / size), "{context}, still {now}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_rolling_ball_its_shadow_and_its_mark_are_never_in_the_ground() {
        for view in [CameraView::Side, CameraView::Plate] {
            for across in (-40..=40).map(|x| x as f32 * 0.1) {
                for out in (0..=400).map(|z| z as f32 * 0.1) {
                    // Rolling: the ball's center 0 ft up in the rules.
                    let on_the_grass = flight_scene_position(-CONTACT_ORIGIN_FEET);
                    let point = Vec3::new(across, on_the_grass.y, out);
                    let drawn = drawn_hit(view, point, false);
                    let radius = BALL_RADIUS * drawn.scale;
                    let mark = landing_marker_position(
                        CONTACT_ORIGIN_FEET
                            + (point - PITCH_CONTACT_POSITION)
                                / crate::presentation::stadium::FIELD_UNITS_PER_FOOT,
                    );
                    let context = format!("{view:?} at {point}");
                    assert!(drawn.ball.y >= ground_height(point, 0.0) + radius - 1e-4);
                    for turn in 0..16 {
                        let around = Vec3::new(
                            (turn as f32 * std::f32::consts::FRAC_PI_8).cos(),
                            0.0,
                            (turn as f32 * std::f32::consts::FRAC_PI_8).sin(),
                        );
                        let edge = ground_height(drawn.shadow + around * radius, 0.0);
                        assert!(drawn.shadow.y > edge, "{context}: the shadow");
                        let edge = ground_height(mark + around * 0.9, 0.0);
                        assert!(mark.y > edge, "{context}: the mark");
                    }
                }
            }
        }
    }

    // --- Landing marker (spec 003 US1, contracts/hit-readout.md) ---

    use super::{LandingMarker, LandingMarkerLatch, MarkerShape, landing_marker_position};
    use crate::app::{FixedRoundSeed, FlightReplay};
    use crate::game::ball_flight::CONTACT_ORIGIN_FEET;
    use crate::game::hitting::HitType;
    use crate::game::state::RoundState;

    fn logged(outcome: Outcome, landing: Option<Vec3>) -> SwingLogEntry {
        SwingLogEntry {
            swing_number: 1,
            timing: TimingClass::Ideal,
            outcome,
            distance_feet: 0,
            points: 0,
            contact_offset: 0,
            hit_type: None,
            zone: None,
            load_timing: LoadTiming::None,
            sweet_spot: false,
            landing,
        }
    }

    #[test]
    fn the_marker_shows_from_landing_until_the_next_pitch() {
        let landing = Vec3::new(30.0, 0.0, 250.0);
        let hit = logged(Outcome::InPlay, Some(landing));
        let mut latch = LandingMarkerLatch::default();

        assert!(!latch.update(1, Some(&hit), false, RoundState::Result));
        assert!(latch.update(1, Some(&hit), true, RoundState::Result));
        // Once landed it stays, whatever the replay says, until the next pitch.
        assert!(latch.update(1, Some(&hit), false, RoundState::Paused));
        assert!(latch.update(1, Some(&hit), false, RoundState::Ready));
        assert!(latch.update(1, Some(&hit), false, RoundState::Complete));
        assert!(!latch.update(1, Some(&hit), false, RoundState::PitchInFlight));

        // The next result starts hidden until its own ball lands.
        assert!(!latch.update(2, Some(&hit), false, RoundState::Result));
        // A restart clears the log.
        assert!(!latch.update(0, None, false, RoundState::Ready));
    }

    #[test]
    fn the_marker_is_hidden_for_a_miss_or_a_pitch_let_go() {
        let mut latch = LandingMarkerLatch::default();
        let miss = logged(Outcome::Miss, None);
        assert!(!latch.update(1, Some(&miss), true, RoundState::Result));
        // A hit lands and its marker shows; then the next pitch is let go, which adds no result.
        let hit = logged(Outcome::InPlay, Some(Vec3::Z));
        assert!(latch.update(2, Some(&hit), true, RoundState::Result));
        assert!(!latch.update(2, None, false, RoundState::Result));
        assert!(!latch.update(2, None, false, RoundState::Ready));
    }

    #[test]
    fn the_replay_has_landed_once_it_reaches_the_landing_index() {
        let replay = |position, landing_index| FlightReplay {
            position,
            landing_index,
        };
        assert!(!replay(30.9, Some(31)).has_landed());
        assert!(replay(31.0, Some(31)).has_landed());
        assert!(replay(33.0, Some(31)).has_landed());
        assert!(!replay(500.0, None).has_landed(), "no hit, no landing");
    }

    #[test]
    fn the_marker_shape_follows_the_hit_type() {
        let with = |outcome, hit_type| SwingLogEntry {
            hit_type: Some(hit_type),
            ..logged(outcome, Some(Vec3::Z))
        };
        assert_eq!(
            MarkerShape::of(&with(Outcome::InPlay, HitType::FlyBall)),
            MarkerShape::Ring
        );
        assert_eq!(
            MarkerShape::of(&with(Outcome::InPlay, HitType::PopUp)),
            MarkerShape::Ring
        );
        assert_eq!(
            MarkerShape::of(&with(Outcome::HomeRun, HitType::FlyBall)),
            MarkerShape::Ring
        );
        assert_eq!(
            MarkerShape::of(&with(Outcome::InPlay, HitType::LineDrive)),
            MarkerShape::Dash
        );
        assert_eq!(
            MarkerShape::of(&with(Outcome::InPlay, HitType::Grounder)),
            MarkerShape::Dot
        );
        for hit_type in [HitType::Grounder, HitType::LineDrive, HitType::PopUp] {
            assert_eq!(
                MarkerShape::of(&with(Outcome::Foul, hit_type)),
                MarkerShape::Cross,
                "a foul is an X whatever its type"
            );
        }
    }

    #[test]
    fn the_marker_sits_flat_on_the_field_at_the_landing_point() {
        let landing = Vec3::new(-40.0, 0.0, 300.0);
        let position = landing_marker_position(landing);
        let ball = super::flight_scene_position(landing - CONTACT_ORIGIN_FEET);
        assert_eq!((position.x, position.z), (ball.x, ball.z));
        assert!(position.y > 0.0 && position.y < 0.3, "just above the grass");
    }

    #[test]
    fn a_hit_shows_the_marker_after_it_lands_and_hides_it_on_the_next_pitch() {
        let mut app = build_app();
        app.insert_resource(FixedRoundSeed(7));
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_systems(Startup, super::spawn_landing_marker)
            .add_systems(Update, super::update_landing_marker.after(GameRulesSet));
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();
        for _ in 0..READY_DWELL_STEPS + PITCH_IDEAL_CONTACT_STEP {
            app.world_mut().run_schedule(FixedUpdate);
        }
        let fixed_step = app.world().resource::<RuleClock>().step();
        app.world_mut().write_message(SwingRequested {
            fixed_step,
            load_started_step: None,
        });
        app.update();

        let marker = |app: &mut App| {
            let mut query = app
                .world_mut()
                .query_filtered::<(&Visibility, &Transform), With<LandingMarker>>();
            let (visibility, transform) = query.single(app.world()).unwrap();
            (*visibility, transform.translation)
        };
        assert_eq!(marker(&mut app).0, Visibility::Hidden, "hidden in flight");

        let landing = app
            .world()
            .resource::<crate::app::PresentationSnapshot>()
            .last_result
            .and_then(|entry| entry.landing)
            .expect("an ideal swing lands");
        let mut steps = 0;
        while marker(&mut app).0 == Visibility::Hidden {
            app.world_mut().run_schedule(FixedUpdate);
            app.update();
            steps += 1;
            assert!(steps < 2_000, "the marker never appeared");
        }
        let (_, position) = marker(&mut app);
        assert!((position - landing_marker_position(landing)).length() < 1e-4);
        let expected = MarkerShape::of(
            &app.world()
                .resource::<crate::app::PresentationSnapshot>()
                .last_result
                .unwrap(),
        );
        let mut shapes = app.world_mut().query::<(&MarkerShape, &Visibility)>();
        let shown: Vec<MarkerShape> = shapes
            .iter(app.world())
            .filter(|(_, visibility)| **visibility == Visibility::Inherited)
            .map(|(shape, _)| *shape)
            .collect();
        assert!(!shown.is_empty());
        assert!(shown.iter().all(|shape| *shape == expected), "{shown:?}");
        assert_eq!(MarkerShape::ALL.len(), 4);

        let mut guard = 0;
        while app.world().resource::<crate::app::Initialization>().state()
            != RoundState::PitchInFlight
        {
            app.world_mut().run_schedule(FixedUpdate);
            app.update();
            guard += 1;
            assert!(guard < 3_000, "the next pitch never launched");
        }
        assert_eq!(
            marker(&mut app).0,
            Visibility::Hidden,
            "hidden on the next pitch"
        );
    }

    // --- Spec 004 T033: a caught ball is drawn in the catcher's glove ---

    #[test]
    fn a_caught_pitch_is_drawn_in_the_catchers_glove_until_the_next_pause() {
        use super::{BallVisual, is_caught};
        use crate::presentation::figures::{FigurePoses, FiguresPlugin, catch_point};
        let mut app = build_app();
        app.insert_resource(PlayerSettings {
            camera_view: CameraView::Side,
            ..PlayerSettings::default()
        });
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_plugins(FiguresPlugin)
            .add_systems(Startup, super::spawn_ball_visual)
            .add_systems(
                Update,
                super::animate_ball_visual.after(crate::presentation::figures::FigurePoseSet),
            );
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();
        let drawn = |app: &mut App| {
            let mut query = app
                .world_mut()
                .query_filtered::<&Transform, With<BallVisual>>();
            query.single(app.world()).unwrap().translation
        };
        let state = |app: &App| app.world().resource::<crate::app::Initialization>().state();
        while state(&app) != RoundState::Result {
            app.world_mut().run_schedule(FixedUpdate);
            app.update();
        }
        let mut caught_frames = 0;
        while state(&app) == RoundState::Result {
            if let BallPresentation::Pitch { position, .. } =
                *app.world().resource::<BallPresentation>()
                && is_caught(position)
            {
                let pocket = app.world().resource::<FigurePoses>().catcher_ball;
                assert_eq!(drawn(&mut app), pocket, "drawn in the glove");
                assert!((pocket - catch_point(None)).length() < 0.02, "{pocket}");
                caught_frames += 1;
            }
            app.world_mut().run_schedule(FixedUpdate);
            app.update();
        }
        assert!(caught_frames > 10, "held in the glove through the result");
        let pitcher_ball = app.world().resource::<FigurePoses>().pitcher_ball;
        assert_eq!(drawn(&mut app), pitcher_ball, "back in the pitcher's glove");
    }

    // --- Spec 009 T023: in the plate view an unhit pitch ends at the catcher's glove ---

    /// Every pitch each mode can throw: over the zone, and in Hard where the type misses it.
    fn every_pitch() -> Vec<crate::game::pitch::Pitch> {
        use crate::game::pitch::Pitch;
        use crate::game::pitching::{Difficulty, Location, PitchPlan, PitchType, places_outside};

        let spots = [-1.0, -0.5, 0.0, 0.5, 1.0];
        let mut pitches = Vec::new();
        for difficulty in Difficulty::ALL {
            let kinds: &[PitchType] = match difficulty {
                Difficulty::Starter => &[PitchType::FourSeam],
                Difficulty::Medium | Difficulty::Hard => &PitchType::ALL,
            };
            for &kind in kinds {
                let outside = match difficulty {
                    Difficulty::Hard => places_outside(kind),
                    _ => Vec::new(),
                };
                let strikes = spots
                    .iter()
                    .flat_map(|u| spots.map(|v| Location::new(*u, v).expect("finite")));
                for location in strikes.chain(outside) {
                    pitches.push(Pitch::new(0, difficulty, PitchPlan { kind, location }));
                }
            }
        }
        pitches
    }

    #[test]
    fn every_unhit_pitch_is_drawn_to_the_glove_and_never_past_it() {
        use super::drawn_ball_position;
        use crate::app::{CATCHER_GLOVE_DEPTH, carried_pitch_position};

        let pitcher_ball = Vec3::new(0.0, 1.5, 11.0);
        let catcher_ball = Vec3::new(0.05, 0.85, -2.8);
        let held = Some((pitcher_ball, catcher_ball));
        for pitch in every_pitch() {
            let plan = pitch.plan();
            let mut hidden_steps = 0;
            for step in 0..400 {
                let shown = BallPresentation::Pitch {
                    position: carried_pitch_position(&pitch, step),
                    spin: Quat::IDENTITY,
                };
                let passed = (step > pitch.plate_step()).then_some((pitch, step));
                let on_the_path = pitch.position_at(step);
                let before_the_glove = on_the_path.z > CATCHER_GLOVE_DEPTH;
                assert_eq!(
                    drawn_ball_position(shown, CameraView::Plate, held, passed),
                    before_the_glove.then_some(on_the_path),
                    "{plan:?} step {step}"
                );
                hidden_steps += u32::from(!before_the_glove);
                if !before_the_glove {
                    assert_eq!(
                        drawn_ball_position(shown, CameraView::Side, held, passed),
                        Some(catcher_ball),
                        "{plan:?} step {step}: the side view rests it in the mitt"
                    );
                }
            }
            assert!(hidden_steps > 100, "{plan:?}: reaches the glove");
            let deepest_contact = pitch.position_at(*pitch.valid_window().end());
            assert!(
                deepest_contact.z > CATCHER_GLOVE_DEPTH,
                "{plan:?}: a late swing has a ball to meet"
            );
        }
    }

    #[test]
    fn an_unhit_pitch_is_never_over_a_quarter_of_the_screen_tall() {
        use super::plate_view_unhit_ball;
        use crate::platform::persistence::CameraHeight;
        use crate::presentation::plate_view::test_view::{
            BALL_RADIUS, PHONE_VIEWPORTS, PITCH_SHOT_VIEWPORTS, ScreenView,
        };
        use crate::presentation::plate_view::{MAX_BALL_SCREEN_FRACTION, PlateViewPose};

        let pitches = every_pitch();
        for height in CameraHeight::ALL {
            for viewport in PITCH_SHOT_VIEWPORTS.into_iter().chain(PHONE_VIEWPORTS) {
                let pose = PlateViewPose::pitch_shot(height, viewport.x / viewport.y);
                let view = ScreenView::new(&pose, viewport);
                for pitch in &pitches {
                    let drawn = (0..).map_while(|step| plate_view_unhit_ball(pitch, step));
                    let tallest = drawn
                        .map(|ball| view.drawn_height(ball, BALL_RADIUS))
                        .fold(0.0, f32::max);
                    assert!(
                        tallest > 0.0 && tallest <= MAX_BALL_SCREEN_FRACTION,
                        "{height:?} {viewport} {:?}: {tallest} of the screen tall",
                        pitch.plan()
                    );
                }
            }
        }
    }

    #[test]
    fn the_plate_view_draws_a_smaller_ball_than_the_side_view() {
        use super::{BALL_RADIUS, ball_scale};
        use crate::presentation::plate_view::PLATE_VIEW_BALL_RADIUS;
        assert_eq!(ball_scale(CameraView::Side), 1.0);
        assert!(
            (ball_scale(CameraView::Plate) * BALL_RADIUS - PLATE_VIEW_BALL_RADIUS).abs() < 1e-6
        );
        const { assert!(PLATE_VIEW_BALL_RADIUS < BALL_RADIUS * 0.7) };
    }

    #[test]
    fn the_ball_is_back_in_the_pitchers_glove_at_the_next_pause_in_both_views() {
        use super::drawn_ball_position;
        let pitcher_ball = Vec3::new(0.0, 1.5, 11.0);
        let held = Some((pitcher_ball, Vec3::new(0.05, 0.85, -2.8)));
        for view in [CameraView::Plate, CameraView::Side] {
            assert_eq!(
                drawn_ball_position(BallPresentation::Waiting, view, held, None),
                Some(pitcher_ball)
            );
            let coming = BallPresentation::Pitch {
                position: PITCH_RELEASE_POSITION,
                spin: Quat::IDENTITY,
            };
            assert_eq!(
                drawn_ball_position(coming, view, held, None),
                Some(PITCH_RELEASE_POSITION)
            );
        }
    }

    /// Played through the app in Hard: a miss and a pitch let go hide at the glove until the next
    /// pause, with reduced motion too, and the latest swing that can make contact has a ball to meet.
    #[test]
    fn in_the_plate_view_an_unhit_pitch_hides_at_the_glove_until_the_next_pause() {
        use crate::game::pitching::{Difficulty, Location, PitchPlan, PitchType, places_outside};

        let plan = |kind, location| PitchPlan { kind, location };
        let plans = [
            PitchPlan::MIDDLE_FASTBALL,
            plan(
                PitchType::Curveball,
                Location::new(0.5, -1.0).expect("finite"),
            ),
            plan(PitchType::Slider, places_outside(PitchType::Slider)[0]),
        ];
        for plan in plans {
            for reduced_motion in [false, true] {
                for swing in [Swing::None, Swing::TooEarly, Swing::Latest] {
                    let context = format!("{plan:?} {swing:?} reduced motion {reduced_motion}");
                    let settings = PlayerSettings {
                        difficulty: Difficulty::Hard,
                        reduced_motion: Some(reduced_motion),
                        ..PlayerSettings::default()
                    };
                    check_the_end_of_a_pitch(plan, settings, swing, &context);
                }
            }
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Swing {
        None,
        TooEarly,
        Latest,
    }

    fn check_the_end_of_a_pitch(
        plan: crate::game::pitching::PitchPlan,
        settings: PlayerSettings,
        swing: Swing,
        context: &str,
    ) {
        use super::{BallShadow, BallVisual};
        use crate::app::{CATCHER_GLOVE_DEPTH, ContactKind, FigureCues, PitchScript};
        use crate::game::pitch::Pitch;
        use crate::presentation::figures::FiguresPlugin;

        let mut app = build_app();
        app.insert_resource(settings)
            .insert_resource(PitchScript(vec![plan]));
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_plugins(FiguresPlugin)
            .add_systems(Startup, super::spawn_ball_visual)
            .add_systems(
                Update,
                super::animate_ball_visual.after(crate::presentation::figures::FigurePoseSet),
            );
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();
        // Whether the ball is drawn, with its shadow.
        let drawn = |app: &mut App| {
            let world = app.world_mut();
            let mut balls = world.query_filtered::<&Visibility, With<BallVisual>>();
            let ball = *balls.single(world).unwrap() != Visibility::Hidden;
            let mut shadows = world.query_filtered::<&Visibility, With<BallShadow>>();
            let shadow = *shadows.single(world).unwrap() != Visibility::Hidden;
            assert_eq!(ball, shadow, "{context}: the shadow goes with the ball");
            ball
        };
        let state = |app: &App| app.world().resource::<crate::app::Initialization>().state();
        while state(&app) != RoundState::PitchInFlight {
            app.world_mut().run_schedule(FixedUpdate);
            app.update();
        }
        let release = app.world().resource::<RuleClock>().step();
        let pitch = Pitch::new(0, settings.difficulty, plan);
        let swing_at = match swing {
            Swing::None => None,
            Swing::TooEarly => Some(pitch.valid_window().start() - 10),
            Swing::Latest => Some(*pitch.valid_window().end()),
        };
        let mut hidden_frames = 0;
        let mut was_hit = false;
        while state(&app) != RoundState::Ready {
            let since = app.world().resource::<RuleClock>().step() - release;
            if swing_at == Some(since) {
                assert!(drawn(&mut app), "{context}: a ball to swing at");
                app.world_mut().write_message(SwingRequested {
                    fixed_step: release + since,
                    load_started_step: None,
                });
                app.update();
            }
            let hit = app.world().resource::<FigureCues>().contact;
            let hit = hit.is_some_and(|contact| contact.kind == ContactKind::Contact);
            let before_the_glove = pitch.position_at(since).z > CATCHER_GLOVE_DEPTH;
            assert_eq!(
                drawn(&mut app),
                hit || before_the_glove,
                "{context}: step {since}"
            );
            hidden_frames += u32::from(!drawn(&mut app));
            was_hit |= hit;
            app.world_mut().run_schedule(FixedUpdate);
            app.update();
        }
        // In Hard, a swing in time at a pitch outside the zone may hit or miss, at random.
        if plan.location.is_strike() || swing != Swing::Latest {
            assert_eq!(was_hit, swing == Swing::Latest, "{context}");
        }
        assert_eq!(hidden_frames > 10, !was_hit, "{context}: {hidden_frames}");
        assert!(drawn(&mut app), "{context}: back for the next pitch");
    }

    // --- Spec 004 T027: the contact flash plays at the contact point ---

    #[test]
    fn the_contact_flash_plays_where_the_bat_met_the_ball() {
        let mut app = build_app();
        app.init_resource::<PlayerSettings>()
            .init_resource::<super::TimingFeedback>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_systems(Startup, super::spawn_timing_feedback_visuals)
            .add_systems(
                Update,
                (
                    super::trigger_timing_feedback,
                    super::animate_timing_feedback,
                )
                    .chain()
                    .after(GameRulesSet),
            );
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();
        let early = PITCH_IDEAL_CONTACT_STEP - 10;
        for _ in 0..READY_DWELL_STEPS + early {
            app.world_mut().run_schedule(FixedUpdate);
        }
        let fixed_step = app.world().resource::<RuleClock>().step();
        app.world_mut().write_message(SwingRequested {
            fixed_step,
            load_started_step: None,
        });
        app.update();

        let contact = app
            .world()
            .resource::<crate::app::FigureCues>()
            .contact
            .expect("an early swing makes contact");
        // As far out as the bat reaches, about 1 unit (spec 009 research R2).
        assert!(
            contact.point.distance(PITCH_CONTACT_POSITION) > 0.9,
            "out in front"
        );
        let mut flash = app
            .world_mut()
            .query_filtered::<(&Visibility, &Transform), With<super::ContactFlash>>();
        let (visibility, transform) = flash.single(app.world()).unwrap();
        assert_eq!(*visibility, Visibility::Visible);
        let settings = PlayerSettings::default();
        let size =
            super::contact_flash_scale(settings.camera_view, settings.camera_height, contact.point);
        assert!(
            (transform.scale.x - size).abs() < 1e-5,
            "sized for the view"
        );
        let feedback = app.world().resource::<super::TimingFeedback>();
        assert!(
            (feedback.flash_remaining - super::PLATE_VIEW_FLASH_SECONDS).abs() < 1e-5,
            "over as the bat and ball leave"
        );
        assert_eq!(super::contact_flash_time_share(CameraView::Side), 1.0);
        assert_eq!(transform.translation, contact.point);
    }

    /// The plate view's flash frames the bat and ball instead of covering the screen, wherever in
    /// the window any pitch is met (spec 009 research R12).
    #[test]
    fn the_contact_flash_is_one_modest_size_on_the_plate_views_screen() {
        use super::{CONTACT_FLASH_RADIUS, SWEET_SPOT_FLASH_SCALE, contact_flash_scale};
        use crate::app::{meet_contact_step, met_point};
        use crate::platform::persistence::CameraHeight;
        use crate::presentation::plate_view::PlateViewPose;
        use crate::presentation::plate_view::test_view::{BALL_RADIUS, ScreenView};

        let viewport = Vec2::new(1280.0, 720.0);
        let pitches = every_pitch();
        for height in CameraHeight::ALL {
            let pose = PlateViewPose::pitch_shot(height, viewport.x / viewport.y);
            let view = ScreenView::new(&pose, viewport);
            for pitch in &pitches {
                for step in pitch.valid_window() {
                    let at = met_point(pitch, meet_contact_step(pitch, step));
                    let radius =
                        CONTACT_FLASH_RADIUS * contact_flash_scale(CameraView::Plate, height, at);
                    let drawn = view.drawn_height(at, radius);
                    let context = format!("{height:?} {:?} step {step}: {drawn}", pitch.plan());
                    assert!((drawn - 0.109).abs() < 0.002, "{context}");
                    assert!(
                        drawn * SWEET_SPOT_FLASH_SCALE < 0.18,
                        "{context}: sweet spot"
                    );
                    assert!(
                        radius > BALL_RADIUS * 1.2,
                        "{context}: shows round the ball"
                    );
                }
            }
            let at = Vec3::new(0.2, 0.9, -1.5);
            assert_eq!(contact_flash_scale(CameraView::Side, height, at), 1.0);
        }
    }

    // --- Spec 008 T029: a pitch let go replays nothing of the swing before it ---

    #[derive(Resource, Default)]
    struct Heard(Vec<SoundCue>);

    fn listen(mut sounds: MessageReader<super::PlaySound>, mut heard: ResMut<Heard>) {
        heard.0.extend(sounds.read().map(|sound| sound.0));
    }

    #[test]
    fn a_pitch_let_go_replays_no_sound_flash_or_marker_from_the_hit_before_it() {
        let mut app = build_app();
        app.insert_resource(FixedRoundSeed(7));
        app.init_resource::<PlayerSettings>()
            .init_resource::<super::TimingFeedback>()
            .init_resource::<Heard>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_message::<super::PlaySound>()
            .add_systems(
                Startup,
                (
                    super::spawn_timing_feedback_visuals,
                    super::spawn_landing_marker,
                ),
            )
            .add_systems(
                Update,
                (
                    super::emit_sound_cues,
                    listen,
                    super::trigger_timing_feedback,
                    super::update_landing_marker,
                )
                    .chain()
                    .after(GameRulesSet),
            );
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();
        let state = |app: &App| app.world().resource::<crate::app::Initialization>().state();
        let step = |app: &mut App| {
            app.world_mut().run_schedule(FixedUpdate);
            app.update();
        };
        let marker_shown = |app: &mut App| {
            let mut query = app
                .world_mut()
                .query_filtered::<&Visibility, With<LandingMarker>>();
            *query.single(app.world()).unwrap() != Visibility::Hidden
        };
        for _ in 0..READY_DWELL_STEPS + PITCH_IDEAL_CONTACT_STEP {
            step(&mut app);
        }
        let fixed_step = app.world().resource::<RuleClock>().step();
        app.world_mut().write_message(SwingRequested {
            fixed_step,
            load_started_step: None,
        });
        app.update();
        assert!(
            app.world()
                .resource::<super::TimingFeedback>()
                .flash_remaining
                > 0.0,
            "the hit flashes"
        );
        while state(&app) != RoundState::PitchInFlight {
            step(&mut app);
        }
        assert!(app.world().resource::<Heard>().0.contains(&SoundCue::Pitch));

        // The second pitch is let go. Nothing of the first pitch's hit comes back.
        app.world_mut().resource_mut::<Heard>().0.clear();
        app.world_mut()
            .resource_mut::<super::TimingFeedback>()
            .flash_remaining = 0.0;
        let mut results = 0;
        while state(&app) != RoundState::PitchInFlight || results == 0 {
            step(&mut app);
            results += u32::from(state(&app) == RoundState::Result);
            let context = format!("{:?}", state(&app));
            assert!(!marker_shown(&mut app), "{context}: no marker");
            let feedback = app.world().resource::<super::TimingFeedback>();
            assert_eq!(feedback.flash_remaining, 0.0, "{context}: no flash");
        }
        assert_eq!(
            app.world().resource::<Heard>().0,
            [SoundCue::Pitch],
            "only the next pitch makes a sound"
        );
    }
}
