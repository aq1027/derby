---

description: "Task list for spec 003, hitting model and ball flight"
---

# Tasks: Hitting Model and Ball Flight

**Input**: Design documents from `/specs/003-hitting-model/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: Included. The constitution requires focused tests for every deterministic rule change, and
the success criteria SC-001 to SC-008 are defined as seeded tests in
[contracts/hitting-model.md](contracts/hitting-model.md). Write each story's tests first and confirm
they fail.

**Organization**: Tasks are grouped by user story so each story can be implemented, tested, and
played on its own.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependency on an incomplete task)
- **[Story]**: User story label (US1-US4) for story-phase tasks
- Every task names its exact file path

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Baseline measurements and the new rule module.

- [X] T001 Run the release build and `cargo test` on `main`'s tip, and record the baseline `.wasm` size, audio bytes, and test count in `specs/003-hitting-model/quickstart.md` (SC-010)
- [X] T002 Create `src/game/hitting.rs` with a module doc comment and the named tuning constants from contracts/hitting-model.md (starting values, one-line comment each), and export it from `src/game/mod.rs`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Seeded randomness, the widened swing message and result shapes, and the right-handed
batter. After this phase the game plays exactly as before, apart from the batter's side.

**⚠️ CRITICAL**: No user story work can begin until this phase is complete.

- [X] T003 [P] Add tests for `HitRng`: the same `(seed, pitch_number)` gives the same draws, different pitch numbers give independent streams, uniform draws stay in [0, 1), and normal draws have mean near 0 and deviation near 1 over 10,000 samples, in `src/game/hitting.rs`
- [X] T004 Implement `HitRng` (SplitMix64, `for_pitch(seed, pitch_number)`, `uniform()`, `normal()` by Box-Muller) per research R4 in `src/game/hitting.rs`
- [X] T005 [P] Add tests that a new `RoundSeed` is chosen on start and on restart, that two rounds in one session get different seeds, and that a test can set the seed, in `src/app.rs`
- [X] T006 Add `RoundSeed` (data-model.md `RoundSeed.0`) to `GameplaySession`, chosen in `apply_start_round_requests` and `apply_restart_requests` from `bevy::platform::time::Instant` elapsed time mixed with a session round counter, with a test hook to fix it, in `src/app.rs`
- [X] T007 Add `load_started_step: Option<u64>` to `SwingRequested` (data-model.md `SwingRequested.load_started_step`, including its validation rule), set it to `None` at every existing sender, in `src/game/mod.rs`, `src/presentation/input.rs`, `src/app.rs`, and `tests/round_flow.rs`
- [X] T008 Add `Contact` (data-model.md `Contact.offset`, `Contact.quality`, `Contact.in_ideal_band`, `Contact.forced_foul`) with a constructor from the contact step and window, plus unit tests for the window start, the ideal step, and both edges, in `src/game/hitting.rs`
- [X] T009 Add `HitType`, `FieldZone`, `LoadTiming`, and `Launch` types (data-model.md `HitType`, `FieldZone`, `LoadState`/`LoadTiming`, `Launch.*`) and widen `SwingResult` with the fields in data-model.md `SwingResult` (filled with today's values for now), keeping its invariants, in `src/game/swing.rs` and `src/game/hitting.rs`
- [X] T010 Widen `SwingLogEntry` with data-model.md `SwingLogEntry` fields (`hit_type`, `zone`, `load_timing`, `sweet_spot`, `landing`), copied from `SwingResult`, and update its tests, in `src/app.rs`
- [X] T011 [P] Move the batter to the right-handed (+X) batter's box per research R1, and update the camera test that checks the batter is in view, in `src/presentation/stadium.rs` and `src/presentation/camera.rs`

**Checkpoint**: All tests pass; the game plays as before with the batter in the other box.

---

## Phase 3: User Story 1 - Hits Go Where the Timing Sends Them (Priority: P1) - MVP

**Goal**: Timing sets a continuous spray direction from the left-field line (early) to the
right-field line (late); fair or foul is judged where the ball lands.

**Independent Test**: Swing across the window; landing spots move from left field to right field and
reach all five zones; window-start contact is always foul.

### Tests for User Story 1

- [X] T012 [P] [US1] Add seeded tests for SC-001 (mean landing spray falls monotonically over 31 offsets × 20 seeds; each zone ≥ 10% of fair hits over 100 evenly timed swings) and the forced-foul rule over 50 seeds, in `src/game/hitting.rs`
- [X] T013 [P] [US1] Add fair-and-foul tests with constructed flights: a landing exactly on ±45° is fair (data-model.md `Flight.fair`), zone boundaries follow data-model.md `FieldZone`, and a fence crossing is judged at the crossing, in `src/game/ball_flight.rs`

### Implementation for User Story 1

- [X] T014 [US1] Implement the spray angle and its jitter, and the forced-foul spray for window-start contact (research R2; data-model.md `Launch.spray_deg`), in `src/game/hitting.rs`
- [X] T015 [US1] Launch the flight along the spray angle (positive toward +X, left field) instead of the fixed per-class lateral values, keeping today's speeds and vertical angles for now, in `src/game/swing.rs`
- [X] T016 [US1] Record the landing point and its spray angle, judge fair or foul there (or at the fence crossing), and assign the `FieldZone` (data-model.md `Flight.landing`, `Flight.landing_spray_deg`, `Flight.fair`), in `src/game/ball_flight.rs`
- [X] T017 [US1] Make `Outcome::Foul` cover balls that land foul as well as window-start contact, with zero points (data-model.md `SwingResult` invariants), in `src/app.rs`
- [X] T018 [US1] Replace spec 001 hit-value assertions with direction-based ones that keep each test's intent (an ideal swing scores, a miss scores zero, an expired pitch is a no-swing), in `src/game/swing.rs` and `tests/round_flow.rs`
- [X] T019 [P] [US1] Add a landing marker at `SwingLogEntry.landing`, themed from existing roles, shown from first landing until the next pitch and hidden for a miss or no-swing (contracts/hit-readout.md, single shape for now), in `src/presentation/animation.rs`
- [X] T020 [P] [US1] Extend the camera test so landings at ±45° and 325 feet stay in view (research R8), in `src/presentation/camera.rs`
- [X] T021 [US1] Record the US1 browser check (quickstart steps 1-3, direction only) in `tests/browser-smoke.md`

**Checkpoint**: Hits spread across the field by timing; the MVP.

---

## Phase 4: User Story 2 - Grounders, Line Drives, Fly Balls, and Pop-ups (Priority: P1)

**Goal**: Contact quality sets exit speed and a launch angle drawn around a mean; the ball flies with
drag and spin, curves, and grounders bounce and roll to a stop.

**Independent Test**: Over several rounds every hit type appears, cleaner contact gives more line
drives and long fly balls, and some balls visibly curve.

### Tests for User Story 2

- [X] T022 [P] [US2] Add flight physics tests: drag shortens a no-spin flight compared with gravity alone, backspin lengthens a fly ball, sidespin curves toward its side, every flight ends within 2,000 steps and 600 feet over 1,000 seeded swings, a ball reaching the fence below 8 feet stops there at 325 feet, a home run hooking foul after the fence stays a home run, and the path's first ground contact equals `Flight.landing` so the ball on screen lands where it was scored (SC-011, FR-013), in `src/game/ball_flight.rs`
- [X] T023 [P] [US2] Add grounder tests: bounces lose height and speed, the ball comes to rest, and every grounder's scored distance is at most 180 feet over 500 seeded swings (data-model.md `Flight.scored_distance`), in `src/game/ball_flight.rs`
- [X] T024 [P] [US2] Add seeded tests for SC-002 (hit mix over 200 unloaded swings for now; load mix added in US3), SC-004 (ideal-band points ≥ 2× outer-quarter; ≥ 90% of ideal-band swings fair), and SC-008 (≥ 10% of line-side flies and liners curve ≥ one ball-width per second; no reversal or jitter), in `src/game/hitting.rs`
- [X] T025 [P] [US2] Add the SC-003 replay test: a scripted ten-pitch round played twice from one fixed seed gives equal swing logs, scores, and flight paths, in `tests/round_flow.rs`

### Implementation for User Story 2

- [X] T026 [US2] Implement exit speed and launch angle from contact quality for unloaded swings (research R3; data-model.md `Launch.exit_speed`, `Launch.launch_deg` clamps), in `src/game/hitting.rs`
- [X] T027 [US2] Implement launch spin (backspin from launch angle, signed sidespin from spray angle, jitter) per research R5 (data-model.md `Launch.backspin_rpm`, `Launch.sidespin_rpm`), in `src/game/hitting.rs`
- [X] T028 [US2] Add drag, spin force with decay, and the fence wall to `BallFlight::advance`, keeping the 120 Hz step and the path output, in `src/game/ball_flight.rs`
- [X] T029 [US2] Add grounder bounce, roll, and the 180-foot stop, and score carry to first landing for other hit types (data-model.md `Flight` state transitions), in `src/game/ball_flight.rs`
- [X] T030 [US2] Classify `HitType` from launch angle and wire `SwingResult::resolve` to `Contact` → `launch` → flight → classification with the pitch's `HitRng` from the round seed (contracts/hitting-model.md inputs and outputs), in `src/game/swing.rs` and `src/app.rs`
- [X] T031 [US2] Give the landing marker a shape per hit type (ring, dash, dot at the rest point, X for foul) per contracts/hit-readout.md, in `src/presentation/animation.rs`
- [X] T032 [US2] Add an ignored `report_distribution` test that prints zone, hit-type, distance, and home-run tables for the current constants (quickstart), and tune the starting constants until T012, T022-T024 pass, in `src/game/hitting.rs`
- [X] T033 [US2] Record the US2 browser check (every hit type seen, a curving line-side fly, grounders stopping short) in `tests/browser-smoke.md`

**Checkpoint**: Both P1 stories done; hitting is varied and readable without load.

---

## Phase 4b: US2 Playtest Revision - Perfect Band and Ideal Power

**Goal**: The playtest found a dead zone in the ideal band (0% home runs at ±4 to ±6) and only
centered home runs. A perfect band at the center is almost always a home run; the rest of the ideal
band keeps strong power, so slightly early or late ideal swings can leave the park to the gaps
(spec FR-027 to FR-029, SC-007 revised, SC-012; research R14).

**Independent Test**: Swings in the perfect band nearly always homer; other ideal swings often do,
toward left-center and right-center; the meter shows the perfect band and labels it.

- [X] T058 [US2] Record the playtest clarification and update spec.md (FR-027 to FR-029, SC-007, SC-012), research R14, data-model.md `Contact`, contracts/hitting-model.md, and contracts/hit-readout.md, in `specs/003-hitting-model/`
- [X] T059 [P] [US2] Add `Contact` tests for `power` and `in_perfect_band` at offsets 0, ±2, ±3, ±6, ±7, and ±15 (data-model.md `Contact`), in `src/game/hitting.rs`
- [X] T060 [P] [US2] Add seeded SC-012 tests (perfect-band home-run rate, other ideal-band rate, gap home runs) and a per-offset table in `report_distribution`, in `src/game/hitting.rs`
- [X] T061 [US2] Add `Contact.power` and `Contact.in_perfect_band`, the perfect-band launch, and use `power` for exit speed and launch spread (research R14), in `src/game/hitting.rs`
- [X] T062 [US2] Retune the R14 constants until T012, T022-T024, and T060 pass, in `src/game/hitting.rs`
- [X] T063 [P] [US2] Draw the perfect band inside the meter's ideal band and label perfect-band swings `Perfect`, with tests, per contracts/hit-readout.md, in `src/presentation/ui/hud.rs`
- [X] T064 [US2] Record the revision's browser check (perfect swings homer, gap homers on slightly early and late ideal swings, the meter's perfect band in all four themes) in `tests/browser-smoke.md`

**Checkpoint**: Ideal swings feel rewarded; perfect swings nearly always leave the park.

---

## Phase 5: User Story 3 - Time the Load for Power (Priority: P2)

**Goal**: A held load control with its own timeline adds power or risk; a full load on an ideal swing
is a sweet spot with its own sound, flash, and badge.

**Independent Test**: Loaded rounds hit farther with a wider spread than unloaded rounds; a well-timed
load and swing gives the sweet spot.

### Tests for User Story 3

- [ ] T034 [P] [US3] Add `LoadState` tests at every boundary of data-model.md `LoadState` (held 0, 1, 41, 42, 77, 78, 126 steps; load later than the swing; power and quality values) and the `LoadTiming` mapping, in `src/game/hitting.rs`
- [ ] T035 [P] [US3] Add input tests per contracts/load-input.md: Shift or right button press records the step; release clears it; pause, title, and pitch resolution clear it; key repeat never restarts it; load and swing on the same step give an unloaded swing; a held load through the window gives a no-swing, in `src/presentation/input.rs`
- [ ] T036 [P] [US3] Add seeded tests for SC-005 (full-load well-timed distance ≥ 1.15× unloaded; mistimed-load grounder+pop-up rate ≥ 1.5× unloaded), SC-006 (sweet spots have the longest mean distance and ≥ 90% are fair liners or fly balls), SC-007 (home runs per round: all sweet spot 6-10, ideal unloaded evenly across the band 3-7, mistimed load between, over 200 seeded rounds each; revised in Phase 4b), and extend SC-002's mix to mixed load, in `src/game/hitting.rs`

### Implementation for User Story 3

- [ ] T037 [US3] Implement `LoadState::at(swing_step, load_started_step)` and its power and quality (data-model.md `LoadState`, `SwingRequested.load_started_step` validation), in `src/game/hitting.rs`
- [ ] T038 [US3] Apply load power and quality to exit speed and launch angle, and implement the sweet spot (data-model.md `Launch.sweet_spot`; research R6), then retune until T036 passes, in `src/game/hitting.rs`
- [ ] T039 [US3] Track the load control (Shift either side, right mouse button) on the rule clock and attach `load_started_step` to swings, clearing it on release, pause, title, and pitch resolution (contracts/load-input.md lifecycle), in `src/presentation/input.rs`
- [ ] T040 [P] [US3] Cancel the browser `contextmenu` event on the game canvas (research R7), in `web/index.html`
- [ ] T041 [P] [US3] Build the load gauge (Building, Full, Stale phases with text and pattern, bottom-center zone, existing roles, sizes as named constants) per contracts/load-input.md, in `src/presentation/ui/hud.rs` and `src/presentation/theme.rs`
- [ ] T042 [P] [US3] Synthesize the original `sweet_spot.wav` (mono, 16-bit PCM, 22,050 Hz, at most 30 KB; research R9), add it to the sound cues and loader, and record its provenance, in `assets/audio/sweet_spot.wav`, `assets/README.md`, `src/presentation/animation.rs`, and `src/app.rs`
- [ ] T043 [US3] Play the sweet-spot sound instead of contact, and show the 1.6× larger, 50% longer flash unless reduced motion is on (contracts/hit-readout.md sweet-spot effects), in `src/presentation/animation.rs`
- [ ] T044 [US3] Record the US3 browser check (quickstart steps 4-8) in `tests/browser-smoke.md`

**Checkpoint**: The timed load and sweet spot work end to end.

---

## Phase 6: User Story 4 - Read Every Hit (Priority: P3)

**Goal**: The callout, timing meter, and results table name the hit type, zone, and load timing, and
mark sweet spots, in every theme.

**Independent Test**: One of each hit type shows the right callout and results row in all four
themes.

### Tests for User Story 4

- [ ] T045 [P] [US4] Add callout tests for every row of contracts/hit-readout.md Callout (fair, home run, foul, miss, no swing, sweet-spot badge) and the meter's load label, in `src/presentation/ui/hud.rs`
- [ ] T046 [P] [US4] Add results-table tests: seven headers, a row per pitch with hit type, direction, load (`Full*` for a sweet spot), distance, and points, in `src/presentation/ui/screens.rs`

### Implementation for User Story 4

- [ ] T047 [US4] Set the callout headline by hit type and the detail line to zone, distance, and points, including the TV Broadcast banner, per contracts/hit-readout.md, in `src/presentation/ui/hud.rs`
- [ ] T048 [US4] Add the `SWEET SPOT` text badge on the accent surface and the `Load: …` label on the meter's label row, in `src/presentation/ui/hud.rs`
- [ ] T049 [US4] Widen the results table to seven columns with the widths in contracts/hit-readout.md as named constants, in `src/presentation/ui/screens.rs` and `src/presentation/theme.rs`
- [ ] T050 [US4] Record the US4 browser check (each hit type's callout and results row in all four themes; quickstart step 9 at 960x540) in `tests/browser-smoke.md`

**Checkpoint**: All four stories complete.

---

## Phase 7: Polish and Release Gates

- [ ] T051 Remove leftover per-timing-class launch tables and any now-unused helpers in `src/game/swing.rs`
- [ ] T052 Run the spec 002 theme audit grep and fix any literal under `src/presentation/ui/`
- [ ] T053 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test`, and record the counts in `specs/003-hitting-model/quickstart.md`
- [ ] T054 Measure `.wasm` and audio growth against the T001 baseline and record it against the 2% budget in `specs/003-hitting-model/quickstart.md` (SC-010)
- [ ] T055 Run `tests/t062-perf-console.js` during a round in Retro Arcade on the desktop itself and record frame rate and swing latency in `tests/browser-smoke.md` (SC-010)
- [ ] T056 Run a short playtest for SC-009 (do hits feel more varied; can players say where early and late swings go) and record it in `tests/browser-smoke.md`
- [ ] T057 Set the spec status to Complete after the gates pass in `specs/003-hitting-model/spec.md`

---

## Dependencies and Execution Order

### Phase Dependencies

- Setup (Phase 1) has no dependencies.
- Foundational (Phase 2) depends on Setup and blocks every story.
- US1 (Phase 3) depends only on Foundation. It is the MVP.
- US2 (Phase 4) depends on US1: it replaces the launch speed and angle that US1 left as today's
  values, and shares `hitting.rs`, `ball_flight.rs`, and `swing.rs`.
- Phase 4b (playtest revision) depends on US2 and comes before US3, whose load tuning builds on it.
- US3 (Phase 5) depends on US2 (load changes the launch model US2 builds). T040-T042 touch other files
  and can start any time after Foundation.
- US4 (Phase 6) depends on US1 for zones and on US3 for load timing; its table and callout work can
  start after US2 with the load column showing "None".
- Polish depends on every story.

### Within Each Story

- Tests first; confirm they fail.
- Rule types and launch math before the flight, and the flight before classification and display.
- Each story ends with a recorded browser check.

### Parallel Opportunities

- T003 and T005 (different files), then T011 alongside T006-T010.
- In US1, T012 and T013 together; T019 and T020 alongside the rule work.
- In US2, T022-T025 together.
- In US3, T034-T036 together; T040, T041, and T042 in parallel with T037-T039.
- In US4, T045 and T046 together.

### Parallel Example: User Story 2 Tests

```text
Task T022: Flight physics tests in src/game/ball_flight.rs
Task T024: Hit mix, timing, and curve tests in src/game/hitting.rs
Task T025: Seeded replay test in tests/round_flow.rs
```

### Parallel Example: User Story 3 Side Work

```text
Task T040: Cancel contextmenu in web/index.html
Task T041: Load gauge in src/presentation/ui/hud.rs
Task T042: Sweet-spot sound in assets/audio/sweet_spot.wav
```

---

## Implementation Strategy

### MVP First (User Story 1)

1. Setup and Foundation: seeded randomness, widened types, batter in the right-handed box.
2. US1: hits spread across the field by timing, with a landing marker. Play it in the browser.

### Incremental Delivery

1. US1 + US2 (both P1): varied, realistic hits without load. This is the minimum release.
2. US3: the timed load and sweet spot.
3. US4: full readouts in the callout, meter, and results table.
4. Polish gates.

### Notes

- Keep every tuning number in `src/game/hitting.rs`; tests read the same constants.
- Never read wall-clock time in `src/game/`; only the app layer chooses the round seed.
- Commit after each task or logical group; record browser findings with browser, viewport, input
  method, theme, size, and result.
