# Feature Specification: Hitting Model and Ball Flight

**Feature Branch**: `003-hitting-model`

**Created**: 2026-12-12

**Status**: Complete (2026-12-13; all tasks done, release gates pass, and the owner's browser checks
and playtest are recorded in `tests/browser-smoke.md`. The playtest's one critique, some balls looking
"pinball" fast, is a follow-up: a physics-grounded flight trial on its own branch)

**Input**: User description: "Make the hitting much better. Late and early hits seem to land in the same spot; we want hits up the line, center field, right center, and left center, with more trajectory. Add more randomness to the hitting: grounders, hard line drives, pop flies. Maybe a load option: loading gives more power and more chance of a pop-up, grounder, or hard liner; not loading gives a safer fly ball with less distance. Give the ball some physics, such as curving foul pop flies and line drives: not the most complicated thing, but a somewhat real, arcade-style trajectory system we can build on. (Player models with arms, throwing and hitting animations, and a catcher-view camera with a transition on contact are planned as later features.)"

## Context

Today a contacted swing has one of four fixed outcomes. Every early hit leaves the bat along the same
line, every late hit along another, and every ideal hit straight up the middle, so balls land in the
same few spots. The ball flies under gravity alone: it never curves, slows, or carries, and there are
no grounders, line drives, or pop-ups, only one arc shape per timing class.

This feature replaces that with a hitting model in which the swing's timing decides **where** the
ball goes (pull side to opposite field, on a continuous scale), the quality of contact decides **how**
it comes off the bat (grounder, line drive, fly ball, pop-up, and how hard), a small amount of
controlled variation keeps identical swings from giving identical hits, and the ball flies an
arcade-style path with air resistance and spin, so slices and hooks can curve toward or past the
foul lines and well-struck fly balls carry.

The round itself is unchanged: ten pitches, the same pitch speed and path, the same swing window, and
the same screens and themes from spec 002. Fielders, base running, outs, and pitch variety are out of
scope. Player models, animation, and the batter's-eye camera are planned as later features and build
on this one.

## Clarifications

### Session 2026-12-12

- Q: Should 003 add touch controls for the load, given the game has no touch support yet? → A: No.
  Keyboard and mouse only; touch and mobile stay a later feature.
- Q: How is a grounder's distance scored, given no fielders stop it? → A: It rolls and scores where it
  stops, but the ground slows it so even the hardest grounder stops within 180 feet.
- Q: Besides its callout, how does a sweet-spot hit feel different? → A: Its own contact sound and a
  larger contact flash (the flash is dropped under reduced motion).
- Q: Where does the load's state show while the load is held? → A: A small themed gauge near the
  bottom center, where the timing meter appears; the meter then shows the load timing after the
  swing.
- Q: Should Settings offer an easier load option (for example, for one-handed play)? → A: Not in 003.
  Unloaded swings stay fully playable; a load assist may come later with touch support.

### Session 2026-12-12 (US2 playtest)

- Q: Swings the meter called ideal often ended on the warning track or as pop-ups, and only swings
  within about 25 ms of perfect ever left the park. Should every ideal swing be a home run? → A: No.
  Add a small **perfect** band at the center of the ideal band that is almost always a home run, and
  keep strong power across the rest of the ideal band so those swings are often, but not always,
  home runs. The meter shows the perfect band inside the ideal band.
- Q: Every unloaded home run went to center field, because a slightly early or late swing also lost
  power. How should direction and power relate inside the ideal band? → A: Direction keeps following
  timing, but power stays high across the ideal band, so a slightly early ideal swing can be a
  pull-side home run and a slightly late one an opposite-field home run. Home runs down the lines
  stay a reward for the load.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Hits Go Where the Timing Sends Them (Priority: P1)

A player swings a little early and pulls the ball toward left field; on the next pitch they swing a
little late and push it toward right field; a swing right on time goes up the middle. Very early
swings hook down the left-field line or foul; very late swings slice down the right-field line or
foul. Over a round, hits spread across the whole field: both lines, the gaps, and center.

**Why this priority**: This is the most visible problem today (hits landing in the same spot) and the
heart of the request. On its own it makes every swing read differently and rewards timing.

**Independent Test**: Swing at a range of timings across the window and confirm that the landing spots
move steadily from the left-field side (early) to the right-field side (late), with hits landing in
each of the five zones: left line, left-center, center, right-center, and right line.

**Acceptance Scenarios**:

1. **Given** a pitch in flight, **When** the player swings slightly early but inside the window,
   **Then** the ball is hit toward the pull side (left of center for the right-handed batter) and
   lands there.
2. **Given** a pitch in flight, **When** the player swings at the ideal moment, **Then** the ball is
   hit toward the middle of the field (left-center to right-center).
3. **Given** a pitch in flight, **When** the player swings slightly late but inside the window,
   **Then** the ball is hit toward the opposite field (right of center).
4. **Given** two swings that are both early, **When** one is earlier than the other, **Then** the
   earlier swing's ball is, on average, pulled further toward the line.
5. **Given** a swing at the very start or very end of the window, **When** the ball is hit, **Then**
   it goes down or past that side's foul line, and a ball that lands or leaves the field outside the
   line is ruled foul.

---

### User Story 2 - Grounders, Line Drives, Fly Balls, and Pop-ups (Priority: P1)

A player sees a real mix of hits: a hard line drive that stays low and screams into the gap, a high
fly ball that carries to the fence, a weak grounder that bounces to the infield, a towering pop-up
that barely leaves the infield, and a fly ball that curves foul down the line. Each hit's path looks
like a ball in the air: it slows as it goes, line drives sink, well-struck balls carry, and balls hit
off-center curve.

**Why this priority**: Equal with Story 1. Variety in how the ball leaves the bat is what turns a
timing test into hitting. Story 1 decides direction; this story decides height, speed, and shape.

**Independent Test**: Play several rounds and confirm that each hit type appears, that hit types
follow contact quality (cleaner contact gives more line drives and long fly balls; poorer contact
gives more grounders and pop-ups), and that some balls visibly curve in flight.

**Acceptance Scenarios**:

1. **Given** a contacted swing, **When** the hit resolves, **Then** it is one of grounder, line
   drive, fly ball, or pop-up, and its path on screen matches that type (a grounder bounces along
   the ground; a line drive stays low and fast; a fly ball arcs high and deep; a pop-up goes very high
   and lands short).
2. **Given** swings in the ideal band, **When** many are compared with swings at the edges of the
   window, **Then** ideal-band swings produce line drives and deep fly balls more often, and
   edge-of-window swings produce grounders, pop-ups, and fouls more often.
3. **Given** a ball hit toward a line with slice or hook spin, **When** it flies, **Then** its path
   visibly curves toward that line, and it can curve from fair to foul (or the other way) before it
   lands.
4. **Given** two swings with identical timing in the same round position, **When** they come from
   different rounds, **Then** their hits may differ slightly in direction, height, and distance, but
   stay in the same general area and hit type most of the time.
5. **Given** the same round starting value and the same sequence of swing inputs, **When** the
   round is played twice, **Then** every hit, landing spot, and score is identical.
6. **Given** a swing in the perfect band at the center of the ideal band, **When** the hit resolves,
   **Then** it is almost always a home run up the middle.
7. **Given** an unloaded swing in the ideal band but outside the perfect band, **When** the hit
   resolves, **Then** it keeps strong power and is often, but not always, a home run, toward the
   pull-side gap when slightly early and toward the opposite-field gap when slightly late.

---

### User Story 3 - Time the Load for Power (Priority: P2)

Before swinging, the player can load: they hold a separate load control (for example, Shift) to
gather the swing, then swing with the usual swing control while still holding it. The load has its
own timing. Start it too late and the swing comes before the load is full; start it too early and
hold it too long and the load goes stale. A load timed so that it is full at the moment of a
well-timed swing produces the sweet spot: the hardest, cleanest contact in the game, the "didn't
even feel it in the bat" swing that drives the ball deep. A mistimed load still adds some power but
makes the result less predictable, with more grounders and pop-ups. A swing without a load gives
steadier contact that tends toward fly balls, with less distance. The player decides, pitch by
pitch, whether to load, and learns two timings instead of one.

**Why this priority**: It adds a decision and a second skill to each pitch, with the biggest reward
in the game for mastering it, but the hitting model (Stories 1 and 2) must exist first for load to
have anything to change.

**Independent Test**: Play a round loading on every pitch and a round never loading, with similar
swing timing, and compare: the loaded round has longer best hits and a wider spread of hit types;
the unloaded round has more consistent, shorter fly balls. Then time both the load and the swing
well and confirm the sweet-spot result appears and is called out.

**Acceptance Scenarios**:

1. **Given** a pitch is coming, **When** the player holds the load control, **Then** the screen
   shows the load building, then full, then going stale if held too long.
2. **Given** a full load, **When** the player swings in the ideal band, **Then** the hit is a
   sweet-spot hit: top-range exit speed, a line-drive or fly-ball launch, and a distinct callout.
3. **Given** two well-timed swings, one with a full load and one unloaded, **When** they are compared
   over many pitches, **Then** the loaded swings average more exit speed and distance.
4. **Given** a swing made while the load is still building or after it has gone stale, **When** the
   hit resolves, **Then** it gets less power than a full load and a wider spread of launch angles
   (more grounders and pop-ups) than an unloaded swing.
5. **Given** the player loads but never swings, or lets go of the load before swinging, **When** the
   pitch passes, **Then** no swing happens: the pitch ends as a no-swing, or the later swing is
   unloaded.
6. **Given** the keyboard or the mouse, **When** the player loads and swings, **Then** each input has
   its own load control (hold Shift and press Space; hold the right mouse button and click the left)
   and the rules treat them the same.

---

### User Story 4 - Read Every Hit (Priority: P3)

After each hit the result callout names what happened: the hit type, the direction, and the
distance, for example "LINE DRIVE, left-center, 362 ft" or "POP-UP, 140 ft", or "FOUL" for a foul
ball, and marks a sweet-spot hit. The end-of-round results table lists each pitch's hit type and
direction alongside its timing, distance, and points, and shows how each load was timed.

**Why this priority**: It makes the new model legible, helping players learn the link between timing,
load, and result, but the hits themselves (Stories 1 to 3) deliver the core value.

**Independent Test**: Hit one of each type and confirm the callout and results table name the hit
type and direction correctly, in every theme.

**Acceptance Scenarios**:

1. **Given** a contacted fair ball, **When** the result shows, **Then** the callout names its hit
   type, field direction, and distance.
2. **Given** a foul ball, **When** the result shows, **Then** the callout says it was foul.
3. **Given** a completed round, **When** the results table shows, **Then** each row includes the hit
   type, direction, and the load's timing (none, early, full, or late).
4. **Given** a sweet-spot hit, **When** the result shows, **Then** the callout marks it as a sweet
   spot, without relying on color alone.

---

### Edge Cases

- A ball that lands exactly on a foul line, or hits the foul pole, is fair.
- A ball that curves from fair to foul (or foul to fair) in flight is judged where it lands, or where
  it crosses the fence for a ball leaving the field.
- A home run that hooks foul after crossing the fence in fair territory is still a home run.
- A swing at the very first moment of the window (today's "foul tip" case) produces a foul ball
  back or to the side, never a fair hit.
- A miss (swing outside the window) and a no-swing behave as today: no ball in play, no points.
- A pop-up or grounder that never reaches the outfield still has a landing spot and a distance, and
  scores by that distance.
- Pausing during a load cancels the load; resuming starts without one, and the player must press the
  load control again.
- Holding the load control before the pitch is released does not count as a swing; a load started too
  early simply goes stale. A load still held when the window ends gives a no-swing.
- Letting go of the load and pressing it again restarts the load from empty.
- A swing pressed together with the load in the same instant is an unloaded swing (the load has not
  built yet).
- Keyboard auto-repeat while a key is held never triggers a second swing or restarts the load.
- Reduced motion and camera-shake settings change only presentation, never a hit's path or result.
- A very long fly ball still lands within the field's playable area or leaves it as a home run; it
  never flies indefinitely or lands behind home plate as a fair ball.

## Requirements *(mandatory)*

### Functional Requirements

**Direction (Story 1)**

- **FR-001**: A contacted swing MUST send the ball in a horizontal direction set by its timing on a
  continuous scale: earlier contact pulls the ball toward the left-field line, ideal contact sends it
  toward center, later contact pushes it toward the right-field line, for a right-handed batter.
- **FR-002**: Contact at the extremes of the window MUST send the ball down or beyond the nearer foul
  line, and the earliest possible contact MUST produce a foul ball.
- **FR-003**: Hits MUST be able to land in each of five field zones: left line, left-center, center,
  right-center, and right line.

**Hit type and flight (Story 2)**

- **FR-004**: Every contacted swing MUST produce a launch with three properties: horizontal
  direction, vertical launch angle, and exit speed. The launch angle decides the hit type: grounder
  (low or downward), line drive (low and level), fly ball (medium-high), or pop-up (very steep).
- **FR-005**: Contact quality MUST come from timing: swings nearer the ideal moment get higher exit
  speed and more line drives and fly balls; swings nearer the window's edges get lower exit speed and
  more grounders, pop-ups, and fouls.
- **FR-006**: Each hit MUST carry spin derived from its contact: backspin on fly balls and line drives
  helps them carry; sidespin on balls hit toward a line curves them toward that line.
- **FR-007**: The ball's flight MUST include gravity, air resistance that slows it over its flight,
  and a spin effect that lifts or curves it, tuned to look like a real ball while staying
  arcade-friendly (readable arcs, no erratic motion).
- **FR-008**: A grounder MUST bounce and roll after its first contact with the ground and come to
  rest, and MUST be scored where it stops. The ground MUST slow grounders enough that even the hardest
  one stops within 180 feet of home plate, so grounders score below most fly balls. Other hits MUST be
  scored at their first landing (any roll is shown but not scored).
- **FR-009**: A ball MUST be ruled fair or foul by where it lands, or where it crosses the fence for a
  ball leaving the field; a ball on the line or striking the foul pole is fair.
- **FR-010**: A home run MUST be awarded when a fair ball crosses the fence above its height, judged at
  the fence, as today.
- **FR-011**: Each hit MUST include a small amount of controlled variation in direction, launch angle,
  and exit speed, so identical swings do not always produce identical hits. The variation MUST be small
  enough that hit direction and type still follow timing (and load) most of the time.
- **FR-012**: The variation MUST come from a starting value chosen at the start of each round, so a
  round played again from the same starting value with the same inputs produces identical hits,
  landing spots, and scores, in line with the deterministic-rules principle.
- **FR-013**: The ball shown on screen MUST follow the same path the rules computed for the hit, so
  where the ball visibly lands is where it was scored.

**Load (Story 3)**

- **FR-014**: The player MUST be able to load before a swing by holding a load control that is
  separate from the swing control, on keyboard (Shift) and mouse (right button), and MUST be able to
  swing without loading exactly as today.
- **FR-015**: A load MUST have its own timing: it builds from empty to full over a short, fixed time
  while held, stays full for a short time, then goes stale if held longer. The load's state at the
  moment of the swing (building, full, or stale, and how far into each) MUST decide its effect.
- **FR-016**: A swing with a full load MUST raise exit speed and distance compared with an unloaded
  swing of the same timing. A swing with a building or stale load MUST add less power than a full
  load and widen the spread of launch angles, making grounders and pop-ups more likely.
- **FR-017**: A swing in the ideal band with a full load MUST produce a sweet-spot hit: exit speed at
  the top of the game's range and a launch angle in the line-drive to deep-fly-ball range, with only
  a small share of the round's controlled variation. A sweet-spot hit MUST be marked by a distinct
  callout, its own contact sound (an original sound file), and a larger contact flash. With reduced
  motion on, the sound and callout stay and the larger flash is dropped.
- **FR-018**: An unloaded swing MUST favor fly-ball launch angles with a narrower spread and lower
  exit speed than a fully loaded swing.
- **FR-019**: While the load control is held, a small themed load gauge near the bottom center of
  the screen (where the timing meter appears after a swing) MUST show the load filling, then a FULL
  marker, then a STALE marker, without relying on color alone, in every theme and interface size.
  After the swing, the timing meter MUST also show the load timing: none, early (the load had gone
  stale, so it was started too early), full, or late (the load was still building, so it was started
  too late).
- **FR-020**: Loading MUST NOT count as a swing. A load may start before the pitch is released.
  Letting go of the load before swinging cancels it. A load held past the window without a swing
  MUST end the pitch as a no-swing when the window ends.

**Results and scoring (Story 4)**

- **FR-021**: Points MUST be awarded as today: points from carry distance plus the home-run bonus,
  with zero for fouls, misses, and no-swings. Hit type, load, and the sweet spot affect points only
  through the distance and home runs they produce.
- **FR-022**: The result callout MUST name the hit type, the field direction (left line, left-center,
  center, right-center, right line), and the distance for a fair ball, say "FOUL" for a foul ball, and
  mark a sweet-spot hit.
- **FR-023**: The results table MUST show each pitch's hit type, direction, and load timing (none,
  early, full, or late), in addition to the timing, distance, and points it shows today.
- **FR-024**: The timing meter, callout, and themes from spec 002 MUST keep working, in every theme
  and interface size, with the new result information.

**Unchanged**

- **FR-025**: The round length (ten pitches), pitch speed and path, swing window, pause, restart,
  settings, themes, and local-best record MUST work as they do today.
- **FR-026**: A miss and a no-swing MUST behave as they do today.

**Perfect band and ideal power (playtest revision, Stories 2 and 4)**

- **FR-027**: The center of the ideal band MUST be a narrow perfect band (about one sixth of a second
  wide in total, tuned in planning). An unloaded swing there MUST get exit speed at the top of the
  unloaded range and a tight, home-run-friendly launch angle, so it is almost always a home run.
- **FR-028**: Across the rest of the ideal band, exit speed MUST stay high and fall only gently
  toward the band's edges, and launch angles MUST stay mostly in the line-drive to fly-ball range,
  so an unloaded swing there is often but not always a home run. Direction MUST still follow timing
  (FR-001), so slightly early and slightly late ideal swings can leave the park toward the pull-side
  and opposite-field gaps. Outside the ideal band, power MUST keep falling toward the window's edges
  as in FR-005.
- **FR-029**: The timing meter MUST show the perfect band as a distinct region inside the ideal band,
  and its label MUST read "Perfect" for a swing in the perfect band, without relying on color alone,
  in every theme and interface size.

### Key Entities

- **Swing input**: When the swing happened within the pitch, and the load's state at that moment
  (none, building, full, or stale, and how far into it).
- **Load**: When the load control was pressed and released relative to the pitch, giving its state at
  any moment.
- **Contact**: The timing offset from the ideal moment, the resulting contact quality and power,
  and whether it fell in the ideal band and in the perfect band at its center.
- **Launch**: Horizontal direction, vertical launch angle, exit speed, and spin for one hit, including
  its share of the round's controlled variation.
- **Flight**: The ball's path from contact to rest or to leaving the field, with its landing point,
  carry distance, peak height, and whether it crossed the fence.
- **Hit result**: Hit type (grounder, line drive, fly ball, pop-up, foul, home run), field direction,
  fair or foul, distance, points, the load's state at the swing, and whether it was a sweet-spot hit. Recorded in each pitch's swing log
  entry.
- **Round starting value**: The value chosen at the start of a round from which every hit's variation
  in that round is derived.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In a scripted set of 100 contacted swings spread evenly across the swing window, at
  least 10% of fair hits land in each of the five field zones, and the average direction moves
  steadily from the pull side to the opposite field as timing goes from early to late.
- **SC-002**: In a scripted set of 200 contacted swings at varied timing, mixed loaded and unloaded,
  each of grounders, line drives, fly balls, and pop-ups makes up at least 8% of hits, and fouls at
  least 5%.
- **SC-003**: Playing a round twice from the same starting value with the same swing inputs gives
  identical hits, landing spots, and scores 100% of the time, in every theme and with every setting.
- **SC-004**: Timing still matters most: over many rounds, swings in the ideal band average at least
  twice the points of swings in the outer quarter of the window, and at least 90% of ideal-band
  swings are fair.
- **SC-005**: On well-timed contact, fully loaded swings average at least 15% more distance than
  unloaded swings; swings with a building or stale load produce grounders or pop-ups at least 1.5
  times as often as unloaded swings.
- **SC-006**: Sweet-spot hits average the longest distance of any swing kind, at least 90% of them
  are fair line drives or fly balls, and in playtests at least 80% of players can tell a sweet-spot
  hit from an ordinary good hit without reading the score.
- **SC-007**: Home runs are neither guaranteed nor rare: a round of all sweet-spot swings averages
  between 6 and 10 home runs, a round of unloaded swings spread evenly across the ideal band averages
  between 3 and 7, and a round of ideal-band swings with mistimed loads falls in between. (Revised
  after the US2 playtest; was 5 to 9 and 1 to 4.)
- **SC-008**: At least 10% of fly balls and line drives hit toward a line visibly curve by at least
  one ball-width per second of flight relative to a straight path, and no hit's path reverses
  direction or jitters.
- **SC-009**: In playtests, at least 80% of players say hits feel more varied than before, and at
  least 80% can say, after one round, which way an early and a late swing go.
- **SC-010**: The spec 001 and spec 002 performance targets still pass: 60 displayed frames per
  second and visible swing feedback within 100 milliseconds on the desktop baseline, and the
  compressed download grows by no more than 2%.
- **SC-011**: The ball on screen lands within one ball-width of the landing spot used for scoring for
  every hit.
- **SC-012**: In scripted unloaded swings, at least 90% of perfect-band swings are home runs; between
  25% and 75% of the other ideal-band swings are home runs, and at least 10% of those home runs land
  in each of the left-center and right-center zones.

## Assumptions

- Input is keyboard and mouse only, as in specs 001 and 002. Touch and mobile controls remain a later
  feature. There is no load-assist setting; a player who cannot hold two controls can still play every
  pitch unloaded.
- The batter is right-handed, so "pull side" is left field. A left-handed option is out of scope.
- The pitch does not change: same speed, path, and swing window as today. Pitch variety (speed,
  location, breaking balls) is a later feature.
- There are no fielders, catches, outs, or base running. A hit's result is decided by its type,
  direction, fair or foul, distance, and whether it is a home run.
- Distance is the carry to the first landing for fly balls, line drives, and pop-ups, and the distance
  where the ball comes to rest for grounders (at most 180 feet).
- A new round starting value is chosen for every round, so play varies round to round. Showing or
  entering a starting value is not a player feature; it exists for testing and replay.
- The load builds to full over roughly a quarter to half a second and stays full for a similar time
  before going stale; exact values are tuned during planning so that a sweet spot is hard but
  learnable.
- Existing local-best records stay as they are. Scores from earlier versions remain the record to
  beat even though the rules changed.
- The ball-flight model is deliberately simple ("somewhat real but arcade-y"): a small set of tunable
  values for drag, lift, and curve, not a full aerodynamic simulation. It is meant to be extended
  later.
- This feature changes the deterministic hitting rules on purpose. Spec 002's requirement that results
  stay identical to spec 001 no longer applies; new rule tests replace the old expected values.
- Player models with arms, pitching and swing animation, the bat meeting the ball on screen, and the
  catcher-view camera with a transition after contact are out of scope here and planned as later
  features (proposed 004 and 005). This feature's results and flight paths must be usable by them.
