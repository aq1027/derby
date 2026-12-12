# Research: Unified Game UI

**Feature**: [spec.md](spec.md) | **Plan**: [plan.md](plan.md) | **Date**: 2026-12-10

Each entry records a decision, why it was chosen, and what was rejected. No `NEEDS CLARIFICATION`
items remain.

## R1. Widget and input foundation

**Decision**: Enable Bevy 0.20.1's own `bevy_ui_widgets` and `ui_picking` features. Use the headless
`Button` widget (with its `Activate` event) for every action, picking `Hovered` and `Pressed` state for
hover and pressed styling, and `bevy_input_focus` (`InputFocus`, `InputFocusVisible`, `TabIndex`,
`TabGroup`, tab navigation) for keyboard focus. Steppers (theme, volume, interface size, reduced
motion) are a small project component built from two Buttons and a value label, with Left/Right
handled for the focused stepper.

**Rationale**: These come from the Bevy version already pinned, so no new crate is added (constitution
V). They provide keyboard activation, focus traversal, and hover/pressed state that the current manual
hit test (`handle_action_button_clicks` in `src/presentation/ui.rs`) would otherwise reimplement.
`bevy_ui` 0.20 no longer has the old `Interaction` component, so picking is the supported route for
hover state.

**Gate**: Task 1 measures the release `.wasm` size with the features on. If growth exceeds 250 KB
compressed (about half the SC-007 budget, leaving room for typefaces), fall back to extending the
existing hit test with cursor-position hover and a hand-written focus list. Both paths expose the same
`UiAction` messages, so screens do not change.

**Gate result (T002, 2026-12-10)**: release `.wasm` file size (already gzip-compressed by Trunk),
measured against the 9,189,404-byte baseline:

| Features added | `.wasm` bytes | Growth |
|----------------|---------------|--------|
| none (baseline) | 9,189,404 | – |
| `ui_picking` only | 9,443,486 | +254,082 |
| `bevy_ui_widgets` only | 9,522,412 | +333,008 |
| both | 9,632,680 | +443,276 |

Every option exceeds the 250 KB gate, and both features together would consume almost the whole
SC-007 budget before any typeface. **Chosen path: fallback.** `Cargo.toml` keeps the spec 001 feature
list. `src/presentation/ui/widgets.rs` extends the spec 001 hit test: it computes hover and pressed state
from the cursor position against each button's computed node rectangle and fires on press, as in spec
001. A hand-written focus list (ordered by a project `FocusOrder` component) replaces `TabIndex` and
`TabGroup`. The swing guard in `map_swing_input` still consumes the click that starts or resumes play.

**Rejected**:
- `bevy_feathers`: experimental, editor-oriented look with its own fixed token set; it would fight
  four distinct game themes and adds more code than needed.
- A web-DOM overlay (HTML/CSS menus above the canvas): splits the UI across two technologies, breaks
  the native build parity required by 001's architecture, and complicates pointer-swing routing.
- Third-party UI crates (egui, etc.): new dependency and a second rendering path for a modest UI.

## R2. Theme architecture

**Decision**: A `Theme` is a plain Rust value of tokens (palette, type, spacing, edges, component
styles) returned by `Theme::get(ThemeId)` from `src/presentation/theme.rs`. UI entities carry
*role* components (`SurfaceRole`, `TextRole`, `ButtonRole`, ...) instead of colors or sizes. One
restyle system applies the active theme's tokens to every role-tagged entity when the theme or
interface size changes, or when a role-tagged entity is spawned.

**Rationale**: Roles make SC-001 enforceable: `Color::srgb`, `font_size`, and `Val::Px` literals may
appear only in `theme.rs` (checked by a grep in quickstart). Restyling in place switches themes inside
one frame (SC-010) without despawning screens or replaying animations (edge case). Tokens as plain
data allow unit tests for contrast (SC-004) and completeness. Because font handles only exist at
runtime, a theme names its faces with a `FontFace` enum, and a `GameFonts` resource resolves each face
to its loaded handle (see data-model.md Theme).

**Rejected**:
- Rebuilding every screen on theme change: simple but replays entrance animations and sounds, and
  loses focus position.
- Theme files loaded as assets (RON/JSON): adds a loader and a failure mode for four fixed themes;
  compile-time values are smaller and testable.

## R3. The four themes

**Decision** (token values are finalized in `contracts/theme-tokens.md` and must pass contrast tests):

| Theme | Surfaces | Text | Accent | Edges | Typeface role |
|-------|----------|------|--------|-------|---------------|
| Ballpark Scoreboard (default) | Deep navy, opaque | Warm off-white | Scoreboard gold | 4 px radius, 2 px gold frame on primary panels | Condensed bold display face for headings and numerals |
| TV Broadcast | Translucent charcoal (85% opacity) | White | Electric blue edge strip, red secondary | Square corners, 6 px colored left strip | Condensed sans |
| Clean Minimal | Dark slate cards | Soft white | Soft field green | 12 px radius, hairline border | Built-in default face (no extra download) |
| Retro Arcade | Near-black with hard 4 px offset shadow | Bright white | Neon magenta, cyan secondary | Square corners, 3 px solid border | Pixel face |

**Revision (2026-12-11, after playtest)**: the first Clean Minimal (light warm-grey cards over a
warm-white dim) washed the screen white, and TV Broadcast, differing from the others only in colors
and a strip, read as a plain game UI. Clean Minimal moved to dark slate cards with a dark dim.
TV Broadcast gained a `layout` token: a one-bar score bug and a tagged result banner, spawned
alongside the cards and shown by theme, so a switch still restyles in place (R2).

Timing-class colors are defined per theme (Early, Ideal, Late, Foul, Miss, Home run), each paired with
a text label and, on the meter, a marker shape, so color is never the only signal (FR-016).

## R4. Typefaces and size budget

**Decision**: Bundle at most three SIL Open Font License typefaces, subset to Basic Latin plus the few
symbols the UI uses, as TTF under `assets/fonts/`: a condensed display face (Ballpark), a condensed
sans (Broadcast), and a pixel face (Arcade). Clean Minimal uses Bevy's built-in default font. Candidate
families: Oswald or Bebas Neue (Ballpark), Barlow Condensed (Broadcast), Press Start 2P (Arcade). Final
picks are made by subset size and legibility at 14 px.

All typefaces are preloaded with the other game assets so a theme switch needs no network access and
completes within SC-010. Each subset target is 40 KB or less; the combined budget, including any WASM
growth from R1, must stay within SC-007's 5% (about 450 KB for the current 9.1 MB build).

**Download note**: Fetching font files is a download from a third-party source and needs the project
owner's approval at implementation time; the provenance table in `assets/README.md` records source URL,
license, and subset command for each file.

**Rejected**: Shipping full font files (100-300 KB each), and system font discovery (inconsistent
across machines and not available in WebAssembly).

## R5. Settings storage and migration

**Decision**: Bump `PlayerSettings` to schema version 2 under the same `derby.settings` key. New fields
use serde defaults, so a version 1 value deserializes with its `sound_enabled` and `reduced_motion`
kept and new settings defaulted. `sound_enabled` stays as the mute flag for compatibility. Unknown theme
or size strings fall back to defaults per field rather than discarding the whole record. Details:
[contracts/settings-storage.md](contracts/settings-storage.md).

**Rationale**: Meets FR-015 and the migration edge case without a second storage key. The current code
throws away any value whose version is not 1, which would silently reset players after the upgrade.

## R6. Volume model

**Decision**: `volume_percent` from 0 to 100 in steps of 10, default 50. Playback gain is
`0.2 × volume_percent / 100`, so the default 50% equals the spec 001 linear gain of 0.1 (FR-020). `M`
toggles mute; unmuting at 0% sets volume to the default. A short sample cue (the contact sound) plays
when volume changes in settings, unless muted.

**Rejected**: A continuous slider (harder to operate by keyboard; 10% steps are enough), and a
logarithmic curve (unnecessary at this quiet ceiling; can be tuned later without changing storage).

## R7. Interface scaling

**Decision**: Set Bevy's `UiScale` to `viewport_factor × size_factor`, where `viewport_factor` is the
logical window height divided by 720, clamped to 0.75-2.0, and `size_factor` is 0.85 (Small), 1.0
(Medium), or 1.2 (Large). All token sizes are authored at 1280x720. Recompute on window resize and on
setting change.

**Rationale**: One multiplier keeps layout proportions identical across sizes (FR-019, SC-006); panels
use percentage widths with max-width tokens so Large at 960x540 still fits.

## R8. Timing meter data

**Decision**: The meter reads the rule-owned `SwingResult::contact_offset()` (fixed steps from ideal)
plus the constant window bounds (start 57, ideal 72, end 87, ideal band ±6). Marker position =
`clamp(offset / 15, -1, 1)`: -1 is the early edge, +1 the late edge. Swings outside the window render
an "outside window" marker pinned beyond the edge. Only the early side occurs in play: after the
window the pitch expires unswung, so a late press reads as "no swing" (see data-model.md
TimingReading note, 2026-12-12). Pitches taken without a swing set a `swung = false`
flag on the swing log entry and render the "no swing" state. The flag is recorded by `app.rs` where it
already knows whether a result came from a swing request or window expiry, so `SwingResult` and the
rules are untouched (FR-020).

No meter or indicator is spawned or visible while a pitch is in flight (clarification 4).

## R9. Typed presentation snapshot (001 review groundwork)

**Decision**: Replace the stringly-typed fields of `PresentationSnapshot` (`timing_label: &'static
str`, matched as text in `ui.rs`, `animation.rs`, and `camera.rs`) with a typed `LastResultView`
holding `TimingClass`, an `Outcome` enum, distance, points, contact offset, and the `swung` flag. Add a
correct `pitch_number` and the round's `SwingLog`.

**Rationale**: Every new display (callout, meter, results table, sample HUD in settings) reads these
fields; typed values remove string-match bugs and give one place to fix the "Swing 0/10" off-by-one.

## R10. Input consolidation (001 review groundwork)

**Decision**: Move the Enter/Escape/R/M/V shortcuts, now split across `ui.rs`, `animation.rs`
(`toggle_sound_setting`), and `camera.rs` (`toggle_reduced_motion`), into one `presentation/ui/input_map.rs`
that turns keys into `UiAction` messages. Settings changes from keys and from menus then go through one
dispatcher, so the menus always show the state the shortcuts set. Swing input (`input.rs`) stays
separate and unchanged.

## R11. Loading page theme

**Decision**: An inline script in `web/index.html` reads `derby.settings` from local storage before
first paint and sets `data-theme` on `<html>`; CSS custom properties per theme mirror the Rust tokens,
and `@font-face` points to the same subset files under `assets/fonts/`. If storage is unreadable, the
default theme applies. A unit test in Rust compares the CSS variable values in `web/index.html` against
`Theme` tokens to prevent drift.

## R12. Settings overlay and round state

**Decision**: The settings menu is a UI-only overlay (`SettingsOverlay { return_to: Title | Paused }`),
not a new `RoundState`. Opening it from Paused keeps the round Paused, so the rule clock stays frozen
and nothing in `src/game/` changes. Escape and the Back action close the overlay before any pause
toggle is considered.
