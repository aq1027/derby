# Research: Clearer Pitches from the Plate View

The numbers come from a throwaway copy of the game measured on 2026-12-15: its own figure, camera and interface code,
with the batter's spot, the camera and the boxes adjustable, run through the existing tests and a few measuring ones. No
game source changed. The implementation's tests re-check them.

Units: scene units, 0.318 to a foot at the batter's scale; rule steps at 120 per second; pixels at 1280x720. `u` and `v`
are the location across and up the zone, as in spec 008. A "ball" is the drawn ball's width at the plate.

## R1. How far the batter moves (FR-001, SC-001, SC-002)

**Decision**: The batter's line moves from x = 0.80 to **1.03**: 0.23 units, about 9 inches. Depth is unchanged.

Gap on the screen between the zone's inside edge and the nearest part of the batter or bat, at its smallest through the
stance and every load in every mode:

| x | High | Middle | Low |
|---|------|--------|-----|
| 0.80 (today) | 0.63 balls | 0.65 | 0.62 |
| 1.02 | 1.97 | 1.99 | 2.01 |
| **1.03** | **2.03** | **2.05** | **2.08** |
| 1.04 | 2.09 | 2.11 | 2.14 |

- The gap today was smaller than the spec's estimate of one ball: the front shin and the cap come closest during the load.
- 1.03 is the smallest spot that meets SC-001 at every height. Further out only costs reach.
- The nearest any strike comes to the batter before it crosses is 1.6 balls. Hard's inside balls come within 1.05, so they
  still look closer than any strike.

**Alternatives considered**: 6 to 8 inches, the spec's first guess, leaves 1.6 to 1.9 balls. Moving the zone or the plate
would change the rules.

## R2. The bat still reaches (FR-005, SC-003)

**Decision**: Work out the bat's reach from the pitch's height, and let the natural stride be a little longer.

- Today the swing assumes one reach, `BAT_SWEEP_REACH` (1.35), at every height. From the new spot that leaves the bat up to
  0.21 from high strikes, where spec 008 allows 0.05.
- The reach becomes `BAT_GRIP_OUT + sqrt(BAT_LENGTH² − (y − knob height)²)`, where the knob height includes the crouch for
  that pitch. It limits both how far around the bat goes and how far ahead the batter can meet the ball.
- `NATURAL_STRIDE_MAX` goes from 0.17 to 0.22. Today's value was set by the old, shorter box.

| Largest bat-to-ball distance | Limit (spec 008) | At 1.03 |
|------------------------------|------------------|---------|
| Strikes, ideal band | 0.05 | 0.029 |
| Strikes, whole swing window | 0.10 | 0.039 |
| Chased pitches that are hit | 0.25 | 0.101 |

Hands and feet stay exactly on the grip and the ground in all of them. On-time contact moves from 0.50–0.82 along the bat
to 0.73–0.99, so it is out on the barrel.

**What changes to the eye**: an early hit cannot be met as far in front. The earliest Starter swing waits 9 steps for the
ball instead of 8 (75 ms, not 67). Over every pitch the longest wait is 16 steps. Middle Starter pitches hit in the ideal band
still do not wait. Only the picture waits; results and flights are the same.

**Found while building (T006)**: late swings lean back further than before, since the bat turns less at this distance. The
owner should look at these in the T008 playtest. How far the body leans back, in scene units, worst and on average:

| Steps late | Strikes, v0.2.0 | Strikes, now | Chases, v0.2.0 | Chases, now |
|------------|-----------------|--------------|----------------|-------------|
| 0 | 0.21, 0.00 | 0.21, 0.00 | 0.21, 0.05 | 0.42, 0.06 |
| 3 | 0.54, 0.15 | 0.86, 0.18 | 0.54, 0.23 | 1.32, 0.43 |
| 6 | 1.18, 0.39 | 1.52, 0.50 | 1.18, 0.60 | 1.92, 0.89 |

**Alternatives considered**:
- Leaning or stepping toward the plate (0.05 to 0.24): not needed for the reach, and it broke the straight-up middle swing.
- A longer bat: it would look wrong against the batter.

## R3. Boxes and dirt (FR-002, FR-003, FR-004)

**Decision**: Boxes 1.27 wide and 1.91 long, centered at x = ±1.085 and z = −0.2. The inside lines stay at ±0.45. The dirt
circle grows from 1.7 to **2.2**: the furthest box corner is 2.07 from home.

The batter's feet stand at x = 1.01 to 1.05 and reach z = 0.50 on early and on-time swings. The box runs from 0.45 to 1.72
and to z = 0.755, so they stay inside.

**Found while building (T006)**: "on time" here means up to the ideal step, as in specs 004 and 008. Later than that the
batter leans back and the back heel can cross the box's back line, even inside the ideal band of 6 steps either way. Today's
short boxes had more of it: of 486 strikes hit 3 steps late the heel was over the line on 144, and now on 42.

## R4. The three heights (FR-007, FR-011, SC-005)

**Decision**: Same distance and angle of view. Only the eye's height and the aim change.

| Height | Eye y | Feet, batter's scale | Aim y (at z = 5) | Zone on screen |
|--------|-------|----------------------|------------------|----------------|
| High | 1.80 | 5.7 | 0.50 | 290 to 445 px |
| Middle | 1.45 | 4.6 | 0.90 | 295 to 452 px |
| Low | 1.10 | 3.5 | 1.20 | 291 to 449 px |

These aims keep the zone in the same place on the screen, so the callouts, the meter and the zone box keep their clearance
with no interface change. The framing, blocking, callout, follow and return checks pass over these ranges:

| Height | Aims that pass |
|--------|----------------|
| Middle | 0.9 to 1.0 |
| Low | 1.1 to 1.3 |

**One margin at High**: on the latest swings the batter leans far back, and from the new spot the front foot ends about 2 px
above the bottom of a 960x540 window, inside the test's safety margin but still on the screen. High must stay exactly
today's camera, so the check for late swings uses the screen's edge instead of that margin.

**Found while building (T011)**: not every pitch is in view to its deepest contact, as FR-011 asks. On the latest swings, the
lowest pitches of Medium and Hard are already below the bottom of a 16:9 window. High has always done this, and spec 008's
check stops at the plate. The lower cameras are better, not worse. Pitches wholly below the screen at the last step a swing
can meet them, at 1280x720:

| Height | Strikes, of 275 | Hard's balls off the zone, of 85 |
|--------|-----------------|----------------------------------|
| High | 24 | 24 |
| Middle | 11 | 21 |
| Low | 0 | 0 |

The tests now hold every pitch in view to the plate, and past it hold Middle and Low to showing no less than High. A lower
aim would bring more of them into view, but Middle's 0.90 is already the lowest that passes the other checks.

**Found while building (T013)**: the scoreboard also touches the batter in Arcade at Large on the last swing of a round, when
`Swing 10 of 10` is at its widest: up to 1% of the batter at High, 0.6% at Middle and 0.4% at Low, in 16:9 windows. Planning
measured `Swing 1 of 10` only.

**Checked while building (T020)**: the ball against the pitcher, in frames of a high and a low Medium fastball at 1280x720. The
ball is drawn in front throughout. At Middle and Low a high strike stays beside or above the pitcher's head and is easy to
see. A low strike drops past the pitcher's arm and then the edge of the white trousers, where it is harder to pick out. High
has the same overlap, but it comes later in the pitch the lower the camera: trousers around step 34 at High, 40 at Middle
and 46 at Low. No color was changed; the owner judges it in the playtest (quickstart step 9).

**Tuning (T021)**: none. The heights and aims are as planned in the table above.

## R5. Low strikes (SC-004)

How far below the zone a strike at its bottom edge ends at the catcher's depth, over all pitch types, speeds and columns:

| Height | Average | Cut against High: least, average, most |
|--------|---------|-----------------------------------------|
| High | 308 px | |
| Middle | 264 px | 10%, 14%, 17% |
| Low | 211 px | 24%, 32%, 37% |

**Decision**: Keep the heights, and correct SC-004, which came from a hand estimate (15% and 40%): every low strike at least
10% at Middle and 20% at Low, averaging at least 14% and 30%.

**Alternatives considered**: An average of 40% needs the eye at 0.95 (3.0 feet), below the middle of the zone, where the
spec puts Low. The owner can still try it in the browser check.

## R6. The rise after a hit (FR-014)

**Decision**: The rise lasts `max(50, ceil(1.5 × distance ÷ 0.148))` steps, with the distance from the chosen eye to
`FOLLOW_EYE`: 50 at High (today's), 53 at Middle, 56 at Low.

**Rationale**: A lower start has further to climb. At 50 steps the eye moves up to 0.156 (Middle) and 0.165 (Low) units a
step, over spec 005's limit of 0.15. With the longer rise, all follow, framing and return checks pass over 200 seeds and
every contact step.

## R7. Where the setting goes (FR-008, FR-010, FR-015a)

**Decision**: The existing Camera row steps through four choices: **Plate, high / Plate, middle / Plate, low / Side view**.
No row is added. The view and the height are stored apart, so C and the side view never lose the height.

**Rationale**: A ninth row was laid out in every theme and size at the four checked screens. On all three phone screens, rows
or buttons ran off the panel or into each other in most themes and sizes. So did 960x540 in Minimal at Large.

**Found on the way**: by the same layout check, today's eight rows already overflow in some phone layouts. In Minimal at
Large at 844x390, for example, part of Back is off the bottom of the screen. That belongs to the phone interface spec and is not changed here.

**Alternatives considered**: A separate row needs scrolling or smaller controls, which is the phone spec's work.

**H** steps High, Middle, Low on the same screens as C, but only in the plate view. H is unused today. The controls list
still fits on the title with the extra line.

## R8. The end of the pitch (FR-018, FR-019, SC-010a)

**Decision**: `PLATE_VIEW_BALL_EXIT_DEPTH` becomes the catcher's glove depth, −2.75. The ball is drawn until then and hidden
after, until the next pre-pitch pause.

**Rationale**: The deepest contact is at about z = −2.6, so a late swing always has a ball to meet. The rules already hold
the ball at the glove, so nothing but the picture changes. Spec 005 carried the ball on to −5.0 only to get it off the
screen. The ball also stays smaller: its largest size came after the glove.

**Found while building (T016)**: until this is done, the lower cameras make the fly-by bigger, because they sit nearer the
ball's path. Past the glove, an unhit ball goes over spec 005's limit of a quarter of the screen for 1 to 3 steps (up to 25 ms):

| Height | Tallest | Pitches over the limit: Starter, Medium, Hard |
|--------|---------|-----------------------------------------------|
| High | 38% | 0 of 25, 0 of 125, 15 of 210 |
| Middle | 41% | 5 of 25, 18 of 125, 30 of 210 |
| Low | 43% | 15 of 25, 41 of 125, 42 of 210 |

Ending the ball at the glove removes it, so User Story 2 should not be released without T024.

**Built (T024)**: that is gone. Every pitch any mode can throw stays within a quarter of the screen at every height and checked
window, and is hidden from the glove on. The ball now vanishes while still on the screen, where before it left by the bottom,
most visibly at Low. Whether that feels too sudden is the owner's call (quickstart step 11).

## R9. The closer camera (FR-016, FR-017, FR-020)

**Decision**: Not built unless the owner asks for it after playing. If asked, offer 15 and 13 feet. Rule out 10.

At Middle, widening the view so the zone stays the same size:

| Distance | Eye z | View | Low strike ends below the zone | Inside strike drifts past the edge | Checks |
|----------|-------|------|--------------------------------|------------------------------------|--------|
| 17 ft (today) | −5.50 | 38° | 264 px | 109 px | pass |
| 15 ft | −4.92 | 42.4° | 310 px | 129 px | return too quick in 4:3 windows, a few high balls near the top edge |
| 13 ft | −4.34 | 47.6° | 388 px | 164 px | the same, more often |
| 10 ft | −3.38 | 59.7° | 771 px | 342 px | late contact is off the screen; the ball crosses the load meter |

**What this means**: closer gives more of the MLB The Show look, but strikes slide further from the zone after the plate.
That works against the first two stories. The owner should see these numbers with the screenshots. The 15 and 13 foot
failures look fixable by lengthening the return and the rise, which would be part of that work.

**Tried (T027) and decided**: the owner kept 17 feet. Side-by-side pictures at Middle showed little to gain: with the zone and
the batter held at the same size, a closer camera mostly makes the pitcher smaller. The drift was plain to see. At 13 feet an
inside strike ended over the batter's leg and a low strike nearly off the screen. A copy with the aim set so the zone stayed put
and a longer return (75 and 95 steps) still failed more checks than the table lists:

| Check | 15 ft | 13 ft |
|-------|-------|-------|
| High balls kept off the screen's edge in the follow | 23 cases inside the 5% margin | 271 cases |
| Space beside the zone at High (SC-001, at least 2 balls) | 1.99 | 1.95 |
| Low curveball's cut at Middle (SC-004, at least 10%) | 9.7% | 7.6% |
| Lowest pitches at the latest contact, at Low | a changeup below the zone is off the screen | so is one at the zone's corner |
| Batter's front foot on the latest swings, at High | off the screen | off the screen |
| Middle pitch clear of the timing meter | passes | fails at the latest contact |

## R10. What must not change (FR-021, SC-006)

With the batter, boxes, reach, stride and heights all changed in the copy, every recorded value in the library tests still
matched except the middle pitch's batter poses, which the spec allows to be updated. `src/game/` needs no edits. The round
tests in `tests/round_flow.rs`, which hold the sample rounds, were not run on the copy; the first task runs them.

## R11. Budgets (SC-011)

**Decision**: `.wasm` growth at most 188,447 bytes (2% of v0.2.0's 9,422,391), and 60 fps on the test devices, as in spec
008. There are no new assets or crates. Per frame, the work is the same camera pose with a different start.

## R12. The contact flash (found in the owner's T026 playtest)

**Found**: the owner said the contact pop looked "right in front of our face", where it used to look closer to the bat. Frames
of the same swings in v0.2.0 and now show the flash in the same place, at the ball, and at the same size. Two things around it
changed: the batter moved 0.23 units away, so the flash no longer overlaps them, and the lower cameras put it at eye level.
It was also never sized for this view: 0.55 units in radius, about 29% of the screen's height on time and 53% on a late hit,
since late contact is nearer the camera.

**First try, not enough**: the flash at 17% of the screen's height on every hit, still 0.18 s long. The owner saw no real
difference, and noticed that v0.2.0 does the same. Frames 1, 4, 8 and 14 steps after contact showed why: the bat has moved on
by about 0.75 units after one step and the ball is gone by the fourth, but the flash stayed behind on its own for over 20
steps, so it looked as if it hung in front of the camera.

**Decision**: In the plate view the flash lasts 0.08 s, not 0.18, so it goes with the bat and the ball. It is 11% of the screen's
height at every height, pitch and timing, scaled by its depth from the camera. A sweet spot is still 1.6 times larger
and half again as long: 17% and 0.12 s. It stays at the contact point. The side view and the colors do not change.

**Alternatives considered**: Carrying the flash on the bat. By the fourth step the bat is behind the batter, and the flash with
it, so nothing marks where the ball was hit.
