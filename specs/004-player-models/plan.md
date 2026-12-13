# Implementation Plan: Player Models and Animation

**Branch**: `004-player-models` | **Date**: 2026-12-13 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/004-player-models/spec.md`

## Summary

Replace the three colored blocks with blocky jointed figures: a pitcher, a right-handed batter with a
bat, and a catcher. Each is built in code from simple solids and posed by sampling keyframe tables
against the rule clock, so the motion is deterministic, pauses with the game, and can be unit tested
without rendering (research R1). Before every pitch, the pre-pitch pause grows from 0.75 s to 1.25 s.
It holds a fixed 1.0 s windup that ends at the rules' pitch launch, with the ball in the pitcher's
hand until the release (R3, R4). The batter shows a stance, a load pose that follows the gauge's
stages (R9), and a swing that snaps to the ball on the first frame after the press, then follows
through (R6). Contact is shown where the pitch actually is: within the ideal band the swing and
stride reach it naturally; further out, the batter lunges or leans back (R5). The hit leaves from
there and blends onto the scored path, so it still lands where it was scored (R7). The catcher sits
behind the deepest contact point and catches every unhit pitch (R8). The rules do not change: the
app layer publishes read-only timing cues for the figures (R10).

## Technical Context

**Language/Version**: Rust 1.98.0; edition 2024 (unchanged)

**Primary Dependencies**: Bevy 0.20.1 (unchanged features: no glTF, skinning, or animation-graph
features are added), serde / serde_json, Trunk 0.22.2. No new crates (R1).

**Storage**: Browser local storage, unchanged keys and schemas

**Testing**: `cargo test`: pure tests on pose sampling and forward kinematics (the hand at the release
point, the bat at every contact point in the window, load-pose stage boundaries, catcher depth), app
tests for the published cues and the flight display offset, a golden test of a seeded spec 003 round recorded
before any change, plus the spec 003 seeded replay test, both unchanged (SC-005), and camera framing tests for all three figures. Manual browser walkthrough in
`tests/browser-smoke.md`.

**Target Platform**: Chrome 140+ and Firefox 141+ desktop, Edge verified; WebAssembly on GitHub Pages;
native desktop for development (unchanged)

**Project Type**: Single-package Rust/Bevy game with a static PWA shell (unchanged)

**Performance Goals**: 60 fps for 95% of play at 1280x720 and swing feedback within 100 ms (SC-004,
SC-006); pose sampling is a few dozen joint rotations per frame for three figures

**Constraints**: Compressed download growth ≤ 2% of the spec 003 release (measured at T001); no new
assets; rules unchanged and deterministic (constitution IV, SC-005); keyboard and mouse only; time
between pitches grows by at most 1 s (FR-018; the plan uses 0.5 s)

**Scale/Scope**: 3 user stories, 19 functional requirements; one new presentation module for figures
(build, poses, kinematics), read-only cues from the app layer, a flight display offset, and a longer
pre-pitch pause

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-checked after Phase 1 design.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. Browser-first playability | PASS | Each story ends with a browser walkthrough step (quickstart); figures are checked in view at 960x540 to 2560x1440 (R12) |
| II. Client-only by default | PASS | No network, storage, or asset changes; figures are built in code |
| III. Vertical slices | PASS | US1 (windup) and US2 (batter) are each playable alone in today's camera; US3 (catcher, reactions) is additive. The catcher-view camera is spec 005 |
| IV. Deterministic, testable rules | PASS | No rule changes; figures read cues the app publishes after the rules run (R10); poses are pure functions of rule steps; SC-005 reuses spec 003's replay test |
| V. Performance and simplicity | PASS | No new dependencies or asset pipeline; keyframe tables and a small forward-kinematics function, all in one module (R1); size measured against a 2% budget |
| Delivery: licensing | PASS | Figures and motion are original, built from primitives in code (FR-002) |
| Delivery: budgets recorded | PASS | Size, frame rate, latency, and between-pitch time above and in quickstart |
| Workflow: focused tests | PASS | The pre-pitch pause is the only timing change and is covered by existing round-flow tests through its named constant; the rest is presentation with pure-function tests |

Post-design re-check (after Phase 1): still PASS. The one cross-layer change, the app publishing
`FigureCues` and a flight display offset, is presentation state written after the rules decide. No
`src/game/` code changes (R10).

## Project Structure

### Documentation (this feature)

```text
specs/004-player-models/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── checklists/
│   └── requirements.md
├── contracts/
│   ├── figures.md          # figure build, joints, sizes, colors, poses, kinematics checks
│   ├── figure-timeline.md  # windup, release, load pose, swing, catch, reactions vs rule steps
│   └── contact-display.md  # contact point, reach and lunge, flight display offset, flash, catch
└── tasks.md                # created by /speckit-tasks
```

### Source Code (repository root)

```text
src/
├── game/                   # unchanged (rules)
├── app.rs                  # READY_DWELL_STEPS 90 → 150 (windup); FigureCues resource; contact
│                           # point and flight display offset; unhit pitch carries on to the glove
└── presentation/
    ├── figures.rs          # NEW: figure build (parts, joints), Pose, keyframe tables, samplers,
    │                       # forward kinematics, batter reach/lunge solver, apply-pose systems
    ├── stadium.rs          # block figures removed; figure anchor positions (pitcher, batter, catcher)
    ├── animation.rs        # old block swing removed; ball in hand before release; contact flash at
    │                       # the contact point; landing detection by path step; swing streak
    ├── camera.rs           # tests: all three figures, a full lunge, and the catcher stay in view
    └── input.rs            # unchanged (load tracking is read by figures.rs)

tests/round_flow.rs         # unchanged expectations; SC-005 replay must still pass
tests/browser-smoke.md      # spec 004 walkthrough records
```

**Structure Decision**: Same single-package layout. Figures get one new presentation module,
`src/presentation/figures.rs`, holding build, poses, and kinematics together so the pose math is
inspectable in one place (principle V). The app layer publishes cues; the rules in `src/game/` are
untouched.

## Complexity Tracking

No constitution violations to justify.
