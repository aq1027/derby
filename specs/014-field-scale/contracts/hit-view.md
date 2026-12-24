# Contract: How Hits Are Shown

Replaces the sizes and distances in spec 005's and spec 010's contracts where they differ. Reasons in [research.md](../research.md) R4, R5.

## Pace

- A hit is shown at its true place by the field scale at every step (FR-008).
- A ball, its shadow or its mark over the mound is drawn on the mound's surface, never inside it. The ball is never drawn
  lower than its drawn radius above the ground.
- It starts faster than Natural glides, and eases to its setting's rate. Natural, Quick and Turbo are told apart, in that order.
- No hit is shown for longer than today's limit.

## From the plate

- The ball is on the screen at every step from contact to its end, inside spec 005's margins, at every camera height.
- The camera stays inside spec 005's limits for each step's move, turn and zoom.
- The ball, its shadow and its landing mark follow the far-size rule. Beside the bat the mark is today's size, and the ball 0.65 of it
  (research R10).

## From the side

- While waiting and during a pitch, it shows 1.35 times as much as v0.7.0, from the same direction, with the batter in the same place
  and the ball 0.42 as big on the screen (research R10).
- During a hit it zooms by the ball's distance from home only: never in and out for one bounce, never in a jump.
- When the hit is over, the view returns as it does today.

## Reduced motion

- One still shot that shows the whole hit, from the bat to where the ball ends and its mark.

## Rules the tests enforce

- Spec 005's framing and smoothness tests, over the same hits, with their limits unedited.
- At the same feet, the ball is drawn as a set share of its size on v0.7.0's screen, within 1%: from the plate 0.65 up to 20 ft and 0.9
  from 180 ft, from the side 0.42 and 0.55, and in between them on the way (research R10, SC-005).
- The same step gives the same picture after a pause, or when the steps are asked for in another order.
- Side view: 1.35 times v0.7.0's width with no hit shown, growth at 180 ft and beyond, and at most 0.04 from one rule step to
  the next for the hardest hit (the trial's curve gives about 0.03).
- The recorded camera value for the pitch is unedited; the one for the follow is recorded again only when a
  story tunes the follow (US1, US2, US3).
