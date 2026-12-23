---

description: "Task list for spec 013, better player models"
---

# Tasks: Better Player Models

**Input**: Design documents from `/specs/013-better-player-models/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: Included. The `Rules the tests enforce` lists in [contracts/](contracts/) hold them. Where a story has its own test tasks,
write them first and confirm they fail, unless the task says it is a guard that passes already. Elsewhere a task writes its tests
before its code.

**Organization**: Grouped by user story. US1 (the batter) is a better looking game on its own. US2 gives the pitcher and the catcher the
same look. US3 adds the team color and the skin tone.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependency on an incomplete task)
- **[Story]**: User story label (US1–US3) for story-phase tasks
- Every task names its exact file path
- Every task leaves the project compiling and its tests passing, apart from tests written first and still waiting for their
  story. A task that changes a shared type or function updates every caller and test it breaks in the same task, even in files
  it does not name
- **No file in `src/game/` changes, no recorded value changes, and no existing test's numbers are edited** (FR-009, SC-001). A test
  may be edited only for the reasons in plan.md `Constraints`

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Confirm the starting point.

- [X] T001 Run `cargo test`, fmt, clippy and the wasm check on the unchanged code, build the release `.wasm`, and run Playwright with WebKit. Compare with the baseline in `specs/013-better-player-models/quickstart.md`, correct the table if they differ, and add the Playwright count

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: The way every rounded part is made, looked at and measured. The game still draws today's blocks.

- [X] T002 [P] In a new `src/presentation/body.rs`, add rings and the function that lays a smooth skin over them, 20 sides round, with the same vertex attributes and index type as a `Cuboid`, and the functions that place and turn shapes, join them into one mesh, and reflect it (data-model.md `Ring.height`, `Ring.half_width`, `Ring.front`, `Ring.back`, `Shape.rings`, `Shape.place`, `Shape.turn`, `Shape.hollow`; contracts/players-look.md `Shape`, `Sides`; research R1, R5; FR-001, FR-024). Tests first: a shape that breaks a rule of the data model is caught; a mesh, with a hollow end or without, is closed, faces outward and has a `Cuboid`'s layout; a reflected or turned mesh still faces outward
- [X] T003 [P] In `src/presentation/figures.rs`, make the tests measure the points of the parts that are really drawn, in place of `batter_part_corners`' boxes, and keep v0.6.0's batter as it is drawn, test-only: its blocks and its round bat (research R3; contracts/players-look.md `Rules the tests enforce`). Change its callers in `src/presentation/plate_view.rs` and `src/presentation/ui/hud.rs` to the drawn parts. While the blocks are still drawn, a test shows that both give the same outlines, bat included, and every gap, pitch and scoreboard test passes with its numbers unedited. The bat's measured boxes stay for the bat's own test
- [X] T004 In `src/presentation/figures.rs`, add the sheet of poses: an `#[ignore]` test, run by hand, that draws the parts of all three figures in every key pose, from two sides, into one `.bmp` picture outside the repository, with no new crate (research R9). Its command is in the comment above it. Look at the sheet of today's blocks to confirm that it draws what the game draws

**Checkpoint**: the game is unchanged, and a new shape can be seen and measured in a minute.

---

## Phase 3: User Story 1 - The batter looks like a ballplayer (Priority: P1) 🎯 MVP

**Goal**: A smooth, rounded batter in a helmet, jersey, belt, pants, socks, cleats and batting gloves, moving exactly as today, for both
hands. The pitcher and the catcher stay blocky.

**Independent Test**: Play a round and look at the batter waiting, loading, swinging early, on time and late, missing, and watching a hit,
in both camera views and with each hand. They look like a ballplayer each time, and the game plays as before.

### Tests for User Story 1 ⚠️

> Write these first and confirm they fail.

- [X] T005 [P] [US1] In `src/presentation/figures.rs`, test the batter's parts: every joint keeps its rule, measured over the load and the earliest to the latest swing where the rule says every pose; each part is its own mirror image or has a twin that is; the ear flap is on the side of the pitcher for either hand; a left-hander is the reflection of a right-hander, gear included; the fists are round the handle at `BAT_BOTTOM_HAND` and `BAT_TOP_HAND`; no bat of spec 012 touches the head or helmet in the stance, the load and the follow-through, or the body in the stance and the load; and the drawn shoes are in the batter's box wherever `assert_feet_in_the_box` holds today, for both hands (contracts/players-look.md `Shape`, `Rules the tests enforce`; FR-003, FR-005, FR-012, FR-014, FR-015, SC-002). Change `every_figure_part_is_its_own_mirror` only to accept round parts and twins
- [X] T006 [P] [US1] In `src/presentation/plate_view.rs`, test at every camera height that the drawn batter leaves at least as much clear space as v0.6.0's, beside the zone and to every pitch type over the whole zone and to Hard's pitches off the plate (research R3; FR-012, SC-003). This is a guard: with the blocks still drawn it passes, and it must keep passing

### Implementation for User Story 1

- [X] T007 [US1] In `src/presentation/body.rs`, add the batter's parts (data-model.md `Part.joint`, `Part.shapes`, `Part.finish`, `Part.side`, and `Figures`; contracts/players-look.md `Shape`; research R1; FR-002, FR-004, FR-005), starting from the shapes in `specs/013-better-player-models/trial-shapes.md`. The parts keep today's height and joints, and the head has ears, a nose and a jaw and nothing else
- [X] T008 [US1] In `src/presentation/figures.rs`, hang the batter's parts on today's joints in today's blue and skin, with the materials of research R4, all made when the figures are made, and show the twin that fits the batter's hand when the round's hands are set (contracts/players-look.md `Sides`, `Colors`; research R2, R5; FR-015, FR-024). Record in `assets/README.md` that the players are made for the project, in code (FR-008). T005 and T006 pass, and so does every pose, contact and "shows nothing of the location" test, unedited (FR-010, FR-011, FR-013, SC-004)
- [X] T009 [US1] Tune the shapes in `src/presentation/body.rs` on the sheet of poses: shoulders that belong to the body with the arms down and raised, elbows and knees without a corner, sleeves and belt that the body does not poke through, and hands closed round the handle, in the earliest and the latest swing, the deepest load and the turn to watch a hit (spec Edge Cases; FR-001, FR-003)
- [X] T010 [US1] Run the gates: fmt, clippy, `cargo test`, the wasm check and Playwright, and confirm `git diff --stat main -- src/game` is empty. Record the results, the `.wasm`'s growth and the frame rate, taken alone and in the baseline's way, in `tests/browser-smoke.md` (SC-009). Take screenshots of the batter in the stance, load, contact and follow-through, a miss and a pitch let go, in the plate view at each height and in the side view, for both hands, with a wood, an aluminum and a black bat, in every theme, with reduced motion off and on, and look at them (FR-014, FR-016)
- [X] T011 [US1] Show the owner the new batter next to v0.6.0's in the stance, the swing and the finish, then the owner's playtest, `The batter` steps of `specs/013-better-player-models/quickstart.md`, on the PC, with the phone and tablet checked by Claude in Playwright and recorded as emulated, in `tests/browser-smoke.md` with browser, device, viewport, input and result. If something is not right, change its rings in `src/presentation/body.rs` and show it again. **US2 does not start until the owner says that it is better** (SC-005)

**Checkpoint**: a batter who looks like a ballplayer, facing today's pitcher. Releasable, once T030 and T031 are run for it.

---

## Phase 4: User Story 2 - The pitcher and the catcher match (Priority: P2)

**Goal**: The same look for the pitcher, with a cap and a glove, and for the catcher, with a mask, chest protector, shin guards and a round
mitt. No block is left.

**Independent Test**: Watch ten pitches in the plate view and in the side view, letting some go. The windup reads as clearly as today's, the
ball leaves the hand at the release, and the catcher catches it in the mitt.

### Tests for User Story 2 ⚠️

> Write these first and confirm they fail.

- [X] T012 [US2] In `src/presentation/figures.rs`, make T005's joint and mirror tests cover all three figures, over the whole windup and every catch, and test that the pitcher's glove is on the glove hand for either hand and reflected with it; that the mitt's pocket is a hollow at `CATCHER_MITT_POCKET` and the glove's at `GLOVE_POCKET`; that the mitt is clear of the chest protector and the mask while waiting and in every catch, the lowest and the widest pitch included; and that no drawn part is a box (contracts/players-look.md `Rules the tests enforce`; FR-003, FR-006, FR-007, FR-011, FR-015, SC-002). Change `the_catchers_mitt_is_held_clear_of_its_body_facing_the_pitcher` only to measure the drawn parts, its clearance unedited

### Implementation for User Story 2

- [X] T013 [US2] In `src/presentation/body.rs`, add the pitcher's parts: the shared body, a cap with a brim, a bare throwing hand, and a glove with a thumb, webbing and a hollow pocket (data-model.md `Part`, `Figures`, `Shape.hollow`; FR-001, FR-002, FR-004, FR-006)
- [X] T014 [US2] In `src/presentation/body.rs`, add the catcher's parts: the shared body, a mask over a helmet, a chest protector, shin guards, a bare hand, and a round mitt with a hollow pocket (data-model.md `Part`, `Figures`, `Shape.hollow`; research R4 for the dark gear; FR-001, FR-002, FR-004, FR-007). The trial did not try this gear, so look at it on the sheet of poses first in the crouch
- [X] T015 [US2] In `src/presentation/figures.rs`, hang both on today's joints, in today's red and skin, and take out the block meshes. A size that only the blocks used moves into the test code, where T003's v0.6.0 batter needs it. The sizes that the poses use stay, `FOOT_SIZE` and `HAND_SIZE` included (contracts/players-look.md `What does not change`; FR-002, FR-010). T012 passes, and every windup, release and catch test passes unedited (FR-011, SC-004)
- [X] T016 [US2] Tune both in `src/presentation/body.rs` on the sheet of poses: the highest leg lift, the hands breaking, the release and the follow-through, and the catcher crouched, reaching for the lowest and the widest pitch, and risen, with no gap and no gear through the body (spec Edge Cases; FR-001, FR-003)
- [X] T017 [US2] Run the gates as in T010, recorded in `tests/browser-smoke.md`. Take screenshots of six moments of the windup in the plate view on the smallest phone and at 1280x720, next to v0.6.0's, and of all three players in the side view, for both pitcher's hands and in every theme, and look at them: the windup as easy to read as before, and each player told apart at a glance
- [X] T018 [US2] Owner playtest, `The pitcher and the catcher` steps of `specs/013-better-player-models/quickstart.md`, a round in each camera view and some pitches from a left-handed pitcher, on the PC, with the phone and tablet checked by Claude in Playwright and recorded as emulated, in `tests/browser-smoke.md` with browser, device, viewport, input and result (SC-006). If the release is harder to time, make the arm, the glove or the socks easier to see in `src/presentation/body.rs` and play again

**Checkpoint**: three rounded players. Releasable, once T030 and T031 are run for it.

---

## Phase 5: User Story 3 - Pick the batter's team color and skin (Priority: P3)

**Goal**: Six team colors and five skin tones on the Customization tab, seen at once in a picture of the batter and on the batter, and kept.

**Independent Test**: Go through every team color and skin tone in Settings, then look at the batter in a round. Each looks as its name
says, and the pick is kept after a reload.

### Tests for User Story 3 ⚠️

> Write these first and confirm they fail.

- [X] T019 [P] [US3] In `src/presentation/figures.rs`, test for each team color and skin tone, on the title, in a round and while paused, for either hand, that on the next frame the helmet, jersey and socks have the team's material, all the batter's skin the tone's, and every other part its own; that the pitcher's cap, the catcher's helmet, and both jerseys and socks are red, or blue against red, on that same frame, while the dark gear and today's skin stay; and that a change adds no mesh and no material (contracts/players-look.md `Colors`, `Rules the tests enforce`; FR-019, FR-020, FR-021, FR-024)
- [X] T020 [P] [US3] In `src/presentation/ui/settings.rs` and `src/presentation/ui/layout_support.rs`, test the Team color and Skin tone rows: by key, click and tap, both ways and wrapping, saved at once; the focus order for both materials; no "next round" while paused; Restore defaults from every tab; and the batter's picture: beside the bat's, on this tab only, no button and no focus stop, changed on the same frame as the row, there before the loading screen goes, drawn again only when a pick or the hand changes, and the same in every theme. Extend the fit test to both rows and both pictures, with every value (contracts/team-and-skin.md `The tab`, `The pictures`, `Rules the tests enforce`; FR-017, FR-018, FR-021, FR-023, SC-011). Change the existing picture tests only for the second picture beside the first
- [X] T021 [P] [US3] In `tests/e2e/smoke.spec.js`, test going from the title to another team color and skin tone and Back, by keyboard, mouse and touch, in under 20 seconds, both kept after a reload (SC-008); a real v0.6.0 save (version 9) opening with both defaults and every other field and best score kept (FR-022); that the first change of each pick is at most 50 ms slower than the second; and that after changing both, so are the first pitch and swing (FR-024, SC-010)

### Implementation for User Story 3

- [X] T022 [US3] In `src/platform/persistence.rs`, add the team color and the skin tone as settings version 10, both in this task so the version goes up only once (data-model.md `Player settings.team_color`, `Player settings.skin_tone`; contracts/team-and-skin.md `Storage`; FR-022). Tests first: each row of the storage table, an unknown value in each field, versions 0 and 11 unreadable, Restore defaults, and best scores untouched. In `tests/e2e/smoke.spec.js`, change the saves expected after a load to version 10 with both defaults
- [X] T023 [US3] In `src/presentation/body.rs`, add the material for each value of data-model.md `Picks.team_color` and `Picks.skin_tone` (research R4), starting from the colors in `specs/013-better-player-models/trial-shapes.md`. In `src/presentation/figures.rs`, make them all when the figures are made, and point the drawn parts of all three figures at the ones for the settings (data-model.md `Picks`, `Derived`; contracts/players-look.md `Colors`; FR-019, FR-020, FR-024). T019 passes
- [X] T024 [US3] In `src/presentation/body.rs`, draw the batter's picture from the same parts and colors (contracts/team-and-skin.md `The pictures`; research R7; FR-021). Tests first: a point on the helmet and one on the jersey have the team color, one on the face the skin tone; it differs for each value and is reflected for the other hand; and the lighter edge goes all round
- [X] T025 [US3] In `src/presentation/ui/settings.rs`, add the Team color and Skin tone rows (data-model.md `Settings rows.Team color`, `Settings rows.Skin tone`), the compact split, and the batter's picture beside the bat's (contracts/team-and-skin.md `The tab`, `The pictures`; research R6; FR-017, FR-018, FR-023). In `tests/e2e/settings-layout.js`, check that neither picture is taken for a button. T020 and T021 pass
- [X] T026 [US3] In `src/app.rs`, test that one scripted round, same seed and inputs, gives the same pitches, hits, flights and score with every team color and skin tone, and with both changed while paused in the middle (FR-009, FR-021, SC-001)
- [X] T027 [US3] Tune the colors in `src/presentation/body.rs` on one screenshot of all six teams and one of all five skins, in a round and in the picture: green clear of the grass, black clear of the backdrop and of a black bat, and the darkest skin's face still seen under the helmet, in every theme (spec Edge Cases; research R4, R7). Run the gates as in T010
- [X] T028 [US3] Owner playtest, `Team color and skin` steps of `specs/013-better-player-models/quickstart.md`, on the PC, with the phone part played by Claude in Playwright and recorded as emulated, in `tests/browser-smoke.md` with browser, device, viewport, input and result (SC-007)

**Checkpoint**: the whole spec works and is saved.

---

## Phase 6: Polish & Cross-Cutting Concerns

- [X] T029 [P] Add short "changed by spec 013" notes, pointing to `specs/013-better-player-models/contracts/`, in `specs/004-player-models/contracts/figures.md` and `specs/004-player-models/spec.md` (rounded, not blocky), `specs/009-plate-view-clarity/contracts/batter-and-boxes.md` (the drawn parts are measured), `specs/011-handedness/contracts/mirror-figures.md` (gear with a side has a twin), `specs/011-handedness/contracts/settings-rows.md`, `specs/002-unified-game-ui/contracts/ui-screens.md` and `specs/012-wood-aluminum-bats/contracts/customization-tab.md` (two more rows, the second picture, settings version 10), and `specs/010-hit-feel/contracts/view-after-hit.md` and `specs/010-hit-feel/tasks.md` (the deferred User Story 3 now takes settings version 11)
- [X] T030 The `Every browser` steps of `specs/013-better-player-models/quickstart.md`, in Chrome, Edge and Firefox by keyboard and mouse, and Safari by touch, recorded in `tests/browser-smoke.md` with browser, device, viewport, input and result (constitution: input validated on the target browsers). As for spec 012: the PC browsers by a script on the owner's PC, and Safari in Playwright's WebKit as an emulated iPhone, recorded as such
- [X] T031 Run the `Release gates` in `specs/013-better-player-models/quickstart.md`, the frame rate with all three new players included, and record them in `tests/browser-smoke.md` (SC-009)
- [X] T032 Set the status in `specs/013-better-player-models/spec.md` to Complete, with any accepted exceptions, and tick every finished task in this file. No release while T030 or T031 is open

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (T001)**: first.
- **Foundational (T002–T004)**: after T001. Blocks every story. T004 needs T003's drawn parts.
- **US1 (T005–T011)**: after Phase 2.
- **US2 (T012–T018)**: after the owner's yes in T011 (SC-005). It shares US1's body.
- **US3 (T019–T028)**: after US2, so that the other team's color goes on the new pitcher and catcher.
- **Polish (T029–T032)**: after the stories being released. T032 last.

### Within Each Story

- US1: T005 and T006, then T007, T008, T009, T010, T011.
- US2: T012, then T013, T014, T015, T016, T017, T018.
- US3: T019, T020 and T021, then T022, T023, T024, T025, T026, T027, T028.

### Parallel Opportunities

- T002 and T003 are in different files.
- T005 and T006 are in different files, and so are T019, T020 and T021.
- T029 can be done at any time after T025.
- In the gates, Clippy, the tests and the browser build can run at the same time. The frame rate and the first-pitch check run alone.

---

## Parallel Example: User Story 3

```text
T019: the colors on the figures, in src/presentation/figures.rs
T020: the rows and the picture, in src/presentation/ui/settings.rs
T021: the picks by each input, in tests/e2e/smoke.spec.js
```

---

## Implementation Strategy

### MVP First

1. T001 to T004: the tools, with the game unchanged.
2. T005 to T011: the batter. **Stop and show the owner**, next to today's.

### Incremental Delivery

1. The batter, then the pitcher and the catcher, then the picks. Each ends with the owner's playtest.
2. One release at the end is planned, as for spec 012. A release after US1 or US2 is possible, once T030 and T031 are run for it.

## Notes

- The numbers in `specs/013-better-player-models/trial-shapes.md` are a starting point. They still have to pass the tests and be tuned.
- Commit only when the owner asks.
