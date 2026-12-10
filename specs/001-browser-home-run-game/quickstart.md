# Quickstart: Browser Home Run Derby

## Prerequisites

- Rust 1.98.0 with `rustup`.
- Chrome 140+ or Firefox 141+.
- Trunk 0.22.2.
- The `wasm32-unknown-unknown` target.

## One-Time Setup

```sh
rustup toolchain install 1.98.0
rustup target add wasm32-unknown-unknown --toolchain 1.98.0
cargo install trunk --version 0.22.2 --locked
```

## Rule Tests

```sh
cargo test
```

Expected: swing classification, one-result-per-pitch, distance bounds, scoring, round state, local-record,
and 10-swing completion tests all pass.

Verification recorded 2026-12-01: `cargo test` passed all 44 library tests and 12 integration tests
(56 total); binary and doc-test targets also passed with zero tests.

`cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` also passed on 2026-12-01.
On 2026-12-07, `cargo test --locked` passed 47 library and 12 integration tests, and formatting and strict
Clippy checks passed.

## Native Visual Smoke Test

```sh
cargo run
```

Expected: the title screen loads, a round can be completed with mouse or keyboard, pause works, and the
summary can start a fresh round.

## Browser Development

```sh
trunk serve --open
```

Expected: the shell resolves locally, the loading state leaves before gameplay begins, and Chromium reports
no uncaught JavaScript or WASM initialization errors.

The field uses 90-foot base paths and a 325-foot outfield fence aligned with the scoring
distance. The pitcher stands 75 feet from home, deliberately farther than the regulation
60 feet 6 inches, so the pitch stays readable in the camera view. The camera frames the
infield rather than the entire stadium: the pitch travels across roughly a quarter of a
landscape window from right to left, and the distant outfield can extend beyond the screen.
After contact, the camera pans to keep the hit visible, including with reduced motion
enabled (which still disables camera shake). After source changes, rebuild with Trunk;
serving `dist/` alone does not rebuild the game.

## Release Build

```sh
trunk build --release --public-url ./ --dist dist
```

Expected: `dist/` contains `index.html`, generated WASM and JavaScript, PWA resources, icons, and all game
assets. References must contain no host-root paths that assume `/`.
The deployed shell exposes `derby-build-version` and `derby-source-revision` metadata, and
`dist/version.txt` records both values for troubleshooting. The Pages workflow stamps these fields from
the workflow run number and source commit.

## Subpath Smoke Test

Serve `dist/` from a nested local path rather than only from the site root. Open the nested URL in a supported
browser and verify:

- the page and all assets load without 404 responses;
- the manifest and service worker register successfully;
- a complete 10-swing round can finish;
- reload and offline relaunch reach the title screen after one successful load.

## Browser Acceptance Run

1. Start a new round and perform ten distinct swings.
2. Verify repeated input does not consume more than one swing per pitch.
3. Pause during a pitch, resume, and confirm no pitch time or result was lost.
4. Mute sound, resume it, and complete the round.
5. Confirm the hit outcome, points, and scoring rule are shown; pause and resume the tenth hit's flight,
   then verify the results summary appears after it finishes with score, home runs, and longest hit.
6. Restart and confirm all round-only values reset while settings persist.
7. Disconnect networking, reload, and repeat a short playable portion.

Record browser version, operating system, viewport, graphics backend, and pass/fail evidence in the browser
smoke-test checklist.

Sound effects play at 10% of their original playback amplitude. Press **M** or use the mute button to
silence them; the existing sound preference remains in effect.

The 2026-12-01 Chrome measurements and the browser-harness limitation are recorded in
[`tests/browser-smoke.md`](../../tests/browser-smoke.md#polish-browser-and-performance-measurements-t061-t063).

## Release Gate

Do not deploy unless `cargo test`, the native smoke test, the Chrome and Firefox browser runs, the nested-path
load, and the offline relaunch all pass.
