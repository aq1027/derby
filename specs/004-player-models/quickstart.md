# Quickstart: Player Models and Animation

Prerequisites, setup, release build, and subpath testing are unchanged from
[spec 001's quickstart](../001-browser-home-run-game/quickstart.md).

## Baseline Before Starting

Record before the first code change, for SC-006:

```sh
trunk build --release
stat -c %s dist/*_bg.wasm
du -cb dist/assets/audio/*.wav | tail -1
cargo test
```

The release `.wasm` is already gzip-compressed by Trunk; do not compress it again. Note the sizes and
the test count here.

Also record the spec 003 golden round (SC-005) before any code change: play seed `0xC0FFEE`'s scripted
round on `main`'s code and save its swing log, score, and flight-path checksum as the expected values of
the golden test in `tests/round_flow.rs`. Commit the golden test on its own, passing, before T002.

**Recorded (T001, 2026-12-13, code identical to `main` at `220bb35`)**:

| Measure | Baseline |
|---------|----------|
| Release `.wasm` (`trunk build --release`) | 9,301,538 bytes |
| Audio (`dist/assets/audio/*.wav`) | 109,188 bytes |
| `cargo test` | 230 passed, 1 ignored (216 lib + 14 `round_flow`) |
| 2% budget (SC-006) | 186,031 bytes of growth |

Golden round (seed `0xC0FFEE`, `spec_003_golden_round_is_unchanged`): score 593, 2 home runs,
longest 388 ft; swing-log hash `0x56430bf203e79f9e`; rules flight-path checksum
`0xe6e3c8b4cc74f087` over 4,272 points.

## Rule and Pose Tests

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

Expected: the kinematics checks in [contracts/figures.md](contracts/figures.md) pass (release point,
bat at the ball for every window step, lunge only outside the ideal band, load stage equals gauge
phase, catcher depth). The app tests for [contracts/contact-display.md](contracts/contact-display.md)
pass. Spec 003's seeded replay and statistical tests pass **unchanged** (SC-005): a change to their
expected values means a rule changed, which this feature must not do.

**Recorded (T039, 2026-12-12, commit `528870e`)**: `cargo fmt --check` clean; `cargo clippy
--all-targets -- -D warnings` clean; `cargo test` 281 passed, 1 ignored (266 lib + 15
`round_flow`), up from the T001 baseline of 230. The golden round and spec 003's seeded replay pass
with unchanged expectations.

## Theme Audit

Unchanged from spec 002: the grep in
[spec 002's quickstart](../002-unified-game-ui/quickstart.md#theme-audit-sc-001) must print nothing.
Figure colors live in `src/presentation/figures.rs`, outside the audited UI folder, like the other 3D
scene materials.

**Recorded (T038, 2026-12-12, commit `528870e`)**: no output; nothing to fix.

## Size Budget (SC-006)

```sh
trunk build --release
stat -c %s dist/*_bg.wasm
du -cb dist/assets/audio/*.wav | tail -1
```

Expected: growth in the `.wasm` size plus audio bytes is at most 2% of the baseline `.wasm` size. No
new audio or other assets are expected.

**Recorded (T040, 2026-12-12, commit `528870e`)**:

| Measure | Baseline (T001) | Now | Growth |
|---------|-----------------|-----|--------|
| Release `.wasm` | 9,301,538 bytes | 9,332,906 bytes | +31,368 bytes |
| Audio | 109,188 bytes | 109,188 bytes | 0 |
| Total growth | | | 31,368 bytes, 0.34% of the baseline `.wasm` |

Within the 2% budget (186,031 bytes), using about 17% of it. No new assets.

## Browser Walkthrough (record in `tests/browser-smoke.md`)

Ballpark theme, Medium size, 1280x720, Chrome; record browser, viewport, input method, theme, size,
and result.

1. Start a round. Before each pitch the pitcher sets, then winds up and throws; the ball is seen in the
   glove, then the hand, and leaves the hand at the release. Every windup has the same rhythm.
2. Start the load (Shift) as the ball leaves the hand and swing at the ideal moment: the gauge reads
   `FULL` and the batter holds a tight coil. Start it at the very start of the windup: it reaches
   `STALE` and the batter sags.
3. Swing ideal, slightly early, and slightly late: the bat snaps to the ball with a streak and follows
   through, square for ideal, round toward left for early, behind toward right for late, with no
   lunge inside the ideal band.
4. Swing very early and very late (still in the window): early, the batter stays in the box with the
   bat out front and the ball comes on to meet it; late, the batter leans back to meet the ball; the hit leaves from the bat with no jump and lands on its marker (a ball chopped
   straight into the ground may bounce a little short of or past its marker, FR-010a).
5. Swing far too early and far too late (misses), and let one pitch go: the bat clearly misses, and the
   ball carries on into the catcher's glove and stays there until the next windup.
6. On hits, the pitcher turns to follow the ball, the batter watches it, and the catcher rises. With
   reduced motion on: no idle bob or reactions; the windup, load pose, swing, and catch still play.
7. Pause the game mid-windup and resume: the windup continues from where it stopped and releases on time.
8. Check all three figures, a full lunge, and the catcher stay in view at 960x540 and 2560x1440 in
   every theme.
9. Run `tests/t062-perf-console.js` during a round in Retro Arcade on the desktop itself: frame rate and
   swing latency still pass (SC-004, SC-006).
10. Playtest (SC-008): does the windup make the load easier to time, and does seeing the bat meet the
    ball make hits feel more satisfying?
