# Implementation Plan: Clearer Pitches from the Plate View

**Branch**: `009-plate-view-clarity` | **Date**: 2026-12-15 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/009-plate-view-clarity/spec.md`

## Summary

Make inside and low strikes look like strikes from the plate view. Only the picture changes: pitches, timing, hits and
scores stay the same.

- **The batter** moves about 9 inches away from the plate, into real-size boxes on a bigger dirt circle. The gap to the zone
  goes from 0.6 ball widths at its smallest to 2 (research R1, R3).
- **The swing** works out the bat's reach from the pitch's height, so it still meets every pitch (R2).
- **The camera** gets three heights: High (today's), Middle (the default) and Low. Low strikes end about 14% and 32% less far
  below the zone (R4, R5).
- **The choice** is in the existing Camera row and on the H key (R7).
- **An unhit ball** disappears at the catcher (R8).
- **A closer camera** is built only if the owner still wants it after playing. Measured, it makes strikes drift further from
  the zone (R9).

The numbers were measured in a throwaway copy of the game before planning.

## Technical Context

**Language/Version**: Rust 1.98.0; edition 2024 (unchanged)

**Primary Dependencies**: Bevy 0.20.1, serde / serde_json, web-sys 0.3.107, Trunk 0.22.2. No new crates or features.

**Storage**: Browser local storage. `derby.settings` goes to version 6 (adds the camera height). Records are unchanged.

**Testing**: `cargo test`: figure, plate view, interface, storage and key tests, listed in [contracts/](contracts/). The
recorded rule results are the regression check. Browser checks: the Playwright smoke run, and the owner's playtest in
[quickstart.md](quickstart.md).

**Target Platform**: unchanged from spec 008. Chrome 140+ and Firefox 141+ desktop, Edge verified; Chrome for Android; Safari
on iOS and iPadOS 18+; WebAssembly on GitHub Pages; native desktop for development.

**Project Type**: Single-package Rust/Bevy game with a static PWA shell (unchanged)

**Performance Goals**: 60 fps on the test devices. A height change shows within 100 ms.

**Constraints**:
- `.wasm` growth ≤ 188,447 bytes (2% of 9,422,391).
- No new image or sound assets.
- No edits in `src/game/`. Recorded pitches, hits, flights and sample rounds are not touched.
- High is exactly today's camera, unless the owner picks a closer one in US3.
- No new Settings row: a ninth does not fit on phones (R7).

**Scale/Scope**: 3 user stories, 23 functional requirements. Two constants files' worth of tuning, one new setting, one key,
one changed rule for drawing the ball.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-checked after Phase 1 design.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. Browser-first playability | PASS | Height changes by keyboard, mouse and touch; checked in Playwright and in the owner's desktop and phone playtest |
| II. Client-only by default | PASS | Local storage only; older settings carried over |
| III. Vertical slices | PASS | Each story can be released alone; US1 first |
| IV. Deterministic, testable rules | PASS | No rule changes; the camera pose stays a pure function of its inputs |
| V. Performance and simplicity | PASS | No crates, assets or new files; the closer camera is built only if wanted |
| Delivery: PWA and offline | PASS | No shell or asset change |
| Delivery: input validated on targets | PASS | One new key; the touch control is an existing row |
| Delivery: licensing | PASS | Nothing added. MLB The Show is a reference for the feel only |
| Delivery: budgets recorded | PASS | Above and in the quickstart |
| Workflow: focused tests and recorded findings | PASS | A test per measured rule; playtest and the camera decision recorded |

Post-design re-check (after Phase 1): still PASS. Measuring changed the spec in three places:
- The batter moves about 9 inches, not 6 to 8, to reach the two-ball gap (R1).
- SC-004's 15% and 40% were hand estimates. They are now 14% and 30% on average, with a minimum for every pitch (R5).
- The height shares the Camera row (R7).

## Project Structure

### Documentation (this feature)

```text
specs/009-plate-view-clarity/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── checklists/
│   └── requirements.md
├── contracts/
│   ├── batter-and-boxes.md   # the batter's spot, reach, boxes and dirt
│   ├── camera-height.md      # the three views, storage, Camera row, H key
│   └── end-of-pitch.md       # the unhit ball; the closer camera decision
└── tasks.md                  # created by /speckit-tasks
```

### Source Code (repository root)

```text
src/
├── app.rs                # uses the new reach to decide where an early hit is met (display only)
├── platform/
│   └── persistence.rs    # CameraHeight; settings version 6
└── presentation/
    ├── figures.rs        # the batter's spot, sweep_reach(), stride
    ├── stadium.rs        # box size and place, dirt radius
    ├── plate_view.rs     # eye, aim and rise per height; where the unhit ball ends
    ├── camera.rs         # passes the height to the plate view
    ├── pitch_view.rs     # path line faces the chosen eye and is rebuilt on a change
    ├── animation.rs      # tests for the unhit ball's new end
    └── ui/
        ├── settings.rs   # Camera row with four choices
        ├── input_map.rs  # H
        ├── screens.rs    # H in the controls lists
        └── hud.rs        # callout checks at each height

tests/e2e/smoke.spec.js   # the v0.2.0 settings update, and a pitch let go at each height
tests/browser-smoke.md    # spec 009 playtest records
```

**Structure Decision**: Same single-package layout, no new files. Each change goes where that thing already lives. The height
type sits with `CameraView` in `persistence.rs`, and its numbers with the camera in `plate_view.rs`.

## Build Order

Each step leaves the game playable and the tests passing:

1. **US1**: pin today's camera first. Then the boxes and dirt, then the batter's spot and the reach together, so the recorded
   poses change only once. Then a playtest.
2. **US2**: make the plate view take a height, with High everywhere, and check nothing moved. Then Middle and Low, storage, the
   Camera row and H. Then a playtest.
3. **US3**: end the ball at the catcher. Then a playtest, and the owner's decision on a closer camera.
4. **Closer camera**, only if wanted: screenshots, the choice, and its checks.
5. **Finish**: browser checks, size, notes on the older contracts this changes, and the release gates.

## Risks

| Risk | Plan |
|------|------|
| The reach looks stretched or the lean odd, even though the numbers pass | The owner checks it after US1, before the camera work starts |
| Middle or Low feels wrong in play | Aims that pass are known (R4), so the heights can be tuned without redoing the design |
| The ball vanishing looks sudden | It lasts about a tenth of a second past the plate, and the review's ring and line show right after. Ask in the playtest |

## Complexity Tracking

No constitution violations to justify.
