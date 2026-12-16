# Quickstart: Clearer Pitches from the Plate View

Setup, release build and subpath testing are unchanged from
[spec 001's quickstart](../001-browser-home-run-game/quickstart.md). Phone access is unchanged from
[spec 006's quickstart](../006-touch-mobile-controls/quickstart.md).

## Baseline

This branch starts from `main` at `387e584`, the v0.2.0 release.

| Measure | Baseline |
|---------|----------|
| Release `.wasm` | 9,422,391 bytes |
| `cargo test` | 533 lib + 25 `round_flow` passed, 1 ignored |
| 2% budget | 188,447 bytes of growth |

## Tests

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo check --target wasm32-unknown-unknown
```

Expected: every check in [contracts/](contracts/) passes. Of the recorded values, only the middle pitch's batter poses may be
updated, once.

## Browser checks (Playwright)

```sh
cd tests/e2e && npm run build && npm test
```

Expected: every test passes on its devices.

## Playtest (owner, desktop and phone)

Record the browser, device, viewport, input and result in `tests/browser-smoke.md`.

### The batter's spot (after US1, with today's camera)

1. Medium: watch the inside corner. Is there clear space between the ball and the batter until it crosses?
2. Hit pitches all over the zone, early, on time and late. Does the bat look like it meets each one?
3. Hard: swing at pitches off the outside edge. Does the reach look natural?
4. Switch to the side view. Do the bigger boxes and the batter look right there?

### Heights (after US2)

5. Open a game saved by v0.2.0. It starts at the middle height with your other settings kept.
6. Press H in a round, including during a pitch and a hit. The view steps at once and nothing counts as a swing.
7. Step the Camera row in Settings by keyboard, mouse and touch. Reload: the choice is kept.
8. Let low strikes go at each height. Which one shows best that they are strikes? Are Middle and Low the right heights?
9. Hit a few at Low. Does the rise feel smooth? At Middle and Low, is the ball easy to pick up against the pitcher?
10. Miss at each height and check that the box, ring and line match what you saw.

### The end of the pitch (US3)

11. Let pitches go. Each ball disappears at the catcher. Is that better than flying on, or too sudden?
12. Swing late. Is the ball there for the bat?
13. Hard, at Middle: call 20 pitches you let go near the inside or bottom edge, before the game says. Aim for 16 (SC-008).
14. Do inside strikes still feel in on the hands (SC-009)?
15. **Decide**: is a closer camera still wanted? If so, follow
    [end-of-pitch.md](contracts/end-of-pitch.md).

The constants in [data-model.md](data-model.md) are the knobs for anything that feels off.

## Release gates

- `.wasm` growth within 188,447 bytes of the baseline.
- `cargo test`, fmt, clippy and the wasm check clean.
- Playwright smoke passes.
- 60 fps on the test devices.
- The playtest above, and the closer camera decision, recorded in `tests/browser-smoke.md`.
