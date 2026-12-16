use bevy::audio::Volume;
use bevy::prelude::*;

use crate::app::{
    BallPresentation, CATCHER_GLOVE_DEPTH, FigureCues, FlightReplay, GameAssets, GameRulesSet,
    Initialization, Outcome, PITCH_CONTACT_POSITION, PITCH_RELEASE_POSITION, PresentationSnapshot,
    RuleClock, SCENE_UNITS_PER_FOOT, SwingLogEntry,
};
use crate::game::ball_flight::CONTACT_ORIGIN_FEET;
use crate::game::hitting::HitType;
use crate::game::pitch::Pitch;
use crate::game::{SwingRequested, state::RoundState};
use crate::platform::persistence::{CameraView, PlayerSettings, SystemMotionPreference};
use crate::presentation::figures::{FigurePoseSet, FigurePoses};
use crate::presentation::plate_view::{PLATE_VIEW_BALL_EXIT_DEPTH, PLATE_VIEW_BALL_RADIUS};
use crate::presentation::theme::{ActiveTheme, TimingKind};

/// Height of the ball's shadow: just above home plate, the highest flat marking on the ground.
const SHADOW_HEIGHT: f32 = 0.035;
/// The ball's radius in scene units in the side view, about 7.5 times a real ball's so it reads
/// from that distant camera; the plate view draws it at `PLATE_VIEW_BALL_RADIUS`.
pub const BALL_RADIUS: f32 = 0.14;
const CONTACT_FLASH_SECONDS: f32 = 0.18;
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
struct ContactFlash;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoundCue {
    Pitch,
    Swing,
    Contact,
    Foul,
    HomeRun,
    /// Plays in place of `Contact` for a sweet spot (contracts/hit-readout.md).
    SweetSpot,
}

impl SoundCue {
    pub const ALL: [SoundCue; 6] = [
        SoundCue::Pitch,
        SoundCue::Swing,
        SoundCue::Contact,
        SoundCue::Foul,
        SoundCue::HomeRun,
        SoundCue::SweetSpot,
    ];

    pub fn asset_path(self) -> &'static str {
        match self {
            SoundCue::Pitch => "audio/pitch.wav",
            SoundCue::Swing => "audio/swing.wav",
            SoundCue::Contact => "audio/contact.wav",
            SoundCue::Foul => "audio/foul.wav",
            SoundCue::HomeRun => "audio/home_run.wav",
            SoundCue::SweetSpot => "audio/sweet_spot.wav",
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
                preview_volume_change,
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
        Mesh3d(meshes.add(Sphere::new(0.55))),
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
    let Some(flash) = ContactFlashSpec::of(&last, reduced_motion) else {
        feedback.flash_remaining = 0.0;
        return;
    };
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

fn animate_timing_feedback(
    time: Res<Time>,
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
            transform.scale = Vec3::splat(flash.scale * feedback.flash_remaining / flash.seconds);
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
    transform.translation = landing_marker_position(landing);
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

/// Scene position of the marker: under the landing point, just above the grass.
pub fn landing_marker_position(landing: Vec3) -> Vec3 {
    let point = flight_scene_position(landing - CONTACT_ORIGIN_FEET);
    Vec3::new(point.x, LANDING_MARKER_HEIGHT, point.z)
}

/// Every result but a miss makes contact and flashes at the plate.
pub fn shows_contact_flash(outcome: Outcome) -> bool {
    outcome != Outcome::Miss
}

/// A drawn part's position and whether it is shown.
type DrawnPart = (&'static mut Transform, &'static mut Visibility);

fn animate_ball_visual(
    ball: Res<BallPresentation>,
    settings: Option<Res<PlayerSettings>>,
    clock: Option<Res<RuleClock>>,
    cues: Option<Res<FigureCues>>,
    figures: Option<Res<FigurePoses>>,
    mut ball_query: Query<DrawnPart, (With<BallVisual>, Without<BallShadow>)>,
    mut shadow_query: Query<DrawnPart, (With<BallShadow>, Without<BallVisual>)>,
) {
    let Ok((mut ball_transform, mut ball_visibility)) = ball_query.single_mut() else {
        return;
    };
    let view = settings.map_or(CameraView::default(), |settings| settings.camera_view);
    let scale = Vec3::splat(ball_scale(view));
    ball_transform.scale = scale;
    let cues = cues.map_or(FigureCues::default(), |cues| *cues);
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
    ball_transform.translation = ball_position;

    if let Ok((mut shadow_transform, mut shadow_visibility)) = shadow_query.single_mut() {
        shadow_visibility.set_if_neq(Visibility::Inherited);
        shadow_transform.translation = Vec3::new(ball_position.x, SHADOW_HEIGHT, ball_position.z);
        shadow_transform.scale = scale;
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
/// not drawn, it carries on along its line out of the bottom of the screen and is then hidden
/// until the next pre-pitch pause (spec 005 research R4). `passed` is the pitch past the plate and
/// the rule steps since its release.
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

/// The ball's (and its shadow's) scale for the chosen view: the plate view's ball is smaller.
pub fn ball_scale(view: CameraView) -> f32 {
    match view {
        CameraView::Side => 1.0,
        CameraView::Plate => PLATE_VIEW_BALL_RADIUS / BALL_RADIUS,
    }
}

/// Where an unhit `pitch` is drawn in the plate view `since_release` rule steps after its release:
/// on along its path, or `None` once it reaches `PLATE_VIEW_BALL_EXIT_DEPTH`, below the screen
/// (spec 005 research R4).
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
    PITCH_CONTACT_POSITION + offset_feet * SCENE_UNITS_PER_FOOT
}

pub(crate) fn emit_sound_cues(
    initialization: Res<Initialization>,
    snapshot: Res<PresentationSnapshot>,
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
        for cue in result_sound_cues(&last) {
            sound_writer.write(PlaySound(*cue));
        }
    }
    tracker.previous_results = results;
}

/// Plays the contact cue at the new level whenever volume changes, so the player hears the step
/// they chose. Muted or 0% plays nothing, because `play_sound_cues` drops silent cues.
pub(crate) fn preview_volume_change(
    settings: Res<PlayerSettings>,
    mut previous: Local<Option<u8>>,
    mut sound_writer: MessageWriter<PlaySound>,
) {
    let volume = settings.volume_percent;
    if previous.is_some_and(|before| before != volume) {
        sound_writer.write(PlaySound(SoundCue::Contact));
    }
    *previous = Some(volume);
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

/// A sweet spot plays its own sound in place of the contact sound (contracts/hit-readout.md).
pub fn result_sound_cues(result: &SwingLogEntry) -> &'static [SoundCue] {
    match (result.outcome, result.sweet_spot) {
        (Outcome::Miss, _) => &[],
        (Outcome::Foul, _) => &[SoundCue::Foul],
        (Outcome::HomeRun, false) => &[SoundCue::Contact, SoundCue::HomeRun],
        (Outcome::HomeRun, true) => &[SoundCue::SweetSpot, SoundCue::HomeRun],
        (Outcome::InPlay, false) => &[SoundCue::Contact],
        (Outcome::InPlay, true) => &[SoundCue::SweetSpot],
    }
}

#[cfg(test)]
mod tests {
    use bevy::audio::PlaybackSettings;
    use bevy::math::Vec3;
    use bevy::prelude::*;

    use super::{
        PlaySound, SoundCue, ball_scene_position, flight_scene_position, play_sound_cues,
        result_sound_cues, shows_contact_flash,
    };
    use crate::app::{
        AssetsReady, BallPresentation, GameAssets, GameRulesSet, Outcome, PITCH_CONTACT_POSITION,
        PITCH_IDEAL_CONTACT_STEP, PITCH_RELEASE_POSITION, READY_DWELL_STEPS, RuleClock,
        SwingLogEntry, build_app,
    };
    use crate::game::hitting::LoadTiming;
    use crate::game::swing::TimingClass;
    use crate::game::{StartRound, SwingRequested};
    use crate::platform::persistence::{CameraView, PlayerSettings};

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
        assert!(cues.contains(&SoundCue::Contact));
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
            sounds: vec![(SoundCue::Contact, Handle::default())],
            ..GameAssets::default()
        });
        app.add_message::<PlaySound>();
        app.add_systems(
            Update,
            (super::preview_volume_change, play_sound_cues).chain(),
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
            &[SoundCue::Foul]
        );
        assert_eq!(
            result_sound_cues(&entry(TimingClass::Late, Outcome::InPlay)),
            &[SoundCue::Contact]
        );
        assert_eq!(
            result_sound_cues(&entry(TimingClass::Ideal, Outcome::HomeRun)),
            &[SoundCue::Contact, SoundCue::HomeRun]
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
        assert_eq!(
            result_sound_cues(&sweet(Outcome::HomeRun)),
            &[SoundCue::SweetSpot, SoundCue::HomeRun]
        );
        assert_eq!(
            result_sound_cues(&sweet(Outcome::InPlay)),
            &[SoundCue::SweetSpot]
        );
        assert_eq!(result_sound_cues(&sweet(Outcome::Foul)), &[SoundCue::Foul]);
        for outcome in [Outcome::InPlay, Outcome::HomeRun] {
            assert!(
                !result_sound_cues(&sweet(outcome)).contains(&SoundCue::Contact),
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
        let size = std::fs::metadata(file(SoundCue::SweetSpot)).unwrap().len();
        assert!(size <= 30 * 1024, "research R9 budget: {size} bytes");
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
        assert!((plate_to_fence - 50.0).abs() < 0.01);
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
        let replay = |index, landing_index| FlightReplay {
            index,
            landing_index,
        };
        assert!(!replay(30, Some(31)).has_landed());
        assert!(replay(31, Some(31)).has_landed());
        assert!(replay(33, Some(31)).has_landed());
        assert!(!replay(500, None).has_landed(), "no hit, no landing");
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

    // --- Spec 005 T008: in the plate view an unhit pitch leaves the bottom of the screen ---

    #[test]
    fn an_unhit_pitch_stays_small_enough_and_leaves_the_bottom_of_the_screen() {
        use super::plate_view_unhit_ball;
        use crate::platform::persistence::CameraHeight;
        use crate::presentation::plate_view::PLATE_VIEW_BALL_RADIUS as BALL_RADIUS;
        use crate::presentation::plate_view::test_view::{PITCH_SHOT_VIEWPORTS, ScreenView};
        use crate::presentation::plate_view::{
            MAX_BALL_SCREEN_FRACTION, PLATE_VIEW_BALL_EXIT_DEPTH, PlateViewPose, pitch_eye,
        };

        let pitch = crate::app::new_pitch(0);
        let exit_step = (0..400)
            .find(|&step| plate_view_unhit_ball(&pitch, step).is_none())
            .expect("the ball reaches the exit depth");
        assert!(
            pitch.position_at(exit_step).z <= PLATE_VIEW_BALL_EXIT_DEPTH
                && pitch.position_at(exit_step - 1).z > PLATE_VIEW_BALL_EXIT_DEPTH
        );
        for viewport in PITCH_SHOT_VIEWPORTS {
            let view = ScreenView::new(
                &PlateViewPose::pitch_shot(CameraHeight::High, viewport.x / viewport.y),
                viewport,
            );
            let mut on_screen_steps = 0;
            for step in 0..exit_step {
                let ball = plate_view_unhit_ball(&pitch, step).unwrap();
                assert_eq!(ball, pitch.position_at(step), "on along the pitch's line");
                assert!(
                    ball.distance(pitch_eye(CameraHeight::High)) > BALL_RADIUS * 4.0,
                    "never at the eye"
                );
                let height = view.drawn_height(ball, BALL_RADIUS);
                let top = view.screen(ball).unwrap().y - height * 0.5;
                if top < 1.0 {
                    on_screen_steps += 1;
                    assert!(
                        height <= MAX_BALL_SCREEN_FRACTION,
                        "{viewport}: drawn {height} of the screen tall at step {step}"
                    );
                }
            }
            assert!(on_screen_steps > 80, "{viewport}: seen most of the way");
            // At the exit depth the ball's top is already below the screen's bottom.
            let exit = pitch.position_at(exit_step);
            let height = view.drawn_height(exit, BALL_RADIUS);
            let top = view.screen(exit).unwrap().y - height * 0.5;
            assert!(top > 1.0, "{viewport}: still on screen at the exit ({top})");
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
        const { assert!(PLATE_VIEW_BALL_RADIUS < BALL_RADIUS * 0.6) };
    }

    #[test]
    fn a_caught_pitch_is_hidden_in_the_plate_view_and_held_in_the_side_view() {
        use super::{drawn_ball_position, plate_view_unhit_ball};
        use crate::game::pitch::Pitch;
        use crate::game::pitching::{Difficulty, Location, PitchPlan, PitchType};

        // An outer pitch: the ball carries on along the pitch thrown, not the middle one.
        let plan = PitchPlan {
            kind: PitchType::FourSeam,
            location: Location::new(-0.5, 0.0).unwrap(),
        };
        let pitch = Pitch::new(1, Difficulty::Starter, plan);
        let held_position = pitch.glove_point();
        assert!(held_position.x < -0.1);
        let caught = BallPresentation::Pitch {
            position: held_position,
            spin: Quat::IDENTITY,
        };
        let pitcher_ball = Vec3::new(0.0, 1.5, 11.0);
        let catcher_ball = Vec3::new(0.05, 0.85, -2.8);
        let held = Some((pitcher_ball, catcher_ball));
        let past_exit = (0..400)
            .find(|&s| plate_view_unhit_ball(&pitch, s).is_none())
            .unwrap();

        assert_eq!(
            drawn_ball_position(
                caught,
                CameraView::Side,
                held,
                Some((pitch, past_exit + 50))
            ),
            Some(catcher_ball),
            "spec 004's hold in the mitt"
        );
        assert_eq!(
            drawn_ball_position(
                caught,
                CameraView::Plate,
                held,
                Some((pitch, past_exit - 2))
            ),
            Some(pitch.position_at(past_exit - 2)),
        );
        for since in [past_exit, past_exit + 1, past_exit + 200] {
            assert_eq!(
                drawn_ball_position(caught, CameraView::Plate, held, Some((pitch, since))),
                None,
                "hidden until the next pause"
            );
        }
        for view in [CameraView::Plate, CameraView::Side] {
            assert_eq!(
                drawn_ball_position(BallPresentation::Waiting, view, held, None),
                Some(pitcher_ball),
                "back in the pitcher's glove at the next pause"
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

    #[test]
    fn in_the_plate_view_a_missed_pitch_flies_on_then_hides_until_the_next_pause() {
        use super::BallVisual;
        use crate::presentation::figures::FiguresPlugin;
        let mut app = build_app();
        app.insert_resource(PlayerSettings::default());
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
                .query_filtered::<(&Transform, &Visibility), With<BallVisual>>();
            let (transform, visibility) = query.single(app.world()).unwrap();
            (transform.translation, *visibility)
        };
        let state = |app: &App| app.world().resource::<crate::app::Initialization>().state();
        while state(&app) != RoundState::PitchInFlight {
            app.world_mut().run_schedule(FixedUpdate);
            app.update();
        }
        // The ball is past the glove before the pitch is let go, so it is followed from the release.
        let mut deepest = f32::INFINITY;
        let mut hidden_frames = 0;
        while state(&app) != RoundState::Ready {
            let (position, visibility) = drawn(&mut app);
            if visibility == Visibility::Hidden {
                hidden_frames += 1;
            } else {
                assert_eq!(hidden_frames, 0, "never shown again once hidden");
                deepest = deepest.min(position.z);
            }
            app.world_mut().run_schedule(FixedUpdate);
            app.update();
        }
        assert!(
            deepest < crate::app::CATCHER_GLOVE_DEPTH - 1.0,
            "carried on past the glove ({deepest})"
        );
        assert!(hidden_frames > 10, "hidden through the rest of the result");
        let (_, visibility) = drawn(&mut app);
        assert_ne!(visibility, Visibility::Hidden, "back for the next pitch");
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
        assert_eq!(transform.translation, contact.point);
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
