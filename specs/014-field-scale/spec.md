# Feature Specification: Field Scale

**Feature Branch**: `014-field-scale`

**Created**: 2026-12-23

**Status**: Complete (2026-12-24; all tasks done, release gates pass (`.wasm` and sounds +3,556 bytes, within budget; opening time and frame
rate as v0.7.0). Kept by the owner: the full-size field, the real fence with the scaled hitting and new best scores, the hits' pace as
built, and the mound at 60.5 ft with their own pitch times, 0.65, 0.55 and 0.45 s. The ball was made smaller after that, to the size they picked (T039). Nothing was turned down. Accepted exceptions: overswings
on Starter give 2.8 home runs per ten, not 3.4, and phones and tablets were emulated. Not released yet)

**Input**: User description: "I am leaning on either fielders or field/ball and player scale first", then "I would say we should try to
scale even base paths, mound from the plate, and we should sync in the timing again, maybe its done last, so we do some of the other
work first and if its last we can decide to not keep it if we dont like it" (owner, 2026-12-23).

## Background: two scales today

The players, the bat, the plate and the batter's boxes share one scale. The field shares another, about half as big (48%).

| Thing | Meant to be | How big it looks next to the players today |
|---|---|---|
| Batter | 6 ft tall | 6 ft (12 ft next to the field) |
| Base path | 90 ft | about 44 ft |
| Fence, at its distance from home | 325 ft | about 157 ft |
| Fence height | 8 ft | under 4 ft |
| Pitcher's rubber from the plate | 60.5 ft (the game says 75) | about 36 ft |
| Ball while batting | 2.9 in across | about twice that, on purpose, so it can be seen |

With only a pitcher and a catcher on the field this is easy to miss. It matters now because fielders come next: an outfielder drawn
like today's batter would stand taller than the fence, and a baseman would take up far too much of the infield.

Pitch timing was tuned by the owner's playtests in specs 007 to 009, and the pace of hits in spec 010. Both feel good today. So the
field's size comes first, then the real fence with the hitting scaled to it, then the look of hits, and the pitching distance with its
timing last. The fence and the mound can each be left out.

The fence is also not a real one's shape: it is 325 feet from home in every direction, where a real one is about 330 feet down the lines
and 400 feet in center.

## Clarifications

### Session 2026-12-23

- Q: How far back should the mound go if the picked field is between today's size and full size? → A: Match the field: 60.5 feet by the
  field's scale, its true spot on the diamond. The aim is a real baseball field's dimensions, so the full size is the one to beat.
- Q: Should the fence stay 325 feet from home all the way round, or get a real one's shape, about 330 feet down the lines and 400 feet in
  center? → A: A real fence's shape.
- Q: With today's hitting, that fence takes home runs away: per ten typically timed swings, 9 to 8 with a perfect load, 8 to 2 with a tap,
  and 7 to almost none unloaded. How should the spec handle it? → A: Make it a part of its own that the owner plays, then keeps or turns
  down; and (with the next answer) scale the hitting to the new fence from the start, so that it looks and feels the same.
- Q: What should happen to the best scores if the real fence is kept? → A: Start new ones.
- Q: Which field size, after playing today's, a middle one and the full one? → A: Full size for everything. The one thing that looked better
  on the middle field was the infield in the side view, where the full one is cut off.
- Q: Should the side view zoom out a little, so that the whole infield fits as it did on the middle field, with the players about a
  quarter smaller there? → A: Yes, zoom it out.
- Q: Should the spec go live all at once, or the bigger field first? → A: All at once, after the owner has decided on the fence and the
  mound.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The field fits the players (Priority: P1)

The bases, base paths, infield, foul lines, outfield and fence are drawn bigger, so the players look like people on a real ballpark's
field. The batter, the bat, the plate, the batter's boxes, the camera while batting, and the pitch stay as they are. The owner plays
today's field and at least two bigger ones, and picks the size. The aim is a real field's dimensions next to the players; a smaller
one is picked only if the full size looks or plays worse.

**Why this priority**: It is the point of the spec, and fielders cannot be placed or sized until it is settled.

**Independent Test**: Play a round on the picked field in both camera views. The bases and the fence look the right distance away for
the players, the pitch plays as it does today, and every hit lands where its distance says.

**Acceptance Scenarios**:

1. **Given** today's field and at least two bigger ones, **When** the owner plays each, **Then** they can pick one, today's included.
2. **Given** the picked field in the plate view, **When** the batter waits for a pitch, **Then** the batter, plate, boxes, pitcher, mound
   and strike zone are the same size and in the same place on the screen as in v0.7.0.
3. **Given** the same swings in the same round, **When** they are played in v0.7.0 and in this version, **Then** every pitch, hit,
   distance, result and score is the same.
4. **Given** a hit of any distance, **When** it lands, **Then** it lands at that distance on the bigger field: a home run clears the
   fence, and a ball in play stays inside it.
5. **Given** a foul ball or a ball down the line, **When** it lands, **Then** it is on the side of the foul line its result says.

---

### User Story 2 - A real fence, with hitting to match (Priority: P2, may be left out)

The fence takes a real one's shape: about 330 feet down the lines, 400 feet in center, and a smooth curve between. The hitting is scaled
with it, so a swing that is a home run today is about as likely to be one there. The owner plays it next to the field without it, and
decides whether to keep it. If not, the fence and the hitting stay as they are today, on the bigger field.

**Why this priority**: It completes the real dimensions the owner is after. It changes the hitting and the scores, so it stands apart from
the change of size, which changes neither.

**Independent Test**: Play rounds with quick swings, taps and good loads, with the real fence and without it. Home runs come about as often
in both, the ball flies believably, and the owner says which to keep.

**Acceptance Scenarios**:

1. **Given** the real fence, **When** the same swings are made as in v0.7.0, **Then** unloaded swings, taps and perfect loads each give
   about as many home runs as they do today.
2. **Given** the real fence, **When** a ball reaches it, **Then** it is a home run only if it clears the fence where it crosses it: a
   shorter hit down the line than to center.
3. **Given** the real fence, **When** the player loads, **Then** a perfect load still hits further than a tap, and a tap further than no
   load.
4. **Given** the real fence is kept, **When** a player opens the game with old best scores, **Then** Starter, Medium and Hard start new
   bests, and the old ones stay saved but are not shown.
5. **Given** the real fence is turned down, **When** the game is played, **Then** hits, distances and scores are exactly as in v0.7.0, and
   the best scores are kept and shown.

---

### User Story 3 - Hits still feel good on it (Priority: P3)

A hit has more ground to cover on a bigger field. It still jumps off the bat and glides, without looking like a pinball or floating.
The camera keeps up with it, and the ball and its landing mark can be seen all the way to the fence and past it.

**Why this priority**: A field that looks right but makes hits feel wrong would be a step back. It needs the field and the fence settled
first.

**Independent Test**: Hit grounders, line drives, fly balls and home runs with each Ball flight setting and in both views. Each can be
followed from the bat to where it stops, and the owner says it feels at least as good as v0.7.0.

**Acceptance Scenarios**:

1. **Given** the picked field, **When** a ball is hit with Ball flight on Natural, **Then** the owner finds it neither too fast nor
   floaty.
2. **Given** each Ball flight setting, **When** the same ball is hit, **Then** Natural, Quick and Turbo are still clearly different, in
   that order.
3. **Given** the plate view, **When** a ball is hit anywhere, **Then** the camera follows it smoothly and keeps it on the screen, and
   its landing mark can be seen.
4. **Given** the side view, **When** a pitch is thrown and a ball is hit, **Then** both can be followed at least as well as in v0.7.0.
5. **Given** reduced motion, **When** a ball is hit, **Then** the still view shows the whole hit, to where the ball lands.

---

### User Story 4 - The mound at its real distance, with new timing (Priority: P4, may be left out)

The mound and the pitcher move back to their true spot on the diamond, 60.5 feet from the plate by the field's scale. The windup, the
release and the
pitch's flight are timed again for it, on Starter, Medium and Hard. The owner plays it next to the version without it, and decides
whether to keep it. If not, the game keeps the earlier stories with today's pitch.

**Why this priority**: It changes the timing that every swing depends on, and that already feels good. It comes last so that trying it
risks nothing else.

**Independent Test**: Play a round on each difficulty with the mound moved and with it where it is today. The owner says which one to
keep.

**Acceptance Scenarios**:

1. **Given** the earlier stories are accepted, **When** this story is turned down, **Then** the game is exactly as they left it, with
   nothing of this story in it.
2. **Given** the mound moved back, **When** a pitch is thrown, **Then** the windup, the release and the ball are as easy to see as
   today, on a phone-sized screen too.
3. **Given** the mound moved back, **When** the owner plays each difficulty, **Then** Starter, Medium and Hard still feel like
   themselves, and a well timed swing is rewarded as it is today.
4. **Given** the mound moved back, **When** any pitch type is thrown to any spot, **Then** it crosses the plate at the spot it crosses
   today, and the bat meets it there.
5. **Given** the pitcher is left-handed, **When** they pitch, **Then** everything is mirrored as today.

---

### Edge Cases

- **Before User Story 4, the mound is close**: on a bigger infield, a mound left where it is stands nearer to home than to the middle
  of the diamond. The trial fields show it like this, so the owner judges it with that in view.
- **The longest hits**, far past the fence, stay on drawn ground, in view, and never reach the edge of the world.
- **The shortest hits**, which stop near the plate, still look right. A ball that rolls over the mound is drawn on it, not in it. One hit
  straight at the pitcher passes them as it does today, since nobody fields yet.
- **A ball at the fence**: one that just clears it and one that just does not are told apart by eye, and agree with the result.
- **The far field on a phone**: the bases, the foul lines and the fence are still seen, and flat lines do not flicker at a distance.
- **A small ball far away** is still seen against the grass, the fence and the sky, in every theme.
- **A bigger field in the side view** may not fit as it does today; the pitch comes first there, then the hit.
- **A round paused during a hit** and resumed shows the same hit, as today.
- **A ball near the foul pole's spot**, where the fence is nearest, and one to dead center, where it is furthest, are judged by the fence
  they meet, and drawn meeting it.
- **An older save** opens with every setting kept, and with its best scores kept or set aside as FR-009 says.
- **A player who goes back to an older version** of the game still finds their old best scores.

## Requirements *(mandatory)*

### Functional Requirements

**The field**

- **FR-001**: The bases, base paths, infield, foul lines, outfield, warning track and fence MUST share one scale, bigger than today's,
  unless the owner picks today's. It MUST be the only scale used for distances on the field, apart from the pitching distance and the
  mound (FR-005, FR-019).
- **FR-002**: The field MUST keep a real ballpark's shape: base paths of 90 feet, square to each other, all the same length, and a fence 8
  feet high, by the field's scale. The fence MUST stay 325 feet from home all the way round unless the real fence is kept (FR-010).
- **FR-003**: The owner MUST be able to play today's field and at least two bigger ones, one of them at the players' full scale, before
  the size is settled. The full scale MUST be the one picked unless the owner says another looks or plays better. The trial MUST NOT be
  part of the released game.
- **FR-004**: The bases MUST look the right size for the players.
- **FR-005**: The batter, the pitcher, the catcher, the bat, the plate, the batter's boxes and the plate view's camera while batting MUST
  NOT change size or place in User Stories 1 to 3, and neither MUST the mound.
- **FR-006**: The field's look MUST NOT change otherwise: the same colors, surfaces and lines, in every theme.

**What must not change**

- **FR-007**: The change of size and of the hits' pace (User Stories 1 and 3) MUST NOT change any pitch, swing, hit, distance, result or
  score. Without the real fence and the moved mound, all MUST be exactly as in v0.7.0 for the same inputs.
- **FR-008**: Every hit MUST be drawn at its true distance and direction by the field's scale, for its whole flight, bounces and roll.
  What is drawn MUST agree with the result: over the fence for a home run, inside it otherwise, and on the right side of the foul line.
- **FR-009**: Settings MUST be kept. Best scores MUST be kept too, unless the real fence is kept: then each difficulty MUST start a new
  best, and the old ones MUST stay saved, unchanged and not shown.

**The real fence and the hitting (User Story 2)**

- **FR-010**: The fence MUST be about 330 feet from home down both lines and 400 feet in center, in a smooth curve that is the same on both
  sides, and 8 feet high.
- **FR-011**: The hitting MUST be scaled to that fence from the first playable version. For the same swings, each kind of load MUST give
  about as many home runs as in v0.7.0 (SC-008), for both hands and on every difficulty.
- **FR-012**: The order of the loads, the reward for good timing, the mix of grounders, line drives, fly balls and pop-ups, and the share of
  fouls MUST stay as they are today. Hits MUST NOT fly further than the scaling needs.
- **FR-013**: A home run MUST be judged by the fence where the ball crosses it. Points stay 1 for each 4 feet, and 100 for a home run.
- **FR-014**: This story MUST be built so that it can be left out without changing any other, and MUST NOT be released unless the owner
  accepts it.

**Hits on the bigger field**

- **FR-015**: The pace at which hits are shown MAY be tuned again for the bigger field. A hit MUST keep its quick start and its glide,
  and Natural, Quick and Turbo MUST stay in that order.
- **FR-016**: The plate view's camera MUST keep the ball in view through every hit, with no jump or jerk greater than spec 005 allows.
- **FR-017**: The ball, its shadow and its landing mark MUST be drawn large enough to be seen at the furthest hit, on every screen size
  the game supports. They MUST NOT look bigger than today's near the plate.
- **FR-018**: The side view and the reduced-motion view MUST show the whole of every hit they show today. While waiting, the side view MUST
  show more of the field than today, so that the infield fits, with the batter in the same place on the screen.

**The mound and the timing (User Story 4)**

- **FR-019**: The mound, the rubber and the pitcher MUST move back together, so that the rubber is 60.5 feet from the plate by the field's
  scale, a little short of halfway to second base. The pitcher's size MUST NOT change.
- **FR-020**: The time from the release to the plate MUST be set again by playtest for each difficulty, starting from today's times. The
  timing meter, the load and the swing's timing MUST agree with it.
- **FR-021**: Each pitch MUST cross the plate where it does today. How far off the ideal moment a swing may be, and what it earns, MUST
  NOT change.
- **FR-022**: This story MUST be built so that leaving it out takes nothing away from the others, and MUST NOT be released unless the owner
  accepts it.
- **FR-023**: Keeping it MUST NOT by itself reset any best score.

**Release and smoothness**

- **FR-024**: The spec MUST be released all at once, after the owner has accepted User Stories 1 and 3 and decided on 2 and 4.
- **FR-025**: The game MUST run as smoothly as v0.7.0 in both views, and the first pitch and the first hit MUST NOT pause longer than
  later ones.

### Key Entities

- **Players' scale**: how big the players, the bat, the plate and the boxes are drawn. It does not change.
- **Field scale**: how big a foot of the field is drawn. Today 48% of the players' scale; the owner picked 100%, full size.
- **Fence shape**: how far the fence is from home in each direction: 325 feet everywhere today, 330 to 400 feet for the real one.
- **Best score**: one for each difficulty. It belongs to the fence it was set with.
- **Pitching distance**: from the rubber to the plate. Today's stays through User Stories 1 to 3; in User Story 4 it is 60.5 feet by the
  field's scale.
- **Pitch time**: how long each difficulty's pitches take from the release to the plate.
- **Hit pace**: how fast a hit is shown, by the Ball flight setting.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: After playing the trial fields, the owner picks one, and says that the players look like they belong on it.
- **SC-002**: Without the real fence and the moved mound, every recorded pitch, hit, flight and sample round of v0.7.0 is reproduced
  exactly.
- **SC-003**: Over hits across every distance, direction and height the game allows, all are drawn on the side of the fence and of the
  foul lines that their result says.
- **SC-004**: While the batter waits in the plate view, the batter, the pitcher, the plate and the strike zone are within 1 pixel of their
  place in v0.7.0 in a 1280x720 window.
- **SC-005**: Over the same hits, the ball stays on the screen in the plate view, as spec 005 asks, and it is never drawn smaller than in
  v0.7.0's furthest home run. *Changed by the owner on 2026-12-24*: the ball is smaller everywhere, by the size they picked (research R10).
- **SC-006**: The owner plays a round in each view and says that hits feel at least as good as in v0.7.0: not too fast, not floaty.
- **SC-007**: The owner plays a round on each difficulty with the mound moved, and says keep it or leave it out. If it is left out, the
  game's pitches match v0.7.0's exactly.
- **SC-008**: With the real fence, over the same 20,000 simulated swings for each load at typical timing, unloaded swings, taps and perfect
  loads each give within 1 home run per ten of v0.7.0's.
- **SC-009**: The owner plays the real fence and says keep it or leave it out. If it is left out, every hit and score matches v0.7.0's.
- **SC-010**: The whole download grows by no more than 1% over v0.7.0, opening the game on the owner's PC takes at most a quarter of a
  second longer, and play stays as smooth.

## Assumptions

- The field grows and the players do not shrink. Smaller players would change the batter accepted in spec 013, the strike zone on the
  screen, and the low, close camera the owner chose in spec 009.
- Full scale, a real field's dimensions, was picked by the owner on 2026-12-23, after playing it next to today's and a middle size.
- "Ball scale" means that the ball can be seen at the new distances. While batting, it was to stay about twice its real size,
  which was chosen so that pitches can be read. The owner then found it too big, and picked about 1.4 times (research R10).
- "Sync in the timing again" means the windup, the release, the pitch's flight and the swing are tuned to the new pitching distance. If
  the pitch takes as long as today, the ball crosses more ground in that time and looks faster; if it looks as fast as today, there is
  more time to swing. The playtest decides between them.
- Drawing the field bigger needs no change to the hitting: hits are worked out in feet, so a hit that clears a 325-foot fence today clears
  it at any drawn size. Only the real fence, which is further away, needs the hitting scaled.
- To reach a 400-foot fence as often, hits must fly further than today, the weaker swings most of all. The plan finds the smallest change
  that does it. Today's longest hits are about 500 feet.
- The distances the game shows and scores stay in real feet, so a 400 ft hit is still 400 ft.
- The speeds shown for pitches do not change.
- As before, the owner plays on the PC, and Claude checks phones and tablets by emulation.

## Out of Scope

- Fielders, an umpire and a crowd. Fielders are the next spec, and will use this field's scale.
- New parts of a ballpark: stands, dugouts, a scoreboard, foul poles, on-deck circles, other fields.
- A field size setting for players.
- New hitting, scoring or flight rules beyond the scaling in User Story 2, and the shelved real-physics trial.
- Any one real ballpark's fence, and walls of different heights.
- Moving the plate view's camera while batting, or a new camera view. The side view after a hit stays deferred from spec 010.
- The players' models, colors and motions, except the pitcher's timing in User Story 4.
