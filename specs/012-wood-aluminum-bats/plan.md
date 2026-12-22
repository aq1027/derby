# Implementation Plan: Wood and Aluminum Bats

**Branch**: `012-wood-aluminum-bats` | **Date**: 2026-12-21 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/012-wood-aluminum-bats/spec.md`

## Summary

The batter's two-block bat becomes a round one, in wood or aluminum, that the player picks on a new Customization tab in Settings. Each
material has its own hit sounds. The bat changes only what is seen and heard: no file of the rules changes.

- **The bat** is a turned shape made in code from a short list of widths, in two parts so that aluminum can have a black grip. A trial
  looked right in both views, and metal reads as metal under today's lights (research R1, R2).
- **No pause**: every shape and color is made while the game loads, and draws with a graphics program the game already uses (R3).
- **The sounds**: six short files, made by a script kept in the repository, replace today's three. Aluminum's are made in two versions
  for the owner to pick from (R4).
- **The tab**: Bat, Bat color and Bat shape, with a picture of the bat under them. The fourth tab and the picture were measured to fit
  every screen of the fit list (R5, R6).
- **Settings version 9** (R7).

## Technical Context

**Language/Version**: Rust 1.98.0; edition 2024 (unchanged). Python 3 standard library for the sound script, run by hand, not in the
build.

**Primary Dependencies**: Bevy 0.20.1, serde / serde_json, web-sys 0.3.107, Trunk 0.22.2. No new crates or features.

**Storage**: Browser local storage. `derby.settings` goes to version 9 (`bat`, `wood_color`, `aluminum_color`, `aluminum_shape`). Records
are unchanged.

**Testing**: `cargo test` for the shape, the look, the sounds' files and choice, the settings and the layouts ([contracts/](contracts/)).
Playwright for the tab by each input, the save and the first pitch and hit after a change. The owner's playtests by eye and ear
([quickstart.md](quickstart.md)).

**Target Platform**: unchanged from spec 011. Chrome 140+ and Firefox 141+ desktop, Edge verified; Chrome for Android; Safari on iOS and
iPadOS 18+; WebAssembly on GitHub Pages; native desktop for development.

**Project Type**: Single-package Rust/Bevy game with a static PWA shell (unchanged)

**Performance Goals**: As smooth as v0.5.0. The first pitch and the first hit after a change of bat at most 50 ms slower than the second,
in the test browser. Opening the game on the owner's PC at most 0.25 s slower than v0.5.0.

**Constraints**:
- `.wasm` and sounds together grow by at most 188,873 bytes (2% of v0.5.0's 9,443,682-byte `.wasm`). The whole trial added 8,732 to the
  `.wasm`; the sounds are expected to add under 80,000.
- No new image, font or model file. Each sound at most 30 KB.
- No file in `src/game/` changes, and no recorded value or existing test's number is edited. A test may change only to name the new sound
  files, to list the new tab and rows, to expect version 9, to measure the round bat inside today's boxes, or to accept it as a
  figure's one round part (R1), or, since the T020 playtest, to expect no home run sound.

**Scale/Scope**: 3 user stories, 20 functional requirements. Two bat shapes, eleven materials, six sounds, one tab with three rows and a
picture.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-checked after Phase 1 design.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. Browser-first playability | PASS | The tab works by keyboard, mouse and touch, checked in Playwright and in each browser |
| II. Client-only by default | PASS | Local storage only; the new sounds are in the offline list |
| III. Vertical slices | PASS | US1 is a better bat of each material on its own; US2 adds the sounds; US3 the colors and shape. The principle puts cosmetics after the core loop, which has been complete since v0.1.0 |
| IV. Deterministic, testable rules | PASS | The rules are not touched; the bat is read only by drawing, sound and Settings |
| V. Performance and simplicity | PASS | No crates, model files or picture files. One shape list feeds both the bat and its picture |
| Delivery: PWA and offline | PASS | The offline list changes with the sound files; a test compares it with what the game loads |
| Delivery: input validated on targets | PASS once the by-hand checks are done | The three rows in each browser, by each input |
| Delivery: licensing | PASS | The shape and sounds are made for the project; no maker's name, logo or model |
| Delivery: budgets recorded | PASS | Above and in the quickstart |
| Workflow: focused tests and recorded findings | PASS | A test per contract rule; playtests recorded with browser, screen and input |

Post-design re-check (after Phase 1): still PASS. The trial changed the spec twice: the knob sits just below the bottom hand, where it can
be seen (FR-004), and the picture shows on every screen, since it fits them all (FR-012).

## Project Structure

### Documentation (this feature)

```text
specs/012-wood-aluminum-bats/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── checklists/
│   └── requirements.md
├── contracts/
│   ├── bat-look.md            # the shape, the finishes, changing the bat
│   ├── bat-sounds.md          # which sound plays, the files, choosing the ping
│   └── customization-tab.md   # the tab, the picture, storage
└── tasks.md                   # created by /speckit-tasks
```

### Source Code (repository root)

```text
src/
├── app.rs                     # loads the new sounds
├── platform/
│   └── persistence.rs         # the bat's four settings, version 9
└── presentation/
    ├── bat.rs                 # NEW: the shape lists, the turned mesh, the finishes, the picture
    ├── figures.rs             # the batter holds the bat's two parts, which follow the settings
    ├── animation.rs           # the hit sounds by material; the sound of a change in Settings
    └── ui/
        ├── settings.rs        # the Customization tab, its rows and the picture
        └── layout_support.rs  # the picture in the fit check

assets/audio/                  # six bat sounds in place of three; README.md records them
scripts/bat_sounds.py          # NEW: makes the bat sounds
web/service-worker.js          # the offline list
tests/e2e/                     # four tabs in settings-layout.js; the bat's checks in smoke.spec.js
tests/browser-smoke.md         # spec 012 checks and playtests
```

**Structure Decision**: Same single-package layout. The bat gets its own file because the figures and Settings both use it, and
`figures.rs` is long already.

## Build Order

Each step leaves the game playable and the tests passing:

1. **The round bat**, natural wood for everyone: the shape, the mesh, the measured boxes. Every existing test passes.
2. **US1**: aluminum with its grip, the material setting and version 9 (all four fields at once, so the version goes up only once), the
   Customization tab with the Bat row, and the picture. Playtest.
3. **US2**: the script and the sounds, wood and both pings, the choice of sound, and the temporary Ping row. Playtest by ear; the owner
   picks; the row and the other ping go.
4. **US3**: the color and shape rows, the ten finishes tuned side by side, the two-piece bat. Playtest.
5. **Finish**: the first pitch and hit after a change, notes in the older specs, checks in each browser, size, and the release gates.

## Risks

| Risk | Plan |
|------|------|
| The sounds do not sound like a bat: numbers can check length and loudness, not that | The owner judges by ear in US2, before US3 is built. The script makes a new version from one changed number |
| The ping is tiring after many hits, or too loud | Levelled by its loudest 50 ms, not its peak; the shorter modern version is the other choice |
| The dark woods look alike or pink, as in the trial | Deeper colors and less shine, tuned on one screenshot of all ten; SC-004 is the owner's |
| A bat shape or finish needs a new graphics program, so the first pitch pauses | The layout test, and the first-pitch check in the browser |
| The picture and the bat stop matching | Both are made from the same shape list and colors |
| A later tab or a longer word does not fit | The fit test covers four tabs at every size; the tab line had room to spare at 740x360, Large |
| Playwright finds the tabs by counting three buttons in a line | The helper is changed to four with the tab, in US1 |

## Complexity Tracking

No constitution violations to justify.
