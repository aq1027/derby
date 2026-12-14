# Research: Touch and Mobile Controls

**Feature**: [spec.md](spec.md) | **Plan**: [plan.md](plan.md) | **Date**: 2026-12-13

Findings come from reading the locked crate sources (`winit 0.30.13`, `bevy_winit`, `bevy_input`,
`bevy_ui`, `cpal 0.17.3`, all at the versions in `Cargo.lock`) and the game's own code. Items marked
"verify" are checked on real devices in [quickstart.md](quickstart.md) before release.

## R1. How touches reach the game in the browser

**Decision**: Read touches from Bevy's `Touches` resource. Nothing else is needed to receive them.

**Findings**: winit's web backend listens to pointer events on the canvas. For `pointerType ==
"touch"` it sends only touch events (`Started`, `Moved`, `Ended`, `Cancelled` from `pointercancel`)
with the pointer id and position, and **never** a mouse event (`web_sys/pointer.rs`). bevy_winit turns
them into `TouchInput` messages, and `bevy_input` keeps the `Touches` resource with per-id
`just_pressed`, `just_released`, `just_canceled`, `start_position` and `position`. So:

- A tap never fires `MouseButton::Left`. The existing swing path (`Space` or left click) and the
  load path (Shift or right button) are untouched by touch, and nothing is counted twice.
- The window's cursor position never moves for a touch, so no button looks hovered after a tap
  (FR-010 holds with no extra work). A touchscreen laptop keeps its last mouse hover, as today.
- Touch positions are logical pixels, the same space as `Window::width()`/`height()`.

**Alternatives considered**: Listening to DOM touch events in JS and forwarding them: rejected,
duplicates what winit already does. `bevy_picking` touch pointers: rejected, the game's buttons use
their own hit test (R3) and picking is not in the enabled features.

## R2. Touch gestures map onto the existing load and swing controls

**Decision**: A small pure state machine, `TouchGestures`, turns each frame's touches into the same two
signals the keyboard and mouse give today, and feeds them into the existing code:

- `LoadButtons { just_pressed, held }` gains the touch part: `just_pressed` is true when a touch
  starts in the load zone this frame; `held` is true while any touch that started in the load zone is
  still down. `LoadControl::update` is unchanged, so every load rule (fresh press only while Ready or
  PitchInFlight, release or cancel clears, pause clears, key repeat never restarts) applies to touch
  for free, including the clarified resting-thumb rule (FR-003b).
- `should_request_swing` gains a third input: a touch started in the swing zone this frame.

Each touch is classified once, from its **start position**, as Control, Load or Swing, and keeps that
class until it ends (FR-003a). The zone line is the horizontal middle of the window; `TouchZones`
(R9) picks which half loads. A touch whose start lands on a visible in-round touch control (the pause
control) is Control and is ignored by gameplay (FR-006).

Because the swing request is still made in `map_swing_input`, which reads the round state before any
UI request applies, a tap on Title, Paused or Results buttons can never also swing (the spec 001 rule).
A load-zone touch held from a menu into play is not a fresh press in Ready, so it never loads.

Several touches in one frame: a load start and a swing start on the same frame give an unloaded swing,
the existing same-step rule. Extra swing-zone touches during a pitch are harmless: the rules already
accept one swing per pitch.

**Alternatives considered**: A separate touch load timer: rejected, two clocks could disagree with the
gauge and the rules. Classifying by current position: rejected by the clarification (a sliding thumb
must not change zones).

## R3. On-screen buttons do not respond to touch today

**Decision**: Extend `widgets::update_buttons` so a touch that starts inside a button fires it, using
the same hit test as the mouse and the same "fire on press" rule. While that touch stays down over the
button, the button shows its pressed look.

**Findings**: `update_buttons` hit-tests `Window::physical_cursor_position()` and fires on
`MouseButton::Left` just pressed. A touch moves neither, so **every button is dead on a phone**: this is
the main blocker for US1 and US3. Touch positions are logical, so they are multiplied by the window's
scale factor before the physical hit test. Only the topmost enabled button fires, as for a click.

**Alternatives considered**: Turning on Bevy's `Interaction`/picking for buttons: rejected, it would
replace a tested custom widget system for one input.

## R4. Phones, tablets and touchscreen laptops

**Decision**: `InputMode { touch_primary, touch_seen }`, where touch controls show when either is true.

- `touch_primary` is read once at startup from the media query `(hover: none) and (pointer:
  coarse)`, true on phones and tablets. web-sys `MediaQueryList` is already enabled for the
  reduced-motion query, so no new features are needed. Native builds report false.
- `touch_seen` turns on at the first touch of the visit and stays on (spec edge case).

An iPad with a trackpad reports a fine pointer, so it behaves like a touchscreen laptop: touch controls
appear after its first touch. That is acceptable under FR-018.

## R5. Browser gestures, safe areas and the address bar (web shell only)

**Decision**: Handle all of it in `web/index.html` CSS, with no Rust:

- `canvas { touch-action: none }` stops scroll, pinch and double-tap zoom on the game. winit does not
  set it, and its `pointerdown` `preventDefault` only stops text selection.
- `html, body { overscroll-behavior: none }` stops pull-to-refresh and overscroll bounce.
- `user-select: none`, `-webkit-user-select: none`, `-webkit-touch-callout: none` and
  `-webkit-tap-highlight-color: transparent` on the body stop selection, the long-press callout and
  the grey tap flash. The existing `contextmenu` handler already blocks the long-press menu on the
  canvas.
- `viewport-fit=cover` in the viewport meta plus `padding: env(safe-area-inset-*)` on the body, with
  the canvas filling the padded box, keeps the whole game clear of notches, rounded corners and the
  home indicator (FR-013). The strips show the theme's page background.
- `height: 100dvh` (falling back to `100%`) makes the body follow the visible height as the address
  bar shows and hides; winit's resize observer resizes the canvas.

**Known limit**: iOS Safari's swipe-back gesture from the screen edge cannot be blocked by a page. It
only acts when there is history to go back to, which there is not on a fresh visit or an installed
game.

## R6. Landscape only

**Decision**: Three layers:

1. `manifest.webmanifest` `"orientation": "landscape"`, so the installed game opens and stays in
   landscape on Android. iOS ignores it.
2. A **rotate overlay** in the game: when `touch_primary` and the window is taller than wide, a
   full-screen panel says "Rotate your device", covers everything, and swallows input. Entering
   portrait with a round in progress sends the existing `SuspendRequested` (the hidden-tab message), so
   the round pauses and any load ends. Rotating back shows the pause menu.
3. Desktop windows are never affected, whatever their shape (FR-014).

**Alternatives considered**: `screen.orientation.lock()`: rejected, it only works in fullscreen on
Android and not at all on iOS. An HTML overlay in the shell: rejected, the game's own overlay follows
the theme and the round state.

## R7. Menus must fit a phone held sideways

**Decision**: A **compact layout** for windows less than 540 logical pixels tall. Supported desktop
windows start at 960x540, so PC layouts are unchanged (FR-017). In compact layout:

- Settings lays its rows out in **two columns** and drops the preview panel.
- ~~Results shows the 10 swings as **two side-by-side tables** (swings 1–5 and 6–10).~~ Reverted
  after release: the half-width columns overlapped on a phone, so Results keeps one full-width
  table and its area scrolls (contracts/touch-ui.md `Compact layout`).
- Title and Paused put the controls list **beside** the buttons instead of below them.
- The HUD is unchanged apart from the touch additions (R8); the scoreboard and score bug already fit.

**Findings**: a phone in landscape is about 330–410 logical pixels tall in the browser (address bar
shown) and 360–430 installed. The UI scale (`ui_scale_for`) is height/720 with a floor of 0.75, so a
phone gets 0.75, the same as a 540-tall desktop window, but has only 60–75% of that height. The current
one-column Settings panel with eight 44-pixel rows needs about 460 logical pixels; two columns need
about 300. Shrinking the UI further was rejected: at a scale of 0.5 body text drops to about 8 pixels
and buttons fall far below the touch minimum.

**Verify**: at 740x360 (small Android, browser bars shown), 844x390 (iPhone), and 1024x768 (iPad),
every screen fits at every interface size, using Chrome DevTools device mode first and the real devices
last. If Large does not fit on the smallest phone, the plan records it and caps the compact layout's
size factor at Medium; that is decided at the browser check, not guessed now.

## R8. Touch-only UI pieces

**Decision**:

- **Pause control**: a button in the HUD's top-right corner during a round (the scoreboard is top-left,
  the controls reminder bottom-left, the gauge and meter center). It draws two bars with nodes rather
  than a glyph, so no font needs a pause character, and it fires `UiAction::Pause` through the existing
  dispatcher. It carries a `TouchControl` marker that R2's classifier uses.
- **Minimum touch size**: while touch controls show, every `UiButton` gets a minimum width and height of
  44 logical pixels (`44 / UiScale` in node units, since `Val::Px` is multiplied by `UiScale`), and
  menu gaps get at least 8 logical pixels (FR-009).
- **Zone labels**: faint "Load" and "Swing" captions centred in each half, shown from the start of a
  round and fading out over 0.5 s once the fourth pitch is ready; hidden at once with reduced motion.
  They sit below the meter row so they never cover the batter, pitcher or pitch.
- **Touch wording**: the controls reminder reads "Left: load  |  Right: swing  |  Pause: top right"
  (sides follow `TouchZones`), and the title and pause controls lists name the zones, the pause control,
  and the Settings rows that replace M, V and C.

## R9. Touch zones setting and settings version 4

**Decision**: `PlayerSettings` version 3 → 4 adds `touch_zones: TouchZones` (`"left_loads"` default,
`"right_loads"`). Versions 1–3 load with the default. The Settings row "Touch zones" is a stepper (either
arrow flips it, like Camera), placed last, and has `Display::None` and no focus stop unless touch
controls show, so the PC panel and its focus order are unchanged. Restore defaults resets it.

## R10. Sound on phones

**Decision**: Add a small shim to the web shell that records every `AudioContext` the page creates and
calls `resume()` on each one inside the first `pointerup`, `touchend` and `keydown` handlers, then
removes itself.

**Findings**: cpal's web backend creates its `AudioContext` when Bevy's audio output starts, before
any gesture, and calls `resume()` once at that point. iOS Safari only starts a context when `resume()`
runs inside a user-gesture handler, so without the shim sound may never start there. Desktop Chrome
already works, and the shim is harmless where it is not needed. The iPhone's silent switch mutes Web
Audio; that is system behaviour, not worked around.

**Verify**: sound plays after the first tap on Android Chrome and iOS Safari.

## R11. Testing on phones from this setup

**Decision**:

- **Android**: USB debugging with Chrome's `chrome://inspect` **port forwarding** of `localhost:8080`.
  The phone then opens `http://localhost:8080`, which counts as a secure context, so the service worker,
  install and offline checks work, and DevTools gives the console for the perf script. This also avoids
  WSL2's network isolation.
- **iPhone and iPad**: there is no Web Inspector without a Mac. Use the published GitHub Pages site
  (HTTPS), which needs a GitHub repository and remote, an owner action outside the code. Until then,
  `trunk serve --address 0.0.0.0` reached over the local network works for US1–US4 (not install or
  offline); under WSL2 that needs mirrored networking or a Windows port proxy.
- **Perf script on phones**: run it as a bookmarklet built from `tests/t062-perf-console.js`, and paste
  `derbyPerf.report()` from the clipboard. The script learns touch: a touch `pointerdown` in the swing
  half counts as a swing input, one in the load half does not.
- **Layout first**: Chrome DevTools device mode (with touch emulation) on the PC for every phone-size
  layout check, before the real devices.

## R12. Performance on phones

**Decision**: Measure first, change nothing speculatively (principle V). The game renders at the
device pixel ratio (up to 3 on phones), which costs more on a phone GPU. If the test phones miss 60 fps
for 95% of frames, the fallback is to cap the render resolution on touch-primary devices, researched
then. The result is recorded either way (SC-003).

## R13. Download size budget

**Decision**: Budget 2% of the spec 005 release `.wasm` (9,345,597 bytes): at most **186,912 bytes** of
growth. The feature adds no crates, no assets and no web-sys features; the shell CSS and JS are a few
hundred bytes.
