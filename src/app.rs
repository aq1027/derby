use bevy::prelude::*;
use bevy::time::Fixed;

use crate::game::{PauseRequested, PitchResolved, RestartRound, StartRound, SwingRequested};

pub const FIXED_UPDATE_HZ: f64 = 120.0;

pub fn build_app() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.add_message::<StartRound>();
    app.add_message::<SwingRequested>();
    app.add_message::<PitchResolved>();
    app.add_message::<PauseRequested>();
    app.add_message::<RestartRound>();
    app.add_systems(Startup, configure_fixed_step);
    app
}

fn configure_fixed_step(mut fixed_time: ResMut<Time<Fixed>>) {
    fixed_time.set_timestep_hz(FIXED_UPDATE_HZ);
}
