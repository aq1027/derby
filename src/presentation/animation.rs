use bevy::audio::Volume;
use bevy::prelude::*;

use crate::app::{
    BallPresentation, GameAssets, GameRulesSet, Initialization, Outcome, PITCH_CONTACT_POSITION,
    PITCH_RELEASE_POSITION, PresentationSnapshot, RuleClock, SCENE_UNITS_PER_FOOT, SwingLogEntry,
};
use crate::game::swing::TimingClass;
use crate::game::{SwingRequested, state::RoundState};
use crate::platform::persistence::PlayerSettings;
use crate::presentation::stadium::StadiumPart;

const SWING_FEEDBACK_STEPS: u64 = 12;
const SHADOW_HEIGHT: f32 = 0.12;
const CONTACT_FLASH_SECONDS: f32 = 0.18;
const RESULT_TEXT_SECONDS: f32 = 1.6;

#[derive(Debug, Default, Resource)]
struct BatterSwing {
    swing_step: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
pub struct BallVisual;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
struct BallShadow;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
struct ContactFlash;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
struct ResultBanner;

#[derive(Debug, Default, Resource)]
struct TimingFeedback {
    flash_remaining: f32,
    banner_remaining: f32,
    color: Color,
    previous_results: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimingFeedbackStyle {
    pub text: &'static str,
    pub color: Color,
    pub shows_contact_flash: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoundCue {
    Pitch,
    Swing,
    Contact,
    Foul,
    HomeRun,
}

impl SoundCue {
    pub const ALL: [SoundCue; 5] = [
        SoundCue::Pitch,
        SoundCue::Swing,
        SoundCue::Contact,
        SoundCue::Foul,
        SoundCue::HomeRun,
    ];

    pub fn asset_path(self) -> &'static str {
        match self {
            SoundCue::Pitch => "audio/pitch.wav",
            SoundCue::Swing => "audio/swing.wav",
            SoundCue::Contact => "audio/contact.wav",
            SoundCue::Foul => "audio/foul.wav",
            SoundCue::HomeRun => "audio/home_run.wav",
        }
    }
}

#[derive(Debug, Clone, Copy, Message)]
pub struct PlaySound(pub SoundCue);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
struct SoundEffect;

#[derive(Debug, Default)]
struct SoundCueTracker {
    previous_state: Option<RoundState>,
    previous_results: usize,
}

pub struct GameplayAnimationPlugin;

impl Plugin for GameplayAnimationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BatterSwing>();
        app.init_resource::<PlayerSettings>();
        app.init_resource::<TimingFeedback>();
        app.add_message::<PlaySound>();
        app.add_systems(Startup, (spawn_ball_visual, spawn_timing_feedback_visuals));
        app.add_systems(
            Update,
            (
                animate_ball_visual,
                animate_batter_swing,
                (trigger_timing_feedback, animate_timing_feedback).chain(),
            )
                .after(GameRulesSet),
        );
        app.add_systems(
            Update,
            (
                emit_sound_cues,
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
        Mesh3d(meshes.add(Sphere::new(0.14))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 1.0, 0.9),
            emissive: LinearRgba::rgb(3.0, 3.0, 2.2),
            ..default()
        })),
        Transform::from_translation(PITCH_RELEASE_POSITION),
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

    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            top: Val::Percent(30.0),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|parent| {
            parent.spawn((
                ResultBanner,
                Text::new(""),
                TextFont {
                    font_size: 56.0.into(),
                    ..default()
                },
                TextColor(Color::NONE),
            ));
        });
}

fn trigger_timing_feedback(
    snapshot: Res<PresentationSnapshot>,
    mut feedback: ResMut<TimingFeedback>,
    mut banner_query: Query<&mut Text, With<ResultBanner>>,
    flash_query: Query<&MeshMaterial3d<StandardMaterial>, With<ContactFlash>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let results = snapshot.results_recorded();
    let has_new_result = results > feedback.previous_results;
    feedback.previous_results = results;
    let Some(last) = snapshot.last_result.filter(|_| has_new_result) else {
        return;
    };

    let style = timing_feedback_style(last.timing, last.outcome);
    feedback.color = style.color;
    feedback.banner_remaining = RESULT_TEXT_SECONDS;
    feedback.flash_remaining = if style.shows_contact_flash {
        CONTACT_FLASH_SECONDS
    } else {
        0.0
    };

    if let Ok(mut text) = banner_query.single_mut() {
        *text = Text::new(format!("{} {} ft", style.text, last.distance_feet));
    }
    if let Ok(material) = flash_query.single()
        && let Some(mut material) = materials.get_mut(&material.0)
    {
        material.base_color = style.color.with_alpha(0.7);
        material.emissive = LinearRgba::from(style.color) * 6.0;
    }
}

fn animate_timing_feedback(
    time: Res<Time>,
    mut feedback: ResMut<TimingFeedback>,
    mut banner_query: Query<&mut TextColor, With<ResultBanner>>,
    mut flash_query: Query<(&mut Visibility, &mut Transform), With<ContactFlash>>,
) {
    let delta = time.delta_secs();
    feedback.flash_remaining = (feedback.flash_remaining - delta).max(0.0);
    feedback.banner_remaining = (feedback.banner_remaining - delta).max(0.0);

    if let Ok(mut color) = banner_query.single_mut() {
        let alpha = (feedback.banner_remaining / RESULT_TEXT_SECONDS * 2.0).min(1.0);
        color.0 = feedback.color.with_alpha(alpha);
    }

    if let Ok((mut visibility, mut transform)) = flash_query.single_mut() {
        if feedback.flash_remaining > 0.0 {
            *visibility = Visibility::Visible;
            transform.scale = Vec3::splat(feedback.flash_remaining / CONTACT_FLASH_SECONDS);
        } else {
            *visibility = Visibility::Hidden;
        }
    }
}

pub fn timing_feedback_style(timing: TimingClass, outcome: Outcome) -> TimingFeedbackStyle {
    let (text, color, shows_contact_flash) = match (timing, outcome) {
        (_, Outcome::HomeRun) => ("HOME RUN!", Color::srgb(1.0, 0.82, 0.2), true),
        (TimingClass::Ideal, _) => ("IDEAL", Color::srgb(0.35, 0.95, 0.45), true),
        (TimingClass::Early, _) => ("EARLY", Color::srgb(0.4, 0.75, 1.0), true),
        (TimingClass::Late, _) => ("LATE", Color::srgb(1.0, 0.6, 0.25), true),
        (TimingClass::Foul, _) => ("FOUL", Color::srgb(0.85, 0.85, 0.85), true),
        (TimingClass::Miss, _) => ("MISS", Color::srgb(1.0, 0.3, 0.3), false),
    };

    TimingFeedbackStyle {
        text,
        color,
        shows_contact_flash,
    }
}

fn animate_ball_visual(
    ball: Res<BallPresentation>,
    mut ball_query: Query<&mut Transform, (With<BallVisual>, Without<BallShadow>)>,
    mut shadow_query: Query<&mut Transform, (With<BallShadow>, Without<BallVisual>)>,
) {
    let mut ball_transform = match ball_query.single_mut() {
        Ok(transform) => transform,
        Err(_) => return,
    };
    let ball_position = ball_scene_position(*ball);
    ball_transform.translation = ball_position;

    if let Ok(mut shadow_transform) = shadow_query.single_mut() {
        shadow_transform.translation = Vec3::new(ball_position.x, SHADOW_HEIGHT, ball_position.z);
    }
}

pub fn ball_scene_position(ball: BallPresentation) -> Vec3 {
    match ball {
        BallPresentation::Waiting => PITCH_RELEASE_POSITION,
        BallPresentation::Pitch { position } => position,
        BallPresentation::Flight { offset_feet } => flight_scene_position(offset_feet),
    }
}

pub fn flight_scene_position(offset_feet: Vec3) -> Vec3 {
    PITCH_CONTACT_POSITION + offset_feet * SCENE_UNITS_PER_FOOT
}

fn animate_batter_swing(
    clock: Res<RuleClock>,
    mut batter: ResMut<BatterSwing>,
    mut swing_events: MessageReader<SwingRequested>,
    mut stadium_query: Query<(&StadiumPart, &mut Transform)>,
) {
    for swing in swing_events.read() {
        batter.swing_step = Some(swing.fixed_step);
    }
    let now = clock.step();

    for (stadium_part, mut transform) in &mut stadium_query {
        if *stadium_part != StadiumPart::Batter {
            continue;
        }

        let is_swinging = batter.swing_step.is_some_and(|swing_step| {
            now >= swing_step && now - swing_step <= SWING_FEEDBACK_STEPS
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

fn emit_sound_cues(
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

pub fn result_sound_cues(result: &SwingLogEntry) -> &'static [SoundCue] {
    match result.outcome {
        Outcome::Miss => &[],
        Outcome::Foul => &[SoundCue::Foul],
        Outcome::HomeRun => &[SoundCue::Contact, SoundCue::HomeRun],
        Outcome::InPlay => &[SoundCue::Contact],
    }
}

#[cfg(test)]
mod tests {
    use bevy::audio::PlaybackSettings;
    use bevy::math::Vec3;
    use bevy::prelude::*;

    use super::{
        PlaySound, SoundCue, ball_scene_position, flight_scene_position, play_sound_cues,
        result_sound_cues, timing_feedback_style,
    };
    use crate::app::{
        AssetsReady, BallPresentation, GameAssets, GameRulesSet, Outcome, PITCH_CONTACT_POSITION,
        PITCH_IDEAL_CONTACT_STEP, PITCH_RELEASE_POSITION, READY_DWELL_STEPS, RuleClock,
        SwingLogEntry, build_app,
    };
    use crate::game::swing::TimingClass;
    use crate::game::{StartRound, SwingRequested};
    use crate::platform::persistence::PlayerSettings;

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
        app.world_mut().write_message(SwingRequested { fixed_step });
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
    fn each_timing_class_has_distinct_feedback_text() {
        let classes = [
            (TimingClass::Early, Outcome::InPlay),
            (TimingClass::Ideal, Outcome::InPlay),
            (TimingClass::Late, Outcome::InPlay),
            (TimingClass::Foul, Outcome::Foul),
            (TimingClass::Miss, Outcome::Miss),
        ];
        let mut texts: Vec<_> = classes
            .iter()
            .map(|(timing, outcome)| timing_feedback_style(*timing, *outcome).text)
            .collect();
        texts.push(timing_feedback_style(TimingClass::Ideal, Outcome::HomeRun).text);
        texts.sort_unstable();
        texts.dedup();

        assert_eq!(texts.len(), classes.len() + 1);
        assert!(!timing_feedback_style(TimingClass::Miss, Outcome::Miss).shows_contact_flash);
        assert!(timing_feedback_style(TimingClass::Late, Outcome::InPlay).shows_contact_flash);
    }

    #[test]
    fn result_sounds_distinguish_contact_foul_home_run_and_miss() {
        let entry = |timing, outcome| SwingLogEntry {
            pitch_number: 1,
            timing,
            outcome,
            distance_feet: 0,
            points: 0,
            contact_offset: 0,
            swung: true,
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

    #[test]
    fn ball_pose_follows_rule_owned_presentation() {
        assert_eq!(
            ball_scene_position(BallPresentation::Waiting),
            PITCH_RELEASE_POSITION
        );
        let pitched = Vec3::new(0.0, 1.5, 9.0);
        assert_eq!(
            ball_scene_position(BallPresentation::Pitch { position: pitched }),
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
}
