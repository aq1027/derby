# Research: Pitch Variety and Difficulty

The numbers below come from throwaway simulations run on 2026-12-14 against the current hit model, camera
and batter figure, and then deleted. They used 20,000 seeded swings per case and 3,000 rounds per player
habit. The implementation's tests re-check them (contracts/pitch-model.md `Rules the tests enforce`).

Units: rule steps at 120 per second, scene units (1 ft = 0.154), degrees. `u` and `v` are the location across
and up the strike zone: `u` is +1 at the inner edge, −1 at the outer edge; `v` is +1 at the top, −1 at the
bottom; (0, 0) is today's pitch.

## R1. The strike zone and locations (FR-005, FR-006)

**Decision**: The zone is centered on today's contact point, `(0, 1.1)` at the plate. It is 0.6 wide (the drawn
plate's width) and 0.8 tall. Inner is +X, the right-handed batter's side.

| Mode | Strikes | Outside the zone |
|------|---------|------------------|
| Starter | `u` of 0, +0.5 or −0.5, equally likely; `v` = 0 | never |
| Medium | `u` and `v` each even over ±0.92 | never |
| Hard | `u` and `v` over ±0.95, pushed toward the edges (exponent 0.7) | Away, high or low: 0.3 to 0.7 past the edge. In: exactly 0.3 past it, at strike heights |

A pitch is a strike when its center crosses inside the zone. Strikes stay inside 0.95 and balls start at 1.3,
so no pitch is a borderline call.

Pitches inside miss by 0.3 only, with `v` inside ±0.95. Farther in, or in and below the zone, the batter's legs or
arms hide the ball as it reaches the plate. At 0.3 it stayed clear at every height from `v` = −1.1 up, for all five
pitches and every load pose.

**Rationale**: The middle of the zone is today's pitch, so FR-010 holds with no conversion. In the simulation
each ninth of Medium's zone got 10% to 13% of pitches (SC-002 asks for 5%).

**Alternatives considered**: A real 17-inch zone to scale is about a third as wide, smaller than the drawn
plate and only slightly wider than the drawn ball. Too small to read.

## R2. Pitch paths (FR-011)

**Decision**: Constant speed toward the plate and constant sideways and vertical acceleration. For a pitch that
reaches the plate at step `T` at `target`, with break `B`:

`position(n) = release + (target − release − B)·s + B·s²`, where `s = n / T`

`B` is how far the pitch bends off a straight line by the time it arrives.

| Pitch | Time against the fastball | `B` across (+ is inner) | `B` down |
|-------|---------------------------|-------------------------|----------|
| Four-seam | 1 | 0 | 0 |
| Two-seam | ÷ 0.97 | +0.35 | 0.15 |
| Slider | ÷ 0.88 | −0.60 | 0.30 |
| Changeup | ÷ 0.84 | +0.15 | 0.60 |
| Curveball | ÷ 0.78 | 0 | 2.00 |

**Rationale**:
- With `B` = 0 the path is today's, so the four-seam needs no special case.
- Most of a squared bend shows near the plate, which reads as late movement.
- The curveball leaves the hand about 10° higher than the fastball and rises 0.15 before it drops, the loopy
  look the owner described. The changeup leaves about 3° above the fastball, so only its speed gives it away.
- Every path in the simulation stayed on screen at 16:9, 4:3 and a phone held sideways.

**After the plate**: the curve keeps falling, and a low one would be underground at the catcher. The ball's
height is held at 0.12 or more, as if it skids into the mitt, and a late hit is met no lower than 0.45, the
lowest point in view at that depth.

**Alternatives considered**: Real drag and spin forces on the pitch need a solver to hit a target and give
nothing the player can see. A curveball `B` of 2.4 loops more, but its low pitches bounced too early.

## R3. Speeds (FR-018a)

| Mode | Four-seam steps | Shown mph: four-seam, two-seam, slider, changeup, curveball |
|------|-----------------|-------------------------------------------------------------|
| Starter | 72 | 85 (only pitch) |
| Medium | 60 | 91, 88, 80, 76, 71 |
| Hard | 54 | 97, 94, 85, 81, 76 |

Steps to the plate are `round(four-seam steps ÷ ratio)`; mph is `round(four-seam mph × ratio)`. Medium runs
from 60 to 77 steps and Hard from 54 to 69.

## R4. Location moves the ideal swing (FR-007, FR-008, FR-009)

**Decision**:
- `ideal step = T − round(4u)`, with `u` held to ±1. The inner middle is 2 steps (17 ms) sooner than the
  middle, and the zone's edge is 4 steps (33 ms) sooner or later.
- The launch direction turns by `16° × u`: 8° to left at the inner middle, 8° to right at the outer middle.

**Rationale** (perfect load, timing even over the ideal band):

| Location | On time, share of fair hits to the matching side | Homers to left field |
|----------|--------------------------------------------------|----------------------|
| Inner middle | 97.7% | 48.5% |
| Middle | 49.8% left | 27.9% |
| Slightly outer (−0.25) | not measured | 18.6%, nearly all left center |
| Outer middle | 97.7% | 10.5%, nearly all left center |
| Outer edge | 100% | 0.9% |

That is the owner's description: inner is easiest to pull, slightly outer can still go out to left center, and
an outside pitch is best hit later. No extra penalty for pulling an outer pitch is needed, because pulling it
takes an early swing that is already weak.

**Alternatives considered**: 6 steps at the edge felt closer to real contact points, but on the Hard fastball it
left only 5 steps after the ideal moment before the catcher had the ball, inside the good-contact band.

## R5. Corners and height (FR-009a, FR-009b)

**Decision**:
- With `r` the distance of (`u`, `v`) from the center, `c = smoothstep((r − 0.5) / (√2 − 0.5))`. It is 0 at all
  three Starter spots and 1 at a corner.
- Exit speed is multiplied by `1 − c × (0.06 + 0.36 × draw)`, with one even draw per swing.
- The launch angle gains `3° × v`, after the load's own limits.

**Rationale** (perfect load, ideal moment):

| Location | Home runs |
|----------|-----------|
| Middle, inner middle, outer middle | 100% |
| Low corners (0.9, −0.9) | 25.6% |
| High corners (0.9, +0.9) | 44.1% |

SC-004a allows at most half of the middle's rate. The draw matters: with one fixed loss, the narrow speed range
of a perfect swing made corners all or nothing (99.6% at high corners with a 14% loss).

Height, over the ideal band: without a load, low strikes gave 36% grounders and liners against 15% for high
ones, and high strikes gave 85% fly balls and pop-ups against 64% for low ones. A tap was nearly the same, and
a perfect load gave 84% against 37%, and 63% against 16%. SC-004c asks for 1.2 times. At 5° a low strike with
no load almost never went out (3.7%), which is not gentle.

## R6. Swings at pitches outside the zone (FR-021)

**Decision**: A swing inside the window at a pitch `out` past the edge misses with chance
`min(0.45 + 0.6 × out, 0.95)`. Contact gets 60% of its exit speed, at most 95 ft/s, and is never a sweet spot or
a crush.

**Rationale**: Misses were 63% just off the plate and 87% at the farthest. The longest of 60,000 chased hits was
227 ft, far short of the 325 ft fence.

## R7. The load (FR-015, FR-015a)

**Decision**: Load parts belong to the mode:

| Mode | Perfect from | Over from |
|------|--------------|-----------|
| Starter | 42 steps (0.35 s) | 84 steps (0.7 s) |
| Medium, Hard | 36 steps (0.3 s) | 96 steps (0.8 s) |

The meter keeps its 12 segments, four for each part, and fills each part evenly over that part's time. Starter's
meter is exactly today's.

**Built in T050**: The over part has no end of its own, so it fills at the perfect part's rate.

**Rationale**: FR-015 wants a load started within 12 steps of the release to be perfect on every pitch. The
shortest hold is Hard's inner fastball (54 − 4 − 12 = 38) and the longest is Medium's outer curveball
(77 + 4 + 12 = 93). Today's 42 to 84 fails both. An overswing on Hard's fastball now means starting at least 42
steps before the release, inside the 120-step windup, so the gamble stays available.

**Alternatives considered**: Parts that change with the pitch would be the most forgiving, but the meter would
give the pitch away (FR-013).

## R8. Late swings and the catcher (FR-003)

**Finding**: The window closes 15 steps after the ideal moment. Starter's ball reaches the catcher's glove 16
steps after the plate, but Hard's fastball gets there in 12. Today's window would let the bat hit a ball already
in the mitt.

**Decision**:
- The window closes at the earlier of 15 steps after the ideal moment and the last step before the glove.
- A pitch is let go only 30 steps (0.25 s) after its ideal moment. A swing between the window's end and that
  step is a swinging miss that reads "Too late". The ball waits in the glove meanwhile, as it does today after a
  miss.

**Rationale**: The ideal band (±6) fits on every pitch: the tightest case, Hard's fastball at the outer edge,
leaves 7 steps. A tap's wider band (±8) loses its last step there and nowhere else. Without the extra 0.25 s a
swing just after the catch would cost nothing, so being late on a fastball would be free.

**Alternatives considered**: Moving the glove back. The ball would be hit off the bottom of the plate view's
screen, and the side view would show a catcher far behind the plate.

## R9. The Medium and Hard pitchers (FR-017 to FR-020, FR-022)

**Decision**: Both draw from a stream seeded by the round seed and the count of pitches thrown, separate from the
hitting stream. Every random choice takes its draws in a fixed order.

- **Medium**: 65% four-seam, and the other four share the rest evenly.
- **Hard, pitch type**: weights of 35 four-seam, 15 two-seam, 20 slider, 15 changeup and 15 curveball, then:
  - The read is the average of the last 5 swings' timing, from −1 (8 or more steps early) to +1 (late), scaled
    down until there are 3 swings.
  - Changeup and curveball × `(1 + 1.2 × early)`. Both fastballs × `(1 + 2.6 × late)`.
  - The last pitch's type × 0.6, and 0 after three in a row.
- **Hard, outside the zone**: chance `0.34 + 0.20 × (chase share − 0.3)`, held between 0.30 and 0.42, over the
  last 5 pitches outside the zone. Never after three in a row outside.
- **Hard, where outside**: sliders away, changeups and curveballs low, two-seams in, four-seams high, in or away.

**Rationale** (simulated players who swing at 80% of strikes and 35% of balls):

| Player | Slow pitches | Fastballs | Outside the zone |
|--------|--------------|-----------|------------------|
| On time | 30.7% | 49.9% | 33% |
| Always early | 43.1% (1.40 times) | 40.5% | 33% |
| Always late | 19.4% | 67.8% (1.36 times) | 33% |

SC-008 asks for 1.3 times. The longest run outside the zone was three (SC-007). Average scores for a human-like
player fell from 1,713 in Starter to 1,337 in Medium and 950 in Hard (SC-009).

**Alternatives considered**: A pitcher that plans whole sequences, or learns across rounds. It is harder to test
and explain, and the weights already react within a few swings. It can come later if Hard feels flat.

**Built in T055 to T062**: No tuning constant changed. A human-like player's average over 1,000 rounds fell from 1,835
in Starter to 1,682 in Medium and 1,282 in Hard (SC-009). The player is not the one simulated above, so only the order
compares.

## R10. Pitches let go (FR-001, FR-002, FR-004)

**Decision**: A pitch let go resolves the round's pitch without adding a swing. The round keeps two counts:
swings taken (1 to 10, shown, and the number each swing's hitting stream uses, as today) and pitches thrown (for
the pitcher's stream). The last pitch is published as a pitch review, with or without a swing. The swing log
holds swings only.

**Rationale**: The hitting stream still uses the swing number, so the first eight swings of the spec 003 sample
round and all ten of spec 007's give today's results (SC-005).

**Consequences**:
- `SwingLogEntry.swung` is always true, so it goes, with the table's "No swing" row.
- Both sample rounds' log hashes cover the whole entry, whose fields change. Before any rule changes, they move
  to hashes of named fields, recorded from today's code: the first eight swings of spec 003's round (its last two
  entries are pitches let go under FR-003) and all ten of spec 007's.

## R11. The batter reaching the pitch (contracts/pitch-view.md)

**Finding**: The bat (length 1.0) meets today's pitch from a spine 0.80 off the pitch line. Outer pitches met
early or late need up to 1.9, and inner ones crowd the hands.

**Decision**: The batter leans toward or away from the plate by the pitch's distance from today's line, from
−0.20 to +0.45. For low contact the batter also crouches, by 0 at a height of 0.9 up to 0.3 at 0.45. A chased
pitch farther out is met with the end of the bat.

**Rationale**: Leaning alone left the bat up to 0.21 from low, late contact. With the crouch it came within 0.05
everywhere in the strike zone, apart from a few late sliders (0.08). Today's pitch is never met below 0.9, so its
poses do not change.

**Also fixed to one path today**, and now following the pitch thrown: where the catcher's mitt waits
(`catch_point`), the plate view's ball after the plate (`plate_view_unhit_ball`), and the contact point's default.

**Found while building T012**: The catcher's arm reaches all three Starter spots, but falls up to 0.28 short toward
the zone's low and outer edges. The crouch now shifts by what the arm lacks, with the feet planted, so the mitt is
within 0.01 of the ball for every Starter strike. A pitch far below the zone would pull the crouch into the ground
(at `v` = −1.7), so Hard's places outside the zone need a limit (T058).

**Found while building T026**: With the lean and the crouch, the bat passes within 0.03 of the contact point over
a grid of the zone and every offset in the window, so no tuning was needed. The lean eases out again during the
follow-through; kept to the end of the finish, it slid the front foot by up to 0.035 on inner pitches. How far
ahead of the plate a low, early pitch can be met now depends on the pitch, since the crouch and lean change the
batter's reach.

**Built in T058 and T064**, for Hard:

- **Bat**: a late swing at a far outside pitch turned so far that the bat fell 0.49 short. The turn now stops where the end
  of the bat reaches (1.35 from the spine), and the batter leans back more instead. Chased contact is within 0.25, and
  every type in Hard within 0.1 over the strike zone; before, the worst late slider was just past it.
- **Feet**: the hips come down when a stretch would lift a foot.
- **Missed chase**: it can be timed well, with the ball right at the bat. Distance alone cannot tell it from a badly timed
  miss, so the contact cue has its own kind, `MissedChase`, known only after the press. The batter swings 0.6 under a ball
  above 1.0, or 0.6 over a lower one, and leans back from an inside one. The bat stays 0.3 or more from the ball for the
  first 12 steps of the follow-through. After that the bat is up over the shoulder and the ball is on its way to the glove,
  so an inside pitch can pass close to the finished bat. Other misses keep today's square swing.
- **Catcher**: the hips stop at 0.25 above the ground, and the chest bows for the lowest pitches instead of the crouch
  sinking further. The mitt still meets the ball.

## R12. The ball's laces (FR-012)

**Decision**: One seam-shaped ribbon mesh, built in code, dark red and unlit, as a child of the ball. It turns
with the rule clock, so pausing freezes it. The shown spin is slower than real (4 to 6 turns a second):

| Pitch | Spin |
|-------|------|
| Four-seam | backspin, 6/s |
| Two-seam | backspin tilted 30°, 6/s |
| Slider | around the line of flight, 6/s |
| Changeup | tilted backspin, 4/s |
| Curveball | topspin, 5/s |

**Rationale**: At a real 33 turns a second, a 60 fps screen shows random flicker, or a ball that seems still.
A mesh needs no image asset and stays sharp at any size.

**Alternatives considered**: A texture on the ball. It adds an asset and needs image support the build leaves out.

**Built in T047**: The laces are a ribbon along a tennis-ball curve, 0.24 of the ball's radius wide and 2% off its
middle. Turned as a four-seam, the seam passes four times a turn. Every other pitch turns the same ball about its
own axis.

**Changed after the playtest (2026-12-15)**: a hit ball used to keep the turn it was met with, and the owner found it looked
like a knuckleball. It now carries on turning from there with the spin the launch already has: 2.7 turns a second for each
1,000 rpm, at most 6, so fly balls turn backward, grounders forward, and hooks and slices sideways. Once it lands it rolls
the way it moves and stops when it stops. Only the drawing changed: the flight, distance and points are the same.

## R13. The strike zone box and the pitch review (FR-012a, FR-014, FR-014a)

**Decision**: Scene shapes at the plate, not interface panels, so they line up with the ball from any window size:
- **Box**: four thin strips, shown during the set (30 steps), fading over the first 60 steps of the windup, gone
  60 steps before the release. With reduced motion it disappears when the windup starts.
- **Ball outline**: a ring the size of the plate view's ball where the pitch crossed.
- **Path line**: one ribbon along the pitch, facing the camera in use, rebuilt once per pitch.
- **Name and speed**: one more line in the result callout, such as `Slider  |  84 mph`.
- After a swinging miss or a pitch let go, the pause grows from 90 to 144 steps (1.2 s).
- After an early swinging miss, the box, outline and path line wait until the ball crosses the plate, and the 144
  steps count from there. The callout still shows at once.

**Rationale**: In the plate view the box covers 40% to 62% of the screen's height, clear of the callout (2% to
26%) and the timing meter (84% to 95%). The shot is still after a pitch that was not hit, so nothing has to
follow it.

**Built in T030**: The strips are 0.02 wide, white, at 85% opacity while fully shown. The box's outside edges are the
zone's.

**Built in T048 and T050**: The ring and the path line are yellow, so they stand apart from the white box by color as
well as shape. The side view has no perspective, so its path line has one width (0.06). On short screens the pitch line
sits beside the swing's detail, not under it: stacked, the Large callout reached the ring at the top of the zone on a
phone 360 px high.

**Found in T037**: The top edge of a high curveball's hump is 1.1% of the screen's height into the callout zone. The zone
is empty until the swing, so only an early swing can draw a callout near it. No tuning was done.

**Found in T065**: On a phone the callout's lines sit side by side with too little room, so they ran together as
`94 mph Outside the zone` and, since User Story 2, `+0 Slider`. They now have 16 pixels more between them there.

## R14. Picking a mode, and best scores (FR-023 to FR-026)

**Decision**:
- A `< Starter >` stepper on the title, the control Settings already uses: one focus stop, Left and Right or a
  click or tap on an arrow. A short line under it describes the mode. Enter still starts the round.
- `difficulty` joins the saved settings, version 5. `Restore defaults` leaves it alone, since it is not a row in
  Settings.
- Best scores: `derby.record` stays as it is and becomes Starter's. Medium and Hard get `derby.record.medium`
  and `derby.record.hard`, in the same format.

**Rationale**: Keeping Starter's key means the existing best needs no conversion (FR-026), and one damaged record
cannot touch another.

**Alternatives considered**: Three buttons side by side take more room than a phone's title has, and add three
focus stops. One record holding all three scores needs a migration.

## R15. Size and speed (SC-012)

The release `.wasm` is 9,389,909 bytes. The budget is 2% growth (187,798 bytes). New work each frame is a few
transforms. One small mesh is rebuilt per pitch. No crates, features, images or sounds are added.

After User Story 1 it is 9,399,917 bytes, 10,008 more than the baseline. After User Story 2 it is 9,415,169 bytes,
25,260 more. User Story 2 needed no change to the data model's tuning constants.
After User Story 3 it is 9,421,369 bytes, 31,460 more than the baseline, and again no tuning constant changed.
