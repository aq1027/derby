use bevy::asset::{AssetMetaCheck, RecursiveDependencyLoadState};
use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy::time::Fixed;

use crate::game::{
    CoreGamePlugin, PauseRequested, PitchResolved, RestartRound, ReturnToTitle, StartRound,
    SuspendRequested, SwingRequested,
    ball_flight::{CONTACT_ORIGIN_FEET, simulate_flight},
    hitting::{FieldZone, HitType, LoadState, LoadTiming, mix64},
    pitch::Pitch,
    state::{Round, RoundState},
    swing::{SwingResult, TimingClass},
};
use crate::platform::persistence::{LocalBest, LocalRecord, PersistencePlugin};
use crate::presentation::{
    animation::{GameplayAnimationPlugin, SoundCue},
    camera::GameplayCameraPlugin,
    figures::FiguresPlugin,
    input::GameplayInputPlugin,
    stadium::StadiumPlugin,
    theme::{FontFace, GameFonts},
    ui::GameplayUiPlugin,
};

pub const FIXED_UPDATE_HZ: f64 = 120.0;

#[derive(Resource, Debug, PartialEq, Eq)]
pub struct Initialization {
    state: RoundState,
}

impl Default for Initialization {
    fn default() -> Self {
        Self {
            state: RoundState::Loading,
        }
    }
}

impl Initialization {
    pub fn state(&self) -> RoundState {
        self.state
    }
}

/// What a resolved pitch amounted to; derived from `SwingResult`, never stored by the rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Outcome {
    InPlay,
    HomeRun,
    Foul,
    Miss,
}

impl Outcome {
    pub fn of(result: &SwingResult) -> Self {
        if result.is_home_run() {
            Outcome::HomeRun
        } else if result.timing_class() == TimingClass::Miss {
            Outcome::Miss
        } else if result.fair() {
            Outcome::InPlay
        } else {
            // Window-start contact, or any ball that lands or leaves the field foul.
            Outcome::Foul
        }
    }
}

/// One resolved pitch of the current round, as shown in the results table and timing meter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwingLogEntry {
    pub pitch_number: u32,
    pub timing: TimingClass,
    pub outcome: Outcome,
    pub distance_feet: u32,
    pub points: u32,
    pub contact_offset: i64,
    /// `false` when the pitch window expired without a swing.
    pub swung: bool,
    /// `None` for a miss or no-swing.
    pub hit_type: Option<HitType>,
    /// `None` for a miss, no-swing, or foul.
    pub zone: Option<FieldZone>,
    pub load_timing: LoadTiming,
    pub sweet_spot: bool,
    /// First ground contact in the flight frame (feet), for the landing marker.
    pub landing: Option<Vec3>,
}

impl SwingLogEntry {
    fn new(pitch_number: u32, result: &SwingResult, swung: bool) -> Self {
        Self {
            pitch_number,
            timing: result.timing_class(),
            outcome: Outcome::of(result),
            distance_feet: result.distance().value().round() as u32,
            points: result.points(),
            contact_offset: result.contact_offset(),
            swung,
            hit_type: result.hit_type(),
            zone: result.zone(),
            load_timing: result.load_timing(),
            sweet_spot: result.sweet_spot(),
            landing: result.landing(),
        }
    }
}

/// Rule-owned values for presentation; UI code never recalculates them.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct PresentationSnapshot {
    /// The pitch being played or just played (1-10); 0 outside a round.
    pub pitch_number: u32,
    pub swing_limit: u32,
    pub score: u32,
    pub home_runs: u32,
    pub longest_hit_feet: u32,
    pub last_result: Option<SwingLogEntry>,
    pub swing_log: Vec<SwingLogEntry>,
    pub is_new_local_record: bool,
    pub local_best_score: Option<u32>,
}

impl Default for PresentationSnapshot {
    fn default() -> Self {
        Self {
            pitch_number: 0,
            swing_limit: Round::SWING_LIMIT,
            score: 0,
            home_runs: 0,
            longest_hit_feet: 0,
            last_result: None,
            swing_log: Vec::new(),
            is_new_local_record: false,
            local_best_score: None,
        }
    }
}

impl PresentationSnapshot {
    /// Results recorded this round; increases by one per resolved pitch.
    pub fn results_recorded(&self) -> usize {
        self.swing_log.len()
    }
}

/// Pitch shown to the player: the upcoming or in-flight pitch before a result, the resolved pitch
/// after it, and whichever applied when the round was paused.
pub fn pitch_number(state: RoundState, paused_from: Option<RoundState>, swings_taken: u32) -> u32 {
    match state {
        RoundState::Ready | RoundState::PitchInFlight => swings_taken + 1,
        RoundState::Result | RoundState::Complete => swings_taken,
        RoundState::Paused => match paused_from {
            Some(previous) if previous != RoundState::Paused => {
                pitch_number(previous, None, swings_taken)
            }
            _ => swings_taken,
        },
        RoundState::Loading | RoundState::Title | RoundState::LoadFailure => 0,
    }
}

/// Rule-owned fixed-step clock; it only advances during active play so pause freezes rules,
/// input timestamps, and animation together.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct RuleClock {
    step: u64,
}

impl RuleClock {
    pub fn step(&self) -> u64 {
        self.step
    }
}

/// Rule-owned ball pose for presentation: pitch positions are in scene units, flight
/// offsets are in feet relative to the contact point.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub enum BallPresentation {
    #[default]
    Waiting,
    Pitch {
        position: Vec3,
    },
    Flight {
        offset_feet: Vec3,
    },
}

/// Whether an accepted swing met the ball (data-model.md `ContactCue`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ContactKind {
    Contact,
    Miss,
}

/// The current pitch's resolved swing, for the figures: when, where the ball was (scene units),
/// and whether it was hit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContactCue {
    pub step: u64,
    pub point: Vec3,
    pub kind: ContactKind,
}

/// Read-only timing cues for the figures, published after the rules run each step (research
/// R10). Pausing the game freezes the rule clock, so these stay put while paused.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct FigureCues {
    /// Rule step the current pre-pitch pause began; `None` outside a round.
    pub pause_started_step: Option<u64>,
    /// `pause_started_step + READY_DWELL_STEPS`: the step the rules launch the pitch.
    pub release_step: Option<u64>,
    /// The current pitch's resolved swing; cleared at each new pre-pitch pause.
    pub contact: Option<ContactCue>,
}

/// Seed of the current round's hitting randomness; the rules derive each pitch's stream from it.
/// Chosen by the app on start and restart, never shown to the player.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RoundSeed(pub u64);

/// Test hook: when present, every round uses this seed instead of a time-mixed one.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct FixedRoundSeed(pub u64);

#[derive(Resource, Debug)]
struct GameplaySession {
    round: Round,
    round_seed: RoundSeed,
    /// Rounds started or restarted this session; mixed into the seed so two never share one.
    rounds_seeded: u64,
    created_at: Instant,
    next_pitch_id: u64,
    record_submitted: bool,
    pitch: Option<Pitch>,
    launch_step: u64,
    phase_started_step: u64,
    result_dwell_steps: u64,
    flight_path: Vec<Vec3>,
    flight_elapsed_steps: u64,
    /// Invariant: one entry per result recorded in `round`; cleared whenever the round resets.
    swing_log: Vec<SwingLogEntry>,
    /// Rule step the current pre-pitch pause began; `None` outside a round.
    pause_started_step: Option<u64>,
    /// The current pitch's resolved swing, if any.
    contact: Option<ContactCue>,
}

impl Default for GameplaySession {
    fn default() -> Self {
        Self {
            round: Round::new(),
            round_seed: RoundSeed::default(),
            rounds_seeded: 0,
            created_at: Instant::now(),
            next_pitch_id: 1,
            record_submitted: false,
            pitch: None,
            launch_step: 0,
            phase_started_step: 0,
            result_dwell_steps: 0,
            flight_path: Vec::new(),
            flight_elapsed_steps: 0,
            swing_log: Vec::new(),
            pause_started_step: None,
            contact: None,
        }
    }
}

impl GameplaySession {
    fn begin_phase(&mut self, step: u64) {
        self.phase_started_step = step;
    }

    /// Chooses the seed for a round that is starting or restarting.
    fn choose_round_seed(&mut self, fixed: Option<&FixedRoundSeed>) {
        self.rounds_seeded += 1;
        self.round_seed = match fixed {
            Some(fixed) => RoundSeed(fixed.0),
            None => {
                let elapsed_nanos = self.created_at.elapsed().as_nanos() as u64;
                // mix64 is a bijection, so distinct round counts give distinct seeds for one time.
                RoundSeed(mix64(
                    elapsed_nanos ^ mix64(self.rounds_seeded.wrapping_mul(0x9E37_79B9_7F4A_7C15)),
                ))
            }
        };
    }

    /// Clears the ball after a round starts, restarts, ends, or a result's dwell ends. Called after
    /// the round's state has changed, so a new pre-pitch pause starts here when it is `Ready`.
    fn clear_ball(&mut self, step: u64, ball: &mut BallPresentation) {
        self.pause_started_step = (self.round.state() == RoundState::Ready).then_some(step);
        self.contact = None;
        self.pitch = None;
        self.flight_path.clear();
        self.flight_elapsed_steps = 0;
        self.begin_phase(step);
        *ball = BallPresentation::Waiting;
    }
}

/// Rule-application systems; input and UI actions run before this set each frame.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GameRulesSet;

#[derive(Debug, Clone, Copy, Message)]
pub struct AssetsReady;

#[derive(Debug, Clone, Copy, Message)]
pub struct AssetsFailed;

#[derive(Debug, Clone, Copy, Message)]
pub struct RetryLoading;

pub fn build_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, CoreGamePlugin));
    configure_shared_app(&mut app);
    app
}

pub fn build_render_app() -> App {
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Derby".to_owned(),
                    fit_canvas_to_parent: true,
                    ..default()
                }),
                ..default()
            })
            .set(AssetPlugin {
                // Bundled assets ship without `.meta` files; skip the per-asset 404 probes.
                meta_check: AssetMetaCheck::Never,
                ..default()
            }),
        CoreGamePlugin,
    ));
    configure_shared_app(&mut app);
    app.add_plugins((
        PersistencePlugin,
        GameAssetsPlugin,
        StadiumPlugin,
        GameplayCameraPlugin,
        FiguresPlugin,
        GameplayAnimationPlugin,
        GameplayInputPlugin,
        GameplayUiPlugin,
    ));
    app
}

fn configure_shared_app(app: &mut App) {
    app.init_resource::<Initialization>();
    app.init_resource::<GameplaySession>();
    app.init_resource::<PresentationSnapshot>();
    app.init_resource::<RuleClock>();
    app.init_resource::<BallPresentation>();
    app.init_resource::<FigureCues>();
    app.init_resource::<LocalBest>();
    app.add_message::<AssetsReady>();
    app.add_message::<AssetsFailed>();
    app.add_message::<RetryLoading>();
    app.add_systems(Startup, configure_fixed_step);
    app.add_systems(
        FixedUpdate,
        (advance_rules, synchronize_snapshot, publish_figure_cues).chain(),
    );
    app.add_systems(
        Update,
        (
            apply_asset_loading_result,
            apply_start_round_requests,
            apply_pause_requests,
            apply_restart_requests,
            apply_return_to_title_requests,
            resolve_swing_requests,
            synchronize_snapshot,
            publish_figure_cues,
        )
            .chain()
            .in_set(GameRulesSet),
    );
    crate::platform::visibility::add_visibility_systems(app);
}

/// Preloaded presentation assets; their real load state gates `Loading -> Title`.
#[derive(Resource, Debug, Default)]
pub struct GameAssets {
    pub sounds: Vec<(SoundCue, Handle<AudioSource>)>,
    /// Bundled typefaces; loaded before Title so a theme switch never waits on the network.
    pub fonts: Vec<(FontFace, Handle<Font>)>,
}

impl GameAssets {
    pub fn sound(&self, cue: SoundCue) -> Option<Handle<AudioSource>> {
        self.sounds
            .iter()
            .find(|(candidate, _)| *candidate == cue)
            .map(|(_, handle)| handle.clone())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetLoadOutcome {
    Pending,
    Ready,
    Failed,
}

pub fn combine_load_states(
    states: impl IntoIterator<Item = RecursiveDependencyLoadState>,
) -> AssetLoadOutcome {
    let mut outcome = AssetLoadOutcome::Ready;
    for state in states {
        match state {
            RecursiveDependencyLoadState::Failed(_) => return AssetLoadOutcome::Failed,
            RecursiveDependencyLoadState::Loaded => {}
            _ => outcome = AssetLoadOutcome::Pending,
        }
    }
    outcome
}

struct GameAssetsPlugin;

impl Plugin for GameAssetsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GameAssets>();
        app.init_resource::<GameFonts>();
        app.add_systems(Startup, load_game_assets);
        app.add_systems(
            Update,
            track_game_asset_loading.before(apply_asset_loading_result),
        );
    }
}

fn load_game_assets(asset_server: Res<AssetServer>, mut assets: ResMut<GameAssets>) {
    assets.sounds = SoundCue::ALL
        .iter()
        .map(|cue| (*cue, asset_server.load(cue.asset_path())))
        .collect();
    assets.fonts = bundled_font_paths()
        .map(|(face, path)| (face, asset_server.load(path)))
        .collect();
}

fn bundled_font_paths() -> impl Iterator<Item = (FontFace, &'static str)> {
    FontFace::BUNDLED
        .into_iter()
        .filter_map(|face| face.asset_path().map(|path| (face, path)))
}

fn track_game_asset_loading(
    initialization: Res<Initialization>,
    asset_server: Res<AssetServer>,
    assets: Res<GameAssets>,
    mut retry_requests: MessageReader<RetryLoading>,
    mut fonts: ResMut<GameFonts>,
    mut ready_writer: MessageWriter<AssetsReady>,
    mut failed_writer: MessageWriter<AssetsFailed>,
) {
    if retry_requests.read().next().is_some() {
        // Loading a failed path again re-requests it from the asset source.
        for (cue, _) in &assets.sounds {
            let _: Handle<AudioSource> = asset_server.load(cue.asset_path());
        }
        for (_, path) in bundled_font_paths() {
            let _: Handle<Font> = asset_server.load(path);
        }
        return;
    }

    if initialization.state() != RoundState::Loading || assets.sounds.is_empty() {
        return;
    }

    let sound_states = assets
        .sounds
        .iter()
        .map(|(_, handle)| asset_server.recursive_dependency_load_state(handle));
    let font_states = assets
        .fonts
        .iter()
        .map(|(_, handle)| asset_server.recursive_dependency_load_state(handle));
    match combine_load_states(sound_states.chain(font_states)) {
        AssetLoadOutcome::Ready => {
            // Filled once every face is loaded; the change restyles all text in place.
            *fonts = GameFonts::from_handles(&assets.fonts);
            ready_writer.write(AssetsReady);
        }
        AssetLoadOutcome::Failed => {
            failed_writer.write(AssetsFailed);
        }
        AssetLoadOutcome::Pending => {}
    }
}

fn configure_fixed_step(mut fixed_time: ResMut<Time<Fixed>>) {
    fixed_time.set_timestep_hz(FIXED_UPDATE_HZ);
}

/// Pitch timing in fixed steps after launch; the pitch visual reaches the plate at the ideal step.
pub const PITCH_IDEAL_CONTACT_STEP: u64 = 72;
pub const PITCH_WINDOW_START: u64 = 57;
pub const PITCH_WINDOW_END: u64 = 87;
/// The pre-pitch pause: a 0.25 s set and the pitcher's fixed 1.0 s windup, released at the launch
/// (spec 004 research R3; was 90).
pub const READY_DWELL_STEPS: u64 = 150;
pub const RESULT_LINGER_STEPS: u64 = 90;
/// Simulated flight steps shown per rule step so long flights resolve within a short dwell.
pub const FLIGHT_PLAYBACK_RATE: u64 = 3;
/// One scale for regulation field dimensions and rule-owned flight distances.
pub const SCENE_UNITS_PER_FOOT: f32 = 50.0 / crate::game::ball_flight::DEFAULT_FENCE_DISTANCE_FEET;
/// Lengthened from the regulation 60.5 feet so the pitch stays readable in the wider camera view.
pub const PITCHING_DISTANCE_FEET: f32 = 75.0;
pub const PITCH_RELEASE_POSITION: Vec3 = Vec3::new(
    0.0,
    2.0,
    PITCH_CONTACT_POSITION.z + PITCHING_DISTANCE_FEET * SCENE_UNITS_PER_FOOT,
);
pub const PITCH_CONTACT_POSITION: Vec3 = Vec3::new(0.0, 1.1, -0.2);

/// The round's pitch: the same constant path every time, released at `PITCH_RELEASE_POSITION`.
pub fn new_pitch(id: u64) -> Pitch {
    let seconds_to_plate = PITCH_IDEAL_CONTACT_STEP as f32 / FIXED_UPDATE_HZ as f32;
    let velocity = (PITCH_CONTACT_POSITION - PITCH_RELEASE_POSITION) / seconds_to_plate;
    Pitch::new(
        id,
        PITCH_RELEASE_POSITION,
        velocity,
        PITCH_IDEAL_CONTACT_STEP,
        PITCH_WINDOW_START..=PITCH_WINDOW_END,
    )
    .expect("constant pitch parameters are valid")
}

fn advance_rules(
    mut clock: ResMut<RuleClock>,
    mut initialization: ResMut<Initialization>,
    mut session: ResMut<GameplaySession>,
    mut ball: ResMut<BallPresentation>,
    mut pitch_resolved: MessageWriter<PitchResolved>,
) {
    let state = session.round.state();
    if !matches!(
        state,
        RoundState::Ready | RoundState::PitchInFlight | RoundState::Result
    ) {
        return;
    }

    clock.step += 1;
    let step = clock.step;
    let phase_elapsed = step.saturating_sub(session.phase_started_step);

    match state {
        RoundState::Ready if phase_elapsed >= READY_DWELL_STEPS => {
            let pitch_id = session.next_pitch_id;
            if session.round.set_active_pitch(pitch_id) {
                session.next_pitch_id += 1;
                session.pitch = Some(new_pitch(pitch_id));
                session.launch_step = step;
                session.begin_phase(step);
                *ball = BallPresentation::Pitch {
                    position: PITCH_RELEASE_POSITION,
                };
                initialization.state = session.round.state();
            }
        }
        RoundState::PitchInFlight => {
            let Some(pitch) = session.pitch.as_mut() else {
                return;
            };
            pitch.advance();
            *ball = BallPresentation::Pitch {
                position: pitch.position_at(pitch.elapsed_steps()),
            };
            if pitch.is_expired() {
                let elapsed = pitch.elapsed_steps();
                let miss = SwingResult::resolve(
                    u64::from(session.round.swings_taken()) + 1,
                    elapsed,
                    PITCH_IDEAL_CONTACT_STEP,
                    PITCH_WINDOW_START..=PITCH_WINDOW_END,
                    session.round_seed.0,
                );
                record_result(
                    &mut session,
                    &mut initialization,
                    &mut ball,
                    &mut pitch_resolved,
                    miss,
                    false,
                    step,
                );
            }
        }
        RoundState::Result => {
            if !session.flight_path.is_empty() {
                session.flight_elapsed_steps += 1;
                let index = (session.flight_elapsed_steps * FLIGHT_PLAYBACK_RATE) as usize;
                let point = session.flight_path[index.min(session.flight_path.len() - 1)];
                *ball = BallPresentation::Flight {
                    offset_feet: point - CONTACT_ORIGIN_FEET,
                };
            }
            if phase_elapsed >= session.result_dwell_steps && session.round.advance_after_result() {
                session.clear_ball(step, &mut ball);
                initialization.state = session.round.state();
            }
        }
        _ => {}
    }
}

fn record_result(
    session: &mut GameplaySession,
    initialization: &mut Initialization,
    ball: &mut BallPresentation,
    pitch_resolved: &mut MessageWriter<PitchResolved>,
    result: SwingResult,
    swung: bool,
    step: u64,
) -> bool {
    let Some(pitch_id) = session.round.active_pitch() else {
        return false;
    };
    // The same launch the rules flew, so the replayed ball lands where it was scored.
    let flight_path = simulate_flight(&result.launch())
        .map(|flight| flight.path)
        .unwrap_or_default();
    if !session.round.record_result(result) {
        return false;
    }
    let pitch_number = session.round.swings_taken();
    session
        .swing_log
        .push(SwingLogEntry::new(pitch_number, &result, swung));

    session.pitch = None;
    session.result_dwell_steps =
        flight_path.len() as u64 / FLIGHT_PLAYBACK_RATE + RESULT_LINGER_STEPS;
    session.flight_path = flight_path;
    session.flight_elapsed_steps = 0;
    session.begin_phase(step);
    if session.flight_path.is_empty() {
        *ball = BallPresentation::Waiting;
    }
    pitch_resolved.write(PitchResolved { pitch_id });
    initialization.state = session.round.state();
    true
}

fn apply_asset_loading_result(
    mut initialization: ResMut<Initialization>,
    mut session: ResMut<GameplaySession>,
    mut assets_ready: MessageReader<AssetsReady>,
    mut assets_failed: MessageReader<AssetsFailed>,
    mut retry_requests: MessageReader<RetryLoading>,
) {
    if retry_requests.read().next().is_some() && initialization.state == RoundState::LoadFailure {
        initialization.state = RoundState::Loading;
    }

    if initialization.state != RoundState::Loading {
        assets_failed.clear();
        assets_ready.clear();
        return;
    }

    if assets_failed.read().next().is_some() {
        assets_ready.clear();
        initialization.state = RoundState::LoadFailure;
        return;
    }

    if assets_ready.read().next().is_some() {
        initialization.state = RoundState::Title;
        session.round.abandon();
        session.swing_log.clear();
    }
}

fn apply_start_round_requests(
    clock: Res<RuleClock>,
    fixed_seed: Option<Res<FixedRoundSeed>>,
    mut initialization: ResMut<Initialization>,
    mut session: ResMut<GameplaySession>,
    mut ball: ResMut<BallPresentation>,
    mut start_round_requests: MessageReader<StartRound>,
) {
    if start_round_requests.read().next().is_none() {
        return;
    }

    if matches!(
        initialization.state,
        RoundState::Title | RoundState::Complete
    ) && session.round.start()
    {
        session.choose_round_seed(fixed_seed.as_deref());
        session.swing_log.clear();
        session.clear_ball(clock.step, &mut ball);
        initialization.state = session.round.state();
    }
}

fn apply_pause_requests(
    mut initialization: ResMut<Initialization>,
    mut session: ResMut<GameplaySession>,
    mut pause_requests: MessageReader<PauseRequested>,
    mut suspend_requests: MessageReader<SuspendRequested>,
) {
    let suspend = suspend_requests.read().next().is_some();
    let toggle = pause_requests.read().next().is_some();
    let changed = if suspend {
        session.round.pause()
    } else if toggle {
        if session.round.state() == RoundState::Paused {
            session.round.resume()
        } else {
            session.round.pause()
        }
    } else {
        false
    };
    if changed {
        initialization.state = session.round.state();
    }
}

fn apply_restart_requests(
    clock: Res<RuleClock>,
    fixed_seed: Option<Res<FixedRoundSeed>>,
    mut initialization: ResMut<Initialization>,
    mut session: ResMut<GameplaySession>,
    mut ball: ResMut<BallPresentation>,
    mut restart_requests: MessageReader<RestartRound>,
) {
    if restart_requests.read().next().is_none() {
        return;
    }

    if session.round.restart() {
        session.choose_round_seed(fixed_seed.as_deref());
        session.swing_log.clear();
        session.clear_ball(clock.step, &mut ball);
        initialization.state = session.round.state();
    }
}

fn apply_return_to_title_requests(
    clock: Res<RuleClock>,
    mut initialization: ResMut<Initialization>,
    mut session: ResMut<GameplaySession>,
    mut ball: ResMut<BallPresentation>,
    mut title_requests: MessageReader<ReturnToTitle>,
) {
    if title_requests.read().next().is_none() {
        return;
    }

    if matches!(
        session.round.state(),
        RoundState::Paused | RoundState::Complete
    ) && session.round.abandon()
    {
        session.swing_log.clear();
        session.clear_ball(clock.step, &mut ball);
        initialization.state = session.round.state();
    }
}

fn resolve_swing_requests(
    clock: Res<RuleClock>,
    mut initialization: ResMut<Initialization>,
    mut session: ResMut<GameplaySession>,
    mut ball: ResMut<BallPresentation>,
    mut swing_requests: MessageReader<SwingRequested>,
    mut pitch_resolved: MessageWriter<PitchResolved>,
) {
    if session.round.state() != RoundState::PitchInFlight {
        swing_requests.clear();
        return;
    }

    for swing in swing_requests.read() {
        let launch_step = session.launch_step;
        let pitch_number = u64::from(session.round.swings_taken()) + 1;
        let seed = session.round_seed.0;
        let Some(pitch) = session.pitch.as_mut() else {
            break;
        };
        if pitch.has_been_swung() {
            break;
        }
        let contact_step = swing.fixed_step.saturating_sub(launch_step);
        // Out-of-window swings are not recorded on the pitch but still resolve as a single Miss.
        pitch.try_swing(contact_step);
        // The load is timed on the rule clock, so it may have started before the pitch.
        let load = LoadState::at(swing.fixed_step, swing.valid_load_start());
        let result = SwingResult::resolve_loaded(
            pitch_number,
            contact_step,
            load,
            pitch.ideal_contact_step(),
            pitch.valid_window().clone(),
            seed,
        );
        if record_result(
            &mut session,
            &mut initialization,
            &mut ball,
            &mut pitch_resolved,
            result,
            true,
            clock.step,
        ) {
            break;
        }
    }
    swing_requests.clear();
}

/// Copies the figures' cues out of the session after the rules have run (research R10).
fn publish_figure_cues(session: Res<GameplaySession>, mut cues: ResMut<FigureCues>) {
    let published = FigureCues {
        pause_started_step: session.pause_started_step,
        release_step: session
            .pause_started_step
            .map(|started| started + READY_DWELL_STEPS),
        contact: session.contact,
    };
    cues.set_if_neq(published);
}

fn synchronize_snapshot(
    mut snapshot: ResMut<PresentationSnapshot>,
    mut session: ResMut<GameplaySession>,
    mut local_best: ResMut<LocalBest>,
) {
    snapshot.pitch_number = pitch_number(
        session.round.state(),
        session.round.paused_from(),
        session.round.swings_taken(),
    );
    snapshot.swing_limit = session.round.swing_limit();
    snapshot.score = session.round.score();
    snapshot.home_runs = session.round.home_runs();
    snapshot.longest_hit_feet = session.round.longest_hit().value().round() as u32;
    if snapshot.swing_log != session.swing_log {
        snapshot.swing_log.clone_from(&session.swing_log);
    }
    snapshot.last_result = session.swing_log.last().copied();

    let is_complete = matches!(session.round.state(), RoundState::Complete);
    // Only a completed round is eligible, and it is judged exactly once.
    if !is_complete {
        session.record_submitted = false;
        snapshot.is_new_local_record = false;
    } else if !session.record_submitted {
        session.record_submitted = true;
        snapshot.is_new_local_record = LocalRecord::new(
            snapshot.score,
            snapshot.home_runs,
            session.round.longest_hit().value(),
        )
        .is_some_and(|candidate| local_best.submit(candidate));
    }
    let best_score = local_best.record().map(|record| record.score);
    if snapshot.local_best_score != best_score {
        snapshot.local_best_score = best_score;
    }
}

#[cfg(test)]
mod tests {
    use bevy::asset::RecursiveDependencyLoadState;

    use bevy::app::{App, FixedUpdate};

    use super::{
        AssetLoadOutcome, AssetsFailed, AssetsReady, FigureCues, FixedRoundSeed, GameplaySession,
        Initialization, Outcome, PITCH_IDEAL_CONTACT_STEP, PITCH_WINDOW_END, PresentationSnapshot,
        READY_DWELL_STEPS, RetryLoading, RoundSeed, RuleClock, StartRound, SwingLogEntry,
        build_app, combine_load_states, pitch_number,
    };
    use crate::game::hitting::{FieldZone, LoadTiming};
    use crate::game::state::RoundState;
    use crate::game::swing::{SwingResult, TimingClass};
    use crate::game::{PauseRequested, RestartRound, ReturnToTitle, SwingRequested};

    fn state(app: &App) -> RoundState {
        app.world().resource::<Initialization>().state()
    }

    fn snapshot(app: &App) -> PresentationSnapshot {
        app.world().resource::<PresentationSnapshot>().clone()
    }

    fn run_fixed_until(app: &mut App, target: RoundState) {
        let mut guard = 0;
        while state(app) != target {
            app.world_mut().run_schedule(FixedUpdate);
            guard += 1;
            assert!(guard < 5_000, "never reached {target:?}");
        }
    }

    fn started_app() -> App {
        let mut app = build_app();
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();
        app
    }

    /// Plays one pitch: swings at the ideal step, or lets the window expire.
    fn play_pitch(app: &mut App, swing: bool) {
        run_fixed_until(app, RoundState::PitchInFlight);
        if swing {
            let contact = app.world().resource::<RuleClock>().step() + PITCH_IDEAL_CONTACT_STEP;
            while app.world().resource::<RuleClock>().step() < contact {
                app.world_mut().run_schedule(FixedUpdate);
            }
            app.world_mut().write_message(SwingRequested {
                fixed_step: contact,
                load_started_step: None,
            });
            app.update();
        } else {
            for _ in 0..=PITCH_WINDOW_END {
                app.world_mut().run_schedule(FixedUpdate);
            }
        }
        assert_eq!(state(app), RoundState::Result);
    }

    fn assert_log_invariant(app: &App) {
        let session = app.world().resource::<GameplaySession>();
        assert_eq!(session.swing_log.len() as u32, session.round.swings_taken());
        assert!(session.swing_log.len() <= 10);
        assert_eq!(snapshot(app).swing_log, session.swing_log);
    }

    #[test]
    fn pitch_number_follows_each_state() {
        assert_eq!(pitch_number(RoundState::Title, None, 0), 0);
        assert_eq!(pitch_number(RoundState::Loading, None, 0), 0);
        assert_eq!(pitch_number(RoundState::LoadFailure, None, 0), 0);
        assert_eq!(pitch_number(RoundState::Ready, None, 0), 1);
        assert_eq!(pitch_number(RoundState::PitchInFlight, None, 0), 1);
        assert_eq!(pitch_number(RoundState::Result, None, 1), 1);
        assert_eq!(pitch_number(RoundState::Ready, None, 1), 2);
        assert_eq!(pitch_number(RoundState::Complete, None, 10), 10);
        assert_eq!(
            pitch_number(RoundState::Paused, Some(RoundState::PitchInFlight), 3),
            4
        );
        assert_eq!(
            pitch_number(RoundState::Paused, Some(RoundState::Ready), 3),
            4
        );
        assert_eq!(
            pitch_number(RoundState::Paused, Some(RoundState::Result), 3),
            3
        );
    }

    #[test]
    fn snapshot_reads_pitch_one_of_ten_before_the_first_pitch() {
        let mut app = started_app();
        assert_eq!(state(&app), RoundState::Ready);
        let ready = snapshot(&app);
        assert_eq!((ready.pitch_number, ready.swing_limit), (1, 10));
        assert_eq!(ready.last_result, None);

        play_pitch(&mut app, true);
        assert_eq!(snapshot(&app).pitch_number, 1);
        run_fixed_until(&mut app, RoundState::Ready);
        assert_eq!(snapshot(&app).pitch_number, 2);

        app.world_mut().write_message(PauseRequested);
        app.update();
        assert_eq!(state(&app), RoundState::Paused);
        assert_eq!(snapshot(&app).pitch_number, 2);
    }

    #[test]
    fn swing_log_matches_swings_taken_and_records_swung() {
        let mut app = started_app();
        assert_log_invariant(&app);

        play_pitch(&mut app, true);
        assert_log_invariant(&app);
        let swung = snapshot(&app).last_result.expect("first result");
        assert!(swung.swung);
        assert_eq!(swung.pitch_number, 1);
        assert_eq!(swung.timing, TimingClass::Ideal);

        play_pitch(&mut app, false);
        assert_log_invariant(&app);
        let taken = snapshot(&app).last_result.expect("second result");
        assert!(!taken.swung, "an expired window is not a swing");
        assert_eq!(taken.timing, TimingClass::Miss);
        assert_eq!(taken.pitch_number, 2);

        for _ in 2..10 {
            play_pitch(&mut app, false);
            assert_log_invariant(&app);
        }
        run_fixed_until(&mut app, RoundState::Complete);
        assert_log_invariant(&app);
        assert_eq!(snapshot(&app).swing_log.len(), 10);
        let numbers: Vec<_> = snapshot(&app)
            .swing_log
            .iter()
            .map(|entry| entry.pitch_number)
            .collect();
        assert_eq!(numbers, (1..=10).collect::<Vec<_>>());
    }

    #[test]
    fn swing_log_clears_on_restart_title_and_start() {
        let mut app = started_app();
        play_pitch(&mut app, true);
        app.world_mut().write_message(PauseRequested);
        app.update();
        app.world_mut().write_message(RestartRound);
        app.update();
        assert_eq!(state(&app), RoundState::Ready);
        assert!(snapshot(&app).swing_log.is_empty());
        assert_eq!(snapshot(&app).last_result, None);
        assert_log_invariant(&app);

        play_pitch(&mut app, true);
        app.world_mut().write_message(PauseRequested);
        app.update();
        app.world_mut().write_message(ReturnToTitle);
        app.update();
        assert_eq!(state(&app), RoundState::Title);
        assert!(snapshot(&app).swing_log.is_empty());
        assert_eq!(snapshot(&app).pitch_number, 0);

        app.world_mut().write_message(StartRound);
        app.update();
        assert!(snapshot(&app).swing_log.is_empty());
        assert_eq!(snapshot(&app).pitch_number, 1);
    }

    #[test]
    fn outcome_is_foul_for_any_ball_ruled_foul() {
        let window_start = SwingResult::resolve(1, 57, 72, 57..=87, 0);
        assert_eq!(Outcome::of(&window_start), Outcome::Foul);

        let landed_foul = (0..200)
            .map(|seed| SwingResult::resolve(1, 87, 72, 57..=87, seed))
            .find(|result| !result.fair())
            .expect("some late swings slice foul");
        assert_eq!(landed_foul.timing_class(), TimingClass::Late);
        assert_eq!(Outcome::of(&landed_foul), Outcome::Foul);
        assert_eq!(landed_foul.points(), 0);

        let fair = SwingResult::resolve(1, 80, 72, 57..=87, 0);
        assert!(fair.fair());
        assert_eq!(Outcome::of(&fair), Outcome::InPlay);
        let miss = SwingResult::resolve(1, 99, 72, 57..=87, 0);
        assert_eq!(Outcome::of(&miss), Outcome::Miss);
    }

    #[test]
    fn swing_log_entry_copies_the_hit_fields_from_the_result() {
        let hit = SwingResult::resolve(1, 72, 72, 57..=87, 0);
        let entry = SwingLogEntry::new(3, &hit, true);
        assert_eq!(entry.pitch_number, 3);
        assert_eq!(entry.hit_type, hit.hit_type());
        assert!(entry.hit_type.is_some());
        assert_eq!(entry.zone, Some(FieldZone::Center));
        assert_eq!(entry.load_timing, LoadTiming::None);
        assert!(!entry.sweet_spot);
        assert_eq!(entry.landing, hit.landing());
        assert!(entry.landing.is_some());

        let miss = SwingResult::resolve(2, 99, 72, 57..=87, 0);
        let entry = SwingLogEntry::new(4, &miss, false);
        assert_eq!(entry.hit_type, None);
        assert_eq!(entry.zone, None);
        assert_eq!(entry.landing, None);
    }

    fn round_seed(app: &App) -> RoundSeed {
        app.world().resource::<GameplaySession>().round_seed
    }

    #[test]
    fn a_new_round_seed_is_chosen_on_start_and_restart() {
        let mut app = build_app();
        app.world_mut().write_message(AssetsReady);
        app.update();
        let before_start = round_seed(&app);

        app.world_mut().write_message(StartRound);
        app.update();
        let first = round_seed(&app);
        assert_ne!(first, before_start, "starting a round chooses a seed");

        app.world_mut().write_message(PauseRequested);
        app.update();
        app.world_mut().write_message(RestartRound);
        app.update();
        assert_eq!(state(&app), RoundState::Ready);
        let restarted = round_seed(&app);
        assert_ne!(restarted, first, "restarting chooses a new seed");

        app.world_mut().write_message(PauseRequested);
        app.update();
        app.world_mut().write_message(ReturnToTitle);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();
        let second_round = round_seed(&app);
        assert_ne!(second_round, first);
        assert_ne!(second_round, restarted);
    }

    #[test]
    fn a_test_can_fix_the_round_seed() {
        let mut app = build_app();
        app.insert_resource(FixedRoundSeed(0xDEC0DE));
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();
        assert_eq!(round_seed(&app), RoundSeed(0xDEC0DE));

        app.world_mut().write_message(PauseRequested);
        app.update();
        app.world_mut().write_message(RestartRound);
        app.update();
        assert_eq!(round_seed(&app), RoundSeed(0xDEC0DE));
    }

    #[test]
    fn a_load_timed_on_the_rule_clock_reaches_the_swing_log() {
        let mut app = started_app();
        run_fixed_until(&mut app, RoundState::PitchInFlight);
        let contact = app.world().resource::<RuleClock>().step() + PITCH_IDEAL_CONTACT_STEP;
        while app.world().resource::<RuleClock>().step() < contact {
            app.world_mut().run_schedule(FixedUpdate);
        }
        // Held for 60 steps, so it went down before the pitch was released: a full load.
        app.world_mut().write_message(SwingRequested {
            fixed_step: contact,
            load_started_step: Some(contact - 60),
        });
        app.update();

        let entry = snapshot(&app).last_result.expect("the swing resolved");
        assert_eq!(entry.load_timing, LoadTiming::Full);
        assert!(entry.sweet_spot, "an ideal swing with a full load");
    }

    #[test]
    fn a_load_held_through_the_window_is_a_no_swing() {
        use bevy::input::{ButtonInput, keyboard::KeyCode, mouse::MouseButton};

        let mut app = started_app();
        app.init_resource::<ButtonInput<KeyCode>>();
        app.init_resource::<ButtonInput<MouseButton>>();
        app.add_plugins(crate::presentation::input::GameplayInputPlugin);
        run_fixed_until(&mut app, RoundState::PitchInFlight);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::ShiftLeft);
        app.update();
        let load = *app
            .world()
            .resource::<crate::presentation::input::LoadControl>();
        assert!(load.started_step().is_some(), "the load is held");
        for _ in 0..=PITCH_WINDOW_END {
            app.world_mut().run_schedule(FixedUpdate);
            app.update();
        }
        assert_eq!(state(&app), RoundState::Result);
        let entry = snapshot(&app).last_result.expect("the pitch expired");
        assert!(!entry.swung, "loading is never a swing");
    }

    #[test]
    fn successful_load_enters_title_once() {
        let mut app = build_app();
        app.world_mut().write_message(AssetsReady);
        app.update();
        assert_eq!(
            app.world().resource::<Initialization>().state,
            RoundState::Title
        );

        app.world_mut().write_message(AssetsReady);
        app.update();
        assert_eq!(
            app.world().resource::<Initialization>().state,
            RoundState::Title
        );
    }

    #[test]
    fn failed_load_enters_failure_state() {
        let mut app = build_app();
        app.world_mut().write_message(AssetsFailed);
        app.update();
        assert_eq!(
            app.world().resource::<Initialization>().state,
            RoundState::LoadFailure
        );
    }

    #[test]
    fn start_round_request_enters_ready_state() {
        let mut app = build_app();
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();
        assert_eq!(
            app.world().resource::<Initialization>().state,
            RoundState::Ready
        );
    }

    #[test]
    fn retry_returns_failed_load_to_loading_then_title() {
        let mut app = build_app();
        app.world_mut().write_message(AssetsFailed);
        app.update();
        app.world_mut().write_message(AssetsReady);
        app.update();
        assert_eq!(
            app.world().resource::<Initialization>().state,
            RoundState::LoadFailure
        );

        app.world_mut().write_message(RetryLoading);
        app.update();
        assert_eq!(
            app.world().resource::<Initialization>().state,
            RoundState::Loading
        );
        app.world_mut().write_message(AssetsReady);
        app.update();
        assert_eq!(
            app.world().resource::<Initialization>().state,
            RoundState::Title
        );
    }

    #[test]
    fn asset_outcome_waits_for_every_asset_and_fails_fast() {
        use RecursiveDependencyLoadState::{Loaded, Loading, NotLoaded};

        assert_eq!(
            combine_load_states([Loaded, Loaded]),
            AssetLoadOutcome::Ready
        );
        assert_eq!(
            combine_load_states([Loaded, Loading]),
            AssetLoadOutcome::Pending
        );
        assert_eq!(
            combine_load_states([NotLoaded, Loaded]),
            AssetLoadOutcome::Pending
        );
    }

    // --- Spec 004 T008: figure cues ---

    fn cues(app: &App) -> FigureCues {
        *app.world().resource::<FigureCues>()
    }

    fn step(app: &App) -> u64 {
        app.world().resource::<RuleClock>().step()
    }

    /// A fresh pre-pitch pause starting on the current step, with no swing.
    fn assert_fresh_pause(app: &App, context: &str) {
        let now = step(app);
        assert_eq!(
            cues(app),
            FigureCues {
                pause_started_step: Some(now),
                release_step: Some(now + READY_DWELL_STEPS),
                contact: None,
            },
            "{context}"
        );
    }

    #[test]
    fn figure_cues_start_with_each_pre_pitch_pause_and_clear_on_restart_and_title() {
        let mut app = build_app();
        app.world_mut().write_message(AssetsReady);
        app.update();
        assert_eq!(cues(&app), FigureCues::default(), "nothing at the title");

        app.world_mut().write_message(StartRound);
        app.update();
        assert_fresh_pause(&app, "a new round");
        let started = cues(&app).pause_started_step;

        run_fixed_until(&mut app, RoundState::PitchInFlight);
        assert_eq!(
            cues(&app).pause_started_step,
            started,
            "kept through the pitch"
        );

        play_pitch(&mut app, true);
        run_fixed_until(&mut app, RoundState::Ready);
        assert_fresh_pause(&app, "the next pitch's pause");

        app.world_mut().write_message(PauseRequested);
        app.update();
        app.world_mut().write_message(RestartRound);
        app.update();
        assert_fresh_pause(&app, "a restart");

        app.world_mut().write_message(PauseRequested);
        app.update();
        app.world_mut().write_message(ReturnToTitle);
        app.update();
        assert_eq!(cues(&app), FigureCues::default(), "empty back at the title");

        app.world_mut().write_message(StartRound);
        app.update();
        assert_fresh_pause(&app, "another new round");
    }

    // --- Spec 004 T011: the windup and the load ---

    #[test]
    fn the_pre_pitch_pause_holds_the_windup_and_ends_at_the_launch() {
        use crate::presentation::figures::RELEASE_STEP;
        assert_eq!(READY_DWELL_STEPS, 150);
        assert_eq!(READY_DWELL_STEPS, RELEASE_STEP, "the release is the launch");

        let mut app = started_app();
        for pitch in 0..3 {
            let release = cues(&app).release_step.expect("a pre-pitch pause");
            run_fixed_until(&mut app, RoundState::PitchInFlight);
            assert_eq!(
                step(&app),
                release,
                "pitch {pitch} launches at the release step"
            );
            play_pitch(&mut app, false);
            run_fixed_until(&mut app, RoundState::Ready);
        }
    }

    /// Plays one pitch with the load started `load_from_release` steps after the release (negative
    /// is before) and a swing at the ideal step; returns the logged load timing.
    fn load_timing_for(load_from_release: i64) -> LoadTiming {
        let mut app = started_app();
        let release = cues(&app).release_step.unwrap();
        run_fixed_until(&mut app, RoundState::PitchInFlight);
        let contact = release + PITCH_IDEAL_CONTACT_STEP;
        while step(&app) < contact {
            app.world_mut().run_schedule(FixedUpdate);
        }
        app.world_mut().write_message(SwingRequested {
            fixed_step: contact,
            load_started_step: Some((release as i64 + load_from_release) as u64),
        });
        app.update();
        snapshot(&app)
            .last_result
            .expect("the swing resolved")
            .load_timing
    }

    #[test]
    fn a_load_started_at_the_release_is_full_and_one_at_the_windup_start_is_stale() {
        for after in 0..=24 {
            assert_eq!(
                load_timing_for(after),
                LoadTiming::Full,
                "{after} steps after"
            );
        }
        let windup_start =
            crate::presentation::figures::WINDUP_START_STEP as i64 - READY_DWELL_STEPS as i64;
        assert_eq!(load_timing_for(windup_start), LoadTiming::Early, "stale");
    }

    #[test]
    fn pausing_mid_windup_freezes_the_pitcher_and_keeps_the_release_step() {
        use crate::presentation::figures::pitcher_pose;
        let mut app = started_app();
        for _ in 0..70 {
            app.world_mut().run_schedule(FixedUpdate);
        }
        let release = cues(&app).release_step.unwrap();
        let pose_now = |app: &App| {
            let started = cues(app).pause_started_step.unwrap();
            pitcher_pose((step(app) - started) as f32)
        };
        let before = pose_now(&app);
        let clock = step(&app);

        app.world_mut().write_message(PauseRequested);
        app.update();
        for _ in 0..500 {
            app.world_mut().run_schedule(FixedUpdate);
            app.update();
        }
        assert_eq!(step(&app), clock, "the rule clock is frozen");
        assert_eq!(pose_now(&app), before, "the pitcher is frozen mid-windup");

        app.world_mut().write_message(PauseRequested);
        app.update();
        assert_eq!(cues(&app).release_step, Some(release));
        run_fixed_until(&mut app, RoundState::PitchInFlight);
        assert_eq!(step(&app), release, "released on the same rule step");
    }
}
