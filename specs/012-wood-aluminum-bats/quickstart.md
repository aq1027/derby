# Quickstart: Wood and Aluminum Bats

Setup, release build and subpath testing are unchanged from
[spec 001's quickstart](../001-browser-home-run-game/quickstart.md). Phone access is unchanged from
[spec 006's quickstart](../006-touch-mobile-controls/quickstart.md).

## Baseline

This branch starts from `main` at `4f646e6`, the v0.5.0 release.

| Measure | Baseline |
|---------|----------|
| Release `.wasm` | 9,443,682 bytes |
| Sounds | 109,188 bytes |
| `cargo test` | 628 lib + 25 `round_flow` passed, 1 ignored |
| Playwright, with WebKit | 69 passed, 21 skipped |
| 2% budget, `.wasm` and sounds together | 188,873 bytes of growth |
| Opening the game (PC, Chrome) | First visit 8.157 s, with saved data 1.461 s (measured just before the release) |

## Tests

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo check --target wasm32-unknown-unknown
```

Expected: every check in [contracts/](contracts/) passes, nothing in `src/game/` has changed, and no recorded value is edited.

## The sounds

```sh
python3 scripts/bat_sounds.py
```

Expected: the bat sounds are written to `assets/audio/`, the same bytes each time, with each one's length and loudness printed.

## Browser checks (Playwright)

```sh
cd tests/e2e && npm run build && npm test
```

Expected: four tabs by keyboard, mouse and touch; a red two-piece aluminum bat picked from the title by each; the bat kept after a
reload; a v0.5.0 save opens with the natural wood bat and everything else kept; the first pitch and hit after a change no slower than
allowed.

## Playtest (owner)

Record the browser, device, viewport, input and result in `tests/browser-smoke.md`. A record without all five is not finished
(constitution, Development Workflow).

### The bat (after US1)

1. Play a round with the wood bat. Does it look like a real bat, in the stance, the swing and the follow-through?
2. In Settings, Customization, change Bat to Aluminum. Does the picture change? Play a round: black grip, shiny silver barrel?
3. Look at both in the side view, and left-handed.
4. Change the bat while paused in the middle of a round. Is it in the batter's hands when you resume?

### The sounds (after US2)

1. Hit with wood: a crack? With aluminum: a bing?
2. Can you hear a sweet-spot hit, an ordinary one and a foul apart, with each bat?
3. Which ping stays, Classic or Modern? (Answered 2026-12-21: Classic. The temporary Ping row is gone.)
4. Is either bat easy to hear over the pitch and swing whooshes? Is a whoosh now too quiet? A home run has no sound of its own.
5. Ten hits without looking, five of each bat in a mixed order: can you name it every time? Claude makes a small page that plays them and
   keeps the answers.

### Colors and shape (after US3)

1. Go through all six woods and all four aluminum colors. Does each look like its name? Are any two hard to tell apart?
2. Set Two-piece. Do you see the lip, in the picture and in the batter's hands?
3. Pick a color for each material and switch between them: is each remembered? Reload: still there?

## Every browser

As for spec 011, in Chrome, Edge and Firefox by keyboard and mouse, and in Safari by touch:

1. Pick a red two-piece aluminum bat, start a round and hit: the first pitch and hit do not pause, and the ping is heard.
2. Reload: the same bat.
3. Go through the four tabs: every row, the picture, Back and Restore defaults are on the screen.

## Release gates

- `.wasm` and sounds within 188,873 bytes of the baseline together.
- `cargo test`, fmt, clippy and the wasm check clean. Playwright passes.
- As smooth as v0.5.0, and opening within 0.25 s of it on the owner's PC.
- Updating from v0.5.0 keeps every setting and best score, and the game opens offline.
- The playtests and browser checks above, recorded in `tests/browser-smoke.md`.
