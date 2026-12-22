---

description: "Task list for spec 012, wood and aluminum bats"
---

# Tasks: Wood and Aluminum Bats

**Input**: Design documents from `/specs/012-wood-aluminum-bats/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: Included. The `Rules the tests enforce` lists in [contracts/](contracts/) hold them. Where a story has its own test tasks,
write them first and confirm they fail. Elsewhere a task writes its tests before its code.

**Organization**: Grouped by user story. US1 (a wood or an aluminum bat that looks real) is a better bat on its own. US2 gives each
material its sounds. US3 adds the colors and the two-piece shape.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependency on an incomplete task)
- **[Story]**: User story label (US1–US3) for story-phase tasks
- Every task names its exact file path
- Every task leaves the project compiling and its tests passing, apart from tests written first and still waiting for their
  story. A task that changes a shared type or function updates every caller and test it breaks in the same task, even in files
  it does not name
- **No file in `src/game/` changes, no recorded value changes, and no existing test's numbers are edited** (FR-003, SC-001). A test
  may be edited only for the reasons in plan.md `Constraints`

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Confirm the starting point.

- [X] T001 Run `cargo test`, fmt, clippy and the wasm check on the unchanged code, and build the release `.wasm`. Compare with the baseline in `specs/012-wood-aluminum-bats/quickstart.md` and correct the table if they differ

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: The round bat, natural wood for everyone, in place of the two boxes. Every story draws it.

- [X] T002 In a new `src/presentation/bat.rs`, add the one-piece shape list and the function that turns a list into a mesh, in two parts, with the same vertex attributes and index type as a `Cuboid` (data-model.md `Bat look`; contracts/bat-look.md `Shape`; research R1, R3; FR-001). Tests first: the list keeps its rules and has no step in it; the mesh is closed, faces outward, is its own mirror image across the pitch line, and has a `Cuboid`'s layout
- [X] T003 In `src/presentation/figures.rs`, draw the batter's bat from T002's two parts in natural wood instead of the two boxes, and add the knob's box to `batter_part_corners` (contracts/bat-look.md `Shape`; FR-004, SC-006). Change `the_batters_part_corners_are_the_drawn_ones` to check that every point of the drawn bat is inside the bat's measured boxes, and `every_figure_part_is_a_box_its_own_mirror` (now `every_figure_part_is_its_own_mirror`) to accept the bat's round parts as their own mirror; both keep today's checks for every other part. Spec 009's gap tests in `src/presentation/plate_view.rs`, the scoreboard test that uses the corners in `src/presentation/ui/hud.rs`, and every pose and contact test pass unedited. Done 2026-12-21: 636 lib + 25 `round_flow` tests pass, `.wasm` +2,472 bytes. Playwright with WebKit: 66 passed, 21 skipped, and spec 011's mid-round test failed now and then on the phone and tablets, on v0.5.0's build too: after a hit to left field the camera turns and the right-hander shows on the screen's right. That test now runs with reduced motion, so the camera stays put; it passed 15 times out of 15

**Checkpoint**: the game plays as before, with a round wood bat.

---

## Phase 3: User Story 1 - Pick a wood or an aluminum bat that looks real (Priority: P1) 🎯 MVP

**Goal**: The player picks Wood or Aluminum on the new Customization tab, sees it in a picture there and in the batter's hands, and it is
kept.

**Independent Test**: Play a round with the wood bat, look at it in both camera views, then pick Aluminum in Settings and do the same.
Each looks like a real bat of its kind, and they are told apart at a glance.

### Tests for User Story 1 ⚠️

> Write these first and confirm they fail.

- [X] T004 [P] [US1] In `src/presentation/figures.rs`, test that the batter's two bat parts follow the settings' material on the next frame, on the title, in a round and while paused, for either hand; that they use the expected mesh and material; that the grip shows above the top hand; and that changing the bat adds no mesh and no material (contracts/bat-look.md `Rules the tests enforce`; FR-006, FR-015, FR-016, FR-017)
- [X] T005 [P] [US1] In `src/presentation/ui/settings.rs` and `src/presentation/ui/layout_support.rs`, test the Customization tab: second of four; the Bat row by key, click and tap, both ways, saved at once; the focus order; the picture on this tab only, no focus stop, changed on the same frame as the row, and following the picture rules of contracts/customization-tab.md; and spec 011's fit test over four tabs for both materials, with the picture (FR-002, FR-011, FR-012, FR-013, SC-009)
- [X] T006 [P] [US1] In `tests/e2e/smoke.spec.js`, test Bat picked by keyboard, mouse and touch and kept after a reload, and a real v0.5.0 save (version 8) opening with the natural wood bat and every other field and best score kept (contracts/customization-tab.md `Rules the tests enforce`; FR-014). Test too that after picking Aluminum, the first pitch and first hit are at most 50 ms slower than the second, the first swing a hit, as spec 011's test does after a change of hands (FR-016, SC-007)

### Implementation for User Story 1

- [X] T007 [US1] In `src/platform/persistence.rs`, add the four bat settings as settings version 9, all in this task so the version goes up only once (data-model.md `Player settings.bat`, `Player settings.wood_color`, `Player settings.aluminum_color`, `Player settings.aluminum_shape`; contracts/customization-tab.md `Storage`; FR-014, FR-019). Tests first: each row of the storage table, an unknown value in each field in turn, versions 0 and 10 unreadable, Restore defaults, and best scores untouched. In `tests/e2e/smoke.spec.js`, change the saves expected after a load to version 9 with the bat's defaults
- [X] T008 [US1] In `src/presentation/bat.rs`, add the finishes: the material for each value of data-model.md `Bat.wood_color` and `Bat.aluminum_color`, and the grip (contracts/bat-look.md `Finish`; research R2). The colors may be the trial's; T024 tunes them. In `src/presentation/figures.rs`, make every bat mesh and material when the figures are made, and point the two drawn parts at the pair for the settings (data-model.md `Bat.material`; contracts/bat-look.md `Changing it`). T004 passes
- [X] T009 [US1] In `src/presentation/bat.rs`, draw the bat's picture from the same shape list and colors (contracts/customization-tab.md `The picture`; research R6). Tests first: a point in the grip and one in the barrel have the picked bat's colors, the ends are round, the lighter edge goes all round, and the picture changes with the material and with the color shown (the two-piece lip comes with T024)
- [X] T010 [US1] In `src/presentation/ui/settings.rs`, add the Customization tab after General with the Bat row (data-model.md `Settings rows.Bat`) and the picture under it, drawn again only when the bat changes (contracts/customization-tab.md `The tab`, `The picture`; research R5). Update the existing tab tests only to list the new tab and row. In `tests/e2e/settings-layout.js`, find the tab line by four buttons, and check that the picture is never taken for a button. T005 and T006 pass
- [X] T011 [US1] In `src/app.rs`, test that one scripted round, same seed and inputs, gives the same pitches, hits, flights and score with every material, color and shape, and with the bat changed while paused in the middle (FR-003, FR-015, SC-001)
- [X] T012 [US1] Run the gates: fmt, clippy, `cargo test`, the wasm check and Playwright, and confirm `git diff --stat main -- src/game` is empty. Take screenshots of both bats in the stance, load, contact and follow-through, a miss and a pitch let go, in the plate view at each height and in the side view, for both hands, with reduced motion off and on, and of the tab on the fit list's screens, and look at them: round, hands on the handle, bat on the ball, metal that shines. Done 2026-12-21: 660 lib + 25 `round_flow` tests, `.wasm` +13,018 bytes over v0.5.0, Playwright green on every device; the numbers and the two test-helper faults it found are in `tests/browser-smoke.md`, T013
- [X] T013 [US1] Owner playtest, `The bat` steps of `specs/012-wood-aluminum-bats/quickstart.md`, on the PC, with the phone and tablet checked by Claude in Playwright and recorded as emulated, in `tests/browser-smoke.md` with browser, device, viewport, input and result

**Checkpoint**: a wood and an aluminum bat, picked, seen and kept, both with today's sounds. Releasable, once T029 and T030 are run for it.

---

## Phase 4: User Story 2 - Wood cracks and aluminum pings (Priority: P2)

**Goal**: Each material has its own ordinary hit, sweet-spot hit and foul, and the owner has picked aluminum's ping.

**Independent Test**: Without looking at the screen, listen to an ordinary hit, a sweet-spot hit and a foul with each bat. The material is
clear each time, and within a material the three are told apart.

### Tests for User Story 2 ⚠️

> Write these first and confirm they fail.

- [X] T014 [P] [US2] In `src/presentation/animation.rs`, test which sound plays for every result and bat, read from the settings at the moment of the hit; and in Settings, one ordinary hit for a change of Bat, of Volume, or of both at once, and none for a color, a shape, a load, or when muted or at 0% (contracts/bat-sounds.md `Which sound plays`, `In Settings`; FR-008, FR-010). Change today's cue tests only to name the new sounds
- [X] T015 [US2] In `src/presentation/animation.rs`, test the files against the table of contracts/bat-sounds.md `The files`, both pings included: format, size, start, ring and loudness (FR-009, SC-003). In `src/presentation/theme.rs`, test that `web/service-worker.js` lists every sound the game loads and no other

### Implementation for User Story 2

- [X] T016 [US2] In a new `scripts/bat_sounds.py`, standard library only, make the wood sounds and both versions of the aluminum ones into `assets/audio/`, and print each one's length and loudness (data-model.md `Bat sounds`; contracts/bat-sounds.md `The files`; research R4; FR-008, FR-008a). Run it twice and confirm the same bytes. T015's file tests pass
- [X] T017 [US2] In `src/presentation/animation.rs`, choose the hit sound by result and material, and play the picked bat's ordinary hit for a change of Bat or Volume (data-model.md `Bat sounds`). Replace the three old sounds in `src/app.rs`, `web/service-worker.js`, `assets/README.md` (with how the new ones were made; FR-018) and `assets/audio/`, and the sound that fails to load in `tests/e2e/smoke.spec.js`. T014 and T015 pass
- [X] T018 [US2] In `src/presentation/ui/settings.rs` and `src/presentation/animation.rs`, add the temporary Ping row, Classic or Modern, not saved, playing the picked one when it changes (contracts/bat-sounds.md `Choosing the ping`). It is marked as temporary in the code, and T021 takes it out
- [X] T019 [US2] Run the gates as in T012. Check the hit sounds' loudness against the pitch, swing and home run sounds by measuring the files, and that no recorded hit changed
- [X] T019a [US2] Added by the first listen of T020: make the bat easy to hear. Tests first in `src/presentation/animation.rs`: a home run sounds like the hit alone, and both whooshes are at least 3 dB below every bat sound. Then take the home run sound out of `src/presentation/animation.rs`, `web/service-worker.js`, `assets/README.md` and `assets/audio/`, and make `assets/audio/pitch.wav` and `assets/audio/swing.wav` 12 dB quieter (contracts/bat-sounds.md `Which sound plays`, `The files`; FR-009). Run the gates again
- [X] T020 [US2] Owner playtest, `The sounds` steps of `specs/012-wood-aluminum-bats/quickstart.md`, on the PC, recorded in `tests/browser-smoke.md` with browser, device, viewport, input and result (SC-002). Claude makes the ten-hit blind test as a throwaway page outside the repository. If a sound is not right, change its numbers in `scripts/bat_sounds.py` and play again. **The owner picks the ping**
- [X] T021 [US2] Take out the Ping row and its code from `src/presentation/ui/settings.rs` and `src/presentation/animation.rs`, and the version not picked from `scripts/bat_sounds.py`, `assets/audio/`, `assets/README.md`, `src/app.rs` and `web/service-worker.js`; the picked one keeps the plain names of data-model.md `Bat sounds`. Record the choice in `specs/012-wood-aluminum-bats/research.md` R4, and narrow the ring test to it. Run the gates again (FR-008a)

**Checkpoint**: wood cracks, aluminum pings, and one ping is left. Releasable, once T029 and T030 are run for it.

---

## Phase 5: User Story 3 - Pick the bat's color and shape (Priority: P3)

**Goal**: Six woods, four metals, and aluminum in one or two pieces, each remembered.

**Independent Test**: Go through every color of both materials and both aluminum shapes in Settings, and look at each bat in the batter's
hands. Each matches its name and is told apart from the others.

### Tests for User Story 3 ⚠️

> Write these first and confirm they fail.

- [X] T022 [P] [US3] In `src/presentation/ui/settings.rs`, test Bat color and Bat shape: the picked material's colors in order, both ways and wrapping; each material's color and the shape back after switching and back; the shape shown, pressed and focused only for aluminum; the panel's size and Back's place the same for both materials; the compact split; Restore defaults from every tab; and the fit test with every value (contracts/customization-tab.md `The tab`, `Rules the tests enforce`; FR-005, FR-006, FR-007, FR-013, SC-009)
- [X] T023 [P] [US3] In `tests/e2e/smoke.spec.js`, test going from the title to a red two-piece aluminum bat and Back, by keyboard, mouse and touch, in under 20 seconds, and the bat kept after a reload (SC-005). Change T006's first-pitch test to pick that bat, so that every new part is seen for the first time (FR-016, SC-007)

### Implementation for User Story 3

- [X] T024 [US3] In `src/presentation/bat.rs` and `src/presentation/figures.rs`, add the two-piece body, made with the others at load (data-model.md `Bat look`, `Bat.aluminum_shape`; contracts/bat-look.md `Shape`; FR-007). Tests first: only this list has a step in it, it is inside the measured boxes, T004's checks hold for every bat in turn, and the picture shows the lip. Tune the ten finishes on one screenshot of all ten in the batter's hands: dark woods deeper and duller than the trial's, black wood told from black aluminum (contracts/bat-look.md `Finish`; research R2; FR-005, FR-006)
- [X] T025 [US3] In `src/presentation/ui/settings.rs`, add the Bat color and Bat shape rows (data-model.md `Settings rows.Bat color`, `Settings rows.Bat shape`; contracts/customization-tab.md `The tab`), with `SettingsTab::shown_rows` told the material, and the empty place kept for wood in one column. T022 and T023 pass
- [X] T026 [US3] Run the gates as in T012. Take screenshots of every bat in the plate and side views and in the picture, in every theme, and look at them: each like its name, each told apart, the lip seen in the picture and up close, and a black bat clear of the batter and the dark parts of the field
- [X] T027 [US3] Owner playtest, `Colors and shape` steps of `specs/012-wood-aluminum-bats/quickstart.md`, on the PC, with the phone part played by Claude in Playwright and recorded as emulated, in `tests/browser-smoke.md` with browser, device, viewport, input and result (SC-004, SC-010)

**Checkpoint**: the whole spec works and is saved.

---

## Phase 6: Polish & Cross-Cutting Concerns

- [X] T028 [P] Add short "changed by spec 012" notes, pointing to `specs/012-wood-aluminum-bats/contracts/`, in `specs/003-hitting-model/contracts/hit-readout.md` (the hit sounds), `specs/001-browser-home-run-game/spec.md` (a home run has no sound of its own), `specs/004-player-models/contracts/figures.md` (the bat), `specs/009-plate-view-clarity/contracts/batter-and-boxes.md` (the bat's measured boxes), `specs/011-handedness/contracts/mirror-figures.md` (the bat is round, still its own mirror), `specs/011-handedness/contracts/settings-rows.md` and `specs/002-unified-game-ui/contracts/ui-screens.md` (four tabs), and `specs/010-hit-feel/contracts/view-after-hit.md` and `specs/010-hit-feel/tasks.md` (the deferred User Story 3 now takes settings version 10)
- [X] T029 The `Every browser` steps of `specs/012-wood-aluminum-bats/quickstart.md`, in Chrome, Edge and Firefox by keyboard and mouse, and Safari by touch, recorded in `tests/browser-smoke.md` with browser, device, viewport, input and result (constitution: input validated on the target browsers). As the owner chose for spec 011: the PC browsers by a script on the owner's PC, and Safari in Playwright's WebKit as an emulated iPhone, recorded as such
- [X] T030 Run the `Release gates` in `specs/012-wood-aluminum-bats/quickstart.md`, and record them in `tests/browser-smoke.md` (SC-008)
- [X] T031 Set the status in `specs/012-wood-aluminum-bats/spec.md` to Complete, with any accepted exceptions, and tick every finished task in this file. No release while T029 or T030 is open

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: none.
- **Foundational (Phase 2)**: after Phase 1. Every story needs it.
- **US1 (Phase 3)**: after Phase 2.
- **US2 (Phase 4)**: after US1, since the sounds follow the material picked there.
- **US3 (Phase 5)**: after US1. In practice after US2, so it is built with the picked ping and the Ping row gone.
- **Polish (Phase 6)**: after the stories you ship.

### Within Each User Story

- Foundational: T002 → T003.
- US1: T004, T005 and T006 → T007 → T008 → T009 → T010 → T011 → T012 → T013 (owner).
- US2: T014 → T015 → T016 → T017 → T018 → T019 → T019a → T020 (owner) → T021.
- US3: T022 and T023 → T024 → T025 → T026 → T027 (owner).

### Parallel Opportunities

- T004, T005 and T006. T022 and T023.
- T028 beside T029 and T030.

---

## Parallel Example: User Story 1

```text
Task: "Bat parts follow the settings, tests in src/presentation/figures.rs" (T004)
Task: "Customization tab tests in src/presentation/ui/settings.rs" (T005)
Task: "Bat picked, kept, and the v0.5.0 save in tests/e2e/smoke.spec.js" (T006)
```

---

## Implementation Strategy

### MVP First (User Story 1)

1. Phases 1 and 2: the round bat.
2. Phase 3: the two materials, the tab, the picture and the save.
3. **Stop and validate**: the owner plays it. Releasable on its own.

### Incremental Delivery

1. US1 → playtest → release if wanted.
2. US2 → playtest by ear, the ping picked → release if wanted.
3. US3 → playtest → release.

### Where the work waits for the owner

T013 (the bat), T020 (the sounds and the ping) and T027 (colors and shape).

---

## Notes

- Commit only when the owner asks.
- A playtest records what the owner said, not what was expected.
- Throwaway builds use their own folder outside the repository, never the project's `target`.
- The trial's code is not copied into the repository unseen: its taper was slightly too wide and its dark woods too pale (research R1, R2).
- Run speckit analyze before building (owner's rule since spec 010). Run 2026-12-21; its fixes are applied: tasks that share a file or wait for one another are
  no longer marked parallel (T007, T015, T016), the first-pitch check comes with US1 (T006), the lip is drawn with its shape (T024), every bat
  plays the same-round test (T011), and three gaps in the contracts and plan are closed (which box tests may change, when a sound
  starts, what the Ping row plays).
