use bevy::prelude::*;

use crate::app::{GameRulesSet, Initialization, RuleClock};
use crate::game::{SwingRequested, state::RoundState};
use crate::presentation::touch::{TouchGameplayInput, TouchGestures, TouchSignals};

pub struct GameplayInputPlugin;

impl Plugin for GameplayInputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LoadControl>()
            .init_resource::<TouchGestures>()
            .add_systems(Update, map_swing_input.before(GameRulesSet));
    }
}

/// Rule steps (100 ms at 120 Hz) a let-go load still counts for a swing. Letting go of the load
/// as the swing goes down is one motion to the player; without this a release a frame before
/// the swing made it unloaded, which read as random.
pub const LOAD_RELEASE_GRACE_STEPS: u64 = 12;

/// The held load control (contracts/load-input.md lifecycle). Records the rule-clock step at
/// which Shift or the right mouse button went down, so the rules and the load gauge both time the
/// load on the same clock.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct LoadControl {
    started_step: Option<u64>,
    /// The last load let go during this pitch: (start step, release step).
    let_go: Option<(u64, u64)>,
}

/// This frame's load buttons: Shift on either side, the right mouse button, or a load-zone touch.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct LoadButtons {
    /// A load button went down this frame (never true for key repeat).
    pub just_pressed: bool,
    /// Any load button is down.
    pub held: bool,
}

impl LoadButtons {
    /// A right-click on the touch pause control (`cursor_on_control`) is not a load press.
    pub fn read(
        keyboard: &ButtonInput<KeyCode>,
        mouse: &ButtonInput<MouseButton>,
        cursor_on_control: bool,
    ) -> Self {
        let keys = [KeyCode::ShiftLeft, KeyCode::ShiftRight];
        let right_click = mouse.just_pressed(MouseButton::Right) && !cursor_on_control;
        Self {
            just_pressed: keyboard.any_just_pressed(keys) || right_click,
            held: keyboard.any_pressed(keys) || mouse.pressed(MouseButton::Right),
        }
    }

    /// Adds the touch load (contracts/touch-input.md `Where it runs`): the signals are ORed.
    pub fn with_touch(self, touch: TouchSignals) -> Self {
        Self {
            just_pressed: self.just_pressed || touch.load_just_pressed,
            held: self.held || touch.load_held,
        }
    }
}

impl LoadControl {
    /// Rule-clock step at which the held load went down, if one is held.
    pub fn started_step(&self) -> Option<u64> {
        self.started_step
    }

    /// Follows the load buttons for one frame. Only a fresh press starts a load, and only while
    /// the round is Ready or a pitch is in flight; letting go, or leaving those states (pause,
    /// title, a resolved pitch, round end), clears it.
    pub fn update(&mut self, buttons: LoadButtons, state: RoundState, step: u64) {
        let can_load = matches!(state, RoundState::Ready | RoundState::PitchInFlight);
        if !can_load {
            self.started_step = None;
            self.let_go = None;
        } else if !buttons.held {
            if let Some(started) = self.started_step.take() {
                self.let_go = Some((started, step));
            }
        } else if buttons.just_pressed && self.started_step.is_none() {
            self.started_step = Some(step);
            self.let_go = None;
        }
    }

    /// The load start a swing at `step` carries: the held load, or one let go at most
    /// [`LOAD_RELEASE_GRACE_STEPS`] before. The swing ends the load.
    pub fn take_for_swing(&mut self, step: u64) -> Option<u64> {
        let let_go = self.let_go.take();
        self.started_step.take().or_else(|| {
            let_go
                .filter(|&(_, released)| step.saturating_sub(released) <= LOAD_RELEASE_GRACE_STEPS)
                .map(|(started, _)| started)
        })
    }
}

fn map_swing_input(
    initialization: Res<Initialization>,
    clock: Res<RuleClock>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut touch: TouchGameplayInput,
    mut load: ResMut<LoadControl>,
    mut swing_writer: MessageWriter<SwingRequested>,
) {
    let state = initialization.state();
    let touch = touch.read();
    // While the rotate overlay is up nothing loads or swings, and a held load ends.
    let (buttons, requested) = if touch.blocked {
        (LoadButtons::default(), false)
    } else {
        (
            LoadButtons::read(&keyboard, &mouse, touch.cursor_on_control).with_touch(touch.signals),
            should_request_swing(
                keyboard.just_pressed(KeyCode::Space),
                // A click on the pause control pauses; it is not also a swing.
                mouse.just_pressed(MouseButton::Left) && !touch.cursor_on_control,
                touch.signals.swing_pressed,
            ),
        )
    };
    // The load is read first, so a load and a swing on the same step give `held = 0`: unloaded.
    load.update(buttons, state, clock.step());

    // Clicks on Title/Paused buttons must not become swings when the round resumes this frame.
    if requested && state == RoundState::PitchInFlight {
        swing_writer.write(SwingRequested {
            fixed_step: clock.step(),
            load_started_step: load.take_for_swing(clock.step()),
        });
    }
}

pub fn should_request_swing(
    space_pressed: bool,
    primary_mouse_pressed: bool,
    swing_touch_started: bool,
) -> bool {
    space_pressed || primary_mouse_pressed || swing_touch_started
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use super::{LOAD_RELEASE_GRACE_STEPS, LoadButtons, LoadControl, should_request_swing};
    use crate::game::{hitting::LoadState, state::RoundState};

    const PRESS: LoadButtons = LoadButtons {
        just_pressed: true,
        held: true,
    };
    const HOLD: LoadButtons = LoadButtons {
        just_pressed: false,
        held: true,
    };
    const RELEASE: LoadButtons = LoadButtons {
        just_pressed: false,
        held: false,
    };

    #[test]
    fn accepts_space_primary_mouse_or_a_swing_touch_as_swing_triggers() {
        assert!(should_request_swing(true, false, false));
        assert!(should_request_swing(false, true, false));
        assert!(should_request_swing(false, false, true));
        assert!(should_request_swing(true, true, true));
        assert!(!should_request_swing(false, false, false));
    }

    #[test]
    fn shift_on_either_side_or_the_right_button_is_a_load_button() {
        for key in [KeyCode::ShiftLeft, KeyCode::ShiftRight] {
            let mut keyboard = ButtonInput::<KeyCode>::default();
            keyboard.press(key);
            let buttons = LoadButtons::read(&keyboard, &ButtonInput::default(), false);
            assert_eq!(buttons, PRESS, "{key:?}");
        }
        let mut mouse = ButtonInput::<MouseButton>::default();
        mouse.press(MouseButton::Right);
        assert_eq!(
            LoadButtons::read(&ButtonInput::default(), &mouse, false),
            PRESS
        );

        // Pressing a held key again (key repeat) is not a fresh press.
        let mut keyboard = ButtonInput::<KeyCode>::default();
        keyboard.press(KeyCode::ShiftLeft);
        keyboard.clear();
        keyboard.press(KeyCode::ShiftLeft);
        assert_eq!(
            LoadButtons::read(&keyboard, &ButtonInput::default(), false),
            HOLD
        );
        // The left button and Space are swings, not loads.
        let mut mouse = ButtonInput::<MouseButton>::default();
        mouse.press(MouseButton::Left);
        let mut keyboard = ButtonInput::<KeyCode>::default();
        keyboard.press(KeyCode::Space);
        assert_eq!(LoadButtons::read(&keyboard, &mouse, false), RELEASE);
    }

    #[test]
    fn a_right_click_on_the_pause_control_is_not_a_load_press() {
        let mut mouse = ButtonInput::<MouseButton>::default();
        mouse.press(MouseButton::Right);
        assert_eq!(
            LoadButtons::read(&ButtonInput::default(), &mouse, true),
            HOLD
        );
        let mut load = LoadControl::default();
        load.update(HOLD, RoundState::PitchInFlight, 100);
        assert_eq!(
            load.started_step(),
            None,
            "a held button with no fresh press starts nothing"
        );
    }

    #[test]
    fn a_press_records_the_step_and_a_release_clears_it() {
        let mut load = LoadControl::default();
        load.update(PRESS, RoundState::Ready, 100);
        assert_eq!(load.started_step(), Some(100));
        load.update(HOLD, RoundState::PitchInFlight, 130);
        assert_eq!(load.started_step(), Some(100), "holding keeps the start");
        load.update(RELEASE, RoundState::PitchInFlight, 140);
        assert_eq!(load.started_step(), None);
        let late = 140 + LOAD_RELEASE_GRACE_STEPS + 1;
        assert_eq!(load.take_for_swing(late), None, "a later swing is unloaded");
    }

    #[test]
    fn a_load_let_go_just_before_the_swing_still_counts() {
        // Letting go of Shift as Space goes down (the same frame, or a few frames early) is one
        // motion to the player: the swing keeps the load.
        for gap in 0..=LOAD_RELEASE_GRACE_STEPS {
            let mut load = LoadControl::default();
            load.update(PRESS, RoundState::Ready, 100);
            load.update(HOLD, RoundState::PitchInFlight, 130);
            load.update(RELEASE, RoundState::PitchInFlight, 140);
            assert_eq!(load.started_step(), None, "the gauge ends at the release");
            assert_eq!(load.take_for_swing(140 + gap), Some(100), "gap {gap}");
            assert_eq!(load.take_for_swing(140 + gap), None, "the swing used it up");
        }
        let mut load = LoadControl::default();
        load.update(PRESS, RoundState::Ready, 100);
        load.update(RELEASE, RoundState::PitchInFlight, 140);
        assert_eq!(
            load.take_for_swing(141 + LOAD_RELEASE_GRACE_STEPS),
            None,
            "past the grace the swing is unloaded"
        );
    }

    #[test]
    fn a_new_press_or_leaving_the_pitch_drops_a_let_go_load() {
        let mut load = LoadControl::default();
        load.update(PRESS, RoundState::Ready, 100);
        load.update(RELEASE, RoundState::PitchInFlight, 140);
        load.update(PRESS, RoundState::PitchInFlight, 142);
        assert_eq!(load.take_for_swing(143), Some(142), "the new load wins");

        for state in [
            RoundState::Paused,
            RoundState::Title,
            RoundState::Result,
            RoundState::Complete,
        ] {
            let mut load = LoadControl::default();
            load.update(PRESS, RoundState::Ready, 100);
            load.update(RELEASE, RoundState::PitchInFlight, 140);
            load.update(RELEASE, state, 141);
            assert_eq!(load.take_for_swing(142), None, "{state:?}");
        }
    }

    #[test]
    fn pause_title_and_pitch_resolution_clear_the_load() {
        for state in [
            RoundState::Paused,
            RoundState::Title,
            RoundState::Result,
            RoundState::Complete,
        ] {
            let mut load = LoadControl::default();
            load.update(PRESS, RoundState::PitchInFlight, 10);
            load.update(HOLD, state, 11);
            assert_eq!(load.started_step(), None, "{state:?}");
            // Still holding afterwards never restarts the load.
            load.update(HOLD, RoundState::Ready, 12);
            load.update(HOLD, RoundState::PitchInFlight, 13);
            assert_eq!(load.started_step(), None, "{state:?}, held across");
        }
    }

    #[test]
    fn a_load_only_starts_while_ready_or_pitching() {
        let mut load = LoadControl::default();
        load.update(PRESS, RoundState::Result, 5);
        assert_eq!(load.started_step(), None);
        load.update(PRESS, RoundState::PitchInFlight, 6);
        assert_eq!(load.started_step(), Some(6));
    }

    #[test]
    fn key_repeat_never_restarts_a_held_load() {
        let mut load = LoadControl::default();
        load.update(PRESS, RoundState::Ready, 20);
        // Even a second fresh press (the other Shift key) keeps the first start.
        load.update(PRESS, RoundState::PitchInFlight, 50);
        load.update(HOLD, RoundState::PitchInFlight, 60);
        assert_eq!(load.started_step(), Some(20));
    }

    #[test]
    fn a_swing_carries_the_load_start_and_ends_the_load() {
        let mut load = LoadControl::default();
        load.update(PRESS, RoundState::Ready, 200);
        load.update(HOLD, RoundState::PitchInFlight, 260);
        assert_eq!(load.take_for_swing(260), Some(200));
        assert_eq!(load.started_step(), None);
        assert_eq!(
            LoadState::at(
                260,
                Some(200),
                crate::game::pitching::Difficulty::Starter.load_parts()
            ),
            LoadState::Perfect
        );
    }

    #[test]
    fn a_load_and_a_swing_on_the_same_step_give_an_unloaded_swing() {
        let mut load = LoadControl::default();
        load.update(PRESS, RoundState::PitchInFlight, 300);
        let started = load.take_for_swing(300);
        assert_eq!(started, Some(300));
        assert_eq!(
            LoadState::at(
                300,
                started,
                crate::game::pitching::Difficulty::Starter.load_parts()
            ),
            LoadState::None
        );
    }

    // --- Spec 006 US1: touch swings (T011) --------------------------------------------------

    use bevy::window::{PrimaryWindow, WindowResolution};

    use super::GameplayInputPlugin;
    use crate::app::{AssetsReady, GameRulesSet, Initialization, RuleClock, build_app};
    use crate::game::{StartRound, SwingRequested};
    use crate::platform::persistence::PlayerSettings;
    use crate::presentation::touch::{InputMode, TouchPlugin, test_input};

    /// Logical window size of the touch tests: the middle line is at x = 400.
    const WINDOW: (u32, u32) = (800, 450);
    const LOAD_HALF: Vec2 = Vec2::new(120.0, 300.0);
    const SWING_HALF: Vec2 = Vec2::new(640.0, 300.0);

    #[derive(Resource, Default)]
    /// Each swing request's rule step and load start.
    struct Swings(Vec<(u64, Option<u64>)>);

    fn record_swings(mut requests: MessageReader<SwingRequested>, mut swings: ResMut<Swings>) {
        swings.0.extend(
            requests
                .read()
                .map(|request| (request.fixed_step, request.load_started_step)),
        );
    }

    /// The headless round with the real gameplay input, Bevy's touch input, and a primary window,
    /// on a keyboard-and-mouse device (not touch-primary).
    fn touch_app() -> App {
        let mut app = build_app();
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<PlayerSettings>()
            .init_resource::<Swings>()
            .add_plugins((GameplayInputPlugin, TouchPlugin))
            .add_systems(Update, record_swings.after(GameRulesSet));
        test_input::add_touch_input(&mut app);
        app.world_mut().spawn((
            Window {
                resolution: WindowResolution::new(WINDOW.0, WINDOW.1),
                ..default()
            },
            PrimaryWindow,
        ));
        app.world_mut().write_message(AssetsReady);
        app.update();
        app.world_mut().write_message(StartRound);
        app.update();
        app
    }

    fn state(app: &App) -> RoundState {
        app.world().resource::<Initialization>().state()
    }

    fn step(app: &App) -> u64 {
        app.world().resource::<RuleClock>().step()
    }

    fn swings(app: &App) -> Vec<(u64, Option<u64>)> {
        app.world().resource::<Swings>().0.clone()
    }

    fn run_fixed_until(app: &mut App, target: RoundState) {
        let mut guard = 0;
        while state(app) != target {
            app.world_mut().run_schedule(FixedUpdate);
            app.update();
            guard += 1;
            assert!(guard < 10_000, "never reached {target:?}");
        }
    }

    /// A tap: down and up on the same frame.
    fn tap(app: &mut App, id: u64, at: Vec2) {
        test_input::start(app, id, at);
        test_input::end(app, id, at);
        app.update();
    }

    #[test]
    fn a_swing_half_touch_in_flight_swings_once_at_that_step_with_no_load() {
        let mut app = touch_app();
        assert!(
            !app.world().resource::<InputMode>().touch_controls(),
            "no touch yet"
        );
        run_fixed_until(&mut app, RoundState::PitchInFlight);
        let at = step(&app);
        test_input::start(&mut app, 1, SWING_HALF);
        app.update();
        assert_eq!(
            swings(&app),
            [(at, None)],
            "the first touch of the visit already swings"
        );
        assert!(app.world().resource::<InputMode>().touch_seen);
        test_input::end(&mut app, 1, SWING_HALF);
        app.update();
        assert_eq!(swings(&app).len(), 1, "lifting is not a swing");
    }

    #[test]
    fn a_swing_half_touch_while_ready_or_showing_a_result_does_nothing() {
        let mut app = touch_app();
        assert_eq!(state(&app), RoundState::Ready);
        tap(&mut app, 1, SWING_HALF);
        assert!(swings(&app).is_empty(), "Ready");

        run_fixed_until(&mut app, RoundState::Result);
        tap(&mut app, 2, SWING_HALF);
        assert!(swings(&app).is_empty(), "Result");
        assert!(
            app.world()
                .resource::<crate::app::PresentationSnapshot>()
                .swing_log
                .is_empty(),
            "the pitch was let go"
        );
    }

    #[test]
    fn a_load_half_touch_alone_never_swings() {
        let mut app = touch_app();
        run_fixed_until(&mut app, RoundState::PitchInFlight);
        test_input::start(&mut app, 1, LOAD_HALF);
        app.update();
        assert!(
            app.world()
                .resource::<LoadControl>()
                .started_step()
                .is_some(),
            "the load is held"
        );
        run_fixed_until(&mut app, RoundState::Result);
        test_input::end(&mut app, 1, LOAD_HALF);
        app.update();
        assert!(swings(&app).is_empty());
    }

    #[test]
    fn several_swing_fingers_in_one_pitch_give_exactly_one_swing() {
        let mut app = touch_app();
        run_fixed_until(&mut app, RoundState::PitchInFlight);
        test_input::start(&mut app, 1, SWING_HALF);
        test_input::start(&mut app, 2, SWING_HALF + Vec2::Y * 60.0);
        app.update();
        test_input::start(&mut app, 3, SWING_HALF - Vec2::X * 80.0);
        app.update();
        assert_eq!(swings(&app).len(), 1, "two together, then a third");
        let snapshot = app.world().resource::<crate::app::PresentationSnapshot>();
        assert_eq!(snapshot.swing_log.len(), 1, "one swing is logged");
    }

    #[test]
    fn touches_never_press_mouse_buttons_or_keys() {
        let mut app = touch_app();
        test_input::start(&mut app, 1, SWING_HALF);
        test_input::start(&mut app, 2, LOAD_HALF);
        app.update();
        let mouse = app.world().resource::<ButtonInput<MouseButton>>();
        assert_eq!(mouse.get_pressed().count(), 0);
        assert_eq!(mouse.get_just_pressed().count(), 0);
        let keys = app.world().resource::<ButtonInput<KeyCode>>();
        assert_eq!(keys.get_pressed().count(), 0);
        assert_eq!(keys.get_just_pressed().count(), 0);
    }

    // --- Spec 006 US4: mixed input on a touchscreen laptop (T024) ---------------------------

    use crate::app::PresentationSnapshot;
    use crate::game::hitting::LoadTiming;

    fn press_key(app: &mut App, key: KeyCode) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(key);
    }

    fn release_key(app: &mut App, key: KeyCode) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(key);
    }

    fn click(app: &mut App, button: MouseButton) {
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(button);
    }

    /// Ends the frame's input: no input plugin runs here, so clear `just_pressed` by hand and
    /// let go of the mouse.
    fn end_frame(app: &mut App) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear();
        let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
        mouse.release_all();
        mouse.clear();
    }

    fn run_fixed_steps(app: &mut App, steps: u64) {
        for _ in 0..steps {
            app.world_mut().run_schedule(FixedUpdate);
            app.update();
            end_frame(app);
        }
    }

    fn next_pitch_in_flight(app: &mut App) {
        if state(app) != RoundState::Ready {
            run_fixed_until(app, RoundState::Ready);
        }
        run_fixed_until(app, RoundState::PitchInFlight);
    }

    #[test]
    fn keys_mouse_and_touch_each_swing_and_load_on_their_own_pitches() {
        let mut app = touch_app();

        // Pitch 1: Space.
        next_pitch_in_flight(&mut app);
        let space_at = step(&app);
        press_key(&mut app, KeyCode::Space);
        app.update();
        release_key(&mut app, KeyCode::Space);
        end_frame(&mut app);

        // Pitch 2: left click.
        next_pitch_in_flight(&mut app);
        let click_at = step(&app);
        click(&mut app, MouseButton::Left);
        app.update();
        end_frame(&mut app);

        // Pitch 3: a swing-half touch.
        next_pitch_in_flight(&mut app);
        let touch_at = step(&app);
        tap(&mut app, 1, SWING_HALF);

        // Pitch 4: Shift held for a few steps, then Space: a building (late) load.
        next_pitch_in_flight(&mut app);
        let shift_from = step(&app);
        press_key(&mut app, KeyCode::ShiftLeft);
        app.update();
        end_frame(&mut app);
        run_fixed_steps(&mut app, 10);
        let shift_swing_at = step(&app);
        press_key(&mut app, KeyCode::Space);
        app.update();
        release_key(&mut app, KeyCode::Space);
        release_key(&mut app, KeyCode::ShiftLeft);
        end_frame(&mut app);

        // Pitch 5: a load-half touch held to perfect, then a swing-half touch.
        next_pitch_in_flight(&mut app);
        let touch_from = step(&app);
        test_input::start(&mut app, 2, LOAD_HALF);
        app.update();
        run_fixed_steps(
            &mut app,
            crate::game::pitching::Difficulty::Starter
                .load_parts()
                .perfect_from(),
        );
        let touch_swing_at = step(&app);
        tap(&mut app, 3, SWING_HALF);
        test_input::end(&mut app, 2, LOAD_HALF);
        app.update();

        assert_eq!(
            swings(&app),
            [
                (space_at, None),
                (click_at, None),
                (touch_at, None),
                (shift_swing_at, Some(shift_from)),
                (touch_swing_at, Some(touch_from)),
            ]
        );
        let log = &app.world().resource::<PresentationSnapshot>().swing_log;
        let read: Vec<(u32, LoadTiming)> = log
            .iter()
            .map(|entry| (entry.swing_number, entry.load_timing))
            .collect();
        assert_eq!(
            read,
            [
                (1, LoadTiming::None),
                (2, LoadTiming::None),
                (3, LoadTiming::None),
                (4, LoadTiming::Tap),
                (5, LoadTiming::Perfect),
            ]
        );
    }

    // --- Spec 006 US2: touch loads (T026) ---------------------------------------------------

    use crate::app::READY_DWELL_STEPS;
    use crate::game::PauseRequested;

    fn load_start(app: &App) -> Option<u64> {
        app.world().resource::<LoadControl>().started_step()
    }

    fn last_load_timing(app: &App) -> LoadTiming {
        app.world()
            .resource::<PresentationSnapshot>()
            .last_result
            .expect("the pitch resolved")
            .load_timing
    }

    /// Loads for `held` steps, pressing `lead` steps before the next pitch flies (0: as it
    /// flies), then swings. `touch` picks a load-half touch and a swing-half touch; otherwise
    /// Shift and Space. Returns the load's start step.
    fn load_and_swing(app: &mut App, touch: bool, held: u64, lead: u64) -> u64 {
        if lead == 0 {
            next_pitch_in_flight(app);
        } else {
            run_fixed_until(app, RoundState::Ready);
            run_fixed_steps(app, READY_DWELL_STEPS - lead);
            assert_eq!(state(app), RoundState::Ready);
        }
        let from = step(app);
        if touch {
            test_input::start(app, 10, LOAD_HALF);
        } else {
            press_key(app, KeyCode::ShiftLeft);
        }
        app.update();
        end_frame(app);
        assert_eq!(load_start(app), Some(from), "the gauge starts at the press");
        if state(app) != RoundState::PitchInFlight {
            run_fixed_until(app, RoundState::PitchInFlight);
            end_frame(app);
        }
        let so_far = step(app) - from;
        run_fixed_steps(app, held - so_far);
        if touch {
            tap(app, 11, SWING_HALF);
            test_input::end(app, 10, LOAD_HALF);
        } else {
            press_key(app, KeyCode::Space);
            app.update();
            release_key(app, KeyCode::Space);
            release_key(app, KeyCode::ShiftLeft);
        }
        app.update();
        end_frame(app);
        from
    }

    #[test]
    fn a_touch_load_times_exactly_like_a_shift_load() {
        // Tap, perfect, and over: the over load starts in Ready so the swing still lands in
        // the pitch window.
        for (held, lead) in [
            (10, 0),
            (
                crate::game::pitching::Difficulty::Starter
                    .load_parts()
                    .perfect_from(),
                0,
            ),
            (
                crate::game::pitching::Difficulty::Starter
                    .load_parts()
                    .perfect_from()
                    + 50,
                72,
            ),
        ] {
            let mut app = touch_app();
            let shift_from = load_and_swing(&mut app, false, held, lead);
            let shift_timing = last_load_timing(&app);
            let touch_from = load_and_swing(&mut app, true, held, lead);
            let touch_timing = last_load_timing(&app);
            assert_ne!(shift_timing, LoadTiming::None, "held {held}");
            assert_eq!(touch_timing, shift_timing, "held {held}");
            let swings = swings(&app);
            assert_eq!(
                swings
                    .iter()
                    .map(|(at, from)| at - from.expect("loaded"))
                    .collect::<Vec<_>>(),
                [held, held],
                "same hold, same steps"
            );
            assert_eq!(swings[0].1, Some(shift_from));
            assert_eq!(swings[1].1, Some(touch_from));
        }
    }

    #[test]
    fn a_load_touch_already_down_at_ready_never_loads_until_touched_again() {
        let mut app = touch_app();
        run_fixed_until(&mut app, RoundState::PitchInFlight);
        run_fixed_until(&mut app, RoundState::Result);
        test_input::start(&mut app, 1, LOAD_HALF);
        app.update();
        assert_eq!(load_start(&app), None, "no load while a result shows");
        run_fixed_until(&mut app, RoundState::Ready);
        run_fixed_until(&mut app, RoundState::PitchInFlight);
        assert_eq!(load_start(&app), None, "held across Ready: still no load");
        tap(&mut app, 2, SWING_HALF);
        assert_eq!(last_load_timing(&app), LoadTiming::None);
        assert_eq!(swings(&app)[0].1, None, "Load None");

        // Lifted and touched again on the next pitch: a load.
        test_input::end(&mut app, 1, LOAD_HALF);
        app.update();
        next_pitch_in_flight(&mut app);
        let from = step(&app);
        test_input::start(&mut app, 3, LOAD_HALF);
        app.update();
        assert_eq!(load_start(&app), Some(from));
    }

    #[test]
    fn lifting_or_canceling_a_load_touch_ends_the_load_with_no_swing() {
        let mut app = touch_app();
        run_fixed_until(&mut app, RoundState::PitchInFlight);
        test_input::start(&mut app, 1, LOAD_HALF);
        app.update();
        assert!(load_start(&app).is_some());
        run_fixed_steps(&mut app, 5);
        test_input::end(&mut app, 1, LOAD_HALF);
        app.update();
        assert_eq!(load_start(&app), None, "lifted");

        test_input::start(&mut app, 2, LOAD_HALF);
        app.update();
        assert!(load_start(&app).is_some());
        run_fixed_steps(&mut app, 5);
        test_input::cancel(&mut app, 2, LOAD_HALF);
        app.update();
        assert_eq!(load_start(&app), None, "canceled");
        assert!(swings(&app).is_empty(), "neither is a swing");
    }

    #[test]
    fn pausing_ends_a_touch_load_and_holding_on_never_restarts_it() {
        let mut app = touch_app();
        run_fixed_until(&mut app, RoundState::PitchInFlight);
        test_input::start(&mut app, 1, LOAD_HALF);
        app.update();
        assert!(load_start(&app).is_some());
        app.world_mut().write_message(PauseRequested);
        app.update();
        assert_eq!(state(&app), RoundState::Paused);
        // The pause applies after this frame's input, so the load ends on the next frame.
        app.update();
        assert_eq!(load_start(&app), None, "paused");
        app.world_mut().write_message(PauseRequested);
        app.update();
        assert_eq!(state(&app), RoundState::PitchInFlight);
        app.update();
        assert_eq!(load_start(&app), None, "still held after resuming");
        tap(&mut app, 2, SWING_HALF);
        assert_eq!(swings(&app)[0].1, None);
    }

    #[test]
    fn load_and_swing_touches_on_the_same_frame_give_an_unloaded_swing() {
        let mut app = touch_app();
        run_fixed_until(&mut app, RoundState::PitchInFlight);
        let at = step(&app);
        test_input::start(&mut app, 1, LOAD_HALF);
        test_input::start(&mut app, 2, SWING_HALF);
        app.update();
        assert_eq!(swings(&app), [(at, Some(at))]);
        assert_eq!(last_load_timing(&app), LoadTiming::None, "Load None");
    }

    #[test]
    fn a_load_touch_sliding_into_the_swing_half_keeps_loading_and_never_swings() {
        let mut app = touch_app();
        run_fixed_until(&mut app, RoundState::PitchInFlight);
        let from = step(&app);
        test_input::start(&mut app, 1, LOAD_HALF);
        app.update();
        test_input::move_to(&mut app, 1, Vec2::new(400.0, 300.0));
        app.update();
        test_input::move_to(&mut app, 1, SWING_HALF);
        app.update();
        assert!(swings(&app).is_empty(), "sliding is not a swing");
        assert_eq!(load_start(&app), Some(from), "still the same load");
        test_input::end(&mut app, 1, SWING_HALF);
        app.update();
        assert!(
            swings(&app).is_empty(),
            "lifting in the swing half is not a swing"
        );
        assert_eq!(load_start(&app), None);
    }
}
