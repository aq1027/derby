# Contract: Contact Display

How contact, the hit's start, and unhit pitches are drawn, without changing any rule result.
Implemented in `src/app.rs` (published cues and replay state) and `src/presentation/animation.rs` /
`figures.rs` (drawing).

## Contact point (FR-010, clarification)

> **Changed by spec 009**: the bat's reach is no longer one distance. It comes from the height of the ball being met, and a
> middle Starter pitch waits at most 9 steps, not 8. In the plate view the contact flash is smaller and shorter. See
> [batter-and-boxes.md](../../009-plate-view-clarity/contracts/batter-and-boxes.md) and [research R12](../../009-plate-view-clarity/research.md).

> **Distances superseded by spec 008**: the depths and reach below are for today's one pitch, now Starter's fastball down
> the middle. Other pitches differ in speed, path and location, so each has its own window and contact points. The batter
> leans and crouches to reach them, and a hit is met no lower than 0.45. See
> [pitch-view.md](../../008-pitch-variety/contracts/pitch-view.md) and [pitch-model.md](../../008-pitch-variety/contracts/pitch-model.md).

- For an accepted swing that makes contact at `contact_step`, the contact point is
  `Pitch::position_at(meet_step)`: where the bat meets the ball. `meet_step` is `contact_step`
  unless the ball is further out front than the bat reaches from the box
  (`batter_reach_ahead`, 1.12 units ahead of the batter); then it is the first step the pitch comes
  on to that reach, at most 8 steps later (`meet_contact_step`). The cue, with the press step and
  the meet step, is published in `FigureCues.contact` on the resolving step. Until the meet step
  the ball is shown along its pitch; the hit's replay starts from the contact point after it.
- Across the window it ranges from 2.40 units in front of `PITCH_CONTACT_POSITION` (window start) to
  2.40 behind (window end); the ideal band is ±0.96.
- The batter's contact pose is solved to it: a natural swing within the ideal band, the bat at full
  reach out front with the batter in the box for very early contact, a lean back for very late
  contact (research R5).
- The contact flash, including the larger sweet-spot flash, plays at the contact point, and the
  contact or sweet-spot sound plays at the same moment (sound is not positional). Behavior with reduced motion is unchanged from spec 003.

## The hit's start (FR-010a)

> **Changed by spec 014**: one foot is 0.318 units, not 0.154, and the constant is `FIELD_UNITS_PER_FOOT`. The hit's pace is in
> [hit-view.md](../../014-field-scale/contracts/hit-view.md).

- `display_offset_feet = (contact point - PITCH_CONTACT_POSITION) / SCENE_UNITS_PER_FOOT`.
- Replayed point `i` is `path[i] + display_offset_feet × w(i)`, with
  `w(i) = 1 - smoothstep(0, blend_end, i)`, where `landing_index` is the path index nearest the
  scored landing and `blend_end = max(landing_index, MIN_BLEND_POINTS)`.
- Point 0 is the contact point, so there is no jump from the pitch. For about 99% of hits
  `blend_end = landing_index`, so point `landing_index` is the scored landing and the ball lands where
  the marker and the distance say (spec 003 FR-013).
- **No jump, measured (SC-003)**: the blend adds at most 0.5 scene units to the shown ball's movement in
  any rule step (`FLIGHT_PLAYBACK_RATE` = 3 path points). Measured during planning over 12,400 seeded
  hits: blending over `landing_index` alone breaks this for the roughly 1% of hits chopped into the
  ground within 22 path points, so those blend over `MIN_BLEND_POINTS` = 22 instead, and their first
  bounce lands up to about 1.2 units (8 scene feet) from the marker (FR-010a exception).
  A test runs all 31 contact steps across at least 200 seeds and checks the 0.5-unit bound, point 0,
  and point `landing_index` for the hits that land later.
- The landing marker appears when the replay reaches `landing_index`, replacing the distance-reached
  test, so the offset never shows it early.
- The rules' `SwingResult`, flight path, distance, zone, and points are unchanged (FR-015).

## Unhit pitches (FR-011, FR-017)

> **No-swing rule superseded by spec 008**: a pitch no longer expires at the window's end. It can be swung at until 30
> steps after its ideal step, waiting in the glove if it gets there first, and then counts as let go, which uses no
> swing. The glove moves to where the pitch went. See [pitch-model.md](../../008-pitch-variety/contracts/pitch-model.md) and
> [pitch-view.md](../../008-pitch-variety/contracts/pitch-view.md).

- A swung miss resolves at the press (spec 003). From then on, the displayed ball keeps moving along the
  pitch at the pitch's speed instead of disappearing, until it reaches the catcher's glove depth
  (-2.75), then it is held in the glove.
- A no-swing expires at the window end (-2.60), and the ball carries on the last 0.15 units into the
  glove.
- The ball stays in the glove until the next pre-pitch pause begins. It is never hit after being caught, because
  the glove is behind the deepest contact point.

## Timing

- The contact pose shows on the first frame drawn after the press (FR-009, SC-004). Measured with
  `tests/t062-perf-console.js`, the drawn-frame latency stays within 100 ms.
- The ball leaves the pitcher's hand at the release step (SC-001); see
  [figure-timeline.md](figure-timeline.md).
