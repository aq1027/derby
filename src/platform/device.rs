//! What kind of device the game runs on (spec 006, research R4).
//!
//! The one browser query here asks whether touch is the primary input: phones and tablets match
//! `(hover: none) and (pointer: coarse)`, so touch-only controls show from the first frame there.
//! Touchscreen laptops and an iPad with a trackpad report a fine pointer and do not match; they
//! show touch controls after their first touch instead (`presentation::touch::InputMode`).

/// Matches on phones and tablets: no hover and a coarse (finger) pointer.
#[cfg(target_arch = "wasm32")]
const TOUCH_PRIMARY_QUERY: &str = "(hover: none) and (pointer: coarse)";

/// Whether touch is this device's primary input. Read once at startup; false on any browser error.
#[cfg(target_arch = "wasm32")]
pub fn touch_primary() -> bool {
    web_sys::window()
        .and_then(|window| window.match_media(TOUCH_PRIMARY_QUERY).ok().flatten())
        .is_some_and(|query| query.matches())
}

/// Native builds are keyboard-and-mouse development builds, never touch-primary.
#[cfg(not(target_arch = "wasm32"))]
pub fn touch_primary() -> bool {
    false
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_native_build_is_never_touch_primary() {
        assert!(!super::touch_primary());
    }
}
