# Quickstart: Hit Feel

Setup, release build and subpath testing are unchanged from
[spec 001's quickstart](../001-browser-home-run-game/quickstart.md). Phone access is unchanged from
[spec 006's quickstart](../006-touch-mobile-controls/quickstart.md).

## Baseline

This branch starts from `main` at `b961e37`, the v0.3.0 release.

| Measure | Baseline |
|---------|----------|
| Release `.wasm` | 9,422,633 bytes |
| `cargo test` | 557 lib + 25 `round_flow` passed, 1 ignored |
| Playwright | 23 passed, 1 skipped |
| 2% budget | 188,452 bytes of growth |
| First hit's pause, test browser | 359–363 ms, against about 50 for the second |
| First camera change, test browser | 378 ms, against about 55 for the second |

## Tests

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo check --target wasm32-unknown-unknown
```

Expected: every check in [contracts/](contracts/) passes, and no recorded value in `src/game/` or `tests/round_flow.rs` is edited.

## Browser checks (Playwright)

```sh
cd tests/e2e && npm run build && npm test
```

## Playtest (owner)

Record the browser, device, viewport, input and result in `tests/browser-smoke.md`. A record without all five is not finished
(constitution, Development Workflow).

### The glide (after US1)

1. In Settings, play a round at each Ball flight: Natural, Quick, Turbo. (Done for the pick, 2026-12-16, with `?glide=` in the address.)
2. For each: does the ball jump off the bat? Does it glide, or does it feel slow? Try pop-ups and grounders too.
3. Is the wait after a landing right?
4. "HOME RUN" shows at the contact, while the ball still has a second or two to fly. Does that spoil it, or is it fine?
5. Look at a few hits in the side view.
6. Do the same on the phone. Does Settings fit the screen?

### Recording the freeze (before US2's fix, on the iPhone)

On the released game, v0.3.0, since that is what freezes.

1. Open the served test page, whose `Record the freeze` link is v0.3.0 with the script built in. On the
   published game instead, make the bookmark as the top of `tests/t062-perf-console.js` says.
2. Close the game's tabs, then open a new private tab in Safari. A private tab starts like a first visit. Deleting the site's data
   would do the same but also erase the best scores saved on the phone.
3. Open the game there. At the title, pick the bookmark (the test page records from the start). Start a
   round and hit three pitches.
4. Press Report, or pick the bookmark again, and copy the text.
5. Close it. Open another private tab, mute the game at the title, and record again.
6. If neither shows the freeze, record once more in a normal tab.

### After the fix (US2, on the iPhone)

7. Open the new game in a new private tab. Does the loading screen stay until the title works?
8. Press Start at once. Does the round start?
9. Record one round. Nothing over 100 ms should be listed.
10. On the PC: does the game open as quickly as before?

### The side view after a hit (US3)

11. Turn it on in Settings, on the PC and on the phone. Is everything in Settings easy to read and press?
12. Hit each kind of ball. Is the cut at the right moment? Does it help to see the hit from there?
13. Let a pitch go and miss one. The camera stays behind the plate.
14. Press C while a hit is shown from the side: the plate view comes back for that hit, and your settings stay. Is that what you expect?
    H does nothing there. Is the next pitch seen from where you expect?
15. Turn it off. The follow camera is back.

## Every browser, by hand (T035, T036)

In Chrome, Firefox and Edge with keyboard and mouse, and in Safari on the owner's iPhone by touch:

1. Open the game in a private window. The loading screen stays, readable, until the title works. Press Start at once: the round starts.
2. Hit a pitch and change the camera view. Nothing freezes.
3. In Settings, step Ball flight both ways, reload, and see that it was kept. The same for After a hit once it is built.
4. On an https or localhost address: open the game, wait ten seconds on the title, turn the network off and open it again. The title
   shows and a round starts. The iPhone needs the published site for this.

## Release gates

- `.wasm` growth within 188,452 bytes of the baseline.
- `cargo test`, fmt, clippy and the wasm check clean. Playwright passes.
- 60 fps on a computer and a phone.
- Opening time on the owner's PC within SC-007, or a new limit the owner has accepted.
- The browser checks above and the playtests, recorded in `tests/browser-smoke.md`.
- Known before release and accepted by the owner if still open: the iPhone freeze (SC-006), which only the published site can settle.
