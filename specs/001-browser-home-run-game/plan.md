# Implementation Plan: Browser Home Run Derby

**Branch**: `001-browser-home-run-game` | **Date**: 2026-11-23 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/001-browser-home-run-game/spec.md`

## Summary

Deliver the smallest complete browser game: one 3D stadium, one automatic pitcher, one batter, a
10-swing round, deterministic contact and scoring rules, and a replayable results screen. The Rust
application will compile for desktop and WebAssembly from the same rules, use Trunk to package the
web build, and add a versioned PWA shell plus GitHub Pages deployment after the play loop is stable.

## Technical Context

**Language/Version**: Rust 1.98.0; edition 2024

**Primary Dependencies**: Bevy 0.20.1; Trunk 0.22.2; platform web APIs only for persistence and PWA registration

**Storage**: Browser local storage for settings and local best score; in-memory state for an active round

**Testing**: `cargo test` unit and integration tests; desktop Bevy smoke runs; Chromium and Firefox browser tests

**Target Platform**: Current desktop versions of Chromium and Firefox; WebAssembly 32-bit web builds; GitHub Pages

**Project Type**: Single-package Rust game with a static web host shell and no backend

**Performance Goals**: 60 fps for at least 95% of active play on the documented 1280x720 baseline; input feedback under 100 ms

**Constraints**: Offline after first successful load; repository-subpath safe; initial interactive load under 10 seconds
on 25 Mbps; cached start under 3 seconds; desktop mouse/keyboard only in MVP; minimal licensed assets

**Scale/Scope**: One player, one venue, one pitcher, one batter, one 10-swing round, and local records only

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-checked after Phase 1 design.*

- Browser-first playability: PASS. Every user story ends in a browser-verifiable acceptance path.
- Client-only by default: PASS. No required server, account, backend, or remote data dependency is planned.
- Vertical slices: PASS. Setup produces a complete pitch-to-result loop before progression or content expansion.
- Deterministic, testable game rules: PASS. Rules are a standalone module with pure calculations and state tests.
- Performance and simplicity: PASS. One venue, few dependencies, measurable budgets, and release profiling tasks.
- Delivery constraints: PASS. Static relative paths, PWA resources, local persistence, and GitHub Pages are explicit.
- Licensing: PASS. Asset tasks require original or documented permissively licensed sources.

No constitution violations require complexity justification.

## Project Structure

### Documentation (this feature)

```text
specs/001-browser-home-run-game/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── checklists/
│   └── requirements.md
├── contracts/
│   ├── gameplay-states.md
│   └── pwa-shell.md
└── tasks.md
```

### Source Code (repository root)

```text
Cargo.toml
Cargo.lock
Trunk.toml
rust-toolchain.toml
src/
├── main.rs
├── app.rs
├── game/
│   ├── mod.rs
│   ├── state.rs
│   ├── pitch.rs
│   ├── swing.rs
│   ├── ball_flight.rs
│   └── scoring.rs
├── presentation/
│   ├── mod.rs
│   ├── stadium.rs
│   ├── camera.rs
│   ├── animation.rs
│   ├── ui.rs
│   └── input.rs
└── platform/
    ├── mod.rs
    ├── persistence.rs
    └── visibility.rs
assets/
├── audio/
└── fonts/
web/
├── index.html
├── manifest.webmanifest
├── service-worker.js
└── icons/
tests/
├── round_flow.rs
└── browser-smoke.md
.github/workflows/
└── deploy-pages.yml
```

**Structure Decision**: A single Cargo package keeps the shared desktop and browser game paths close while
separating deterministic rules, presentation, and browser-only platform behavior. The web directory owns
static PWA resources, while Trunk writes the deployable site to `dist/`.

## Phase 0 Decisions

- Pin Bevy 0.20.1 and Trunk 0.22.2, then record exact transitive versions in `Cargo.lock`.
- Use a single Bevy application with explicit state transitions and fixed-step gameplay updates.
- Keep contact, flight, and score calculations independent of ECS rendering so they are directly testable.
- Use relative URLs and `./` as the Trunk public URL for GitHub Pages repository subpaths.
- Cache the shell eagerly and successfully fetched game assets at runtime; use a network-first navigation
  strategy and versioned cache cleanup for updates.
- Define the supported baseline as Chrome 140+ and Firefox 141+ on a four-core desktop with 8 GB RAM and
  integrated graphics; expand only when browser smoke testing proves it useful.
- Use simple original geometric stadium geometry and generated placeholder audio in the first vertical slice.

## Phase 1 Design Summary

The `Round` state machine controls loading, title, ready, pitch, result, paused, and complete states. A player
swing creates at most one `SwingResult`, which feeds deterministic distance, home-run, and score calculations.
Presentation systems observe state; they do not own scoring or round advancement. The browser shell provides
install metadata, service-worker registration, loading/retry states, and relative asset paths. No backend API
contract exists because the feature intentionally has no network service.

## Complexity Tracking

No constitution violations or exceptional complexity are planned.
