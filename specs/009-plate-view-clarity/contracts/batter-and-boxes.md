# Contract: The Batter's Spot and the Boxes

Extends spec 004's [figures.md](../../004-player-models/contracts/figures.md) and the batter parts of spec 008's
[pitch-view.md](../../008-pitch-variety/contracts/pitch-view.md). Numbers in [data-model.md](../data-model.md), reasons in
[research.md](../research.md) R1 to R3.

> **Changed by spec 011**: the batter can be left-handed. The numbers below are the right-hander's and have not changed. A
> left-hander stands in the first-base box at the mirror of the same spot, and "inside" is then the first-base side. The tests
> check that a left-hander is the exact reflection, stays in the box and meets the ball. See [mirror-figures.md](../../011-handedness/contracts/mirror-figures.md).

> **Changed by spec 013**: the batter is rounded. What the batter covers and stays clear of is now measured from the parts as drawn,
> not from boxes. See [players-look.md](../../013-better-player-models/contracts/players-look.md).

## The batter

- Stands 1.03 from the pitch's line, at the same depth as before, in both views and every mode.
- The stance and load do not depend on the pitch (FR-006).
- The bat's reach, both around and ahead, comes from the height of the ball being met.

## The boxes

> **Changed by spec 014**: the foul lines start at the boxes' front chalk and no longer run through them. See
> [field-and-fence.md](../../014-field-scale/contracts/field-and-fence.md).

- Both boxes are 1.27 × 1.91, mirrored, with their inside lines at x = ±0.45.
- All chalk around home lies on the dirt circle, the outline's full width included.

## Rules the tests enforce

> **Changed by spec 012**: the bat is round. The gaps below are still measured from its two old boxes, plus a third for the knob, and
> a test checks that every point of both drawn bats is inside them. See [bat-look.md](../../012-wood-aluminum-bats/contracts/bat-look.md).

Over the stance and every load length in every mode, at 1280x720, at each height:

- The gap between the zone's inside edge and the nearest point of the batter or bat is at least 2 ball widths (SC-001).
  Since spec 014 the ball is drawn smaller; the widths are still of the ball as it was then, 0.16 units.
- No strike, of any type in any mode, touches the batter or bat on the screen before it crosses the plate (SC-002).
- Hard's inside balls pass closer to the batter than any strike at the same height, and do not touch the batter or bat
  either. (The batter is nearest at the shin and the cap, so a strike at the knees can pass closer than a belt-high ball.)

Over every pitch type, mode, swing step, the strike grid and every Hard place outside the zone (SC-003):

| Case | Bat to ball, at most |
|------|----------------------|
| Strike, ideal band | 0.05 |
| Strike, whole window | 0.10 |
| Chased pitch that is hit | 0.25 |

- Hands stay on the bat and feet on the ground, within spec 008's limits.
- Feet are inside the box in the stance, the load, and swings up to the ideal step (FR-004).
- No hit in the ideal band on a middle pitch waits for the ball. No Starter middle pitch waits more than 9 steps.
- A missed swing stays visibly clear of the ball, by spec 008's distances.
- The middle pitch's recorded batter poses are updated once, in the task that moves the batter. No other recorded value
  changes (SC-006).
