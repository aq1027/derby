# Contract: Gameplay States and Controls

## Purpose

This contract defines observable state, input, and transition behavior independently of rendering details.
It is the boundary between deterministic game rules and Bevy presentation systems.

## States

| State | Visible Requirement | Allowed Player Actions |
|-------|---------------------|------------------------|
| Loading | Progress or loading message; never a blank page | Wait or use retry after failure |
| Title | Game title, start action, control hint, sound control | Start, mute, open basic help |
| Ready | Round count and stable batter/pitcher scene | Pause or wait for pitch |
| PitchInFlight | Visible approaching ball and current swing count | Swing, pause |
| Result | Timing class, distance, points, home-run status | Pause or wait for next pitch |
| Paused | Frozen scene with resume and restart actions | Resume, restart, mute |
| Complete | Total score, home runs, longest hit, local-best status | Restart or return to title |
| LoadFailure | Clear error and retry action | Retry or reload |

## Inputs

- Space or primary mouse button triggers a swing while `PitchInFlight` is active.
- Escape toggles pause from `Ready`, `PitchInFlight`, or `Result`.
- Enter or the start button begins a new round from `Title` or `Complete`.
- Repeated input events within one pitch resolve at most one swing.
- Browser visibility loss changes the game to `Paused`; it never silently resolves an active pitch.

## Timing Result Contract

A swing input produces exactly one of:

- `Early`: Contact exists but produces lower forward quality.
- `Ideal`: Contact is within the strongest timing band.
- `Late`: Contact exists but produces lower forward quality and changed direction.
- `Foul`: Contact exits the valid fair trajectory.
- `Miss`: No contact before the valid window closes.

The same pitch seed, fixed-step timestamp, and input timestamp must always yield the same result.

## Score Summary Contract

After a result is committed, the presentation receives a snapshot containing:

- swing number from 1 through 10;
- cumulative score;
- cumulative home runs;
- distance in whole feet;
- longest distance in the round;
- home-run and new-local-record status.

Presentation code may animate these values but must not recalculate them.

## Performance Contract

- Swing feedback begins within 100 ms after a valid desktop input event.
- Input does not depend on render-system ordering or frame delta.
- Pausing freezes rule time and preserves the active pitch timestamp.
