---

description: "Task list for spec 014, field scale"
---

# Tasks: Field Scale

**Input**: Design documents from `/specs/014-field-scale/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: Included. The `Rules the tests enforce` lists in [contracts/](contracts/) hold them. Where a story has its own test tasks,
write them first and confirm they fail, unless the task says it is a guard that passes already. Elsewhere a task writes its tests
before its code.

**Organization**: Grouped by user story. US1 (the bigger field) stands on its own. US2 (the real fence and scaled hitting) and US4 (the mound
and timing) can each be left out. US3 tunes how hits look on whatever US2 leaves.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependency on an incomplete task)
- **[Story]**: User story label (US1–US4) for story-phase tasks
- Every task names its exact file path
- Every task leaves the project compiling and its tests passing, apart from tests written first and still waiting for their story. A
  task that changes a shared type or function updates every caller and test it breaks in the same task, even in files it does not name
- **In US1 and US3 nothing in `src/game/` changes but the scale's name and where it is written, and no recorded pitch, hit or round is
  edited** (FR-007, SC-002). The tests that may change for the bigger field are the nine named in research R2, R4 and R5, only as said there
- **US2's and US4's changes are kept apart from every other story's**, so that either can be taken back whole (FR-014, FR-022, research R8)

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Confirm the starting point.

- [X] T001 Run `cargo test`, fmt, clippy and the wasm check on the unchanged code, build the release `.wasm`, and run Playwright with WebKit. Compare with the baseline in `specs/014-field-scale/quickstart.md`, and correct the table if they differ. Keep this build outside the repository, to compare with later

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Scales with names of their own, and v0.7.0's measures written down. Nothing on the screen changes.

- [X] T002 Split `SCENE_UNITS_PER_FOOT` in `src/game/pitch.rs` into the pitch scale there, as a number that no longer comes from the fence's distance, and the field scale in `src/presentation/stadium.rs`, both still today's value (data-model.md `Scales.Field scale`, `Scales.Pitch scale`, `Scales.Growth`; research R1; FR-001). Point `src/app.rs`, `src/presentation/animation.rs`, `src/presentation/plate_view.rs` and `src/presentation/stadium.rs` at the right one, with `app.rs` reading the field scale only for what it shows: the mound, the rubber, the pitcher and the pitch at the pitch scale, everything else at the field scale. In `stadium.rs`, write every field number that is in units as feet times the field scale. Every test passes with its numbers unedited
- [X] T003 [P] In the tests of `src/game/hitting.rs`, record v0.7.0's home runs per ten, foul share and mix of hit types over 20,000 swings for each load on each difficulty, with real strikes, both hands, and timing with a spread of 4 steps (research R3; contracts/field-and-fence.md `Rules the tests enforce`; SC-008). Under a minute to run; if not, `#[ignore]` with its command above it, and a smaller one that always runs
- [X] T004 [P] In the tests of `src/presentation/plate_view.rs`, record where the batter, the pitcher, the plate and the zone are on a 1280x720 screen while waiting, and how big the ball is drawn at each distance in feet, in both views (SC-004, SC-005)

**Checkpoint**: the game is unchanged, and what must not change is written down.

---

## Phase 3: User Story 1 - The field fits the players (Priority: P1) 🎯 MVP

**Goal**: The field at full scale, 2.07 times today's, with the players, the plate, the pitch and the rules as they are.

**Independent Test**: Play a round in both camera views. The bases and the fence look the right distance away for the players, the pitch
plays as today, and every hit lands where its distance says.

### Tests for User Story 1 ⚠️

> Write these first and confirm they fail.

- [X] T005 [P] [US1] In `src/presentation/stadium.rs`, test the field at the picked scale: base paths of 90 ft, square; bases 0.48 units wide; the dirt round home 13 ft; the fence at 325 ft and 8 ft high; the ground past 600 ft in fair territory; and the plate, the boxes, the mound and the rubber where they are today (contracts/field-and-fence.md `The field`; FR-002, FR-004, FR-005). Change `diamond_uses_regulation_distances_and_the_mound_sits_inside_it` only to the new names (research R2)
- [X] T006 [P] [US1] In `src/presentation/animation.rs`, test over a sweep of directions, distances and heights that a home run is drawn over the fence, every other fair ball inside it, and every ball on the side of the line its result says (FR-008, SC-003); and that the ball, its shadow and its mark are never drawn smaller than T004's sizes at the same feet, at most 1% bigger, and today's size at the bat, in both views; and that a ball rolling over the mound, its shadow and its mark are never inside it (data-model.md `Hit view.Far size, plate view`, `Hit view.Far size, side view`; contracts/hit-view.md; FR-017, SC-005). Change `fence_distance_flight_reaches_the_stadium_fence` only to the new scale
- [X] T007 [P] [US1] In `src/presentation/camera.rs`, test the side view: its width and the batter's place while waiting; the zoom during a hit by the ball's distance only, its ends, its biggest step, and the same after a pause or in another order; the whole of every hit in view; and its mirror for a left-handed batter (contracts/hit-view.md `From the side`; FR-018). Change `infield_view_keeps_players_and_bases_visible_with_a_readable_pitch` and `the_side_view_keeps_its_spec_004_pose_tracking_and_shake` only as research R2 and R5 say

### Implementation for User Story 1

- [X] T008 [US1] In `src/presentation/stadium.rs`, set the field scale to the players' (data-model.md `Scales.Field scale`, `Scales.Players' scale`), and draw the bases, the dirt round home and the ground to T005's sizes (research R2; FR-002 to FR-006). T004's places while waiting still pass (SC-004). In `src/presentation/figures.rs`, change `after_a_hit_the_pitcher_turns_at_most_150_degrees_and_the_others_react` only in how it picks near and far landings (research R4)
- [X] T009 [US1] In `src/presentation/animation.rs`, draw the ball, its shadow and the landing mark by the far-size rule, and lift them by the mound's height where they are over it (data-model.md `Hit view.Far size, plate view`, `Hit view.Far size, side view`; research R4; FR-008, FR-017). T006 passes
- [X] T010 [US1] In `src/presentation/camera.rs`, widen the waiting side view and zoom it out during a hit (data-model.md `Hit view.Side zoom`; research R5; FR-018). T007 passes
- [X] T011 [US1] In `src/presentation/plate_view.rs` and `src/app.rs`, scale the follow's zoom distances with the field, start the glide gently (planned 2.0, built 1.7; data-model.md `Hit view.Glide start`), and tune the follow's first steps until `the_follow_keeps_the_ball_framed_and_the_marker_in_view` and `every_follow_and_return_is_smooth` pass with their limits unedited (contracts/hit-view.md `Pace`, `From the plate`; research R4; FR-015, FR-016). Move the reduced-motion shot until `reduced_motion_cuts_to_one_still_shot_of_the_whole_hit` passes (research R5; FR-018). Record the follow's value in `the_high_camera_is_exactly_the_recorded_one` again, and leave the pitch's
- [X] T012 [US1] Run the gates: fmt, clippy, `cargo test`, the wasm check and Playwright, and confirm `git diff main -- src/game` shows only T002 and T003, and that every recorded pitch, hit, flight and round passes unedited (FR-007, SC-002). Record the results, the `.wasm`'s growth, and the frame rate next to T001's build, in `tests/browser-smoke.md`. Take pictures in both views, waiting and during a grounder, a fly ball, a foul, and home runs that just clear the fence and go far past it, at PC and phone sizes, in every theme, with reduced motion off and on, and look at them for lines that flicker or vanish, an edge of the world, and a ball that is hard to see (spec Edge Cases; FR-006)
- [X] T013 [US1] Owner playtest, `The bigger field` steps of `specs/014-field-scale/quickstart.md`, on the PC, with the phone and tablet checked by Claude in Playwright and recorded as emulated, in `tests/browser-smoke.md` with browser, device, viewport, input and result (SC-001). Say first that the mound does not move until US4. Done 2026-12-23: accepted. The owner also asked for the foul lines to stop at the batter's boxes (they ran through them in v0.7.0 too), fixed in `src/presentation/stadium.rs` with a test

**Checkpoint**: a field that fits the players, with v0.7.0's rules.

---

## Phase 4: User Story 2 - A real fence, with hitting to match (Priority: P2, may be left out)

**Goal**: A fence 330 ft down the lines and 400 ft in center, and home runs about as often as today.

**Independent Test**: Play rounds with quick swings, taps and good loads, with the real fence and without it. Home runs come about as often,
and the ball flies believably.

### Tests for User Story 2 ⚠️

> Write these first and confirm they fail.

- [X] T014 [P] [US2] In `src/game/ball_flight.rs`, test the fence's distance at 0°, 22.5° and 45°, on both sides and past the lines, with no corner or step in fair territory; and hits that just clear it and just do not, down the line, in the gap and in center, judged once where they first reach it, a ball that then hooks foul included, with points still 1 for each 4 ft and 100 for a home run (data-model.md `Fence shape`; contracts/field-and-fence.md `The real fence`; FR-010, FR-013)
- [X] T015 [P] [US2] In `src/game/hitting.rs`, test the boost: nothing at 100 ft/s or less, never a slower ball from a faster swing, the same launch angle, direction, spin and draws, still no home run off a pitch outside the zone, and the same for both hands; and T003's shares on each difficulty, home runs within 1 per ten for every load, fouls within 0.2% of swings, the same mix of hit types (contracts/field-and-fence.md `The scaled hitting`; FR-011, FR-012, SC-008). Spec 003's and 007's rules on the order of the loads and the crush stay, unedited
- [X] T016 [P] [US2] In `src/platform/persistence.rs`, test the new best-score names: read and written for each difficulty, no best shown without one, and the old three unchanged after a finished round (data-model.md `Best score`; contracts/field-and-fence.md `Best scores`; FR-009). In `tests/e2e/smoke.spec.js`, test the same from a real v0.7.0 save, with every setting kept

### Implementation for User Story 2

- [X] T017 [US2] In `src/game/ball_flight.rs`, add the fence's distance by direction and judge every ball by it (data-model.md `Fence shape.Real`; research R3; FR-010, FR-013). T014 passes
- [X] T018 [US2] In `src/game/hitting.rs`, scale the finished exit speed (data-model.md `Hitting scale.Boost`, `Hitting scale.Reach`, `Hitting scale.Perfect-load taper`; research R3; FR-011, FR-012). Tune its numbers only if the real code misses T015, and correct research R3's tables to what it gives. Record again, in this task, the hits and rounds that it changes, in `src/game/`, `src/app.rs` and `tests/round_flow.rs`, and check that no recorded pitch, and no hit of 100 ft/s or less that stays short of the fence, is among them. T015 passes. Recorded again 2026-12-23: the four load hashes in `src/game/hitting.rs`, the golden and the loaded round in `tests/round_flow.rs`, the fence times in `src/app.rs` and the follow in `src/presentation/plate_view.rs`. No pitch, and no launch of 100 ft/s or less, is among them (`only_the_speed_of_hard_hits_differs_from_v0_7_0`)
- [X] T019 [US2] In `src/presentation/stadium.rs`, draw the fence, the warning track, the grass bands and the poles from the same function (FR-002, FR-006, FR-010), and change T005's fence test to the real shape. T006's sweep passes with the real fence (SC-003)
- [X] T020 [US2] In `src/platform/persistence.rs`, save best scores under the new names (data-model.md `Best score.Starter`, `Best score.Medium`, `Best score.Hard`; research R6; FR-009). T016 passes
- [X] T021 [US2] Run the gates as in T012, recorded in `tests/browser-smoke.md`. Run the camera tests of T007 and T011 over the longer hits, and tune until they pass (FR-016, FR-018)
- [X] T022 [US2] Owner playtest, `The real fence` steps of `specs/014-field-scale/quickstart.md`, next to US1's build, recorded in `tests/browser-smoke.md` with browser, device, viewport, input and result. **The owner keeps it or turns it down before US3 starts** (FR-014, SC-009). If it is turned down, take back T014 to T021 and confirm that every value recorded in v0.7.0 passes unedited

**Checkpoint**: the fence and the hitting are settled.

---

## Phase 5: User Story 3 - Hits still feel good on it (Priority: P3)

**Goal**: Hits that jump off the bat and glide, neither pinball nor floaty, and that can be followed to where they stop.

**Independent Test**: Hit grounders, line drives, fly balls and home runs with each Ball flight setting and in both views. Each can be
followed from the bat to where it stops, and the owner says it feels at least as good as v0.7.0.

### Tests for User Story 3 ⚠️

> These are guards: US1 made them pass, and they must keep passing while the pace is tuned.

- [X] T023 [US3] In `src/app.rs`, test on the longest and the shortest hit of each type that a hit starts faster than Natural glides, that Natural, Quick and Turbo take less time in that order, and that none lasts longer than today's limit (contracts/hit-view.md `Pace`; FR-015)

### Implementation for User Story 3

- [X] T024 [US3] Tune the glide's start in `src/app.rs`, and with it the follow in `src/presentation/plate_view.rs` and the side view's zoom in `src/presentation/camera.rs`, over the hits that US2's answer gives (research R4, R5; FR-015 to FR-018). Look at recordings of the same hits next to T001's build, in both views and with reduced motion: how fast the ball crosses the screen, and how big it and its mark are at the fence. Every test of T006, T007, T011 and T023 passes
- [X] T025 [US3] Run the gates as in T012, recorded in `tests/browser-smoke.md`, with the first pitch and the first hit each at most 50 ms slower than the second (FR-025)
- [X] T026 [US3] Owner playtest, `The hits` steps of `specs/014-field-scale/quickstart.md`, a round in each view and some hits with Quick and Turbo, recorded in `tests/browser-smoke.md` with browser, device, viewport, input and result (SC-006). If hits are too fast or floaty, change the start in T024 and play again. **US4 does not start until the owner accepts it**

**Checkpoint**: everything but the mound is accepted. Releasable with the mound left out, once T036 and T037 are run for it.

---

## Phase 6: User Story 4 - The mound at its real distance, with new timing (Priority: P4, may be left out)

**Goal**: The mound and the pitcher at 60.5 ft on the bigger field, with pitch times the owner picks for each difficulty.

**Independent Test**: Play a round on each difficulty with the mound moved and with it where it is today. The owner says which one to keep.

### Tests for User Story 4 ⚠️

> Write these first and confirm they fail, except where a test is a guard.

- [X] T027 [P] [US4] In `src/game/pitch.rs`, test that every pitch type to every spot, on each difficulty and from each hand, crosses within 0.01 units of v0.7.0's place, from a rubber at 60.5 ft by the field scale; that the meter, the load, the ideal moment and the let-go moment come from the one pitch time; and that the same steps early or late give the same hit as before this story (contracts/mound-and-timing.md; FR-020, FR-021). The speeds shown are a guard
- [X] T028 [P] [US4] In `src/presentation/stadium.rs` and `src/presentation/figures.rs`, test that the mound, the rubber, the pitcher and the release move back together, that the mound's size follows the field scale and the pitcher's does not change, and that the windup's poses are today's (FR-019). In `src/presentation/plate_view.rs`, test that the pitcher and the ball at release are in the picture and not covered by the batter, on spec 009's screens and for both hands

### Implementation for User Story 4

- [X] T029 [US4] Move the mound, the rubber, the pitcher and the release in `src/game/pitch.rs` and `src/presentation/stadium.rs`, and take out the pitch scale (data-model.md `Scales.Pitch scale`, `Pitching.Rubber to plate`; research R7; FR-019). T028 passes
- [X] T030 [US4] In `src/game/pitching.rs`, set each difficulty's pitch time to the middle row of research R7 (data-model.md `Pitching.Fastball`; FR-020), look at the load's hold times against it, and record again only the values that the new path and time change. T027 passes
- [X] T031 [US4] Look at the windup, the release and the pitch at PC and phone sizes, in both views and for both pitcher's hands, next to US3's build. If the ball at the release is hard to see, draw it by the far-size rule in `src/presentation/animation.rs`, never bigger than today at the plate (research R7; FR-005, FR-019)
- [X] T032 [US4] Run the gates as in T012, recorded in `tests/browser-smoke.md`, and build the game with each of the three pitch times, outside the repository, to be played side by side (FR-020)
- [X] T033 [US4] Owner playtest, `The mound` steps of `specs/014-field-scale/quickstart.md`, recorded in `tests/browser-smoke.md` with browser, device, viewport, input and result. Set the picked times in `src/game/pitching.rs`. **The owner keeps it or turns it down** (FR-022, SC-007). If it is turned down, take back T027 to T032 and confirm that v0.7.0's recorded pitches pass unedited. Best scores are not reset by it (FR-023)

**Checkpoint**: the whole spec is settled.

---

## Phase 7: Polish & Cross-Cutting Concerns

- [X] T034 [P] Add short "changed by spec 014" notes, pointing to `specs/014-field-scale/contracts/`, to the documents in `specs/` that give the field's scale, the side view, the follow, the glide's start and, if kept, the fence, the exit speed, the best-score names and the pitch times: find them by those numbers and names in specs 001, 003, 004, 005, 007, 008, 009 and 010
- [X] T035 Look for anything left over from the trials, a story that was turned down, or a scale that is no longer used, in `src/`, and take it out (FR-003, FR-014, FR-022)
- [X] T036 The `Every browser` steps of `specs/014-field-scale/quickstart.md`, in Chrome, Edge and Firefox by keyboard and mouse, and Safari by touch, recorded in `tests/browser-smoke.md` with browser, device, viewport, input and result. As for spec 013: the PC browsers by a script on the owner's PC, and Safari in Playwright's WebKit as an emulated iPhone, recorded as such
- [X] T037 Run the `Release gates` in `specs/014-field-scale/quickstart.md` and record them in `tests/browser-smoke.md` (FR-024, FR-025, SC-010)
- [X] T038 Set the status in `specs/014-field-scale/spec.md` to Complete, with any accepted exceptions and what the owner kept or turned down, and tick every finished task in this file. No release while T036 or T037 is open
- [X] T039 Make the ball smaller in both views, to the size the owner picks from playable builds (research R10): the drawing rules in `src/presentation/animation.rs` and `plate_view.rs`, the glove and mitt pockets in `figures.rs`, their tests, and the notes in specs 004, 005 and 009. Then the release gates again, recorded in `tests/browser-smoke.md`

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (T001)**: first.
- **Foundational (T002–T004)**: after T001. Blocks every story.
- **US1 (T005–T013)**: after Phase 2.
- **US2 (T014–T022)**: after the owner accepts US1.
- **US3 (T023–T026)**: after the owner's answer on US2, since the fence decides how far hits go.
- **US4 (T027–T033)**: after the owner accepts US3.
- **Polish (T034–T038)**: after the owner's answer on US4. T038 last.

### Parallel Opportunities

- T003 and T004 are in different files.
- T005, T006 and T007 are in different files, and so are T014, T015 and T016, and T027 and T028.
- In the gates, Clippy, the tests and the browser build can run at the same time. The frame rate and the first-hit check run alone.

---

## Parallel Example: User Story 2

```text
T014: the fence by direction, in src/game/ball_flight.rs
T015: the scaled hitting, in src/game/hitting.rs
T016: the best-score names, in src/platform/persistence.rs and tests/e2e/smoke.spec.js
```

---

## Implementation Strategy

### MVP First

1. T001 to T004: the names and the measures, with the game unchanged.
2. T005 to T013: the full-size field. **Stop and let the owner play it.**

### Incremental Delivery

1. The field, the fence, the hits, the mound. Each ends with the owner's playtest, and two of them with a yes or a no.
2. One release at the end (FR-024).

## Notes

- Commit only when the owner asks. US2 and US4 each go in commits that hold nothing else.
