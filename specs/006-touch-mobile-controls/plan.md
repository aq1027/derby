# Implementation Plan: Touch and Mobile Controls

**Branch**: `006-touch-mobile-controls` | **Date**: 2026-12-13 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/006-touch-mobile-controls/spec.md`

## Summary

Make the game fully playable by touch on phones and tablets held in landscape, while keyboard and
mouse play stays exactly as it is. Touches already reach the game as Bevy `Touches` and never as mouse
events (research R1), so a small pure state machine classifies each touch once, by where it started,
as a control, load-zone or swing-zone touch, and feeds the existing load and swing signals (R2). Every
load rule then applies to touch unchanged. On-screen buttons are dead to touch today, so the shared
button widget learns to fire on a touch press (R3). Touch-only pieces (a pause control in the top-right
corner, fading "Load"/"Swing" zone labels, touch wording, a 44-pixel minimum touch size, and a Touch
zones Settings row) show from the start on phones and tablets and after the first touch elsewhere (R4,
R8, R9). The web shell blocks zoom, scroll, refresh, selection and callouts, keeps clear of notches,
follows the address bar, and resumes audio on the first gesture (R5, R10). Portrait shows a rotate
overlay and pauses the round (R6). Short screens get a compact menu layout so everything fits a phone
held sideways (R7). No rule changes; settings go to version 4.

## Technical Context

**Language/Version**: Rust 1.98.0; edition 2024 (unchanged)

**Primary Dependencies**: Bevy 0.20.1 (`Touches` and `TouchInput` are in the features already used),
serde / serde_json, web-sys 0.3.107 (existing `MediaQueryList`, `Window`), Trunk 0.22.2. No new crates
or web-sys features.

**Storage**: Browser local storage `derby.settings`, schema version 3 → 4 with one new field,
`touch_zones` ([contracts/touch-ui.md](contracts/touch-ui.md)); `derby.record` unchanged

**Testing**: `cargo test`: pure tests of touch classification, zone sides, the gesture state machine
(load start, hold, release, cancel, slide, multi-touch, same-step), and the input-mode rule; app tests
that feed `TouchInput` messages through Bevy's touch system for a touch round, a touch load, a touch on
the pause control, a tap on menu buttons, and no swing from a tap that starts or resumes play; settings
version 4 and migration tests; Touch zones row tests; compact layout selection tests; the spec 003
golden round and every existing test unchanged (SC-006). Browser and device checks in
[quickstart.md](quickstart.md), recorded in `tests/browser-smoke.md`.

**Target Platform**: Chrome 140+ for Android (phones and tablets) and Safari on iOS and iPadOS 18+ for
touch; Chrome 140+ and Firefox 141+ desktop, Edge verified, for keyboard and mouse (unchanged);
WebAssembly on GitHub Pages; native desktop for development

**Project Type**: Single-package Rust/Bevy game with a static PWA shell (unchanged)

**Performance Goals**: 60 fps for 95% of frames on the test phones and tablets during a round; a touch
swing shown within 100 ms of the touch (SC-002, SC-003); desktop figures unchanged. The gesture state
machine handles a few touches per frame.

**Constraints**: `.wasm` growth ≤ 186,912 bytes (2% of 9,345,597, R13); no new assets; rules,
timings, round flow and desktop layouts unchanged (FR-017, FR-020); landscape only on touch devices;
minimum touch target 44 logical pixels

**Scale/Scope**: 5 user stories, 27 functional requirements; one new presentation module (`touch.rs`)
and one platform module (`device.rs`); touch inputs into `input.rs` and the button widget; a pause
control, zone labels and touch wording in the HUD; a rotate overlay; a compact layout for short
screens; settings version 4 and a Settings row; web shell CSS, audio shim and manifest; perf script
touch support

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-checked after Phase 1 design.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. Browser-first playability | PASS | The feature exists to satisfy "keyboard, pointer, or touch input as required"; every story ends with a device check on Chrome for Android and Safari on iOS/iPadOS, plus a desktop regression pass |
| II. Client-only by default | PASS | One new local setting; no network; offline install checked on phones (US5) |
| III. Vertical slices | PASS | US1 (touch round: buttons, tap-to-swing, browser gestures blocked) is playable alone; US2 adds the load zone; US3 the pause control, touch sizes and Settings row; US4 is the PC regression gate; US5 install |
| IV. Deterministic, testable rules | PASS | No `src/game/` changes; touch feeds the same `LoadButtons` and swing request, so rules see identical inputs; classification and gestures are pure functions; the golden round guards it |
| V. Performance and simplicity | PASS | No crates or web-sys features; browser behaviour handled in shell CSS; phone performance measured before any change (R12); size checked against 2% |
| Delivery: PWA and offline | PASS | Manifest orientation set to landscape; offline checked on a phone |
| Delivery: input validated on targets | PASS | Touch validated on Android Chrome and iOS/iPadOS Safari before release (FR-022), results recorded |
| Delivery: licensing | PASS | No assets; the pause icon is drawn with nodes |
| Delivery: budgets recorded | PASS | Size, frame rate, latency and supported versions above and in quickstart |
| Workflow: focused tests and recorded findings | PASS | Pure tests for gestures and settings; device findings recorded with browser, device, viewport and input method |

Post-design re-check (after Phase 1): still PASS. The design touches presentation, platform and the
web shell only. Two findings shaped it: buttons ignore touch today (R3), and phone screens in landscape
are shorter than the smallest supported desktop window, which is why the compact layout keys on a
height below 540 and leaves every desktop layout alone (R7).

## Project Structure

### Documentation (this feature)

```text
specs/006-touch-mobile-controls/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── checklists/
│   └── requirements.md
├── contracts/
│   ├── touch-input.md      # classification, zones, gestures, load and swing signals, edge cases
│   ├── touch-ui.md         # input mode, pause control, zone labels, wording, touch size, Touch
│   │                       # zones row and settings version 4, rotate overlay, compact layout
│   └── web-shell.md        # viewport, CSS, safe areas, audio shim, manifest
└── tasks.md                # created by /speckit-tasks
```

### Source Code (repository root)

```text
src/
├── game/                       # unchanged (rules)
├── platform/
│   ├── device.rs               # NEW: touch-primary media query (wasm), false on native
│   └── persistence.rs          # TouchZones, settings version 4, migration from 1-3
└── presentation/
    ├── touch.rs                # NEW: TouchClass, zone sides, TouchGestures state machine,
    │                           # InputMode, and their tests
    ├── input.rs                # LoadButtons and the swing request take the touch signals
    └── ui/
        ├── widgets.rs          # buttons fire on a touch press; 44-pixel minimum in touch mode
        ├── hud.rs              # pause control, zone labels, touch controls reminder
        ├── screens.rs          # touch controls lists, rotate overlay, compact Title/Paused/Results
        ├── settings.rs         # Touch zones row; compact two-column rows
        └── mod.rs              # compact-layout rule, rotate overlay suspend

web/index.html                  # viewport-fit, touch CSS, safe-area padding, dvh, audio shim
web/manifest.webmanifest        # orientation landscape
tests/round_flow.rs             # unchanged expectations; a touch round added
tests/t062-perf-console.js      # touch swings counted by zone; touch_zones read
tests/browser-smoke.md          # spec 006 device records
```

**Structure Decision**: Same single-package layout. All touch interpretation lives in one new
presentation module, so how a finger becomes a load or a swing can be read and tested in one place
(principle V); `input.rs` only ORs its signals into the existing keyboard and mouse ones. The one
browser query lives in `platform/`, beside the existing reduced-motion query.

## Complexity Tracking

No constitution violations to justify.
