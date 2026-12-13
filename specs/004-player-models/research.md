# Research: Player Models and Animation

Decisions for spec 004. All lengths are scene units (the field is 325 feet = 50 units, so 1 unit is
6.5 scene feet). All times are 120 Hz rule steps unless marked as seconds. Numbers marked *starting*
are tuning values that the tests in [contracts/](contracts/) check, not fixed design.

## R1. Figures built in code and posed from keyframe tables

**Decision**: Each figure is a small entity hierarchy, built at startup from shared primitive meshes
(cuboids for head, torso, limbs, hands, feet; a tapered cuboid pair for the bat). Its joints are
child entities whose rotations are set every frame from a `Pose`. Poses come from pure sampler
functions that interpolate keyframe tables by rule-step time (`pitcher_pose(steps_since_windup)`,
`batter_pose(state)`, `catcher_pose(state)`). A small forward-kinematics function gives the world
position of any joint or bat point for a pose. Tests use it to check the hand at the release and the
bat at the ball.

**Rationale**: No assets, no new Bevy features (glTF, skinning, animation graphs), and a tiny download.
Poses are deterministic functions of the rule clock, so they pause with the game and can be unit
tested without rendering (constitution IV and V). Blocky figures (clarification) need no skinning:
rigid parts on joints are the look.

**Alternatives considered**: Skinned glTF models with animation clips (needs an authoring pipeline,
original art, and new Bevy features; larger download; hard to make release and contact line up
exactly with rule steps). Bevy `AnimationClip` on plain transforms (works without glTF, but its curves
run on its own player clock, not the rule clock, and sampling them in tests is clumsier than a pure
function).

## R2. Proportions, joints, and readability

**Decision**: Figures keep today's height (about 1.75 units, roughly twice life size like the rest of
the scaled scene) with chunky parts so limbs read at small sizes. *Starting* sizes: head 0.28 cube;
torso 0.40 wide × 0.55 tall × 0.24 deep; upper arm 0.30 and forearm 0.28 long, 0.15 thick; thigh and
shin 0.42 long, 0.18 thick; bat 1.0 long, handle 0.06 thick, barrel 0.11 thick. Joints: pelvis (root),
spine, neck, both shoulders, elbows, hips, and knees (11), plus a grip joint for the batter's bat. Arms
reach their targets (bat grip, glove, throwing point) with an analytic two-bone solve (law of cosines),
so hands stay on the bat.

At 960x540 from today's camera a figure is about 33 pixels tall and a limb about 3 pixels thick: the
silhouette and the big moves (leg kick, arm arc, bat sweep) read clearly, and fine detail is not
needed. Spec 005's closer camera will show more.

**Alternatives considered**: Larger-than-today figures (crowd the batter's box and the pitch path).
Joints at the wrists and ankles (detail nobody sees from this camera).

## R3. Windup timeline and the load window

**Decision**: The pre-pitch pause (`READY_DWELL_STEPS`) grows from 90 to 150 steps (+0.5 s, inside
FR-018's 1 s). Steps 0-29 of the pre-pitch pause are a set position (figures reset, the pitcher holds the ball
in the glove at the chest). Steps 30-149 are a fixed 120-step (1.0 s) windup: rock back, leg lift
peaking at step 80, stride and arm cock by step 135, arm whip, and release at step 150. That is the
rules' pitch launch step, the first step of `PitchInFlight`. The follow-through plays over the first 30
steps of the pitch. Every pitch uses the same timeline (clarification).

The load math, from spec 003's `LoadState` (full while held 42-77 steps) and the ideal contact 72 steps
after launch: a load started `s` steps after the release is full at the ideal moment when
`42 ≤ 72 - s ≤ 77`, so for `-5 ≤ s ≤ 30`, from 0.04 s before to 0.25 s after the release. That covers
SC-002's 0 to 0.2 s. A load started at the windup's start (`s = -120`) is held 192 steps, fully stale.

**Rationale**: The release is the cue the owner asked for, and the existing load tuning already makes
"start the load as the ball leaves the hand" the right timing, so no rule change is needed. A 1 s
windup is long enough to read and to anticipate, and short enough that a round stays brisk.

**Alternatives considered**: Fitting the windup into today's 0.75 s pause (too rushed to read as a
windup after the 0.25 s set). A 1.5 s windup (+1 s per pitch, the FR-018 maximum; slower rounds for
little gain).

## R4. The ball in the hand and the release point

**Decision**: During the pre-pitch pause the ball is drawn at the pitcher's glove, then the throwing hand, as
the forward-kinematics hand position of the current pose. The pitcher's anchor is placed so the throwing
hand at the release keyframe is exactly `PITCH_RELEASE_POSITION`. The anchor is computed from the
kinematics, and a test checks the hand is within 0.01 units. At the release step the rules set
`BallPresentation::Pitch` at `PITCH_RELEASE_POSITION`, so the ball leaves the hand with no jump
(SC-001). The existing pitch sound already plays at the launch, now the release.

**Rationale**: A visible ball in the hand makes the release the clearest possible cue. Placing the
figure from the release point, not the other way round, leaves the rules' pitch untouched.

**Alternatives considered**: Hiding the ball until the release (FR-003 allows it, but the release reads
better when the ball is seen leaving the hand).

## R5. Reaching the ball wherever contact happens

**Facts**: The pitch covers 0.160 units per step near the plate, so contact at the window edges (±15
steps from ideal) is 2.40 units (15.6 scene feet) in front of or behind the ideal contact point,
about 1.4 times the batter's height. The ideal band (±6 steps) spans ±0.96 units.

**Decision**: The bat sweeps a near-horizontal arc about the batter's spine. The spine stands 0.80
units off the pitch line, level with the ideal contact point. With the bat at angle θ from square (θ =
0 points straight across the plate), the bat crosses the pitch line at depth `0.80 × tan θ` from the
spine, at radius `0.80 / cos θ`. So:

- **Ideal contact** is θ = 0: square, at radius 0.80, the bat's sweet spot. The hit goes up the middle.
- **Early contact** (the ball still in front) is θ > 0: the bat further round, pointing toward the
  pull side, matching spec 003's early-goes-left spray. **Late contact** is θ < 0: the bat not yet
  round, behind the spine, matching late-goes-right.
- **Natural reach**: the arc and the contact point sliding along the barrel (radius 0.80 to 1.25 for a
  1.0-unit bat gripped 0.30 out) reach |θ| up to 50°, depth ±0.95 units: the whole ideal band. Contact
  moves from the sweet spot toward the end of the bat as timing worsens, matching spec 003's falling
  power. A normal stride (root offset -0.30 to +0.40 along the pitch line) goes with every swing for
  the look; it is not needed for reach.
- **Out front, in the box** (owner playtest 2026-12-12, replacing the forward lunge): the stride
  stops at +0.17 so the front foot stays in the batter's box, which is centered on the plate. With θ
  at 50° that reaches 1.12 units out front (`batter_reach_ahead`). A ball met further out than that
  comes on along its own pitch to the bat: the contact pose shows at the press, the ball reaches the
  bat up to 8 steps later (`meet_contact_step`), and the hit leaves from there. The rules' result is
  decided at the press, unchanged; only the shown start moves.
- **Lean back**: beyond -0.95 late, θ stays at -50° and the body leans back along the pitch line by
  the remainder, up to 1.45 units at the window end; the hips sit back.

`batter_contact_pose(point)` is a pure solver. A test runs every contact step in the window (31
points) and checks the bat point is within one ball radius (0.14) of the ball where they meet
(SC-003).

**Alternatives considered**: The ball sliding to the bat, or snapping beyond reach (both offered at
clarification; the owner first chose the lunge, then replaced it for early contact after playing it).
Contact always at the sweet spot with only the body moving (loses the end-of-bat read and needs a
longer lunge).

## R6. The snap swing and its streak

**Decision**: On an accepted swing the batter shows its contact pose (R5) on the first frame drawn
after the press. Before that frame shows, nothing waits. A swing streak draws the bat's path: a thin
translucent arc ribbon from θ = -110° (the bat's start behind the batter) round to the contact angle,
visible for 8 steps and fading. The follow-through then plays over 18 steps from the moment the bat
meets the ball, easing out, through keys (`FOLLOW_THROUGH_KEYS`): extension toward the pitcher, the
bat up past the front shoulder, then over it, to a finish with the hands high by the front shoulder,
the bat wrapped behind the neck, the hips open to the pitcher, and the back foot pivoted onto its toe
(owner playtest 2026-12-12). It holds the finish until the next set position. A miss is always at
least 15 steps from the ideal, since every in-window swing is contact in spec 003. It snaps to the
square pose, so the bat crosses the pitch line well in front of or behind the ball, then follows
through.

**Rationale**: The rules decide contact at the press, so any visible lead-in would arrive late (the
pitch moves about 5 scene feet in 0.05 s). The streak shows the swing that "happened" in one frame,
the usual arcade trick (clarification).

**Alternatives considered**: Pausing the pitch at the bat for about 0.1 s (adds lag to every hit;
rejected at clarification).

## R7. The hit leaves from the contact point and still lands where it scored

**Decision**: When a hit resolves, the app records the contact point (the pitch's position at the
contact step, from `Pitch::position_at`) and its offset `O` from `PITCH_CONTACT_POSITION`, in flight
feet. The replay shows `path[i] + O × w(i)`, where `w` eases from 1 at the first point to 0 at the
path index nearest the scored landing (`smoothstep`). The ball starts at the bat and comes down exactly
where the landing marker and the distance say (spec 003 FR-013, SC-003 here). For the roughly 1% of hits that hit the ground within 22 path points, `w` reaches
zero at `MIN_BLEND_POINTS` = 22 instead, so the blend never adds more than 0.5 units per rule step;
their first bounce lands up to about 1.2 units from the marker (measured over 12,400 seeded hits during
planning; see [contact-display.md](contracts/contact-display.md)). The landing marker
switches from distance-reached detection to that path index, so an offset never shows the marker
early. The contact flash plays at the contact point.

**Rationale**: Changes only what is drawn; the rules' path, distance, zone, and points are untouched
(FR-010a, FR-015).

**Alternatives considered**: Re-simulating the flight from the contact point (would change landing
spots and distances: a rule change). Shifting the whole path rigidly (the ball would land up to 15
feet from where it scored).

## R8. The catcher and unhit pitches

**Decision**: The catcher crouches on the pitch line with the glove at depth -2.75, behind the deepest
in-window contact point (-2.60 at the window end), so a late swing never meets a caught ball. Unhit
pitches carry on to the glove: after a swung miss or a no-swing the app keeps moving the displayed
ball along the pitch at the pitch's speed until it reaches the glove, then holds it there until the
next set position. The catcher's glove arm is posed to the pitch's crossing point, which never changes
(one pitch). On a hit the catcher rises and turns to watch (R11).

**Rationale**: Keeps the pitch's on-screen motion continuous. The catcher sits further back than a real
catcher (about 18 scene feet), which the scaled scene and the generous swing window require.

**Alternatives considered**: A closer catcher with the ball passing through the glove until the window
closes (visibly wrong). Ending unhit pitches at a backstop (rejected at clarification).

## R9. The load pose follows the gauge

**Decision**: The figures compute the same `LoadState::from_held(clock - load_start)` the gauge uses,
from the same input-layer load tracking. Building blends from stance to coil by the build fraction.
Full holds a tight coil (hands back, front knee lifted, shoulders turned in). Stale blends from coil
to a sag (knees straighten, hands drop, shoulders open) by the fade. A test checks that the pose's
stage matches the gauge's phase for every held step from 0 to 130 (SC-004a).

## R10. Cues from the app; rules untouched

**Decision**: The app layer publishes a read-only `FigureCues` resource after the rules run each step.
It holds the windup start step, the release step, and the latest contact (step, point, and whether it
was contact or a miss). The flight display offset and the unhit-pitch carry-on (R7, R8) live in the
app's existing presentation state (`BallPresentation`, `GameplaySession`). No code in `src/game/`
changes, and the spec 003 replay test (SC-005) runs unchanged. The pre-pitch pause change shifts
absolute steps only; results depend on contact steps relative to the launch.

## R11. Reactions, idle motion, and reduced motion

**Decision**: Idle: a slow breathing bob (0.5 Hz, 0.01 units) on all figures. Reactions after a hit:
the pitcher turns toward the ball's direction (eased, at most 150°), the batter turns the head and
shoulders to follow it after the follow-through, and the catcher rises and turns. With reduced motion,
the idle bob and all reactions are dropped (figures hold their poses). The windup, release, load pose,
swing, streak, and catch still play, since they carry timing information (FR-014).

## R12. Camera framing

**Decision**: Today's camera stays. The camera tests add the figures' extreme points: the pitcher's
raised knee and arm at full cock, the batter at a full forward lunge and a full lean back with the
bat extended, and the catcher. They must stay within the view at 960x540, 1280x720, 1920x1080, and
2560x1440. The catcher's body at depth -3.30 (mitt pocket at -2.75) is behind the plate, toward the camera's side of the field. The
test confirms it is not cut off.

## R13. Performance and size

**Decision**: About 15 parts per figure (45 entities) sharing about 10 meshes and 4 materials, with
about 40 joint rotations per frame. Both are negligible next to the stadium. Code only, no assets: the
release `.wasm` is expected to grow well under 1%, measured against the T001 baseline (2% budget).
The frame rate is re-measured with `tests/t062-perf-console.js` in Retro Arcade.

## R14. Testing strategy

- Pose samplers and kinematics (pure): the hand at the release point (SC-001), the bat within 0.14 of
  the ball for all 31 window steps (SC-003), the lunge only outside the ideal band, the load stage
  equal to the gauge phase (SC-004a), the same windup timeline every pitch, the catcher's glove behind
  the deepest contact point.
- App: `FigureCues` windup and release steps line up with the launch; the contact point equals
  `Pitch::position_at(contact_step)`; the display offset is the full `O` at the first point and 0 at
  the landing index (or within the FR-010a allowance for hits that land within `MIN_BLEND_POINTS`), and
  the blend adds at most 0.5 units per rule step; an unhit pitch ends in the glove; the pre-pitch
  pause is 150 steps; pausing the game mid-windup and resuming keeps the release on the same rule step;
  every figure is back in its starting pose at a pre-pitch pause, a restart, and a new round.
- Rules: a golden test records seed `0xC0FFEE`'s swing log, score, and a checksum of every flight path
  from spec 003's code before any change, and must pass unchanged afterwards (SC-005). The existing
  replay test only compares two runs of the same code, so on its own it cannot show a rule is
  unchanged. The spec 003 statistical tests also pass unchanged.
- Camera: the extreme poses are in view (R12).
- Browser: the walkthrough in [quickstart.md](quickstart.md), including the owner playtest (SC-008)
  and the frame-rate check (SC-006).
