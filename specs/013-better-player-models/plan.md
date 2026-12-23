# Implementation Plan: Better Player Models

**Branch**: `013-better-player-models` | **Date**: 2026-12-22 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/013-better-player-models/spec.md`

## Summary

The blocky batter, pitcher and catcher become smooth, rounded players in baseball gear, and the player picks the batter's team color
and skin tone. Only what is drawn changes: the joints, the poses, the timing and every rule stay.

- **The bodies** are made in code from short lists of rings, as the bat was, and hang on today's joints. The parts that meet at a
  joint always overlap, by a rule for each joint, so no pose can open a gap. A trial looked right in every key pose (research R1).
- **The batter covers less** than today's: the clear space by the strike zone grows from 2.0 to about 2.3 balls, and by every pitch
  too (R3).
- **Parts with a side**, such as the helmet's ear flap, get a reflected twin for left-handers (R2).
- **No pause**: every shape and color is made while the game loads, and draws with a graphics program already in use (R5).
- **The tab**: Team color and Skin tone join the bat's rows, with a small picture of the batter beside the bat's. It was measured to
  fit every screen of the fit list (R6, R7).
- **Settings version 10** (R8).

## Technical Context

**Language/Version**: Rust 1.98.0; edition 2024 (unchanged)

**Primary Dependencies**: Bevy 0.20.1, serde / serde_json, web-sys 0.3.107, Trunk 0.22.2. No new crates or features.

**Storage**: Browser local storage. `derby.settings` goes to version 10 (`team_color`, `skin_tone`). Records are unchanged.

**Testing**: `cargo test` for the shapes, joints, mirrors, cover, colors, settings and layouts ([contracts/](contracts/)). A sheet
of poses to look at, made by a test run by hand. Playwright for the picks by each input, the save, and the first pitch and swing
after a change. The owner's playtests ([quickstart.md](quickstart.md)).

**Target Platform**: unchanged from spec 012. Chrome 140+ and Firefox 141+ desktop, Edge verified; Chrome for Android; Safari on iOS
and iPadOS 18+; WebAssembly on GitHub Pages; native desktop for development.

**Project Type**: Single-package Rust/Bevy game with a static PWA shell (unchanged)

**Performance Goals**: As smooth as v0.6.0. The first pitch, the first swing, the first change of a pick, and the first pitch and
swing after it at most 50 ms slower than the second, in the test browser. Opening the game on the owner's PC at most 0.25 s slower
than v0.6.0.

**Constraints**:
- `.wasm` and sounds together grow by at most 189,173 bytes (2% of v0.6.0's 9,458,659-byte `.wasm`). The trial's bodies added 6,948.
- No new image, font, model or sound file.
- No file in `src/game/` changes, and no recorded value or existing test's number is edited. A test may change only to measure the
  drawn parts in place of the boxes, to accept round parts and reflected twins, to list the two new rows, to expect the second
  picture beside the first, or to expect version 10.

**Scale/Scope**: 3 user stories, 24 functional requirements. Three figures of about 25 parts each, 11 picks' materials, two rows,
one picture.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-checked after Phase 1 design.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. Browser-first playability | PASS | The picks work by keyboard, mouse and touch, checked in Playwright and in each browser |
| II. Client-only by default | PASS | Local storage only; no new file to fetch |
| III. Vertical slices | PASS | US1 is a better batter on its own; US2 adds the other two; US3 the picks. The principle puts cosmetics after the core loop, which has been complete since v0.1.0 |
| IV. Deterministic, testable rules | PASS | The rules are not touched. The figures stay functions of the rule clock |
| V. Performance and simplicity | PASS | No crates or model files. One way of making a part serves all three figures and the picture |
| Delivery: PWA and offline | PASS | Nothing added to the offline list |
| Delivery: input validated on targets | PASS once the by-hand checks are done | The two rows in each browser, by each input |
| Delivery: licensing | PASS | Every shape is made for the project; no team, player, maker, logo or number |
| Delivery: budgets recorded | PASS | Above and in the quickstart |
| Workflow: focused tests and recorded findings | PASS | A test per contract rule; playtests recorded with browser, screen and input |

Post-design re-check (after Phase 1): still PASS. The trial answered the spec's one open point: the two rows and the second picture
fit.

## Project Structure

### Documentation (this feature)

```text
specs/013-better-player-models/
├── plan.md
├── research.md
├── trial-shapes.md            # the trial's shapes and colors, a starting point
├── data-model.md
├── quickstart.md
├── checklists/
│   └── requirements.md
├── contracts/
│   ├── players-look.md        # the parts, joints, sides and colors
│   └── team-and-skin.md       # the rows, the pictures, storage
└── tasks.md                   # created by /speckit-tasks
```

### Source Code (repository root)

```text
src/
├── app.rs                     # tests only: one round is the same with every pick
├── platform/
│   └── persistence.rs         # the team color and skin tone, version 10
└── presentation/
    ├── body.rs                # NEW: rings, the smooth skin over them, every part's shape, the batter's picture
    ├── figures.rs             # hangs the new parts on today's joints; colors that follow the settings
    ├── plate_view.rs          # tests only: the gap tests measure the drawn parts
    └── ui/
        ├── settings.rs        # the two rows and the batter's picture
        ├── hud.rs             # tests only: the scoreboard test measures the drawn parts
        └── layout_support.rs  # the second picture in the fit check

assets/README.md               # records that the players are made for the project, in code
tests/e2e/smoke.spec.js        # the picks, the save, the first pitch after a change
tests/e2e/settings-layout.js   # neither picture is a button
tests/browser-smoke.md         # spec 013 checks and playtests
```

**Structure Decision**: Same single-package layout. The shapes get their own file, as the bat's did: `figures.rs` is long already,
and Settings uses the shapes too.

## Build Order

Each step leaves the game playable and the tests passing:

1. **The tools**: rings and the smooth skin, the sheet of poses, and today's boxes kept in the tests as v0.6.0's batter.
2. **US1**: the batter, both hands, in today's blue. Side-by-side pictures for the owner, then a playtest. The pitcher and the
   catcher stay blocky until the owner has said yes (SC-005).
3. **US2**: the pitcher, then the catcher and its gear. Playtest of the release and the catch.
4. **US3**: both settings and version 10 together, the rows, the colors on the figures, the picture. Playtest.
5. **Finish**: the first pitch and swing after a change, notes in the older specs, checks in each browser, size, and the release
   gates.

## Risks

| Risk | Plan |
|------|------|
| The owner does not like the look | Shown after the batter alone, before the other two are built. One ring's numbers change one shape |
| The arms look stuck on at the shoulder, as in the trial | Tuned on the sheet of poses in US1, with the arms down and raised |
| The windup reads worse on a thinner pitcher, far away | The owner times a round in US2; the glove, the socks and the leg can be made a little bigger |
| Two parts at a joint flicker | Never the same size there; a test compares them |
| Catcher's gear and the mitt pass through each other in the crouch | Looked at on the sheet of poses first, since the trial did not try the gear; the mitt's existing clearance tests, with the gear's size |
| Green on grass or black on the backdrop is hard to see | Tuned on one screenshot of all six; SC-007 is the owner's |
| More parts and points slow a phone | About 5,000 points more for each player is little, and fewer sides can be used on the far ones. Measured after the batter alone and at the end; no real phone is measured, as for v0.6.0 |
| A tuned shape breaks the clear space by the zone | Spec 009's tests measure the drawn parts on every run |

## Complexity Tracking

No constitution violations to justify.
