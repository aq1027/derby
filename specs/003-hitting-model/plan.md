# Implementation Plan: Hitting Model and Ball Flight

**Branch**: `003-hitting-model` | **Date**: 2026-12-12 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/003-hitting-model/spec.md`

## Summary

Replace the four fixed hit outcomes with a hitting model in the deterministic rules: timing sets a
continuous spray angle (pull to opposite field), contact quality sets exit speed and a launch angle
drawn around a mean (so grounders, line drives, fly balls, and pop-ups all occur), and a seeded
per-pitch random stream adds controlled variation. The ball flies with gravity, air drag, and spin,
so it slows, carries, and curves, and grounders bounce and roll to a stop within 180 feet. A held
load control (Shift or right mouse button) with its own timing adds power or risk, and a full load
on an ideal swing gives a sweet spot with its own sound, flash, and badge. The callout, timing
meter, results table, and a new landing marker show the hit type, zone, and load timing in every
spec 002 theme. Scoring is unchanged. The batter moves to the right-handed box (research R1).

## Technical Context

**Language/Version**: Rust 1.98.0; edition 2024 (unchanged)

**Primary Dependencies**: Bevy 0.20.1 (unchanged features), serde / serde_json (unchanged), Trunk
0.22.2. No new crates: the random generator is a 20-line SplitMix64 (research R4).

**Storage**: Browser local storage, unchanged keys and schemas (`derby.settings` v2, `derby.record`)

**Testing**: `cargo test`: seeded statistical rule tests for SC-001 to SC-008 (deterministic, fixed
seeds), a replay determinism test for SC-003, load-state and input-mapping tests, and updated UI tests
for the readout. Manual browser walkthrough in `tests/browser-smoke.md`.

**Target Platform**: Chrome 140+ and Firefox 141+ desktop, Edge verified; WebAssembly on GitHub Pages;
native desktop for development (unchanged)

**Project Type**: Single-package Rust/Bevy game with a static PWA shell (unchanged)

**Performance Goals**: 60 fps for 95% of play at 1280x720 and swing feedback within 100 ms, as in
specs 001 and 002 (SC-010); a hit's flight is simulated once at contact, at most 2,000 steps

**Constraints**: Compressed download growth ≤ 2% (about 185 KB) including the new sound; keyboard and
mouse only; rules stay pure and deterministic given the round seed (constitution IV); every UI
literal stays in `theme.rs` (spec 002 SC-001 audit)

**Scale/Scope**: 4 user stories, 26 functional requirements; one new rule module, one revised physics
module, one new sound, one new HUD gauge, a seven-column results table

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-checked after Phase 1 design.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. Browser-first playability | PASS | Every story has a browser walkthrough step (quickstart); right-click context menu handled in the web shell (R7) |
| II. Client-only by default | PASS | No network use; storage unchanged; the new sound is bundled and cached offline |
| III. Vertical slices | PASS | Stories ship in order: direction (P1) → hit types and flight (P1) → timed load (P2) → readout (P3); each is playable alone. Player models and cameras are separate later specs |
| IV. Deterministic, testable rules | PASS | Randomness comes only from a seed passed into the rules (R4); entropy is gathered in the app layer; statistical criteria are fixed-seed unit tests (R13); the load is computed from rule-clock steps (R6) |
| V. Performance and simplicity | PASS | No new dependencies; three force terms and named constants in one file (R5); size measured against a 2% budget |
| Delivery: licensing | PASS | The one new sound is original and synthesized, recorded in `assets/README.md` (R9) |
| Delivery: budgets recorded | PASS | Size, frame rate, and latency budgets above and in quickstart |
| Workflow: focused tests for rule changes | PASS | Each changed rule has a focused test; replaced spec 001 hit-value tests keep their intent |

Post-design re-check (after Phase 1): still PASS. The design changes rule behaviour on purpose; spec
002's "results unchanged" criterion is retired by the spec's Assumptions, and SC-003 replaces it with
seed-based determinism. Constants stay in one module so tuning is inspectable (principle V).

## Project Structure

### Documentation (this feature)

```text
specs/003-hitting-model/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── checklists/
│   └── requirements.md
├── contracts/
│   ├── hitting-model.md
│   ├── load-input.md
│   └── hit-readout.md
└── tasks.md              # created by /speckit-tasks
```

### Source Code (repository root)

```text
src/
├── game/
│   ├── hitting.rs        # NEW: Contact, LoadState, Launch, HitRng (SplitMix64), tuning constants, launch()
│   ├── ball_flight.rs    # drag, spin, fence wall, grounder bounce and roll, flight summary
│   ├── swing.rs          # SwingResult::resolve uses hitting + flight; hit type, zone, fair, sweet spot
│   ├── scoring.rs        # unchanged
│   ├── state.rs          # unchanged
│   └── mod.rs            # SwingRequested gains load_started_step; hitting module export
├── app.rs                # RoundSeed on the session, chosen at start/restart; SwingLogEntry fields; Outcome::Foul for landing fouls
└── presentation/
    ├── input.rs          # load control tracking (Shift, right button), attaches load_started_step
    ├── animation.rs      # sweet-spot sound and flash, landing marker
    ├── stadium.rs        # batter moved to the right-handed (+X) box
    ├── camera.rs         # test: ±45° landings at 325 ft stay in view
    ├── theme.rs          # results column widths, gauge sizes (literals stay here)
    └── ui/
        ├── hud.rs        # load gauge, callout headline/detail by hit type and zone, meter load label, SWEET SPOT badge
        └── screens.rs    # seven-column results table

assets/audio/sweet_spot.wav   # NEW original synthesized sound
assets/README.md              # provenance row for the new sound
web/index.html                # cancel contextmenu on the game canvas
tests/round_flow.rs           # updated expected hit values; seeded replay determinism (SC-003)
tests/browser-smoke.md        # spec 003 walkthrough records
```

**Structure Decision**: Same single-package layout as specs 001 and 002. The new rule code is one
module, `src/game/hitting.rs`, next to the flight and swing modules it feeds; presentation changes stay
in the existing files that own each concern.

## Complexity Tracking

No constitution violations to justify.
