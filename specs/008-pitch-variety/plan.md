# Implementation Plan: Pitch Variety and Difficulty

**Branch**: `008-pitch-variety` | **Date**: 2026-12-14 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/008-pitch-variety/spec.md`

## Summary

Give the pitcher five pitches, a strike zone to throw at and three difficulties, and make a round 10 swings
instead of 10 pitches.

| Mode | Four-seam | Throws | Where |
|------|-----------|--------|-------|
| Starter | 0.6 s, 85 mph | four-seam only | three spots at middle height |
| Medium | 0.5 s, 91 mph | 65% four-seam, the rest at random | anywhere in the zone |
| Hard | 0.45 s, 97 mph | all five, reacting to the player | the whole zone, and a third outside it |

How it works:
- **Pitches** follow a straight line plus a bend that grows toward the plate (research R2). With no bend the path
  is today's, so the middle Starter fastball and its hits stay exactly as they are.
- **Location** moves the ideal swing by up to 4 steps and turns the hit by up to 16° (R4). Corners cost 6% to 42%
  of the exit speed, and height tilts the launch by up to 3° (R5).
- **The Hard pitcher** weighs its choices by the player's last five swings and last five chances to chase (R9).
- **The load** has a longer perfect part in Medium and Hard: 0.3 to 0.8 seconds (R7).
- **A pitch let go** ends without adding a swing. Late swings count for 0.25 seconds after the ideal moment (R8).
- **The view** gains laces, a strike zone box that fades in the windup, and a review after the pitch (R12, R13).

A throwaway simulation tuned these numbers against SC-002 to SC-009 before planning.

## Technical Context

**Language/Version**: Rust 1.98.0; edition 2024 (unchanged)

**Primary Dependencies**: Bevy 0.20.1, serde / serde_json, web-sys 0.3.107, Trunk 0.22.2. No new crates or features.

**Storage**: Browser local storage. `derby.settings` goes to version 5 (adds the difficulty). `derby.record` is
unchanged and becomes Starter's best; `derby.record.medium` and `derby.record.hard` are new.

**Testing**: `cargo test`:
- Pure tests of pitch paths, timing, location effects, chases and both pitchers, with statistical checks at the
  sample sizes in [contracts/pitch-model.md](contracts/pitch-model.md).
- Regression tests that middle Starter fastballs give results recorded from today's code, and the two sample rounds.
- Round, storage, title picker, callout, box and review tests.
- Figure tests that the bat meets every strike.

Browser checks: the Playwright smoke run for phone, tablet and desktop. The owner's playtest is in
[quickstart.md](quickstart.md), recorded in `tests/browser-smoke.md`.

**Target Platform**: unchanged from spec 006. Chrome 140+ and Firefox 141+ desktop, Edge verified; Chrome for
Android; Safari on iOS and iPadOS 18+; WebAssembly on GitHub Pages; native desktop for development.

**Project Type**: Single-package Rust/Bevy game with a static PWA shell (unchanged)

**Performance Goals**: unchanged; 60 fps on the test devices. Pitch rules run once per pitch; one small mesh is
rebuilt per pitch.

**Constraints**:
- `.wasm` growth ≤ 187,798 bytes (2% of 9,389,909, R15).
- No new image or sound assets.
- Scoring, controls and the flight after contact are unchanged.
- Deterministic pitches and results (FR-022).
- Nothing about a pitch is published to the presentation before it resolves, except the ball itself (FR-013).

**Scale/Scope**:
- 3 user stories, 33 functional requirements.
- Rules: one new file (`pitching.rs`), and changes to `pitch.rs`, `hitting.rs`, `swing.rs`, `state.rs`.
- App: pitch launch, let-go and late swings, review, best scores by mode.
- Presentation: ball, figures, plate view, HUD, title, results, and one new file for the box and review.
- Storage: settings version 5, two new record keys.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-checked after Phase 1 design.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. Browser-first playability | PASS | Picker works by keyboard, mouse and touch; checked in Playwright and in the owner's desktop and phone playtest |
| II. Client-only by default | PASS | Local storage only; existing best and settings carried over |
| III. Vertical slices | PASS | US1 is a better Starter game, releasable alone; US2 adds the picker and Medium; US3 adds Hard |
| IV. Deterministic, testable rules | PASS | Pitchers are pure functions of seed, pitch count and the player's past swings; separate random streams keep today's hitting draws |
| V. Performance and simplicity | PASS | One path formula for five pitches; weights instead of a planner; no crates or assets |
| Delivery: PWA and offline | PASS | No shell or asset change |
| Delivery: input validated on targets | PASS | One new control, at spec 006's touch size; the playtest covers desktop and a phone |
| Delivery: licensing | PASS | Laces and shapes are built in code |
| Delivery: budgets recorded | PASS | Size and frame rate above and in the quickstart |
| Workflow: focused tests and recorded findings | PASS | A test per rule; playtest recorded with browser, device, viewport and input |

Post-design re-check (after Phase 1): still PASS. Planning changed the design in four places, and the spec was
corrected for the first two:
- Spec 007's load times were too short for FR-015 once location and leeway were counted, so Medium and Hard share
  longer ones (R7).
- Fast pitches reach the catcher before today's swing window closes. The window now ends there, and a late swing
  still counts as a miss (R8).
- The batter cannot reach outer or low pitches from today's stance, so the batter leans and crouches (R11).
- Spec 003's sample round ends with two pitches let go, so its recorded check moves to the first
  eight swings before any rule changes (R10).

## Project Structure

### Documentation (this feature)

```text
specs/008-pitch-variety/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── checklists/
│   └── requirements.md
├── contracts/
│   ├── pitch-model.md        # pitches, pitchers, location effects, draw order, tests
│   ├── round-and-modes.md    # swings and pitches let go, wording, title picker, storage
│   └── pitch-view.md         # laces, zone box, review, callout, load meter, figures
└── tasks.md                  # created by /speckit-tasks
```

### Source Code (repository root)

```text
src/
├── game/
│   ├── pitching.rs       # NEW: Difficulty, PitchType, Location, PitchPlan, PitcherRead, choose()
│   ├── pitch.rs          # Pitch from a plan: bend, ideal step, window, let-go step, crossing point
│   ├── hitting.rs        # LoadParts; launch takes the location; chase and corner rules
│   ├── swing.rs          # resolve takes the pitch's location and load parts
│   └── state.rs          # Round: swings and pitches counted apart; let_go()
├── app.rs                # launches planned pitches; late swings; PitchReview; best by mode; PitchScript
├── platform/
│   └── persistence.rs    # settings version 5; a best record per difficulty
└── presentation/
    ├── pitch_view.rs     # NEW: strike zone box, ball ring, path line, laces mesh and spin
    ├── animation.rs      # the unhit ball follows the pitch thrown
    ├── figures.rs        # batter leans to the pitch; catcher's mitt goes to it
    ├── plate_view.rs     # tests over the zone grid
    └── ui/
        ├── hud.rs        # Swing wording, pitch line, let-go callout, meter by load parts
        ├── screens.rs    # title picker, best by mode, results wording
        ├── settings.rs   # Difficulty row, title only
        └── input_map.rs  # stepping the difficulty on the title

tests/round_flow.rs       # sample rounds on middle fastballs; rounds with pitches let go
tests/browser-smoke.md    # spec 008 playtest records
```

**Structure Decision**: Same single-package layout, with two new files. `pitching.rs` holds everything about what
to throw, so `pitch.rs` stays the path of one pitch and `hitting.rs` stays what the bat does. `pitch_view.rs`
holds the new scene shapes, because `animation.rs` and `hud.rs` are already large.

## Build Order

Each step leaves the game playable and the tests passing:

1. **Safety net**: record today's results for middle fastballs and move the sample round check (R10).
2. **US1**: locations and their effects, rounds of 10 swings, late swings, batter lean, the zone box. Then a
   playtest of Starter.
3. **US2**: the other four pitches, laces, Medium, the load parts, the review, the title picker and best scores.
   Then a playtest of Medium.
4. **US3**: pitches outside the zone, chases and the Hard pitcher. Then a playtest of Hard.
5. **Finish**: browser checks, size and the release gates.

## Complexity Tracking

No constitution violations to justify.
