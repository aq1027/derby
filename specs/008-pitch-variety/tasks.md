---

description: "Task list for spec 008, pitch variety and difficulty"
---

# Tasks: Pitch Variety and Difficulty

**Input**: Design documents from `/specs/008-pitch-variety/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: Included. The constitution requires focused tests for rule changes, and the
`Rules the tests enforce` tables in [contracts/pitch-model.md](contracts/pitch-model.md) and
[contracts/round-and-modes.md](contracts/round-and-modes.md) bind the success criteria. Write each
story's tests first and confirm they fail.

**Organization**: Grouped by user story. Each story ends with a playtest and can be released on its own.
They build on each other in order: US1, then US2, then US3. `Difficulty` gains a mode only in the story
that builds it, so after US2 the title picker offers Starter and Medium, and US3 adds Hard.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependency on an incomplete task)
- **[Story]**: User story label (US1–US3) for story-phase tasks
- Every task names its exact file path
- Every task leaves the project compiling and its tests passing, apart from tests written first and still waiting
  for their story. A task that changes a shared type or function updates every caller and test it breaks in the
  same task, even in files it does not name

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Pin today's results before any rule changes, so FR-010 and SC-005 can be proven afterwards.

- [X] T001 Extend `unloaded_and_full_load_results_are_pinned` in `src/game/hitting.rs` with a tap (held 20 steps) and an overswing (held 100 steps), using the same `pinned_results_hash` (31 offsets × 50 seeds). Run it on the unchanged code and record the two new hashes (contracts/pitch-model.md `Today's hits`; FR-010)
- [X] T002 In `tests/round_flow.rs`, replace the `format!("{:?}", swing_log)` hashes of both golden rounds with hashes of named fields: timing, outcome, distance, points, contact offset, hit type, zone, landing (by `to_bits`), load timing and sweet spot. Leave out `swung` and `pitch_number`, which change later. Spec 003's log, hash and `golden_flight_checksum` cover only its first eight swings; spec 007's cover all ten. Record the new values on the unchanged code (contracts/pitch-model.md `Sample rounds`, research R10, SC-005)
- [X] T003 [P] In `src/game/pitch.rs`, add a test that hashes `crate::app::new_pitch(0).position_at(step)` for steps 0 to 120 by `to_bits`, and record the value on the unchanged code (contracts/pitch-model.md `Today's pitch`)
- [X] T004 [P] Re-check the baseline in `specs/008-pitch-variety/quickstart.md`: the release `.wasm` size from `trunk build --release` and the `cargo test` counts. Correct the table if they differ

**Checkpoint**: today's pitch, hits and sample rounds are pinned from unchanged code. From here on, none of these recorded values may be edited.

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: A pitch is built from a plan and knows its own timing, and nothing else assumes there is only one
path. The game still throws today's pitch every time.

**⚠️ CRITICAL**: No user story work can begin until this phase is complete.

- [X] T005 Move the pitch geometry from `src/app.rs` to `src/game/pitch.rs`, so the rules do not depend on the app: `PITCH_RELEASE_POSITION`, `PITCH_CONTACT_POSITION`, `PITCHING_DISTANCE_FEET`, `SCENE_UNITS_PER_FOOT` and `CATCHER_GLOVE_DEPTH` with its compile-time check. Re-export them from `src/app.rs` so other files keep their imports
- [X] T006 Create `src/game/pitching.rs` and add it to `src/game/mod.rs`, with `Difficulty::Starter` and its `fastball_steps`, `fastball_mph`, name and title line (data-model.md `Difficulty`), `PitchType::FourSeam` (data-model.md `PitchType`), `Location` with `MIDDLE`, `is_strike`, `target` and `ideal_shift` (data-model.md `Location.u`, `Location.v`), and `PitchPlan` with `MIDDLE_FASTBALL` (data-model.md `PitchPlan`). Unit-test the derived values at the middle, both edges and the three Starter spots (FR-005)
- [X] T007 Change `Pitch::new` in `src/game/pitch.rs` to take an id, a difficulty and a plan, and to work out the path, `plate_step`, `ideal_contact_step`, `valid_window` and `let_go_step` (data-model.md `Pitch.plan`, `Pitch.mph`, `Pitch.plate_step`, `Pitch.ideal_contact_step`, `Pitch.valid_window`, `Pitch.let_go_step`; `Tuning constants` `LOCATION_SHIFT_STEPS`, `LET_GO_STEPS`). Keep today's `release + velocity × seconds` arithmetic so T003's hash holds. Add `crossing()` and `glove_point()`. Keep `is_expired` at the window's end until T021. In the same task, make `new_pitch(id)` in `src/app.rs` build `PitchPlan::MIDDLE_FASTBALL` in Starter with it, and rewrite this file's own tests and the `pitch()` helper in `tests/round_flow.rs`
- [X] T008 In `src/app.rs`, read the ideal step, the window and the glove point from the pitch in `advance_rules`, `meet_contact_step` and `carried_pitch_position` in place of the `PITCH_*` constants
- [X] T009 Add the `PitchScript` test hook to `src/app.rs` (data-model.md `Test hook`): `build_app()` inserts one middle fastball, `build_render_app()` never does, and the round throws the scripted plans in order, repeating. Test that a two-plan script alternates
- [X] T010 Add `passed` to `FigureCues` in `src/app.rs` (data-model.md `FigureCues.passed`), and test that it is `None` from the pause until the ball has crossed the plate, and `None` for a hit
- [X] T011 [P] In `src/presentation/animation.rs`, make `plate_view_unhit_ball` follow `FigureCues.passed` in place of `new_pitch(0)`, and update its tests
- [X] T012 [P] In `src/presentation/figures.rs`, make `catch_point` take the passed pitch, defaulting to the middle pitch, and make the catcher's pose move the mitt from the middle to that point after the ball crosses the plate. Keep the solved middle crouch cached. Update the `new_pitch(0)` tests here (contracts/pitch-view.md `Figures`, research R11)
- [X] T013 Run `cargo test`, fmt and clippy: the recorded values in `src/game/hitting.rs`, `src/game/pitch.rs` and `tests/round_flow.rs` (T001–T003) pass unchanged

**Checkpoint**: the game plays exactly as before, and every reader takes its timing and path from the pitch.

---

## Phase 3: User Story 1 - Ten swings, at pitches that move around the plate (Priority: P1) 🎯 MVP

**Goal**: A Starter round is 10 swings at fastballs over three spots. Letting a pitch go is free, location changes
the timing and direction of a hit, and the strike zone box shows before the windup.

**Independent Test**: Play a Starter round. Let several pitches go: the swing count does not move. Swing on time
at inner, middle and outer pitches: the hits go left, to center and to right.

### Tests for User Story 1 ⚠️

> Write these tests first and confirm they fail before implementing.

- [X] T014 [P] [US1] In `src/game/pitching.rs`, test Starter's choice: only four-seams, 72 steps, three spots with at least 25% each over 10,000 pitches, and the same seed and pitch count always give the same plan (contracts/pitch-model.md `Starter`, `Deterministic`; FR-006, FR-016, SC-002, FR-022)
- [X] T015 [P] [US1] In `src/game/pitch.rs`, test over a zone grid that the ideal step is sooner inside and later outside by at most 4 steps, and that the window never reaches the glove and always runs at least 6 steps past the ideal step. A middle pitch keeps 57..=87 (contracts/pitch-model.md `Ideal moment`, `Window`; FR-007)
- [X] T016 [P] [US1] In `src/game/hitting.rs`, add the statistical tests `Directions` (FR-008, SC-003) and `Pulling` (FR-009, SC-004) from contracts/pitch-model.md, 10,000 seeded swings per location, all at middle height
- [X] T017 [P] [US1] In `src/game/state.rs`, test `let_go`: `PitchInFlight` goes to `Result` with the swings, score and home runs unchanged; the next step is `Ready` even after nine swings; it is refused in every other state; `pitches_thrown` counts every pitch and resets with the round (data-model.md `Round.swings_taken`, `Round.pitches_thrown`)
- [X] T018 [US1] In `tests/round_flow.rs`, test rounds with pitches let go in many patterns: always exactly 10 swings and 10 log entries (FR-001, FR-002, SC-001). Test the late boundaries: a swing one step after the window and one at ideal + 30 are misses that use a swing; one step later the pitch was let go and a press does nothing (contracts/pitch-model.md `Late swings`, FR-003). Replace `unswung_pitch_expires_as_a_single_miss`
- [X] T019 [US1] In `tests/round_flow.rs`, move every test that finished a round by never swinging (`local_best_is_judged_once_per_completed_round` and others using `run_until_complete`) to swinging misses. After its first eight swings, let `SC008_SWINGS` keep its two pitches let go and add two swings to finish the round; update the traced and scripted round helpers to match
- [X] T020 [P] [US1] In `src/presentation/figures.rs`, test the batter over the whole zone grid and every offset in the window: the bat passes within 0.05 of the contact point in the good-contact band and within 0.1 outside it, arms and legs reach, feet stay within spec 004's limits, and a middle pitch gives exactly today's pose (contracts/pitch-view.md `Figures`)

### Implementation for User Story 1

- [X] T021 [US1] Add `pitches_thrown` and `let_go()` to `Round` in `src/game/state.rs`, and make `is_expired` in `src/game/pitch.rs` true only after `let_go_step` (data-model.md `Round.swings_taken`, `Round.pitches_thrown`, `Pitch.let_go_step`)
- [X] T022 [US1] Add `choose()` for Starter to `src/game/pitching.rs`, with its own salted random stream seeded by the round seed and pitches thrown (research R1, R9; contracts/pitch-model.md `Draw order`)
- [X] T023 [US1] Give `launch` in `src/game/hitting.rs` a location that turns the direction by `LOCATION_SPRAY_DEG × u`, except on a forced foul (data-model.md `Contact and Launch`). Add `resolve_pitch` to `src/game/swing.rs`, taking the swing number, contact step, load, pitch and seed, and let today's `resolve` and `resolve_loaded` keep their signatures and use the middle, so T001 needs no edit
- [X] T024 [US1] In `src/app.rs`, throw the chosen plan (or the script's), end an unswung pitch with `let_go()`, and resolve swings with `resolve_pitch`. Hold the ball in the glove while a pitch stays open after the catch. A late miss meets no farther back than the catcher's glove, so the batter's pose stays valid, and no hit is met lower than 0.45 (data-model.md `Tuning constants` `CONTACT_HEIGHT_MIN`, research R2); test both limits on low pitches. Keep `swung` and `pitch_number` in `SwingLogEntry` for now: T029 removes them. `last_result` is the swing that just resolved, and `None` after a pitch let go
- [X] T025 [US1] Add `last_pitch: Option<PitchReview>` to `PresentationSnapshot` in `src/app.rs` (data-model.md `PitchReview.kind`, `mph`, `location`, `path`, `swing`, `too_late`), with tests that it appears only once the pitch resolves, is cleared when the next pause starts, on restart and on the title, and that nothing else in the snapshot names the pitch before that (FR-013)
- [X] T026 [US1] Lean the batter toward or away from the plate, −0.20 to +0.45, by the pitch's distance from today's line, and crouch up to 0.3 for contact below 0.9, in `src/presentation/figures.rs` (research R11; data-model.md `Tuning constants` `LEAN_OUT_MAX`, `LEAN_IN_MAX`, `LOW_CROUCH_FROM`, `LOW_CROUCH_MAX`). Blend into both during the swing, so they do not show the location before the swing
- [X] T027 [US1] In `src/presentation/ui/hud.rs`, show the callout and meter from `last_pitch`: `NO SWING` with no marker for a pitch let go, and `Too late` for any swing after the window closed, even within 15 steps of the ideal step. Change `Pitch N of 10` to `Swing N of 10` and the score bug's `PITCH` to `SWING` (contracts/round-and-modes.md `Wording`, contracts/pitch-view.md `Callout`; FR-004). Update the tests
- [X] T028 [P] [US1] In `src/presentation/ui/screens.rs` and `src/presentation/ui/settings.rs`, change the paused line and `PREVIEW_PITCH` to `Swing`, and remove the results table's `No swing` row (contracts/round-and-modes.md `Wording`)
- [X] T029 [US1] Check the other readers of `last_result` after a pitch let go, in `src/presentation/animation.rs`, `src/presentation/camera.rs` and `src/presentation/input.rs`: no hit or miss sound, flash, landing marker or camera move replays from an older swing, and a load held through the pitch ends with it. Add a test for each. Then, with nothing left reading them, remove `swung` and rename `pitch_number` to `swing_number` in `SwingLogEntry` and the snapshot in `src/app.rs` and in every remaining use (data-model.md `SwingLogEntry.swing_number`)
- [X] T030 [US1] Create `src/presentation/pitch_view.rs`, add it to `src/presentation/mod.rs` and register its plugin in `build_render_app`. Draw the strike zone box from four thin unlit strips: shown for the first 30 steps of the pause, faded out by step 90, off at step 30 with reduced motion, plate view only, frozen while paused. Test the timeline (contracts/pitch-view.md `Timeline`, `Strike zone box and review shapes`; data-model.md `Tuning constants` `ZONE_HALF_WIDTH`, `ZONE_HALF_HEIGHT`, `ZONE_BOX_FADE_STEPS`; FR-012a)
- [X] T031 [US1] Run T014–T020 and tune only data-model.md `Tuning constants`, recording any change in `specs/008-pitch-variety/research.md`. Confirm T001, T002 and T003's recorded values, then fmt, clippy, the wasm check and the Playwright smoke run
- [X] T032 [US1] Owner playtest, steps 1–5 of `specs/008-pitch-variety/quickstart.md`. Record browser, device, viewport, input and result in `tests/browser-smoke.md`, plus any tuning asked for

**Checkpoint**: Starter is complete and releasable: free takes, three spots, and hits that follow the location.

---

## Phase 4: User Story 2 - Pick a difficulty, and face Medium's mix (Priority: P2)

**Goal**: The title offers Starter and Medium with a best score each. Medium throws five pitches anywhere in the
zone, told apart by their path and red laces, and each pitch is named and reviewed afterwards.

**Independent Test**: Pick Medium and play a round. Fastballs are faster than Starter's, the other pitches are
slower and bend, nothing names a pitch early, and the best score is kept apart from Starter's.

### Tests for User Story 2 ⚠️

- [X] T033 [P] [US2] In `src/game/pitch.rs`, test every type over the zone grid: it arrives at its target, takes the steps and shows the mph in research R3, the curveball rises first, the changeup leaves within 3.5° of the fastball, and the ball is never below 0.12 (contracts/pitch-model.md `Paths`; FR-011, FR-018a)
- [X] T034 [P] [US2] In `src/game/pitching.rs`, test Medium over 10,000 pitches: all strikes, 60% to 70% four-seam, each other type at least 5%, each ninth of the zone at least 5% (contracts/pitch-model.md `Medium`; FR-006, FR-017, SC-002, SC-006)
- [X] T035 [P] [US2] In `src/game/hitting.rs`, add the statistical tests `Corners` (SC-004a) and `Height` (SC-004c), and test `Load leeway` (SC-004b) and `Over stays possible` for every type and zone location in Medium (contracts/pitch-model.md)
- [X] T036 [P] [US2] In `src/platform/persistence.rs`, test settings version 5, versions 1 to 4, an unknown difficulty, `restore_defaults` keeping the difficulty, and bests kept, written and damaged separately per mode, with `derby.record` loading as Starter's (contracts/round-and-modes.md `Storage`; FR-024 to FR-026)
- [X] T037 [P] [US2] In `src/presentation/plate_view.rs`, test that the ball stays on screen from the release to the plate for every type over the zone grid, at 16:9, 4:3 and a phone's shape, and is never hidden behind the batter, the pitcher or the callout and meter zones (contracts/pitch-view.md `Checks`)
- [X] T038 [P] [US2] In `src/presentation/ui/hud.rs`, test the pitch line (`Slider  |  84 mph`) after a hit, a foul, a miss and a pitch let go, and the load meter at each mode's part boundaries: Starter's reading equals today's at every hold from 0 to 500 (contracts/pitch-view.md `Callout`, `Load meter`)

### Implementation for User Story 2

- [X] T039 [US2] Add `TwoSeam`, `Slider`, `Changeup` and `Curveball` with their ratios, breaks and names, and `Difficulty::Medium`, to `src/game/pitching.rs` (data-model.md `PitchType`, `Difficulty.fastball_steps`, `Difficulty.fastball_mph`). Add `bend` and the height floor to `src/game/pitch.rs` (data-model.md `Pitch.bend`, research R2); a zero bend must skip the added terms so T003's hash holds
- [X] T040 [US2] Add Medium's choice to `choose()` in `src/game/pitching.rs` (research R1, R9; contracts/pitch-model.md `Draw order`)
- [X] T041 [US2] Add `LoadParts` to `src/game/hitting.rs`, take it in `LoadState::from_held` and `LoadState::at` in place of the two constants, and give each difficulty its parts in `src/game/pitching.rs` (data-model.md `LoadParts.perfect_from`, `LoadParts.over_from`, `Difficulty.load_parts`; FR-015, FR-015a). Pass the round's parts in `src/app.rs`, and Starter's in existing test callers and, until T050 and T051, in `src/presentation/ui/hud.rs` and `src/presentation/figures.rs`
- [X] T042 [US2] Add the corner loss and height tilt to `launch` in `src/game/hitting.rs`, with `corner()` in `src/game/pitching.rs` and a separate `SpotRng`. Draw the chase roll first and leave it unused until US3, so later draws never move (data-model.md `Contact and Launch`; `Tuning constants` `CORNER_FROM`, `CORNER_LOSS_MIN`, `CORNER_LOSS_MAX`, `HEIGHT_TILT_DEG`; FR-009a, FR-009b)
- [X] T043 [US2] In `src/platform/persistence.rs`, add `difficulty` to `PlayerSettings` as version 5 and keep one best per difficulty in `LocalBest`, with `submit(difficulty, record)` writing only that mode's key (data-model.md `PlayerSettings.difficulty`, `LocalBest`). Until T044, `src/app.rs` submits and reads Starter's best
- [X] T044 [US2] In `src/app.rs`, read the difficulty from the settings when a round starts or restarts, keep it for the round, publish it in the snapshot, and judge the best score by it. On the title, `local_best_score` is the picked mode's. Test that changing the setting during a round changes nothing until the next one (FR-024, FR-025)
- [X] T045 [US2] Add `SettingRow::Difficulty` to `src/presentation/ui/settings.rs`, kept out of the Settings screen's rows. In `src/presentation/ui/input_map.rs`, allow stepping it, and Left and Right, on the title only, and refuse every other row there. Test both (contracts/round-and-modes.md `Title picker`; FR-023)
- [X] T046 [US2] In `src/presentation/ui/screens.rs`, add the `< Starter >` picker and its one-line description to the title, before Start in focus order, with Enter still starting the round when nothing is focused. Name the mode in the title's best, the results' best and the results heading. Test the wording, focus order and fit in every theme and size, at 960x540 and on a phone held sideways, and that with no storage the picker still works and no best shows (contracts/round-and-modes.md `Title picker`, `Wording`, `No storage`)
- [X] T047 [US2] In `src/presentation/pitch_view.rs`, build the red lace mesh in code as a child of the ball, and add `spin` to `BallPresentation::Pitch` in `src/app.rs` (data-model.md `BallPresentation.spin`, research R12). Test that each type turns about its own axis, that pausing freezes it, and that the laces sit just proud of the ball in both views' sizes (FR-012)
- [X] T048 [US2] In `src/presentation/pitch_view.rs`, add the review after a miss or a pitch let go: the box, the ball ring where the pitch crossed, and the path line built once per pitch and facing the camera in use; path line only in the side view. After an early miss, wait until the ball crosses the plate. All of it goes when the next pause starts, where only the box shows. Test against contracts/pitch-view.md `Timeline` (FR-014a)
- [X] T049 [US2] Raise the pause after an unhit pitch to `REVIEW_LINGER_STEPS` in `src/app.rs`, counted from when the ball crosses the plate if the swing came earlier. Test both cases (data-model.md `Tuning constants` `REVIEW_LINGER_STEPS`, research R13)
- [X] T050 [US2] In `src/presentation/ui/hud.rs`, add the pitch line to the callout and to its own row under the Broadcast banner, and drive the load meter and PWR column from the mode's load parts, each part filling evenly over its own time. Remove `LOAD_METER_SPAN_STEPS` from `src/presentation/theme.rs`. Check that the callout stays clear of the box, the ring and the meter in every theme and size (contracts/pitch-view.md `Callout`, `Load meter`; FR-014)
- [X] T051 [P] [US2] In `src/presentation/figures.rs`, make `batter_load_pose` take the mode's load parts, and update its tests
- [X] T052 [US2] In `tests/e2e/smoke.spec.js`, add a test that plays with `derby.settings` version 5 set to Medium in local storage, saves screenshots of the title picker, the zone box and a review after a pitch let go, and fails on any console error. Look at the phone and desktop screenshots for overlaps
- [X] T053 [US2] Run T033–T038 and the gates as in T031: recorded values unchanged, tuning noted in `specs/008-pitch-variety/research.md`, `.wasm` growth so far against the budget
- [X] T054 [US2] Owner playtest, steps 6–10 of `specs/008-pitch-variety/quickstart.md`, on desktop and a phone, recorded in `tests/browser-smoke.md` (SC-010, SC-010a)

**Checkpoint**: Starter and Medium are complete and releasable, each with its own best score.

---

## Phase 5: User Story 3 - Outguess the Hard pitcher (Priority: P3)

**Goal**: Hard throws the fastest pitches, sometimes off the plate, and shifts its mix against the player's
habits.

**Independent Test**: Play Hard always early, always late, and swinging at everything: the mix shifts against each
habit. Lay off the pitches outside the zone: none of them uses a swing.

### Tests for User Story 3 ⚠️

- [X] T055 [P] [US3] In `src/game/pitching.rs`, add the simulated-round tests from contracts/pitch-model.md: `Hard` (SC-007, FR-018, FR-020) and `Hard reacts` (SC-008, FR-019), 1,000 rounds for each player habit, plus `Deterministic` for Hard
- [X] T056 [P] [US3] In `src/game/hitting.rs`, test `Chases` (FR-021) at 0.3, 0.5 and 0.7 outside with every load: never a home run, sweet spot or crush, and more misses farther out. Extend `Load leeway` and `Over stays possible` to Hard (contracts/pitch-model.md)
- [X] T057 [US3] In `tests/round_flow.rs`, test `Harder by mode` with one human-like simulated player over 1,000 rounds in each mode (SC-009), that the same hit scores the same in every mode (FR-027), and that a restart clears the pitcher's read
- [X] T058 [P] [US3] Extend the zone-grid tests to Hard's speeds and the places outside the zone: the paths in `src/game/pitch.rs`, the ball on screen and not behind the batter in `src/presentation/plate_view.rs`, and the bat within 0.25 of a chased pitch in `src/presentation/figures.rs` (contracts/pitch-view.md `Figures`, `Checks`)

### Implementation for User Story 3

- [X] T059 [US3] Add `Difficulty::Hard` with its speeds and load parts, and `PitcherRead`, to `src/game/pitching.rs` (data-model.md `Difficulty`, `PitcherRead.kinds`, `PitcherRead.outside`, `PitcherRead.timing`, `PitcherRead.chases`). The picker, settings and best scores take Hard through `Difficulty`; complete any match that needs it in `src/platform/persistence.rs`
- [X] T060 [US3] Add Hard's choice to `choose()` in `src/game/pitching.rs`: the type weights and limits, the chance outside, and where each type misses (research R1, R9; data-model.md `Tuning constants` `READ_SWINGS`, `READ_EARLY_GAIN`, `READ_LATE_GAIN`, `REPEAT_WEIGHT`, `MAX_SAME_IN_A_ROW`, `MAX_OUTSIDE_IN_A_ROW`, `INNER_MISS`)
- [X] T061 [US3] Use the chase roll in `src/game/swing.rs` and `src/game/hitting.rs`: the miss chance, the weaker exit speed and its cap, and no sweet spot or crush (research R6; data-model.md `Tuning constants` `CHASE_MISS_BASE`, `CHASE_MISS_PER_OUT`, `CHASE_MISS_MAX`, `CHASE_SPEED`, `CHASE_SPEED_MAX`)
- [X] T062 [US3] In `src/app.rs`, update `PitcherRead` after every pitch, swung at or let go, and clear it when a round starts, restarts or is left
- [X] T063 [US3] In `src/presentation/ui/hud.rs`, add `In the zone` or `Outside the zone` under the pitch line for a pitch let go in Hard only, and read a missed chase inside the window as `Miss` with its marker (contracts/pitch-view.md `Callout`; FR-014a)
- [X] T064 [US3] In `src/presentation/figures.rs`, let the batter meet a chased pitch with the end of the bat, at the lean's limit, and make a missed chase inside the window swing visibly clear of the ball. Test both (research R11, contracts/pitch-view.md `Figures`)
- [X] T065 [US3] Run T055–T058 and the gates as in T031, and play the round T052 added to `tests/e2e/smoke.spec.js` in Hard as well
- [X] T066 [US3] Owner playtest, steps 11–14 of `specs/008-pitch-variety/quickstart.md`, recorded in `tests/browser-smoke.md` (SC-011)

**Checkpoint**: all three modes work.

---

## Phase 6: Polish & Cross-Cutting Concerns

- [ ] T067 [P] Add short "superseded by spec 008" notes, pointing to `specs/008-pitch-variety/contracts/`, where the single pitch, the round of 10 pitches or the load times are described: `specs/003-hitting-model/contracts/hitting-model.md`, `specs/004-player-models/contracts/contact-display.md`, `specs/005-plate-view-camera/contracts/plate-view.md` and `specs/007-load-timing-tradeoff/contracts/load-model.md`
- [ ] T068 Run the release gates in `specs/008-pitch-variety/quickstart.md`: fmt, clippy, `cargo test`, the wasm check, Playwright, frame rate on a computer and a phone, and `.wasm` growth ≤ 187,798 bytes. Record the results there (SC-012)
- [ ] T069 Owner playtest, step 15 of `specs/008-pitch-variety/quickstart.md`: every theme, reduced motion, the side view and pausing during a pitch, on desktop and a phone, recorded in `tests/browser-smoke.md`
- [ ] T070 Ask the owner whether hints in Starter and Medium are worth a later spec (spec.md `Out of Scope`), and record the answer in `specs/008-pitch-variety/spec.md`
- [ ] T071 Set the status in `specs/008-pitch-variety/spec.md` to Complete, with any accepted exceptions, and tick every task in this file

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: none. T001–T003 must run on the unchanged code.
- **Foundational (Phase 2)**: after Phase 1. Blocks every story. T005 → T006 → T007 → T008 → T009 → T010, then
  T011 and T012 together, then T013.
- **US1 (Phase 3)**: after Phase 2.
- **US2 (Phase 4)**: after US1. It needs the pitch locations, free takes and `last_pitch`.
- **US3 (Phase 5)**: after US2. It needs the five pitches, the load parts, the picker and the review.
- **Polish (Phase 6)**: after the stories you ship.

### Within Each User Story

- Tests first, confirmed failing.
- US1: T021 → T022 and T023 → T024 → T025 → T027, T028 and T030. T029 comes after
  T027 and T028, since it removes the fields they stop reading. T026 needs only T023. T031, then T032.
- US2: T039 → T040, T041, T042. T043 → T044 → T045 → T046. T047 needs T030 and T039, and T048 comes after
  it in the same file. T049 needs T025 and T039. T050 and T051 need T041. T053, then T054.
- US3: T059 → T060 → T062. T061, T063 and T064 need T059. T065, then T066.

### Parallel Opportunities

- T003 and T004 alongside T001 and T002.
- T011 and T012 (different files).
- US1 tests T014–T017 and T020; T018 and T019 share `tests/round_flow.rs`.
- US2 tests T033–T038 are all in different files. The storage and title work (T043–T046) can run beside the pitch
  and hit work (T039–T042), apart from `Difficulty::Medium` in T039.
- US3 tests T055, T056 and T058.

---

## Parallel Example: User Story 1

```text
Task: "T014 [US1] Starter's choice tests in src/game/pitching.rs"
Task: "T015 [US1] ideal moment and window tests in src/game/pitch.rs"
Task: "T016 [US1] direction and pulling tests in src/game/hitting.rs"
Task: "T017 [US1] let_go tests in src/game/state.rs"
```

## Parallel Example: User Story 2

```text
Task: "T034 [US2] Medium's mix tests in src/game/pitching.rs"
Task: "T036 [US2] settings version 5 and best-by-mode tests in src/platform/persistence.rs"
Task: "T037 [US2] ball on screen tests in src/presentation/plate_view.rs"
```

## Parallel Example: User Story 3

```text
Task: "T055 [US3] Hard pitcher tests in src/game/pitching.rs"
Task: "T056 [US3] chase tests in src/game/hitting.rs"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Phase 1: pin today's results before touching any rule.
2. Phase 2: pitches from plans, proven harmless by the pinned values.
3. Phase 3: Starter with three spots and 10 swings. Stop and playtest.

### Incremental Delivery

1. Setup + Foundational → no visible change.
2. US1 → the better Starter (MVP). Playtest.
3. US2 → Medium, the picker, laces and the review. Playtest.
4. US3 → Hard. Playtest.
5. Polish → gates, the last checks, Complete.
