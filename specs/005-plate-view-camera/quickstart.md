# Quickstart: Plate-View Camera

Prerequisites, setup, release build, and subpath testing are unchanged from
[spec 001's quickstart](../001-browser-home-run-game/quickstart.md).

## Baseline

This branch starts from `main` at `01e7145`, whose code is identical to `528870e`, where spec 004's
polish gates measured (research R13):

| Measure | Baseline |
|---------|----------|
| Release `.wasm` (`trunk build --release`) | 9,332,906 bytes |
| Audio (`dist/assets/audio/*.wav`) | 109,188 bytes |
| `cargo test` | 281 passed, 1 ignored (266 lib + 15 `round_flow`) |
| 2% budget (SC-008) | 186,658 bytes of growth |

The golden round `spec_003_golden_round_is_unchanged` in `tests/round_flow.rs` already holds the rule
results this feature must keep (SC-007). Do not edit its expected values.

## Tests

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

Expected: the checks in [contracts/plate-view.md](contracts/plate-view.md) and
[contracts/camera-setting.md](contracts/camera-setting.md) pass; spec 004's camera, figure, and golden
tests pass unchanged.

**Recorded (T032, 2026-12-13, commit `9d498cf`)**: `cargo fmt --check` clean; `cargo clippy
--all-targets -- -D warnings` clean; `cargo test` 321 passed, 1 ignored (305 lib + 16 `round_flow`),
up from the baseline's 281. The golden round passes with its expectations unchanged.

## Theme Audit

Unchanged from spec 002: the grep in
[spec 002's quickstart](../002-unified-game-ui/quickstart.md#theme-audit-sc-001) must print nothing.
The new settings row reads its text and sizes through roles like the other rows.

**Recorded (T031, 2026-12-13, commit `9d498cf`)**: no output; nothing to fix.

## Size Budget (SC-008)

```sh
trunk build --release
stat -c %s dist/*_bg.wasm
du -cb dist/assets/audio/*.wav | tail -1
```

Expected: growth in `.wasm` plus audio bytes at most 186,658 bytes. No new assets.

**Recorded (T033, 2026-12-13, commit `9d498cf`)**:

| Measure | Baseline | Now | Growth |
|---------|----------|-----|--------|
| Release `.wasm` | 9,332,906 bytes | 9,345,597 bytes | +12,691 bytes |
| Audio | 109,188 bytes | 109,188 bytes | 0 |
| Total growth | | | 12,691 bytes, 0.14% of the baseline `.wasm` |

Within the 2% budget (186,658 bytes), using about 7% of it. No new assets.

## Browser Walkthrough (record in `tests/browser-smoke.md`)

Ballpark theme, Medium size, 1280x720, Chrome; record browser, viewport, input method, theme, size,
and result. Clear `derby.settings` first, or use a fresh profile, to see the default view.

1. Start a round: the plate view is used. The plate is centered near the bottom, the batter stands in
   the left box, the pitcher winds up in the distance, and no catcher is drawn. The windup and release
   are easy to follow.
2. Watch a pitch come in: the ball grows as it nears and is never hidden. Start the load at the release
   and swing at the ideal moment: `FULL`, and the timing feels at least as readable as from the side.
3. Swing far too early and far too late, and let one pitch go: the bat misses, and the ball passes the
   plate and leaves the bottom of the screen. It never fills the screen.
4. Hit grounders, line drives, fly balls, a foul to each side, a pop-up, and a home run: the contact is
   seen from behind the plate, then the camera rises and turns from home to follow the ball, which stays
   in view to its landing; the landing marker and distance read clearly. The camera is back behind the
   plate, still, before the next windup.
5. Turn reduced motion on (V): on a hit the view cuts to a still raised view showing the whole flight,
   then cuts back for the next pitch. Camera shake stays off.
6. Press C during a pitch: the view flips to the side view, which looks and plays as before this
   feature; the pitch, load, and swing are unaffected. Press C during a follow: the view flips with the
   ball in view. Open Settings: the row reads "Camera: Side view"; change it back.
7. Reload the page: the last camera choice is kept. Repeat step 6's C key and Camera row in Firefox
   and Edge: the C key is new player input, so it is checked on every target browser (constitution).
8. Check the plate view in every theme at 960x540 and 2560x1440 and at every interface size: the
   plate, both batter's boxes, the batter, the pitcher, and the pitch stay clear of the scoreboard, the
   controls reminder, and the load gauge.
9. Run `tests/t062-perf-console.js` (copied fresh from the repo) during a round in Retro Arcade on the
   desktop itself, once in each view, and switch the camera with C and with the Settings row several
   times: frame rate, swing latency, and camera-switch time (within 100 ms) pass (SC-005, SC-006,
   SC-008).
10. Playtest (SC-009): is the pitch as easy or easier to time from the plate view than from the side,
    and does following the hit make it more exciting to watch? Does the ball's replay speed need a
    retune in this view (owner's call, a follow-up if so)?
