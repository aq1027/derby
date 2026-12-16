# Quickstart: Clearer Pitches from the Plate View

Setup, release build and subpath testing are unchanged from
[spec 001's quickstart](../001-browser-home-run-game/quickstart.md). Phone access is unchanged from
[spec 006's quickstart](../006-touch-mobile-controls/quickstart.md).

## Baseline

This branch starts from `main` at `387e584`, the v0.2.0 release.

| Measure | Baseline |
|---------|----------|
| Release `.wasm` | 9,422,391 bytes |
| `cargo test` | 533 lib + 25 `round_flow` passed, 1 ignored |
| 2% budget | 188,447 bytes of growth |

## Tests

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo check --target wasm32-unknown-unknown
```

Expected: every check in [contracts/](contracts/) passes. Of the recorded values, only the middle pitch's batter poses may be
updated, once.

## Browser checks (Playwright)

```sh
cd tests/e2e && npm run build && npm test
```

Expected: every test passes on its devices.

## Playtest (owner, desktop and phone)

Record the browser, device, viewport, input and result in `tests/browser-smoke.md`.

### The batter's spot (after US1, with today's camera)

1. Medium: watch the inside corner. Is there clear space between the ball and the batter until it crosses?
2. Hit pitches all over the zone, early, on time and late. Does the bat look like it meets each one?
3. Hard: swing at pitches off the outside edge. Does the reach look natural?
4. Switch to the side view. Do the bigger boxes and the batter look right there?

### Heights (after US2)

5. Open a game saved by v0.2.0. It starts at the middle height with your other settings kept.
6. Press H in a round, including during a pitch and a hit. The view steps at once and nothing counts as a swing.
7. Step the Camera row in Settings by keyboard, mouse and touch. Reload: the choice is kept.
8. Let low strikes go at each height. Which one shows best that they are strikes? Are Middle and Low the right heights?
9. Hit a few at Low. Does the rise feel smooth? At Middle and Low, is the ball easy to pick up against the pitcher?
10. Miss at each height and check that the box, ring and line match what you saw.

### The end of the pitch (US3)

11. Let pitches go. Each ball disappears at the catcher. Is that better than flying on, or too sudden?
12. Swing late. Is the ball there for the bat?
13. Hard, at Middle: call 20 pitches you let go near the inside or bottom edge, before the game says. Aim for 16 (SC-008).
14. Do inside strikes still feel in on the hands (SC-009)?
15. **Decide**: is a closer camera still wanted? If so, follow
    [end-of-pitch.md](contracts/end-of-pitch.md).

The constants in [data-model.md](data-model.md) are the knobs for anything that feels off.

## Release gates

- `.wasm` growth within 188,447 bytes of the baseline.
- `cargo test`, fmt, clippy and the wasm check clean.
- Playwright smoke passes.
- 60 fps on the test devices.
- The playtest above, and the closer camera decision, recorded in `tests/browser-smoke.md`.

**Recorded (T031, 2026-12-16, commit `9dcca34`, trunk 0.22.2 as in CI)**:

| Gate | Result |
|------|--------|
| `cargo fmt --check` | clean |
| `cargo clippy --all-targets -- -D warnings` | clean |
| `cargo test` | 557 lib + 25 `round_flow` passed, 1 ignored (the `report_distribution` report) |
| `cargo check --target wasm32-unknown-unknown` | clean |
| Release `.wasm` | 9,423,444 bytes: +1,053 (0.01%), budget 188,447 |
| Playwright smoke | 23 passed, 1 skipped (the touch round on desktop), no retries |
| Frame rate, computer | 60.00 fps, no frame over 16.8 ms, in Arcade at Middle and Low and Ballpark at Middle |
| Frame rate, phone | **not measured on a real phone**. Emulated Pixel 7 on its side: 60.00 fps, no frame over 16.8 ms, in Arcade at Middle and Low |
| Playtest and the closer camera decision | accepted; 17 feet kept. In `tests/browser-smoke.md` |

Frame rates are from `tests/t062-perf-console.js`: a minute of Hard for each row, swings and pitches let go mixed, after a short
warm-up, in headless Chromium on this PC's graphics card through WSL2. The slowest swing was drawn in 32.5 ms on the computer and
60.4 ms on the emulated phone, against 100 ms. The emulated phone uses the PC's graphics card, so its numbers say nothing about a
real phone. Two other runs stalled in this graphics mode and gave no numbers, as `tests/e2e/gpu.js` warns: desktop Arcade at Low,
which passed when run again, and Ballpark on the emulated phone, which was not run again.
