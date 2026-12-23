# Feature Specification: Player Models and Animation

**Feature Branch**: `004-player-models`

**Created**: 2026-12-13

**Status**: Complete (2026-12-12; all tasks done, release gates pass, and the owner's browser checks,
frame-rate run, and playtest are recorded in `tests/browser-smoke.md`)

**Input**: User description: "Player models with arms, throwing and hitting animations (proposed as
004 in spec 003, ahead of the catcher-view camera in 005). The pitcher needs a visible windup so the
batter can tell when the pitch is about to be released and time the load against it (raised after
spec 003's load gauge). Show the bat meeting the ball on screen. Order chosen by the owner: player
models and animation first, then the camera."

## Context

Today the pitcher and the batter are plain colored blocks. The pitch appears with no warning after a
short pause, so the timed load from spec 003 has nothing to time against except the gauge. The batter
block turns and steps a little when the player swings, and the ball leaves from the plate with no bat
in sight.

This feature gives the pitcher and the batter human figures with arms and legs, a pitcher windup with
a clear release, a batter stance, load, and swing with a visible bat, and the bat meeting the ball on
screen. The rules from spec 003 do not change: the same swing at the same moment with the same round
seed gives the same result as before. Everything here is what the player sees.

Spec 005 (catcher-view camera with a transition on contact) builds on these figures and is out of
scope here.

## Clarifications

### Session 2026-12-13

- Q: What look should the figures have? → A: Blocky figures built from simple shapes (a head, a body,
  arms, and legs from basic solids), matching the low-detail field.
- Q: Does the windup take the same time every pitch, or vary? → A: The same every pitch: a fixed,
  learnable rhythm. Variety waits for pitch variety, a later feature.
- Q: Which figures besides the pitcher and the batter? → A: A catcher. Unhit pitches end in the
  catcher's glove. No umpire.
- Q: Where should an early or late hit be shown, given today's hit always starts from the plate while
  the pitch may be up to about 15 feet (scene scale) in front of or behind it? → A: Where the ball actually is: the
  bat meets the pitch out in front for early swings and deep for late ones, and the hit leaves from
  there. Distance and scoring do not change.
- Q: How should the swing reach the ball, given contact is decided at the instant of the press? → A:
  It snaps: on the press the bat reaches the ball on that same frame, with a short motion streak
  showing its path, then a full follow-through plays.
- Q: Should the load pose show the load's stage, or one coiled pose? → A: It follows the stage: the
  batter coils deeper while the load builds, holds a tight coil at full, and sags as it goes stale,
  matching the gauge.
- Q: (Raised during planning.) Arms, bat, and a normal stride reach only about the ideal band; how is
  contact further out shown? → A: The batter lunges forward for early contact or leans back for late
  contact, as far as needed, so the bat still meets the ball with no jump. Exaggerated, arcade style.
- Q: (Owner playtest, 2026-12-12, revising the answer above for early contact.) The forward lunge
  reads wrong; how should very early contact look? → A: The batter stays in the batter's box. The
  bat gets out front at its full reach and the ball comes on along its pitch to meet it there, as an
  early swing does in real life (at most 8 rule steps, about 67 ms, at the window's start). Late
  contact keeps the lean back.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Time the Load off the Pitcher's Windup (Priority: P1)

Before every pitch the pitcher goes through a windup and releases the ball from the hand at a clear
moment. The player learns the rhythm and starts the load as the pitcher lets go, so the load is full
when the ball reaches the plate.

**Why this priority**: It fixes the gap the owner found in spec 003: the load cannot be timed without
a cue. It is also the most visible change, and the pitch release is where every play starts.

**Independent Test**: Play a round watching only the pitcher. The windup is easy to follow, the ball
appears in the pitcher's hand and leaves it at the release, and starting the load at the release then
swinging at the ideal moment gives a full load.

**Acceptance Scenarios**:

1. **Given** a pitch is coming, **When** the pause before the pitch begins, **Then** the pitcher goes
   through a windup that ends in a throwing motion, and the ball first appears in flight at the
   pitcher's hand at the release.
2. **Given** the player starts the load at the release and swings at the ideal moment, **When** the
   swing resolves, **Then** the load is full.
3. **Given** the player starts the load early in the windup, well before the release, **When** they
   swing at the ideal moment, **Then** the load has gone stale, as the gauge shows.
4. **Given** several pitches in a round, **When** the player watches each windup, **Then**
   every windup takes the same time and the release comes at the same point in it.
5. **Given** the game is paused during the windup, **When** play resumes, **Then** the windup carries
   on from where it stopped and the release comes at the same point in the windup.

---

### User Story 2 - See the Batter Load, Swing, and Hit (Priority: P1)

The batter stands in the box holding a bat. Holding the load control makes the batter coil into a
load; pressing swing makes the batter swing. On contact the bat is at the ball as it leaves, so the
player sees the hit happen. On a miss the bat visibly misses.

**Why this priority**: The swing is the player's one action. Seeing the bat meet the ball is what
makes a hit feel earned, and the load pose gives the load a body to go with the gauge.

**Independent Test**: Play a round with early, ideal, late, and missed swings, loaded and unloaded.
The batter loads while the control is held, swings on every press, the bat is at the ball on every
hit, and a miss passes clearly in front of or behind the ball.

**Acceptance Scenarios**:

1. **Given** the batter is waiting, **When** no control is held, **Then** the batter stands in a
   batting stance with the bat up, ready.
2. **Given** a pitch is coming or in flight, **When** the player holds the load control, **Then** the
   batter coils deeper as the load builds, holds a tight coil while it is full, and sags as it goes
   stale, in step with the gauge; letting go returns the batter to the stance.
3. **Given** a pitch is in flight, **When** the player presses swing, **Then** the bat snaps to the
   ball's position on the next frame drawn, with a motion streak, loaded or not, and the batter follows
   through.
4. **Given** a swing makes contact, **When** the ball leaves on its flight, **Then** the bat is at the
   ball at that moment.
5. **Given** a swing misses (too early or too late), **When** the swing plays, **Then** the bat passes
   clearly away from the ball and the pitch carries on past the batter.
6. **Given** a pitch passes with no swing, **When** it goes by, **Then** the batter stays in the stance
   (or the load pose, if the load is still held) and does not swing.

---

### User Story 3 - The Catcher and the Players React (Priority: P3)

A catcher crouches behind the plate. Pitches that are not hit end in the catcher's glove, and after
each hit the players react: the pitcher turns to follow the ball, and the batter watches it.

**Why this priority**: It rounds out the scene and makes results easier to read, but the game plays
fully without it.

**Independent Test**: Play a round with misses, no-swings, and hits. Unhit pitches end in the
catcher's glove, and after each hit the pitcher and the batter turn to follow the ball.

**Acceptance Scenarios**:

1. **Given** a pitch is missed or not swung at, **When** it reaches the plate, **Then** the catcher
   catches it in the glove, rather than the ball vanishing.
2. **Given** a ball is hit, **When** it flies, **Then** the pitcher turns to follow it and the batter
   watches it.
3. **Given** the next pitch begins, **When** the pause before the pitch starts, **Then** every figure
   is back in its starting pose.

---

### Edge Cases

- The load is held before the windup begins: it counts from the press as today, so it may be stale by
  the time the ball arrives, and the batter holds the load pose throughout.
- A swing pressed during the windup, before the release, is ignored by the rules as today; the batter
  does not swing.
- The load control is released and pressed again mid-windup: the pose and the gauge both restart.
- The game is paused, suspended in a background tab, or returned to the title mid-windup or mid-swing:
  figures freeze with the game and, on a restart or a new round, start from their starting poses.
- Reduced motion is on: the windup, the release, the load pose, and the swing still play, since they
  carry timing information; secondary motion (idle sway, reactions) is reduced or dropped.
- The window is resized or the interface size changes: the pitcher's release and the batter's swing
  stay in view at every supported window size, as the pitch and batter do today.
- Contact at the very start or end of the swing window: the ball is furthest from the plate (about 15
  feet in front, or behind, at scene scale). Early, the batter stays in the box with the bat out
  front and the ball comes on to it; late, the batter leans back to meet it.
- A late swing near the end of the window: the ball has not yet reached the catcher, so the bat never
  hits a ball that is already caught.
- A sweet spot or a home run: the bat-meets-ball moment uses the same contact effects as today (flash,
  sound) at the bat.

## Requirements *(mandatory)*

### Functional Requirements

> **Changed by spec 013**: the figures are rounded, not blocky (FR-001 and the assumption below), still built in code with no faces and
> no real team's look. See [players-look.md](../013-better-player-models/contracts/players-look.md).

- **FR-001**: The pitcher, the batter, and the catcher MUST be shown as blocky human figures built
  from simple solids, with a head, a body, two arms, and two legs, fully in view from the gameplay
  camera at every supported window size, with the limbs and the bat distinguishable at 960x540 (checked
  in the browser).
- **FR-002**: The figures MUST be original to this project, built from simple shapes or made here,
  with no third-party art.
- **FR-003**: Before every pitch the pitcher MUST perform a windup that ends with a throwing motion,
  and the ball MUST first appear in flight at the pitcher's throwing hand at the release.
- **FR-004**: The release MUST happen at the moment the pitch begins in the rules, so the ball on
  screen leaves the hand exactly when the rules start the pitch.
- **FR-005**: Every windup MUST take the same time, with the release at the same point in it.
- **FR-006**: Starting the load at the release and swinging at the ideal moment MUST give a full load.
  The time between the start of the windup and the release MUST be long enough that a load started at
  the very start of the windup goes stale by the ideal moment.
- **FR-007**: The batter MUST hold a visible bat and stand in a batting stance while waiting.
- **FR-008**: While the load control is held during a pitch (or the pause before it), the batter MUST
  show a load pose that follows the load's stage: coiling deeper while it builds, a tight coil held at
  full, and a visible sag as it goes stale, changing at the same moments as the gauge. Letting go MUST
  return the batter to the stance. The load pose MUST NOT replace the load gauge.
- **FR-009**: Every swing the rules accept MUST snap to its contact pose on the first frame drawn
  after the press, with a short motion streak along the bat's path, then play a full follow-through.
  There is no wind-up before contact and the pitch is never held to wait for the bat. This keeps
  swing feedback within the game's existing 100-millisecond limit.
- **FR-010**: On contact, the bat MUST meet the pitch where the ball is at the contact moment: out in
  front of the plate for early contact, deeper for late contact. The bat MUST be at the ball as it
  leaves; the contact flash MUST appear at that point and the contact sound MUST play at that moment. Within the ideal band the batter
  reaches the ball with a natural swing and stride. The batter MUST stay in the batter's box: for
  contact further out front than the bat reaches, the bat waits out front at its reach and the ball
  comes on along its pitch to meet it there before it leaves. For late contact the batter leans back
  as far as needed to reach it.
- **FR-010a**: The hit on screen MUST leave from that contact point, with no jump, and MUST still come
  down where the landing marker shows and the distance reads (spec 003 FR-013). The one exception is a
  ball chopped into the ground almost at once (about 1% of hits): blending it onto its scored path
  that fast would jerk the ball, so its first bounce MAY land up to about 8 feet (scene scale) from the
  marker, and the marker stays at the scored landing. The contact point changes only what is shown:
  distance, direction, and scoring stay as spec 003 computes them.
- **FR-011**: On a miss, the bat MUST pass visibly away from the ball, and the pitch MUST carry on past
  the batter.
- **FR-012**: Figures MUST return to their starting poses before each windup begins.
- **FR-013**: Figure motion MUST follow the game's own clock: it pauses with the game, and a paused or
  suspended game resumes the motion where it stopped.
- **FR-014**: With reduced motion on, the windup, release, load pose, and swing MUST still play;
  secondary motion MUST be reduced or dropped.
- **FR-015**: The figures, their motion, and their timing MUST NOT change any rule result: the same
  inputs and round seed MUST give the same results as spec 003.
- **FR-016**: The figures and their motion MUST work in every theme; their colors MAY stay fixed
  across themes, as the batter's and pitcher's colors are today.
- **FR-017**: A catcher MUST crouch behind the plate, behind the deepest point where a late swing can
  still make contact, and pitches that are not hit MUST end in the catcher's glove. After a hit the pitcher MUST turn to follow the ball and the batter MUST watch it.
  There is no umpire.
- **FR-018**: The time from one pitch's result to the next pitch's release MAY grow to fit the windup,
  by no more than one second per pitch.

### Key Entities

- **Figure**: a player on the field (pitcher, batter, or catcher): its team colors,
  its starting pose, and the poses it moves through.
- **Windup**: the pitcher's motion before each pitch: its start, its length, and its release moment,
  which is the moment the rules start the pitch.
- **Batter pose**: stance, load (building, full, or stale), swing, and follow-through; which one shows follows the load control,
  the swing press, and the rules' contact moment.
- **Contact moment**: the rules' resolved swing (from spec 003), which sets when the bat must be at
  the ball; where is the pitch's position at that moment.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: On every pitch, the ball first appears in flight at the pitcher's hand within one frame
  of the release.
- **SC-002**: A load started anywhere from the release to 0.2 seconds after it, followed by a swing at
  the ideal moment, is a full load; a load started at the start of the windup is stale at the ideal
  moment.
- **SC-003**: On every hit, the bat is within one ball radius of the ball when the ball leaves on its
  flight, and the ball does not jump: its first shown position is its pitched position, and blending
  from the contact point onto the scored path adds at most 0.5 scene units (about 3 feet at scene
  scale, roughly the ball's own movement in one step) to its movement in any one rule step.
- **SC-004**: Every accepted swing shows its contact pose on the first frame drawn after the press,
  within 100 milliseconds of the press, as in specs 001 to 003.
- **SC-004a**: The load pose changes stage (building, full, stale) on the same frame as the gauge.
- **SC-005**: A scripted ten-pitch round with a fixed round seed gives the same results, scores, and
  flight paths as spec 003, checked against values recorded from spec 003's code before any change.
- **SC-006**: The game still shows 60 frames per second on the desktop baseline, and the download grows
  by no more than 2%.
- **SC-007**: The time from a result to the next release grows by no more than one second per pitch.
- **SC-008**: In a playtest, the owner (and at least 80% of any other players) says the windup makes
  the load easier to time and that seeing the bat meet the ball makes hits feel more satisfying.

## Assumptions

- The rules do not change: same pitch speed, path, and swing window, same hitting model, same scoring.
  Only the pause before each pitch may lengthen to fit the windup (FR-018).
- Terms: the **pre-pitch pause** is the wait before each pitch, which holds the windup; **pausing the
  game** is the player's pause menu or a background tab. The two are never the same thing here.
- The batter stays right-handed and the pitcher's throwing hand is the right hand.
- Figures are blocky and stylized, in keeping with the game's look, not realistic. They are built for
  this project from simple solids, with motion made here, to keep the download small and the art
  original.
- Team colors stay as today: a blue batter and a red pitcher; the catcher wears the pitcher's team
  color (the fielding side). Themes do not restyle the 3D scene, as in
  spec 002.
- The ball's flight replay speed and the camera stay as in spec 003. Ball speed on screen is revisited
  with the catcher-view camera in spec 005; a real-time flight trial felt too slow and "gliding" on this
  camera.
- Input stays keyboard and mouse only. Touch remains a later feature.
- There are no fielders, catches of hit balls, outs, or base running.
