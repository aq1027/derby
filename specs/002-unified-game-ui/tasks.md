---

description: "Task list for the Unified Game UI feature"
---

# Tasks: Unified Game UI

**Input**: Design documents from `/specs/002-unified-game-ui/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: Included. The constitution requires focused tests for deterministic logic, and the plan lists
unit tests for tokens, contrast, settings migration, timing readings, pitch numbering, the swing log,
and the keyboard map. Write each story's tests first and confirm they fail before implementing.

**Organization**: Tasks are grouped by user story so each story can be implemented, tested, and shown
on its own. Rules in `src/game/` are frozen for this feature (FR-020); no task edits that directory.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependency on an incomplete task)
- **[Story]**: User story label (US1-US5) for story-phase tasks
- Every task names its exact file path

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Branch, baseline measurements, the Bevy feature size gate, and the new module layout.

- [X] T001 Create the `002-unified-game-ui` git branch, run the release build, and record the baseline `.wasm` file size (already gzip-compressed by Trunk; do not re-gzip) and the `cargo test` count in `specs/002-unified-game-ui/quickstart.md`
- [X] T002 Enable Bevy's `bevy_ui_widgets` and `ui_picking` features in `Cargo.toml`, rebuild the release, and record the `.wasm` file-size growth against the 250 KB gate with the chosen path (widgets or fallback) in `specs/002-unified-game-ui/research.md` R1
- [X] T003 Move `src/presentation/ui.rs` unchanged into `src/presentation/ui/mod.rs`, create empty `roles.rs`, `widgets.rs`, `input_map.rs`, `hud.rs`, `screens.rs`, and `settings.rs` under `src/presentation/ui/`, create `src/presentation/theme.rs`, and update `src/presentation/mod.rs`; confirm `cargo test` still passes

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: The 001-review groundwork (typed snapshot, swing log, settings v2, one shortcut dispatcher)
plus the theme, role, widget, and scaling layer that every story renders through. No visible change
except volume and shake now reading settings.

**Checkpoint**: The game plays exactly as in spec 001 with the old text UI, and all new tests pass.

### Tests for Foundation

- [X] T004 [P] Add tests for pitch numbering per state, the swing log invariant (length equals swings taken, at most 10), clearing on start, restart, and return to title, and `swung = false` on window expiry versus `true` on a swing request, in `src/app.rs`
- [X] T005 [P] Add settings tests for every row of `contracts/settings-storage.md` (v1 migration, per-field fallback, future version, malformed JSON, volume rounding), `toggle_mute` at 0%, `restore_defaults`, `effective_camera_shake`, and `playback_gain` at 50% equal to 0.1, in `src/platform/persistence.rs`
- [X] T006 [P] Add keyboard-map tests for the Enter, Escape, R, M, and V rows of the `contracts/ui-screens.md` keyboard table, including that Escape in Settings never also toggles pause (focus-movement and Left/Right rows are tested in T053), in `src/presentation/ui/input_map.rs`
- [X] T007 [P] Add theme tests over every implemented theme (Ballpark in this phase; T044 extends the list to all four): each defines every token in `contracts/theme-tokens.md`, passes its contrast rules (blending translucent surfaces over the darkest and lightest field colors), has pairwise-distinct button states, and has six distinct timing colors, per data-model.md Theme validation; also test that `Theme::get` falls back to Ballpark for a theme not yet implemented, in `src/presentation/theme.rs`
- [X] T008 [P] Add an SC-008 regression test: the same swing input sequence produces identical results and scores with default settings and with every non-default settings value applied, in `tests/round_flow.rs`

### Implementation for Foundation

- [X] T009 Implement `Outcome` per data-model.md Outcome, and `SwingLogEntry` with data-model.md `SwingLogEntry.pitch_number`, `SwingLogEntry.timing`, `SwingLogEntry.outcome`, `SwingLogEntry.distance_feet`, `SwingLogEntry.points`, `SwingLogEntry.contact_offset`, and `SwingLogEntry.swung`, held in `GameplaySession` as the data-model.md SwingLog (invariant included), recording `swung` in `resolve_swing_requests` and the expiry path of `advance_rules`, in `src/app.rs`
- [X] T010 Replace the string fields of `PresentationSnapshot` with data-model.md `PresentationSnapshot.pitch_number`, `PresentationSnapshot.swing_limit`, `PresentationSnapshot.last_result`, and `PresentationSnapshot.swing_log` in `src/app.rs`, and update every reader in `src/presentation/ui/mod.rs`, `src/presentation/animation.rs`, and `src/presentation/camera.rs` to match on `TimingClass` and `Outcome` instead of strings
- [X] T011 Implement `ThemeId` (data-model.md ThemeId values and serialization), `UiSize` (data-model.md UiSize values), and settings schema version 2 with data-model.md `PlayerSettings.schema_version`, `PlayerSettings.sound_enabled`, `PlayerSettings.reduced_motion`, `PlayerSettings.theme`, `PlayerSettings.volume_percent`, `PlayerSettings.ui_size`, `PlayerSettings.camera_shake`, and `PlayerSettings.timing_meter`, plus its derived values and transitions, following `contracts/settings-storage.md`, in `src/platform/persistence.rs`
- [X] T012 Move the M shortcut out of `src/presentation/animation.rs` and the V shortcut out of `src/presentation/camera.rs`, and implement Enter, Escape, R, M, V, Left, and Right as `UiAction` messages handled by one dispatcher, adding the actions OpenSettings, CloseSettings, StepSetting, ToggleSetting, and RestoreDefaults, in `src/presentation/ui/input_map.rs`
- [X] T013 [P] Replace the fixed 0.1 linear volume with `PlayerSettings::playback_gain()` in `src/presentation/animation.rs`
- [X] T014 [P] Gate camera shake on `PlayerSettings::effective_camera_shake()` in `src/presentation/camera.rs`
- [X] T015 Add the `SettingsOverlay` resource with data-model.md `SettingsOverlay.open`, `SettingsOverlay.return_to`, and `SettingsOverlay.focused_row`, and derive data-model.md UiScreen from `RoundState` and the overlay per the `contracts/ui-screens.md` state table, with a test of that table, in `src/presentation/ui/mod.rs`
- [X] T016 Implement the `Theme` token struct for every token in `contracts/theme-tokens.md` with fonts named by data-model.md `FontFace` (not handles), Ballpark Scoreboard values, the Ballpark fallback in `Theme::get` for unimplemented themes, the named HUD zone constants from `contracts/ui-screens.md`, WCAG contrast helpers, and an `ActiveTheme` resource kept in sync with `PlayerSettings.theme`, in `src/presentation/theme.rs`
- [X] T017 Implement role components (surface, raised surface, text by type size, muted text, accent, button, stepper, toggle, table row, meter) and one restyle system that applies `ActiveTheme` tokens when the theme or `UiScale` changes or a role entity is added, without replaying animations, in `src/presentation/ui/roles.rs`
- [X] T018 Implement themed builders for panel, primary and secondary button (the `Button` widget, or the R1 fallback, with hover, pressed, focused, and disabled roles per FR-011), stepper (◀ value ▶), toggle, and table row, all emitting `UiAction` messages, in `src/presentation/ui/widgets.rs`
- [X] T019 Compute `UiScale` from the logical window height and the data-model.md `UiSize` factor, updating on resize and on `PlayerSettings.ui_size` change, in `src/presentation/ui/mod.rs`

**Checkpoint**: Foundation ready. User story phases can begin.

---

## Phase 3: User Story 1 - Read the Round at a Glance (Priority: P1) - MVP

**Goal**: A themed scoreboard shows "Pitch N of 10", score, and home runs on a backing surface without
blocking the pitch or swing clicks.

**Independent Test**: Play ten swings in Ballpark; the scoreboard shows Pitch 1 through 10 correctly,
stays legible over grass, dirt, and sky, never covers the pitcher, pitch path, or batter, and every
click during a pitch is still a swing.

### Tests for User Story 1

- [X] T020 [P] [US1] Add tests that scoreboard text reads "Pitch 1 of 10" in Ready before the first pitch, advances once per result, fits four-digit scores, and that every HUD entity is marked not pickable, in `src/presentation/ui/hud.rs`

### Implementation for User Story 1

- [X] T021 [US1] Build the scoreboard HUD in the top-left zone from `contracts/ui-screens.md` (pitch number, score, home runs on a `surface` role), shown in Ready, PitchInFlight, Result, and Paused, in `src/presentation/ui/hud.rs`
- [X] T022 [US1] Add the one-line controls reminder in the bottom-left zone, shown in Ready only (FR-007), in `src/presentation/ui/hud.rs`
- [X] T023 [US1] Remove the old top-left status, summary, and hint text stack and its systems from `src/presentation/ui/mod.rs`
- [X] T024 [US1] Record a Ballpark scoreboard check (legibility over the field; no overlap with the pitch path or batter at 960x540, 1280x720, and 2560x1440; clicks still swing) in `tests/browser-smoke.md`

**Checkpoint**: The in-round display is themed and correct; menus still use the old buttons.

---

## Phase 4: User Story 2 - Clear Screens for Every State (Priority: P1)

**Goal**: Title, paused, results, and load-failure states each get a centered themed panel, and the
loading page matches the game's look.

**Independent Test**: Visit loading, load failure, title, paused, and results in Ballpark; each has its
own heading and layout from the same tokens, and results shows a ten-row breakdown. The Settings
action on Title and Paused is added by T048 in US4 and is not part of this test.

### Tests for User Story 2

- [X] T025 [P] [US2] Add tests that the title shows no last-swing details and shows the best score only when one exists, the results table always has ten rows with "–" distance for misses, the new-best badge has text as well as color, and the best score is omitted when storage is unavailable, in `src/presentation/ui/screens.rs`
- [X] T026 [P] [US2] Add a parity test that reads `web/index.html` and checks its Ballpark CSS custom properties match the Ballpark tokens, in `src/presentation/theme.rs`

### Implementation for User Story 2

- [X] T027 [US2] Build the shared menu frame (full-screen `backdrop_dim`, centered panel, heading role, action row) in `src/presentation/ui/screens.rs`
- [X] T028 [US2] Build the Title panel per `contracts/ui-screens.md` (heading, best score, controls list, scoring rule, Start) in `src/presentation/ui/screens.rs`
- [X] T029 [US2] Build the Paused panel (pitch, score, and home-run line, controls list, Resume, Restart, Title) in `src/presentation/ui/screens.rs`
- [X] T030 [US2] Build the Results panel (display-size score, home runs, longest hit, NEW BEST badge or best line, ten-row table from `PresentationSnapshot.swing_log`, Play again, Title) in `src/presentation/ui/screens.rs`
- [X] T031 [US2] Build the Load-failure panel (danger heading, one-line reason, Retry) in `src/presentation/ui/screens.rs`
- [X] T032 [US2] Remove the old action button row, its manual hit test, and the retired labels from `src/presentation/ui/mod.rs`
- [X] T033 [US2] Add the pre-paint `data-theme` bootstrap that reads only `theme` from `derby.settings` and defaults to `ballpark` on any error, plus Ballpark CSS custom properties for the loading and failure page, defined on `:root` so any theme without its own variables yet falls back to Ballpark, in `web/index.html`
- [X] T034 [US2] Record screen checks for loading, load failure, title, paused, and results in Ballpark in `tests/browser-smoke.md`

**Checkpoint**: Both P1 stories are complete. This is the minimum shippable upgrade over spec 001.

---

## Phase 5: User Story 3 - See How Close the Swing Was (Priority: P2)

**Goal**: After each swing, a themed callout and a timing meter show the timing class and how far it
was from ideal; nothing appears before the swing resolves.

**Independent Test**: Swing very early, slightly early, ideal, slightly late, very late, and not at all;
markers land in order, "No swing" appears for the take, and nothing shows during the pitch.

### Tests for User Story 3

- [X] T035 [P] [US3] Add tests for every data-model.md TimingReading variant (NoSwing, OutsideEarly, OutsideLate, and InWindow position with its ideal band), including ordering of two early swings, in `src/presentation/ui/hud.rs`
- [X] T036 [P] [US3] Add tests that no callout or meter is visible in Ready or PitchInFlight, that each result triggers its entrance and sound once, that a restyle does not retrigger them, and that restart or return to title clears them, in `src/presentation/ui/hud.rs`

### Implementation for User Story 3

- [X] T037 [US3] Move the result banner and contact-flash color choice from `src/presentation/animation.rs` into a themed result callout (timing label, outcome, distance, points) in the top-center zone in `src/presentation/ui/hud.rs`
- [X] T038 [US3] Build the timing meter (early-to-late track, ideal band, marker shape per timing class, "No swing", "Too early", and "Too late" labels) from data-model.md TimingReading in the bottom-center zone, hidden when `PlayerSettings.timing_meter` is off, in `src/presentation/ui/hud.rs` (2026-12-12: "Too late" never shows in play, since a late press reads as No swing under the unchanged rules; see data-model.md TimingReading note)
- [X] T039 [US3] Make the callout scale in over at most 150 ms, or appear instantly when reduced motion is effective (FR-017), in `src/presentation/ui/hud.rs`
- [X] T040 [US3] Record the timing-meter walkthrough (the six swing kinds, meter off, reduced motion on) in `tests/browser-smoke.md`

**Checkpoint**: Timing feedback is richer and gameplay difficulty is unchanged.

---

## Phase 6: User Story 4 - Choose a Look and Tune the Game in Settings (Priority: P2)

**Goal**: A settings menu, reachable from title and pause, switches between four themes with a live
preview and controls volume, interface size, reduced motion, camera shake, and the timing meter. All
choices persist.

**Independent Test**: From the title, cycle all four themes and three sizes and change every setting;
reload and relaunch offline and confirm everything is restored; repeat from pause mid-round and confirm
the round resumes unchanged.

### Tests for User Story 4

- [X] T041 [P] [US4] Add tests for settings row text ("Theme: TV Broadcast", "Volume: 60%", "Muted", "Camera shake: Off (reduced motion)"), stepper wrap-around, Restore defaults, and that opening and closing settings from Paused leaves the round state, pitch number, score, and rule clock unchanged, in `src/presentation/ui/settings.rs`

### Implementation for User Story 4

- [X] T042 [US4] With the project owner's approval for each download, fetch and subset up to three SIL Open Font License typefaces (research.md R4, at most 40 KB each) into `assets/fonts/`, and record source URL, license, and subset command for each in `assets/README.md`
- [X] T043 [US4] Preload the typefaces with the other game assets so they gate Loading → Title, and fill the `GameFonts` resource that maps each data-model.md `FontFace` to its handle, in `src/app.rs`
- [X] T044 [US4] Add the TV Broadcast, Clean Minimal, and Retro Arcade token sets with their `FontFace` choices, and extend the T007 theme list to all four, in `src/presentation/theme.rs`
- [X] T045 [US4] Support the Broadcast edge strip and Arcade hard offset shadow edge treatments in the restyle system in `src/presentation/ui/roles.rs`
- [X] T046 [US4] Build the Settings panel per `contracts/ui-screens.md` (theme, volume with 10-segment bar, interface size, reduced motion, camera shake, timing meter, Back, Restore defaults) with immediate apply in `src/presentation/ui/settings.rs`
- [X] T047 [US4] Add the live preview (sample scoreboard and an IDEAL sample meter) to the Settings panel in `src/presentation/ui/settings.rs`
- [X] T048 [US4] Add a Settings action to the Title and Paused panels that opens the overlay with the right `SettingsOverlay.return_to`, in `src/presentation/ui/screens.rs`
- [X] T049 [US4] Play the contact cue at the new level when volume changes in settings, unless muted, in `src/presentation/animation.rs`
- [X] T050 [US4] Add CSS custom properties and `@font-face` rules for all four themes to `web/index.html`, and extend the T026 parity test to every theme in `src/presentation/theme.rs`
- [X] T051 [US4] Add the bundled font files to the precached `SHELL_URLS` list in `web/service-worker.js` so theme switching and the loading page work offline
- [ ] T052 [US4] Record settings checks (each theme on every screen, each size, reload restore, offline relaunch restore, spec 001 settings migration, theme switch while paused mid-flight) in `tests/browser-smoke.md` (2026-12-12: not itemized; the project owner accepted the feature after a full playthrough, see the sign-off in `tests/browser-smoke.md`)

- [X] T052a [US4] Playtest revision: retune Clean Minimal to dark slate (tokens and web shell CSS) in `src/presentation/theme.rs` and `web/index.html`
- [X] T052b [US4] Playtest revision: add the `layout` and `secondary` tokens and give TV Broadcast a score bug and tagged result banner, in `src/presentation/theme.rs`, `src/presentation/ui/roles.rs`, and `src/presentation/ui/hud.rs`

**Checkpoint**: All four themes and every setting work and persist.

---

## Phase 7: User Story 5 - Accessible Menu Controls (Priority: P3)

**Goal**: Every menu and setting can be used with the keyboard alone, with visible focus and distinct
hover and pressed states.

**Independent Test**: Keyboard only: reach and change every setting, start, pause, resume, and finish;
then confirm hover and pressed states with the mouse.

### Tests for User Story 5

- [X] T053 [P] [US5] Add tests for the remaining `contracts/ui-screens.md` keyboard rows (Tab/Shift+Tab, Up/Down, Left/Right, Space): each menu's focus order matches the contract, the primary action gets initial focus, Left/Right step only a focused stepper, and Enter with nothing focused runs the screen's default action; plus a regression test that activating Resume, Start, or Play again by click (the widget fires on release) or by Space produces zero swings, in `src/presentation/ui/input_map.rs`

### Implementation for User Story 5

- [X] T054 [US5] Give every menu panel a `TabGroup`, every action and setting a `TabIndex` in visual order, and initial focus on the primary action, in `src/presentation/ui/screens.rs` and `src/presentation/ui/settings.rs`
- [X] T055 [US5] Show the `focus_ring` outline only while `InputFocusVisible` is set, in `src/presentation/ui/widgets.rs`
- [X] T056 [US5] Map Up/Down to focus movement and Left/Right to stepping the focused stepper, and make Enter and Space activate the focused action without also producing a swing, in `src/presentation/ui/input_map.rs`
- [ ] T057 [US5] Record a keyboard-only walkthrough and a mouse hover and pressed check in every theme in `tests/browser-smoke.md` (2026-12-12: not itemized; the project owner accepted the feature after a full playthrough, see the sign-off in `tests/browser-smoke.md`)

**Checkpoint**: All five stories are complete.

---

## Phase 8: Polish and Release Gates

**Purpose**: Prove the success criteria across themes, sizes, and browsers.

- [X] T058 Run the theme audit grep from `specs/002-unified-game-ui/quickstart.md` and fix any literal left under `src/presentation/ui/` (SC-001)
- [X] T059 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test`, and record the counts in `specs/002-unified-game-ui/quickstart.md` (SC-008)
- [X] T060 Measure `.wasm` file-size growth (already compressed; do not re-gzip) plus font bytes against the T001 baseline, and record the result against the 5% budget in `specs/002-unified-game-ui/quickstart.md` (SC-007)
- [ ] T061 Run the browser walkthrough matrix for SC-006 (four themes × three interface sizes × 960x540, 1280x720, 1920x1080, and 2560x1440, in Chrome; spot-check Edge and Firefox at 1280x720 Medium in every theme) and record it in `tests/browser-smoke.md` (SC-004, SC-006) (2026-12-12: not itemized; the project owner accepted the feature after a full playthrough, see the sign-off in `tests/browser-smoke.md`)
- [ ] T062 Measure frame rate and swing feedback latency in the heaviest theme as in spec 001 T063, and time a theme switch and an interface-size switch against SC-010, recording the results in `tests/browser-smoke.md` (2026-12-12: not itemized; the project owner accepted the feature after a full playthrough, see the sign-off in `tests/browser-smoke.md`)
- [X] T063 Remove dead code left from the spec 001 UI (unused `UiAction` variants, string helpers) in `src/presentation/ui/mod.rs` and `src/presentation/animation.rs` (2026-12-11: nothing left; every `UiAction` variant has a producer, the spec 001 status/summary/hint text, action buttons, result banner, and string-keyed feedback helpers were already removed, and the R1 `bevy_ui_widgets`/`ui_picking` features are not enabled)
- [X] T064 Set the spec status to Complete after the gates pass in `specs/002-unified-game-ui/spec.md` (2026-12-12: set to Complete on owner acceptance; automated gates T058-T060 pass, browser gates partly recorded)

---

## Dependencies and Execution Order

### Phase Dependencies

- Setup (Phase 1) has no dependencies. T002 decides the R1 path used by T018.
- Foundational (Phase 2) depends on Setup and blocks every user story.
- US1 (Phase 3) depends only on Foundation. It is the MVP.
- US2 (Phase 4) depends on Foundation; it can run alongside US1, but both touch `ui/mod.rs` (T023, T032),
  so merge those two tasks one after the other.
- US3 (Phase 5) depends on Foundation and reuses US1's HUD file; do it after US1.
- US4 (Phase 6) depends on US2 (T048 adds to its panels) and on Foundation's theme layer. T042 waits on
  owner approval to download fonts; T044-T047 can proceed with the default face until fonts arrive.
- US5 (Phase 7) depends on US2 and US4 because it orders focus across their panels.
- Polish (Phase 8) depends on every story included in the release.

### Within Each Story

- Tests first; confirm they fail.
- Theme tokens and roles come before the screens that use them.
- Each story ends with a recorded browser check.

### Parallel Opportunities

- T004-T008 are all in different files and can be written together.
- T013 and T014 run in parallel after T011.
- Once Foundation is done, US1 (`hud.rs`) and US2 (`screens.rs`, `web/index.html`) can proceed in
  parallel, except for the `ui/mod.rs` cleanups noted above.
- In US4, T042 (fonts), T046-T047 (`settings.rs`), and T050-T051 (web shell) touch different files.

### Parallel Example: Foundation Tests

```text
Task T004: Pitch-number and swing-log tests in src/app.rs
Task T005: Settings v2 storage tests in src/platform/persistence.rs
Task T006: Keyboard-map tests in src/presentation/ui/input_map.rs
Task T007: Theme completeness and contrast tests in src/presentation/theme.rs
Task T008: SC-008 determinism regression in tests/round_flow.rs
```

### Parallel Example: P1 Stories

```text
Task T021: Scoreboard HUD in src/presentation/ui/hud.rs
Task T027: Shared menu frame in src/presentation/ui/screens.rs
Task T033: Themed loading-page bootstrap in web/index.html
```

---

## Implementation Strategy

### MVP First (User Story 1)

1. Complete Setup, including the size gate (T002).
2. Complete Foundation. The game should look and play exactly like spec 001.
3. Complete US1 and validate the scoreboard in the browser.

### Incremental Delivery

1. US1 + US2 (both P1): the minimum release that replaces the spec 001 interface.
2. US3: timing meter and themed callout.
3. US4: settings menu and all four themes. This is the largest phase and needs font approval.
4. US5: full keyboard access.
5. Polish gates across every theme, size, and browser.

### Notes

- Never edit `src/game/`; SC-008 and T008 guard this.
- HUD entities must stay non-pickable so every click during a pitch is a swing (FR-005).
- Commit after each task or logical group, and record browser findings with browser, viewport, input
  method, theme, and size, as the constitution requires.
