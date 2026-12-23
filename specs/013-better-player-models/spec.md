# Feature Specification: Better Player Models

**Feature Branch**: `013-better-player-models`

**Created**: 2026-12-22

**Status**: Complete (2026-12-22; all tasks done, release gates pass (`.wasm` and sounds +19,610 bytes, within budget; opening time and
smoothness within the limits against v0.6.0), and the owner played and accepted User Stories 1 to 3 on the PC, recorded in
`tests/browser-smoke.md`. Chrome, Edge and Firefox were checked by a script and Safari by Claude on an emulated iPhone, as for spec
012. Exception, as for specs 011 and 012: the frame rate was not measured on a real phone, only in headless Chrome on the PC.)

**Input**: User description: "Start spec 013" (owner, 2026-12-22), for the better batter and pitcher models on the owner's wishlist:
"Better looking bat ("kind of bad"), batter and pitcher models ("ok")", with the question whether that is Blender work.

## Background: blocky players today

- **The look**: the pitcher, the batter and the catcher are built from square blocks: a cube head with no neck, a box body, box arms
  and legs, cube hands. The owner chose blocky figures in spec 004, to match the low-detail field. Since v0.6.0 the batter holds a
  round, shiny bat, and the square hands and arms next to it stand out.
- **The gear**: the batter wears the same flat cap as the pitcher, not a helmet. The catcher has a mitt but no mask, chest protector
  or shin guards. No one has a belt, socks or sleeves that look like cloth.
- **The motion**: the stance, load, swing, windup, throw, crouch and catch are good and stay. Only what is drawn over them changes.
- **Choosing**: the batter is always blue, the pitcher and the catcher always red, and all three have the same skin.

## Clarifications

### Session 2026-12-22

- Q: How should the new batter, pitcher and catcher look? → A: Smooth and simple: rounded arms, legs, body and head with real
  proportions and baseball gear, in plain colors. Made for the project the way the bat was, so no Blender. Not toy figures, and not
  realistic people. (This replaces spec 004's answer, "blocky figures".)
- Q: Should the player get to choose anything about the players in Settings → Customization? → A: Yes, a short list of uniform
  colors for the batter and a few skin tones. The better models come first; the choices are the last part of the spec.
- Q: How much of a face should the players have? → A: No face: a smooth head with a nose or jaw shape, ears, and a helmet or cap.
- Q: Should red be one of the batter's team colors, when the pitcher and the catcher already wear red? → A: Yes. When the batter
  wears red, the pitcher and the catcher wear blue instead.
- Q: Whose skin tone should the setting change: only the batter's, or all three players'? → A: Only the batter's. The pitcher and
  the catcher keep today's.
- Q: What should the Customization tab's picture show once the team color and the skin tone can be picked too? → A: The bat's
  picture stays, and a small picture of the batter's helmet, head and shoulders goes next to it.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The batter looks like a ballplayer (Priority: P1)

The batter is a smooth, rounded person with real proportions. They wear a batting helmet with an ear flap, a jersey with short
sleeves, a belt, baseball pants, socks and cleats, and batting gloves on the hands that hold the bat. The stance, load, swing and
follow-through move exactly as they do today, and the arms and legs bend without gaps or sharp corners.

**Why this priority**: The batter is the biggest thing on the screen before every pitch, and the one the round bat is next to.

**Independent Test**: Play a round and look at the batter waiting, loading, swinging early, on time and late, missing, and watching
a hit, in both camera views and with each hand. They look like a ballplayer each time, and the game plays as before.

**Acceptance Scenarios**:

1. **Given** a round, **When** the batter waits for the pitch, **Then** the player sees a rounded figure with a head, neck, body,
   arms, hands, legs and feet, and no block edges.
2. **Given** a batter of either hand, **When** they wear the helmet, **Then** its ear flap covers the ear that faces the pitcher.
3. **Given** the batter, **When** they load, swing and follow through on any swing the game allows, **Then** no gap opens at a
   joint, no part of the body pokes out through the clothes, and both hands stay closed around the bat's handle.
4. **Given** any camera height, **When** a strike comes in, **Then** the waiting or loading batter hides no more of the zone and the
   pitch than today's does.
5. **Given** the same swings in the same round, **When** they are played in v0.6.0 and in this version, **Then** every hit, distance
   and score is the same.

---

### User Story 2 - The pitcher and the catcher match (Priority: P2)

The pitcher and the catcher get the same rounded look. The pitcher wears a cap with a brim, the fielding team's jersey, and a glove
shaped like a baseball glove. The catcher wears a mask, a chest protector, shin guards and a round mitt. The windup, the release and
the catch keep their timing and their place.

**Why this priority**: Next to a rounded batter, blocky ones would look unfinished. They are further away or seen less, so they come
second.

**Independent Test**: Watch ten pitches in the plate view and in the side view, letting some go. The pitcher's windup reads as
clearly as today's, the ball leaves the hand at the release, and the catcher catches it in the mitt.

**Acceptance Scenarios**:

1. **Given** a pitch is coming, **When** the pitcher winds up, **Then** the leg lift, the hands breaking and the release are as easy
   to see as today, and the ball is in the hand until it is let go.
2. **Given** a pitch the batter lets go or misses, **When** it reaches the catcher, **Then** the ball ends in the pocket of the
   mitt.
3. **Given** the side view, **When** all three players are on the screen, **Then** each is told apart at a glance by gear and color.
4. **Given** a left-handed pitcher, **When** they pitch, **Then** the glove, the arm and the windup are mirrored as today.

---

### User Story 3 - Pick the batter's team color and skin (Priority: P3)

In Settings, on the Customization tab, the player picks the batter's team color and skin tone from short lists. The team color is on
the helmet, jersey and socks. The change is seen at once in a small picture of the batter, next to the bat's, and on the batter as
soon as play resumes.

**Why this priority**: It lets players make the batter their own, but the game is complete with one good looking batter.

**Independent Test**: Go through every team color and skin tone in Settings, then look at the batter in a round. Each looks as its
name says, and the pick is kept after a reload.

**Acceptance Scenarios**:

1. **Given** the Customization tab, **When** the player changes the team color, **Then** the helmet, jersey and socks take that
   color, and the pants, belt and cleats do not change.
2. **Given** the Customization tab, **When** the player changes the skin tone, **Then** the batter's face, ears, neck and arms all
   take it.
3. **Given** any team color but red, **When** a round is played, **Then** the pitcher and the catcher wear red; **Given** red,
   **Then** they wear blue, so the two teams are always clearly different.
4. **Given** the player's picks, **When** they reload, update the game or play offline, **Then** the same picks are used.
5. **Given** a round that is paused, **When** the player changes a pick and resumes, **Then** the batter shows it and the score goes
   on.

---

### Edge Cases

- **The furthest poses**: the earliest and the latest swing, the deepest load, the pitcher's highest leg lift, and the catcher
  reaching for the lowest and widest pitch, all without gaps, twisted limbs or a part showing through another.
- **Turning to watch a hit**: the helmet, the ear flap and the head turn together, and the neck does not split.
- **The bat close to the helmet** in the stance and the load: with any bat, the two do not pass through each other.
- **Dark on dark**: a black team color or a dark skin tone still stands out from the field, the sky and a black bat, in every theme.
- **The pitcher from the plate** is small on a phone: the windup must be read from the arms and legs, not from small details.
- **The first pitch, the first swing and the first change of a pick** show no pause.
- **A save that names a color or a skin tone the game does not know** opens with that one at its default and the rest kept.
- **Restore defaults** brings back the blue team color and today's skin tone, with the bat's defaults.
- **Reduced motion** changes nothing about how the players look.

## Requirements *(mandatory)*

### Functional Requirements

**The players' look**

- **FR-001**: The batter, the pitcher and the catcher MUST each be drawn as a smooth, rounded human figure with a head, neck, body,
  upper and lower arms, hands, upper and lower legs, and feet, with no block edges to be seen in either camera view.
- **FR-002**: The figures MUST have an adult's proportions and MUST keep today's height and joint positions, so that every pose puts
  the hands, feet, bat, glove and mitt where they are today.
- **FR-003**: No gap MUST open at any joint, and no part of the body MUST show through the clothes or gear, in any pose the game can
  reach.
- **FR-004**: The heads MUST have ears and a nose or jaw shape that shows which way the player faces, and no eyes, mouth or other
  face details.
- **FR-005**: The batter MUST wear a batting helmet with a brim and an ear flap on the side that faces the pitcher, a short-sleeved
  jersey, a belt, baseball pants, socks, cleats and batting gloves. The gloves MUST stand out from the bat's grip, and the hands
  MUST close around the handle.
- **FR-006**: The pitcher MUST wear a cap with a brim, the fielding team's short-sleeved jersey, a belt, pants, socks and cleats,
  and a baseball glove on the glove hand.
- **FR-007**: The catcher MUST wear the fielding team's jersey and pants, a mask over a helmet, a chest protector, shin guards and a
  round catcher's mitt with a pocket.
- **FR-008**: The figures, their clothes and their gear MUST be made for this project, with no real team's, player's or maker's
  name, logo, number or uniform copied, and their source recorded with the other assets.

**What must not change**

- **FR-009**: Every pitch, swing, hit, flight, result and score MUST be exactly as in v0.6.0 for the same inputs.
- **FR-010**: Every motion MUST keep its timing and its key poses: the windup and release, the load's stages, the snap to contact,
  the follow-through, the catch, and the turns to watch a hit.
- **FR-011**: The bat MUST meet the ball, the ball MUST leave the pitcher's hand, and a pitch let go MUST end in the mitt's pocket,
  each at the same place and moment as in v0.6.0.
- **FR-012**: At every camera height and for either hand, the waiting or loading batter MUST NOT hide more of the strike zone or of
  any pitch's path to the plate than v0.6.0's batter does. The feet MUST stay in the batter's box wherever they do today.
- **FR-013**: Nothing about the batter MUST show where a pitch is going before the bat meets the ball.
- **FR-014**: Every bat of spec 012 MUST look right in the new batter's hands, and MUST NOT pass through the helmet or the body in
  the stance or the load.
- **FR-015**: Left- and right-handed batters and pitchers MUST be exact mirror images of each other, gear included.
- **FR-016**: The figures MUST work in both camera views, in every theme, and with reduced motion on.

**Choosing the team color and skin**

- **FR-017**: The player MUST be able to pick the batter's team color in Settings, on the Customization tab, by keyboard, mouse and
  touch, from Blue, Red, Green, Purple, Orange and Black. The default is Blue, today's.
- **FR-018**: The player MUST be able to pick the batter's skin tone there too, from five tones from light to dark. The default is
  today's.
- **FR-019**: The team color MUST be on the helmet, the jersey and the socks. The skin tone MUST be on all the batter's skin that
  shows, and MUST NOT change the pitcher or the catcher.
- **FR-020**: The fielding team MUST wear red, or blue while the batter's team color is Red, on the pitcher's cap, the catcher's
  helmet, and both jerseys and socks, changing at the same moment as the batter. The rest of the catcher's gear stays dark. The two
  teams' colors MUST always be clearly different.
- **FR-021**: The Customization tab MUST show a small picture of the batter's helmet, head and shoulders next to the bat's picture,
  for the picked hand, team color and skin tone. A change MUST show there at once, and on the players as soon as play resumes, in
  the middle of a round too.
- **FR-022**: The picks MUST be saved with the other settings and kept after a reload, an update and offline play. A save from
  v0.6.0 or earlier MUST open with the defaults and everything else kept, and an unknown value MUST open at its default without
  losing the rest.
- **FR-023**: Settings MUST still fit, in every tab, on every screen size of spec 011's fit list, in every theme and interface size,
  with touch buttons at least 44 pixels. The bat's rows and picture MUST stay, and the two-piece lip MUST still show in it.

**Smoothness**

- **FR-024**: Whatever the players on the field need, for any pick, MUST be made ready behind the loading screen, and so MUST the
  first picture in Settings. That picture MAY be drawn again when a pick changes. The first pitch, the first swing and the first
  change of a pick MUST NOT pause longer than later ones.

### Key Entities

- **Figure**: one of the three players: the batter, the pitcher or the catcher. A body and its gear, posed by the game as today.
- **Gear**: what a figure wears or holds: helmet, cap, mask, gloves, mitt, chest protector, shin guards, clothes.
- **Team color**: the batter's helmet, jersey and sock color, one of six. The fielding team's follows from it: red, or blue against
  red. Saved; Blue by default.
- **Skin tone**: the batter's skin, one of five. Saved; today's by default.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Every recorded pitch, hit, flight and sample round of v0.6.0 is reproduced exactly: no recorded value changes.
- **SC-002**: In a check of every pose of the windup, the load, the catch, and swings across the whole range the game allows, for
  both hands, no joint shows a gap.
- **SC-003**: Over every pitch type, the whole strike zone and every camera height, the waiting and loading batter covers no more of
  the zone than v0.6.0's, for either hand.
- **SC-004**: The bat, the ball at the release and the caught ball are each within 1 centimeter, at the players' scale, of where
  they are in v0.6.0.
- **SC-005**: Before the pitcher and the catcher are built, the owner is shown the new batter next to today's and says it is better.
- **SC-006**: The owner plays a round in each camera view and says that all three players look better than v0.6.0's, and that the
  release is as easy to time.
- **SC-007**: Shown each team color and skin tone on the batter in a round, the owner can tell it from the others in its list.
- **SC-008**: Starting from the title screen, a player changes the team color and the skin tone in under 20 seconds, by keyboard, by
  mouse and by touch.
- **SC-009**: The whole download grows by no more than 2% over v0.6.0, opening the game on the owner's PC takes at most a quarter of
  a second longer, and play stays as smooth as in v0.6.0.
- **SC-010**: The longest pause at the first pitch, the first swing, the first change of a pick, and the first pitch and swing after
  that change, is no more than 50 milliseconds longer than at the second, in the browser the tests use.
- **SC-011**: Settings fits, in every tab, on every screen size of the fit list, in every theme and interface size (all combinations
  pass).

## Assumptions

- "Better models" covers all three players on the field today. The wishlist names the batter and the pitcher; the catcher is
  included so that no blocky player is left.
- The picks are for the batter, who is the player's own figure. The pitcher and the catcher keep today's skin, and change color only
  when the batter wears red.
- The motion was accepted in specs 004 and 009, so this spec does not redo any of it. Small changes to how a hand or a foot is
  turned are allowed where the rounded shape needs them.
- The colors are plain, as the owner chose: no cloth folds, pinstripes, letters or numbers.
- The colors are the same in every theme, like the bat and the field.
- The two more rows and the second picture fit every screen of the fit list, measured in the plan's trial (research R6).
- As before, the owner plays on the PC, and Claude checks phones and tablets by emulation.

## Out of Scope

- Realistic people, faces, expressions, hair styles and body types.
- Names, numbers, logos, pinstripes and real teams' uniforms.
- Choosing the pitcher's or the catcher's look, glove colors, or separate colors for the helmet, pants or cleats.
- New motions: practice swings, bat flips, celebrations, running the bases.
- Fielders, an umpire and a crowd, though fielders can reuse these figures later.
- Changing the size of the players, the field or the distances.
- The side view after a hit (deferred from spec 010) and vibration.
