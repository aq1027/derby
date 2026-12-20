# Implementation Plan: Handedness

**Branch**: `011-handedness` | **Date**: 2026-12-18 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/011-handedness/spec.md`

## Summary

The player picks the batter's hand and the pitcher's hand in Settings. A left-hander is the exact mirror of a right-hander.

- **The rules** take a match-up and still give world positions. A left-handed pitcher's pitch is mirrored across the pitch line. A
  left-handed batter's hit is worked out in the batter's terms and its launch mirrored. Right against right takes the same path with
  no flips, so nothing recorded changes (research R1).
- **The figures** are posed right-handed and their transforms reflected. Every part is a box, so a left-hander uses the same meshes
  and materials, and there is nothing new to get ready behind the loading screen (R2).
- **The side view** moves to the mirror of its spot for a left-handed batter. The other views are on the pitch line already (R3).
- **Settings** gets Batter and Pitcher rows; the round keeps the match-up it started with (R5, R6). Settings version 8 (R7).
- **Settings tabs** (User Story 4, added 2026-12-19): eleven rows ran off a tablet and a computer window, so the rows go into three
  tabs, General, Video and Audio, under the heading. Each tab fits every screen of the fit list at every size, so R5's closer rows
  at Large come out (R9).

## Technical Context

**Language/Version**: Rust 1.98.0; edition 2024 (unchanged)

**Primary Dependencies**: Bevy 0.20.1, serde / serde_json, web-sys 0.3.107, Trunk 0.22.2. No new crates.

**Storage**: Browser local storage. `derby.settings` goes to version 8 (`batter_hand`, `pitcher_hand`). Records are unchanged.

**Testing**: `cargo test` for the mirror, the settings, the tabs and the layouts on the fit list ([contracts/](contracts/)).
Playwright for the tabs on a computer, tablet and phone, the rows, the save and the first pitch after a switch. The owner's playtest of the four match-ups ([quickstart.md](quickstart.md)).

**Target Platform**: unchanged from spec 010. Chrome 140+ and Firefox 141+ desktop, Edge verified; Chrome for Android; Safari on iOS
and iPadOS 18+; WebAssembly on GitHub Pages; native desktop for development.

**Project Type**: Single-package Rust/Bevy game with a static PWA shell (unchanged)

**Performance Goals**: 60 fps on the test devices. The first pitch after a switch at most 50 ms slower than the second, in the test
browser. Opening the game on the owner's PC at most 0.25 s slower than v0.4.0.

**Constraints**:
- `.wasm` growth ≤ 188,746 bytes (2% of v0.4.0's 9,437,313).
- No new image, font or sound assets. No new meshes or materials for the left-handers.
- With both hands right, no recorded pitch, hit, flight, sample round or camera hash changes, and no existing test's numbers are
  edited. A test may change only to name the match-up it already used, to list the new rows in the focus order (R5), or to pick the
  tab a row is in and list the tabbed focus order (R9).

**Scale/Scope**: 4 user stories, 16 functional requirements. One match-up type in the rules, one pose mirror, one camera spot, two
settings rows, three settings tabs.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-checked after Phase 1 design.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. Browser-first playability | PASS | The rows work by keyboard, mouse and touch, checked in Playwright and by hand in Chrome, Firefox, Edge and Safari |
| II. Client-only by default | PASS | Local storage only; older saves carried over |
| III. Vertical slices | PASS | US1 (left-handed batter) plays against today's pitcher on its own; US2 adds the pitcher; US4 makes Settings fit; US3 the save |
| IV. Deterministic, testable rules | PASS | The match-up is an input to pure rule functions; each match-up is tested against its mirror |
| V. Performance and simplicity | PASS | No crates, assets, meshes or materials. The mirror is a few small functions. Tabs reuse the game's buttons and focus, and remove R5's special case |
| Delivery: PWA and offline | PASS | Nothing in the shell changes |
| Delivery: input validated on targets | PASS once the by-hand checks are done | The two rows in each browser, by each input |
| Delivery: licensing | PASS | Nothing added |
| Delivery: budgets recorded | PASS | Above and in the quickstart |
| Workflow: focused tests and recorded findings | PASS | A mirror test per rule; playtests recorded with browser, screen and input |

Post-design re-check (after Phase 1): still PASS. Research changed one thing in the spec's favour: the left-handed figures need nothing
prepared (R2), so FR-011 holds by design and SC-004 only has to confirm it. The Settings fit was measured with the two rows in a
throwaway copy (R5): it needs the rows closer together at the Large size, which the plan includes.

Re-check after User Story 4 (2026-12-19): still PASS. R5 had missed the tablet and computer sizes; R9 measured tabs on the fit list in
a throwaway copy, and every tab fits every layout. Principle I gains the tabs by keyboard, mouse and touch, checked in Playwright on
each kind of device (SC-009).

## Project Structure

### Documentation (this feature)

```text
specs/011-handedness/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── checklists/
│   └── requirements.md
├── contracts/
│   ├── mirror-rules.md      # the match-up in the rules, and what mirrors
│   ├── mirror-figures.md    # posing and reflecting the figures; the side view
│   └── settings-rows.md     # the rows, the tabs, the fit list, the round's match-up, storage
└── tasks.md                 # created by /speckit-tasks
```

### Source Code (repository root)

```text
src/
├── game/
│   ├── pitching.rs       # Hand, MatchUp; Location mirrored
│   ├── pitch.rs          # Pitch::for_match_up: target and break mirrored for a left-handed pitcher
│   ├── hitting.rs        # Launch::mirrored
│   ├── swing.rs          # the batter-side location in, the mirrored launch out
│   └── state.rs          # the round keeps its match-up
├── app.rs                # the match-up taken at Start; pitch spin axis mirrored; review location from the pitch
├── platform/
│   └── persistence.rs    # Hand settings, version 8
└── presentation/
    ├── figures.rs        # pose in right-handed terms, reflect per figure
    ├── camera.rs         # side view spot by the batter's hand
    └── ui/
        ├── settings.rs   # the Batter and Pitcher rows, the tabs, "next round"
        ├── input_map.rs  # the tab action; Settings opens on the tab left
        └── layout_support.rs  # the fit list

tests/e2e/smoke.spec.js   # the tabs, the rows, the save, a v0.4.0 save, the first pitch after a switch
tests/browser-smoke.md    # spec 011 checks and playtests
```

**Structure Decision**: Same single-package layout. The match-up lives with the other pitch rules in `src/game/`; the reflection of
the figures lives in `figures.rs` beside the poses it reflects.

## Build Order

Each step leaves the game playable and the tests passing:

1. **The match-up in the rules**, always right against right: every test passes unedited.
2. **US1**: the left-handed batter in the rules, the figure, the side view, a temporary way to choose it, and the mirror tests.
   Playtest.
3. **US2**: the left-handed pitcher in the rules, the figure and the drawn spin, with its mirror tests. Playtest of all four
   match-ups.
4. **US4** (added 2026-12-19): the Settings tabs, the fit list in the tests, R5's closer rows taken out. Playtest on the PC.
5. **US3**: storage, the two rows, the round's match-up and "next round", checked in the browser on the tabbed Settings.
6. **Finish**: the first pitch after a switch, checks by hand in each browser, size, and the release gates.

Steps 1 to 3 and the storage, rows and round's match-up of step 5 were built before User Story 4 was added.

## Risks

| Risk | Plan |
|------|------|
| A rule reads a side in a place research missed, so a left-hander is not an exact mirror | The mirror tests compare whole rounds, not single functions: same seed and swings, every match-up against its mirror |
| A figure part is not symmetric after all (a logo, a stripe, a seam) | Every part is a plain box today; a test checks the figures use only box meshes, so a later part that is not fails it |
| A pose input is missed when posing in right-handed terms, so the left-hander looks wrong (bat missing the ball) | The figure tests run for both hands: the bat meets the ball at every contact step, for each hand |
| Settings no longer fits with eleven rows | It did not, on a tablet and a computer window (R9). Tabs fit every screen of the fit list with room; the fit test covers the fit list, every tab, theme, size and value |
| A later setting makes a tab too long | Five rows is the most a tab has; the fit test fails if a row is added that does not fit, and it goes into another tab |
| A left-hander looks wrong to the owner even as an exact mirror | The playtest asks for it per match-up. Changes after that would be their own tuning |

## Complexity Tracking

No constitution violations to justify.
