# Quickstart: Touch and Mobile Controls

Prerequisites, setup, release build, and subpath testing are unchanged from
[spec 001's quickstart](../001-browser-home-run-game/quickstart.md). Phone testing setup is below.

## Baseline

This branch starts from `main` at `97c6c65` (spec 005 complete), where spec 005's polish gates measured
(research R13):

| Measure | Baseline |
|---------|----------|
| Release `.wasm` (`trunk build --release`) | 9,345,597 bytes |
| Audio (`dist/assets/audio/*.wav`) | 109,188 bytes |
| `cargo test` | 321 passed, 1 ignored (305 lib + 16 `round_flow`) |
| 2% budget (SC-008) | 186,912 bytes of growth |

The golden round `spec_003_golden_round_is_unchanged` in `tests/round_flow.rs` holds the rule results
this feature must keep (FR-020, SC-006). Do not edit its expected values.

## Tests

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo check --target wasm32-unknown-unknown
```

Expected: the checks in [contracts/touch-input.md](contracts/touch-input.md) and
[contracts/touch-ui.md](contracts/touch-ui.md) pass; every existing test passes unchanged.

**Recorded (T047, 2026-12-13, commit 96fd17f)**: `cargo fmt --check` clean; `cargo clippy --all-targets
-- -D warnings` no warnings; `cargo test` 419 passed, 1 ignored (402 lib + 17 `round_flow`; baseline
321); `cargo check --target wasm32-unknown-unknown` clean.

## Theme Audit

Unchanged from spec 002: the grep in
[spec 002's quickstart](../002-unified-game-ui/quickstart.md#theme-audit-sc-001) must print nothing.

**Recorded (T046, 2026-12-13, commit 96fd17f)**: no output; nothing to fix.

## Reaching the game from a phone (research R11)

**Android (Chrome)**, recommended first:

1. On the phone, turn on Developer options and USB debugging; connect it to the PC by USB.
2. In desktop Chrome open `chrome://inspect/#devices`, tick **Discover USB devices**, open **Port
   forwarding**, and add `8080` → `localhost:8080`.
3. Run `trunk serve` on the PC. On the phone open `http://localhost:8080/`. It counts as a secure
   context, so install and offline checks work here too.
4. `chrome://inspect` lists the phone's tab: **inspect** gives its console for the perf script.

**iPhone and iPad (Safari)**: use the published GitHub Pages site,
<https://aq1027.github.io/derby/> (deployed from `main` by `.github/workflows/deploy-pages.yml`;
first published 2026-12-13, T043). Before that, `trunk serve --address 0.0.0.0` over Wi-Fi covers steps 2–6 but not
install or offline; under WSL2 this needs mirrored networking or a Windows port proxy for port 8080.

**Layout first on the PC**: Chrome DevTools device toolbar (Ctrl+Shift+M) with a phone preset and touch
emulation covers the layout checks in step 7 before real devices.

## Browser and device walkthrough

Record each step in `tests/browser-smoke.md` with browser and version, device, viewport, input method,
and result. Clear `derby.settings` first.

1. **Desktop regression (US4, SC-006)**: Chrome 1280x720 and 960x540, keyboard and mouse only. Play a
   round with every key and the mouse, open Settings: no pause control, no zone labels, no Touch zones
   row, reminder and controls lists exactly as spec 005. Repeat in Firefox and Edge.
2. **Touch round (US1)**: on an Android phone in landscape, tap Start (no swing), swing at all 10 pitches
   by tapping the right half, tap Play again, then Title. Try a quick double tap, a long press and a
   two-finger pinch during the round: no zoom, scroll, refresh, selection, callout or browser menu
   (SC-004). Switch apps mid-round: the round is paused on return. Sound plays after the first tap.
3. **Touch load (US2)**: hold the left half before a pitch: the gauge appears and fills; swing with the
   right half: the Load column matches the hold, as with Shift. Rest the left thumb from before the
   pitch is ready and swing: Load reads None. Lift the load thumb before swinging: the load ends. Slide
   a load thumb onto the right half: no swing. Zone labels show for pitches 1–3 and fade at the 4th;
   with reduced motion they disappear at once.
4. **Touch menus (US3)**: pause with the top-right control mid-pitch (no swing), open Settings, change
   every row by tap, set Touch zones to "Right loads" and check the sides swap on resume and after a
   reload, Restore defaults, Back, Resume, then pause, Restart, pause, Title. No button stays
   highlighted after a tap; every control is hit on the first try in at least 9 of 10 taps (SC-005).
5. **Touchscreen laptop (US4)**, if available: keyboard-and-mouse screens until the first touch, then
   touch UI; keys, mouse and touch all work in one round. Press M to mute, then raise Volume by tap in
   Settings: sound comes back on (FR-008a).
6. **Rotation (FR-014)**: turn the phone to portrait mid-round: the rotate overlay covers the game and
   the round pauses; turn back: the pause menu shows. Open the game in portrait: the overlay shows until
   it is turned.
7. **Layout (FR-009, FR-013)**: at 740x360, 844x390 and 1024x768 with touch UI, every theme and every
   interface size, check the fit rules in [contracts/touch-ui.md](contracts/touch-ui.md#fit-checks-quickstart):
   compact Settings, Results, Title and Paused fit; nothing sits under a notch or the home indicator;
   showing and hiding the address bar never cuts the game off.
8. **iPhone and iPad (FR-022)**: repeat steps 2–4, 6 and 7 in Safari.
9. **Install and offline (US5)**: add to the home screen on Android (and on iOS from the published
   site), open it: full screen, landscape. Turn on airplane mode and open it again: a full round plays.
10. **Performance (SC-002, SC-003)**: on each test device, run the perf script (as a bookmarklet built
    from `tests/t062-perf-console.js`, or through `chrome://inspect` on Android) during a round of touch
    play in the Retro Arcade theme, then `copy(derbyPerf.report())`. Pass: 95% of frames at 60 fps and
    every touch swing shown within 100 ms. Record any device that falls short with its numbers.
11. **Playtest (SC-001, SC-007)**: a first-time player finishes a touch round in under 3 minutes with no
    help beyond the on-screen controls list; the owner judges whether timing a swing by touch feels as
    fair as Space or a click.

## Size (SC-008)

```sh
trunk build --release
```

Compare `dist/*.wasm` against 9,345,597 bytes: growth must be at most 186,912 bytes. Audio is
unchanged.

**Recorded (T048, 2026-12-13, commit 96fd17f, trunk 0.22.2 as in CI)**:

| Measure | Baseline (`97c6c65`) | `main` rebuilt here (`fbb1046`) | This branch | Growth vs baseline |
|---------|----------------------|---------------------------------|-------------|--------------------|
| Release `.wasm` (`dist/*_bg.wasm`, gzip) | 9,345,597 bytes | 9,347,984 bytes | 9,386,951 bytes | +41,354 bytes |
| Release `.wasm` unpacked | | 29,250,833 bytes | 29,394,255 bytes | |
| Audio (`dist/assets/audio/*.wav`) | 109,188 bytes | 109,188 bytes | 109,188 bytes | 0 |

Growth is 41,354 bytes (0.44% of the baseline), within the 186,912-byte budget (+38,967 against
`main` rebuilt here). Note: with trunk 0.22, `data-compression-algorithm="gzip"` in `web/index.html`
makes `dist/*_bg.wasm` a gzip file that the loader unpacks in the browser, so every recorded `.wasm`
size here and in earlier specs is the gzipped size. Trunk 0.21 ignores that attribute and writes the
raw ~29 MB wasm, which is not comparable; build with trunk 0.22.2 as CI does.
