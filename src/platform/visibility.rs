use bevy::prelude::App;

#[cfg(target_arch = "wasm32")]
use bevy::prelude::{MessageWriter, ResMut, Resource, Update};

#[cfg(target_arch = "wasm32")]
use crate::game::SuspendRequested;

#[cfg(target_arch = "wasm32")]
#[derive(Resource, Default)]
struct BrowserVisibility {
    was_hidden: bool,
}

pub fn add_visibility_systems(app: &mut App) {
    #[cfg(target_arch = "wasm32")]
    {
        app.init_resource::<BrowserVisibility>();
        app.add_systems(Update, emit_pause_when_hidden);
    }

    #[cfg(not(target_arch = "wasm32"))]
    let _ = app;
}

#[cfg(target_arch = "wasm32")]
fn emit_pause_when_hidden(
    mut visibility: ResMut<BrowserVisibility>,
    mut suspend_requests: MessageWriter<SuspendRequested>,
) {
    let is_hidden = web_sys::window()
        .and_then(|window| window.document())
        .is_some_and(|document| document.hidden());

    if is_hidden && !visibility.was_hidden {
        suspend_requests.write(SuspendRequested);
    }

    visibility.was_hidden = is_hidden;
}
