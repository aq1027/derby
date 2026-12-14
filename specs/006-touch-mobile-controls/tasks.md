---

description: "Task list for spec 006, touch and mobile controls"
---

# Tasks: Touch and Mobile Controls

**Input**: Design documents from `/specs/006-touch-mobile-controls/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: Included. The constitution requires focused tests, and the `Tests` sections of
[contracts/touch-input.md](contracts/touch-input.md) and [contracts/touch-ui.md](contracts/touch-ui.md)
bind the touch rules and SC-006. Write each story's tests first and confirm they fail.

**Organization**: Tasks are grouped by user story so each story can be implemented, tested, and
played on its own. US4 (P1) is the PC regression gate; it follows US1 so its guards run while US2 and
US3 add touch-only pieces.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependency on an incomplete task)
- **[Story]**: User story label (US1-US5) for story-phase tasks
- Every task names its exact file path

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: The two new modules. The size and test baseline is already recorded in quickstart.md
(research R13).

- [X] T001 [P] Create `src/presentation/touch.rs` with a module doc comment (how a finger becomes a load, a swing, or a control press; research R1, R2) and register it in `src/presentation/mod.rs`
- [X] T002 [P] Create `src/platform/device.rs` with a module doc comment (the one browser query for touch-primary devices; research R4) and register it in `src/platform/mod.rs`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: The saved zone side, the input mode, and the pure touch classifier and gesture state
machine. After this phase nothing visible changes yet: no system reads the new signals.

**⚠️ CRITICAL**: No user story work can begin until this phase is complete.

- [X] T003 [P] Add settings tests per contracts/touch-ui.md `Touch zones row and settings version 4` (version 4 round trip of both values, migration from versions 1, 2 and 3 to `left_loads` with every other field kept, an unknown `touch_zones` string, `TouchZones::next` both ways and its display text), in `src/platform/persistence.rs`
- [X] T004 Implement `TouchZones` (data-model.md `TouchZones` values and serialized strings) and settings version 4 (data-model.md `PlayerSettings.schema_version`, `PlayerSettings.touch_zones`) with the reading rules in contracts/touch-ui.md, in `src/platform/persistence.rs`
- [X] T005 [P] Implement `touch_primary()` in `src/platform/device.rs`: on wasm, `window.match_media("(hover: none) and (pointer: coarse)")` matches (false on any error); on native, always false; add a native test that it is false
- [X] T006 [P] Add `InputMode` tests per contracts/touch-ui.md `Tests` (the three device rows of `Input mode`; `touch_seen` turns on at the first touch and never turns off; `portrait` only when touch-primary and taller than wide), in `src/presentation/touch.rs`
- [X] T007 Implement the `InputMode` resource (data-model.md `InputMode.touch_primary`, `InputMode.touch_seen`, `touch_controls()`, `portrait()`), inserted at startup from `device::touch_primary()`, and a `TouchPlugin` whose system sets `touch_seen` from `Touches::any_just_pressed()` and runs before `map_swing_input` and `update_buttons`, so a laptop's first touch already counts as touch; add `TouchPlugin` next to `GameplayInputPlugin` in `src/app.rs`; code in `src/presentation/touch.rs`
- [X] T008 [P] Add pure classification and gesture tests per contracts/touch-input.md `Tests` (every row of `Classification` for both `TouchZones` values and the exact middle; touch controls off gives `Control`; sliding load and swing touches keep their class; two load touches, releasing one then both; canceled load and swing touches never swing; every row of `Signals, frame by frame`), in `src/presentation/touch.rs`
- [X] T009 Implement `TouchClass` (data-model.md `TouchClass` values), `classify()`, `TouchFrame` (data-model.md `TouchFrame.started`, `.ended`, `.canceled`), `TouchSignals` (data-model.md `TouchSignals.load_just_pressed`, `.load_held`, `.swing_pressed`), and `TouchGestures` (data-model.md `TouchGestures.classes`) with the zone line at `window.width() / 2`, in `src/presentation/touch.rs`
- [X] T010 Add a `#[cfg(test)]` helper in `src/presentation/touch.rs` that adds Bevy's `Touches` resource and `touch_screen_input_system`, and writes `TouchInput` messages (start, move, end, cancel at a logical position for a touch id), for the app tests in later phases

**Checkpoint**: All tests pass; the game plays exactly as before.

---

## Phase 3: User Story 1 - Play a Full Round on a Phone by Touch (Priority: P1) - MVP

**Goal**: Tap Start, tap the swing half to swing at all 10 pitches, tap Play again or Title. The
browser never zooms, scrolls, refreshes, selects text, or opens menus; Title and Results fit a phone in
landscape; portrait shows the rotate overlay.

**Independent Test**: quickstart step 2 on an Android phone, plus step 6 (rotation) and the Title and
Results parts of step 7.

### Tests for User Story 1

- [X] T011 [P] [US1] Add app tests using the T010 helper (contracts/touch-input.md `Tests`): a swing-half touch during `PitchInFlight` writes one `SwingRequested` at that rule step with no load; a swing-half touch during `Ready` or `Result` writes nothing; a load-half touch alone never swings; two or three fingers starting in the swing half during one pitch give exactly one swing (FR-005); touches leave `ButtonInput<MouseButton>` and `ButtonInput<KeyCode>` untouched; on a non-touch-primary device the first touch is already classified with touch controls on, in `src/presentation/input.rs`
- [X] T012 [P] [US1] Add button tests (contracts/touch-input.md `Button presses by touch`): a touch starting inside a button fires its action once, logical position scaled to physical; only the topmost enabled visible button fires; a disabled or hidden button never fires; a touch never sets `hovered`; a button shows pressed while the touch that started on it stays inside, in `src/presentation/ui/widgets.rs`
- [X] T013 [P] [US1] Add round tests driven only by `TouchInput` messages: the tap on Start does not swing, a tap on Resume does not swing, and a full 10-pitch touch round reaches Results with the same results as the same swings by `Space`, in `tests/round_flow.rs`; the T010 helper is test-only code inside the crate and not visible here, so add Bevy's `Touches` resource and `touch_screen_input_system` and write `TouchInput` messages directly in this file
- [X] T014 [P] [US1] Add compact layout tests (data-model.md `Compact layout`): `compact()` is true below 540 logical pixels only, never at 960x540 or larger; Title and Results pick the compact arrangement from contracts/touch-ui.md `Compact layout` only when compact, in `src/presentation/ui/screens.rs`
- [X] T015 [P] [US1] Add rotate overlay tests per contracts/touch-ui.md `Rotate overlay` (shown only for touch-primary portrait, from the first frame; never for a desktop window of any shape; one `SuspendRequested` on entering portrait mid-round; touch, mouse and keyboard input ignored while shown; hidden again in landscape), in `src/presentation/ui/screens.rs`

### Implementation for User Story 1

- [X] T016 [US1] In `map_swing_input`, build a `TouchFrame` from `Touches` (marking starts inside any visible `TouchControl` node as on a control), step `TouchGestures`, and OR the `TouchSignals` into `LoadButtons` and `should_request_swing` as in contracts/touch-input.md `Where it runs`, in `src/presentation/input.rs`; add the `TouchControl` marker component in `src/presentation/touch.rs`
- [X] T017 [US1] Make `update_buttons` fire the topmost enabled visible button under a touch that starts this frame and show pressed while that touch stays inside, per contracts/touch-input.md `Button presses by touch`, in `src/presentation/ui/widgets.rs`
- [X] T018 [P] [US1] Update the web shell per contracts/web-shell.md: `viewport-fit=cover`, the CSS additions (overscroll, `100dvh`, safe-area padding, selection and callout rules, `touch-action: none` on the canvas), and the audio shim, in `web/index.html`
- [X] T019 [P] [US1] Set `"orientation": "landscape"` in `web/manifest.webmanifest`
- [X] T020 [US1] Implement `compact()` (data-model.md `Compact layout`) in `src/presentation/ui/mod.rs` and the compact Title (buttons beside the controls list) and Results (swings 1–5 and 6–10 side by side, same columns) arrangements from contracts/touch-ui.md `Compact layout`, switching when the window height crosses 540, in `src/presentation/ui/screens.rs`
- [X] T021 [US1] Implement the rotate overlay (data-model.md `Rotate overlay`, shown while `InputMode.portrait()`) per contracts/touch-ui.md `Rotate overlay` in `src/presentation/ui/screens.rs`, and in `src/presentation/ui/mod.rs` send one `SuspendRequested` on entering portrait and gate the UI action, swing, and touch systems off while the overlay shows (theme roles only, no hard-coded colors or sizes)
- [X] T022 [US1] Run quickstart steps 2 and 6, and step 7 for Title and Results, on an Android phone (Chrome DevTools device mode first); record browser, device, viewport, input method, and result in `tests/browser-smoke.md`
  - Done 2026-12-13 on an iPhone (no Android phone); recorded in `tests/browser-smoke.md`.

**Checkpoint**: A full round plays on a phone by touch alone; the desktop game is unchanged.

---

## Phase 4: User Story 4 - PC Play Stays Exactly as It Is (Priority: P1)

**Goal**: Guards that keep keyboard-and-mouse play identical while touch pieces are added, and mixed
input on a touchscreen laptop.

**Independent Test**: `cargo test` with the guards below, then quickstart step 1 (in Polish, once every
touch piece exists).

- [X] T023 [P] [US4] Add guard tests: with touch UI off, the controls reminder and the title and pause controls lists equal spec 005's text byte for byte; no entity with `TouchControl` or a zone label is visible; the Touch zones row has `Display::None` and no focus stop; `UiButton` nodes carry no touch minimum size; desktop windows 960x540 and larger never use a compact arrangement, in `src/presentation/ui/hud.rs` (reminder, pause control, labels), `src/presentation/ui/screens.rs` (lists, compact), and `src/presentation/ui/settings.rs` (row) — each test passes now and keeps guarding as US2 and US3 land
- [X] T024 [P] [US4] Add a mixed-input app test: in one round, a `Space` swing, a left-click swing, and a touch swing each register on their own pitch, and a Shift load followed by a touch load each give their own `LoadTiming`, in `src/presentation/input.rs`
- [X] T025 [US4] Confirm `spec_003_golden_round_is_unchanged` and every existing test pass with unchanged expectations after US1, in `tests/round_flow.rs`

**Checkpoint**: PC behaviour is pinned by tests.

---

## Phase 5: User Story 2 - Load the Swing by Touch (Priority: P2)

**Goal**: Hold the load half to load, touch the swing half to swing; the same gauge, rules, and Load
column as Shift; faint zone labels for the first 3 pitches.

**Independent Test**: quickstart step 3 on an Android phone.

### Tests for User Story 2

- [X] T026 [P] [US2] Add app tests using the T010 helper: a load-half touch held for the same steps as a Shift hold gives the same `LoadTiming` and gauge start step; a load touch down before `Ready` gives no load and Load None until lifted and touched again; lifting the load touch ends the load; a canceled load touch ends it with no swing; pausing ends it; load and swing touches starting on the same frame give an unloaded swing (Load None); a load touch sliding into the swing half never swings, in `src/presentation/input.rs`
- [X] T027 [P] [US2] Add zone label tests (data-model.md `Zone label visibility`; contracts/touch-ui.md `Zone labels`): shown for pitches 1–3 with touch UI, fading from the 4th pitch's `Ready`, hidden at once with reduced motion, hidden outside a round and without touch UI, sides follow `TouchZones`, in `src/presentation/ui/hud.rs`

### Implementation for User Story 2

- [X] T028 [US2] Fix anything T026 finds in the load path from T016 so touch loads follow `LoadControl::update` exactly (no new load rules), in `src/presentation/input.rs`
- [X] T029 [US2] Spawn and drive the "Load" and "Swing" zone labels (data-model.md `Zone label visibility`, sides from `PlayerSettings.touch_zones`) per contracts/touch-ui.md `Zone labels`, using theme text roles and tones, in `src/presentation/ui/hud.rs`
- [X] T030 [US2] Run quickstart step 3 on an Android phone and record it in `tests/browser-smoke.md`
  - Done 2026-12-13 on an iPhone (no Android phone); recorded in `tests/browser-smoke.md`.

**Checkpoint**: Touch players can load and reach the sweet spot.

---

## Phase 6: User Story 3 - Use Every Menu, Setting and Shortcut by Touch (Priority: P2)

**Goal**: An on-screen pause control, touch-sized controls, touch wording, the Touch zones row, and
compact Settings and Paused screens.

**Independent Test**: quickstart steps 4 and 5, and step 7 for Settings and Paused.

### Tests for User Story 3

- [X] T031 [P] [US3] Add pause control tests per contracts/touch-ui.md `Pause control` (present only on the in-round screen with touch UI; fires `UiAction::Pause` on a touch or click press; carries `TouchControl`; not a focus stop; a touch on it mid-pitch pauses with no swing and no load), in `src/presentation/ui/hud.rs`
- [X] T032 [P] [US3] Add minimum touch size tests per contracts/touch-ui.md `Minimum touch size` (44 logical pixels as `44 / UiScale` node pixels at each interface size, only while touch UI shows), in `src/presentation/ui/widgets.rs`
- [X] T033 [P] [US3] Add touch wording tests per contracts/touch-ui.md `Touch wording` (reminder and title and pause lists with touch UI; sides swapped for `RightLoads`), in `src/presentation/ui/hud.rs` and `src/presentation/ui/screens.rs`
- [X] T034 [P] [US3] Add Touch zones row tests per contracts/touch-ui.md `Touch zones row and settings version 4` (last row, flips both ways, saved at once, Restore defaults, shown and focusable only with touch UI, compact Settings uses two columns in reading order without the preview) and unmute-through-Volume tests per contracts/touch-ui.md `Unmute through Volume` (each row of its table, including no change with touch UI off), in `src/presentation/ui/settings.rs`

### Implementation for User Story 3

- [X] T035 [US3] Add the pause control per contracts/touch-ui.md `Pause control` (two bars drawn with nodes, theme roles, `TouchControl`, `UiAction::Pause`), shown on the in-round screen while `InputMode::touch_controls()`, in `src/presentation/ui/hud.rs`
- [X] T036 [US3] Apply the 44-logical-pixel minimum and 8-logical-pixel spacing to every `UiButton` while touch UI shows, recomputed when `UiScale` changes, in `src/presentation/ui/widgets.rs`
- [X] T037 [US3] Switch the controls reminder (`src/presentation/ui/hud.rs`) and the title and pause controls lists (`controls_for` in `src/presentation/ui/screens.rs`) to the touch wording while touch UI shows, with sides from `PlayerSettings.touch_zones` (data-model.md)
- [X] T038 [US3] Add `SettingRow::TouchZones` as the last row (label, value text, either arrow flips, Restore defaults) and hide it with no focus stop unless touch UI shows, in `src/presentation/ui/settings.rs`; skip hidden stops in the focus order in `src/presentation/ui/widgets.rs` if they are not skipped already
- [X] T039 [US3] Implement unmute through Volume (data-model.md `PlayerSettings` volume step rule; contracts/touch-ui.md `Unmute through Volume`): while `InputMode::touch_controls()`, stepping Volume up with `PlayerSettings.sound_enabled` false also sets it true; with touch UI off the step is unchanged, in `src/presentation/ui/settings.rs` (pass the touch flag into `apply_step` from `src/presentation/ui/input_map.rs`)
- [X] T040 [US3] Implement the compact Settings (two columns, no preview, Back and Restore defaults in one row) and compact Paused (buttons beside the controls list) arrangements from contracts/touch-ui.md `Compact layout`, in `src/presentation/ui/settings.rs` and `src/presentation/ui/screens.rs`
- [X] T041 [US3] Run quickstart steps 4 and 5, and step 7 for Settings and Paused, and record them in `tests/browser-smoke.md`
  - Done 2026-12-13 on an iPhone and a tablet; recorded in `tests/browser-smoke.md`.

**Checkpoint**: Everything a keyboard player can do, a touch player can do by tapping.

---

## Phase 7: User Story 5 - Install and Play from the Home Screen (Priority: P3)

**Goal**: The installed game opens full screen in landscape and plays offline.

**Independent Test**: quickstart step 9.

- [X] T042 [US5] Confirm `web/service-worker.js` still precaches every file the shell needs after T018 (no new assets or files are expected) and that the shell's inline scripts run offline
  - Done 2026-12-13 by reading the code: spec 006 changed only `web/index.html` (viewport, inline audio-resume script, CSS) and `web/manifest.webmanifest`, both already precached (`./` and `./manifest.webmanifest`); no new files. The new inline script and CSS live in the cached shell and fetch nothing, so they run offline. The real offline run is still T044.
- [X] T043 [US5] Owner task: create a GitHub repository, add it as the `origin` remote, push `main`, and turn on GitHub Pages for the existing `.github/workflows/deploy-pages.yml`; record the site URL in `specs/006-touch-mobile-controls/quickstart.md`. Needed for iPhone and iPad install (T044) and the Safari checks (T050)
- [X] T044 [US5] Run quickstart step 9 on Android through `chrome://inspect` port forwarding (and on iOS from the published site when it exists), and record it in `tests/browser-smoke.md`
  - Not run; accepted by the owner as an exception (T053). Precache checked by reading the code (T042).

**Checkpoint**: Install and offline work on a phone.

---

## Phase 8: Polish and Cross-Cutting Concerns

- [X] T045 [P] Teach the perf script touch: a touch `pointerdown` in the swing half (from `touch_zones` in `derby.settings`) counts as a swing input labelled "touch", one in the load half does not; read `touch_zones`; bump `SCRIPT_VERSION` to "spec 006"; add bookmarklet build instructions in a comment, in `tests/t062-perf-console.js`
- [X] T046 [P] Run the theme audit from spec 002's quickstart and fix anything it prints (record in `specs/006-touch-mobile-controls/quickstart.md`)
- [X] T047 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and `cargo check --target wasm32-unknown-unknown`; record the counts in `specs/006-touch-mobile-controls/quickstart.md`
- [X] T048 Run `trunk build --release` and record the `.wasm` and audio sizes against the 186,912-byte budget (SC-008) in `specs/006-touch-mobile-controls/quickstart.md`
- [X] T049 Run quickstart step 1 (desktop regression in Chrome, Firefox, and Edge) and record it in `tests/browser-smoke.md`
- [X] T050 Run quickstart steps 7 (full layout matrix: every theme and interface size at 740x360, 844x390, and 1024x768) and 8 (iPhone and iPad in Safari), and record them in `tests/browser-smoke.md`
  - Passed apart from the phone UI sizing exception (T053).
- [X] T051 Run quickstart step 10 (perf on each test device) and record the reports in `tests/browser-smoke.md`
  - Perf script not run; play felt smooth by eye on each device. Accepted by the owner (T053).
- [X] T052 Run quickstart step 11 (first-time player and owner playtest) and record it in `tests/browser-smoke.md`
- [X] T053 Set the spec status to Complete with the date and any accepted exceptions, in `specs/006-touch-mobile-controls/spec.md`

---

## Dependencies and Execution Order

### Phase Dependencies

- Setup (Phase 1) has no dependencies.
- Foundational (Phase 2) depends on Setup and blocks every story.
- US1 (Phase 3) depends only on Foundation. It is the MVP.
- US4 (Phase 4) depends on Foundation; its guards are written right after US1 so they protect PC play
  while US2 and US3 add touch-only pieces.
- US2 (Phase 5) depends on US1's touch path (T016).
- US3 (Phase 6) depends on Foundation and US1's button touch support (T017) and compact rule (T020).
  It can run alongside US2: its files are the HUD, settings, screens, and widgets, while US2's are
  `input.rs` and the zone labels. T033 and T037 also edit `hud.rs`, so run them after T029.
- US5 (Phase 7) depends on US1's shell and manifest changes (T018, T019). The owner's publishing task
  (T043) can happen any time and also unblocks the iPhone and iPad checks in T050.
- Polish depends on every story.

### Within Each Story

- Tests first; confirm they fail.
- Pure functions before the systems that use them; the input mode (T007) before anything that reads
  it.
- Each story ends with a recorded device check.

### Parallel Opportunities

- T001 and T002 together.
- In Foundation, T003 (`persistence.rs`), T005 (`device.rs`), T006 and T008 (`touch.rs`) together.
- In US1, T011 to T015 together (five files); T018 and T019 alongside T016 and T017.
- In US4, T023 and T024 together.
- In US2, T026 and T027 together.
- In US3, T031 to T034 together.
- T045 and T046 together in Polish.

### Parallel Example: User Story 1 Tests

```text
Task T011: Touch swing tests in src/presentation/input.rs
Task T012: Touch button tests in src/presentation/ui/widgets.rs
Task T013: Touch round tests in tests/round_flow.rs
Task T014: Compact layout tests in src/presentation/ui/screens.rs
```

---

## Implementation Strategy

### MVP First (User Story 1)

1. Setup and Foundation: the zone setting, the input mode, and the pure classifier.
2. US1: touch swings, touch buttons, the web shell, compact Title and Results, the rotate overlay.
   Play a full round on an Android phone.

### Incremental Delivery

1. US1 + US4 (both P1): a playable touch round, with PC play pinned by tests.
2. US2 (P2): the touch load and zone labels.
3. US3 (P2): pause control, touch sizes and wording, Touch zones row, compact Settings and Paused.
4. US5 (P3): install and offline on a phone.
5. Polish gates, including iPhone and iPad.

### Notes

- Never change `src/game/`; the golden round must pass with unchanged expectations.
- Touch only feeds the existing load and swing signals; do not add load rules for touch.
- Every new colour, size, and font comes from theme roles (the theme audit must print nothing).
- Commit after each task or logical group; record device findings with browser and version, device,
  viewport, input method, theme, size, and result.
