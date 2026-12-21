---

description: "Task list for spec 011, handedness"
---

# Tasks: Handedness

**Input**: Design documents from `/specs/011-handedness/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: Included. The success criteria are mirror properties and layouts, and the `Rules the tests enforce` lists in
[contracts/](contracts/) hold them. Where a story has its own test tasks, write them first and confirm they fail. Elsewhere a
task writes its tests before its code.

**Organization**: Grouped by user story. US1 (left-handed batter) plays against today's pitcher on its own. US2 adds the pitcher and
the Settings close-up that eleven rows need. US3 makes the choice wait for the next round and checks the save in a browser.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependency on an incomplete task)
- **[Story]**: User story label (US1–US3) for story-phase tasks
- Every task names its exact file path
- Every task leaves the project compiling and its tests passing, apart from tests written first and still waiting for their
  story. A task that changes a shared type or function updates every caller and test it breaks in the same task, even in files
  it does not name
- **With both hands right, no recorded pitch, hit, flight, sample round or camera hash changes, and no existing test's numbers are
  edited** (FR-002, SC-001). A test may be edited only to name the right-against-right match-up it already used, or to list the new
  rows in the focus order

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Confirm the starting point.

- [X] T001 Run `cargo test`, fmt, clippy and the wasm check on the unchanged code, `tests/round_flow.rs` included, and build the release `.wasm`. Compare with the baseline in `specs/011-handedness/quickstart.md` and correct the table if they differ

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: The match-up exists in the rules, the save and the round, always right against right, and changes nothing.

- [X] T002 [P] In `src/game/pitching.rs`, add `Hand` and `MatchUp` (data-model.md `Hand`, `Hand.sign`, `MatchUp.batter`, `MatchUp.pitcher`), and the two mirrors of contracts/mirror-rules.md `Terms`: a point across the pitch line and a turning axis. Tests first: the defaults are right, a mirror twice is no change, and `sign` is +1 and −1
- [X] T003 [P] In `src/platform/persistence.rs`, add `batter_hand` and `pitcher_hand` to `PlayerSettings` as settings version 8 (data-model.md `Player settings.batter_hand`, `Player settings.pitcher_hand`; contracts/settings-rows.md `Storage`). Tests first: versions 1 to 7, a v0.4.0 save of version 7 among them, read with both hands right and every other field kept; an unknown or missing hand reads as right; Restore defaults gives right; best scores untouched (FR-010, FR-013)
- [X] T004 In `src/game/pitch.rs`, add `Pitch::for_match_up` and keep `Pitch::new` as right against right. The pitch keeps its match-up and gives its location in the world and in the batter's terms (data-model.md `Pitch.location (world)`, `Pitch.location (batter's terms)`, `Pitch.plan`; contracts/mirror-rules.md `The pitch`). In `src/game/swing.rs`, make `SwingResult::resolve_pitch` take the location in the batter's terms. The path itself is not mirrored yet (T017). Every existing test passes unedited
- [X] T005 In `src/app.rs`, take the match-up from `PlayerSettings` at the start of every round with the difficulty (`GameplaySession::begin_round`), build pitches with `Pitch::for_match_up`, and publish the match-up in `PresentationSnapshot`: the round's during a round, the settings' otherwise (contracts/settings-rows.md `The round's match-up`; FR-009). Test first: a round started right against right keeps it after the settings change mid-round, and the next round takes the new one

**Checkpoint**: nothing has changed on the screen or in any recorded value, and every part of the game can read the match-up.

---

## Phase 3: User Story 1 - Bat left-handed (Priority: P1) 🎯 MVP

**Goal**: A left-handed batter stands in the first-base box, swings as the mirror of today, pulls to right field, and is seen from
the front in the side view.

**Independent Test**: Choose Batter: Left, play a round in each camera view, and swing early, on time and late. Early goes to right
field, late to left field, and the batter's front is seen in the side view.

### Tests for User Story 1 ⚠️

> Write these first and confirm they fail.

- [X] T006 [P] [US1] In `src/game/swing.rs`, test the hit mirror and "inside is the batter's" of contracts/mirror-rules.md `Rules the tests enforce`: every contact step of the window, loaded and not, every location, 50 seeds; landing mirrored within 1 foot, distance within 1 foot, same points, mirrored field zone (SC-002, FR-004, FR-005, FR-008)
- [X] T007 [P] [US1] In `src/presentation/figures.rs`, test the batter for both hands (contracts/mirror-figures.md `Rules the tests enforce`): the left-hander's pose is the reflection of the right-hander's to the last joint; the bat meets the ball at every contact step; a miss and a missed chase swing clear; nothing of the location shows before the bat meets the ball; the batter stays in the box's checked window; every figure part is a box mesh
- [X] T008 [P] [US1] In `src/presentation/camera.rs`, test that the side view faces the batter's front for both hands, and that the plate, follow and reduced-motion views are the same for both (contracts/mirror-figures.md `The views`)

### Implementation for User Story 1

- [X] T009 [US1] In `src/game/hitting.rs`, add `Launch::mirrored` (data-model.md `Launch.mirrored`), and in `src/game/swing.rs` mirror the launch for a left-handed batter before the flight (research R1). T006's hit tests pass
- [X] T010 [US1] In `src/presentation/figures.rs`, pose the batter in right-handed terms from mirrored inputs and reflect the anchor, every joint, and the swing streak when the batter is left-handed (data-model.md `Figure poses`; contracts/mirror-figures.md `Posing`; research R2). Restate the compile-time check on `BATTER_ANCHOR` as being in right-handed terms. In `src/app.rs`, `meet_contact_step` asks how far out front the batter reaches with the ball mirrored into the batter's terms (contracts/mirror-figures.md `Posing`). T007 passes, with a test that an early hit meets the ball at the same step for both hands (FR-003)
- [X] T011 [US1] In `src/presentation/camera.rs`, move the side view to the mirror of its spot for a left-handed batter (research R3). T008 passes (FR-007)
- [X] T012 [US1] In `src/presentation/ui/settings.rs`, add the Batter row after Ball flight, by keyboard, mouse and touch, saved at once (data-model.md `Settings rows.Batter`; contracts/settings-rows.md `The rows`; FR-001). List it in the focus-order tests. Spec 010's fit test must pass on every screen, theme and size with ten rows; if it does not, bring T020's closer rows forward into this task (research R5 measured eleven rows only)
- [X] T013 [US1] Run the gates: fmt, clippy, `cargo test`, the wasm check and Playwright. Take screenshots of a left-handed batter's stance, load, contact and follow-through in the plate view at each height and in the side view, and of an early and a late hit's flight, with reduced motion off and on, and look at them: mirror of a right-hander's, bat on the ball, early to right field
- [X] T014 [US1] Owner playtest, `Left-handed batter` steps of `specs/011-handedness/quickstart.md`, on the PC and the phone, recorded in `tests/browser-smoke.md` with browser, device, viewport, input and result

**Checkpoint**: a left-handed batter plays against today's pitcher. Releasable.

---

## Phase 4: User Story 2 - Face a left-handed pitcher (Priority: P2)

**Goal**: A left-handed pitcher throws with the left arm, and every pitch breaks the mirror way.

**Independent Test**: Choose Pitcher: Left and watch each kind of pitch with each batter. The pitcher throws left-handed and each pitch
breaks the mirror way of a right-hander's.

### Tests for User Story 2 ⚠️

> Write these first and confirm they fail.

- [X] T015 [P] [US2] In `src/game/pitch.rs` and `src/game/pitching.rs`, test the pitch mirror and Hard of contracts/mirror-rules.md `Rules the tests enforce`: every kind, every location each difficulty chooses, every step from release to the glove, mirrored within 1 inch with the same speed, plate step and window (SC-003); over 2,000 Hard pitches, the same kinds for every match-up and each miss on the side its break suits (FR-014, acceptance 2.3)
- [X] T016 [P] [US2] In `src/presentation/figures.rs`, test the pitcher for both hands: the pose is the reflection of the right-hander's; the ball is in the hand at the release and leaves it on the path; with the hands different, each figure follows its own hand; for every match-up the catcher's mitt meets an unhit pitch where it really is (contracts/mirror-figures.md)

### Implementation for User Story 2

- [X] T017 [US2] In `src/game/pitch.rs`, mirror the target and the break across the pitch line for a left-handed pitcher (data-model.md `Pitch.target`, `Pitch.break`; contracts/mirror-rules.md `The pitch`; FR-006). T015 passes; right against right unchanged
- [X] T018 [US2] In `src/presentation/figures.rs`, pose the pitcher in right-handed terms and reflect it, with the ball it holds, when the pitcher is left-handed; pose the figures in two passes when the hands differ, and always pose the catcher from the ball where it really is (contracts/mirror-figures.md `Posing`). T016 passes
- [X] T019 [P] [US2] In `src/app.rs`, mirror the drawn spin axis for a left-handed pitcher (research R4), and take `PitchReview`'s location from the pitch's world location (data-model.md `Pitch.location (world)`; spec acceptance 2.4). Test both
- [X] T020 [US2] In `src/presentation/ui/settings.rs`, add the Pitcher row after Batter (data-model.md `Settings rows.Pitcher`), and close the rows up at the Large size under 600 high so eleven rows fit with touch buttons of at least 44 px (contracts/settings-rows.md `The rows`; research R5; FR-012). List it in the focus-order tests. Spec 010's fit test must pass on all 48 layouts (SC-007)
- [X] T021 [US2] Run the gates as in T013. Take screenshots of each kind of pitch from each pitcher, in the plate and side views, and of the four match-ups' stances, with reduced motion off and on, and look at them: mirror breaks, glove on the right hand for a left-hander, ball from the left hand
- [X] T022 [US2] Owner playtest, `All four match-ups` steps of `specs/011-handedness/quickstart.md`, on the PC and the phone, recorded in `tests/browser-smoke.md` with browser, device, viewport, input and result (SC-008)

**Checkpoint**: all four match-ups play. Releasable with US3's checks.

---

## Phase 4b: User Story 4 - Settings in tabs that fit every screen (Priority: P3, built before US3)

Added 2026-12-19 (spec Clarifications, Session 2026-12-19; research R9). Built before User Story 3, whose browser checks use the rows
where the tabs put them.

**Goal**: Settings shows its rows in three tabs, General, Video and Audio, and every tab fits every screen of the fit list.

**Independent Test**: On a 1280x720 computer window and a 1024x640 tablet, at every interface size, open Settings, go through each
tab by keyboard, mouse and touch, change a row in each, and leave by Back: every row of each tab, the tabs, Back and Restore defaults
are on the screen.

### Tests for User Story 4 ⚠️

> Write these first and confirm they fail.

- [X] T032 [P] [US4] In `src/presentation/ui/settings.rs`, test each tab shows exactly its rows, with touch and without (General: Batter, Pitcher, Ball flight, Timing meter, Touch zones with touch; Video: Theme, Interface size, Camera, Camera shake, Reduced motion; Audio: Volume); the tab line under the heading with the shown tab as the primary button; the focus order (the tabs, the shown tab's rows, Back, Restore defaults); Settings opening on General, then on the tab it was left on; a tab picked by key, click and tap, with focus kept on its button; Restore defaults from Audio resetting every setting and keeping the tab; and the compact split of each tab (three and two, three and two, one) (contracts/settings-rows.md `The tabs`; FR-015, FR-016)
- [X] T033 [P] [US4] In `src/presentation/ui/layout_support.rs`, add the fit list (spec 009's four screens, 1280x720, 1366x768 and 1920x1080 without touch, 1024x640 and 1194x834 with touch), and in `src/presentation/ui/settings.rs` run spec 010's Settings fit test over the fit list, every tab, theme, size and value. Confirm it fails today on the tablet and computer sizes (FR-012, SC-007)
- [X] T034 [P] [US4] In `tests/e2e/smoke.spec.js`, test Settings on each device: on the desktop by keyboard and then by mouse, on the phone and the tablet by touch, open Settings, show each tab, change a row in each (saved at once), and leave by Back to the title (SC-009). Confirm it fails on the current build

### Implementation for User Story 4

- [X] T035 [US4] In `src/presentation/ui/settings.rs` and `src/presentation/ui/input_map.rs`, build the tabs: the three tabs and their rows, the shown tab kept in the Settings overlay for the visit, a tab action for key, click and tap, the tab line under the heading, rows shown and hidden by tab and touch, the compact split per tab, and Settings opening on the tab left. Take out R5's closer rows, hidden volume bar and 48 px top line at Large under 600 high (research R9). Change existing Settings tests only to pick a row's tab and list the tabbed focus order (plan Constraints). T032, T033 and T034 pass
- [X] T036 [US4] Run the gates as in T013. Take screenshots of each tab at each size of the fit list, at Small, Medium and Large, with touch where the fit list has it, and look at them: nothing cut off, the shown tab clear, the preview where there is room
- [X] T038 [P] [US4] In `src/presentation/ui/screens.rs`, test the title's and pause menu's controls lists, for keys and for touch, on a 1280x720 computer window and an 863x360 phone: each line's action is left of its key, every key starts at the same x, and that x is at most one gap past the widest action, not at the list's right edge (FR-017). Confirm it fails.
- [X] T039 [US4] In `src/presentation/ui/screens.rs`, draw each controls list as a two-column grid, actions then keys, the key column starting one gap after the widest action; keep each line's words and `TouchControlsKeys` (FR-017). Run the gates as in T013 and look at the title and pause menu on the computer, the phone and the tablet.
- [X] T037 [US4] Owner playtest, `Settings tabs` steps of `specs/011-handedness/quickstart.md`, on the PC, with the phone and tablet checked by Claude in Playwright as a second opinion, recorded in `tests/browser-smoke.md` with browser, device, viewport, input and result

**Checkpoint**: Settings fits every screen of the fit list, in every tab.

---

## Phase 5: User Story 3 - The choice is kept (Priority: P3)

**Goal**: The choice is saved, waits for the next round when made mid-round, and a v0.4.0 player sees no change.

**Independent Test**: Choose Left for both, reload, start a round: both are left-handed. Update from a v0.4.0 save: both are right and
every other setting is kept.

### Tests for User Story 3 ⚠️

> Write these first and confirm they fail.

- [X] T023 [P] [US3] In `tests/e2e/smoke.spec.js`, test the rows by key, click and tap in the General tab, kept after a reload; a real v0.4.0 save (version 7) opening right against right with every setting and best score kept; and pausing mid-round, changing the batter, and seeing the round keep its batter to the last pitch and the next round take the new one (contracts/settings-rows.md `Rules the tests enforce`)
- [X] T024 [P] [US3] In `tests/e2e/smoke.spec.js`, add to spec 010's freeze test a round started after switching both hands to Left in Settings: its first pitch at most 50 ms slower than its second, and the first swing a hit (SC-004, FR-011)

### Implementation for User Story 3

- [X] T025 [US3] In `src/presentation/ui/settings.rs`, show "Left, next round" or "Right, next round" while a round is paused and the row differs from the round's match-up (contracts/settings-rows.md `The round's match-up`; FR-009). Test first, and check the longest value still fits on the fit list in the General tab (T033's test). T023 passes
- [X] T026 [US3] Run the gates as in T013, with T023 and T024 passing
- [X] T027 [US3] Owner playtest, `The setting` steps of `specs/011-handedness/quickstart.md`, by the owner on the PC, with the phone part played by Claude in Playwright and recorded as emulated, in `tests/browser-smoke.md` with browser, device, viewport, input and result

**Checkpoint**: the whole spec works and is saved.

---

## Phase 6: Polish & Cross-Cutting Concerns

- [X] T028 [P] Add short "changed by spec 011" notes, pointing to `specs/011-handedness/contracts/`, in `specs/009-plate-view-clarity/contracts/batter-and-boxes.md`, `specs/004-player-models/contracts/figure-timeline.md`, `specs/010-hit-feel/contracts/view-after-hit.md`, `specs/002-unified-game-ui/contracts/ui-screens.md` (Settings focus order, now by tab; controls lists read action then key, FR-017), `specs/006-touch-mobile-controls/contracts/touch-ui.md` (compact two columns, now per tab) and `specs/010-hit-feel/tasks.md` (spec 010's deferred User Story 3 now takes settings version 9)
- [X] T029 The `Every browser, by hand` steps of `specs/011-handedness/quickstart.md` in Chrome, Firefox and Edge with keyboard and mouse, and Safari on the owner's iPhone by touch, recorded in `tests/browser-smoke.md` with browser, viewport, input and result (constitution: input validated on the target browsers). Chrome, Edge and Firefox checked by a script on the owner's PC, as the owner chose, 2026-12-20: every step passed by keyboard and by mouse (`tests/browser-smoke.md`). Safari checked by Claude in Playwright's WebKit on an emulated iPhone 15 by touch, as the owner chose ("I will trust you to test it"), 2026-12-20: every step passed, no real iPhone
- [X] T030 Run the `Release gates` in `specs/011-handedness/quickstart.md`: fmt, clippy, `cargo test`, the wasm check, Playwright, frame rate on a computer and a phone, opening time on the owner's PC against v0.4.0 (SC-005), and `.wasm` growth against the baseline (SC-006). Record them in `tests/browser-smoke.md`. Run by Claude 2026-12-20: all passed (`.wasm` +5,980 bytes; opening 8.157 s against v0.4.0's 8.165 s, and 1.461 against 1.457; Playwright 69 passed with WebKit; the game keeps up with headless Chrome's every frame, left-handers too). The frame rate on a real phone was not measured, as for v0.4.0
- [X] T031 Set the status in `specs/011-handedness/spec.md` to Complete, with any accepted exceptions, and tick every finished task in this file. No release while T029 or T030 is open. Done 2026-12-20: Complete, with the frame rate on a real phone accepted as an exception by the owner ("Accept, start T031")

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: none.
- **Foundational (Phase 2)**: after Phase 1. Every story needs it.
- **US1 (Phase 3)**: after Phase 2.
- **US2 (Phase 4)**: after Phase 2 in code; T018's two passes and T020's row order build on T010 and T012, so after US1 in practice.
- **US4 (Phase 4b)**: after US2, since its tabs hold both rows.
- **US3 (Phase 5)**: after US4, since its tests use both rows where the tabs put them.
- **Polish (Phase 6)**: after the stories you ship.

### Within Each User Story

- Foundational: T002 and T003 → T004 → T005.
- US1: T006, T007 and T008 → T009 → T010 → T011 → T012 → T013 → T014 (owner).
- US2: T015 and T016 → T017 → T018 → T019 → T020 → T021 → T022 (owner).
- US4: T032, T033 and T034 → T035 → T036; T038 → T039; then T037 (owner).
- US3: T023 and T024 → T025 → T026 → T027 (owner).

### Parallel Opportunities

- T002 and T003.
- T006, T007 and T008. T015 and T016. T032, T033 and T034. T023 and T024.
- T019 beside T018.
- T028 beside T029 and T030.

---

## Parallel Example: User Story 1

```text
Task: "Hit mirror tests in src/game/swing.rs" (T006)
Task: "Batter reflection tests in src/presentation/figures.rs" (T007)
Task: "Side view tests in src/presentation/camera.rs" (T008)
```

---

## Implementation Strategy

### MVP First (User Story 1)

1. Phases 1 and 2: the match-up everywhere, nothing changed.
2. Phase 3: the left-handed batter, with its row.
3. **Stop and validate**: the owner plays it. Releasable on its own.

### Incremental Delivery

1. US1 → playtest → release if wanted.
2. US2 → playtest of all four match-ups → release if wanted.
3. US4 → playtest of the tabs. Not released without it: a tablet cannot leave Settings before it.
4. US3 → playtest → release.

### Where the work waits for the owner

T014 (left-handed batter), T022 (four match-ups), T037 (the tabs), T027 (the setting), and the iPhone part of T029 (handed to Claude by the owner, 2026-12-20).

---

## Notes

- Commit only when the owner asks.
- A playtest records what the owner said, not what was expected.
- Throwaway builds use their own folder outside the repository, never the project's `target`.
- Run speckit analyze before building (owner's rule since spec 010). Run 2026-12-18; its fixes are applied: the reach check of an early
  hit and the catcher (T010, T016, T018), field citations, reduced motion in the screenshots, and wording in the spec and plan.
