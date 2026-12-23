---

description: "Task list for spec 010, hit feel"
---

# Tasks: Hit Feel

**Input**: Design documents from `/specs/010-hit-feel/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: Included. The success criteria are mostly measured ones, and the `Rules the tests enforce` lists in
[contracts/](contracts/) hold them. Where a story has its own test tasks, write them first and confirm they fail. Elsewhere a
task writes its tests before its code.

**Organization**: Grouped by user story. Each story ends with a playtest and can be released on its own. US1 comes first. The iPhone
recording (T011 to T013) depends on none of it, so the owner can do it whenever it suits.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependency on an incomplete task)
- **[Story]**: User story label (US1–US3) for story-phase tasks
- Every task names its exact file path
- Every task leaves the project compiling and its tests passing, apart from tests written first and still waiting for their
  story. A task that changes a shared type or function updates every caller and test it breaks in the same task, even in files
  it does not name
- **No task edits `src/game/` or any recorded pitch, hit, flight or sample round value** (FR-002, SC-004)

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Confirm the starting point.

- [x] T001 Run `cargo test`, fmt, clippy and the wasm check on the unchanged code, `tests/round_flow.rs` included, and compare the counts with the baseline in `specs/010-hit-feel/quickstart.md`. Correct the table if they differ

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: One replay clock in place of the constant, proven to change nothing. US1 needs it; US2 and US3 do not.

- [x] T002 In `src/app.rs`, add `ReplayPace` at a constant rate of 3 with today's end step, and make the rules' dwell, the drawn ball, its spin, `FlightDisplay`, `HitFlightCue` and `FlightReplay` use it in place of `FLIGHT_PLAYBACK_RATE`, drawing the ball between path points (data-model.md `ReplayPace`, data-model.md `Types that use it`; research R2). Update `src/presentation/plate_view.rs`, `src/presentation/camera.rs` and `src/presentation/animation.rs` to ask it. Test first that at a constant 3 the shown points, end step and dwell equal v0.3.0's for every hit of the sample. Spec 009's camera hash in `the_high_camera_is_exactly_the_one_of_v0_2_0` must pass unedited, and the game must play exactly as before. Done 2026-12-16: the dwell rounds up where v0.3.0 rounded down, so a hit can last one step (8 ms) longer

**Checkpoint**: nothing has changed on the screen, and the speed now lives in one place.

---

## Phase 3: User Story 1 - The ball jumps off the bat, then glides (Priority: P1) 🎯 MVP

**Goal**: Every hit leaves the bat as fast as today, eases into a glide, and lands where it always would have.

**Independent Test**: Play a round and watch one of each kind of hit. Each leaves the bat as fast as today, takes longer to land, and
lands at the same spot for the same score.

### Tests for User Story 1 ⚠️

> Write these first and confirm they fail at the constant rate, apart from the ones that already hold.

- [x] T003 [US1] In `src/app.rs`, test the pace over the sample at each strength: the first 6 steps' distance, no visible step in speed, the times to the fence and to the ground, the end step for each kind of hit, the ball never held still in the air before the next pitch's pause, a grounder's whole roll shown, and the extra time of a ten-swing round (contracts/glide.md `Rules the tests enforce`; FR-001, FR-003, FR-006, SC-002, SC-003, SC-005)
- [x] T004 [US1] In `src/app.rs`, test what goes with it: the spin per step follows the points shown, the marker shows on the first step that reaches the landing, an early swing's glide starts only once the ball leaves the bat, a pause in the middle of a hit freezes and resumes it exactly, a restart or the title drops it, and the tenth hit is shown in full before the results (FR-004, FR-005; spec.md `Edge Cases`)
- [x] T005 [P] [US1] In `src/presentation/plate_view.rs`, measure the smoothness check's angles with `atan2` in place of the rounding formula, keeping every limit. It must pass at the constant rate first (research R5)

### Implementation for User Story 1

- [x] T006 [US1] In `src/app.rs`, switch on the glide at medium: the eased rate, the higher rate for the slowest hits, and the end after a landing (data-model.md `Glide`, `ReplayPace`; research R1 and R3). Make the spin follow (research R4). In the same task, in `src/presentation/plate_view.rs`, set `RETURN_STEPS` to 66 and record the camera hash again, once, saying in its comment that the glide changed the follow and that the pitch shot's part did not change (research R5; FR-008). T003–T005 pass
- [x] T007 [US1] Create `src/platform/page.rs` with the trial's strength read from the page's address, and use it in `src/app.rs` (research R6; FR-007). The trial is gone since T010. Native builds take medium. Test the reading of each value and of anything else
- [x] T008 [US1] Run `cargo test`, fmt, clippy, the wasm check and the Playwright smoke run, giving the full-round test in `tests/e2e/smoke.spec.js` more time if it needs it. Confirm that every recorded value in `src/game/` and `tests/round_flow.rs` passes unedited (FR-002, SC-004). Film a home run, pop-up and grounder at each strength in both views and look for stutter, jumps, the ball leaving the view, and the ball stopping in the air. Done 2026-12-16: 565 tests and 25 round tests, Playwright 23 passed and 1 skipped as before. Filmed in Windows Chrome: home runs (light, medium), fly (strong), line drives and grounders (medium, strong), a foul, over both views. No pop-up came up, and not every kind at every strength; the tests cover those
- [ ] T009 [US1] Owner playtest, `The glide` steps in `specs/010-hit-feel/quickstart.md`, on the PC and the phone. Record every strength's verdict, the pick, the wait after a landing, and whether "HOME RUN" at the contact spoils the flight, in `tests/browser-smoke.md` (FR-007, SC-001). If the owner wants that text moved, write it up as its own change. If the pick misses SC-002, SC-003 or SC-005, change the target in `specs/010-hit-feel/spec.md` with the reason. Picked 2026-12-16: medium, with light and today's speed as a setting. The wait after a landing and the result text were not answered. **Open**: the record lacks the browser, device, viewport and input (constitution); ask the owner
- [x] T010 [US1] In `src/app.rs` and `src/platform/persistence.rs`, replace the trial with the saved Ball flight setting (Natural, Quick, Turbo; settings version 7), and remove the strong one, the address reading and `src/platform/page.rs`. Add its row in `src/presentation/ui/settings.rs`, with T021's check and T023's phone layout, which the ninth row needs (FR-007)

**Checkpoint**: hits glide at the strength the owner picked. Releasable.

---

## Phase 4: User Story 2 - No freeze when play starts on an iPhone (Priority: P2)

**Goal**: Nothing freezes from the Start press on. Whatever is slow happens behind the loading screen.

**Independent Test**: On the owner's iPhone, open the game in a private tab, press Start and play one round with the recording
script on. No pause over a tenth of a second is listed. In the test browser, the first hit pauses no longer than later ones.

### Find the cause first

- [x] T011 [P] [US2] In `tests/t062-perf-console.js`, list every pause while the page is in view with what happened around it, and count what the frame rate table leaves out (contracts/loading-and-pauses.md `The recording script`; FR-009). Check it in the test browser on v0.3.0: it must list the first hit's pause of about 360 ms and name the first use of new graphics programs, leave out time when the page was hidden, and work from a bookmark

> T012 and T013 are the owner's part. They need T011 only.

- [x] T012 [US2] Build the two bookmarks from T011's script and hand them to the owner with the `Recording the freeze` steps of `specs/010-hit-feel/quickstart.md`. If bookmarks prove awkward, serve a test page with the script built in. Done 2026-12-16 as the served test page, which has a Report button: easier than pasting a 25,000 character bookmark on a phone. `tests/perf-bookmark.js` still makes the one bookmark that starts and reports
- [ ] T013 [US2] Owner recording on the iPhone with v0.3.0, with sound and muted. Record both reports, the cause they point to, and which row of research R7's table applies, in `tests/browser-smoke.md` and in `specs/010-hit-feel/research.md` (FR-010). If nothing in the table explains it, or the look would have to change, stop and ask the owner (FR-014). Tried once 2026-12-16 over the home network: no freeze, no report sent. **Open**: the published site, with sound and muted

### Tests for User Story 2 ⚠️

> Planned after T013. Built before it on 2026-12-16, with the owner's go-ahead, since research R7 has R8 built even if the iPhone shows no
> pause. So the iPhone's cause is still not known, and T013, T018 and T020 stay open.

- [x] T014 [P] [US2] In `tests/e2e/smoke.spec.js`, test that the loading screen is still up when the canvas first exists, that Enter, and a tap on Start, pressed the moment it goes starts a round, and, in Chromium without the graphics card, that the first hit and the first change of camera pause at most 50 ms longer than the second (contracts/loading-and-pauses.md `Rules the tests enforce`; FR-013, SC-006a)
- [x] T015 [P] [US2] In `src/presentation/prepare.rs`, new, test that every mesh that starts hidden gets one stand-in, the streak included, that none is left afterwards, that `AssetsReady` waits for it and is sent after 10 seconds at the latest, and that settings, snapshot and rule clock do not change (FR-011)

### Implementation for User Story 2

- [x] T016 [US2] In `src/presentation/prepare.rs`, draw the hidden pieces once in the plate view and once in the side view while the game loads (both at once since T019), and make `AssetsReady` in `src/app.rs` wait for it (data-model.md `Preparing`, research R8; FR-011). It must not save or change any setting to show the side view
- [x] T017 [US2] In `src/platform/page.rs`, created again if T010 removed it, and `web/index.html`, keep the loading screen over the canvas until the game marks the page ready, with its message and a bar that moves while the page is busy, or stands still with reduced motion. Add the `Element` feature of `web-sys` in `Cargo.toml` (data-model.md `Page state`; contracts/loading-and-pauses.md `Loading`; FR-012, FR-013). Check both failure screens still show with a working Retry, with sounds blocked and with the `.wasm` blocked. Also: the offline copy starts only once the game is up, and reuses the download the page has made
- [ ] T018 [US2] **Only if T013 points at sound**: in `src/presentation/animation.rs`, start each sound once at zero volume on the first tap or key (contracts/loading-and-pauses.md `If the recording points at sound`). Otherwise mark this `skipped`. Reopened 2026-12-17: it was marked skipped with no recording to go by
- [x] T019 [US2] Run the gates as in T008. Compare screenshots of the title, a pitch, a hit and a landing with v0.3.0's: the look must be the same (FR-014). Time opening the game on the owner's PC in Windows Chrome, with and without saved graphics data, against v0.3.0 (SC-007), and check an offline visit still loads. Done 2026-12-16, numbers in research R8. Finished 2026-12-17: preparing made later visits 0.50 s slower than v0.3.0, so both views are now prepared at once. First visits are 0.20 s slower and later ones 0.21 s, within SC-007. 574 tests and 25 round tests, Playwright 29 passed and 7 skipped with no retries
- [x] T034 [US2] In `tests/e2e/smoke.spec.js`, with the offline worker allowed and a browser profile on disk, test that a first visit asks for the `.wasm` once, that the title shows and a round starts with the server off, and that a newer build replaces the old copy (contracts/loading-and-pauses.md `Rules the tests enforce`; FR-020, SC-011). It must fail on v0.3.0's `web/` files. Done 2026-12-17: the test has its own server (counts what is asked, goes off, serves a newer build under new names) and a profile on disk. With GitHub Pages' ten-minute cache the update visit may still show the old page while the worker fetches the newer build, which the next visit plays; the test checks that. On v0.3.0's files (`DERBY_DIST=~/.cache/derby-v030-dist`) it fails: the `.wasm` is asked for twice. The freeze test now also fails if its first swing missed (the MISS callout's color at the top of the screen)
- [x] T035 [US2] Before any release of US1 or US2: the `Every browser, by hand` steps of `specs/010-hit-feel/quickstart.md` in Chrome, Firefox and Edge, with the Ball flight row by keyboard and mouse, recorded in `tests/browser-smoke.md` with browser, viewport, input and result (constitution: input validated on the target browsers; FR-012, FR-013, FR-019, SC-012). Safari by touch is with T020, on the owner's iPhone. Checked by a script first, 2026-12-17, headless on the owner's PC (GTX 980), keyboard only: in Chrome 159, Edge 159 and Firefox 161/162 the loading screen covers the canvas, Start at once starts a round, the first hit and first camera change show no frame over 35 ms, Ball flight steps both ways and is kept after a reload, and with the server off the title shows and a round starts. **Firefox opens slower**: 16.0 s to a working title against v0.3.0's 8.4 s, on every visit, as Firefox keeps no graphics programs between visits and each big one takes about 4 s. v0.3.0 instead froze 7.8 s at the first camera change there; the new build does not. Accepted by the owner 2026-12-17 (spec.md SC-007). Done 2026-12-18: the owner counted these runs in place of the pass by hand ("Yes, count them"), recorded in `tests/browser-smoke.md`
- [ ] T020 [US2] Owner check, `After the fix` steps of `specs/010-hit-feel/quickstart.md`. The iPhone needs the published site or the phone access of spec 006's quickstart, so agree with the owner how to get this build there. Include the `Every browser, by hand` steps, by touch in Safari (SC-012). Record the report in `tests/browser-smoke.md` (SC-006). If a pause is still listed, go back to T013 with the new report

**Checkpoint**: the owner's iPhone plays a first round without a freeze. Releasable.

---

## Phase 5: User Story 3 - See the hit from the side (Priority: P3)

**Deferred** (owner, 2026-12-18, after v0.4.0 shipped User Stories 1 and 2): "put it on a list of todo for later not now".
Nothing below is started apart from T021 and T023, which shipped with T010. Pick it up from here when the owner asks.

> **Changed by spec 011**: version 8 of the settings went to the batter's and pitcher's hands, so T024 now adds `hit_view` as
> **version 9**, reads versions 1 to 8, and tests versions 0 and 10 as the unreadable ones. Settings is in tabs, so T026 must pick a
> tab for "After a hit" (Camera is in Video, Ball flight in General) and check that tab's fit; its row counts below are out of
> date. The side view is mirrored for a left-handed batter, so T022 and T028 cover both hands. See
> [settings-rows.md](../011-handedness/contracts/settings-rows.md) and
> [mirror-figures.md](../011-handedness/contracts/mirror-figures.md).

> **Changed by spec 012**: version 9 went to the bat, so T024 now adds `hit_view` as **version 10**, reads versions 1 to 9, and tests
> versions 0 and 11 as the unreadable ones. See [customization-tab.md](../012-wood-aluminum-bats/contracts/customization-tab.md).

> **Changed by spec 013**: version 10 went to the team color and the skin tone, so T024 now adds `hit_view` as **version 11**, reads
> versions 1 to 10, and tests versions 0 and 12 as the unreadable ones. See
> [team-and-skin.md](../013-better-player-models/contracts/team-and-skin.md).

**Goal**: A Settings choice that shows hits from the side and pitches from behind the plate, on a Settings panel that fits every
phone.

**Independent Test**: Turn the choice on, play a round in the plate view, and hit each kind of ball. Each hit is seen from the side, and
each pitch from behind the plate. Turn it off: the follow camera is back.

### Tests for User Story 3 ⚠️

> Write these first and confirm they fail.

- [x] T021 [P] [US3] In `src/presentation/ui/settings.rs`, lay out Settings in every theme and size on the four screens of `src/presentation/ui/layout_support.rs`, with every value of every row, and check it with `assert_menu_fits` and the 44-pixel touch buttons. Today 15 of 48 fail (contracts/view-after-hit.md `Rules the tests enforce`; FR-019, SC-009). Done with T010
- [ ] T022 [P] [US3] In `src/presentation/camera.rs`, test the shown view as a pure function over every combination of settings, reduced motion and moment, that every hit of the sample stays in view from contact until it ends at 16:9, 4:3 and the phone sizes, and that the plate view is back before every windup. Include pause, restart, the title and the last swing during a hit, C and H before the cut, after it and after C has dropped it, "After a hit" and Camera changed from the pause menu during a hit (contracts/view-after-hit.md; FR-016 to FR-018, SC-008)

### Implementation for User Story 3

- [x] T023 [US3] In `src/presentation/ui/settings.rs` and `src/presentation/ui/screens.rs`, rearrange Settings on short screens: Back and Restore defaults on the heading's line, full width, no volume bar, and rows closer together under 600 high (contracts/view-after-hit.md `Settings on a short screen`, research R10). T021 passes with today's eight rows. Update spec 006's compact layout tests with it. Focus order must match what is read. Done with T010, with nine rows
- [ ] T024 [US3] In `src/platform/persistence.rs`, add `HitView` and `hit_view` to `PlayerSettings` as version 8, with its reading rules. Write the tests first: round trips, versions 1 to 7 with every field kept, a real v0.3.0 value, a version 7 value with each Ball flight, a stray or unknown value, versions 0 and 9, and restore defaults (data-model.md `PlayerSettings.hit_view`, `PlayerSettings.schema_version`, `HitView`; contracts/view-after-hit.md `The setting`; FR-015). Update the version expected in `tests/e2e/smoke.spec.js`
- [ ] T025 [US3] In `src/presentation/camera.rs`, add `ShownView` with the cut and make the camera use it. Preparing draws both views whatever the settings, with a camera of its own, and needs no change. In `src/presentation/ui/input_map.rs`, make C drop the cut and H do nothing while the side view is shown because of `hit_view` (data-model.md `ShownView`; FR-018). In the same task make `src/presentation/animation.rs`, `src/presentation/pitch_view.rs` and `src/presentation/figures.rs` use it in place of the setting (data-model.md `ShownView`, research R9; FR-016, FR-017). T022 passes, and with Follow camera chosen every pose is as before
- [ ] T026 [US3] In `src/presentation/ui/settings.rs`, add the "After a hit" row between Camera and Ball flight, by keyboard, mouse and touch, with ten rows in two columns of five on phones (data-model.md `Settings rows`; FR-015). T021 passes with it. On desktop it makes nine rows: check 960x540
- [ ] T027 [US3] In `tests/e2e/smoke.spec.js`, start from a real v0.3.0 save and check that every choice is kept, and take screenshots of Settings on every device and of a hit with the side view chosen. Look at them
- [ ] T028 [US3] Run the gates as in T008. Film a home run, grounder, foul and pop-up with the side view chosen, with and without reduced motion, and look at the moment of the cut
- [ ] T036 [US3] Before releasing US3: step 3 of `Every browser, by hand` in `specs/010-hit-feel/quickstart.md` for the "After a hit" row, with C and H during a hit, in Chrome, Firefox and Edge, recorded in `tests/browser-smoke.md` (constitution; FR-015, FR-018, SC-012). Safari by touch is with T029
- [ ] T029 [US3] Owner playtest, `The side view after a hit` steps of `specs/010-hit-feel/quickstart.md`, on the PC and the phone, recorded in `tests/browser-smoke.md`. Tune `HIT_VIEW_CUT_STEPS` if asked and update data-model.md

**Checkpoint**: hits can be seen from the side, and Settings fits every phone. Releasable.

---

## Phase 6: Polish & Cross-Cutting Concerns

- [ ] T030 [P] Add short "changed by spec 010" notes, pointing to `specs/010-hit-feel/contracts/`, in `specs/005-plate-view-camera/spec.md` (FR-018), `specs/005-plate-view-camera/contracts/plate-view.md` (the return), `specs/005-plate-view-camera/contracts/camera-setting.md`, `specs/004-player-models/contracts/contact-display.md` (the replay), `specs/006-touch-mobile-controls/contracts/touch-ui.md` (Settings), `specs/006-touch-mobile-controls/contracts/web-shell.md` (the loading screen), `specs/001-browser-home-run-game/contracts/pwa-shell.md` (when the offline copy is made) and `specs/009-plate-view-clarity/contracts/camera-height.md` (storage).
- [ ] T031 Run the `Release gates` in `specs/010-hit-feel/quickstart.md`: fmt, clippy, `cargo test`, the wasm check, Playwright, frame rate on a computer and a phone, and `.wasm` growth against the budget. Record the results there (SC-010)
- [ ] T032 Check every theme, reduced motion, both views and pausing in the middle of a hit, with both choices after a hit, on desktop and an emulated phone. Record it in `tests/browser-smoke.md`
- [ ] T033 Set the status in `specs/010-hit-feel/spec.md` to Complete, with any accepted exceptions, and tick every finished task in this file. No release while T034 or T035 is open

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: none.
- **Foundational (Phase 2)**: after Phase 1. Only US1 needs it.
- **US1 (Phase 3)**: after Phase 2.
- **US2 (Phase 4)**: T011 needs nothing. T014 to T017 were built before the owner's recording (T013); T018 and T020 wait for it. T034 and
  T035 need nobody and come before any release, US1's included, since both are on one branch. Independent of US1 in code.
- **US3 (Phase 5)**: after Phase 1 in code. Built after US1, so that the owner judges the side view with the glide, and better after
  US2, so that the first cut does not pause.
- **Polish (Phase 6)**: after the stories you ship.

### Within Each User Story

- US1: T003, T004 and T005 → T006 → T007 → T008 → T009 (owner) → T010.
- US2: T011 → T012 → T013 (owner) → T014 and T015 → T016 → T017 → T019 → T034 → T035 → T018 if needed → T020 (owner). T013 is still open.
- US3: T021 and T022 → T023 → T024 → T025 → T026 → T027 → T028 → T036 → T029 (owner).

### Parallel Opportunities

- T005 beside T003 and T004.
- T011, T012 and T013 beside all of US1: the owner can record the freeze while the glide is built.
- T014 and T015. T021 and T022.
- T030 beside T031 and T032.

---

## Parallel Example: User Story 1 and the recording

```text
Task: "The pace's tests in src/app.rs" (T003)
Task: "Small angles by atan2 in src/presentation/plate_view.rs" (T005)
Task: "List every pause in tests/t062-perf-console.js" (T011)
```

---

## Implementation Strategy

### MVP First (User Story 1)

1. Phase 1 and 2: the replay clock, with nothing changed on the screen.
2. Phase 3: the glide, the owner's pick.
3. **Stop and validate**: releasable on its own.

### Incremental Delivery

1. US1 → the owner picks a strength → release if wanted.
2. US2 → recording, fix, recording → release if wanted.
3. US3 → playtest → release.

### Where the work waits for the owner

T009 (what the glide was played on), T013 (record the freeze), T020 (check the fix), T029 (the side view).

---

## Notes

- T034 to T036 were added by the analyze step on 2026-12-17, and T009, T018 and T019 reopened. They stand where they are to be done.
- Commit only when the owner asks.
- A playtest records what the owner said, not what was expected.
- Throwaway builds use their own folder outside the repository, never the project's `target`.
