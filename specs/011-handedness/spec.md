# Feature Specification: Handedness

**Feature Branch**: `011-handedness`

**Created**: 2026-12-18

**Status**: Complete (2026-12-20; all tasks done, release gates pass (wasm +5,980 bytes, within budget; opening time the same as
v0.4.0), and the owner played and accepted User Stories 1 to 4 on the PC, recorded in `tests/browser-smoke.md`. Chrome, Edge and
Firefox were checked by a script and Safari by Claude on an emulated iPhone, as the owner chose. Exception accepted by the owner:
the frame rate was not measured on a real phone, only in headless Chrome on the PC, where the game keeps up with every frame.)

**Input**: User description: "Player picks a left- or right-handed hitter, and a left- or right-handed pitcher." (owner, 2026-12-16,
in the wishlist after v0.3.0) and "let's do handedness as spec 011" (owner, 2026-12-18).

## Background: everyone is right-handed today

The batter always bats right-handed and the pitcher always throws right-handed. Everything that has a side is built for that one
match-up:

- **The batter** stands in the box on the third-base side of the plate and swings toward the first-base side.
- **Hits**: an early swing pulls the ball toward left field and a late one pushes it toward right field. Pulled balls hook toward the
  left-field line, opposite-field balls slice toward the right-field line. An inside pitch is easier to pull.
- **Pitches** break the way a right-hander's do: the slider breaks away from the batter, the two-seam fastball and the changeup run
  in on the batter, the curveball drops. Hard's pitches that miss the zone miss inside or away to suit their break.
- **The pitcher** throws with the right arm, from the right side of the rubber, and wears the glove on the left hand.
- **The plate view** sits behind the plate, on the pitch line, with the batter to one side. **The side view** looks from the first-base
  side, at the batter's front.

## Clarifications

### Session 2026-12-18

- Q: Where does the player pick the batter's and the pitcher's hand? → A: In Settings only: two new rows, Batter and Pitcher. The
  title screen stays as it is.
- Q: What can the player pick for the pitcher? → A: Right or left only. No mix.
- Q: Should Hard choose its pitches by the match-up, like real pitchers do? → A: No. Hard throws the same mix for every match-up;
  only the breaks mirror.
- Q: When does a change of hand made from the pause menu in the middle of a round take effect? → A: From the next round; the
  round in progress keeps its match-up.
- Q: Should the touch zones swap by themselves when a left-handed batter is picked? → A: No. They stay the player's own choice in
  Settings.

### Session 2026-12-19

- Q: With the two new rows, Settings no longer fits on a tablet or, at the larger interface sizes, on a computer: Back goes off the
  screen. How should it fit? → A: Tabs at the top of the Settings box that separate the settings, chosen over one column that
  scrolls (owner: "Yes, tabs in 011").
- Q: Which tabs, holding which rows? → A: Three: **General** (Batter, Pitcher, Ball flight, Timing meter, Touch zones), **Video**
  (Theme, Interface size, Camera, Camera shake, Reduced motion) and **Audio** (Volume). Key bindings are not in the game, so they
  have no tab.
- Q: The preview takes room on every tab; where should it show? → A: Only where it matters: on the Video tab, which holds Theme and
  Interface size, the two settings it shows (owner, 2026-12-19). On General and Audio the rows sit in the middle of the panel.
- Q: The title's and pause menu's controls lists put the key on the left and push the action to the far right; how should they
  read? → A: The action first, on the left, and its key right after it, not at the far edge; the keys line up in one column
  (owner, 2026-12-19). The touch lists read the same way.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Bat left-handed (Priority: P1)

The player chooses a left-handed batter. The batter stands in the box on the first-base side, faces the other way, and swings the
other way. Everything about hitting is the mirror of batting right-handed: an early swing pulls the ball toward right field, a late
one goes the other way to left field, an inside pitch is inside to the left-hander, and pulled balls hook toward the right-field
line. Both camera views show the left-hander as well as they show a right-hander today.

**Why this priority**: It is the half of the owner's wish a player feels on every swing, and it works against today's pitcher
alone.

**Independent Test**: Choose a left-handed batter, play a round in each camera view, and swing early, on time and late. The batter
stands and swings as a left-hander, early swings go to right field, late ones to left field, and the batter's front is seen in the
side view.

**Acceptance Scenarios**:

1. **Given** a left-handed batter, **When** a round starts, **Then** the batter stands in the box on the first-base side of the
   plate, at the same distance from the plate as a right-hander, facing the plate.
2. **Given** a left-handed batter, **When** the player swings early, **Then** the ball goes toward right field, as far as the same
   early swing of a right-hander against the mirrored pitcher goes toward left field.
3. **Given** a left-handed batter and a pitch on the inside of the plate, **When** the player swings on time, **Then** the inside is
   the first-base side of the plate, and the pitch is as easy to pull as an inside pitch is for a right-hander.
4. **Given** a left-handed batter, **When** the player loads and swings, **Then** the load, the swing and the contact look like a
   left-hander's: the mirror of today's.
5. **Given** a left-handed batter in the side view, **When** a pitch comes, **Then** the batter's front is seen, as a right-hander's
   is today.
6. **Given** a left-handed batter, **When** the result shows, **Then** the field zone it names (left line to right line) is where
   the ball really went.

---

### User Story 2 - Face a left-handed pitcher (Priority: P2)

The player chooses a left-handed pitcher. The pitcher throws with the left arm, from the other side of the rubber, with the glove on
the right hand, and every pitch breaks the other way: a left-hander's slider breaks toward a right-handed batter and away from a
left-handed one. Where Hard misses the zone still suits each pitch's break.

**Why this priority**: It completes the owner's wish and gives the four match-ups. It changes how pitches move rather than every
swing, so it comes second.

**Independent Test**: Choose a left-handed pitcher and watch each kind of pitch with a right-handed and then a left-handed batter.
The pitcher throws left-handed, and each pitch breaks the mirror way of a right-hander's.

**Acceptance Scenarios**:

1. **Given** a left-handed pitcher, **When** a pitch is thrown, **Then** the pitcher throws with the left arm, from the other side of
   the rubber, and the ball leaves from the mirror of today's release point.
2. **Given** a left-handed pitcher, **When** each kind of pitch is thrown, **Then** it breaks the mirror way of the same pitch from a
   right-hander, by the same amount, at the same speed.
3. **Given** a left-handed pitcher on Hard, **When** a pitch misses the zone, **Then** it misses on the side that suits its break,
   as a right-hander's does.
4. **Given** a left-handed pitcher, **When** the review of a pitch let go shows where it crossed, **Then** it shows where the pitch
   really crossed.

---

### User Story 3 - The choice is kept (Priority: P3)

The player's choice of batter and pitcher is saved, like every other setting, and survives a reload, an update and play offline. A
player who has never chosen bats right-handed against a right-handed pitcher, exactly as today.

**Why this priority**: Without it a left-handed player has to choose again on every visit. It is small, so it comes last, but both
stories above are released with it.

**Independent Test**: Choose a left-handed batter and pitcher, reload, and start a round: both are still left-handed. Update from a
v0.4.0 save: both are right-handed and every other setting is kept.

**Acceptance Scenarios**:

1. **Given** a left-handed batter and pitcher chosen, **When** the page is reloaded, **Then** both are still left-handed.
2. **Given** a player updating from v0.4.0 with saved settings and best scores, **When** the game opens, **Then** both hands are
   right and every other setting and best score is kept.
3. **Given** a save that names a hand the game does not know, **When** the game opens, **Then** that hand is right and the rest of
   the save is kept.

---

### User Story 4 - Settings in tabs that fit every screen (Priority: P3)

With Batter and Pitcher, Settings has eleven rows: more than fit on a tablet, or on a computer at the larger interface sizes, so
Back and Restore defaults went off the bottom of the screen. Settings splits its rows into three tabs at the top of its box:
**General**, **Video** and **Audio**. Whatever the tab, its rows, the tabs and both buttons are on the screen, so nothing is cut off
and nothing scrolls.

**Why this priority**: A player on a tablet cannot leave Settings without it, so spec 011 is not released without it. It is built
before User Story 3, whose checks use the rows where the tabs put them.

**Independent Test**: On a computer window of 1280x720 and a tablet of 1024x640, at every interface size, open Settings, go through
each tab by keyboard, mouse and touch, change a row in each, and leave by Back. Every row of each tab, the tabs, Back and Restore
defaults are on the screen.

**Acceptance Scenarios**:

1. **Given** Settings opened for the first time in a visit, **When** it shows, **Then** the General tab is shown, with Batter,
   Pitcher, Ball flight, Timing meter and, on a touch screen, Touch zones.
2. **Given** Settings, **When** the player picks Video, **Then** Theme, Interface size, Camera, Camera shake and Reduced motion are
   shown; **When** they pick Audio, **Then** Volume is shown.
3. **Given** any tab, on any screen size of the fit list, in any theme and interface size, **When** Settings shows, **Then** the
   tabs, every row of that tab, Back and Restore defaults are on the screen without covering each other, and touch buttons are at
   least 44 pixels.
4. **Given** a row changed in one tab, **When** the player picks another tab or leaves Settings, **Then** the change is kept, saved
   at once as today.
5. **Given** any tab, **When** the player presses Restore defaults, **Then** every setting in every tab goes back to its default, as
   today.
6. **Given** Settings left and opened again in the same visit, **When** it shows, **Then** it shows the tab it was left on.
7. **Given** a keyboard and no mouse, **When** the player is in Settings, **Then** they can reach the tabs, switch tabs, and reach
   every row of the shown tab and both buttons.

---

### Edge Cases

- **Changing a hand during a round** (from the pause menu's Settings): the round keeps its batter and pitcher, and the new choice
  applies from the next round, so a round's score is never made with two match-ups. Settings says so while a round is paused.
- **The first pitch after a change** shows no pause, on the PC or the phone, even though the left-handed figures were not drawn
  before.
- **Touch**: the touch zones (which side loads) stay the player's own choice in Settings and do not change with the batter's hand.
- **Reduced motion, themes, interface sizes and camera heights** work the same for every match-up.
- **Best scores** are one per difficulty, as today, whatever the hands.
- **Settings on a phone held sideways** still fits with the tabs, in every theme and interface size.
- **Changing the interface size or the theme** in the Video tab redraws Settings at the new size or in the new colours and stays on
  the Video tab.
- **The preview** of the theme and interface size shows only on the Video tab, beside the rows where there is room: on a large
  tablet at the Large size Video's rows leave it too little, and then it is not drawn (research R9). Where it is not drawn, the
  rows sit in the middle of the panel.
- **Touch zones** is in the General tab only while touch controls show, as today.
- **The foul lines** are fair the same way for a left-hander: a ball pulled past the right-field line is foul.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The player MUST be able to choose the batter's hand, right or left, and the pitcher's hand, right or left, in two
  Settings rows, Batter and Pitcher, by keyboard, mouse and touch. The title screen does not change.
- **FR-002**: With a right-handed batter and pitcher, every pitch, swing, hit, flight, result, score and camera view MUST be exactly as
  in v0.4.0 for the same inputs.
- **FR-003**: A left-handed batter MUST stand in the box on the first-base side, at the mirror of a right-hander's spot, and their
  stance, load, swing and contact MUST be the mirror of a right-hander's.
- **FR-004**: For a left-handed batter, the side a hit goes to MUST be the mirror of a right-hander's for the same swing timing,
  pitch location and round: the same distance, launch angle and speed, toward the other side of the field, with its curve toward
  the nearer line mirrored too.
- **FR-005**: "Inside" and "outside" of the plate MUST be measured from the batter, wherever they are used: how easy a pitch is to
  pull, where Hard misses the zone, and what the pitch review shows.
- **FR-006**: A left-handed pitcher MUST throw with the left arm from the mirror of today's spot on the rubber, with the glove on the
  right hand, and every pitch MUST break the mirror way of the same pitch from a right-hander, by the same amount and at the same
  speed.
- **FR-007**: The plate view MUST frame a left-handed batter as it frames a right-hander today, and the side view MUST show the
  batter's front for either hand.
- **FR-008**: The field zone named in a result MUST be where the ball went, for every match-up.
- **FR-009**: A change of either hand during a round MUST apply from the next round, and Settings MUST say so while a round is
  paused.
- **FR-010**: Both choices MUST be saved with the other settings and kept after a reload, an update and offline play. A save from
  v0.4.0 or earlier, or one naming an unknown hand, MUST open as right-handed against right-handed with everything else kept.
- **FR-011**: The first pitch after choosing a left-handed batter or pitcher MUST NOT pause longer than any other pitch: whatever the
  left-handed figures need is made ready behind the loading screen, as spec 010 did for the hidden views.
- **FR-012**: Settings MUST fit, in every tab, with the tabs, every row of that tab and both buttons on every screen size of the
  **fit list**, in every theme and interface size, with touch buttons at least 44 pixels. The fit list is the four screens spec 009
  checked (960x540 without touch; 844x390, 863x360 and 740x360 with touch), computer windows of 1280x720, 1366x768 and 1920x1080,
  and tablets of 1024x640 and 1194x834 with touch.
- **FR-013**: Best scores MUST stay one per difficulty, shared by every match-up.
- **FR-014**: Each difficulty MUST choose its pitches with the same mix for every match-up, as it does today.
- **FR-015**: Settings MUST show its rows in three tabs: General (Batter, Pitcher, Ball flight, Timing meter, and Touch zones while
  touch controls show), Video (Theme, Interface size, Camera, Camera shake, Reduced motion) and Audio (Volume), in that order, with
  the rows in each tab in that order.
- **FR-016**: The player MUST be able to pick a tab by keyboard, mouse and touch. Settings MUST open on General the first time in a
  visit and on the tab it was left on after that. Back and Restore defaults MUST show on every tab and act as today: Restore defaults
  resets every setting in every tab.
- **FR-017**: The title's and pause menu's controls lists, for keys and for touch, MUST show each line's action first and its key
  or touch right after it, with every line's key starting at the same place, just past the longest action. The lines and their
  words stay as they are.

### Key Entities

- **Batter's hand**: right or left. Saved with the settings; right by default. Decides where the batter stands, which way they swing,
  which field is the pull side, and which side of the plate is inside.
- **Pitcher's hand**: right or left. Saved with the settings; right by default. Decides which arm throws, the release point, and which
  way every pitch breaks.
- **Match-up**: the two hands of one round, fixed for the whole round.
- **Settings tab**: General, Video or Audio; a named group of Settings rows. The tab shown is remembered for the visit, not saved.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: With both hands right, every recorded pitch, hit, flight and sample round of v0.4.0 is reproduced exactly: no recorded
  value changes.
- **SC-002**: Over every hit of a sample covering the whole swing window, every pitch location and both loaded and unloaded swings,
  a left-handed batter facing the mirrored pitcher (left against left for right against right, left against right for right against
  left) lands at the mirror of the right-hander's landing within 1 foot, with the same distance within 1 foot.
- **SC-003**: For every kind of pitch, a left-handed pitcher's path is the mirror of the right-hander's within 1 inch at every point,
  at the same speed.
- **SC-004**: The longest pause at the first pitch after switching to a left-handed batter or pitcher is no more than 50 milliseconds
  longer than at the second pitch, in the browser the tests use.
- **SC-005**: Opening the game on the owner's PC takes at most a quarter of a second longer than v0.4.0, and play stays at 60 frames a
  second on a computer and a phone.
- **SC-006**: The download grows by no more than 2% over v0.4.0.
- **SC-007**: Settings fits, in every tab, on every screen size of the fit list, in every theme and interface size (all combinations
  pass).
- **SC-009**: On the test tablet (1024x640) and computer window (1280x720), a player opens Settings, changes a row in each tab and
  leaves by Back, by touch on the tablet and by keyboard and by mouse on the computer, in the browser the tests use.
- **SC-008**: The owner plays all four match-ups and says each batter and pitcher looks and plays like a real left- or right-hander.

## Assumptions

- Mirroring is enough: a left-hander is the exact mirror of a right-hander, with no separate tuning, so every match-up is as fair as
  today's and needs no new recorded values.
- Match-ups differ only through the mirroring: a left-handed pitcher's slider breaks away from a left-handed batter, the way a
  right-hander's breaks away from a right-handed batter today. There is no extra advantage for any match-up.
- The figures and the bat keep their look, mirrored. Better looking models are a later spec.
- The defaults are right-handed for both, so nothing changes for a player who never opens Settings.
- The side view after a hit, deferred from spec 010, is not part of this spec. When it is built it will need to work for both hands.
- Three tabs of at most five rows each fit every screen of the fit list without scrolling; a later setting goes into the tab it
  belongs to, or a new tab.
- The tab shown is remembered only while the page is open; a reload opens Settings on General.

## Out of Scope

- Switch hitters who change sides by pitcher, and a pitcher whose hand changes by itself (a mix).
- Separate best scores per match-up, and a match-up picker on the title screen.
- Better looking batter, pitcher and bat models, wood and aluminum bats, fielders and scaling: other wishlist items.
- Vibration on phones.
- A Settings tab for key bindings, and changing the keys: the game has no key bindings to change.
- Scrolling inside Settings.
