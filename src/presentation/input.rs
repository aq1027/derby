use bevy::prelude::*;

use crate::app::{GameRulesSet, Initialization, RuleClock};
use crate::game::{SwingRequested, state::RoundState};

pub struct GameplayInputPlugin;

impl Plugin for GameplayInputPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, map_swing_input.before(GameRulesSet));
    }
}

fn map_swing_input(
    initialization: Res<Initialization>,
    clock: Res<RuleClock>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut swing_writer: MessageWriter<SwingRequested>,
) {
    let requested = should_request_swing(
        keyboard.just_pressed(KeyCode::Space),
        mouse.just_pressed(MouseButton::Left),
    );

    // Clicks on Title/Paused buttons must not become swings when the round resumes this frame.
    if requested && initialization.state() == RoundState::PitchInFlight {
        swing_writer.write(SwingRequested {
            fixed_step: clock.step(),
            load_started_step: None,
        });
    }
}

pub fn should_request_swing(space_pressed: bool, primary_mouse_pressed: bool) -> bool {
    space_pressed || primary_mouse_pressed
}

#[cfg(test)]
mod tests {
    use super::should_request_swing;

    #[test]
    fn accepts_space_or_primary_mouse_as_swing_triggers() {
        assert!(should_request_swing(true, false));
        assert!(should_request_swing(false, true));
        assert!(should_request_swing(true, true));
        assert!(!should_request_swing(false, false));
    }
}
