# Feature Specification: Clearer Pitches from the Plate View

**Feature Branch**: `009-plate-view-clarity`

**Created**: 2026-12-15

**Status**: Complete (2026-12-16; all tasks done, release gates pass (wasm +1,053 bytes, within budget), and the owner
played and accepted User Stories 1 to 3 and kept the camera at 17 feet, recorded in `tests/browser-smoke.md`. Exceptions
accepted by the owner: the frame rate was not measured on a real phone, only on an emulated one, and SC-008's count of 20
pitches on Hard was not done)

**Input**: User description: "The plate camera is a bit high; it is tough to decide if a knee-high fastball is low or
in the zone. Maybe height settings: the current view as the highest, then one a bit lower, then one lower than that,
with the middle height as the default. The hitter is also a bit too close to the plate: something on the inside corner
feels off the plate. Make the batter's boxes a bit bigger and stand the player further away, so inside pitches do not
feel crowded. I take a lot of the inside pitches because they are in on the hands, but they are right on the corner.
Camera distance comes last." (owner, 2026-12-15, condensed from several messages)

## Clarifications

### Session 2026-12-15

- Q: What order should the parts come in? → A: The batter's spot and the boxes first, the three camera heights second,
  and the closer camera last, with what the ball does after the plate.
- Q: Does moving the batter back mean closer to the camera? → A: No. The batter moves sideways, away from the plate: to
  the left on the screen, the same distance from the camera.
- Q: Which camera height is the default? → A: The middle one. Today's is the highest.
- Q: What look is the owner after? → A: Like the hitting view in MLB The Show: lower than ours, and fairly close to the
  batter. It is a reference for the feel, not something to copy exactly.
- Q: Should the camera move back to make inside pitches look less crowded? → A: No. That was an earlier suggestion, and
  it goes against the look the owner wants. If the distance changes at all, the camera moves closer.
- Q: What should an unhit pitch look like after it crosses the plate? → A: It stays solid until it reaches the catcher,
  then disappears, instead of flying on under the camera. No fade: late swings can still hit the ball there, so it has to
  stay visible.
- Q: Should a key change the camera height during play, or only Settings? → A: Add a key: H steps High, Middle, Low during
  play and saves the choice, as C does for the view. Settings has it too. (V was offered first, but it already turns reduced
  motion on and off, and keeps doing so.)
- Q: Should people who already have the game move to the Middle height when they update? → A: Yes. Their other settings are
  kept, and they can pick High to get the old camera back.
- Q: Should the closer-camera comparison always be done, or only if the owner still wants it after playing? → A: Play first,
  then decide. The owner plays with the batter's new spot, the heights and the ball ending at the catcher. If inside and low
  pitches look right, the closer camera is skipped.

## Background: the plate view today

Two kinds of strike look like balls from the plate view:

- **Inside strikes look in on the hands.** There is only about one ball's width between the edge of the strike zone and
  the waiting batter's front arm, and about 0.6 at the closest moment of the load. The batter's boxes are also small for
  the batter: about 2.6 by 4.2 feet at the batter's scale, where a real one is 4 by 6.
- **Low strikes look like they are in the dirt.** The camera looks down from about the batter's eye height, about 5.7
  feet at the batter's scale. A strike at the knees keeps dropping on the screen after it crosses.

Both look worse after the plate, because an unhit ball keeps flying toward the camera, and anything off center slides
outward as it nears. That part lasts about 0.10 to 0.13 seconds, after most swings are decided, so it changes where the
pitch seems to have ended up more than how it looks on the way in.

Spec 008's rules are right in both cases: the pitch is a strike. Only the picture misleads.

In this spec, **feet at the batter's scale** are measured against the batter, taken as 6 feet tall. The field is drawn at
about half that scale (see Assumptions).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Inside strikes look like strikes (Priority: P1)

A player faces a pitch on the inside corner. The batter now stands further from the plate, in a full-size batter's box,
so there is clear space between the strike zone and the batter's hands and knees. The pitch comes in over the edge of the
plate, next to the batter and not into them. The player can see it is a strike and swings.

**Why this priority**: The owner lets good pitches go because of this. Camera height does not help with it, and it is worth
releasing on its own.

**Independent Test**: In Medium, with today's camera, watch pitches on the inside corner. Each one passes with clear space
between the ball and the batter until it crosses the plate. Swing at pitches all over the zone: the bat still meets each
one, and hits go where they did before.

**Acceptance Scenarios**:

1. **Given** the plate view before a pitch, **When** the batter waits or loads, **Then** there is a clear gap on the screen
   between the strike zone's inside edge and the nearest part of the batter or the bat.
2. **Given** a strike on the inside edge of the zone, **When** it comes in, **Then** the ball does not touch or cover any
   part of the batter on the screen before it crosses the plate.
3. **Given** the batter's new spot, **When** the player hits a pitch anywhere in the strike zone, early, on time or late,
   **Then** the bat visibly meets the ball, with the batter's feet in the box on an on-time or early swing.
4. **Given** a Hard pitch outside the zone, away from the batter, **When** the player swings and makes contact, **Then** the
   bat still visibly reaches the ball.
5. **Given** the field, **When** it is seen in either view, **Then** both batter's boxes are the same full size, the same
   distance from the plate, and lie completely on the dirt around home.
6. **Given** the same round, difficulty and player actions, **When** it is played before and after this change, **Then** the
   pitches, timing, hits and scores are the same.

---

### User Story 2 - Pick how high the camera sits (Priority: P2)

A player opens Settings and picks a camera height: High, Middle or Low. High is the view the game has had until now.
Middle is the default: lower, so a pitch at the knees looks like it is at the knees. Low is level with the middle of the
strike zone. The H key steps through the same three during play. The choice applies at once and is remembered.

**Why this priority**: It is the owner's main request for low pitches. It comes second because inside pitches cost the
owner more strikes.

**Independent Test**: Start the game with no saved settings: the camera sits at the Middle height. Press H during a round to
step through the three heights, then do the same from Settings: each shows at once. In Medium, watch low strikes at each
height: the lower the camera, the less they seem to dive after the plate.

**Acceptance Scenarios**:

1. **Given** a new player, or settings saved before this feature, **When** the game starts, **Then** the plate view uses the
   Middle height, and every other saved setting is kept.
2. **Given** Settings is open from the title or from pause, **When** the player changes the camera height by keyboard, mouse
   or touch, **Then** the view changes at once and the row names the height in words.
3. **Given** a height was picked, **When** the game is closed and opened again, **Then** the same height is used.
4. **Given** any of the three heights, **When** a pitch of any type comes in, **Then** the ball, the plate, both boxes, the
   batter and the pitcher are in view and clear of the interface, as they are today.
5. **Given** a strike at the bottom of the zone, **When** it is let go, **Then** it drops less far below the zone on the
   screen at Middle than at High, and less again at Low.
6. **Given** a pitch that was missed or let go, **When** its review shows, **Then** the zone's box, the ball's outline and the
   path line match what the player saw, at every height.
7. **Given** the High height, and no closer camera picked in story 3, **When** a round is played, **Then** the camera is exactly
   today's.
8. **Given** a hit at any height, **When** the camera follows it, **Then** it rises smoothly from the chosen height, keeps the
   ball in view, and is back before the next windup.
9. **Given** a round in the plate view, **When** the player presses H, **Then** the height steps from High to Middle to Low and
   back to High, the Settings row matches, and the pitch, the load and any swing carry on unaffected.

---

### User Story 3 - End the pitch at the catcher, then try a closer camera if it is still wanted (Priority: P3)

An unhit ball disappears when it reaches the catcher, where today it flies on under the camera and out of the bottom of the
screen.

Then the owner plays with that, the batter's new spot and the new heights, and decides whether a closer camera is still
wanted. If it is, the owner compares screenshots of today's distance, about 17 feet behind the plate at the batter's scale,
with closer ones, and either picks one or keeps today's. A closer camera has a wider view, so the batter stays the same size
and the pitcher looks further away, closer to the owner's reference. If it is not wanted, the comparison is skipped.

**Why this priority**: The owner asked for it last. The first two stories fix most of the problem, and this one may turn out
not to be needed.

**Independent Test**: Play a round and let pitches go: each ball stays solid past the plate, disappears at the catcher, and
never flies on toward the camera. Swing late: the ball is there for the bat to meet. If the closer camera is wanted, look at
the same moments at each distance side by side.

**Acceptance Scenarios**:

1. **Given** an unhit pitch, **When** it crosses the plate, **Then** it stays fully visible until it reaches the catcher, then
   disappears at once and does not show again until the next pitch.
2. **Given** a late swing that hits the ball after it has crossed, **When** the bat meets it, **Then** the ball was in view the
   whole way to the bat.
3. **Given** a swing and a miss, **When** the ball passes the bat, **Then** it ends at the catcher like a pitch let go.
4. **Given** stories 1 and 2 and the ball's new ending are done, **When** the owner has played with them, **Then** the owner
   decides whether the closer camera is still wanted, and the decision is recorded.
5. **Given** it is wanted, **When** the comparison is ready, **Then** the owner sees the same set of moments at each distance:
   before the pitch, the release, an inside strike, a low strike, and early, on-time and late contact.
6. **Given** the owner picks a closer distance, **When** any of the three heights is used, **Then** that distance applies to
   all of them, and everything required of story 2's views still holds.
7. **Given** the owner skips the comparison or keeps today's distance, **When** the feature is finished, **Then** no closer
   camera is added.

---

### Edge Cases

- **Late contact**: a late swing can hit the ball until just before it reaches the catcher. A closer camera must still show
  the bat meeting the ball there, which may rule out the closest distances.
- **An unhit ball that reaches the catcher near the edge of the screen** still disappears at the catcher and not before, even
  if it is partly out of view by then.
- **Inside pitches off the plate in Hard** are meant to crowd the batter. They still look closer to the batter than any
  strike, and no pitch hits the batter.
- **High curveballs at the Low height**: the lower the camera, the higher the zone sits on the screen, so the ball must stay
  clear of the swing callouts above it.
- **The pitcher behind the zone**: from a low camera the pitcher stands behind the strike zone on the screen. The ball must
  still stand out against the pitcher from the release on.
- **The side view** has one height. Settings offers the heights only as plate view choices, so picking one also picks the plate
  view. The height is kept while the side view is on, and C goes back to it. H does nothing in the side view.
- **Changing the height or the view during a hit** (by key or from pause): the round carries on, and the camera does not end up
  somewhere that loses the ball.
- **A saved height the game does not recognize** falls back to Middle and leaves the other settings alone.
- **If the device cannot save**, the height still works for the session.
- **Narrow windows and phones held sideways**: with the batter further left, the batter and both boxes stay in view and
  clear of the scoreboard and the touch buttons.
- **Reduced motion**: the still view of a hit stays as it is today at every height.

## Requirements *(mandatory)*

### Functional Requirements

**The batter and the boxes**

- **FR-001**: The batter MUST stand further from the plate than today, sideways only, at the same depth along the pitch's
  path. Moving the batter MUST leave the clear gap set by SC-001.
- **FR-002**: Both batter's boxes MUST be real size for the batter: about 4 feet wide and 6 feet long at the batter's scale.
  Their inside lines MUST stay about where they are, since that gap to the plate is already right, so the boxes grow
  outward and lengthwise.
- **FR-003**: The dirt around home MUST hold both boxes completely. No chalk may lie on the grass.
- **FR-004**: The batter's feet MUST be inside the box in the stance, during the load, and on swings that are on time or early.
- **FR-005**: The bat MUST visibly meet the ball on every hit, for every pitch type, location and timing the game allows, as
  closely as it does today. The batter's arms, legs and feet MUST keep looking natural while reaching.
- **FR-006**: Nothing about the batter MUST show where a pitch is going before the bat meets the ball, as in spec 008.

**Camera height**

- **FR-007**: The plate view MUST have three heights. High MUST be exactly today's view, unless the owner picks a closer camera
  (FR-017), which then applies to all three. Middle MUST be clearly lower,
  starting from about 4.6 feet at the batter's scale. Low MUST be lower again, about level with the middle of the strike
  zone (about 3.5 feet). The owner tunes Middle and Low in the browser check.
- **FR-008**: Settings MUST offer the height, changeable by keyboard, mouse and touch like the other rows, named in words, in
  every theme and interface size and on a phone held sideways. It shares the Camera row: Plate, high; Plate, middle; Plate,
  low; Side view. (Set in planning: one more row does not fit on a phone.)
- **FR-009**: A change of height MUST apply at once, including from pause, and MUST NOT change the round's state, swing
  count, score or clock.
- **FR-010**: The game MUST remember the height on the device. New players, and players whose settings are from before this
  feature, MUST start at Middle with their other settings kept.
- **FR-011**: At every height, the camera MUST be aimed so that the plate stays centered left to right, and the plate, both
  boxes, the batter, the pitcher and the whole path of every pitch to the deepest contact point stay in view and clear of
  the interface.
- **FR-012**: At every height, the ball MUST NOT be hidden by the batter, the bat or the pitcher on its way to the
  plate, once it has left the pitcher's hand.
- **FR-013**: The strike zone's box, the ball's outline and the path line from spec 008 MUST look right from every height.
- **FR-014**: After a hit, the camera MUST rise smoothly from the chosen height and return to it, within the limits on camera
  motion from spec 005.
- **FR-015**: The C key MUST keep switching between the plate view and the side view, and MUST NOT change the height.
- **FR-015a**: Pressing H in the plate view, on every screen where C works, MUST step the height from High to Middle to Low and back to High, and
  save it as the setting. It MUST NOT count as a swing or a load, MUST do nothing in the side view, and MUST be listed with the
  other keys in the controls help. Every key the game uses today MUST keep doing what it does.

**The end of the pitch, and camera distance (only if wanted)**

- **FR-016**: The owner MUST play with everything else in this feature before the closer camera is worked on, and decide
  whether it is still wanted. If it is, the owner MUST be shown today's distance and at least two closer ones from the same
  moments of play. A closer distance MUST meet FR-011 to FR-014 before it is kept. The screenshots may come before that work, and
  MUST say what is still to be fixed.
- **FR-017**: A closer camera MUST use a wider view, so that the strike zone and the batter stay about the same size on the
  screen as today.
- **FR-018**: In the plate view, an unhit pitch, missed or let go, MUST stay fully visible until it reaches the catcher, then
  disappear at once, with no fade, and MUST NOT show again until the next pitch. It MUST NOT fly on toward the camera.
- **FR-019**: How an unhit pitch ends MUST be the same for every pitch type and location, and with reduced motion, and MUST NOT
  change how long a swing can still make contact.
- **FR-020**: If the owner does not want a closer camera, or keeps today's distance, none may be added. The decision MUST be
  recorded either way.

**What stays the same**

- **FR-021**: Pitches, the strike zone, swing timing, the load, hit results, the ball's flight and scoring MUST NOT change.
- **FR-022**: The side view's camera MUST NOT change. The batter's new spot, the bigger boxes and the dirt show in it too.

### Key Entities

- **Camera height**: High, Middle or Low. Sets where the plate view watches a pitch from. Picked in Settings or
  with the H key, Middle by default, remembered on the device.
- **Batter's spot**: how far from the plate the batter stands. The same for every pitch and mode; not a setting.
- **Batter's box**: the chalk outline on each side of the plate, real size for the batter.
- **Camera distance**: how far behind the plate the plate view sits. One value for all heights, today's unless the owner
  picks a closer one; not a setting.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In the plate view, through the stance and the whole load, the gap on the screen between the strike zone's inside
  edge and the nearest part of the batter or the bat is at least two ball widths. Today it is about 0.6 at its smallest.
- **SC-002**: Over every pitch type and the whole strike zone, no strike touches any part of the waiting or loading batter on
  the screen before it crosses the plate, at any height.
- **SC-003**: Over every pitch type, every location a swing can hit and every moment in the swing window, the bat is as close
  to the ball at contact as the limits set in spec 008 allow.
- **SC-004**: A strike at the bottom edge of the zone that is let go ends up, as it reaches the catcher's depth, at least 10%
  less far below the zone on the screen at Middle than at High, and at least 20% less at Low. Over all such strikes the average
  is at least 14% at Middle and 30% at Low. (Revised in planning from 15% and 40%, which were hand estimates.)
- **SC-005**: At 960x540, 1280x720, 1920x1080, 2560x1440 and the phone sizes spec 008 checks, at every height and interface
  size, the plate, both boxes, the batter, the pitcher and every pitch's path to the deepest contact point are in view and
  clear of the interface.
- **SC-006**: The fixed sample rounds from specs 003 and 007 give the same result as today for every swing, and every other
  recorded pitch, hit and flight is unchanged.
- **SC-007**: A change of height, from Settings or with H, shows within 100 milliseconds and is kept after a reload. Settings
  saved by the v0.2.0 release load with every choice kept and the height at Middle.
- **SC-008**: In a playtest at Middle, of 20 pitches the owner lets go in Hard that cross near the inside or bottom edge, the
  owner calls at least 16 right as strike or ball before the game says.
- **SC-009**: In a playtest, the owner no longer feels that inside strikes are in on the hands, and finds Middle the right
  default.
- **SC-010**: After playing with the rest of the feature, the owner has decided whether a closer camera is wanted and, if so,
  which distance. The decision is recorded.
- **SC-010a**: Over every pitch type and location, an unhit ball is drawn at full strength until it reaches the catcher and
  not at all after that, until the next pitch.
- **SC-011**: The game keeps the frame rate and download budget its plan sets, on a computer and a phone.

## Assumptions

- **The batter moves about 9 inches at the batter's scale.** Planning measured this as the least that gives SC-001's gap, with
  the bat still reaching every pitch. The owner can adjust it after playing; if a change would cost the reach, the reach wins.
- **The batter's spot is not a setting.** One good spot is simpler than a choice.
- **Sizes in feet are approximate.** They come from the drawn size of the batter. The gaps and drops were measured in planning
  (research R1 and R5).
- **SC-001, SC-004 and SC-008 are starting targets for tuning**, not owner decisions. If the owner settles on a spot or a height
  that misses SC-001 or SC-004, the owner's choice wins: the target is changed to match, with the reason. SC-002, SC-003 and
  SC-005 still have to hold.
- **The batter's swing will look slightly different**, since the bat meets the ball from further away. It should put contact
  nearer the barrel. Recorded checks on the batter's poses may be updated for this; recorded checks on pitches, hits and
  flights may not.
- **This changes two things on purpose.** An unhit ball disappears at the catcher instead of carrying on out of the bottom of
  the screen, as spec 005 asked (its FR-002a). The batter's new spot and the boxes show in the side view, which spec
  005 kept as it was (its FR-011).
- **The players are drawn about twice as big as the field.** Against the batter, the pitcher looks about 36 feet away, not 60.
  The pitch's time to the plate is close to real, so this shows only in how near the pitcher looks. A closer camera hides some
  of it. Fixing it would mean redrawing the field or the players to another scale and retuning the approved hitting.
- **The batter stays right-handed.** The left-hand box grows too, ready for a left-handed batter later.

## Out of Scope

- Changing the pitching distance, the scale of the field or the size of the players.
- Keeping the strike zone's box on screen during the pitch. The owner chose in spec 008 to have it fade; this would be a new
  owner decision.
- Hints of any kind before the swing (dropped by the owner).
- Moving the batter in the box during play, or left-handed batters.
- Heights for the side view, removing the side view, or free camera control.
- The phone interface that is too big and crowded, which needs its own spec.
- The "pinball" feel of hit balls, the one-time stall after a page load, and a count with strikeouts for Hard.
