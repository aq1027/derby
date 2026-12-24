# Quickstart: Field Scale

Setup, release build and subpath testing are unchanged from [spec 001's quickstart](../001-browser-home-run-game/quickstart.md).
Phone access is unchanged from [spec 006's quickstart](../006-touch-mobile-controls/quickstart.md).

## Baseline

This branch starts from `main` at `29d2908`, the v0.7.0 release. These are that release's recorded figures.

| Measure | Baseline |
|---------|----------|
| Release `.wasm` | 9,478,250 bytes |
| Sounds | 122,066 bytes |
| `cargo test` | 725 lib + 25 `round_flow` passed, 2 ignored |
| 1% budget, `.wasm` and sounds together | 96,003 bytes of growth |
| Opening the game (PC, Chrome) | First visit 8.095 s, with saved data 1.453 s |
| Playwright, with WebKit | 97 passed, 33 skipped (tests for other devices) |

The frame rate is measured next to v0.7.0 on the same day, not against an old figure.

## Tests

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo check --target wasm32-unknown-unknown
```

Expected: every check in [contracts/](contracts/) passes. Until User Story 2 is accepted, no recorded pitch, hit or round is edited.

## Browser checks (Playwright)

```sh
cd tests/e2e && npm run build && npm test
```

Expected: a round in each view and by touch; with the real fence, a v0.7.0 save opens with its settings, no best shown, and its old bests
unchanged in storage after a finished round.

## Playtest (owner)

Record the browser, device, viewport, input and result in `tests/browser-smoke.md`. A record without all five is not finished
(constitution, Development Workflow).

### The size (before the build; SC-001) - done 2026-12-23: full size

The three trial fields, in both views. The mound has not moved, and the fence is 325 ft in all of them.

1. Which field do the players look right on?
2. Does the fence still look like something to hit over?
3. Side view: is it a loss that second base is off the screen until the ball is hit?

### The bigger field (User Story 1)

1. A round in each view. Do pitches and swings feel exactly as before?
2. Do hits land where their distance says?
3. Side view: does the infield fit, and can you still time the pitch with the players a little smaller?

### The real fence (User Story 2, keep or turn down; SC-009)

1. Two rounds with it and two without, with quick swings, taps and good loads. Do home runs come as often?
2. Do the longer home runs look believable?
3. Is a home run down the line easier than to center, and is that fun?
4. Keep it? Then best scores start new.

### The hits (User Story 3; SC-006)

1. Grounders, liners, flies and home runs on Natural: too fast, floaty, or right?
2. Quick and Turbo: are the three clearly different?
3. Can you follow the ball to the fence and past it, in both views?
4. With reduced motion on: does one picture show the whole hit?

### The mound (User Story 4, keep or turn down; SC-007)

1. Starter, Medium and Hard with each of the three pitch times. Which one feels right on each?
2. Is the release as easy to time as before?
3. Next to the version without it: keep it?

## Every browser

Chrome, Edge and Firefox by keyboard and mouse, by a script; Safari by touch, as an emulated iPhone.

1. A round in each view: the first pitch and the first hit do not pause.
2. The far field: no flickering lines, and the ball and its mark can be seen in every theme.
3. If the mound moved: the pitcher and the release can be seen on a phone-sized screen.

## Release gates

- User Stories 1 and 3 accepted, and 2 and 4 decided (FR-024). One release.
- `.wasm` and sounds within 96,003 bytes of the baseline together.
- `cargo test`, fmt, clippy and the wasm check clean. Playwright passes.
- As smooth as v0.7.0, and opening within 0.25 s of it on the owner's PC.
- Updating from v0.7.0 keeps every setting, keeps or sets aside the best scores as decided, and the game opens offline.
- The playtests and browser checks above, recorded in `tests/browser-smoke.md`.
