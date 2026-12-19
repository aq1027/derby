# Contract: The Match-up in the Rules

Extends spec 008's pitch rules and spec 003's hitting model. Types in [data-model.md](../data-model.md); reasons in
[research.md](../research.md) R1.

## Terms

- **Mirror** across the pitch line: x → −x. A turning axis mirrors as `(x, y, z)` → `(x, −y, −z)`.
- **Pitcher's terms**: as if the pitcher were right-handed (today's). **Batter's terms**: as if the batter were right-handed.
- **World**: where things are on the field. +X is the third-base side.

## The pitch

| Step | Rule |
|---|---|
| Choose kind and location | In the pitcher's terms, from the round's random draws, as today. Hard reads and records in these terms |
| Path | Today's path from that plan, mirrored when the pitcher is left-handed. Speed and timing unchanged |
| Location in the world | The plan's location, mirrored when the pitcher is left-handed |
| Location in the batter's terms | The world location, mirrored when the batter is left-handed |
| Ideal swing moment | From the location in the batter's terms, as today |

## The hit

| Step | Rule |
|---|---|
| Contact, timing class, load | Unchanged: none of them has a side |
| Launch | Today's launch from the same draws, with the location in the batter's terms |
| Launch in the world | Mirrored when the batter is left-handed: spray and sidespin negated |
| Flight, landing, distance, fair or foul, field zone | From the world launch, as today |

## What does not change

- Right against right: every step above is today's, with no mirror. `Pitch::new` builds that case.
- The random draws: a match-up never changes which numbers are drawn or in what order.
- Best scores, points, fence, foul lines, the pitch mix of each difficulty.

## Rules the tests enforce

- **Unchanged**: every test that exists before this spec passes without edits to its numbers, the camera hash and sample rounds
  included (SC-001).
- **Pitch mirror**: for every kind, every location each difficulty can choose and every step from release to the glove, a left-handed
  pitcher's ball is the mirror of the right-hander's within 1 inch, with the same speed, plate step and window (SC-003).
- **Hit mirror**: for every contact step of the window, loaded and not, every location, and 50 seeds, a left-handed batter facing the
  mirrored pitch lands at the mirror of the right-hander's landing within 1 foot, with the same distance within 1 foot, the same
  points and the mirrored field zone (SC-002).
- **Inside is the batter's**: a pitch on the first-base side is inside to a left-hander: its ideal moment is sooner and it is pulled to
  right field, as the third-base side is for a right-hander.
- **Hard**: over 2,000 pitches on Hard, the kinds thrown are the same for every match-up, and each miss is on the side that suits the
  kind's break in the pitcher's terms (FR-014, acceptance 2.3).
