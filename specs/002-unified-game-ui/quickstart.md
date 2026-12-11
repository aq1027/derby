# Quickstart: Unified Game UI

Prerequisites, setup, release build, and subpath testing are unchanged from
[spec 001's quickstart](../001-browser-home-run-game/quickstart.md).

## Baseline Before Starting

Record these before the first code change so SC-007 and SC-008 have a reference:

```sh
trunk build --release --public-url ./ --dist dist
stat -c %s dist/*_bg.wasm
cargo test
```

Trunk already gzip-compresses the release `.wasm` (`data-compression-algorithm="gzip"` in
`web/index.html`; the file starts with the gzip header `1f 8b`), so its file size *is* the compressed
download. Do not gzip it again. Note the `.wasm` file size and the test count in this file.

**Recorded baseline (T001, 2026-12-10, commit b0a5a4d)**:

| Measure | Value |
|---------|-------|
| `dist/*_bg.wasm` file size | 9,189,404 bytes |
| SC-007 budget (5%) | 459,470 bytes |
| `cargo test` | 64 passed (52 unit in `src/lib.rs`, 12 in `tests/round_flow.rs`), 0 failed |

## Rule and UI Tests

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

Expected: every spec 001 rule test passes unchanged (SC-008), plus new tests for theme completeness and
contrast, settings migration, timing readings, pitch numbering, swing log, and the keyboard map.

**Recorded (T059, 2026-12-11, commit a211561)**:

| Check | Result |
|-------|--------|
| `cargo fmt --check` | clean |
| `cargo clippy --all-targets -- -D warnings` | clean |
| `cargo test` | 145 passed (132 unit in `src/lib.rs`, 13 in `tests/round_flow.rs`), 0 failed |
| Rule code (`src/game/`) since baseline b0a5a4d | unchanged; `tests/round_flow.rs` reads the typed snapshot instead of the old label strings and adds one test |

## Theme Audit (SC-001)

```sh
grep -rnE 'Color::(srgb|srgba|rgb|hsl|WHITE|BLACK)|font_size:\s*[0-9]|Val::Px\(\s*[0-9]|Val::Percent\(\s*[0-9]' src/presentation/ui
```

The pattern matches literal numbers only, so assigning sizes from tokens (for example
`font_size: tokens.body`) does not trip it. HUD zone percentages from `contracts/ui-screens.md` are
named constants in `theme.rs`, not literals in `ui/`.

Expected: no output. All interface code lives under `src/presentation/ui/` and reads tokens through
roles; literals live only in `src/presentation/theme.rs`. 3D scene materials (`stadium.rs`, the ball in
`animation.rs`) are not interface and are out of scope.

**Recorded (T058, 2026-12-11, commit a211561)**: no output; nothing to fix.

## Size Budget (SC-007)

After the release build:

```sh
stat -c %s dist/*_bg.wasm
du -cb dist/assets/fonts/*.ttf | tail -1
```

Expected: growth in the `.wasm` file size plus total font bytes is at most 5% of the baseline `.wasm`
file size.

**Recorded (T060, 2026-12-11, commit a211561, `trunk build --release`)**:

| Measure | Bytes |
|---------|-------|
| `dist/*_bg.wasm` (gzip header `1f 8b`, not re-gzipped) | 9,276,194 |
| `.wasm` growth over the 9,189,404 baseline | 86,790 |
| Bundled font subsets (`dist/assets/fonts/*.ttf`, three faces) | 33,180 |
| Total growth | 119,970 (1.31% of baseline) |
| SC-007 budget (5%) | 459,470: **pass**, 26% of the budget used |

## Native Visual Smoke

```sh
cargo run
```

Walk through: title → Settings → cycle all four themes and all three sizes → Back → Start → ten swings
(include a deliberate no-swing pitch, a very early swing, and an ideal swing) → pause mid-flight →
Settings → change theme → Back → Resume → finish → results table → Play again.

## Browser Walkthrough (record in `tests/browser-smoke.md`)

For each theme and each interface size (Small, Medium, Large), at 960x540, 1280x720, 1920x1080, and
2560x1440 in Chrome, with Edge and Firefox spot-checked at 1280x720 Medium in every theme:

1. Screenshot title, settings, in-round Ready, Result (callout and meter), paused, and results.
2. Confirm no HUD element overlaps the pitch path or batter, and no text is clipped (SC-006).
3. Keyboard-only pass: reach and change every setting, start, pause, resume, and finish (SC-005).
4. Reload, then go offline and relaunch: every changed setting is restored and the loading page uses
   the saved theme (SC-011, FR-018).
5. Load the game once with a spec 001 settings value in local storage
   (`{"schema_version":1,"sound_enabled":false,"reduced_motion":true}`) and confirm muted plus reduced
   motion are kept.
6. Measure the frame rate as in spec 001 T063 in the heaviest theme (SC-007).

Record browser, viewport, input method, theme, size, and result for each check, as the constitution
requires.
