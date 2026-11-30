# Tasks: Browser Home Run Derby

**Input**: Design documents from `/specs/001-browser-home-run-game/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/

**Tests**: Deterministic rule tests are required by the project constitution and are written before rule implementation.

**Organization**: Tasks are grouped by user story for independently testable delivery.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Parallelizable when its file dependencies are independent.
- **[Story]**: User story label for story-phase tasks.
- Exact repository file paths are included in every task.

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Create the reproducible Rust, Bevy, and browser build foundation.

- [X] T001 Create the single-package directory layout in `src/`, `tests/`, `assets/`, and `web/`
- [X] T002 Initialize the Rust 2024 package with Bevy 0.20.1 and platform-safe default features in `Cargo.toml`
- [X] T003 Pin the Rust 1.98.0 toolchain and WASM component in `rust-toolchain.toml`
- [X] T004 [P] Configure Trunk relative output and the `dist/` directory in `Trunk.toml`
- [X] T005 [P] Configure release optimization and development profiles in `Cargo.toml`
- [X] T006 [P] Add Rust, Bevy, Trunk, and operating-system exclusions in `.gitignore`
- [X] T007 [P] Create the Bevy application entry point and module wiring in `src/main.rs`
- [X] T008 Install and verify the `wasm32-unknown-unknown` target and document the command in `specs/001-browser-home-run-game/quickstart.md`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Establish deterministic timing, shared states, and app lifecycle before story work.

**Checkpoint**: No user story work starts until these tasks pass.

- [X] T009 [P] Add fixed-step schedule configuration and gameplay simulation cadence in `src/app.rs`
- [X] T010 [P] Define the round state enum and legal transition table from `contracts/gameplay-states.md` in `src/game/state.rs`
- [X] T011 [P] Define shared gameplay events for start, swing, pitch result, pause, and restart in `src/game/mod.rs`
- [X] T012 Add the browser-aware asset loading and initialization state boundary in `src/app.rs`
- [X] T013 Add browser visibility pause integration without native-platform failure in `src/platform/visibility.rs`
- [X] T014 [P] Add the shared distance unit, normalized directions, and bounded numeric validation helpers in `src/game/mod.rs`
- [X] T015 Create native and WASM app wiring with identical gameplay plugins in `src/app.rs`
- [X] T016 Add a minimal native smoke scene that proves Bevy rendering starts in `src/main.rs`

---

## Phase 3: User Story 1 - Complete a Derby Round (Priority: P1) - MVP

**Goal**: Play one 10-swing 3D round, receive scored outcomes, and restart from a results screen.

**Independent Test**: `cargo test` passes for deterministic rules, and a native or browser run completes exactly 10 swings and reaches a populated results screen.

### Tests for User Story 1

- [X] T017 [P] [US1] Add one-result-per-pitch, legal swing-window, and fixed-step determinism tests in `tests/round_flow.rs`
- [X] T018 [P] [US1] Add 10-swing, home-run count, longest-hit, and completion transition tests in `tests/round_flow.rs`
- [X] T019 [P] [US1] Add early, ideal, late, foul, miss, and distance-bound unit tests in `src/game/swing.rs`

### Implementation for User Story 1

- [X] T020 [P] [US1] Implement `Round.swing_limit`, `Round.swings_taken`, `Round.home_runs`, `Round.score`, `Round.longest_hit`, `Round.active_pitch`, `Round.last_result`, `Round.state`, and `Round.paused_from` per `data-model.md` in `src/game/state.rs`
- [X] T021 [P] [US1] Implement `Pitch.elapsed_steps`, `Pitch.release_position`, `Pitch.velocity`, `Pitch.ideal_contact_step`, `Pitch.valid_window`, and `Pitch.has_been_swung` per `data-model.md` in `src/game/pitch.rs`
- [X] T022 [P] [US1] Implement `SwingResult.timing_class`, `SwingResult.contact_offset`, `SwingResult.launch_speed`, `SwingResult.launch_direction`, `SwingResult.distance`, `SwingResult.is_home_run`, and `SwingResult.points` per `data-model.md` in `src/game/swing.rs`
- [X] T023 [US1] Implement deterministic timing classification and contact resolution in `src/game/swing.rs`
- [X] T024 [US1] Implement fixed-step pitch launch, approach, expiration, and miss resolution in `src/game/pitch.rs`
- [X] T025 [US1] Implement bounded ball-flight position, distance, fence crossing, and home-run determination in `src/game/ball_flight.rs`
- [X] T026 [US1] Implement the documented home-run and distance score formula in `src/game/scoring.rs`
- [X] T027 [US1] Apply one committed result to the active round and enforce the tenth-swing completion transition in `src/game/state.rs`
- [X] T028 [US1] Implement pause, resume, restart, and abandoned-round reset transitions in `src/game/state.rs`
- [X] T029 [P] [US1] Build the low-detail field, fence, mound, plate, batter, and pitcher geometry in `src/presentation/stadium.rs`
- [X] T030 [P] [US1] Add a stable gameplay camera and full-flight framing in `src/presentation/camera.rs`
- [X] T031 [P] [US1] Add pitch, swing, and ball-flight visual synchronization in `src/presentation/animation.rs`
- [X] T032 [US1] Map mouse primary click and Space to the single swing input event in `src/presentation/input.rs`
- [X] T033 [US1] Add title, start, in-round score, pause, results, and restart UI in `src/presentation/ui.rs`
- [X] T034 [US1] Connect UI actions and presentation snapshots to the `gameplay-states.md` contract in `src/app.rs`
- [X] T035 [US1] Add the play-through checklist for ten distinct swings and restart in `tests/browser-smoke.md`

**Checkpoint**: A 10-swing round works independently and is ready for feel tuning.

---

## Phase 4: User Story 2 - Judge and Learn Timing (Priority: P2)

**Goal**: Make pitch tracking and early/ideal/late/miss feedback immediately understandable and retryable.

**Independent Test**: A tester can name the previous swing classification from the result display and distinguish pitch, swing, contact, and home-run sounds.

### Tests for User Story 2

- [X] T036 [P] [US2] Add contact-quality mapping tests for ideal, edge, and miss timing bands in `src/game/swing.rs`
- [X] T037 [P] [US2] Add presentation snapshot tests that verify UI receives rule-owned results without recalculation in `tests/round_flow.rs`

### Implementation for User Story 2

- [X] T038 [P] [US2] Add original placeholder pitch, swing, contact, foul, and home-run audio assets under `assets/audio/`
- [X] T039 [US2] Add distinct sound playback events and safe mute handling in `src/presentation/animation.rs`
- [X] T040 [US2] Add pitch-path contrast, contact flash, and result text for each timing class in `src/presentation/animation.rs`
- [X] T041 [US2] Add a short nonblocking control and timing hint to the ready state in `src/presentation/ui.rs`
- [X] T042 [US2] Add local `PlayerSettings.schema_version`, `PlayerSettings.sound_enabled`, and `PlayerSettings.reduced_motion` per `data-model.md` in `src/platform/persistence.rs`
- [X] T043 [US2] Apply reduced-motion behavior while preserving timing and scoring feedback in `src/presentation/camera.rs`
- [X] T044 [US2] Record timing-feedback test steps and expected labels in `tests/browser-smoke.md`

**Checkpoint**: The same round is easier to learn, hear, and read without changing its scoring rules.

---

## Phase 5: User Story 3 - Install and Play Offline (Priority: P3)

**Goal**: Build, install, deploy, and replay the same client-only game offline from a GitHub Pages subpath.

**Independent Test**: After a successful online load, disconnect networking, relaunch the installed app, complete a round, and restart it.

### Tests for User Story 3

- [ ] T045 [P] [US3] Add local-record and malformed-storage fallback tests in `src/platform/persistence.rs`
- [ ] T046 [P] [US3] Add the PWA install, subpath, offline reload, and restart checklist in `tests/browser-smoke.md`

### Implementation for User Story 3

- [ ] T047 [P] [US3] Implement `LocalRecord.schema_version`, `LocalRecord.score`, `LocalRecord.home_runs`, and `LocalRecord.longest_hit` per `data-model.md` in `src/platform/persistence.rs`
- [ ] T048 [P] [US3] Create the loading, failure, and retry shell with relative references in `web/index.html`
- [ ] T049 [P] [US3] Create standalone install metadata, relative scope, and theme values in `web/manifest.webmanifest`
- [ ] T050 [P] [US3] Add original 192x192 and 512x512 install icons under `web/icons/`
- [ ] T051 [US3] Implement versioned shell precaching, same-origin runtime asset caching, and stale-cache cleanup in `web/service-worker.js`
- [ ] T052 [US3] Register the service worker only in supported secure browser contexts in `web/index.html`
- [ ] T053 [US3] Configure Trunk to copy the PWA shell and assets with subpath-safe URLs in `Trunk.toml`
- [ ] T054 [US3] Display and persist a new local best only after a completed round in `src/presentation/ui.rs`
- [ ] T055 [US3] Create the GitHub Pages artifact build and static deployment workflow in `.github/workflows/deploy-pages.yml`
- [ ] T056 [US3] Verify the release output against `contracts/pwa-shell.md` and record the result in `tests/browser-smoke.md`

**Checkpoint**: The static deployed build is installable, subpath-safe, and playable offline.

---

## Phase 6: Polish and Release Gates

**Purpose**: Validate the complete browser experience and performance criteria.

- [ ] T057 [P] Add documented source revision and build version to the deployed shell in `web/index.html`
- [ ] T058 [P] Document asset provenance and licenses in `assets/README.md`
- [ ] T059 Run formatting and lint checks with `cargo fmt --check` and `cargo clippy` against `src/` and `tests/`
- [ ] T060 Run the full deterministic test suite and capture the result in `specs/001-browser-home-run-game/quickstart.md`
- [ ] T061 Run Chrome and Firefox browser smoke tests and record evidence in `tests/browser-smoke.md`
- [ ] T062 Measure input latency, frame-time distribution, initial load, and cached load against `specs/001-browser-home-run-game/spec.md`
- [ ] T063 Tune scene complexity or assets to meet the measured baseline and update `src/presentation/stadium.rs`
- [ ] T064 Run the offline, install, and repository-subpath release gate from `specs/001-browser-home-run-game/quickstart.md`

---

## Dependencies and Execution Order

### Phase Dependencies

- Setup (Phase 1) has no dependencies.
- Foundational (Phase 2) depends on Setup and blocks every user story.
- User Story 1 depends only on Foundation and is the MVP.
- User Story 2 depends on User Story 1 because it adds cues to an existing playable result flow.
- User Story 3 depends on User Story 1; it can be implemented in parallel with User Story 2 after its storage model is stable.
- Polish depends on the desired user stories being complete.

### Parallel Opportunities

- T004-T007 can run after T001-T003 establishes the package shape.
- T009-T011 and T013-T014 can proceed in parallel across distinct modules.
- T017-T019 can run together and should fail before T020-T028 implement the rules.
- T029-T031 can run in parallel while the tested rule tasks T023-T028 proceed.
- T038 and T042 can run in parallel during User Story 2.
- T047-T050 can run in parallel during User Story 3.

### User Story 1 Parallel Example

```text
Task T029: Build the original low-detail stadium in src/presentation/stadium.rs
Task T030: Add the stable gameplay camera in src/presentation/camera.rs
Task T031: Add synchronized pitch and ball visuals in src/presentation/animation.rs
```

---

## Implementation Strategy

### MVP First

1. Complete Setup and Foundation.
2. Complete all User Story 1 tests and rule implementation.
3. Add only enough 3D presentation and UI to complete ten swings.
4. Stop and validate the independently testable round before PWA deployment work.

### Incremental Delivery

1. Deliver and tune the complete 10-swing loop.
2. Add timing clarity, sound, and reduced motion.
3. Add installation, local records, GitHub Pages deployment, and offline caching.
4. Measure and optimize only against the documented browser baseline.

---

## Phase 7: Convergence

- [X] T065 CRITICAL: Emit `AssetsReady`/`AssetsFailed` from real asset-load results in the render app and add a retry action from `LoadFailure` in `src/app.rs` and `src/presentation/ui.rs` per FR-016 (missing)
- [X] T066 CRITICAL: Hold the `Result` state for a visible dwell, then advance `Result -> Ready -> PitchInFlight` until swing 10 completes, in `src/app.rs` per FR-002 and US2/AC3 (missing)
- [X] T067 CRITICAL: Drive a `Pitch` per fixed step for the active pitch and resolve window expiry as a single `Miss` result in `src/app.rs` and `src/game/pitch.rs` per T024 and data-model Pitch validation (missing)
- [X] T068 Measure swing contact from the active pitch's elapsed fixed steps and align the pitch visual's plate arrival with `ideal_contact_step` in `src/app.rs`, `src/presentation/input.rs`, and `src/presentation/animation.rs` per FR-005 and the gameplay-states timing contract (contradicts)
- [X] T069 Freeze rule, input, and animation fixed-step time while `Paused`, preserving the active pitch timestamp, in `src/app.rs` and `src/presentation/animation.rs` per FR-010 and the gameplay-states performance contract (partial)
- [X] T070 Derive home-run status and distance from `BallFlight` and fence geometry, and animate each pitch plus the result's actual direction, height, and distance, in `src/game/swing.rs` and `src/presentation/animation.rs` per FR-006, FR-007, and T025 (partial)
- [X] T071 Add pointer-clickable Start, Resume, Restart, and Mute buttons for the Title, Paused, and Complete states in `src/presentation/ui.rs` per FR-003, FR-009, and the gameplay-states contract (missing)
- [X] T072 Restrict `Round::restart` to legal source states and add rejection tests in `src/game/state.rs` per data-model Round State and Constitution IV (contradicts)
- [X] T073 Make browser visibility loss request pause only, never resume, in `src/platform/visibility.rs` and `src/app.rs` per the "tab hidden pauses" edge case (contradicts)
- [X] T074 Add directional and ambient scene lighting in `src/presentation/stadium.rs` per FR-004 (missing)
- [X] T075 Consolidate the web shell on `web/index.html` and point `Trunk.toml` at it, removing the duplicate root `index.html`, per the plan's project structure (contradicts)
- [X] T076 Limit Enter to start/resume and leave pause toggling to Escape in `src/presentation/ui.rs` per the gameplay-states input contract (unrequested)
