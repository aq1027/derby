//! What the game tells the web page it runs in.

/// Tells the page that the game can be seen and played: it takes its loading screen away
/// (`web/index.html`, spec 010 data-model.md `Page state`). Nothing to do in a native build.
pub fn mark_ready() {
    #[cfg(target_arch = "wasm32")]
    if let Some(root) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.document_element())
        && root.set_attribute("data-ready", "").is_err()
    {
        bevy::log::warn!("The page could not be marked ready");
    }
}
