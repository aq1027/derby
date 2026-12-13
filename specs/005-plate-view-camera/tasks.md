---

description: "Task list for spec 005, the plate-view camera"
---

# Tasks: Plate-View Camera

**Input**: Design documents from `/specs/005-plate-view-camera/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: Included. The constitution requires focused tests, and the checks in
[contracts/plate-view.md](contracts/plate-view.md) and
[contracts/camera-setting.md](contracts/camera-setting.md) bind SC-001 to SC-005 and SC-007. Write each
story's tests first and confirm they fail.

**Organization**: Tasks are grouped by user story so each story can be implemented, tested, and
played on its own.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependency on an incomplete task)
- **[Story]**: User story label (US1-US3) for story-phase tasks
- Every task names its exact file path

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: The new plate-view module. The size and test baseline is already recorded in
quickstart.md (research R13).

- [X] T001 Create `src/presentation/plate_view.rs` with a module doc comment and every named constant from contracts/plate-view.md `Constants`, one-line comment each, and register it in `src/presentation/mod.rs`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: The stored camera choice, the plate view pose type, and the per-frame view switch. After
this phase the game starts in a still plate view built from the pitch-shot constants, and a stored
`"side"` choice gives today's side view exactly.

**⚠️ CRITICAL**: No user story work can begin until this phase is complete.

- [X] T002 [P] Add settings tests per contracts/camera-setting.md `Tests` (version 3 round trip of both values, version 2 and version 1 migration to `plate`, invalid `camera_view`, version 4 gives defaults) and for `CameraView::next` and its row text, in `src/platform/persistence.rs`
- [X] T003 Implement `CameraView` (data-model.md `CameraView` values and stored strings) and settings version 3 (data-model.md `PlayerSettings.schema_version`, `PlayerSettings.camera_view`) with the reading rules in contracts/camera-setting.md, in `src/platform/persistence.rs`
- [X] T004 [P] Add tests that a `PlateViewPose` gives the camera transform looking from `eye` to `look_at` with +Y up and a perspective projection with its field of view, and that below `REFERENCE_ASPECT` the vertical field of view widens so the horizontal view is never narrower than at 16:9 (research R3), in `src/presentation/plate_view.rs`
- [X] T005 Implement `PlateViewPose` (data-model.md `PlateViewPose.eye`, `PlateViewPose.look_at`, `PlateViewPose.vertical_fov_deg`) with its transform and aspect-aware perspective projection, in `src/presentation/plate_view.rs`
- [X] T006 Pick the view each frame from `PlayerSettings.camera_view` (data-model.md): the side view's orthographic projection, pose, and tracking unchanged, or the plate view pose (for now the still pitch-shot constants) with a perspective projection on the same camera entity; in the plate view apply shake along the camera's right and up axes, scaled by `PLATE_VIEW_SHAKE_SCALE`, and keep the side view's world-axis shake (research R1, R8); keep every existing side-view test passing unchanged, in `src/presentation/camera.rs`

**Checkpoint**: All tests pass; the game starts in a still plate view, and a stored side view plays
exactly as before.

---

## Phase 3: User Story 1 - See the Pitch Come In from Behind the Plate (Priority: P1) - MVP

**Goal**: A still shot from low behind the plate: plate centered, batter in the left box, pitcher in
the distance, catcher not drawn, the pitch never hidden, and an unhit ball leaving the bottom of the
screen.

**Independent Test**: Play a round in the plate view with no hits needed: the plate is centered,
the windup and release read clearly, the ball can be seen the whole way in, the load and swing time as
before, and misses leave the bottom of the screen.

### Tests for User Story 1

- [X] T007 [P] [US1] Add pitch-shot tests per contracts/plate-view.md `Pitch shot` at 960x540, 1280x720, 1920x1080, 2560x1440, and 1024x768: plate centered and its corners and both batter's boxes in view; the pitcher in its set, windup, and release poses and the batter in its stance, every load pose, and every contact and follow-through pose in view; the pitch's ball in view and outside the meter zone from the release to the deepest contact depth, never covered by a nearer batter or bat part in the stance or a load pose; the ball drawn at least 50% larger at the deepest contact than at the release, in `src/presentation/plate_view.rs`
- [X] T008 [P] [US1] Add unhit-pitch tests per contracts/plate-view.md `Unhit pitch`: the ball's drawn height at most `MAX_BALL_SCREEN_FRACTION` from the release to `PLATE_VIEW_BALL_EXIT_DEPTH`, the eye never inside it, fully below the screen at the exit depth, hidden after it until the next pre-pitch pause, and spec 004's hold in the mitt unchanged in the side view, in `src/presentation/animation.rs`
- [X] T009 [P] [US1] Add tests that the catcher figure is hidden in the plate view and drawn in the side view, and switches at once when the view changes (data-model.md `Catcher visibility and the unhit ball`), in `src/presentation/figures.rs`

### Implementation for User Story 1

- [X] T010 [US1] Implement `pitch_shot()` from `PITCH_EYE`, `PITCH_LOOK_AT`, and `PITCH_FOV_DEG`, tuning the constants only within what T007 allows, and use it in place of the Phase 2 stand-in, in `src/presentation/plate_view.rs`
- [X] T011 [US1] Hide the catcher figure (body and mitt) while the plate view is chosen and show it in the side view (research R4), in `src/presentation/figures.rs`
- [X] T012 [US1] In the plate view, draw an unhit pitch on along its line past the glove depth to `PLATE_VIEW_BALL_EXIT_DEPTH`, then hide it until the next pre-pitch pause; keep the side view's hold in the mitt (research R4), in `src/presentation/animation.rs`
- [X] T013a [US1] Apply the owner's US1 browser-check feedback (research R14): `PLATE_VIEW_BALL_RADIUS` for a smaller ball and shadow in the plate view in `src/presentation/animation.rs`, `PITCH_EYE` closer in `src/presentation/plate_view.rs`, and flat ground layers, chalk, plate, and bases with a test in `src/presentation/stadium.rs`
- [X] T013 [US1] Record the US1 browser check (quickstart steps 1 to 3) in `tests/browser-smoke.md`

**Checkpoint**: The plate view is playable for every pitch; hits fly off from the still shot. The MVP.

---

## Phase 4: User Story 2 - Follow the Hit Out to Where It Lands (Priority: P1)

**Goal**: After a hit, the camera holds on the contact, rises and turns from home to follow the ball
to its landing, then eases back before the next windup; with reduced motion, one still raised shot.

**Independent Test**: Play a round with grounders, line drives, fly balls, fouls, a pop-up, and a home
run: the ball stays in view to its landing, the marker reads, and the camera is back behind the plate
before each windup; with reduced motion the view cuts instead of moving.

### Tests for User Story 2

- [X] T014 [P] [US2] Add tests that `HitFlightCue` (data-model.md `HitFlightCue.shown`, `HitFlightCue.landing_index`, `HitFlightCue.replay_start_step`) is published when a hit resolves with `shown` equal to the points the ball is drawn at and `landing_index` equal to `FlightDisplay.landing_index`, is absent for misses and no-swings, and is cleared at each pre-pitch pause, restart, and return to the title, in `src/app.rs`
- [X] T015 [P] [US2] Add follow tests per contracts/plate-view.md `Follow` for all 31 contact steps across at least 200 seeds at both 16:9 and 4:3, using the app's own cue for each hit: the pitch shot through the hold; the ball inside `FOLLOW_BAND` at every rule step to `replay_end_step`; the landing marker in view at `landing_index`; the eye never forward of `PITCH_EYE`'s depth or off the X = 0 plane; no rule step changing the eye, the view direction, or the field of view by more than a tenth of the move's summed change or more than `MAX_EYE_STEP`, `MAX_TURN_STEP_DEG`, or `MAX_FOV_STEP_DEG`; and a constructed vertical pop-up held in the band by the elevation cap, in `src/presentation/plate_view.rs`
- [X] T016 [P] [US2] Add return, reduced-motion, and purity tests per contracts/plate-view.md `Return`, `Reduced motion`, and `Pause, restart, switch`: the return begins at `replay_end_step` and ends within `RETURN_STEPS`, before the next windup's start for the longest flight in the sweep; `READY_DWELL_STEPS`, `RESULT_LINGER_STEPS`, and `FLIGHT_PLAYBACK_RATE` unchanged; with reduced motion one still pose containing every shown point and the landing marker at 16:9 and 4:3, cut back at the next pre-pitch pause; the same inputs give the same pose; after a restart or the title the pose is the pitch shot, in `src/presentation/plate_view.rs`
- [X] T017 [P] [US2] Run the golden round `spec_003_golden_round_is_unchanged` and spec 003's seeded replay test unchanged and confirm both pass in both views (SC-007); do not edit their expectations, in `tests/round_flow.rs`

### Implementation for User Story 2

- [X] T018 [US2] Publish `HitFlightCue` (data-model.md `HitFlightCue.shown`, `HitFlightCue.landing_index`, `HitFlightCue.replay_start_step`) from the hit's `FlightDisplay` when a hit resolves, and clear it at each pre-pitch pause, restart, and return to the title (research R5), in `src/app.rs`
- [X] T019 [US2] Implement the shot selection (data-model.md `PlateShot` and its transitions) and the follow: contact hold, eased rise to `FOLLOW_EYE`, lagged aim over `FOLLOW_AIM_LAG_POINTS` blended in from the pitch look-at, zoom by aim distance, and the elevation cap with field-of-view widening (research R5), in `src/presentation/plate_view.rs`
- [X] T020 [US2] Implement the return over `RETURN_STEPS` from `replay_end_step` (research R6) and the reduced-motion still shot from `REDUCED_MOTION_EYE`, fitted to the shown path and landing marker within `REDUCED_MOTION_FOV_RANGE` (research R7), in `src/presentation/plate_view.rs`
- [X] T021 [US2] Feed the plate view each frame from `RuleClock`, `FigureCues`, `FlightReplay`, `HitFlightCue`, the effective reduced-motion setting, and the viewport's aspect, in `src/presentation/camera.rs`
- [ ] T022 [US2] Record the US2 browser check (quickstart steps 4 and 5) in `tests/browser-smoke.md`

**Checkpoint**: Both P1 stories are done; every pitch and every hit reads from the plate view.

---

## Phase 5: User Story 3 - Switch Back to the Side View (Priority: P1)

**Goal**: A Camera row in Settings and the C key flip between the plate view and the unchanged side
view; the choice is saved.

**Independent Test**: Switch to the side view in Settings and play: the game looks and plays as before
this feature. Press C during a pitch to flip back. Reload: the choice is kept.

### Tests for User Story 3

- [X] T023 [P] [US3] Add settings-row tests per contracts/camera-setting.md `Settings row`: both row texts, the stepper flipping both ways, its place before "Camera shake", Restore defaults giving Plate view, and changing it from Settings opened while paused leaving the round state, pitch number, score, and rule clock unchanged, in `src/presentation/ui/settings.rs`
- [X] T024 [P] [US3] Add C key tests per contracts/camera-setting.md `The C key`: `ToggleCamera` on exactly the title, settings, in-round, paused, and results screens; a C press during a pitch records no swing and leaves the load unchanged; the action flips and saves `PlayerSettings.camera_view` (data-model.md), in `src/presentation/ui/input_map.rs`
- [X] T025 [P] [US3] Add tests that the title and pause controls lists include `C` - `Camera view` after the `V` line, in `src/presentation/ui/screens.rs`
- [X] T026 [P] [US3] Add tests that switching views during a follow gives the plate view follow pose for that step or the side view's pose for the current ball, each with the ball in view, and that the side view's pose for any ball state equals its pre-feature pose, in `src/presentation/camera.rs`

### Implementation for User Story 3

- [X] T027 [US3] Add the Camera stepper row before "Camera shake", with immediate apply, saving, and Restore defaults (contracts/camera-setting.md `Settings row`), in `src/presentation/ui/settings.rs`
- [X] T028 [US3] Add `UiAction::ToggleCamera` (data-model.md `UiAction::ToggleCamera`), map C to it on the shortcut screens, add C to `MAPPED_KEYS`, and handle it by setting `PlayerSettings.camera_view` (data-model.md) to its `next()` and saving, in `src/presentation/ui/input_map.rs`
- [X] T029 [US3] Add `C` - `Camera view` to the title and pause controls lists, in `src/presentation/ui/screens.rs`
- [ ] T030 [US3] Record the US3 browser check (quickstart steps 6 and 7) in Chrome, and repeat the C key and the Camera row in Firefox and Edge, since the C key is new player input (constitution: input validated on the target browsers), in `tests/browser-smoke.md`

**Checkpoint**: All three stories are complete.

---

## Phase 6: Polish and Release Gates

- [X] T031 Run the spec 002 theme audit grep and fix any literal under `src/presentation/ui/`
- [X] T032 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test`, and record the counts in `specs/005-plate-view-camera/quickstart.md`
- [X] T033 Measure `.wasm` and audio growth against the baseline and record it against the 2% budget in `specs/005-plate-view-camera/quickstart.md` (SC-008)
- [ ] T034 Extend `tests/t062-perf-console.js` so a `derby.settings` write whose `camera_view` changed counts as a switch, like a theme or size change; then run it, copied fresh from the repo, during a round in Retro Arcade on the desktop itself, once in each view, switching the camera with C and with the Settings row several times, and record frame rate, swing latency, and camera-switch time in `tests/browser-smoke.md` (SC-005, SC-006, SC-008)
- [ ] T035 Check the plate view in every theme at 960x540 and 2560x1440 and at every interface size: the plate, both batter's boxes, the batter, the pitcher, and the pitch clear of the scoreboard, the controls reminder, and the load gauge (FR-016, SC-001, quickstart step 8), and record it in `tests/browser-smoke.md`
- [ ] T036 Run the owner playtest for SC-009 (is the pitch as easy or easier to time from the plate view; does following the hit make it more exciting; does the replay speed need a retune in this view) and record it in `tests/browser-smoke.md`
- [ ] T037 Set the spec status to Complete after the gates pass in `specs/005-plate-view-camera/spec.md`

---

## Dependencies and Execution Order

### Phase Dependencies

- Setup (Phase 1) has no dependencies.
- Foundational (Phase 2) depends on Setup and blocks every story.
- US1 (Phase 3) depends only on Foundation. It is the MVP.
- US2 (Phase 4) depends on Foundation and on US1's `pitch_shot()` (T010), which the follow starts and
  ends at.
- US3 (Phase 5) depends only on Foundation; it can run alongside US1 and US2, since its files
  (`ui/settings.rs`, `ui/input_map.rs`, `ui/screens.rs`) are separate. T026 needs US2's follow (T019,
  T021).
- Polish depends on every story.

### Within Each Story

- Tests first; confirm they fail.
- Pose math before the systems that apply it; the app's cue (T018) before the camera reads it (T021).
- Each story ends with a recorded browser check.

### Parallel Opportunities

- T002 (`persistence.rs`) and T004 (`plate_view.rs`) together, then T003 and T005.
- In US1, T007, T008, and T009 together (three files); T011 and T012 alongside T010.
- In US2, T014 to T017 together; T018 (`app.rs`) alongside T019 and T020 (`plate_view.rs`).
- US3's tests T023 to T025 any time after Foundation, alongside US1 or US2.

### Parallel Example: User Story 2 Tests

```text
Task T014: HitFlightCue tests in src/app.rs
Task T015: Follow tests in src/presentation/plate_view.rs
Task T017: Golden round unchanged in tests/round_flow.rs
```

---

## Implementation Strategy

### MVP First (User Story 1)

1. Setup and Foundation: the stored choice, the pose type, and the view switch.
2. US1: the pitch shot, the hidden catcher, and the unhit ball's exit. Play it in the browser and time
   the load from behind the plate.

### Incremental Delivery

1. US1 + US2 (both P1): the plate view for every pitch and every hit.
2. US3 (P1, independent): the Settings row and the C key, so the owner can compare the views. It can
   land before US2 if the owner wants to compare early.
3. Polish gates.

### Notes

- Keep every camera value a named constant in `src/presentation/plate_view.rs`; tests read the same
  constants, and tuning changes only constants.
- Never change `src/game/`; the golden round must pass with unchanged expectations.
- The side view's code and tests in `src/presentation/camera.rs` stay as they are (FR-011).
- Commit after each task or logical group; record browser findings with browser, viewport, input
  method, theme, size, and result.
