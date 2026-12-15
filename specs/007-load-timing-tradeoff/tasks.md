---

description: "Task list for spec 007, load timing tradeoff"
---

# Tasks: Load Timing Tradeoff

**Input**: Design documents from `/specs/007-load-timing-tradeoff/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: Included. The constitution requires focused tests for rule changes, and the
`Rules the tests enforce` table in [contracts/load-model.md](contracts/load-model.md) binds SC-001 to
SC-006. Write each story's tests first and confirm they fail.

**Organization**: Grouped by user story, so each story can be built, tested and played on its own. US1
(the rules) is the MVP: with only it built, the meter already shows the new words through the
foundational rename.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependency on an incomplete task)
- **[Story]**: User story label (US1–US3) for story-phase tasks
- Every task names its exact file path

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Pin today's results before any rule changes, so FR-005 and FR-009 can be proven
afterwards.

- [X] T001 Add the pinning test `unloaded_and_full_load_results_are_pinned` to `src/game/hitting.rs`. It resolves 31 offsets (−15 to +15) × 50 seeds with no load, and again with a load held exactly 60 steps (today's `Full`), then hashes each `SwingResult`'s launch, distance, points and timing class with FNV-1a, as `tests/round_flow.rs` does. Hash the launch field by field (spray, angle, exit speed, both spins by `to_bits`, and the sweet-spot flag), not its `{:?}` text, so T006's new `crush` field cannot change the hash. Run it on the unchanged code and record the two hashes as constants. It must pass now (research R5, contracts/load-model.md `Unloaded unchanged`, `Perfect unchanged`)
- [X] T002 [P] Re-check the baseline in `specs/007-load-timing-tradeoff/quickstart.md`: the release `.wasm` size from `trunk build --release` and the `cargo test` counts on this branch. Correct the table if they differ

**Checkpoint**: two pinned hashes, one for no load and one for today's full load, taken from the unchanged code.

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: The new load types and parts, renamed through every caller, with behaviour still equal to
today for no load and a perfect load. Every story builds on these names.

**⚠️ CRITICAL**: No user story work can begin until this phase is complete.

- [X] T003 Replace `LoadState` with `None | Tap { fraction } | Perfect | Over` in `src/game/hitting.rs`. Add `LOAD_PERFECT_FROM_STEPS` and `LOAD_OVER_FROM_STEPS`. Rewrite `from_held`, `power()` (Tap = `TAP_POWER`), `timing()`, and add `extra_ideal_steps()`. Remove `LOAD_FULL_STEPS`, `LOAD_HOLD_STEPS`, `LOAD_FADE_STEPS` and `LOAD_STALE_POWER_DROP`. Covers data-model.md `LoadState` (variants, conditions, power) and data-model.md `Tuning constants` (`LOAD_PERFECT_FROM_STEPS`, `LOAD_OVER_FROM_STEPS`, `TAP_POWER`, `TAP_EXTRA_IDEAL_STEPS`)
- [X] T004 Replace `LoadTiming` with `None | Tap | Perfect | Over | Crush` in `src/game/hitting.rs`. Keep the `None` name (research R6) and follow data-model.md `LoadTiming` (variants, when each applies)
- [X] T005 Give `Contact::new` an `extra_ideal_steps` argument in `src/game/hitting.rs`. It widens `in_ideal_band` and the power curve's ideal edge only, and leaves `in_perfect_band`, `quality`, `forced_foul` and `offset` alone (data-model.md `Contact.in_ideal_band`, `Contact.power`). Pass `load.extra_ideal_steps()` from `resolve_contact` in `src/game/swing.rs`, and `0` in every existing test caller
- [X] T006 Add `crush: bool` to `Launch` in `src/game/hitting.rs` (constructor, accessor, `Launch::NONE`), and raise `EXIT_SPEED_MAX` to 185 (data-model.md `Launch.crush`, data-model.md `Tuning constants` `EXIT_SPEED_MAX`). Make `SwingResult::load_timing()` in `src/game/swing.rs` return `LoadTiming::Crush` when `launch.crush()`
- [X] T007 Update `is_sweet_spot`, `exit_speed` and `launch_deg` in `src/game/hitting.rs` so that `Perfect` takes exactly today's `Full` path and `None` takes today's unloaded path. Until US1, Tap and Over fall back to the unloaded and full-load paths. Remove the load-quality spread (`LAUNCH_SD_MISLOAD_DEG`, `quality()`), which only `Building` and `Stale` used. T001's pinned hashes must still pass
- [X] T008 [P] Rename the load stages in `src/presentation/figures.rs` `batter_load_pose`: Tap blends stance→coil by `fraction`, Perfect and Over hold the coil. Remove the stale sag keys and `STALE_SAG_AT_ONSET`, and update the figure tests (contracts/load-feedback.md `Batter pose`)
- [X] T009 [P] Rename `LoadGaugePhase` to `Tap | Perfect | Over` in `src/presentation/ui/hud.rs`, with words TAP, PERFECT, OVER and tones Muted, Accent, Primary. Make `LoadGaugeReading::after` compile against the new `LoadState`, keeping today's fill rule for now (US2 replaces it). Update the hud tests that name old phases or timings
- [X] T010 [P] Update `load_timing_text` in `src/presentation/ui/mod.rs` to None, Tap, Perfect, Over, Crush, and fix the old `LoadTiming` names in the tests of `src/presentation/ui/screens.rs`, `src/presentation/ui/hud.rs`, `src/presentation/plate_view.rs`, `src/presentation/input.rs` and `src/app.rs` (Full → Perfect)
- [X] T011 Rewrite the spec 003 load tests in `src/game/hitting.rs` that assumed Building, Full or Stale (`load_state_follows_the_held_time_at_every_boundary`, `load_power_quality_and_timing_follow_the_state`, the `mistimed_load` and `full_load` helpers, `a_mistimed_load_tops_or_pops_up_more_often`, `home_runs_per_round_are_neither_guaranteed_nor_rare`) against the new parts: boundaries at 0, 1, 41, 42, 83, 84 and 10,000 (contracts/load-model.md `Parts`). Keep the tests whose claims still hold
- [X] T012 Run `cargo test`: T001's pinned hashes and `spec_003_golden_round_is_unchanged` in `tests/round_flow.rs` pass unchanged; fmt and clippy are clean

**Checkpoint**: the new names everywhere, no-load and perfect results provably unchanged, and the game plays as before apart from the words.

---

## Phase 3: User Story 1 - Choose how long to load (Priority: P1) 🎯 MVP

**Goal**: Each load kind plays as the spec says: a forgiving tap, today's perfect load, a hard but
badly angled overswing, and the rare crush.

**Independent Test**: The statistical tests in contracts/load-model.md pass at 10,000 seeded swings per
kind, and a round played with each kind shows the expected hits.

### Tests for User Story 1 ⚠️

> Write these tests first and confirm they fail before implementing.

- [X] T013 [P] [US1] In `src/game/hitting.rs`, test that a load started at the release step with a swing at the ideal step is Perfect; started 30 steps after the release, Perfect; started 13 steps before, Over (FR-002, contracts/load-model.md `Release is perfect`)
- [X] T014 [P] [US1] In `src/game/hitting.rs`, test the tap: its launch angle equals the unloaded formula's for the same contact and draws (FR-004); a +7 tap is in the ideal band while a +7 unloaded or overswing contact is not; its mean exit speed is above None's and below Perfect's (FR-003)
- [X] T015 [P] [US1] In `src/game/hitting.rs`, test the overswing and crush: the draw order begins with the crush roll (research R5); no crush outside the raw ±6 band or on forced-foul contact (FR-008); a crush's speed is 1.06–1.10 × the loaded top and its angle 22°–32°; a crush is never a sweet spot
- [X] T016 [US1] In `src/game/hitting.rs`, add the statistical tests SC-001 to SC-005 from contracts/load-model.md (`Perfect goes farthest`, `Tap is safe`, `Tap forgives`, `Tap power`, `Over is hard`, `Over is badly angled`, `Crush rate`, `Crush goes far`, and `Scoring unchanged` for FR-014), 10,000 seeded swings per kind, with the timing spread across the whole window or the stated offsets
- [X] T017 [P] [US1] In `tests/round_flow.rs`, add `spec_007_loaded_round_is_unchanged`: a scripted round with `load_started_step` set per swing to give none, tap, perfect (sweet spot), over, a crush (choose a seed and pitch that crush), a +7 tap and an out-of-band over, plus three more. Leave the expected log and checksum as placeholders until T021 (research R6)

### Implementation for User Story 1

- [X] T018 [US1] Implement the tap in `src/game/hitting.rs`: exit speed with `LOAD_POWER_GAIN × TAP_POWER`, launch via the unloaded formula (including the unloaded perfect-band path), never a sweet spot (research R2; data-model.md `Tuning constants` `TAP_POWER`, `TAP_EXTRA_IDEAL_STEPS`)
- [X] T019 [US1] Implement the overswing in `src/game/hitting.rs`. Draw the crush roll first. Exit speed uses the sweet-spot draw in the ideal band and the full-load formula outside it. The angle is low or high by the sign of `z`, with `spread = (OVER_SD_DEG + OVER_MISHIT_DEG × miss) × |z|` (research R3; data-model.md `Tuning constants` `OVER_LOW_DEG`, `OVER_HIGH_DEG`, `OVER_SD_DEG`, `OVER_MISHIT_DEG`). Then remove the `#[ignore]` on `every_hit_type_and_some_fouls_occur_over_mixed_load_swings` (set in T011: until the overswing has its own launch, the tap/perfect/over mix gives 14 pop-ups of 200, below its 16)
- [X] T020 [US1] Implement the crush in `src/game/hitting.rs`: raw ideal band, not forced foul, roll below `CRUSH_CHANCE`. Speed is `CRUSH_SPEED_MIN`–`CRUSH_SPEED_MAX` × the loaded top, the angle is `CRUSH_LAUNCH_DEG`, the spray is ordinary, and `Launch.crush` is set (research R4; data-model.md `Tuning constants` `CRUSH_CHANCE`, `CRUSH_SPEED_MIN`, `CRUSH_SPEED_MAX`, `CRUSH_LAUNCH_DEG`; data-model.md `Launch.crush`)
- [X] T021 [US1] Run T013–T017. Tune only the constants listed in data-model.md `Tuning constants` until the statistical tests pass. After any change, re-check the two thin margins first: tap good contact above None's (SC-002, 78.0% vs 76.1% in research) and over exit speed at least Perfect's (SC-004, 131.8 vs 131.0 ft/s), and record any value changes in `specs/007-load-timing-tradeoff/research.md`. Then record the loaded round's log hash and checksum in `tests/round_flow.rs`, run it twice to confirm it is deterministic (FR-010), and confirm T001 and `spec_003_golden_round_is_unchanged` still pass

**Checkpoint**: US1 is playable. Every load kind behaves as specified, and the meter and results show the new words through the foundational rename.

---

## Phase 4: User Story 2 - See which load you are in while holding (Priority: P2)

**Goal**: The meter shows the three marked parts and the current part's word, readable without color.

**Independent Test**: `LoadGaugeReading::after` gives the phases and lit counts in data-model.md
`Load meter reading` at every boundary, and the meter shows both notches and over stripes in every
theme.

### Tests for User Story 2 ⚠️

- [X] T022 [P] [US2] In `src/presentation/ui/hud.rs`, test `LoadGaugeReading::after` at holds 0, 1, 41, 42, 83, 84, 115, 116 and 500: phase and lit count per data-model.md `Load meter reading`. The meter's phase equals the phase of `LoadState::from_held` at every hold from 1 to 200 (at 0 the rules say None and the meter shows an empty Tap), and stripes appear only in the over part
- [X] T023 [P] [US2] In `src/presentation/ui/hud.rs`, add an app test: with a load held, the gauge shows two notches, after segments 4 and 8, and its label reads TAP, then PERFECT, then OVER as the rule clock advances

### Implementation for User Story 2

- [X] T024 [US2] Add `LOAD_METER_SPAN_STEPS = 126` beside `LOAD_GAUGE_SEGMENTS` in the `zones` module of `src/presentation/theme.rs`. Rewrite `LoadGaugeReading::after` and `segment_surface` in `src/presentation/ui/hud.rs` to the lit rule and over-only stripes in data-model.md `Load meter reading`
- [X] T025 [US2] Spawn two always-shown `LoadGaugeNotch` markers in `src/presentation/ui/hud.rs`, after segments 4 and 8, replacing the single FULL notch and `shows_notch`. Check that they read in every theme and interface size (contracts/load-feedback.md `Load meter`)

**Checkpoint**: US1 and US2 both work; the player can see the perfect part coming.

---

## Phase 5: User Story 3 - Read each swing's load in the results (Priority: P3)

**Goal**: The readout, the results table and the CRUSHED! badge name every load kind.

**Independent Test**: The Load column, the meter label and the badge show the right word for each kind,
including Perfect* and Crush, on desktop and on a phone.

### Tests for User Story 3 ⚠️

- [X] T026 [P] [US3] In `src/presentation/ui/screens.rs`, test the Load column: None, Tap, Perfect, `Perfect*` (sweet spot), Over and Crush (FR-012)
- [X] T027 [P] [US3] In `src/presentation/ui/hud.rs`, test `meter_load_label` for all five kinds, and test that `shows_crush_badge` is true only for a fair crush, never with the sweet-spot badge, and false for a foul crush (FR-012a)

### Implementation for User Story 3

- [X] T028 [US3] Make the Load cell in `src/presentation/ui/screens.rs` add `*` to Perfect for a sweet spot, replacing the old Full* rule (`SWEET_SPOT_MARK`)
- [X] T029 [US3] Add `CRUSH_BADGE = "CRUSHED!"` and `shows_crush_badge` in `src/presentation/ui/hud.rs`. Show the badge in the sweet-spot badge's slot on the accent surface, entering with the callout, and at once with reduced motion (research R10; data-model.md `Callout`)
- [X] T030 [US3] Run the Playwright smoke run (`cd tests/e2e && npm run build && npm test`) and check `tests/e2e/screenshots/android-phone/results.png`: the Load column's words do not touch the Distance column (spec US3 scenario 4)

**Checkpoint**: all three stories work.

---

## Phase 5b: Power column after the swing (US3 follow-up, FR-012b)

**Goal**: The after-swing meter shows how far the load got, so the player need not watch the load meter
mid-swing. Added after the owner's playtest of US2 (clarification 7).

**Independent Test**: After a tap, a perfect load, an overswing and an unloaded swing, the PWR column
lights 1–4, 5–8, 9–12 (with red over) and none.

- [X] T035 [P] [US3] In `src/presentation/ui/hud.rs`, test `power_segment_surface` at every lit count (accent up to segment 8, red above, never striped), and add an app test: the meter holds a PWR column of 12 segments with notches after segments 4 and 8, lit from the contact cue's `load_held` after a loaded swing and empty after an unloaded one
- [X] T036 [P] [US3] In `src/app.rs`, test that the contact cue records `load_held` for a loaded swing and `0` for an unloaded one or a load started after the swing
- [X] T037 [US3] Add `load_held` to `ContactCue` in `src/app.rs`, set from `SwingRequested::valid_load_start`, and fill it in every `ContactCue` literal (`src/presentation/figures.rs`, `src/presentation/camera.rs` tests)
- [X] T038 [US3] Add `SurfaceRole::Danger` in `src/presentation/ui/roles.rs`. Spawn the PWR column beside the timing bar in `spawn_meter` and fill it in `update_result_feedback` in `src/presentation/ui/hud.rs` (contracts/load-feedback.md `Power column`)
- [X] T039 [US3] Run fmt, clippy, `cargo test` (the golden round hashes unchanged), the wasm check and the Playwright smoke run; check the column in the phone and desktop screenshots
- [X] T040 [US2] [US3] Part colors (playtest follow-up): in `src/presentation/ui/roles.rs` add `SurfaceRole::LoadLow`, `LoadGood` and `Mark` and test that in every theme the soft fill stands out from the track, green from soft, and the notch color from all three fills; in `src/presentation/ui/hud.rs` color lit segments of both the load meter and the PWR column with `load_part_fill` (soft, green, red) and paint every notch `Mark`, updating the gauge and column tests; check the Retro Arcade theme in desktop screenshots
- [X] T041 [US3] Playtest follow-up: in `src/presentation/input.rs` test, then make a swing within `LOAD_RELEASE_GRACE_STEPS` (12) of letting go keep the load (a new press or leaving the pitch drops it); in `src/presentation/ui/hud.rs` remove the meter's `Load:` text, leaving the PWR column to show the load
- [X] T042 [US3] Playtest follow-up: in `src/presentation/ui/hud.rs` test with Bevy's layout, then keep a callout with a badge on the screen on a phone (its panel ran off the top at 863×360): the callout zone in `src/presentation/theme.rs` takes a minimum height, so a tall callout grows downward and one that fits stays centered at 14%

---

## Phase 6: Polish & Cross-Cutting Concerns

- [X] T031 [P] Add a short "superseded by spec 007" note to the load sections of `specs/003-hitting-model/contracts/load-input.md` and `specs/003-hitting-model/contracts/hitting-model.md` (the gauge table, and `LOAD_*` and `LAUNCH_SD_MISLOAD_DEG` in the constants table), pointing to `specs/007-load-timing-tradeoff/contracts/`
- [X] T032 Run the gates in `specs/007-load-timing-tradeoff/quickstart.md`: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo check --target wasm32-unknown-unknown`, and `trunk build --release` `.wasm` growth ≤ 187,736 bytes. Record the results in the quickstart
- [X] T033 Owner playtest, steps 1–7 of `specs/007-load-timing-tradeoff/quickstart.md`, on desktop and on a phone. Record browser, device, viewport, input and result in `tests/browser-smoke.md`, plus any tuning the owner asks for (SC-007)
- [X] T034 Set the status in `specs/007-load-timing-tradeoff/spec.md` to Complete, with any accepted exceptions, and tick every task in this file

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: none. T001 must run on the unchanged code.
- **Foundational (Phase 2)**: after T001. Blocks every story.
- **US1 (Phase 3)**: after Phase 2.
- **US2 (Phase 4)**: after Phase 2. It is independent of US1's launch code: the meter reads
  `LoadState::from_held` only.
- **US3 (Phase 5)**: after Phase 2. T029's crush badge needs T006 (`Launch.crush`), and its end-to-end
  check (T030) is most useful after US1.
- **Polish (Phase 6)**: after the stories you ship.

### Within Each User Story

- Tests first, confirmed failing.
- US1: T018 → T019 → T020 share `hitting.rs`, so they run in order. T021 last.
- US2: T024 before T025 (same file).
- US3: T028 and T029 are in different files and can run in parallel; T030 last.

### Parallel Opportunities

- T002 alongside T001.
- T008, T009 and T010 (different files) after T003–T007.
- US1 tests T013, T014, T015 and T017 (T013–T015 are separate test functions in `hitting.rs`; T017 is in
  `tests/round_flow.rs`).
- US2 and US3 can proceed alongside US1 once Phase 2 is done.

---

## Parallel Example: User Story 1

```text
Task: "T013 [US1] release-is-perfect tests in src/game/hitting.rs"
Task: "T014 [US1] tap tests in src/game/hitting.rs"
Task: "T015 [US1] overswing and crush tests in src/game/hitting.rs"
Task: "T017 [US1] loaded golden round in tests/round_flow.rs"
```

## Parallel Example: User Stories 2 and 3

```text
Task: "T022 [US2] meter reading tests in src/presentation/ui/hud.rs"
Task: "T026 [US3] Load column tests in src/presentation/ui/screens.rs"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Phase 1: pin today's results (T001) before touching any rule.
2. Phase 2: the rename, proven harmless by T001 and the spec 003 golden round.
3. Phase 3: the four load kinds and the crush. Stop and play a round: the meter and results already say
   TAP, PERFECT and OVER.

### Incremental Delivery

1. Setup + Foundational → no visible change except the words.
2. US1 → the tradeoff is playable (MVP).
3. US2 → the marked meter.
4. US3 → the results words and the CRUSHED! badge.
5. Polish → gates, playtest, Complete.
