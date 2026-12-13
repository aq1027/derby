# Contract: Contact Display

How contact, the hit's start, and unhit pitches are drawn, without changing any rule result.
Implemented in `src/app.rs` (published cues and replay state) and `src/presentation/animation.rs` /
`figures.rs` (drawing).

## Contact point (FR-010, clarification)

- For an accepted swing that makes contact at `contact_step`, the contact point is
  `Pitch::position_at(contact_step)`: where the ball actually is. It is published in
  `FigureCues.contact` on the resolving step.
- Across the window it ranges from 2.40 units in front of `PITCH_CONTACT_POSITION` (window start) to
  2.40 behind (window end); the ideal band is ±0.96.
- The batter's contact pose is solved to it: a natural swing within the ideal band, a lunge or lean
  back beyond it (research R5).
- The contact flash, including the larger sweet-spot flash, and the contact or sweet-spot sound play
  at the contact point. Behavior with reduced motion is unchanged from spec 003.

## The hit's start (FR-010a)

- `display_offset_feet = (contact point - PITCH_CONTACT_POSITION) / SCENE_UNITS_PER_FOOT`.
- Replayed point `i` is `path[i] + display_offset_feet × w(i)`, with
  `w(i) = 1 - smoothstep(0, landing_index, i)`, where `landing_index` is the path index nearest the
  scored landing.
- Point 0 is the contact point, so there is no jump from the pitch. Point `landing_index` is the scored
  landing, so the ball lands where the marker and the distance say (spec 003 FR-013).
- The landing marker appears when the replay reaches `landing_index`, replacing the distance-reached
  test, so the offset never shows it early.
- The rules' `SwingResult`, flight path, distance, zone, and points are unchanged (FR-015).

## Unhit pitches (FR-011, FR-017)

- A swung miss resolves at the press (spec 003). From then on, the displayed ball keeps moving along the
  pitch at the pitch's speed instead of disappearing, until it reaches the catcher's glove depth
  (-2.75), then it is held in the glove.
- A no-swing expires at the window end (-2.60), and the ball carries on the last 0.15 units into the
  glove.
- The ball stays in the glove until the next pause begins. It is never hit after being caught, because
  the glove is behind the deepest contact point.

## Timing

- The contact pose shows on the first frame drawn after the press (FR-009, SC-004). Measured with
  `tests/t062-perf-console.js`, the drawn-frame latency stays within 100 ms.
- The ball leaves the pitcher's hand at the release step (SC-001); see
  [figure-timeline.md](figure-timeline.md).
