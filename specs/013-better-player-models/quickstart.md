# Quickstart: Better Player Models

Setup, release build and subpath testing are unchanged from [spec 001's quickstart](../001-browser-home-run-game/quickstart.md).
Phone access is unchanged from [spec 006's quickstart](../006-touch-mobile-controls/quickstart.md).

## Baseline

This branch starts from `main` at `edb38ad`, the v0.6.0 release.

| Measure | Baseline |
|---------|----------|
| Release `.wasm` | 9,458,659 bytes |
| Sounds | 122,066 bytes |
| `cargo test` | 681 lib + 25 `round_flow` passed, 1 ignored |
| 2% budget, `.wasm` and sounds together | 189,173 bytes of growth |
| Opening the game (PC, Chrome) | First visit 8.076 s, with saved data 1.410 s |
| Frame rate (PC, headless Chrome) | 55.8 frames a second, median 18 ms |
| Playwright, with WebKit | 86 passed, 29 skipped (tests for other devices) |

Checked on the unchanged code on 2026-12-22 (T001): the `.wasm`, the sounds, `cargo test`, fmt, clippy, the wasm check and
Playwright. Opening the game and the frame rate are v0.6.0's release figures, not measured again. One tablet test, picking a bat in
under 20 seconds, failed once with other work running beside it, and passed on its second try and when run alone.

## Tests

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo check --target wasm32-unknown-unknown
```

Expected: every check in [contracts/](contracts/) passes, nothing in `src/game/` has changed, and no recorded value is edited.

## The sheet of poses

A test that is run by hand draws every key pose of the three players into one picture, without a browser. Its command is in the
comment above it. Look for gaps, parts poking through others, and anything that does not look like a person.

## Browser checks (Playwright)

```sh
cd tests/e2e && npm run build && npm test
```

Expected: a team color and a skin tone picked from the title by keyboard, mouse and touch, in under 20 seconds; both kept after a
reload; a v0.6.0 save opens with the defaults and everything else kept; the first change, and the first pitch and swing after it, no
slower than allowed.

## Playtest (owner)

Record the browser, device, viewport, input and result in `tests/browser-smoke.md`. A record without all five is not finished
(constitution, Development Workflow).

### The batter (User Story 1, before the pitcher and the catcher)

1. Claude shows the new batter next to today's, in the stance, the swing and the finish. Is it better? What would you change?
2. Play a round. Does the batter look right waiting, loading, swinging early and late, and missing?
3. Look in the side view, and left-handed: is the ear flap on the side of the pitcher?
4. Try a wood bat and an aluminum one. Do the gloves look closed round the handle?

### The pitcher and the catcher (User Story 2)

1. Is the release as easy to time as before?
2. In the side view, let some pitches go. Does the ball end in the mitt?
3. Can you tell the three players apart at a glance?
4. Pick a left-handed pitcher: are the glove and the windup mirrored, and as easy to read?
5. After a round in each camera view: do all three players look better than in v0.6.0?

### Team color and skin (User Story 3)

1. Go through the six team colors and the five skin tones. Is each easy to tell from the others, in the picture and in a round?
2. Pick Red: do the pitcher and the catcher turn blue?
3. Green on the grass and Black on the dark backdrop: is the batter easy to see?
4. Change both in a paused round, resume, then reload: are they kept?

## Every browser

As for spec 012: Chrome, Edge and Firefox by keyboard and mouse, by a script; Safari by touch, as an emulated iPhone.

1. Pick a red team and another skin tone, start a round and swing: the first pitch and swing do not pause.
2. Reload: the same picks.
3. Go through the four tabs: every row, both pictures, Back and Restore defaults are on the screen.

## Release gates

- `.wasm` and sounds within 189,173 bytes of the baseline together.
- `cargo test`, fmt, clippy and the wasm check clean. Playwright passes.
- As smooth as v0.6.0, and opening within 0.25 s of it on the owner's PC.
- Updating from v0.6.0 keeps every setting and best score, and the game opens offline.
- The playtests and browser checks above, recorded in `tests/browser-smoke.md`.
