# Feature Specification: Plate-View Camera

**Feature Branch**: `005-plate-view-camera`

**Created**: 2026-12-12

**Status**: Complete (2026-12-13; all tasks done, release gates pass, and the owner's browser checks,
frame-rate and camera-switch run, and playtest are recorded in `tests/browser-smoke.md`; the owner
accepted a one-time stall of about 117 ms after a page load on the first switch to the side view and
the first hit)

**Renamed**: 2026-12-13, from "catcher-view camera" to "plate-view camera" at the owner's request:
the camera sits behind home plate and the catcher is not shown. The input below keeps the original
wording.

**Input**: User description: "Start spec 005, the catcher-view camera with a transition on contact
(planned in specs 003 and 004). Behind the plate, low; the catcher is out of frame, so the batter sees
the full plate in the middle and can see the ball coming in. On contact the camera rises and follows
the ball. Keep the ball's speed where it is; I will ask for a retune if one is needed. Keep both
cameras for now: work toward replacing the side view, but I want to be able to switch back until I
think the new view is good."

## Context

Today the game is watched from a fixed side view, high on the third-base side, looking across the
field. The pitch crosses the screen from right to left, so the player judges its timing from sideways
motion. After a hit the view pans to keep the ball in sight. Spec 004 added a pitcher with a windup,
a batter with a bat, and a catcher.

This feature adds a second gameplay camera: a view from low behind home plate, looking out at the
pitcher, the way a hitter sees the game. The pitch comes toward the player. When the bat meets the
ball, the camera rises and turns to follow the hit out to where it lands, then returns for the next
pitch. The side view stays as a setting so the owner can switch back while the new view is tuned.
Everything here is what the player sees: the rules from spec 003 do not change.

## Clarifications

### Session 2026-12-12

- Q: Where should the camera sit while the pitch comes in? → A: Behind the plate, low. The catcher is
  out of frame, the full plate is in the middle of the screen, and the player can see the ball coming
  in.
- Q: How should the camera move when the bat hits the ball? → A: It rises and follows: from the
  plate view the camera smoothly lifts and turns to follow the ball out to where it lands, then
  returns for the next pitch.
- Q: Should this feature also retune how fast hit balls move on screen? → A: No. Keep the replay speed
  where it is; the owner will ask for a retune if one is needed.
- Q: What happens to today's side camera? → A: Keep both for now. The plate view is the direction
  of travel, but the owner wants to switch back to the side view until satisfied with the new one.
- Q: What should sit in the middle of the screen while the pitch comes in? → A: The plate, with the
  pitcher pitching beyond it and the batter off to one side in the batter's box: on the left for
  today's right-handed batter. When left-handed batters are added later they stand on the right, so
  the view must already show both batter's boxes. A left-handed batter is not part of this feature.
- Q: When the camera rises to follow a hit, does it stay near home plate or travel out toward the
  ball? → A: It stays near home plate: it lifts up from behind the plate and turns to track the ball,
  like a broadcast camera behind home, so distance is judged from home.
- Q: Is the Settings menu enough to switch views, or should a key flip the camera during play? → A:
  Add a key: C flips between the plate view and the side view during play, and the choice is saved
  like the setting.
- Q: With the catcher out of frame, what is seen when a pitch is missed or taken? → A: The ball crosses
  the plate and keeps coming toward the player, then leaves the bottom of the screen into the unseen
  catcher's mitt. The mitt is not shown.
- Q: With reduced motion on, how does the plate view show a hit? → A: It cuts at once to a still,
  raised view from behind home that shows the whole flight and the landing, then cuts back for the
  next pitch. No camera motion.

### Owner feedback 2026-12-13 (US1 browser check)

- "Really good for a first attempt." The ball looked more like a softball than a baseball: the plate
  view draws it smaller. With the smaller ball the camera moves a bit closer to the plate.
- The foul lines and batter's boxes should look part of the ground, and home plate should sit slightly
  above the ground, or level with it. These ground changes show in both views (research R14).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - See the Pitch Come In from Behind the Plate (Priority: P1)

The player watches each pitch from low behind home plate. The whole plate sits in the middle of the
screen, the batter stands in the batter's box to its left, and the pitcher winds up in the distance. The ball comes toward
the player, growing as it nears, so the player times the swing off the ball's approach.

**Why this priority**: It is the feature: the view a hitter has. Every pitch is watched from here, and
timing the load and swing has to work at least as well as it does from the side.

**Independent Test**: Play a round in the plate view with no hits needed. The plate is centered and
fully visible, the pitcher's windup and release are easy to follow, the ball can be seen the whole
way in, and the load and swing can be timed as before.

**Acceptance Scenarios**:

1. **Given** the plate view is chosen, **When** a round starts, **Then** the view is from low behind
   the plate, with the full plate centered on the screen, the batter in the batter's box on the left,
   the pitcher and the mound in the distance, and the catcher out of frame.
2. **Given** a pitch is coming, **When** the pitcher winds up and releases, **Then** the windup and
   the release are easy to follow from this view, and the ball is seen leaving the hand.
3. **Given** a pitch is in flight, **When** it travels toward the plate, **Then** the ball is in view
   the whole way from the release to past the plate, never hidden by the batter, the pitcher, or the
   interface, and it grows as it nears.
4. **Given** the player starts the load at the release and swings at the ideal moment, **When** the
   swing resolves, **Then** the load is full and the timing reads as it would from the side view.
5. **Given** the player swings and misses, or lets a pitch go, **When** the pitch passes the plate,
   **Then** the bat visibly misses and the ball carries on past the plate toward the player and leaves
   the bottom of the screen; the catcher and the mitt stay out of frame.

---

### User Story 2 - Follow the Hit Out to Where It Lands (Priority: P1)

When the bat meets the ball, the camera rises and turns to follow the ball as it flies, so the player
watches the hit carry out over the field and sees where it lands. Then the camera returns behind the
plate in time for the next pitch.

**Why this priority**: The low view behind the plate cannot show where a hit goes. Following the ball
is what makes the result readable from this camera, and it is the "transition on contact" planned
since spec 003.

**Independent Test**: Play a round with grounders, line drives, fly balls, fouls, and a home run.
After each hit the camera rises and follows the ball to its landing, the landing marker and the
distance can be read, and the camera is back behind the plate before the next windup begins.

**Acceptance Scenarios**:

1. **Given** the plate view, **When** the bat meets the ball, **Then** the contact is seen from
   behind the plate first, and then the camera smoothly rises and turns to follow the ball.
2. **Given** a hit is in flight, **When** the camera follows it, **Then** the ball stays in view until
   it lands, and the landing marker is in view when it appears.
3. **Given** a hit to either foul line, a ground ball, a pop-up, or a home run over the fence, **When**
   it flies, **Then** the camera follows it the same way and the ball stays in view.
4. **Given** the result has been shown, **When** the next pitch's windup begins, **Then** the camera is
   already back in the plate view, still.
5. **Given** reduced motion is on, **When** a hit flies, **Then** the camera does not sweep: it changes
   at once to a still, raised view that shows the ball's flight and its landing, and changes back at once
   for the next pitch.

---

### User Story 3 - Switch Back to the Side View (Priority: P1)

A Camera setting chooses between the plate view and today's side view, and the C key flips between
them during play. The plate view is the default. The side view plays exactly as it does today, so the owner can compare the two and fall back
while the new view is tuned.

**Why this priority**: The owner asked for it as a condition of the change: the new view replaces the
old one only once the owner thinks it is good.

**Independent Test**: Open Settings, switch the camera to the side view, and play: the game looks and
plays as it did before this feature. Press C during a pitch to flip back to the plate view. Reload
the page: the last choice is kept.

**Acceptance Scenarios**:

1. **Given** a first visit or settings saved before this feature, **When** the game starts, **Then**
   the plate view is used.
2. **Given** Settings is open, **When** the player changes the Camera setting, **Then** the new view
   applies at once, and the setting row reads "Camera: Plate view" or "Camera: Side view".
3. **Given** the side view is chosen, **When** a round is played, **Then** the camera, its framing, and
   its follow of the ball are the same as before this feature.
4. **Given** a camera choice was made, **When** the page is reloaded, **Then** the same view is used.
5. **Given** the game is paused mid-round, **When** the camera is switched from Settings and play
   resumes, **Then** the round carries on from where it stopped in the new view, with its state, pitch
   number, score, and clock unchanged.
6. **Given** a round is being played, **When** the player presses C, **Then** the view flips to the
   other camera at once, the Camera setting changes to match, and the pitch, load, and swing carry on
   unaffected.

---

### Edge Cases

- A late swing makes contact with the ball slightly behind the plate (about 2.6 scene units deep): the
  contact point is still in view in the plate view, with the bat at the ball.
- An unhit pitch ends in the catcher's mitt, out of frame: the ball is seen past the plate and the
  deepest contact point, then leaves the bottom of the screen. It never fills the screen or passes
  through the camera, and it is not shown again until the next pitch.
- The batter is right-handed and stands beside the plate: neither the batter nor the bat hides the
  ball's path at any point from the release to past the plate.
- A home run lands beyond the fence or a ball rolls far: the camera keeps the ball in view to its
  landing and does not fly outside the stadium.
- A hit with camera shake on: the shake plays in both views, during the follow in the plate view,
  and still obeys the camera shake and reduced-motion settings from spec 002.
- The game is paused, suspended in a background tab, or the window is resized during the follow: the
  camera freezes with the game, resumes where it stopped, and keeps the ball in view at the new size.
- A restart or a return to the title during a follow: the next round starts in the chosen view, behind
  the plate for the plate view.
- The camera is switched while a hit is in flight (with C, or from the pause menu): the new view shows
  the ball where it is, already following it in the plate view.
- C is pressed during the windup, mid-pitch, or while the load is held: the view flips and the pitch,
  the load, and any swing play on exactly as they would have.
- The window is resized or the interface size changes: the plate, the batter, the pitcher, and the
  pitch path stay in view and clear of the interface at every supported window size and interface size.
- A ball fouled straight back or popped up almost straight up: the camera rises to keep it in view and
  does not spin quickly to chase it.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The game MUST offer two gameplay camera views, the **plate view** and the **side view**,
  chosen by a Camera setting. The plate view MUST be the default.
- **FR-002**: In the plate view, while a pitch is coming, the camera MUST look out from low behind
  home plate toward the pitcher, with the whole plate centered left to right on the screen, the
  pitcher and the mound in view beyond it, and the batter off to one side in the batter's box (on the
  left for the right-handed batter). Both batter's boxes MUST be in view, so a left-handed batter
  added later fits with no change of view. The catcher, including the mitt, MUST be out of frame.
- **FR-002a**: In the plate view, an unhit pitch MUST stay in view until it passes the deepest point
  where a late swing can still make contact, then leave the bottom of the screen on its way to the
  catcher's mitt. The ball MUST never be drawn taller than a quarter of the screen height, and MUST
  never pass through the camera. (Revised in planning from 5%: the game draws the ball about 7.5 times
  real size for readability, and no low camera can keep it under 5% and still have it leave the bottom
  of the screen; research R4.)
  **Changed by spec 009**: the ball now disappears at the catcher's mitt instead of leaving the bottom of the screen. See
  [end-of-pitch.md](../009-plate-view-clarity/contracts/end-of-pitch.md).
- **FR-003**: The plate view MUST show depth: the ball MUST appear larger as it approaches the
  plate, so its approach can be judged.
- **FR-004**: In the plate view, the ball MUST be in view and unobstructed by the batter, the bat, the
  pitcher, and the interface for its whole path from the release to past the deepest point where a late
  swing can still make contact.
- **FR-005**: In the plate view, the pitcher's windup and release (spec 004) MUST be readable at
  960x540, and the batter's load, swing, and follow-through MUST be visible.
- **FR-006**: On contact in the plate view, the camera MUST show the contact from behind the plate,
  then smoothly rise and turn to follow the ball, keeping it in view until it lands, with the landing
  marker in view when it appears. The camera MUST stay near home plate during the follow: it lifts and
  turns but does not travel out over the field.
- **FR-007**: The follow MUST stay smooth for every hit type and direction, including pop-ups and balls
  fouled back: the camera MUST NOT jump or spin quickly between frames.
- **FR-008**: After the result, the camera MUST be back in the still plate view before the next
  windup begins, without adding time between a result and the next pitch.
- **FR-009**: Unhit pitches MUST NOT move the camera: misses and no-swings stay in the plate view.
- **FR-010**: With reduced motion on, the plate view MUST NOT move. On contact it MUST cut at once
  to a still, raised view from behind home plate that shows the ball's whole flight and its landing
  for that hit, and cut back at once to the pitch shot before the next windup.
- **FR-011**: The side view MUST look and behave as it does before this feature, including its framing
  and how it follows a hit.
  **Changed by spec 009**: the camera is the same, but the batter's new spot and the bigger boxes show in this view too. See
  [batter-and-boxes.md](../009-plate-view-clarity/contracts/batter-and-boxes.md).
- **FR-012**: Changing the Camera setting MUST apply at once, including from the pause menu mid-round,
  and MUST NOT change the round's state, pitch number, score, or clock.
- **FR-012a**: Pressing C during play MUST flip between the plate view and the side view and save the
  choice as the Camera setting. It MUST NOT count as a swing or a load, and the in-game controls help
  MUST list it.
- **FR-013**: The camera choice MUST be remembered on the device with the other settings. Settings
  saved before this feature MUST still load, with the plate view chosen.
- **FR-014**: The camera MUST follow the game's own clock: it freezes when the game is paused or
  suspended and resumes where it stopped. A restart or a new round MUST start in the chosen view.
- **FR-015**: Camera shake MUST work in both views and keep following the camera shake and reduced
  motion settings (spec 002).
- **FR-016**: The interface (scoreboard, timing meter, load gauge, callouts) MUST stay readable and
  MUST NOT cover the plate, the batter, the pitcher, or the pitch path in either view, in every theme,
  at every supported window size and interface size.
- **FR-017**: The camera views MUST NOT change any rule result: the same inputs and round seed MUST
  give the same results, scores, and flight paths as spec 004.
- **FR-018**: The ball's replay speed after a hit MUST stay as it is today in both views.

### Key Entities

- **Camera setting**: the player's chosen gameplay view, plate view or side view; changed in Settings
  or with the C key; stored on the device with the other settings; plate view by default.
- **Plate view shots**: the pitch shot (still, low behind the plate), the follow (rising above home
  plate and turning with the hit until it lands, without traveling out over the field), and the return (back to the pitch shot before the next windup). With
  reduced motion, the follow is a still raised shot and the changes are instant.
- **Hit flight**: the shown path of a hit from contact to landing (from specs 003 and 004), which the
  follow keeps in view, including the landing marker.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In the plate view, at 960x540, 1280x720, 1920x1080, and 2560x1440 and every interface
  size, the plate is centered left to right, the whole plate, both batter's boxes, the batter, the
  pitcher, and the ball's path from the release to the deepest contact point are in view and clear of
  the interface, and the catcher and the mitt are out of frame.
- **SC-002**: Across every contact moment in the swing window and at least 200 round seeds, every hit
  stays in view from contact to landing in the plate view, with and without reduced motion, and its
  landing marker is in view when it appears.
- **SC-003**: On every pitch, the plate view is back in its still pitch shot before the windup
  begins, and the time from a result to the next release does not grow.
- **SC-004**: Outside reduced motion, the camera never jumps during a follow or a return: no single
  frame moves or turns the view by more than a tenth of the move's summed motion (every frame's change
  added up, so a view that swings back still counts its whole path), and no frame turns the view more
  than a small fixed angle (set in planning).
- **SC-005**: A camera change, from Settings or with the C key, is fully visible within 100 milliseconds
  of the input, and the choice is kept after a reload.
- **SC-006**: Every accepted swing still shows its contact pose within 100 milliseconds of the press,
  in both views.
- **SC-007**: A scripted ten-pitch round with a fixed round seed gives the same results, scores, and
  flight paths as spec 004, in either view.
- **SC-008**: The game still shows 60 frames per second on the desktop baseline in both views, and the
  download grows by no more than 2%.
- **SC-009**: In a playtest, the owner (and at least 80% of any other players) says the pitch is as
  easy or easier to time from the plate view than from the side view, and that following the hit
  makes it more exciting to watch.

## Assumptions

- The rules do not change: same pitch speed, path, and swing window, same hitting model, same scoring,
  same pre-pitch pause and result times. Only the view changes.
- The side view stays only until the owner is satisfied with the plate view. Removing it, and the
  Camera setting with it, is a later change on the owner's call, not part of this feature.
- The ball's replay speed after a hit (three times real speed, from spec 003) stays as it is. A real
  time trial felt too slow and "gliding" on the side view; whether the plate view changes that is for
  the owner to judge in the playtest, and a retune would be a follow-up.
- "Low behind the plate" means about the batter's eye height, and behind the plate far enough to keep
  the deepest contact point in view. The exact spot is tuned in
  planning and by the owner's browser check.
- The batter stays right-handed, so from behind the plate the batter stands on the left of the plate
  and the pitch path stays clear to the right of the batter's body. Left-handed batters are a later
  feature; this view only keeps room for them (FR-002).
- The title and menu screens show the scene from the chosen view behind them; in the plate view that
  is the still shot from behind the plate.
- Themes do not restyle the 3D scene, as in spec 002; both views work in every theme.
- Input stays keyboard and mouse only; the only new control is C. Touch remains a later feature.
- There are no fielders, catches of hit balls, outs, or base running.
