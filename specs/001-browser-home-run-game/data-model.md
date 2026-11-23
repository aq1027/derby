# Data Model: Browser Home Run Derby

## Round

**Purpose**: Represents one 10-swing derby attempt.

**Fields**:
- `swing_limit`: Constant integer, 10.
- `swings_taken`: Integer from 0 through 10.
- `home_runs`: Integer from 0 through 10.
- `score`: Non-negative integer.
- `longest_hit`: Distance, non-negative and measured in feet.
- `active_pitch`: Optional pitch identifier; present only while a pitch can be swung at.
- `last_result`: Optional swing result for feedback and transition to the next pitch.
- `state`: Current round state.
- `paused_from`: The prior state when play is paused, if applicable.

**Validation**:
- Exactly one result may be recorded for each pitch.
- `swings_taken` increments by one only when a swing result is committed.
- `home_runs` cannot exceed `swings_taken`.
- The completed state is entered only after swing 10 resolves.

## Round State

Allowed values and transitions:

`Loading -> Title`

`Title -> Ready`

`Ready -> PitchInFlight`

`PitchInFlight -> Result`

`Result -> Ready` when fewer than 10 swings have resolved

`Result -> Complete` after the tenth result

`Complete -> Ready` creates a fresh round

`Ready | PitchInFlight | Result -> Paused`

`Paused -> <paused_from>`

`Any active state -> Title` is allowed by an explicit restart or abandonment action.

## Pitch

**Purpose**: The current timed ball approach and legal swing window.

**Fields**:
- `elapsed_steps`: Fixed-step time elapsed since launch.
- `release_position`: Three-dimensional starting position.
- `velocity`: Three-dimensional launch velocity.
- `ideal_contact_step`: Fixed-step timestamp for ideal timing.
- `valid_window`: Start and end fixed-step timestamps.
- `has_been_swung`: Boolean preventing duplicate swings.

**Validation**:
- The valid window contains the ideal contact step.
- A swing before the pitch is active is ignored.
- A second swing for the same pitch is ignored.
- Missing the valid window resolves as a miss when the pitch can no longer be hit.

## Swing Result

**Purpose**: Immutable outcome for one pitch and one swing opportunity.

**Fields**:
- `timing_class`: `Early`, `Ideal`, `Late`, `Foul`, `Miss`.
- `contact_offset`: Signed distance from the ideal timing step, in fixed steps.
- `launch_speed`: Non-negative scalar speed.
- `launch_direction`: Normalized direction when contact occurred.
- `distance`: Non-negative distance in feet.
- `is_home_run`: Boolean derived from the final flight and fence geometry.
- `points`: Non-negative integer.

**Validation**:
- `Miss` has no live launch and zero distance and points.
- `Foul` does not count as a home run.
- Values outside the documented calculation ranges are clamped before rendering.
- The result remains immutable after insertion into a round.

## Player Settings

**Purpose**: Small local preferences that survive across sessions when storage works.

**Fields**:
- `schema_version`: Positive integer.
- `sound_enabled`: Boolean, default true.
- `reduced_motion`: Effective value from user preference unless the player chooses an override.

**Validation**:
- Unknown or malformed storage falls back to defaults.
- Storage read and write failures do not change gameplay state.

## Local Record

**Purpose**: Best completed round on the current device.

**Fields**:
- `schema_version`: Positive integer.
- `score`: Non-negative integer.
- `home_runs`: Integer from 0 through 10.
- `longest_hit`: Non-negative distance in feet.

**Validation**:
- Only completed rounds are eligible.
- A lower score must not replace the existing local record.
- Ties use the greater home-run count, then the greater longest hit.
