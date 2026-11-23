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

## Release Build

```sh
trunk build --release --public-url ./ --dist dist
```

Expected: `dist/` contains `index.html`, generated WASM and JavaScript, PWA resources, icons, and all game
assets. References must contain no host-root paths that assume `/`.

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
5. Confirm the results summary reports score, home runs, and longest hit.
6. Restart and confirm all round-only values reset while settings persist.
7. Disconnect networking, reload, and repeat a short playable portion.

Record browser version, operating system, viewport, graphics backend, and pass/fail evidence in the browser
smoke-test checklist.

## Release Gate

Do not deploy unless `cargo test`, the native smoke test, the Chrome and Firefox browser runs, the nested-path
load, and the offline relaunch all pass.
