# Contract: Plate View

The plate view's shots, starting values, and the checks that bind them. Values are named constants
in `src/presentation/plate_view.rs` with a one-line comment each; tests read the same constants. The
starting values come from [research.md](../research.md) R3-R8 and may be tuned in the owner's browser
check, provided every check below still passes.

## Constants

> **Changed by spec 009**: `PITCH_EYE`, `PITCH_LOOK_AT` and `FOLLOW_RISE_STEPS` below are now the High camera's. Middle, the
> default, and Low have their own. See [camera-height.md](../../009-plate-view-clarity/contracts/camera-height.md). `PLATE_VIEW_BALL_EXIT_DEPTH` is now the catcher's glove, -2.75.
> See [end-of-pitch.md](../../009-plate-view-clarity/contracts/end-of-pitch.md). The distance and the field of view did not change.

| Constant | Start | Research |
|----------|-------|----------|
| `PITCH_EYE` | (0, 1.8, -5.5) (was -6.5; moved closer after the US1 browser check) | R3, R14 |
| `PITCH_LOOK_AT` | (0, 0.5, 5.0) | R3 |
| `PITCH_FOV_DEG` | 38.0 (vertical, at 16:9) | R3 |
| `REFERENCE_ASPECT` | 16 / 9: below it the vertical field of view widens to keep the 16:9 horizontal view | R3 |
| `PLATE_VIEW_BALL_EXIT_DEPTH` | -5.0 (was -4.6; at 4:3 the ball was still partly on screen there, found in T008) | R4 |
| `MAX_BALL_SCREEN_FRACTION` | 0.25 of the screen height | R4, FR-002a |
| `FOLLOW_HOLD_STEPS` | 2 (was 6; a hard-hit ball left the screen during a 6-step hold, R15) | R5, R15 |
| `FOLLOW_RISE_STEPS` | 50 (was 48, which moved the eye 0.153 in a step) | R5, R15 |
| `FOLLOW_EYE` | (0, 6.0, -8.0) | R5 |
| `FOLLOW_AIM_LAG_POINTS` | 9 (was 24; the follow now tracks the aim instead of easing to it, R15) | R5, R15 |
| `FOLLOW_TURN_GAIN` | 0.2 of the gap between the view and the aim, closed each step | R15 |
| `FOLLOW_CALM_TURN_DEG` | 2.0° per step: the top turn speed while the ball has room | R15 |
| `FOLLOW_TURN_ACCEL_DEG` | 0.3° per step per step while the ball has room | R15 |
| `FOLLOW_URGENT_TURN_ACCEL_DEG` | 1.5° per step per step as the ball nears the edge | R15 |
| `FOLLOW_CALM_EDGE` | 0.3 of the half-screen from the center: past it the follow starts to hurry | R15 |
| `FOLLOW_ZOOM_GAIN` | 0.2 of the gap to the framing field of view, closed each step | R15 |
| `FOLLOW_ZOOM_ACCEL_DEG` | 0.1° per step per step | R15 |
| `FOLLOW_MARKER_LEAD_POINTS` | 90 path indices before the landing, the follow starts framing the marker | R15 |
| `FOLLOW_SCREEN_MARGIN` | 0.05 of the screen: the ball stays this far inside the edges until the rise ends | R15 |
| `FOLLOW_MIN_FOV_DEG` | 24.0, reached at an aim distance of 50 units (38° at 10 units and nearer) | R5 |
| `FOLLOW_MAX_ELEVATION_DEG` | 55.0 | R5 |
| `FOLLOW_BAND` | x 10%-90%, y 25%-80% of the screen, once the rise ends | R5, R10, R15 |
| `RETURN_STEPS` | 60 | R6 |
| `MAX_EYE_STEP` | 0.15 units per rule step | R5, SC-004 |
| `MAX_TURN_STEP_DEG` | 4.0° per rule step (was 1.5°, slower than a hard-hit ball crosses the screen, R15) | R5, R15, SC-004 |
| `MAX_FOV_STEP_DEG` | 0.5° per rule step | R5, SC-004 |
| `REDUCED_MOTION_EYE` | (0, 12.0, -35.0) (was (0, 8, -9), too close to fit a pop-up and the contact point in the band) | R7, R15 |
| `REDUCED_MOTION_FOV_RANGE` | 24° to 75° (was 60°) | R7, R15 |
| `PLATE_VIEW_SHAKE_SCALE` | 0.5 | R8 |
| `PLATE_VIEW_BALL_RADIUS` | 0.08 (the side view keeps 0.14); the ball and its shadow are scaled to it | R14 |

## Pitch shot (FR-002 to FR-005, SC-001)

> **Changed by spec 009**: these checks run at each camera height, and batter poses on late swings are checked against the
> screen's edge. See [camera-height.md](../../009-plate-view-clarity/contracts/camera-height.md).

> **Extended by spec 008**: "the pitch" below was the game's one pitch. The ball must now stay on screen and clear of the
> batter from the release to the plate for every pitch type and location, Hard's pitches outside the zone included, at
> 16:9, 4:3 and a phone's shape. See `Checks` in [pitch-view.md](../../008-pitch-variety/contracts/pitch-view.md).

Checked at 960x540, 1280x720, 1920x1080, and 2560x1440, and at 1024x768:

- The plate's four corners and both batter's boxes' corners project inside the screen, with the plate's
  center within 2% of the screen's horizontal middle.
- The pitcher in its set, windup, and release poses, the batter in its stance and every load pose, and
  the batter's contact and follow-through poses at every contact step of the window project inside the
  screen.
- No point of the catcher figure is drawn (the catcher is hidden in this view).
- The pitch's ball, at every rule step from the release to the deepest contact depth, projects inside
  the screen, outside the meter zone (84%-95% down, 30%-70% across), and is not covered by any batter or
  bat part that is nearer the eye than the ball while the batter is in its stance or a load pose.
- The ball at the deepest contact depth is drawn at least 50% larger than at the release (depth reads,
  FR-003).

## Unhit pitch (FR-002a)

> **Replaced by spec 009**: an unhit ball is drawn until it reaches the catcher's glove, then hidden. It no longer leaves by
> the bottom of the screen. See [end-of-pitch.md](../../009-plate-view-clarity/contracts/end-of-pitch.md).

> **Extended by spec 008**: after a miss or a pitch let go, this view also shows the strike zone box, a ring where the
> ball crossed and its path line until the next pause. See `Timeline` in [pitch-view.md](../../008-pitch-variety/contracts/pitch-view.md).

- From the release to `PLATE_VIEW_BALL_EXIT_DEPTH`, while any of the ball is on screen, its drawn
  height (its diameter projected at its depth) is at most `MAX_BALL_SCREEN_FRACTION` of the screen
  height, and the eye is never inside the ball.
- At `PLATE_VIEW_BALL_EXIT_DEPTH`, the ball is fully below the bottom of the screen at every viewport
  above.
- After that depth the ball is hidden until the next pre-pitch pause begins. In the side view, spec
  004's hold in the mitt is unchanged.

## Follow (FR-006, FR-007, SC-002, SC-004)

> **Changed by spec 014**: the follow keeps these limits on a field about twice as big, so its far distances and zoom are other
> numbers, and the ball and its mark are drawn bigger when far. The ball itself is smaller: `PLATE_VIEW_BALL_RADIUS` is 0.052, and the
> side view's radius 0.08. The reduced-motion shot stands further back. See
> [hit-view.md](../../014-field-scale/contracts/hit-view.md).

Checked for every contact step in the swing window (31 steps) across at least 200 round seeds, using
the app's own `HitFlightCue` for each hit, at both 16:9 and 4:3 aspect ratios (the band is a share of
the screen, so the window's shape matters; FR-014's resize case):

- From `meet_step` to `meet_step + FOLLOW_HOLD_STEPS` the pose is the pitch shot.
- At every rule step from contact until the rise ends (`meet_step + FOLLOW_HOLD_STEPS +
  FOLLOW_RISE_STEPS`), the shown ball projects at least `FOLLOW_SCREEN_MARGIN` inside the screen's
  edges (SC-002's "in view"); from then to `replay_end_step` it projects inside `FOLLOW_BAND`. From
  `landing_index` to `replay_end_step` the landing marker also projects inside the screen (R15).
- The eye never moves forward of `PITCH_EYE`'s depth and never leaves the plane X = 0 by more than 0.01
  (it stays at home; Clarifications).
- Smoothness (SC-004): across each move, the follow (its rise included, from the hold's end to
  `replay_end_step`) and the return, measured per rule step (shorter than any drawn frame, so this
  bounds frames too):
  - no step changes the eye's position, the view direction, or the field of view by more than a tenth
    of that quantity's **summed** change over the move (the sum of every step's change, so a ball that
    bounces or comes back toward its start still counts its whole path), and
  - no step moves the eye more than `MAX_EYE_STEP` (0.15 units), turns the view more than
    `MAX_TURN_STEP_DEG` (4.0°), or changes the field of view more than `MAX_FOV_STEP_DEG` (0.5°).
- A pop-up straight up and a foul to either side are included by the seed sweep; additionally a
  constructed vertical pop-up keeps the ball in the band with the elevation cap holding.

## Return (FR-008, SC-003)

- The return begins at `replay_end_step` and reaches the pitch shot exactly within `RETURN_STEPS`.
- For the longest flight found in the seed sweep, `replay_end_step + RETURN_STEPS` is at or before the
  next windup's start: the next pre-pitch pause's start plus `WINDUP_START_STEP` (30).
- No rule timing constant changes: `READY_DWELL_STEPS`, `RESULT_LINGER_STEPS`, and
  `FLIGHT_PLAYBACK_RATE` keep spec 004's values.

> **Added by spec 008**: the pause after an unhit pitch is now `REVIEW_LINGER_STEPS` (144), not `RESULT_LINGER_STEPS`
> (90), to leave time for the review. The pause after a hit is unchanged.

## Reduced motion (FR-010)

- After `FOLLOW_HOLD_STEPS` the pose cuts to one still pose from `REDUCED_MOTION_EYE`, the same for
  every step until the next pre-pitch pause, where it cuts back to the pitch shot.
- Every point of `shown` and the landing marker project inside `FOLLOW_BAND`, with the field of view
  inside `REDUCED_MOTION_FOV_RANGE`, at both 16:9 and 4:3.

## Shake (FR-015)

- In the plate view the shake offset is `camera_shake_offset` (spec 002) applied along the camera's
  right and up axes, times `PLATE_VIEW_SHAKE_SCALE`, and never along the view direction. The side view
  adds the offset in world axes exactly as in spec 004 (FR-011). Either way it is zero with shake off or
  reduced motion on.

## Pause, restart, switch (FR-012, FR-014)

- The pose is a pure function of its inputs (R2): the same step and cues give the same pose, so a
  paused game's camera does not move, and a resumed one carries on.
- After a restart or a return to the title the pose is the pitch shot.
- Switching to the plate view during a follow gives the follow pose for the current step at once;
  switching to the side view gives the side view's pose for the current ball.
