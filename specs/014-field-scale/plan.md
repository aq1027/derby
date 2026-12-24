# Implementation Plan: Field Scale

**Branch**: `014-field-scale` | **Date**: 2026-12-23 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/014-field-scale/spec.md`

## Summary

The field is drawn at the players' scale, about twice today's size, so that people look right on it. Then come a real fence with the
hitting scaled to it, the look of hits, and last the mound with new pitch timing. The fence and the mound can each be left out.

- **Three scales with names** (research R1): players, field and pitch. The rules work in feet, so a bigger field changes none of them:
  in a trial at full scale every hitting and scoring test passed as it was.
- **The fence** is 330 ft down the lines, about 380 in the gaps and 400 in center (R3). One small speed boost, only for hard hits and only as
  far as the fence is further away, keeps home runs within 0.1 per ten of today for no load, taps and perfect loads.
- **Hits** start a little more gently, so the camera keeps up; far away, the ball and its mark are drawn bigger, so they can be seen; the
  side view zooms out with the ball (R4, R5).
- **New bests** have new names, and the old ones are left alone (R6).
- **The mound** moves back to 60.5 ft, and the pitch comes 1.57 times as far. The owner plays three pitch times for each difficulty (R7).

## Technical Context

**Language/Version**: Rust 1.98.0; edition 2024 (unchanged)

**Primary Dependencies**: Bevy 0.20.1, serde / serde_json, web-sys 0.3.107, Trunk 0.22.2. No new crates or features.

**Storage**: Browser local storage. Three new best-score names if the real fence is kept. `derby.settings` stays at version 10.

**Testing**: `cargo test` for the field, the fence, the scaled hitting, the camera and the pitch ([contracts/](contracts/)). Playwright for
rounds in both views, the bests, and an update from v0.7.0. The owner's playtests ([quickstart.md](quickstart.md)).

**Target Platform**: unchanged from spec 013. Chrome 140+ and Firefox 141+ desktop, Edge verified; Chrome for Android; Safari on iOS
and iPadOS 18+; WebAssembly on GitHub Pages; native desktop for development.

**Project Type**: Single-package Rust/Bevy game with a static PWA shell (unchanged)

**Performance Goals**: As smooth as v0.7.0 in both views. The first pitch and the first hit at most 50 ms slower than the second, in the
test browser. Opening the game on the owner's PC at most 0.25 s slower than v0.7.0.

**Constraints**:
- `.wasm` and sounds together grow by at most 96,003 bytes (1% of v0.7.0's 9,600,316). The trial added about 1,000.
- No new image, font, model or sound file.
- User Stories 1 and 3 change nothing in `src/game/` except the scale's name, where it is written, and new tests. No recorded pitch, hit or round is
  edited in them.
- The nine tests named in research R2, R4 and R5 are the only ones that may change for the bigger field, and only as said there.

**Scale/Scope**: 4 user stories, 25 functional requirements. One field, one fence, three camera shots, three difficulties.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-checked after Phase 1 design.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. Browser-first playability | PASS | Each story is played in a browser before the next begins; phones by emulation |
| II. Client-only by default | PASS | Local storage only; no new file to fetch |
| III. Vertical slices | PASS | Every story ends in a playable round. US2 and US4 can be left out |
| IV. Deterministic, testable rules | PASS | The fence and the boost are plain functions with no random draw. The drawing reads the rules, never the reverse |
| V. Performance and simplicity | PASS | No crates, files or switches. One function for the fence, one for the boost, one for the far size |
| Delivery: PWA and offline | PASS | Nothing added to the offline list |
| Delivery: input validated on targets | PASS once the by-hand checks are done | Input is unchanged. US4 changes timing, so touch is checked again |
| Delivery: licensing | PASS | No real ballpark's fence is copied |
| Delivery: budgets recorded | PASS | Above and in the quickstart |
| Workflow: focused tests and recorded findings | PASS | A test per contract rule; playtests recorded with browser, screen and input |

Post-design re-check (after Phase 1): still PASS.

## Project Structure

### Documentation (this feature)

```text
specs/014-field-scale/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── checklists/
│   └── requirements.md
├── contracts/
│   ├── field-and-fence.md     # the field, the fence, the scaled hitting, best scores
│   ├── hit-view.md            # pace, both cameras, reduced motion
│   └── mound-and-timing.md    # User Story 4
└── tasks.md                   # created by /speckit-tasks
```

### Source Code (repository root)

```text
src/
├── app.rs                     # the glide's start (US3); names of the scales
├── game/
│   ├── pitch.rs               # the pitch scale (US1); the mound's distance (US4)
│   ├── pitching.rs            # the pitch times (US4)
│   ├── ball_flight.rs         # the fence by direction (US2)
│   └── hitting.rs             # the boost (US2)
├── platform/
│   └── persistence.rs         # the new best-score names (US2)
└── presentation/
    ├── stadium.rs             # the field scale, the field in feet (US1); the fence's shape (US2); the mound (US4)
    ├── animation.rs           # hits by the field scale (US1); the far size (US3)
    ├── camera.rs              # the side view's zoom (US3)
    ├── plate_view.rs          # the follow and the reduced-motion shot (US3)
    └── figures.rs             # tests only, unless the pitcher's place needs it (US4)

tests/round_flow.rs            # rounds with the real fence (US2)
tests/e2e/smoke.spec.js        # the new names, a round in each view
tests/browser-smoke.md         # spec 014 checks and playtests
```

**Structure Decision**: Same single-package layout, no new files. The field scale lives in `stadium.rs`, with the drawing, so that the
rules in `src/game/` cannot come to depend on it. `app.rs` reads it from there, as it reads other presentation values today.

## Build Order

Each step leaves the game playable and the tests passing:

0. **Pick the size**: done on 2026-12-23. The owner played three trial fields and picked full scale.
1. **US1**: the scales' names first, with nothing changed on the screen; then the field in feet and the picked size. Hits get the far
   size and a camera that keeps up here already, since the field cannot be played without them. The side view widens. Playtest.
2. **US2**: the fence in the rules and the drawing, the boost, the new names for the bests. Playtest next to US1. **The owner keeps it or
   turns it down before step 3.**
3. **US3**: the glide's start, the follow, the side view's zoom and the reduced-motion shot, tuned over the hits that US2's answer gives.
   Playtest.
4. **US4**: the mound, then the three pitch times on each difficulty. Playtest next to US3. **Keep it or turn it down.**
5. **Finish**: notes in the older specs, checks in each browser, size, smoothness, and the release gates. One release.

US2 and US4 are each in commits of their own, so that either can be taken back whole (R8).

## Risks

| Risk | Plan |
|------|------|
| At full scale the field looks empty | The owner played it and picked it. Fielders come next |
| Hits look like a pinball, or lose their jump | The glide's start and the camera are tuned together, and the owner plays it with each Ball flight setting |
| Home runs of 450 ft and more feel too easy | Shown to the owner in US2 with the numbers. The boost is one number; less of it means fewer home runs |
| The average crush beats the longest perfect hit by only 8 ft | Spec 007's test guards it; the taper has room down to 0.3 |
| The mound looks too close until US4 | Said before each playtest. If US4 is turned down on a full-size field, it stays that way, and the owner is told so before deciding |
| The release is hard to see from further away | R7's size rule for the ball; checked on a phone-sized screen before the playtest |
| New pitch times upset the load, which is held during the windup | The hold times are looked at for each difficulty in US4 before the playtest |
| US2 or US4 leaves something behind when taken back | v0.7.0's recorded values run on every build |
| A ball rolling over the mound sinks into it | Lifted by the mound's height, with a test (R4) |
| Players are too small in the wider side view on a phone | Looked at on the smallest phone in US1; the width can differ for phones |
| Flat lines flicker far away | Looked at in pictures of the far field, at PC and phone sizes, in every theme |

## Complexity Tracking

No constitution violations to justify.
