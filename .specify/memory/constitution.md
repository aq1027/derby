# Derby Constitution
<!-- Sync Impact Report
Version change: 0.0.0 → 1.0.0
Modified principles: New constitution
Added sections: Delivery Constraints, Development Workflow
Removed sections: None
Follow-up TODOs: None
-->

## Core Principles

### I. Browser-First Playability
Every feature MUST be designed for and verified in a supported web browser before platform expansion.
The core game loop MUST remain responsive with keyboard, pointer, or touch input as required by the
active feature specification. A feature is incomplete if it only works on the desktop build.

Rationale: The browser is the primary product surface, distribution channel, and performance baseline.

### II. Client-Only by Default
Core gameplay MUST run without a required application server, account, or network connection after
installation. Persistent player data MUST be local unless a later approved specification explicitly
introduces a remote service. Network failure MUST not make an already-loaded game session unplayable.

Rationale: GitHub Pages hosting and PWA use require a genuinely distributable static game.

### III. Vertical Slices over Incomplete Systems
Each implementation increment MUST deliver one testable, playable user journey. Work MUST prioritize
the pitch, swing, ball flight, result, and restart loop before secondary content such as progression,
cosmetics, social features, or multiple venues.

Rationale: A small game that feels good provides earlier and more useful feedback than broad but
unfinished infrastructure.

### IV. Game Rules Are Deterministic and Testable
Timing, contact, scoring, and round-state rules MUST be separated from rendering and user interface
concerns. Given identical inputs and starting state, game-rule functions MUST produce identical results
so that important outcomes can be covered by focused automated tests.

Rationale: Deterministic rules make a timing-heavy game easier to tune, explain, and regress-test.

### V. Performance and Simplicity Are Product Requirements
Features MUST use the smallest suitable asset and runtime footprint. Measurable frame-time, loading, and
install constraints belong in plans and acceptance checks. New dependencies or abstractions MUST solve
a demonstrated need, and learning-oriented code MUST remain explicit enough to inspect and explain.

Rationale: WebAssembly download cost and browser frame budgets directly affect playability, while
this project also serves as a practical Rust learning project.

## Delivery Constraints

- The project MUST be buildable as a Rust and Bevy application targeting WebAssembly for modern browsers.
- The deployable output MUST be static and compatible with GitHub Pages subpath hosting.
- The web release MUST include PWA installation metadata and an offline-capable application shell.
- Player-controlled input MUST be released only after validation on the target browser/device classes.
- Copyrighted or ambiguously licensed art, audio, names, and branding MUST not be added to the repository.
- Performance targets, supported browser versions, and asset budgets MUST be recorded in feature plans.

## Development Workflow

- Specification work MUST define user value, observable scenarios, and measurable outcomes before planning.
- Plans MUST document technical context, architecture boundaries, and constitution compliance checks.
- Focused tests MUST accompany deterministic rule changes; browser smoke tests MUST cover build-specific
  rendering, input, installation, and offline behavior where affected.
- Each task MUST be independently reviewable and must not require unrelated refactors to become verifiable.
- Manual browser testing findings MUST be recorded with browser, viewport, input method, and result.
- When teaching tradeoffs, keep the implemented solution small first and explain why later complexity
  would earn its place.

## Governance

This constitution supersedes conflicting local conventions for product scope and engineering quality.
Amendments require a written rationale, a semantic version increment, and an update to the Sync Impact
Report. Major versions redefine or remove principles, minor versions add or materially expand governance,
and patch versions clarify wording without changing intent. Specifications, plans, and tasks MUST be
checked against this constitution before implementation begins, and violations MUST be corrected or
explicitly accepted through an amendment.

**Version**: 1.0.0 | **Ratified**: 2026-11-23 | **Last Amended**: 2026-11-23
