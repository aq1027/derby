# Contract: Plate View

The plate view's shots, starting values, and the checks that bind them. Values are named constants
in `src/presentation/plate_view.rs` with a one-line comment each; tests read the same constants. The
starting values come from [research.md](../research.md) R3-R8 and may be tuned in the owner's browser
check, provided every check below still passes.

## Constants

| Constant | Start | Research |
|----------|-------|----------|
| `PITCH_EYE` | (0, 1.8, -5.5) (was -6.5; moved closer after the US1 browser check) | R3, R14 |
| `PITCH_LOOK_AT` | (0, 0.5, 5.0) | R3 |
| `PITCH_FOV_DEG` | 38.0 (vertical, at 16:9) | R3 |
| `REFERENCE_ASPECT` | 16 / 9: below it the vertical field of view widens to keep the 16:9 horizontal view | R3 |
| `PLATE_VIEW_BALL_EXIT_DEPTH` | -5.0 (was -4.6; at 4:3 the ball was still partly on screen there, found in T008) | R4 |
| `MAX_BALL_SCREEN_FRACTION` | 0.25 of the screen height | R4, FR-002a |
| `FOLLOW_HOLD_STEPS` | 6 | R5 |
| `FOLLOW_RISE_STEPS` | 48 | R5 |
| `FOLLOW_EYE` | (0, 6.0, -8.0) | R5 |
| `FOLLOW_AIM_LAG_POINTS` | 24 | R5 |
| `FOLLOW_MIN_FOV_DEG` | 24.0, reached at an aim distance of 50 units (38° at 10 units and nearer) | R5 |
| `FOLLOW_MAX_ELEVATION_DEG` | 55.0 | R5 |
| `FOLLOW_BAND` | x 10%-90%, y 25%-80% of the screen | R5, R10 |
| `RETURN_STEPS` | 60 | R6 |
| `MAX_EYE_STEP` | 0.15 units per rule step | R5, SC-004 |
| `MAX_TURN_STEP_DEG` | 1.5° per rule step | R5, SC-004 |
| `MAX_FOV_STEP_DEG` | 0.5° per rule step | R5, SC-004 |
| `REDUCED_MOTION_EYE` | (0, 8.0, -9.0) | R7 |
| `REDUCED_MOTION_FOV_RANGE` | 24° to 60° | R7 |
| `PLATE_VIEW_SHAKE_SCALE` | 0.5 | R8 |
| `PLATE_VIEW_BALL_RADIUS` | 0.08 (the side view keeps 0.14); the ball and its shadow are scaled to it | R14 |

## Pitch shot (FR-002 to FR-005, SC-001)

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

- From the release to `PLATE_VIEW_BALL_EXIT_DEPTH`, while any of the ball is on screen, its drawn
  height (its diameter projected at its depth) is at most `MAX_BALL_SCREEN_FRACTION` of the screen
  height, and the eye is never inside the ball.
- At `PLATE_VIEW_BALL_EXIT_DEPTH`, the ball is fully below the bottom of the screen at every viewport
  above.
- After that depth the ball is hidden until the next pre-pitch pause begins. In the side view, spec
  004's hold in the mitt is unchanged.

## Follow (FR-006, FR-007, SC-002, SC-004)

Checked for every contact step in the swing window (31 steps) across at least 200 round seeds, using
the app's own `HitFlightCue` for each hit, at both 16:9 and 4:3 aspect ratios (the band is a share of
the screen, so the window's shape matters; FR-014's resize case):

- From `meet_step` to `meet_step + FOLLOW_HOLD_STEPS` the pose is the pitch shot.
- At every rule step from contact to `replay_end_step`, the shown ball projects inside `FOLLOW_BAND`,
  and at `landing_index` the landing marker also projects inside the screen.
- The eye never moves forward of `PITCH_EYE`'s depth and never leaves the plane X = 0 by more than 0.01
  (it stays at home; Clarifications).
- Smoothness (SC-004): across each rise, follow, and return, measured per rule step (shorter than any
  drawn frame, so this bounds frames too):
  - no step changes the eye's position, the view direction, or the field of view by more than a tenth
    of that quantity's **summed** change over the move (the sum of every step's change, so a ball that
    bounces or comes back toward its start still counts its whole path), and
  - no step moves the eye more than `MAX_EYE_STEP` (start 0.15 units), turns the view more than
    `MAX_TURN_STEP_DEG` (start 1.5°), or changes the field of view more than `MAX_FOV_STEP_DEG`
    (start 0.5°).
- A pop-up straight up and a foul to either side are included by the seed sweep; additionally a
  constructed vertical pop-up keeps the ball in the band with the elevation cap holding.

## Return (FR-008, SC-003)

- The return begins at `replay_end_step` and reaches the pitch shot exactly within `RETURN_STEPS`.
- For the longest flight found in the seed sweep, `replay_end_step + RETURN_STEPS` is at or before the
  next windup's start: the next pre-pitch pause's start plus `WINDUP_START_STEP` (30).
- No rule timing constant changes: `READY_DWELL_STEPS`, `RESULT_LINGER_STEPS`, and
  `FLIGHT_PLAYBACK_RATE` keep spec 004's values.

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
