# Feature Specification: Pitch Variety and Difficulty

**Feature Branch**: `008-pitch-variety`

**Created**: 2026-12-14

**Status**: Complete (2026-12-15; all tasks done, release gates pass (wasm +31,460 bytes, within budget), and the owner
played and accepted all three modes, recorded in `tests/browser-smoke.md`. Exceptions: the frame rate was not measured on a
real phone, accepted by the owner; the playtest verdicts were given as a whole, so SC-010, SC-010a and SC-011 have no
separate answers; on a phone in Arcade the longest pitch callout crowds the scoreboard, left for the phone interface spec
with spec 006's exception)

**Input**: User description: "Pitch variety with difficulty modes. Starter: straight, slower fastballs, like
the game today. Medium: slightly faster fastballs, mixed with a random off-speed pitch (changeup, slider,
curveball, two-seam fastball, and so on). Hard: the fastest pitches, with the pitcher playing a chess game
to strike you out, mixing pitches to keep you off balance." (owner, 2026-12-13)

## Clarifications

### Session 2026-12-14

- Q: What rules should Hard use: real at-bats with a count, 10 pitches with some outside the strike zone,
  or every pitch hittable? → A: Ten, with pitches the batter can chase, and no count. A round is 10
  **swings**, not 10 pitches, in every mode: a pitch the batter lets go by does not count.
- Q: What does Starter throw? → A: All strikes, all fastballs, one speed, with a bit of variety in where
  they cross the plate. (The exact locations were settled later in this session: three spots, no corners.)
- Q: How does the location change the hit? → A: As in real hitting. An inner pitch is easier to pull for a
  homer. An outer pitch is hit by swinging a bit later. A pitch only slightly to the outer half can still
  be pulled a little for a homer, such as to left center.
- Q: How does the player find out which pitch is coming? → A: Pitch recognition only, with no hints. The
  ball gets red laces like a real baseball: a small extra cue, not a big one. The main cue is how the ball
  comes out of the hand: a 12-6 curveball is loopy, while a fastball and a changeup look close and differ
  mostly in speed. Hints in Starter and Medium are a maybe for later, if the owner finds them worth it.
- Q: Where is the difficulty picked? → A: On the title screen; the game remembers the last choice.
- Q: Does each difficulty keep its own best score? → A: Yes. The existing best becomes the Starter best.
- Q: In Hard, should letting a strike go by cost the player anything? → A: No. It is free in every mode.
- Q: Should a perfectly timed swing on a strike close to a corner be hit as hard as one down the middle? →
  A: Weaker near the corners, but a homer stays possible; the middle, inner middle and outer middle give much
  better results. The best moment to swing shifts a little with the location, later for an outside pitch.
  The load is forgiving: a player who loads for the fastball still has leeway to adapt to a slider or
  curveball, because swing timing matters most. Locations spread out as the difficulty goes up. Starter is
  for learning and uses three spots: middle, inner middle and outer middle. Medium throws anywhere in the
  strike zone, not off the plate, with less frequent off-speed pitches. Hard is like a pro: it may open with
  a curveball well off the plate, or a fastball down and in. Pitch speeds go up in Medium and again in Hard.
- Q: Should the player see the strike zone on screen? → A: In every mode, the zone's box shows before the
  pitcher's windup, then fades away. After the pitch, the game shows the ball's outline where it crossed, the
  speed, the pitch type and the line of the pitch's path. The exact look and timing are tuned in the playtest.
- Q: Should the height of a pitch change how the ball comes off the bat? → A: Yes, gently. Low pitches lean
  toward grounders and line drives, high ones toward fly balls and pop-ups. Timing and load still matter most.
- Q: How fast should the Hard fastball feel? → A: Fast but readable: about 0.45 seconds to the plate in Hard
  and 0.5 in Medium, against today's 0.6 in Starter, shown as roughly 97 and 91 mph.

### Session 2026-12-15

- Q: Now that all three modes are built, are hints in Starter and Medium worth a later spec? → A: No, skip them.
  Pitch recognition stays the only way to tell a pitch, in every mode.

## Background: the pitch today

Every pitch is the same: one speed, one straight path, over the middle of the plate. A round is 10 pitches,
and a pitch the batter lets go by uses one of them up ("No swing"). So does a swing made after the ball has
passed, which the game also reads as "No swing". Once a player learns the one rhythm, nothing about the
pitch asks for a new decision.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Ten swings, at pitches that move around the plate (Priority: P1)

A player starts a Starter round. Every pitch is a fastball at today's speed and a strike, but not always in
the same spot: it comes down the middle, over the inner middle or over the outer middle. These three spots
make Starter the mode for learning how location changes the swing. The player can let a pitch go and wait for
a better one, because only swings count. Where the pitch crosses changes how to hit it: an inner pitch is met
sooner and pulled to left field, and an outer pitch is met a little later and driven toward right center.

**Why this priority**: It improves the game everyone already plays, and the other modes need both parts of
it: free takes and pitch location. It is worth releasing on its own.

**Independent Test**: Play a Starter round. Let several pitches go and check that the swing count does not
move. Swing on time at inner, middle and outer pitches and check that the hits go left, to center and
toward right center.

**Acceptance Scenarios**:

1. **Given** a round in any mode, **When** a pitch passes with no swing, **Then** the swing count, the score
   and the results stay the same, and another pitch follows.
2. **Given** a round, **When** the player has swung 10 times (hits, fouls and misses), **Then** the round
   ends, however many pitches were thrown.
3. **Given** a Starter round, **When** pitches are thrown, **Then** each is a fastball at today's speed that
   crosses at one of three spots: middle, inner middle or outer middle.
4. **Given** an inner pitch, **When** the player swings at its ideal moment, which is a little sooner than
   for a middle pitch, **Then** the ball goes to the pull side (left of center).
5. **Given** an outer pitch, **When** the player swings at its ideal moment, which is a little later than
   for a middle pitch, **Then** the ball goes to the opposite field (right of center).
6. **Given** a pitch slightly to the outer half, **When** the player swings a little early but still in the
   good-contact window, **Then** the ball can still be a home run to left center.
7. **Given** a pitch that has just gone past the bat, **When** the player swings a moment too late,
   **Then** it counts as a swing and a miss, not as a pitch let go.
8. **Given** the pause before a pitch, **When** the pitcher has not started the windup, **Then** the strike
   zone's box shows over the plate; **When** the windup starts, **Then** the box fades and is gone before the
   release.

---

### User Story 2 - Pick a difficulty, and face Medium's mix (Priority: P2)

On the title screen the player picks Starter, Medium or Hard, and sees that mode's best score. In Medium the
fastball is faster, pitches can cross anywhere in the strike zone, corners included, and now and then the
pitcher throws something else: a two-seam fastball, a changeup, a slider or a curveball. The player tells
them apart by watching the ball: how it leaves the hand, how fast it comes, how it bends and, up close, how
its red laces spin. After the pitch, the game names it and gives its speed, so the player learns what they
saw.

**Why this priority**: This is the variety itself. It needs the pitch locations from User Story 1.

**Independent Test**: Pick Medium and play a round. The fastballs are faster than Starter's, the off-speed
pitches are slower and bend in their own ways, nothing names a pitch before it has passed or been hit, and
the best score is kept apart from Starter's.

**Acceptance Scenarios**:

1. **Given** the title screen, **When** the player changes the difficulty by keyboard, mouse or touch,
   **Then** the choice shows in words, and the best score shown is that mode's.
2. **Given** a difficulty was picked, **When** the game is closed and opened again, **Then** the same
   difficulty is picked.
3. **Given** a Medium round, **When** pitches are thrown, **Then** most are fastballs faster than Starter's,
   the rest are drawn at random from the other pitches, and all cross inside the strike zone, spread over
   the whole of it.
4. **Given** a changeup, **When** it is released, **Then** it leaves the hand on a path close to the
   fastball's and arrives later.
5. **Given** a curveball, **When** it is released, **Then** it first rises out of the hand and then drops,
   a loop the player can see early.
6. **Given** any pitch, **When** it is on its way, **Then** nothing on the screen, and no sound, says which
   pitch it is, apart from the pitcher and the ball themselves.
7. **Given** a pitch was missed or let go, **When** its result shows, **Then** the strike zone's box, the
   ball's outline where it crossed, the line of its path, its name and its speed show with it.
8. **Given** a pitch was hit, **When** its result shows, **Then** its name and speed show with it.
9. **Given** a player who loaded for the fastball, **When** the pitch turns out to be a slider or curveball
   and they wait and swing at its ideal moment, **Then** the load still counts as perfect. Being fooled by
   the speed costs them through swing timing, not the load.
10. **Given** a strike close to a corner, **When** the player swings at its ideal moment, **Then** the hit is
    usually weaker than off a pitch over the middle, but it can still be a home run.
11. **Given** many well-timed swings at low strikes and at high strikes, **When** the hits are compared,
    **Then** the low ones give more grounders and line drives, and the high ones more fly balls and pop-ups.

---

### User Story 3 - Outguess the Hard pitcher (Priority: P3)

In Hard the pitches are the fastest in the game, and the pitcher works like a pro trying to beat the player.
The first pitch might be a curveball well off the plate, the next a fastball down and in. Some pitches miss
the strike zone on purpose, such as a slider that starts over the plate and slides off it. Swinging at one
wastes a swing on a miss or weak contact; letting it go is free. The pitcher also watches how the player
swings. Someone out in front of everything sees more slow pitches, someone always late sees more fastballs,
and someone who chases gets more pitches to chase.

**Why this priority**: It is the deepest mode and the one for experienced players. It builds on both earlier
stories.

**Independent Test**: Play Hard three ways: always swinging early, always swinging late, and swinging at
everything. The mix of pitches shifts against each habit. Then play by laying off the pitches outside the
zone and check that none of them uses a swing.

**Acceptance Scenarios**:

1. **Given** a Hard round, **When** pitches are thrown, **Then** the fastball is faster than Medium's, every
   pitch type can appear, and some pitches cross outside the strike zone.
2. **Given** a pitch outside the zone, **When** the player swings at it, **Then** it counts as a swing and
   gives a miss or weak contact, never a home run.
3. **Given** a pitch outside the zone, **When** the player lets it go, **Then** it costs nothing.
4. **Given** the player has swung early at recent pitches, **When** the pitcher picks the next ones,
   **Then** slow pitches become more likely; after late swings, fastballs do.
5. **Given** the player has chased recent pitches outside the zone, **When** the pitcher picks the next
   ones, **Then** pitches outside the zone become more likely, within the limits in FR-020.
6. **Given** any Hard round, **When** the player keeps waiting, **Then** a strike always comes within a few
   pitches.

---

### Edge Cases

- A swing pressed before the release does nothing, as today: it is neither a swing nor a miss.
- A swing pressed just after the ball has passed is a swinging miss, even if the catcher has just caught it
  (FR-003). Once the game shows the pitch as let go, a press does nothing.
- A load held through a pitch that is let go ends with that pitch; the next pitch needs a fresh press, as
  today.
- A player who never swings keeps getting pitches until they swing, pause or quit. The round does not end by
  itself, and no best score is saved.
- Pausing and resuming during a pitch does not change its type, speed, path or location.
- Restarting or leaving a round forgets the Hard pitcher's read of the player; each round starts fresh.
- The difficulty cannot change during a round. Restart and Play again keep the same difficulty.
- A saved difficulty the game does not recognize falls back to Starter and leaves the other settings alone.
- A damaged best score for one difficulty does not affect the other two.
- If the device cannot save, the picker still works for the session, and best scores stay hidden, as today.
- An outer pitch near a corner that is pulled hard is weak contact, not a home run.
- The ball stays in view for its whole path, curveballs and pitches outside the zone included, and is never
  hidden behind the batter, the pitcher or the interface.

## Requirements *(mandatory)*

### Functional Requirements

**Rounds and swings**

- **FR-001**: A round MUST end after 10 swings in every mode. Hits, fouls and swinging misses are swings.
- **FR-002**: A pitch let go MUST NOT use a swing, change the score or add a row to the results table, in
  the strike zone or out of it. The next pitch MUST follow after the usual pause.
- **FR-003**: A swing made after the swing window closes MUST count as a swinging miss until 0.25 seconds
  after the pitch's ideal moment, even if the catcher already has the ball. After that the pitch was let go,
  and a press does nothing. A press before the release MUST still do nothing.
- **FR-004**: The round counter MUST count swings and say so ("Swing 3 of 10", not "Pitch 3 of 10") in every
  theme.

**Location**

- **FR-005**: Each pitch MUST have a location where it crosses the plate: inner to outer, and low to high.
  Strikes cross inside the strike zone.
- **FR-006**: Locations MUST spread out as the difficulty goes up. Starter MUST use exactly three spots, all
  at middle height: middle, inner middle and outer middle. Medium MUST use the whole strike zone, corners
  included, and nothing outside it. Hard MUST use the whole zone and places outside it.
- **FR-007**: A pitch's ideal swing moment MUST depend on its location: sooner the further inside it is, and
  later the further outside. The swing window MUST move with it, and the timing readout MUST measure from
  that pitch's own ideal moment.
- **FR-008**: A swing at the ideal moment MUST send an inner pitch to the pull side, a middle pitch to center
  and an outer pitch to the opposite field, changing smoothly with the location.
- **FR-009**: Pulling a pitch for a home run MUST be easiest on inner pitches and get harder the further
  outside the pitch is. A pitch slightly to the outer half MUST still allow a home run to left center.
- **FR-009a**: A well-timed hit MUST keep full or nearly full power over the middle, inner middle and outer
  middle, and lose power smoothly as the location nears a corner of the strike zone. A perfectly timed swing
  at a corner strike MUST still be able to hit a home run.
- **FR-009b**: The height of a pitch MUST gently tilt the launch: lower pitches toward grounders and line
  drives, higher ones toward fly balls and pop-ups. Swing timing and load MUST still matter more than height,
  and a pitch at middle height MUST launch as it does today.
- **FR-010**: A fastball at Starter speed over the exact middle of the plate MUST give exactly today's result
  for the same swing and load, so the hitting the owner has approved stays as it is.

**Pitch types**

- **FR-011**: The game MUST have five pitches: four-seam fastball, two-seam fastball, changeup, slider and
  12-6 curveball. For the right-handed batter, each MUST have its own speed and movement:

  | Pitch | Speed | Movement |
  |-------|-------|----------|
  | Four-seam fastball | fastest | close to straight |
  | Two-seam fastball | just under the four-seam | late run toward the batter |
  | Changeup | clearly slower | leaves the hand like the fastball, sinks late |
  | Slider | between the fastball and the changeup | late slide away from the batter |
  | 12-6 curveball | slowest | loops up out of the hand, then drops steeply |

- **FR-012**: The ball MUST have red laces that spin to suit the pitch. They are a small cue: every pitch
  MUST stay recognizable from its release, speed and path alone.
- **FR-012a**: In every mode, a box marking the strike zone MUST show over the plate before the windup, fade
  once the windup starts, and be gone before the release. With reduced motion it MUST disappear without the
  fade.
- **FR-013**: Before a pitch is hit, missed or past the catcher, the game MUST NOT name it or hint at it by
  text, color, sound or a marker. The pitcher's windup MUST be the same for every pitch.
- **FR-014**: After each pitch, including one let go, the game MUST show its name and its speed in miles per
  hour, in every theme and interface size, without covering the result.
- **FR-014a**: After a pitch that was missed or let go, the game MUST also show a pitch review: the strike
  zone's box, the outline of the ball where it crossed the plate, and the line of its path from the release.
  When the player swings before the ball arrives, the review MUST wait until the ball crosses the plate. In
  Hard, after a pitch let go, the game MUST also say whether it was in or outside the zone. The review MUST be
  gone before the next windup starts.
- **FR-015**: The load MUST be forgiving of the pitch type. In Medium and Hard, a load started at the release,
  or up to 0.1 seconds either side of it, MUST be perfect at the ideal swing moment of every pitch the mode
  throws, from the fastball to the curveball.
- **FR-015a**: The load parts MUST be the same for every pitch within a mode, so that the load meter never
  gives the pitch away. Starter MUST keep spec 007's hold times (perfect from 0.35 to 0.7 seconds). Medium
  and Hard MUST share a longer perfect part, from 0.3 to 0.8 seconds, which FR-015 needs at their speeds. An
  overswing and a crush MUST stay possible in every mode.

**Difficulty modes**

- **FR-016**: **Starter** MUST throw only four-seam fastballs, all strikes, all at today's speed, at the three
  spots in FR-006.
- **FR-017**: **Medium** MUST throw a fastball faster than Starter's for most pitches, and a pitch drawn at
  random from the other four for the rest. All are strikes.
- **FR-018**: **Hard** MUST throw the fastest fastball of the three modes and mix all five pitches, with some
  crossing outside the strike zone. Any type and any location MUST be possible on any pitch, the first
  included, within the limits in FR-020.
- **FR-018a**: The four-seam fastball MUST take about these times from the release to the plate, and show about
  these speeds. The other pitches take longer, by type.

  | Mode | Time to the plate | Speed shown |
  |------|-------------------|-------------|
  | Starter | 0.6 s (today's) | 85 mph |
  | Medium | 0.5 s | 91 mph |
  | Hard | 0.45 s | 97 mph |

> **Changed by spec 014**: the times are 0.65, 0.55 and 0.45 s, from a mound at 60.5 ft. The speeds shown are the same. See
> [mound-and-timing.md](../014-field-scale/contracts/mound-and-timing.md).

- **FR-019**: The Hard pitcher MUST choose each pitch from the recent pitches and how the player has handled
  them this round: more slow pitches after early swings, more fastballs after late swings, and more pitches
  outside the zone after chases.
- **FR-020**: The Hard pitcher MUST stay fair and unpredictable: never the same pitch type more than three
  times in a row, never more than three pitches in a row outside the zone, and never a certain next pitch
  for the player to rely on, apart from those two limits.
- **FR-021**: A swing at a pitch outside the zone MUST give a miss or weak contact, never a home run,
  whatever the timing or load. The further outside, the more often it misses.
- **FR-022**: Every pitch MUST be deterministic: the same round, difficulty and player actions MUST always
  give the same pitches and the same results.

**Picking a mode and best scores**

- **FR-023**: The title screen MUST let the player pick Starter, Medium or Hard by keyboard, mouse or touch,
  and show the choice in words, in every theme and interface size and on a phone held sideways.
- **FR-024**: The game MUST remember the last difficulty picked on the device. New players, and players whose
  saved settings are from before this feature, MUST start on Starter.
- **FR-025**: Each difficulty MUST keep its own best score. The title screen MUST show the picked mode's
  best, and the results MUST name the mode and compare the score with that mode's best only.
- **FR-026**: A best score saved before this feature MUST be kept as the Starter best.
- **FR-027**: Scoring MUST stay unchanged and be the same in every mode.

### Key Entities

- **Difficulty**: Starter, Medium or Hard. Sets the pitches, their speeds and whether pitches can miss the
  zone. Picked on the title screen, fixed for a round, remembered on the device.
- **Pitch type**: one of the five pitches, with its speed for the mode, movement, spin and name.
- **Pitch location**: where a pitch crosses the plate, inner to outer and low to high, and whether that is
  inside the strike zone. Sets the pitch's ideal swing moment, and where and how well it can be hit.
- **Pitch review**: what shows after a pitch that was not hit: the zone's box, the ball's outline where it
  crossed, the line of its path, and the pitch's name and speed.
- **Pitcher's read**: what the Hard pitcher remembers this round: recent pitches, and whether the player was
  early, late, chasing or letting them go.
- **Best score**: the best completed round on this device, one for each difficulty.

## Success Criteria *(mandatory)*

### Measurable Outcomes

Measured over at least 10,000 simulated pitches for each mode or case, unless stated otherwise.

- **SC-001**: In simulated rounds with any number of pitches let go, every completed round has exactly 10
  swings and 10 results rows.
- **SC-002**: In Starter, every pitch is a strike at one speed over one of the three spots, and each spot gets
  at least 25% of pitches. In Medium, every pitch is a strike, and each ninth of the strike zone (three
  across by three high) gets at least 5% of pitches.
- **SC-003**: With swings at the ideal moment, at least 90% of fair hits off clearly inner pitches land left
  of center, and at least 90% off clearly outer pitches land right of center.
- **SC-004**: With swing timing spread evenly across the good-contact window, home runs to left field are
  most common on inner pitches, then middle, then outer, and pitches slightly to the outer half still give
  some home runs to left center.
- **SC-004a**: With perfect loads and swings at the ideal moment, the home run rate over the inner middle and
  outer middle is at least 80% of the rate over the middle. At the corners it is above zero and at most half
  of the rate over the middle.
- **SC-004b**: In Medium and Hard, a load started anywhere from 0.1 seconds before the release to 0.1 seconds
  after it, with a swing at the ideal moment, is a perfect load for every pitch type and location in the mode.
- **SC-004c**: With the same loads and well-timed swings, strikes in the low third of the zone give at least
  1.2 times the share of grounders and line drives that strikes in the high third give, and the high third
  gives at least 1.2 times the share of fly balls and pop-ups. Home runs stay possible at both heights.
- **SC-005**: Thrown only middle fastballs at Starter speed, both fixed sample rounds from specs 003 and 007
  give the same result as the current game for every swing. The one planned change is the end of the spec
  003 round: its last two entries are a pitch let go and a press 0.33 seconds late, which is also a pitch let
  go (FR-003), and neither counts any more (FR-002).
- **SC-006**: In Medium, between 60% and 70% of pitches are four-seam fastballs, and each other pitch makes up
  at least 5%.
- **SC-007**: In Hard, between 25% and 40% of pitches cross outside the zone, with no run longer than three.
- **SC-008**: Against a simulated player who always swings early, Hard throws at least 1.3 times the share of
  slow pitches (changeups and curveballs) that it throws to one who swings on time. Against one who always
  swings late, it throws at least 1.3 times the share of fastballs.
- **SC-009**: For the same simulated player, with human-like timing errors and no habit for the pitcher to
  use, the average score falls from Starter to Medium to Hard.
- **SC-010**: In a playtest, the owner can name the pitch correctly for at least 7 of 10 Medium pitches
  before its name shows, after a few practice rounds, on a computer and with no hints.
- **SC-010a**: In a playtest, the owner can read the whole review after a pitch let go, on a computer and on a
  phone-sized screen, without the wait for the next pitch feeling slow.
- **SC-011**: In a playtest, the owner finds each mode worth playing, and finds that a loss to the Hard
  pitcher feels earned rather than random.
- **SC-012**: The game keeps the frame rate and download budget its plan sets, on a computer and a phone.

## Assumptions

- **A patient Hard player can wait for a good pitch at no cost**, because letting any pitch go is free. The
  playtest checks whether that makes Hard too easy; changing it would be a new owner decision.
- **The pitch review gives nothing away**: the owner ruled out hints before the swing. The review shows only
  once the pitch is over, so it teaches recognition.
- **A hit shows only the name and speed**, because the view follows the ball away from the plate.
- **The box and the ball's outline are for the plate view.** The side view sees the plate edge-on, so it shows
  the path line, the name and the speed.
- **The pause after a pitch that was not hit may get longer** to leave time to read the review. The playtest
  settles how long.
- **Only Hard throws outside the zone**: Medium's challenge is speed and movement, not chasing.
- **The speeds in FR-018a are starting points** for the playtest, except Starter's time, which is today's. The
  miles per hour shown are chosen to sound like real baseball, as the field and camera are not to scale.
- **An overswing in Medium and Hard is a choice, not an accident**: the player overswings by starting the load
  well before the release, not by being fooled by a slow pitch. Planning showed that spec 007's hold times (its
  FR-002a) are too short for this once location and 0.1 seconds of leeway are counted, so FR-015a sets longer
  ones for Medium and Hard.
- **The swing window is the same for every pitch, but closes once the catcher has the ball.** On the fastest
  pitches that cuts off only the latest, weakest contact; good contact keeps its full window on every pitch.
- **The batter stays right-handed and the pitcher throws right-handed**: inner is the batter's side, and the
  pull side is left field.
- **The results table keeps its columns**: adding the pitch type would crowd it on a phone.
- **No new sounds or windup animations.**

## Out of Scope

- A count, strikeouts, walks and outs. They stay a possible later step for Hard.
- Hints for Starter and Medium. The owner decided against them (2026-12-15), so no later spec is planned.
- Moving the bat to aim: the player still chooses only when to swing and how long to load.
- More pitches (cutter, splitter, knuckleball), named pitchers, and left-handed pitchers or batters.
- Changes to the ball's flight after contact, the fence, the replay speed or the four kinds of load.
- Online leaderboards.
