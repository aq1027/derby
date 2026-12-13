# Quickstart: Hitting Model and Ball Flight

Prerequisites, setup, release build, and subpath testing are unchanged from
[spec 001's quickstart](../001-browser-home-run-game/quickstart.md).

## Baseline Before Starting

Record before the first code change, for SC-010:

```sh
trunk build --release
stat -c %s dist/*_bg.wasm
du -cb dist/assets/audio/*.wav | tail -1
cargo test
```

The release `.wasm` is already gzip-compressed by Trunk; do not compress it again. Note the sizes
and the test count here.

**Recorded 2026-12-12 (T001)**, at `main`'s tip `cc0b274` (branch `003-hitting-model` had only
docs commits on top, so the code is identical):

| Measure | Baseline |
|---------|----------|
| Release `.wasm` (`dist/*_bg.wasm`) | 9,276,194 bytes |
| Audio (`dist/assets/audio/*.wav`) | 90,622 bytes |
| `cargo test` | 145 passed (132 lib unit, 13 `tests/round_flow.rs`), 0 failed |
| 2% budget for `.wasm` + audio growth | 185,523 bytes |

## Rule Tests

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

Expected: the seeded statistical tests in [contracts/hitting-model.md](contracts/hitting-model.md)
pass (SC-001 to SC-008), the determinism test replays a round identically (SC-003), and the spec 002
UI tests still pass. Rule tests that asserted spec 001 hit values are replaced, not deleted: each
keeps its intent (for example, "an ideal swing scores") with new expected values.

To print the hit distribution while tuning:

```sh
cargo test hitting::tests::report_distribution -- --ignored --nocapture
```

This ignored test prints the zone, hit-type, distance, and home-run tables for the current constants.

**Recorded 2026-12-12 (T053)**, at commit `9ffea6d`: `cargo fmt --check` and
`cargo clippy --all-targets -- -D warnings` pass with no output. `cargo test`: 230 passed (216 lib
unit, 14 `tests/round_flow.rs`), 0 failed, 1 ignored (`report_distribution`). That is 85 more than the
T001 baseline of 145.

## Theme Audit

Unchanged from spec 002: the grep in
[spec 002's quickstart](../002-unified-game-ui/quickstart.md#theme-audit-sc-001) must print nothing.

**Recorded 2026-12-12 (T052)**, at commit `9ffea6d`: no output; nothing to fix.

## Size Budget (SC-010)

```sh
trunk build --release
stat -c %s dist/*_bg.wasm
du -cb dist/assets/audio/*.wav | tail -1
```

Expected: growth in the `.wasm` size plus audio bytes is at most 2% of the baseline `.wasm` size.

**Recorded 2026-12-12 (T054)**, at commit `9ffea6d`, release build:

| Measure | Baseline (T001) | Now | Growth |
|---------|-----------------|-----|--------|
| Release `.wasm` | 9,276,194 bytes | 9,301,538 bytes | 25,344 bytes |
| Audio | 90,622 bytes | 109,188 bytes | 18,566 bytes (`sweet_spot.wav`) |
| Total growth | | | 43,910 bytes |

43,910 bytes is 0.47% of the baseline `.wasm`, inside the 2% budget of 185,523 bytes (24% of the
budget used). Pass.

## Browser Walkthrough (record in `tests/browser-smoke.md`)

Ballpark theme, Medium size, 1280x720, Chrome; record browser, viewport, input method, and result.

1. Ten unloaded swings spread from early to late: hits move from left field to right field, and the
   callout names the zone; at least one grounder, one fly ball, and one line drive over two rounds.
2. A very early swing: foul down the left-field line; a very late swing: down or past the right line.
3. A line-side fly ball visibly curves toward the line; the landing marker sits where the ball lands.
4. Hold Shift: the load gauge fills, shows FULL, then STALE. Release it: the gauge disappears and the
   next swing is unloaded.
5. Hold the right mouse button and click: a loaded swing, and no browser context menu appears.
6. A full load with an ideal-band swing: SWEET SPOT badge, the sweet-spot sound, and the large flash;
   with reduced motion on, the sound and badge but the normal flash.
7. Pause while holding a load, resume: the load is gone.
8. Hold a load through the whole pitch without swinging: NO SWING.
9. Results table: seven columns, no wrapping at 960x540 in all four themes; load column shows
   None, Early, Full, Late, and `Full*` for a sweet spot.
10. Run `tests/t062-perf-console.js` during a round in Retro Arcade on the desktop itself: frame rate
    and swing latency still pass (SC-010).
