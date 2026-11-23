use bevy::prelude::*;
use bevy::time::Fixed;

use crate::game::{CoreGamePlugin, state::RoundState};

pub const FIXED_UPDATE_HZ: f64 = 120.0;

#[derive(Resource, Debug, PartialEq, Eq)]
struct Initialization {
    state: RoundState,
}

impl Default for Initialization {
    fn default() -> Self {
        Self {
            state: RoundState::Loading,
        }
    }
}

#[derive(Debug, Clone, Copy, Message)]
pub struct AssetsReady;

#[derive(Debug, Clone, Copy, Message)]
pub struct AssetsFailed;

pub fn build_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, CoreGamePlugin));
    configure_shared_app(&mut app);
    app
}

pub fn build_render_app() -> App {
    let mut app = App::new();
    app.add_plugins((DefaultPlugins, CoreGamePlugin));
    configure_shared_app(&mut app);
    app
}

fn configure_shared_app(app: &mut App) {
    app.init_resource::<Initialization>();
    app.add_message::<AssetsReady>();
    app.add_message::<AssetsFailed>();
    app.add_systems(Startup, configure_fixed_step);
    app.add_systems(Update, apply_asset_loading_result);
    crate::platform::visibility::add_visibility_systems(app);
}

fn configure_fixed_step(mut fixed_time: ResMut<Time<Fixed>>) {
    fixed_time.set_timestep_hz(FIXED_UPDATE_HZ);
}

fn apply_asset_loading_result(
    mut initialization: ResMut<Initialization>,
    mut assets_ready: MessageReader<AssetsReady>,
    mut assets_failed: MessageReader<AssetsFailed>,
) {
    if assets_failed.read().next().is_some() {
        initialization.state = RoundState::LoadFailure;
        return;
    }

    if assets_ready.read().next().is_some()
        && initialization.state.can_transition_to(RoundState::Title)
    {
        initialization.state = RoundState::Title;
    }
}

#[cfg(test)]
mod tests {
    use super::{AssetsFailed, AssetsReady, Initialization};
    use crate::game::state::RoundState;

    #[test]
    fn successful_load_enters_title_once() {
        let mut app = super::build_app();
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
        let mut app = super::build_app();
        app.world_mut().write_message(AssetsFailed);
        app.update();
        assert_eq!(
            app.world().resource::<Initialization>().state,
            RoundState::LoadFailure
        );
    }
}
