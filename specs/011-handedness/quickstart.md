# Quickstart: Handedness

Setup, release build and subpath testing are unchanged from
[spec 001's quickstart](../001-browser-home-run-game/quickstart.md). Phone access is unchanged from
[spec 006's quickstart](../006-touch-mobile-controls/quickstart.md).

## Baseline

This branch starts from `main` at `dc65e2c`, the v0.4.0 release.

| Measure | Baseline |
|---------|----------|
| Release `.wasm` | 9,437,313 bytes |
| `cargo test` | 574 lib + 25 `round_flow` passed, 1 ignored |
| Playwright | 30 passed, 9 skipped |
| 2% budget | 188,746 bytes of growth |
| First pitch after a switch | No switch exists yet; spec 010's first-hit check: 50–67 ms longest frame in the test browser |

## Tests

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo check --target wasm32-unknown-unknown
```

Expected: every check in [contracts/](contracts/) passes, and no recorded value in `src/game/`, `tests/round_flow.rs` or the camera
hash is edited.

## Browser checks (Playwright)

```sh
cd tests/e2e && npm run build && npm test
```

Expected: Settings' tabs by keyboard, mouse and touch, a row changed in each and Back reached, on the computer, tablet and phone;
the rows by keyboard, mouse and touch; the choice kept after a reload; a v0.4.0 save opens right against right with
everything kept; and the first pitch after switching both hands no slower than spec 010's first-hit check allows.

## Playtest (owner)

Record the browser, device, viewport, input and result in `tests/browser-smoke.md`. A record without all five is not finished
(constitution, Development Workflow).

### Left-handed batter (after US1)

1. In Settings, set Batter to Left. Play a round in the plate view and one in the side view.
2. Does the batter stand, load and swing like a left-hander? In the side view, do you see their front?
3. Swing early, on time and late. Early should go to right field, late to left field. Does it feel as easy as batting right?
4. Do the same on the phone, by touch.

### All four match-ups (after US2)

1. Set Pitcher to Left. Watch a slider and a two-seam with a right-handed batter, then with a left-handed one.
2. Does the pitcher throw like a left-hander? Do the pitches break the way you expect?
3. Play one round of each match-up on Hard. Does any feel unfair or wrong?

### Settings tabs (after US4)

1. On the PC, open Settings at Small, Medium and Large. Is every row of each tab, and Back and Restore defaults, on the screen?
2. Go through General, Video and Audio by keyboard and by mouse, and change a row in each. Leave by Back and open Settings again: is
   it on the tab you left?
3. Does the tab you are on stand out, and do the groups make sense?
4. Is the preview on the Video tab only, and does it change as you change Theme and Interface size?
5. On the title and the pause menu, does each line read action then key, with the keys lined up just after the actions?

### The setting (after US3)

1. Change both rows by keyboard, by mouse and by touch. Reload: still the same?
2. Pause in the middle of a round and change the batter. Settings says "next round"; the batter changes when the next round starts.
3. On the phone held sideways, does Settings fit, in every tab?

## Every browser, by hand

In Chrome, Firefox and Edge with keyboard and mouse, and in Safari on the owner's iPhone by touch:

1. Set both hands to Left in Settings. Start a round: the first pitch does not pause, and both figures are left-handed.
2. Reload: both are still Left.
3. In Settings, show General, Video and Audio in turn (by key and by mouse on the computer, by tap on the iPhone): each tab's rows fit with Back and Restore defaults in view, a row changed in each tab saves at once, and Back leaves Settings from every tab.

## Release gates

- `.wasm` growth within 188,746 bytes of the baseline.
- `cargo test`, fmt, clippy and the wasm check clean. Playwright passes.
- 60 fps on a computer and a phone.
- Opening time on the owner's PC within 0.25 s of v0.4.0.
- The playtests and browser checks above, recorded in `tests/browser-smoke.md`.
