# Implementation Plan: Hit Feel

**Branch**: `010-hit-feel` | **Date**: 2026-12-16 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/010-hit-feel/spec.md`

## Summary

Hits jump off the bat as today, then glide. The freeze on the first hit goes away. A new choice shows hits from the side.

- **The glide**: the replay starts at today's 3 times real speed and eases to about 1.5 within a quarter of a second. Only the
  picture changes. The owner plays three strengths and picks one (research R1, R6). Picked: medium, as the default of a Ball flight
  setting (Natural, Quick, Turbo).
- **After a landing** the game waits three quarters of a second, not until the ball has stopped, and the ball keeps moving (R3).
- **The freeze** is recorded on the owner's iPhone first. The likely fix draws everything a hit needs once, behind the loading screen.
  In the test browser that cut the first hit's pause from about 360 ms to about 50 (R7, R8).
- **The side view after a hit** is a new Settings row. The view cuts 0.15 s after the contact and is back before the next windup (R9).
- **Settings on phones** gets room for the two new rows by putting Back and Restore defaults beside the heading. That also fixes the 15 of
  48 layouts that overflow today (R10).

All of this was tried and measured in a throwaway copy of the game before planning.

## Technical Context

**Language/Version**: Rust 1.98.0; edition 2024 (unchanged)

**Primary Dependencies**: Bevy 0.20.1, serde / serde_json, web-sys 0.3.107, Trunk 0.22.2. No new crates. `web-sys` gains the
`Element` feature.

**Storage**: Browser local storage. `derby.settings` goes to version 7 (Ball flight), then 8 (the view after a hit). Records are unchanged.

**Testing**: `cargo test`, listed in [contracts/](contracts/). Playwright for the loading screen and the pauses. The owner's iPhone for
the freeze, and the owner's playtests in [quickstart.md](quickstart.md).

**Target Platform**: unchanged from spec 009. Chrome 140+ and Firefox 141+ desktop, Edge verified; Chrome for Android; Safari on iOS
and iPadOS 18+; WebAssembly on GitHub Pages; native desktop for development.

**Project Type**: Single-package Rust/Bevy game with a static PWA shell (unchanged)

**Performance Goals**: 60 fps on the test devices. No pause over 100 ms in a round on the owner's iPhone. First hit in the test browser
at most 50 ms slower than the second.

**Constraints**:
- `.wasm` growth ≤ 188,452 bytes (2% of 9,422,633). The trial grew 7,504.
- Opening the game on the owner's PC takes at most 0.25 s longer. Not met yet (T019).
- No new image, font or sound assets.
- No edits in `src/game/`. Recorded pitches, hits, flights and sample rounds are not touched.
- The game's look does not change.

**Scale/Scope**: 3 user stories, 20 functional requirements. One replay clock in place of a constant, one preparing step, two new
settings, one rearranged panel.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-checked after Phase 1 design.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. Browser-first playability | PASS | The freeze and the loading screen are browser work, checked in Playwright and on the owner's iPhone. The new rows work by keyboard, mouse and touch |
| II. Client-only by default | PASS | Local storage only; older settings carried over. The recording stays on the phone until the owner copies it |
| III. Vertical slices | PASS | Each story can be released alone; US1 first |
| IV. Deterministic, testable rules | PASS | No rule changes. The pace and the shown view are pure functions of the rule step and the cues |
| V. Performance and simplicity | PASS | No crates or assets. One new file, for preparing. The sound part is built only if the recording calls for it |
| Delivery: PWA and offline | PASS | The shell's loading screen changes; the offline copy is made later, and a test covers it (T034) |
| Delivery: input validated on targets | PASS once T035 and T036 are done | A Start press as the title appears is tested by key and touch. The new rows and the loading screen are checked by hand in Firefox, Edge and Safari |
| Delivery: licensing | PASS | Nothing added |
| Delivery: budgets recorded | PASS | Above and in the quickstart |
| Workflow: focused tests and recorded findings | PASS | A test per measured rule; recordings, playtests and the owner's pick written down, with browser, screen and input (T009 still lacks them) |

**Checked again 2026-12-17**, by the analyze step that should have come before building: the two rows above were not covered by any task.
They are now.

Post-design re-check (after Phase 1): still PASS. Measuring changed the spec in these places:
- A home run's "landing" is where it clears the fence, not where it comes down. SC-002 and FR-006 now say so (R3).
- The result text, distance and cheer appear at the contact today and stay there. FR-005 and the landing scenario said otherwise.
- The first change of camera view pauses as long as the first hit in the test browser. SC-006a now covers it (R7).

## Project Structure

### Documentation (this feature)

```text
specs/010-hit-feel/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── checklists/
│   └── requirements.md
├── contracts/
│   ├── glide.md               # the replay's pace, the landing, the trial
│   ├── loading-and-pauses.md  # the recording script, the loading screen, preparing
│   └── view-after-hit.md      # the setting, the cut, Settings on phones
└── tasks.md                   # created by /speckit-tasks
```

### Source Code (repository root)

```text
src/
├── app.rs                # ReplayPace and its users; AssetsReady waits for preparing
├── platform/
│   ├── persistence.rs    # BallFlight, settings version 7; HitView, version 8
│   └── page.rs           # new: marks the page ready
└── presentation/
    ├── prepare.rs        # new: draws the hidden pieces once while loading
    ├── plate_view.rs     # the follow on the new pace; a longer return
    ├── camera.rs         # ShownView and the cut
    ├── animation.rs      # marker on the new pace; flash and ball size by the shown view
    ├── pitch_view.rs     # box, ring and path line by the shown view
    ├── figures.rs        # catcher by the shown view
    └── ui/
        ├── settings.rs   # the two new rows; the phone arrangement
        └── screens.rs    # the heading line with buttons

web/index.html                # the loading screen covers the canvas until the game is ready; the offline copy starts then
web/initializer.js            # says when the download is over
web/service-worker.js         # reuses what the page has downloaded
tests/t062-perf-console.js    # lists every pause
tests/e2e/smoke.spec.js       # loading, Start at once, first-hit and first-switch pauses, the v0.3.0 settings update, one download, offline
tests/browser-smoke.md        # spec 010 recordings and playtests
```

**Structure Decision**: Same single-package layout, with two small new files: `prepare.rs`, which touches no other presentation
code, and `page.rs` beside the other browser calls. Everything else goes where that thing already lives.

## Build Order

Each step leaves the game playable and the tests passing:

1. **The pace**, at a constant rate of 3, in place of the constant. Every test passes unedited, spec 009's camera hash included.
2. **US1**: switch on the glide with its trial strengths. Playtest, the owner's pick, and the other strengths removed.
3. **US2**: the script. The owner's recording on the iPhone. Then the fix it points to, and another recording.
4. **US3**: the shown view and the cut, storage, the row, and Settings on phones. Playtest.
5. **Finish**: checks by hand in each browser, size, notes on the older contracts this changes, and the release gates.

The script (step 3) does not depend on US1, so the owner can record the iPhone at any time.

## Risks

| Risk | Plan |
|------|------|
| The glide still feels slow, as in the shelved trial | Three strengths and today's, side by side, on the PC and the phone, before anything else is built on it |
| The iPhone's freeze has another cause | It is recorded before the fix, with and without sound (R7). If neither explains it, work stops for the owner's decision |
| Bookmarks with scripts prove awkward on the iPhone | A test page with the script built in, served as in spec 006's quickstart |
| Preparing hangs or fails on some browser | It gives up after 10 seconds and the game goes on |
| "HOME RUN" at the contact spoils the longer flight | Asked in US1's playtest. Moving it would be its own small change |
| The cut is disorienting | Off by default. The moment is tuned in the playtest |

## Complexity Tracking

No constitution violations to justify.
