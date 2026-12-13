---

description: "Task list for spec 004, player models and animation"
---

# Tasks: Player Models and Animation

**Input**: Design documents from `/specs/004-player-models/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: Included. The constitution requires focused tests, and the success criteria SC-001 to
SC-005 are checked as unit tests in [contracts/figures.md](contracts/figures.md) and
[contracts/contact-display.md](contracts/contact-display.md). Write each story's tests first and
confirm they fail.

**Organization**: Tasks are grouped by user story so each story can be implemented, tested, and
played on its own.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependency on an incomplete task)
- **[Story]**: User story label (US1-US3) for story-phase tasks
- Every task names its exact file path

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Baseline measurements and the new figures module.

- [X] T001 Run the release build and `cargo test` on `main`'s tip and record the baseline `.wasm` size, audio bytes, and test count in `specs/004-player-models/quickstart.md` (SC-006); then, before any code change, add the golden test `spec_003_golden_round_is_unchanged` to `tests/round_flow.rs` with seed `0xC0FFEE`'s swing log, score, and flight-path checksum recorded from that code as literal expected values, and commit it passing (SC-005)
- [X] T002 Create `src/presentation/figures.rs` with a module doc comment and the named constants from contracts/figures.md (part sizes, joint offsets, colors) and contracts/figure-timeline.md (timeline steps), one-line comment each, and register it in `src/presentation/mod.rs`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Poses, kinematics, the figure build, and the app's cues. After this phase the game plays
exactly as before, with still blocky figures in place of the blocks.

**⚠️ CRITICAL**: No user story work can begin until this phase is complete.

- [X] T003 [P] Add tests for `Pose::lerp` (clamped `t`, slerped joints, lerped root offset), pose validation (finite, unit rotations), and keyframe sampling (holds before the first and after the last key, smoothstep between, rejects non-increasing steps), per data-model.md `Pose` and `Keyframe table`, in `src/presentation/figures.rs`
- [X] T004 Implement `Joint`, `Pose`, and the keyframe table with sampling (data-model.md `Pose`, `Keyframe table`) in `src/presentation/figures.rs`
- [X] T005 [P] Add tests for forward kinematics (joint and bat-point world positions for a known pose) and the two-bone arm solve (hands reach in-range targets; arms straighten toward out-of-range ones), per contracts/figures.md `Arm solve`, in `src/presentation/figures.rs`
- [X] T006 Implement forward kinematics and the two-bone arm solve (research R2) in `src/presentation/figures.rs`
- [X] T007 Build the pitcher and batter figures from shared meshes and materials in their starting poses (data-model.md `FigureKind` anchors and colors), replace the two block entities in `src/presentation/stadium.rs`, and remove the block swing (`animate_batter_swing`) from `src/presentation/animation.rs`, in `src/presentation/figures.rs`
- [X] T008 Add the `FigureCues` resource (data-model.md `FigureCues.pause_started_step`, `FigureCues.release_step`, `FigureCues.contact`), published after the rules each step and cleared at each pre-pitch pause, restart, and return to title, with tests that the cues are empty after a restart, a new round, and a return to title (FR-012), in `src/app.rs`
- [X] T009 [P] Extend the camera framing test so both figures in their starting poses stay in view at all four viewports (research R12), in `src/presentation/camera.rs`

**Checkpoint**: All tests pass; the game plays as before with still blocky figures.

---

## Phase 3: User Story 1 - Time the Load off the Pitcher's Windup (Priority: P1) - MVP

**Goal**: A fixed 1.0 s windup before every pitch, with the ball in the hand until it leaves at the
rules' launch, so the release cues the load.

**Independent Test**: Watch only the pitcher for a round: the same windup every pitch, the ball leaves
the hand at the release, and a load started at the release is full at the ideal moment.

### Tests for User Story 1

- [X] T010 [P] [US1] Add tests: the throwing hand at the release keyframe equals `PITCH_RELEASE_POSITION` within 0.01 (SC-001); the pitcher's pose at a given pre-pitch pause step is the same on every pitch (FR-005); the keyframes follow contracts/figure-timeline.md, in `src/presentation/figures.rs`
- [X] T011 [P] [US1] Add tests: the pre-pitch pause is 150 steps; `FigureCues.release_step` (data-model.md) equals the step the rules launch the pitch; a load started 0 to 24 steps after the release with a swing at the ideal step is `LoadState::Full`, and one started at the windup's start is stale (SC-002); pausing the game mid-windup for 500 frames and resuming releases the pitch on the same rule step, with the pitcher's pose unchanged across the pause (FR-013, US1 scenario 5), in `src/app.rs`

### Implementation for User Story 1

- [X] T012 [US1] Raise `READY_DWELL_STEPS` from 90 to 150 (research R3) and confirm the round-flow and HUD tests pass through the constant, in `src/app.rs`
- [X] T013 [US1] Add the pitcher keyframe table (set, rock back, leg lift, stride, cock, whip, release, follow-through) and `pitcher_pose`, and solve the pitcher's anchor from the release point (research R4), in `src/presentation/figures.rs`
- [X] T014 [US1] Apply the pitcher's pose each frame from `FigureCues` and `RuleClock` (data-model.md `PitcherState`), so it freezes when the game is paused or suspended, in `src/presentation/figures.rs`
- [X] T015 [US1] Draw the ball in the glove, then the throwing hand, during the pre-pitch pause, at the forward-kinematics hand position, until the release (contracts/figure-timeline.md), in `src/presentation/animation.rs`
- [X] T016 [US1] Record the US1 browser check (quickstart steps 1, 2, and 7) in `tests/browser-smoke.md`

**Checkpoint**: The windup cues the load; the MVP.

---

## Phase 4: User Story 2 - See the Batter Load, Swing, and Hit (Priority: P1)

**Goal**: A batter with a bat: stance, a load pose that follows the gauge, and a swing that snaps to the
ball wherever contact happens (lunging beyond the ideal band). The hit leaves from the bat, and a missed
pitch carries on.

**Independent Test**: Early, ideal, late, and missed swings, loaded and unloaded: the batter loads in
step with the gauge, the bat is at the ball on every hit with no jump, and a miss clearly misses.

### Tests for User Story 2

- [X] T017 [P] [US2] Add contact-solver tests per contracts/figures.md: the bat point is within 0.14 of the pitched ball for all 31 window steps (SC-003); no lunge inside the ideal band; the bat angle caps at ±50° with the root offset making up the rest; early is a positive angle and late negative; a miss's square pose keeps the bat at least 1.0 from the ball (FR-011), in `src/presentation/figures.rs`
- [X] T018 [P] [US2] Add tests that the load pose's stage equals the `LoadState::from_held` phase for every held step from 0 to 130 (SC-004a), in `src/presentation/figures.rs`
- [X] T019 [P] [US2] Add contact-display tests per contracts/contact-display.md: `ContactCue.point` (data-model.md) equals `Pitch::position_at(contact_step)`; `display_offset_feet` (data-model.md `Flight display.display_offset_feet`) is shown in full at point 0 and is zero at `landing_index` (data-model.md `Flight display.landing_index`) for hits landing at or after `MIN_BLEND_POINTS`, and within the FR-010a allowance for earlier ones (data-model.md `Flight display.blend_end`); across all 31 contact steps and at least 200 seeds the blend adds at most 0.5 units to the shown ball's movement in any rule step (SC-003); a swung miss's ball carries on along the pitch (data-model.md `Unhit pitch carry-on`); spec 003's results are unchanged, in `src/app.rs`
- [X] T020 [P] [US2] Run the T001 golden test and spec 003's seeded replay test unchanged and confirm both pass (SC-005); do not edit their expectations, in `tests/round_flow.rs`

### Implementation for User Story 2

- [X] T021 [US2] Add the batter's stance, coil, and sag keyframes and `batter_pose` for Stance and Load (data-model.md `BatterState` `Load.stage`), reading the input layer's load tracking (research R9), in `src/presentation/figures.rs`
- [X] T022 [US2] Implement `batter_contact_pose` (arc angle, contact along the barrel, natural stride, lunge and lean back; research R5) and the follow-through sampler, in `src/presentation/figures.rs`
- [X] T023 [US2] Drive the batter's state from `SwingRequested` and `FigureCues.contact` (data-model.md `BatterState`): contact pose on the first frame drawn after the press, follow-through over 18 steps, finish, in `src/presentation/figures.rs`
- [X] T024 [US2] Draw the swing streak: a fading translucent arc from -110° to the contact angle for 8 steps (research R6), in `src/presentation/figures.rs`
- [X] T025 [US2] Publish the contact in `FigureCues.contact` (data-model.md `ContactCue.step`, `ContactCue.point`, `ContactCue.kind`), compute `display_offset_feet`, `landing_index`, and `blend_end` (`MIN_BLEND_POINTS` a named constant) when a hit resolves, and replay the shown point (data-model.md `Flight display`), in `src/app.rs`
- [X] T026 [US2] Carry an unhit pitch on along its path after a swung miss or a no-swing, to the glove depth (data-model.md `Unhit pitch carry-on`), in `src/app.rs`
- [X] T027 [US2] Show the landing marker when the replay reaches `landing_index` instead of by distance, and play the contact flash at the contact point (contracts/contact-display.md), in `src/presentation/animation.rs`
- [X] T028 [P] [US2] Extend the camera test so the batter at full reach out front and a full lean back with the bat out stays in view (research R12), in `src/presentation/camera.rs`
- [X] T029 [US2] Record the US2 browser check (quickstart steps 2 to 5) in `tests/browser-smoke.md`

**Checkpoint**: Both P1 stories are done. The windup and the batter make every swing readable.

---

## Phase 5: User Story 3 - The Catcher and the Players React (Priority: P3)

**Goal**: A catcher who catches every unhit pitch, players who react to hits, and idle life, with
reduced motion respected.

**Independent Test**: Misses and no-swings end in the catcher's glove; after a hit the pitcher turns,
the batter watches, and the catcher rises; with reduced motion the idle bob and reactions stop.

### Tests for User Story 3

- [X] T030 [P] [US3] Add tests: the catcher's glove is behind the deepest in-window contact point (depth below -2.60, FR-017); the pitcher's reaction turn is at most 150°; reactions and the idle bob are off with reduced motion while the windup, load pose, swing, and catch still play (FR-014), in `src/presentation/figures.rs`
- [X] T031 [P] [US3] Add tests that an unhit pitch ends held at the glove until the next pre-pitch pause begins, and is never hit after the catch, in `src/app.rs`

### Implementation for User Story 3

- [X] T032 [US3] Build the catcher figure in its crouch with the glove at the pitch's crossing point (data-model.md `FigureKind`, `CatcherState`), in `src/presentation/figures.rs` and `src/presentation/stadium.rs`
- [X] T033 [US3] Hold the ball in the catcher's glove from the carry-on's end until the next pre-pitch pause (contracts/contact-display.md `Unhit pitches`), in `src/app.rs` and `src/presentation/animation.rs`
- [X] T034 [US3] Add the reactions (pitcher turn, batter watch, catcher rise) and the idle bob, both dropped with reduced motion (research R11), in `src/presentation/figures.rs`
- [X] T035 [P] [US3] Extend the camera test so the catcher stays in view at all four viewports, in `src/presentation/camera.rs`
- [X] T036 [US3] Record the US3 browser check (quickstart steps 5 and 6) in `tests/browser-smoke.md`

**Checkpoint**: All three stories are complete.

---

## Phase 6: Polish and Release Gates

- [X] T037 Remove leftover block-figure constants and helpers (`BATTER_SWING_*`, `SWING_FEEDBACK_STEPS` if unused) in `src/presentation/animation.rs` and `src/presentation/stadium.rs`
- [X] T038 Run the spec 002 theme audit grep and fix any literal under `src/presentation/ui/`
- [X] T039 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test`, and record the counts in `specs/004-player-models/quickstart.md`
- [X] T040 Measure `.wasm` and audio growth against the T001 baseline and record it against the 2% budget in `specs/004-player-models/quickstart.md` (SC-006)
- [X] T041 Run `tests/t062-perf-console.js` during a round in Retro Arcade on the desktop itself and record frame rate and swing latency in `tests/browser-smoke.md` (SC-004, SC-006)
- [ ] T042 Check all three figures, a full lean back, and the catcher in view in every theme at 960x540 and 2560x1440, with the limbs and the bat distinguishable at 960x540 (FR-001, quickstart step 8), and record it in `tests/browser-smoke.md`
- [ ] T043 Run the owner playtest for SC-008 (does the windup make the load easier to time; does seeing the bat meet the ball make hits more satisfying) and record it in `tests/browser-smoke.md`
- [ ] T044 Set the spec status to Complete after the gates pass in `specs/004-player-models/spec.md`

---

## Dependencies and Execution Order

### Phase Dependencies

- Setup (Phase 1) has no dependencies.
- Foundational (Phase 2) depends on Setup and blocks every story.
- US1 (Phase 3) depends only on Foundation. It is the MVP.
- US2 (Phase 4) depends on Foundation. It can start alongside US1, but both touch `figures.rs`, so run
  their implementation tasks in sequence. The load-timing browser check (step 2) reads best after US1.
- US3 (Phase 5) depends on US2's carry-on (T026) for the catch, and on US1 and US2's figures for
  reactions.
- Polish depends on every story.

### Within Each Story

- Tests first; confirm they fail.
- Poses and solvers before the systems that apply them; app cues before the drawing that reads them.
- Each story ends with a recorded browser check.

### Parallel Opportunities

- T003 and T005 (separate test groups in one file; write them together, then implement T004 and T006).
- T008 (`app.rs`) and T009 (`camera.rs`) alongside T007.
- In US1, T010 (`figures.rs`) and T011 (`app.rs`) together.
- In US2, T017 to T020 together; T025 and T026 (`app.rs`) alongside T021 to T024 (`figures.rs`); T028
  any time after T022.
- In US3, T030 and T031 together; T035 alongside T032 to T034.

### Parallel Example: User Story 2 Tests

```text
Task T017: Contact-solver tests in src/presentation/figures.rs
Task T019: Contact-display tests in src/app.rs
Task T020: Spec 003 replay test unchanged in tests/round_flow.rs
```

---

## Implementation Strategy

### MVP First (User Story 1)

1. Setup and Foundation: poses, kinematics, still figures, and the app's cues.
2. US1: the windup and release, with the ball in the hand. Play it in the browser and time the load.

### Incremental Delivery

1. US1 + US2 (both P1): the windup and a batter whose bat meets the ball. This is the minimum release.
2. US3: the catcher, reactions, and idle life.
3. Polish gates.

### Notes

- Keep every size, angle, and timeline step a named constant in `src/presentation/figures.rs`; tests
  read the same constants.
- Never change `src/game/`; spec 003's tests and the T001 golden test must pass with unchanged
  expectations.
- Commit after each task or logical group; record browser findings with browser, viewport, input
  method, theme, size, and result.
