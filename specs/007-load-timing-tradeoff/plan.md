# Implementation Plan: Load Timing Tradeoff

**Branch**: `007-load-timing-tradeoff` | **Date**: 2026-12-14 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/007-load-timing-tradeoff/spec.md`

## Summary

Turn the load from a meter to fill into a choice. The time the load is held before the swing places it
in one of four fixed parts (research R1):

| Kind | Hold |
|------|------|
| none | no load |
| tap | under 0.35 s |
| perfect | 0.35 to 0.7 s, which loading at the release lands in |
| over | longer |

What each kind does:
- **Tap**: a little power (×1.045) and a ±8-step good-contact band instead of ±6, with the unloaded
  launch angle (R2).
- **Perfect**: exactly today's full load and sweet spot.
- **Over**: hits as hard as a perfect load, but sends the ball low (choppers) or very high (pop flies)
  (R3). One in eight well-timed overswings becomes a **crush**: 175 to 182 ft/s at a home-run angle,
  the longest hits in the game (R4).

A throwaway simulation of 12,000 swings per kind tuned every constant against SC-001 to SC-005 before
planning. Unloaded and perfect swings take exactly today's random draws, so their results don't change.
The spec 003 golden round, which is all unloaded, stays frozen as the SC-006 check, and a new loaded
golden round is recorded (R5, R6).

The meter becomes three marked parts with TAP, PERFECT and OVER (R8). The readout and results name the
load kind. A fair crush shows a CRUSHED! badge in the sweet-spot badge's slot (R10). The stale stage and
its batter sag are removed (R9).

## Technical Context

**Language/Version**: Rust 1.98.0; edition 2024 (unchanged)

**Primary Dependencies**: Bevy 0.20.1, serde / serde_json, web-sys 0.3.107, Trunk 0.22.2. No new crates
or features.

**Storage**: None changed. `derby.settings` and `derby.record` keep their formats. The swing log is
in memory only.

**Testing**: `cargo test`:
- Pure tests of the load parts, the tap contact band, each kind's launch, the crush rule and the draw
  order.
- Statistical tests for SC-001 to SC-005 at 10,000 seeded swings per kind.
- Regression tests that unloaded and perfect results equal values recorded before the change
  (FR-005, FR-009).
- The spec 003 golden round, unchanged.
- A new loaded golden round.
- Meter reading, readout, badge and results-text tests.

Browser checks: the Playwright smoke run (`tests/e2e`) for phone, tablet and desktop. The owner's
playtest goes in [quickstart.md](quickstart.md), recorded in `tests/browser-smoke.md`.

**Target Platform**: unchanged from spec 006. Chrome 140+ and Firefox 141+ desktop, Edge verified;
Chrome for Android; Safari on iOS and iPadOS 18+; WebAssembly on GitHub Pages; native desktop for
development.

**Project Type**: Single-package Rust/Bevy game with a static PWA shell (unchanged)

**Performance Goals**: unchanged; 60 fps on the test devices. The rules change runs once per swing, and
the meter adds one notch node.

**Constraints**:
- `.wasm` growth ≤ 187,736 bytes (2% of 9,386,813, R11).
- No new assets or sounds.
- Controls, round flow, scoring and the unloaded and perfect hit results are unchanged (FR-005, FR-009,
  FR-013, FR-014).
- Deterministic results (FR-010).

**Scale/Scope**:
- 3 user stories, 17 functional requirements.
- Rules: `hitting.rs` (LoadState, Contact band, launch by kind, crush, constants) and `swing.rs`
  (load timing with crush).
- Presentation: `hud.rs` (meter, badge, label), `ui/mod.rs` (load words), `screens.rs` (results),
  `figures.rs` (pose).
- Tests: `round_flow.rs`, plus updates to existing load tests in `hitting.rs`, `plate_view.rs` and
  `app.rs`.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-checked after Phase 1 design.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. Browser-first playability | PASS | Same controls on keyboard, mouse and touch; the meter, badge and results are checked in Playwright and in the owner's desktop and phone playtest |
| II. Client-only by default | PASS | No storage or network change |
| III. Vertical slices | PASS | US1 (rules) is playable alone with today's meter showing the new words; US2 adds the marked meter; US3 the results and badge |
| IV. Deterministic, testable rules | PASS | All changes in `src/game/` are pure; fixed draw order per kind (R5); unloaded and perfect results pinned by tests; two golden rounds |
| V. Performance and simplicity | PASS | Constants and one enum per concept; no crates or assets; size checked against 2% |
| Delivery: PWA and offline | PASS | Unaffected; no shell or asset change |
| Delivery: input validated on targets | PASS | Inputs unchanged; the playtest covers desktop and a phone |
| Delivery: licensing | PASS | No assets |
| Delivery: budgets recorded | PASS | Size budget and frame rate above and in quickstart |
| Workflow: focused tests and recorded findings | PASS | Statistical and regression tests per rule; playtest recorded with browser, device, viewport and input |

Post-design re-check (after Phase 1): still PASS. Two findings shaped the design:
- The spec 003 golden round is all unloaded, so it can stay frozen. Spec FR-015 was corrected to keep
  it and add a loaded round (R6).
- `EXIT_SPEED_MAX` (170 ft/s) would have clipped every crush, so it rises to 185 ft/s. Nothing else
  reaches above 170 (R4).

## Project Structure

### Documentation (this feature)

```text
specs/007-load-timing-tradeoff/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── checklists/
│   └── requirements.md
├── contracts/
│   ├── load-model.md       # load kinds, contact band, launch by kind, crush, draw order, tests
│   └── load-feedback.md    # meter, pose, readout, CRUSHED! badge, results words
└── tasks.md                # created by /speckit-tasks
```

### Source Code (repository root)

```text
src/
├── game/
│   ├── hitting.rs        # LoadState None|Tap|Perfect|Over; LoadTiming adds Tap/Perfect/Over/Crush;
│   │                     # Contact::new takes extra ideal steps; launch by kind; crush; constants
│   └── swing.rs          # resolve passes the tap band; load_timing() is Crush when launch.crush
├── app.rs                # SwingLogEntry unchanged in shape; test helpers renamed (Full -> Perfect)
└── presentation/
    ├── figures.rs        # batter_load_pose: tap blends, perfect/over coil, sag removed
    ├── plate_view.rs     # test helpers renamed
    └── ui/
        ├── hud.rs        # LoadGaugePhase Tap|Perfect|Over, 126-step span, two notches, over
        │                 # stripes; CRUSHED! badge; meter label words
        ├── mod.rs        # load_timing_text: None, Tap, Perfect, Over, Crush
        └── screens.rs    # Load column words (Perfect* for a sweet spot)

tests/round_flow.rs       # spec 003 golden round unchanged; spec_007_loaded_round_is_unchanged added
tests/browser-smoke.md    # spec 007 playtest records
```

**Structure Decision**: Same single-package layout. Every rule lives in `hitting.rs` beside the
constants it uses, so a load kind's whole effect can be read in one file (principle V). The meter keeps
reading the rules' own `LoadState::from_held`, so the presentation never re-implements the parts.

## Complexity Tracking

No constitution violations to justify.
