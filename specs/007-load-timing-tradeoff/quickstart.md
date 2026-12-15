# Quickstart: Load Timing Tradeoff

Prerequisites, setup, release build and subpath testing are unchanged from
[spec 001's quickstart](../001-browser-home-run-game/quickstart.md). Phone access is unchanged from
[spec 006's quickstart](../006-touch-mobile-controls/quickstart.md).

## Baseline

This branch starts from `main` at `774bc93` (the spec 006 follow-up fixes).

| Measure | Baseline |
|---------|----------|
| Release `.wasm` (`trunk build --release`) | 9,386,813 bytes |
| `cargo test` | 408 lib + 17 `round_flow` passed, 1 ignored |
| 2% budget | 187,736 bytes of growth |

`spec_003_golden_round_is_unchanged` in `tests/round_flow.rs` is all unloaded swings. It must pass
**unchanged** (FR-009, SC-006, research R6). Do not edit its expected values or hashes.

## Tests

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo check --target wasm32-unknown-unknown
```

Expected: every check in [contracts/load-model.md](contracts/load-model.md) passes, including the
statistical SC-001 to SC-005 tests and the new `spec_007_loaded_round_is_unchanged`.

## Browser checks (Playwright)

```sh
cd tests/e2e && npm run build && npm test
```

Expected: 8 passed, 1 skipped. Open `tests/e2e/screenshots/android-phone/results.png`: the Load column
words (including `Perfect*` if one occurred) do not touch the Distance column.

## Playtest (owner, desktop and phone)

Record the browser, device, viewport, input and result in `tests/browser-smoke.md`.

1. **Meter**: hold Shift (or the load half on a phone) during a pitch and keep holding. The meter
   fills through TAP, PERFECT and OVER, with two notches between the parts, and stripes in the over
   part. Check in each theme, and in grayscale (OS or DevTools "emulate vision deficiency:
   achromatopsia").
2. **Load at the release**: press the load as the pitcher releases and swing on time. The PWR column
   fills into its green part, and a well-timed swing gets the SWEET SPOT badge (FR-002).
3. **Wait a little**: start the load a beat after the release and swing on time. Still perfect.
4. **Tap**: press the load briefly just before swinging. The PWR column fills only its soft part. Let
   go of the load as you swing: it still counts. Swing a little early or late on
   purpose: the hit is still mostly a liner or a fly ball.
5. **Overswing**: start the load during the windup and hold. The PWR column reaches its red part: hard grounders and choppers,
   or high pop flies. Over a few rounds a well-timed overswing shows CRUSHED! and goes farther than
   anything else.
6. **Results**: the Load column shows None, Tap, Perfect, Perfect*, Over and Crush where they happened,
   on desktop and on a phone held sideways.
7. **Feel** (SC-007): is each load kind worth choosing in some situations? Note anything that feels too
   strong or too weak. The constants in [data-model.md](data-model.md) are the knobs.

## Release gates

- `.wasm` growth within 187,736 bytes of the baseline.
- `cargo test`, fmt, clippy and the wasm check clean.
- Playwright smoke passes.
- The playtest above recorded in `tests/browser-smoke.md`.

**Recorded (T032, 2026-12-14, commit `35c46b6` plus the T042 callout fix, trunk 0.22.2 as in CI)**:

| Gate | Result |
|------|--------|
| `cargo fmt --check` | clean |
| `cargo clippy --all-targets -- -D warnings` | clean |
| `cargo test` | 428 lib + 18 `round_flow` passed, 1 ignored (the `report_distribution` report) |
| `cargo check --target wasm32-unknown-unknown` | clean |
| Release `.wasm` (gzip) | 9,389,909 bytes: +3,096 (0.03%), budget 187,736 |
| Playwright smoke | 8 passed, 1 skipped (the touch round on desktop) |
| Playtest | recorded in `tests/browser-smoke.md`: owner on desktop, emulated phone; no real phone (T033) |

The release was built with `npm run build` in `tests/e2e`: the same `trunk build --release`, written to
`target/e2e-dist` so a running `trunk serve` keeps `dist/`.
