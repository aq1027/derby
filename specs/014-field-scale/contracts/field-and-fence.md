# Contract: The Field and the Fence

Reasons in [research.md](../research.md) R1 to R3 and R6. Numbers in [data-model.md](../data-model.md).

## The field (User Story 1)

- Home, the foul lines, the bases, the infield, the dirt round home, the track and the fence are placed in feet, times the field scale.
- Base paths are 90 ft and square. Bases are 0.48 units wide.
- The ground is drawn to at least 600 ft in fair territory. Beyond the foul lines it has today's outline, by the field scale: a ball that
  lands far foul comes down past it, as today (FR-006).
- The plate, the boxes, the mound, the rubber, the players, and the plate view while waiting do not move.
- The foul lines start at the front chalk of the batter's boxes and are not drawn through them (the owner's US1 playtest).
- The same colors and surfaces as v0.7.0, in every theme.

## The real fence (User Story 2)

- The fence that is drawn and the fence that is judged come from one function of direction.
- Judged once, where the ball first reaches it: in the air and at least 8 ft high is a home run, and anything else is stopped there.
- A ball that then hooks foul stays a home run, as today.

## The scaled hitting (User Story 2)

- Applied last, after the corner's loss and the chase limit. A pitch outside the zone still cannot give a home run.
- An exit speed of 100 ft/s or less comes out unchanged, whatever the direction.
- A pop-up of 68° or more comes out unchanged too.
- A faster swing never comes out slower than a slower one with the same load, direction and angle.
- Launch angle, direction, spin and the number of random draws are unchanged.

## Best scores (User Story 2)

- Each difficulty reads and writes only its new name. The three old values are byte for byte the same after a finished round.
- With no value under the new name, the title shows no best for that difficulty, as for a new player.

## Rules the tests enforce

- US1 and US3: every recorded pitch, hit, flight and sample round of v0.7.0, unedited (SC-002).
- US1: the batter, the pitcher, the plate and the zone within 1 pixel of v0.7.0 while waiting at 1280x720 (SC-004).
- Over a sweep of directions, distances and heights: every home run is drawn over the fence, every other fair ball inside it, and every
  ball on the side of the line its result says (SC-003).
- US2: 330, 379.5 and 400 ft at 45°, 22.5° and 0°, the same on both sides, and no corner or step in fair territory.
- US2: 20,000 swings for each load at typical timing, on each difficulty: no load, tap and perfect load within 1 home run per ten of
  v0.7.0's recorded shares (SC-008), overswings too. The mix of hit types is the same, fouls within 0.2% of swings.
- US2: spec 003's and 007's rules on the order of the loads and the crush still hold, with their numbers unedited.
- US2: hits recorded in v0.7.0 with an exit speed of 100 ft/s or less keep their launch.
