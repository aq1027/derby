---

description: "Task list for spec 009, clearer pitches from the plate view"
---

# Tasks: Clearer Pitches from the Plate View

**Input**: Design documents from `/specs/009-plate-view-clarity/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: Included. The success criteria are mostly measured ones, and the `Rules the tests enforce` lists in
[contracts/](contracts/) hold them. Where a story has its own test tasks, write them first and confirm they fail. Elsewhere a
task writes its tests before its code.

**Organization**: Grouped by user story. Each story ends with a playtest and can be released on its own. US1 comes first, so
the owner judges the batter's new spot with the camera they know.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependency on an incomplete task)
- **[Story]**: User story label (US1–US3) for story-phase tasks
- Every task names its exact file path
- Every task leaves the project compiling and its tests passing, apart from tests written first and still waiting for their
  story. A task that changes a shared type or function updates every caller and test it breaks in the same task, even in files
  it does not name
- **No task edits `src/game/` or any recorded pitch, hit, flight or sample round value** (FR-021, SC-006)

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Confirm the starting point and pin today's camera before anything moves, so "High is exactly today's" can be
proven afterwards.

- [X] T001 Run `cargo test`, fmt, clippy and the wasm check on the unchanged code, `tests/round_flow.rs` included, and compare the counts with the baseline in `specs/009-plate-view-clarity/quickstart.md`. Correct the table if they differ (research R10)
- [X] T002 In `src/presentation/plate_view.rs`, add a test that hashes today's camera by `to_bits`: the pitch shot's eye, target and field of view at 16:9, 4:3 and a phone's shape, and every follow and return pose of the first 20 sweep seeds at the ideal contact step. Use the ideal step only, since US1 changes when very early hits are met. Record the value on the unchanged code (FR-007; contracts/camera-height.md `The view`)

**Checkpoint**: today's camera is pinned. T002's value may not be edited by any later task, except T028 if the owner picks a closer camera.

---

## Phase 2: Foundational (Blocking Prerequisites)

None. US1 needs only Phase 1, and the plumbing for the heights belongs to US2.

---

## Phase 3: User Story 1 - Inside strikes look like strikes (Priority: P1) 🎯 MVP

**Goal**: The batter stands about 9 inches further from the plate in a real-size box, with a clear two-ball gap to the strike
zone, and the bat still meets every pitch.

**Independent Test**: In Medium, with today's camera, inside-corner pitches pass with clear space beside the batter until they
cross the plate. Swings all over the zone still meet the ball, and hits go where they did before.

### Tests for User Story 1 ⚠️

> Write these first and confirm they fail.

- [X] T003 [P] [US1] In `src/presentation/plate_view.rs`, test the gap: through the stance and every load length in every mode, the nearest drawn point of the batter or bat is at least 2 ball widths on the screen from the zone's inside edge at 1280x720. Use the corners and edges of the real part sizes from `src/presentation/figures.rs`, not the rough capsules. In the same sweep, test that no strike touches the batter or bat before it crosses the plate, for every type and mode, and that Hard's inside balls pass closer to the batter than any strike without touching either (spec.md `Edge Cases`; contracts/batter-and-boxes.md; SC-001, SC-002)
- [X] T004 [P] [US1] In `src/presentation/stadium.rs`, test that both boxes are 1.27 × 1.91 with inside lines at x = ±0.45, mirrored, and that every corner of their chalk lies on the home dirt (contracts/batter-and-boxes.md `The boxes`; FR-002, FR-003)

### Implementation for User Story 1

- [X] T005 [US1] In `src/presentation/stadium.rs`, set the new box center, box size and dirt radius (data-model.md `Field`). Check that the plate view still frames both boxes and look at the dirt against the grass and foul lines in both views
- [X] T006 [US1] In `src/presentation/figures.rs`, move the batter and fix the reach together: the new `BATTER_SPINE_OFF_PITCH_LINE` and `NATURAL_STRIDE_MAX`, and `sweep_reach(y)` in place of `BAT_SWEEP_REACH`, used both in `batter_contact_pose` for how far around the bat goes and in `batter_reach_ahead` for how far ahead it meets the ball (data-model.md `Batter`, research R2; FR-001). The stance and load must not change with the pitch, as today (FR-006). Update the recorded hash in `a_middle_pitch_keeps_todays_contact_poses`, once, and say so in its comment. In the same task, update the checks this changes on purpose: in `src/presentation/figures.rs`, the longest wait on a middle Starter pitch (9 steps) and the earliest swing's bat angle, now set by the reach; in `src/presentation/animation.rs`, how far out front the contact flash shows; in `src/presentation/plate_view.rs`, batter poses on late swings against the screen's edge without the margin (research R4). Keep spec 008's bat-to-ball limits as they are: 0.05, 0.10 and 0.25 (contracts/batter-and-boxes.md; SC-003, FR-004, FR-005)
- [X] T007 [US1] Run `cargo test`, fmt, clippy, the wasm check and the Playwright smoke run. Confirm that T002's value and every recorded value in `src/game/` and `tests/round_flow.rs` pass unedited (SC-006). Take screenshots of the stance, an inside strike, and early, on-time and late contact on inner, outer, high and low pitches, plus a Hard pitch chased off the outside edge, in both views, and look for stretched or odd poses
- [X] T008 [US1] Owner playtest, steps 1–4 of `specs/009-plate-view-clarity/quickstart.md`. Record browser, device, viewport, input and result in `tests/browser-smoke.md`, plus any tuning asked for. If the owner moves the batter, update data-model.md, run T003's, T004's and T006's checks again, and if the gap falls short of SC-001, change that target in `specs/009-plate-view-clarity/spec.md` with the reason

**Checkpoint**: inside strikes have clear space, with today's camera. Releasable.

---

## Phase 4: User Story 2 - Pick how high the camera sits (Priority: P2)

**Goal**: High, Middle (the default) and Low, picked from the Camera row or with H, and remembered.

**Independent Test**: With no saved settings the camera sits at Middle. H and the Camera row step through the heights at once.
The lower the camera, the less a low strike seems to dive after the plate.

### Plumbing for User Story 2

- [X] T009 [US2] Add `CameraHeight` to `src/platform/persistence.rs` with its stored names, shown names, default and `next()`, not yet a field of the settings. Test each (data-model.md `CameraHeight`)
- [X] T010 [US2] In `src/presentation/plate_view.rs`, give `PlateViewInputs` and `pitch_shot` a height, and use it for the follow's start and the return. Replace `PITCH_EYE` and `PITCH_LOOK_AT` with values per height, with High's numbers for all three for now. Pass High from `src/presentation/camera.rs`, `src/presentation/pitch_view.rs`, `src/presentation/animation.rs` and `src/presentation/ui/hud.rs`. T002's value must not change (data-model.md `PlateViewInputs.height`)

### Tests for User Story 2 ⚠️

> Write these after T010 and confirm they fail with High's numbers everywhere, or pass only where High already does.

- [X] T011 [US2] In `src/presentation/plate_view.rs`, run every existing framing, blocking, follow, smoothness, return and reduced-motion check at all three heights, and T003's gap and touch checks too. Keep the sweeps fast enough to run every time (contracts/camera-height.md `Rules the tests enforce`; FR-011, FR-012, FR-014, SC-005)
- [X] T012 [US2] In `src/presentation/plate_view.rs`, test how far below the zone a low strike ends at the catcher's depth, over every type, mode and column: the least and average cuts at Middle and Low against High in SC-004
- [X] T013 [P] [US2] In `src/presentation/ui/hud.rs`, run the check that the callout is clear of the box, the ring and the meter at all three heights, in every theme and size. Add a check that the scoreboard and the pause button do not cover the waiting or loading batter, with the one accepted case in contracts/camera-height.md (FR-011, SC-005)

### Implementation for User Story 2

- [X] T014 [US2] In `src/presentation/plate_view.rs`, set Middle's and Low's eye and aim, and work out the rise from the eye's distance in place of `FOLLOW_RISE_STEPS` (data-model.md `CameraHeight`, research R4 and R6). T011–T013 pass, and T002's value still holds for High
- [X] T015 [US2] In `src/platform/persistence.rs`, add `camera_height` to `PlayerSettings` as version 6, with its reading rules. Write the tests first: round trips, versions 1 to 5 with every field kept, a real v0.2.0 value, a stray or unknown height, versions 0 and 7, and restore defaults (data-model.md `PlayerSettings.camera_height`, `PlayerSettings.schema_version`; contracts/camera-height.md `Storage: version 6`; FR-010)
- [X] T016 [US2] In `src/presentation/camera.rs` and `src/presentation/pitch_view.rs`, use the saved height: the plate view moves on the next frame, and the path line faces the chosen eye and is rebuilt when the height changes (data-model.md `PlateViewInputs.height`, data-model.md `ReviewPath.built_for`). Test a change while paused, during a pitch and during a hit: the round's state, swing count, score and clock stay the same, and the ball stays in view. Test that the side view ignores the height (FR-009, FR-013, FR-022, SC-007)
- [X] T017 [US2] In `src/presentation/ui/settings.rs`, make the Camera row step through its four choices. Write the tests first: the four texts, both directions, wrapping, the height kept in the side view, the same rows and focus order as today, and the longest text fitting its control in every theme and size, on a phone's screen too (data-model.md `PlayerSettings`; contracts/camera-height.md `Settings: the Camera row`; FR-008)
- [X] T018 [US2] In `src/presentation/ui/input_map.rs`, add H and its action. Write the tests first: every screen in both views, nothing in the side view, nothing while loading, saved as a setting, no swing and no load when pressed during a windup, pitch, held load or hit, and C, V, M and R unchanged (contracts/camera-height.md `The H key`; FR-015, FR-015a)
- [X] T019 [US2] In `src/presentation/ui/screens.rs`, add `H` - `Camera height` after the C line in the title and pause lists, leaving the touch lists alone. Test that the title and pause menus fit at 960x540 in every theme and size, using `assert_menu_fits` from `src/presentation/ui/layout_support.rs` (FR-015a)
- [X] T020 [US2] In `tests/e2e/smoke.spec.js`, keep the version 5 value in `letPitchesGo` as the update case and check that the saved difficulty and other choices survive with the height at `middle`. Add screenshots of a pitch let go at each height, set through version 6 settings, and fail on any console error. Look at the phone and desktop screenshots for overlaps, and at whether the ball stands out against the pitcher from the release on at Middle and Low (spec.md `Edge Cases`)
- [X] T021 [US2] Run the gates as in T007, with T002's value unedited. Note any tuning in `specs/009-plate-view-clarity/research.md`
- [X] T022 [US2] Owner playtest, steps 5–10 of `specs/009-plate-view-clarity/quickstart.md`, on desktop and a phone, recorded in `tests/browser-smoke.md`. If the owner changes Middle or Low, update data-model.md and run T011–T013 again, and if a low strike's cut falls short of SC-004, change that target in `specs/009-plate-view-clarity/spec.md` with the reason (FR-007)

**Checkpoint**: three heights work, Middle is the default, and High is exactly today's camera. Releasable.

---

## Phase 5: User Story 3 - End the pitch at the catcher, then decide on a closer camera (Priority: P3)

**Goal**: An unhit ball stays solid to the catcher, then disappears. The owner then decides whether a closer camera is still
wanted.

**Independent Test**: Let pitches go: each ball disappears at the catcher and never flies on toward the camera. Swing late: the
ball is there for the bat to meet.

### Tests for User Story 3 ⚠️

- [X] T023 [US3] In `src/presentation/animation.rs`, replace `an_unhit_pitch_stays_small_enough_and_leaves_the_bottom_of_the_screen` and `in_the_plate_view_a_missed_pitch_flies_on_then_hides_until_the_next_pause` with contracts/end-of-pitch.md's rules: over every type, mode, strike and outside place, drawn at full strength at every step before the glove and hidden from there until the next pre-pitch pause, for a miss and a pitch let go, with reduced motion too; never over a quarter of the screen tall at any height; and the deepest contact of every pitch in front of the glove. Keep a check that the side view still rests the ball in the mitt. Confirm they fail (FR-018, FR-019, SC-010a)

### Implementation for User Story 3

- [X] T024 [US3] In `src/presentation/plate_view.rs`, end the unhit ball at the glove by changing `PLATE_VIEW_BALL_EXIT_DEPTH`, and update the comments there and on `plate_view_unhit_ball` in `src/presentation/animation.rs` (data-model.md `Unhit ball`, research R8). The laces go with the ball; the review's box, ring and line still show
- [X] T025 [US3] Run the gates as in T007, with T002's value in `src/presentation/plate_view.rs` unedited
- [X] T026 [US3] Owner playtest, steps 11–15 of `specs/009-plate-view-clarity/quickstart.md`, with everything so far in place, recorded in `tests/browser-smoke.md` (SC-008, SC-009). Show the owner the drift numbers in research R9 and ask whether a closer camera is still wanted. Record the answer there too (FR-016, FR-020, SC-010)

**Checkpoint**: the pitch ends at the catcher, and the closer camera is decided. Releasable.

### Only if the owner still wants a closer camera

> Skip T027–T029 and mark them `skipped` if the answer in T026 is no.

- [X] T027 [US3] In a throwaway copy outside the repository, take the moments listed in contracts/end-of-pitch.md at 17, 15 and 13 feet, at the owner's height, and show them side by side with the drift numbers and the checks each distance does not pass yet. Record the owner's choice in `tests/browser-smoke.md` (FR-016)
- [X] T028 [US3] **Skipped: the owner kept 17 feet (T027).** If a closer distance was picked, set the eye's depth and the angle of view for all three heights in `src/presentation/plate_view.rs`, and lengthen the rise and the return until every check in contracts/camera-height.md passes at each height. T002's value then changes by the owner's choice: record the new one and say why in its comment (FR-017, research R9)
- [X] T029 [US3] **Skipped: the owner kept 17 feet (T027).** If a closer distance was picked, run the gates as in T007 and have the owner play again, recorded in `tests/browser-smoke.md`

---

## Phase 6: Polish & Cross-Cutting Concerns

- [X] T030 [P] Add short "changed by spec 009" notes, pointing to `specs/009-plate-view-clarity/contracts/`, in `specs/004-player-models/contracts/figures.md`, `specs/004-player-models/contracts/contact-display.md` (the bat's reach and the longest wait), `specs/005-plate-view-camera/contracts/plate-view.md`, `specs/005-plate-view-camera/contracts/camera-setting.md`, `specs/005-plate-view-camera/spec.md` (FR-002a and FR-011), `specs/008-pitch-variety/contracts/pitch-view.md` and `specs/008-pitch-variety/contracts/round-and-modes.md`
- [X] T031 Run the release gates in `specs/009-plate-view-clarity/quickstart.md`: fmt, clippy, `cargo test`, the wasm check, Playwright, frame rate on a computer and a phone, and `.wasm` growth against the budget. Record the results there (SC-011)
- [X] T032 Check every theme, reduced motion, the side view and pausing in the middle of a pitch, at each height, on desktop and an emulated phone. Record it in `tests/browser-smoke.md`
- [x] T033 Set the status in `specs/009-plate-view-clarity/spec.md` to Complete, with any accepted exceptions, and tick every task in this file

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: none. T002 must run on the unchanged code.
- **US1 (Phase 3)**: after Phase 1.
- **US2 (Phase 4)**: after Phase 1 in code, except that T011 also runs T003's checks. Built after US1 so the owner judges one
  change at a time.
- **US3 (Phase 5)**: T023–T025 need only Phase 1, except that the size check covers US2's heights. T026 needs US1 and US2.
- **Polish (Phase 6)**: after the stories you ship.

### Within Each User Story

- US1: T003 and T004 → T005 → T006 → T007 → T008. T005 comes before T006 so the batter's feet are never outside the box.
- US2: T009 → T010 → T011–T013 → T014 → T015 → T016 → T017, T018 and T019 → T020 → T021 → T022. Middle goes live in T016.
- US3: T023 → T024 → T025 → T026. Then T027 → T028 → T029, only if wanted.

### Parallel Opportunities

- T003 and T004 (different files).
- T013 beside T011 and T012.
- T017, T018 and T019 are in different files once T015 is done. T018's action must exist before T019's line means anything.
- T030 beside T031 and T032.

---

## Parallel Example: User Story 1

```text
Task: "T003 [US1] gap and touch tests in src/presentation/plate_view.rs"
Task: "T004 [US1] box and dirt tests in src/presentation/stadium.rs"
```

## Parallel Example: User Story 2

```text
Task: "T011, then T012 [US2] view checks at each height in src/presentation/plate_view.rs"
Task: "T013 [US2] callout checks at each height in src/presentation/ui/hud.rs"
```

User Story 3 has no parallel tasks: each one builds on the last.

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Phase 1: confirm the baseline and pin today's camera.
2. Phase 3: the boxes, then the batter and the reach. Stop and playtest.

### Incremental Delivery

1. US1 → inside strikes look like strikes. Playtest.
2. US2 → three heights, Middle the default. Playtest.
3. US3 → the pitch ends at the catcher. Playtest, and decide on the closer camera.
4. Polish → gates, the last checks, Complete.
