# Research: Plate-View Camera

Decisions for [plan.md](plan.md). Scene facts used throughout (from specs 003 and 004): 1 foot is
0.154 scene units (325 ft = 50 units); home plate is at depth (Z) -0.2 with +Z toward center field;
the pitch is a straight line from the release at (0, 2.0, 11.34) to the ideal contact point at
(0, 1.1, -0.2); the deepest contact is at depth -2.60; the catcher's glove depth is -2.75; the
right-handed batter stands in the +X box, which shows on the **left** when looking out toward +Z; the
drawn ball has radius 0.14 (about 7.5 times a real ball, for readability); figures are about 1.9 units
tall. The rule clock runs at 120 steps per second.

## R1. One camera, two views

**Decision**: Keep the single gameplay camera entity. Each frame it takes the pose and projection of
the chosen view: the side view's orthographic projection and pose exactly as today, or the plate
view's perspective projection and pose from the new `plate_view` module. Switching views swaps the
projection on the same entity.

**Rationale**: The side view must stay as it is (FR-011), so its code path stays untouched and its
tests keep passing. One camera means one set of HUD, shake, and viewport rules, and a switch is a
component change, not a respawn. The plate view needs a perspective projection for depth (FR-003):
an orthographic view from behind the plate would show the ball the same size at every distance.

**Alternatives considered**: Two camera entities with one active (doubles setup and risks both
rendering); a perspective side view (would change the side view, against FR-011).

## R2. The plate view is a pure function of rule state

**Decision**: The plate view's pose (eye, look-at point, vertical field of view) at any moment is a
pure function of: the rule step, `FigureCues` (pre-pitch pause start, release, contact), the hit's
shown flight (R5's `HitFlightCue`), `FlightReplay`, the reduced-motion setting, and the viewport's
aspect ratio. No springs, velocities, or stored camera state.

**Rationale**: As with spec 004's figures, this pauses with the game for free (FR-014), makes a
mid-follow switch show the right shot at once (spec edge case), keeps the camera deterministic, and
lets every framing and smoothness rule be a unit test without rendering (constitution IV, V).

**Alternatives considered**: A damped spring toward a target (smooth, but its state must be saved,
frozen on pause, and reset on restart, and tests must simulate frames); Bevy animation curves (adds a
dependency on the animation feature for a few eased values).

## R3. The pitch shot

**Decision**: A still perspective shot. Starting values, tuned in the owner's browser check:

| Value | Start | Why |
|-------|-------|-----|
| Eye | (0, 1.8, -6.5), moved to -5.5 in R14 | On the pitch line so the plate is centered; about a hitter's eye height (the figures' heads are at about 2.0); far enough back that late contact (-2.60) is 3.9 units away |
| Look-at | (0, 0.5, 5.0) | Tilts down about 6° so the plate sits above the bottom HUD band |
| Vertical field of view | 38° at 16:9 | The pitcher is about 16% of the screen tall (86 px at 960x540), readable for the windup (FR-005) |
| Narrow windows | Field of view widened so the horizontal view never drops below the 16:9 one | Both batter's boxes stay in view at 4:3 (FR-002); portrait is best effort, as in spec 004 |

Projected at 16:9 with these values (percent of the screen, from the top): pitcher's head 30, its feet
46, release 32; the batter's head 28 and its raised bat's top 19; the ideal contact point 50; the
deepest contact 66; the plate's near edge 76; the batter's boxes' near corners 79 (at 32% and 68%
across). The callout (6-22%) is not shown while a pitch is coming, so the raised bat's top may pass
above 22%; everything else sits between the top HUD band and the bottom one (84-95%).

**Rationale**: The values meet FR-002, FR-004, FR-005, and SC-001 with margin and keep the camera
"low": its eye is at the batter's eye height.

**Alternatives considered**: A higher eye (2.5+) shows more field but loses the hitter's view the owner
asked for; a closer eye (-4) makes the batter fill half the screen and late contact huge.

## R4. The catcher is not drawn in the plate view; the unhit ball leaves the bottom

**Decision**: In the plate view the catcher figure (body and mitt) is hidden. An unhit pitch is
drawn along its line past the glove depth until it reaches `PLATE_VIEW_BALL_EXIT_DEPTH` (start
-5.0; first -4.6, moved in T008 because at 4:3 the ball was still partly on screen there), where it is
below the bottom of the frame at every supported window size, and is then hidden
until the next pre-pitch pause. The side view keeps spec 004's catch: drawn catcher, ball held in the
mitt. The ball's drawn height is capped at a quarter of the screen height (FR-002a, revised; see
below).

**Rationale**: The catcher crouches on the pitch line at depth -3.30, between any low camera behind
it and the plate, so with the eye behind the catcher it can only be "out of frame" by not being drawn;
an eye in front of it (between -3.3 and -2.6) would sit less than 0.7 units from late contact, where the
ball fills the screen. The owner chose a ball that flies past and out of view (Clarifications), so the
ball keeps going along its line until it leaves the bottom of the frame. With R3's values it leaves the
frame fully at about depth -4.8 at 16:9 (about 21% of the screen tall in its last frame on screen) and
-5.0 at 4:3 (about 17%); late contact shows it at about 10%.

**Spec revision**: FR-002a first said the ball is never drawn taller than 5% of the screen. With the
enlarged ball that needs the eye at least 8 units from late contact, which halves the pitcher's size
and contradicts "low behind the plate", and the ball could then never leave the bottom of the screen.
FR-002a now caps the ball at a quarter of the screen height, which keeps the owner's answer (the ball
flies past and out the bottom) with room for tuning.

**Alternatives considered**: Showing the mitt at the bottom edge (the owner chose against it); making
the ball vanish at the glove depth mid-frame (reads as a glitch); shrinking the ball near the camera
(a lie about depth).

## R5. The follow

*Revised by R15: the hold, turn limit, aim, framing, and follow method changed after T015.*

**Decision**: After a hit, the follow is driven by the shown flight the app publishes when the hit
resolves (`HitFlightCue`: the shown points in scene units, the landing index, and the replay's start
step), so the camera never recomputes rules (constitution IV).

- **Contact hold**: the pitch shot holds for `FOLLOW_HOLD_STEPS` (start 6, 50 ms) after the meet step,
  so the contact is seen from behind the plate (FR-006).
- **Rise**: over `FOLLOW_RISE_STEPS` (start 48, 0.4 s) the eye eases (smoothstep) from the pitch eye to
  `FOLLOW_EYE` (start (0, 6.0, -8.0)): up and slightly back, never forward of the plate, so it stays
  at home (FR-006, Clarifications).
- **Aim**: the look-at point is the mean of the shown ball over the last `FOLLOW_AIM_LAG_POINTS`
  (start 24, eight rule steps at the 3x replay), blended in from the pitch-shot look-at by the same
  ease. Averaging past points makes the aim a smoothed, lagging copy of the ball with no stored state.
- **Zoom**: the field of view narrows from 38° to `FOLLOW_MIN_FOV_DEG` (start 24°) as the aim's
  distance from the eye grows from 10 to 50 units, so a deep fly ball stays readable (about 6 px at
  960x540 at the fence).
- **Limits**: the aim's elevation is capped at `FOLLOW_MAX_ELEVATION_DEG` (start 55°) so a pop-up
  straight up tilts but never flips the camera; where the cap holds the ball out of the band, the
  field of view widens instead.
- **Band**: the ball stays between 10% and 90% across and 25% and 80% down, clear of the callout
  (6-22%) and the timing meter (84-95%) that show after a result, and the landing marker is in view
  when it appears (FR-006, FR-016, SC-002).

**Rationale**: Every value is a smooth function of the rule step and the replay index, so the follow
cannot jump (SC-004), and tests can sweep every contact step and hundreds of seeds (SC-002).

**Alternatives considered**: Aiming at the ball itself (jitters on bounces and snaps at contact);
aiming at the landing point from the start (reveals the result early and leaves the ball off center).

## R6. The return

**Decision**: The return starts when the replay reaches the path's last point (the ball at rest) and
eases back to the pitch shot over `RETURN_STEPS` (start 60, 0.5 s). The result linger (90 steps) plus
the part of the pre-pitch pause before the windup (150 - 120 = 30 steps) leaves 120 steps, so the
return always ends before the windup begins and adds no time (FR-008, SC-003).

**Rationale**: The flight's own end is known when the hit resolves, so the return's timing is fixed
per hit; no rule timing changes.

**Alternatives considered**: Returning at the landing (cuts away from a rolling ball); returning at
the next pre-pitch pause (only 30 steps; too fast to read).

## R7. Reduced motion: a still raised shot

*Revised by R15: the eye and the field-of-view range changed after T015.*

**Decision**: With reduced motion, after the same contact hold the camera cuts to a still shot from
`REDUCED_MOTION_EYE` (start (0, 8.0, -9.0)) aimed at the center of the bounds of the hit's shown
points, with the field of view fitted so every shown point and the landing marker sit inside R5's
band (clamped 24° to 60°). It cuts back to the pitch shot when the next pre-pitch pause begins
(FR-010).

**Rationale**: The whole shown path is known at contact, so the shot is chosen once and never moves;
cutting back at the pause keeps the result on screen through the linger.

**Alternatives considered**: A slow follow (still motion); staying in the pitch shot (the landing is
far and small).

## R8. Camera shake in the plate view

**Decision**: Reuse `camera_shake_offset` and the shake settings unchanged. In the plate view the
offset is applied along the camera's own right and up axes; the side view keeps adding it in world axes
exactly as in spec 004, so that view does not change (FR-011; found in T006, since along the side
camera's axes its shake would read stronger than today's). In the plate view the offset is scaled by
`PLATE_VIEW_SHAKE_SCALE` (start 0.5), because the batter is about 6 units from the eye, where the side
view's offset would be a 3° jolt.

**Rationale**: FR-015 keeps shake in both views with the same settings; the scale keeps it about as
strong on screen as the side view's.

## R9. The Camera setting and the C key

**Decision**: Settings storage goes to version 3 with one new field, `camera_view` (`"plate"` or
`"side"`, default `"plate"`); versions 1 and 2 load with `"plate"` (FR-013). A new Settings row
"Camera" is a two-value stepper (reads "Camera: Plate view" / "Camera: Side view"), placed before
"Camera shake". A new UI action, `ToggleCamera`, is mapped to C on the same screens as M and V (title,
settings, in round, paused, results), flips the view, and writes settings. The title and pause
controls lists gain "C - Camera view".

**Rationale**: It follows the existing settings, stepper, and shortcut patterns exactly (spec 002), so
the change is small and its tests mirror existing ones. C is not bound today; swings stay Space and
click, so C never swings (FR-012a).

**Alternatives considered**: A toggle row (toggles are on/off; this is a choice of two named views);
a separate storage key (splits settings for no gain).

## R10. HUD clearance

**Decision**: Check the pitch shot against the zones shown while a pitch is coming: the scoreboard
(top-left, at most 30% wide), the controls reminder (bottom-left, before each pitch), and the load
gauge (bottom-center meter zone, 84-95% down, at most 40% wide). The follow keeps the ball in R5's band,
clear of the callout and timing meter shown after a result. The scoreboard's and reminder's heights
grow with interface size, so their clearance at every size is a browser check (quickstart).

**Rationale**: FR-016 and SC-001; the meter and callout zones are fixed percentages, so unit tests can
check them; the card heights are not.

## R11. Title and menus

**Decision**: The title and menu screens show the scene from the chosen view's pitch shot behind them,
since there is one camera. The spec's assumption is updated to say so.

**Rationale**: No extra camera or special case; the owner sees the chosen view from the first screen.

## R12. Tests

**Decision**: Pure tests in `src/presentation/plate_view.rs` (pitch-shot framing at the four
viewports and 4:3, the pitch never hidden by the batter or bat in stance and load poses, the ball's
size cap and exit depth, follow band and marker for every contact step at 200+ seeds, per-step
smoothness, return before the windup for the longest flight, reduced-motion shot containing the path,
no forward travel); app tests for `HitFlightCue` (published at a hit, cleared at each pre-pitch
pause, restart, and title); settings tests for version 3 and migration; input-map tests for C; the
existing camera, figure, and golden tests unchanged.

## R13. Baseline

**Decision**: Reuse the measurements taken at spec 004's polish gates on commit `528870e`, whose code
is identical to `main` at `01e7145`, where this branch starts: release `.wasm` 9,332,906 bytes, audio
109,188 bytes, 281 tests passing with 1 ignored. The 2% budget (SC-008) is 186,658 bytes of growth.

## R14. Owner feedback from the US1 browser check

**Decision**: Four changes after the owner played US1 (2026-12-13):

| Change | Value | Why |
|--------|-------|-----|
| Smaller ball in the plate view | `PLATE_VIEW_BALL_RADIUS` 0.08 (about 4.3 times a real ball), from 0.14; the side view keeps 0.14 | Up close the 0.14 ball read as a softball. 0.08 is still about 7 pixels across at the release at 960x540 |
| Camera closer | `PITCH_EYE` depth -5.5, from -6.5 | Asked for with the smaller ball. -5.0 put the batter's lean-back foot below the screen at 960x540, so -5.5 is the closest that passes every pitch-shot check |
| Ground markings flat | Every flat ground layer sits within 0.024 units of the grass (grass 0, mowed 0.004, infield dirt 0.008, warning track 0.012, infield grass 0.016, the dirt circle around home 0.02, now a flat disk); the foul lines and the batter's boxes are flat chalk strips at 0.024, the boxes as outlines with no raised dirt slab | Seen from the low camera, the old chalk slabs (up to 0.135 high) floated above the dirt |
| Home plate just above the dirt | 0.03: above the chalk, 0.01 above the dirt circle | The boxes used to stand higher than the plate, so the plate looked sunk |

The bases now sit on the infield dirt instead of floating 0.06 above it, and the ball's shadow is drawn
at 0.035, just above the plate, instead of 0.12. These ground changes show in both views, since the
stadium is shared; the side view's camera, pose, and ball size are unchanged.

**Rationale**: The owner's call; every pitch-shot and unhit-pitch check still passes with the new
values (the exit depth stays -5.0, still fully below the screen at every window size), and a new
stadium test keeps the chalk flat and the plate just above the dirt.

## R15. The follow's framing and turn speed, found in T015

**Decision**: The owner chose (2026-12-13) to hold the follow to the spec's bar (SC-002: the ball in
view) rather than the stricter starting contract, which no camera could meet:

- **Why**: at the 3x replay a hard-hit ball starts about 5 units from the eye and crosses the screen at
  up to about 5° per rule step. With the 6-step hold, over 10% of the 6,200 swept hits left the screen
  before the camera could move. Even an ideal camera that turned at full speed from the contact step
  could not keep 12% of them in the 25%-80% band at 1.5° per step.
- **Framing**: until the rise ends the ball stays 5% inside the screen's edges (`FOLLOW_SCREEN_MARGIN`);
  after it, inside R5's band. The callout or meter may briefly sit over the ball in that first half
  second.
- **Hold and turn**: the hold is 2 steps (still shows the contact from behind the plate) and the turn
  may reach 4.0° per rule step (`MAX_TURN_STEP_DEG`), a quick pan with no jump.
- **The follow is a tracking camera**: from the hold's end it turns toward the lagged ball (9 points),
  leading by the aim's own turn and closing 0.2 of the gap each step, with its turn speed and zoom
  speed changing gradually. It stays calm (2.0° per step at most, 0.3° per step of change) while the
  ball has room and hurries (up to 4.0° per step, 1.5° per step of change) as the ball nears an edge.
  The zoom narrows by the aim's distance as in R5 and widens to keep the ball, and from 90 path
  indices before the landing the marker, in the band. It is worked out again from the hold's end each
  frame, so the pose is still a pure function of the step and the cues (R2).
- **Smoothness** is measured over two moves: the follow with its rise, and the return. Every one of
  the 6,200 hits passes at 16:9 and 4:3; the largest turn step is 3.9° and the largest step is 9.6% of
  its move's summed turn.
- **Reduced motion**: the still eye moves to (0, 12, -35) and may widen to 75°, so a 150-foot pop-up
  and the contact point fit the band together.

**Alternatives considered**: slowing the hit's first moments on screen (against the clarification to
keep the replay speed); a wider, higher pitch shot (reopens the approved US1 framing); cutting to a
raised camera at contact (against "smoothly lifts").
