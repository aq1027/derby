# Implementation Plan: Catcher-View Camera

**Branch**: `005-catcher-view-camera` | **Date**: 2026-12-12 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/005-catcher-view-camera/spec.md`

## Summary

Add a second gameplay view, the catcher view, as the default, and keep today's side view behind a
Camera setting and the C key. The one gameplay camera takes either the side view's orthographic pose,
unchanged, or the catcher view's perspective pose (research R1). The catcher view's pose is a pure
function of the rule step and the cues the app already publishes, plus one new cue holding the hit's
shown flight (R2, R5), so it pauses with the game and every framing rule is a unit test. While a pitch
comes in, a still shot from low behind the plate centers the plate, with the batter in the left box and
the pitcher in the distance (R3). The catcher is not drawn in this view, and an unhit ball carries on
past the glove until it leaves the bottom of the screen (R4). After a hit the shot holds for 50 ms,
then the camera rises and turns from home to follow a smoothed, lagging aim at the ball, zooming for
deep hits (R5), and eases back once the ball is at rest, inside the time the round already waits (R6).
With reduced motion it cuts to one still raised shot fitted to the whole flight (R7). Settings go to
version 3 with `camera_view` (R9). No rule changes; the ball's replay speed stays 3x.

## Technical Context

**Language/Version**: Rust 1.98.0; edition 2024 (unchanged)

**Primary Dependencies**: Bevy 0.20.1 (perspective and orthographic projections are in the features
already used), serde / serde_json, Trunk 0.22.2. No new crates.

**Storage**: Browser local storage `derby.settings`, schema version 2 → 3 with one new field,
`camera_view` ([contracts/camera-setting.md](contracts/camera-setting.md)); `derby.record` unchanged

**Testing**: `cargo test`: pure tests of the catcher view's poses (framing at five viewports, pitch not
hidden, ball size and exit, follow band and landing marker for 31 contact steps × 200+ seeds,
smoothness, return before the windup, reduced-motion shot, no forward travel); app tests for the
`HitFlightCue`; settings version 3 and migration tests; C key and settings row tests; spec 004's camera
and figure tests and the spec 003 golden round unchanged (SC-007). Manual browser walkthrough in
`tests/browser-smoke.md`.

**Target Platform**: Chrome 140+ and Firefox 141+ desktop, Edge verified; WebAssembly on GitHub Pages;
native desktop for development (unchanged)

**Project Type**: Single-package Rust/Bevy game with a static PWA shell (unchanged)

**Performance Goals**: 60 fps for 95% of play at 1280x720 in both views and swing feedback within
100 ms (SC-006, SC-008). The catcher pose is a few vector operations per frame; the lagged aim averages
24 points.

**Constraints**: Compressed download growth ≤ 2% of the baseline (186,658 bytes, R13); no new assets;
rules, pre-pitch pause, result linger, and replay speed unchanged (FR-017, FR-018, SC-003); keyboard and
mouse only, with C as the one new key

**Scale/Scope**: 3 user stories, 20 functional requirements; one new presentation module
(`catcher_view.rs`), a view switch in `camera.rs`, one new app cue, catcher hiding and the unhit ball's
exit in the catcher view, settings version 3, a settings row, and a key

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-checked after Phase 1 design.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. Browser-first playability | PASS | Each story ends with a browser walkthrough step (quickstart); framing checked at 960x540 to 2560x1440 and every interface size |
| II. Client-only by default | PASS | One new local setting; no network or assets |
| III. Vertical slices | PASS | US1 (pitch shot, with the setting defaulting to it) is playable alone, hits flying off from the still shot; US2 adds the follow; US3 adds the switch back. The side view keeps working throughout |
| IV. Deterministic, testable rules | PASS | No rule changes; the camera reads cues the app publishes after the rules run (R2, R5); the golden round guards it (SC-007) |
| V. Performance and simplicity | PASS | No dependencies; pure pose functions in one module; the side view's code is untouched; size measured against 2% |
| Delivery: licensing | PASS | No assets |
| Delivery: budgets recorded | PASS | Size, frame rate, latency, and between-pitch time above and in quickstart |
| Workflow: focused tests | PASS | Settings migration and the new cue get focused tests; camera behavior is pure-function tested; browser checks cover rendering |

Post-design re-check (after Phase 1): still PASS. The one cross-layer addition, `HitFlightCue`, is
presentation data the app writes after the rules decide a hit, built from `FlightDisplay`, which spec
004 already uses for the drawn ball. No `src/game/` code changes. One spec revision came out of
research: FR-002a's ball-size cap goes from 5% to a quarter of the screen height, because the game's
enlarged ball cannot meet 5% from any low camera (R4).

## Project Structure

### Documentation (this feature)

```text
specs/005-catcher-view-camera/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── checklists/
│   └── requirements.md
├── contracts/
│   ├── catcher-view.md     # shots, constants, framing, follow, return, reduced motion, shake checks
│   └── camera-setting.md   # settings version 3, the Camera row, the C key, controls text
└── tasks.md                # created by /speckit-tasks
```

### Source Code (repository root)

```text
src/
├── game/                       # unchanged (rules)
├── app.rs                      # HitFlightCue published at a hit, cleared at each pre-pitch pause,
│                               # restart, and title
├── platform/persistence.rs     # CameraView, settings version 3, migration from 1 and 2
└── presentation/
    ├── catcher_view.rs         # NEW: constants, CatcherPose, pitch shot, follow, return, reduced-
    │                           # motion shot, narrow-window field of view, and their tests
    ├── camera.rs               # picks the view each frame; perspective or orthographic projection;
    │                           # shake along camera axes; side view code and tests unchanged
    ├── figures.rs              # catcher hidden in the catcher view
    ├── animation.rs            # unhit ball drawn on to the exit depth, then hidden, in the catcher view
    └── ui/
        ├── settings.rs         # Camera row (stepper) before Camera shake
        ├── input_map.rs        # C → ToggleCamera on the shortcut screens
        └── screens.rs          # "C - Camera view" in the title and pause controls lists

tests/round_flow.rs             # unchanged expectations; the golden round must still pass
tests/browser-smoke.md          # spec 005 walkthrough records
```

**Structure Decision**: Same single-package layout. The catcher view gets one new presentation module
holding its constants, pose math, and tests, so the camera's behavior is inspectable in one place
(principle V); `camera.rs` only chooses between it and the unchanged side view.

## Complexity Tracking

No constitution violations to justify.
