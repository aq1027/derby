use bevy::prelude::*;

use crate::app::{GameRulesSet, Initialization, RuleClock};
use crate::game::{SwingRequested, state::RoundState};

pub struct GameplayInputPlugin;

impl Plugin for GameplayInputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LoadControl>()
            .add_systems(Update, map_swing_input.before(GameRulesSet));
    }
}

/// The held load control (contracts/load-input.md lifecycle). Records the rule-clock step at
/// which Shift or the right mouse button went down, so the rules and the load gauge both time the
/// load on the same clock.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct LoadControl {
    started_step: Option<u64>,
}

/// This frame's load buttons: Shift on either side, or the right mouse button.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct LoadButtons {
    /// A load button went down this frame (never true for key repeat).
    pub just_pressed: bool,
    /// Any load button is down.
    pub held: bool,
}

impl LoadButtons {
    pub fn read(keyboard: &ButtonInput<KeyCode>, mouse: &ButtonInput<MouseButton>) -> Self {
        let keys = [KeyCode::ShiftLeft, KeyCode::ShiftRight];
        Self {
            just_pressed: keyboard.any_just_pressed(keys) || mouse.just_pressed(MouseButton::Right),
            held: keyboard.any_pressed(keys) || mouse.pressed(MouseButton::Right),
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
        if !can_load || !buttons.held {
            self.started_step = None;
        } else if buttons.just_pressed && self.started_step.is_none() {
            self.started_step = Some(step);
        }
    }

    /// The load start a swing carries; the swing ends the load.
    pub fn take_for_swing(&mut self) -> Option<u64> {
        self.started_step.take()
    }
}

fn map_swing_input(
    initialization: Res<Initialization>,
    clock: Res<RuleClock>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut load: ResMut<LoadControl>,
    mut swing_writer: MessageWriter<SwingRequested>,
) {
    let state = initialization.state();
    // The load is read first, so a load and a swing on the same step give `held = 0`: unloaded.
    load.update(LoadButtons::read(&keyboard, &mouse), state, clock.step());

    let requested = should_request_swing(
        keyboard.just_pressed(KeyCode::Space),
        mouse.just_pressed(MouseButton::Left),
    );

    // Clicks on Title/Paused buttons must not become swings when the round resumes this frame.
    if requested && state == RoundState::PitchInFlight {
        swing_writer.write(SwingRequested {
            fixed_step: clock.step(),
            load_started_step: load.take_for_swing(),
        });
    }
}

pub fn should_request_swing(space_pressed: bool, primary_mouse_pressed: bool) -> bool {
    space_pressed || primary_mouse_pressed
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use super::{LoadButtons, LoadControl, should_request_swing};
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
    fn accepts_space_or_primary_mouse_as_swing_triggers() {
        assert!(should_request_swing(true, false));
        assert!(should_request_swing(false, true));
        assert!(should_request_swing(true, true));
        assert!(!should_request_swing(false, false));
    }

    #[test]
    fn shift_on_either_side_or_the_right_button_is_a_load_button() {
        for key in [KeyCode::ShiftLeft, KeyCode::ShiftRight] {
            let mut keyboard = ButtonInput::<KeyCode>::default();
            keyboard.press(key);
            let buttons = LoadButtons::read(&keyboard, &ButtonInput::default());
            assert_eq!(buttons, PRESS, "{key:?}");
        }
        let mut mouse = ButtonInput::<MouseButton>::default();
        mouse.press(MouseButton::Right);
        assert_eq!(LoadButtons::read(&ButtonInput::default(), &mouse), PRESS);

        // Pressing a held key again (key repeat) is not a fresh press.
        let mut keyboard = ButtonInput::<KeyCode>::default();
        keyboard.press(KeyCode::ShiftLeft);
        keyboard.clear();
        keyboard.press(KeyCode::ShiftLeft);
        assert_eq!(LoadButtons::read(&keyboard, &ButtonInput::default()), HOLD);
        // The left button and Space are swings, not loads.
        let mut mouse = ButtonInput::<MouseButton>::default();
        mouse.press(MouseButton::Left);
        let mut keyboard = ButtonInput::<KeyCode>::default();
        keyboard.press(KeyCode::Space);
        assert_eq!(LoadButtons::read(&keyboard, &mouse), RELEASE);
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
        assert_eq!(load.take_for_swing(), None, "a later swing is unloaded");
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
        assert_eq!(load.take_for_swing(), Some(200));
        assert_eq!(load.started_step(), None);
        assert_eq!(LoadState::at(260, Some(200)), LoadState::Full);
    }

    #[test]
    fn a_load_and_a_swing_on_the_same_step_give_an_unloaded_swing() {
        let mut load = LoadControl::default();
        load.update(PRESS, RoundState::PitchInFlight, 300);
        let started = load.take_for_swing();
        assert_eq!(started, Some(300));
        assert_eq!(LoadState::at(300, started), LoadState::None);
    }
}
