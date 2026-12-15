# Quickstart: Pitch Variety and Difficulty

Prerequisites, setup, release build and subpath testing are unchanged from
[spec 001's quickstart](../001-browser-home-run-game/quickstart.md). Phone access is unchanged from
[spec 006's quickstart](../006-touch-mobile-controls/quickstart.md).

## Baseline

This branch starts from `main` at `d6b47b5`, the v0.1.0 release.

| Measure | Baseline |
|---------|----------|
| Release `.wasm` | 9,389,909 bytes |
| `cargo test` | 428 lib + 18 `round_flow` passed, 1 ignored |
| 2% budget | 187,798 bytes of growth |

## Tests

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo check --target wasm32-unknown-unknown
```

Expected: every check in [contracts/pitch-model.md](contracts/pitch-model.md) passes. The recorded results for
middle fastballs must not be edited after the first task that records them.

## Browser checks (Playwright)

```sh
cd tests/e2e && npm run build && npm test
```

Expected: every test passes on its devices. In `tests/e2e/screenshots`, check that the title picker fits on the
phone, and that no text touches the strike zone box or its neighbor.

## Playtest (owner, desktop and phone)

Record the browser, device, viewport, input and result in `tests/browser-smoke.md`.

### Starter (after US1)

1. Let three pitches go. The count stays at `Swing 1 of 10`.
2. Watch the zone box: it shows before the windup, fades, and is gone before the throw.
3. Swing on time at inner, middle and outer pitches. They go left, to center and to right. Pull a slightly outer
   one out to left center.
4. Swing just after the ball passes. It counts, and reads `Too late`.
5. Does the bat look like it meets the ball on inner and outer pitches?

### Medium (after US2)

6. Pick Medium on the title by keyboard, by mouse and by touch. The best score shown changes with it. Reload: it
   is still Medium, and the Starter best is the old one.
7. Name each pitch before its name shows. Aim for 7 of 10 after a few rounds (SC-010).
8. Load at the release on every pitch. It should always be perfect, whatever is thrown.
9. Let pitches go and read the review: the box, the ring, the path line, the name and the speed. Is there time to
   read it, without a wait (SC-010a)?
10. Are the laces a small cue, not a giveaway?

### Hard (after US3)

11. Chase a few pitches off the plate: misses and weak hits only.
12. Swing early on purpose for a while, then late. The mix should shift against you.
13. Is waiting for a good pitch too easy a way to score?
14. Does losing to this pitcher feel earned (SC-011)?

### Every mode

15. Check each theme, reduced motion, the side view, and pausing in the middle of a pitch.

The constants in [data-model.md](data-model.md) are the knobs for anything that feels off.

## Release gates

- `.wasm` growth within 187,798 bytes of the baseline.
- `cargo test`, fmt, clippy and the wasm check clean.
- Playwright smoke passes.
- The playtest above recorded in `tests/browser-smoke.md`.

**Recorded (T068, 2026-12-15, commit `a0813bc`, trunk 0.22.2 as in CI)**:

| Gate | Result |
|------|--------|
| `cargo fmt --check` | clean |
| `cargo clippy --all-targets -- -D warnings` | clean |
| `cargo test` | 528 lib + 25 `round_flow` passed, 1 ignored (the `report_distribution` report) |
| `cargo check --target wasm32-unknown-unknown` | clean |
| Release `.wasm` | 9,421,369 bytes: +31,460 (0.34%), budget 187,798 |
| Playwright smoke | 14 passed, 1 skipped (the touch round on desktop) |
| Frame rate, computer | 60.00 fps, no frame over 16.8 ms, in Arcade and Ballpark |
| Frame rate, phone | **not measured on a real phone**, accepted by the owner (2026-12-15). Emulated Pixel 7 on its side: 60.00 fps, no frame over 16.8 ms |
| Playtest, steps 1 to 14 | accepted by the owner, in `tests/browser-smoke.md` |
| Playtest, step 15 | accepted by the owner, in `tests/browser-smoke.md` |

Frame rates are from `tests/t062-perf-console.js`: a minute of Hard for each theme, swings and pitches let go mixed, after
a short warm-up, in headless Chromium on this PC's graphics card (RTX 3050 through WSL2). The slowest swing was drawn in
32.8 ms on the computer and 63.6 ms on the emulated phone, against 100 ms. The emulated phone uses the PC's graphics card,
so its numbers say nothing about a real phone.
