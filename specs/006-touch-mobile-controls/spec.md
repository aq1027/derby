# Feature Specification: Touch and Mobile Controls

**Feature Branch**: `006-touch-mobile-controls`

**Created**: 2026-12-13

**Status**: Complete (2026-12-13; all tasks done, release gates pass (wasm +41,354 bytes gzipped, within
budget), and the owner's checks on an iPhone, a tablet, and Chrome, Firefox, and Edge are recorded in
`tests/browser-smoke.md`. Accepted exceptions: the interface is too big and crowded on phone screens,
for a later spec; install and offline (quickstart step 9) were not tried; the perf script was not run,
play felt smooth by eye; no Android phone was used)

**Input**: User description: "would be nice to get touch/mobile controls but also account for pc player on browser too"

## Clarifications

### Session 2026-12-13

- Q: How should a touch player load and swing? → A: Two thumbs, two zones. Holding one thumb on the load
  zone (the left side of the screen) loads; touching the swing zone (the right side) swings. This works
  like Shift plus Space on PC.
- Q: Which orientations are supported on phones? → A: Landscape only. In portrait the game shows a
  "rotate your device" message, and a round in progress pauses.
- Q: Which devices are supported and validated? → A: Android phones and tablets in Chrome, and iPhone and
  iPad in Safari. Each is tested before release.
- Q: If the left thumb is already resting on the load zone when the next pitch gets ready, does that count
  as a load? → A: No, the same as a Shift press held from before the pitch is ready. The player lifts and
  touches the load zone again after the pitch is ready. One rule for every input; spec 007 may revisit it
  for all inputs together.
- Q: When do the touch controls (pause control, zone labels, touch wording) first appear? → A: From the
  start on phones and tablets, whose main input is touch. A computer with a touchscreen shows them after
  its first touch. A keyboard-and-mouse computer never shows them.
- Q: How big is the load zone compared with the swing zone? → A: Half and half: the screen is split down
  the middle, the left half loads and the right half swings.
- Q: Should there be a setting to swap the zones? → A: Yes. A "Touch zones" row in Settings switches
  between "Left loads" (the default) and "Right loads". It is saved like the other settings and shown only
  while the touch controls are shown.
- Q: How long do the touch zones stay marked during a round? → A: Faint "Load" and "Swing" labels show at
  the start of each round and fade out after the first 3 pitches.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Play a full round on a phone by touch (Priority: P1)

A player opens the game in their phone's browser. They tap Start, tap the screen to swing at each of the
10 pitches, see their results, and tap to play again, all without a keyboard or mouse. The game fills the
screen, the browser does not zoom, scroll, select text, or open menus while they play, and every swing
shows on screen as quickly as a keyboard swing does on a computer. The phone is held sideways (landscape):
by default the right thumb swings and the left thumb loads (US2).

**Why this priority**: Today the game cannot be played at all without a keyboard or mouse. A full touch
round is the smallest slice that makes the game playable on a phone, so it is the MVP.

**Independent Test**: On a phone, open the game, start a round, swing at all 10 pitches by touch, reach
the results screen, and start a second round. No keyboard, mouse or browser gesture is needed, and the
page never zooms, scrolls or shows a browser menu.

**Acceptance Scenarios**:

1. **Given** the title screen on a phone, **When** the player taps Start, **Then** a round begins, and that
   tap does not also count as a swing.
2. **Given** a pitch in flight, **When** the player touches the swing zone (the right half of the screen by default), **Then** the batter swings and the
   swing is judged on the moment the touch is made, by the same timing rules as a Space press or click.
3. **Given** a round in progress, **When** the player taps quickly, holds a finger still, or touches with two
   fingers, **Then** the page does not zoom, scroll, refresh, select text, or open a browser menu.
4. **Given** the results screen, **When** the player taps Play again or Title, **Then** that action happens.
5. **Given** a round in progress, **When** the player switches apps, locks the phone, or takes a call,
   **Then** the round pauses, as it does today when a desktop tab is hidden.

---

### User Story 2 - Load the swing by touch (Priority: P2)

A touch player can load their swing, the same choice a PC player makes with Shift or the right mouse
button, and see the load gauge fill exactly as it does on PC. A loaded touch swing is judged by the same
load rules, and its Load column reads the same values (None, Late, Full, Early).

The gesture uses two thumbs and two zones, like Shift plus Space. The player holds their left thumb on the
load zone (the left side of the screen) to load, and touches the swing zone (the right side) with their
right thumb to swing. A Touch zones setting swaps the two sides for players who prefer to load with the
right thumb. A swing with nothing on the load zone is an unloaded swing, and touching the load
zone alone never swings. On a touch device, faint "Load" and "Swing" labels mark the two zones at the start
of each round and fade out after the first 3 pitches, so a new player can find them without the marks
covering the field for the whole round.

**Why this priority**: The load is a core hitting choice from specs 003 and 004, and the sweet spot needs a
full load. Without it, touch players can never reach the best hits, so touch play would be a weaker game
than PC play. It comes after US1 because US1 alone is already a playable round.

**Independent Test**: On a phone, start a load before a pitch, watch the load gauge fill, swing during the
pitch, and check that the Load column on the results screen matches how long the load was held, by the
same timings as on PC.

**Acceptance Scenarios**:

1. **Given** the next pitch is ready or in flight, **When** the player puts a thumb on the load zone, **Then** the
   load gauge appears and fills on the same clock as a Shift load.
2. **Given** a touch load is held, **When** the player touches the swing zone during the pitch, **Then** the swing
   carries that load, and the result and Load column match a PC swing with the same timings.
3. **Given** a touch load is held, **When** the touch is cancelled by the system (for example a
   notification or the app being hidden), **Then** the load ends with no swing.
4. **Given** a touch load is held, **When** the round is paused, **Then** the load ends, as a Shift load does.
5. **Given** a touch load is held, **When** the player lifts the thumb off the load zone before swinging,
   **Then** the load ends, as releasing Shift does.
6. **Given** no thumb on the load zone, **When** the player touches the swing zone during a pitch, **Then**
   the swing is unloaded, and its Load column reads None.
7. **Given** a thumb resting on the load zone from before the next pitch is ready, **When** the pitch
   becomes ready and the player swings without lifting it, **Then** no load is gauged and the swing's Load
   column reads None; lifting and touching the load zone again after the pitch is ready starts a load.

---

### User Story 3 - Use every menu, setting and shortcut by touch (Priority: P2)

A touch player can do everything a keyboard player can, by tapping: pause and resume mid-round, restart,
go back to the title, open Settings, change every setting, restore defaults, and close Settings. The things
the M, V and C keys do (sound, reduced motion, camera view) are all reachable by tap. Buttons and setting
controls are big enough to hit with a thumb, and nothing stays stuck in a highlighted "hover" look after a
tap.

**Why this priority**: Without an on-screen way to pause, a touch player cannot stop a round, restart it or
reach Settings once play begins, because those need Esc today. It shares P2 with US2 because each can be
built and tested without the other.

**Independent Test**: On a phone, with no keyboard, pause mid-round, open Settings, change each setting,
restore defaults, close Settings, resume, then pause again and restart and return to the title, all by
tapping.

**Acceptance Scenarios**:

1. **Given** a round in progress on a touch device, **When** the player taps the on-screen pause control,
   **Then** the round pauses, and that tap is not a swing or a load.
2. **Given** the Settings panel, **When** the player taps a setting's controls, **Then** the setting changes
   and is saved, as with the keyboard or mouse.
3. **Given** any menu on a phone at the default interface size, **When** the player taps a button or setting
   control, **Then** the control is at least the minimum touch size and a neighbouring control is not hit
   by mistake.
4. **Given** the title screen or pause menu on a touch device, **When** the controls list is shown, **Then**
   it describes the touch controls rather than keys only.
5. **Given** the Settings panel on a touch device, **When** the player changes Touch zones to "Right loads",
   **Then** the right half loads and the left half swings from the next round or resume, the choice is
   kept after a reload, and Restore defaults sets it back to "Left loads".
6. **Given** sound was muted with the M key on a device that also has touch, **When** the touch player
   raises Volume in Settings, **Then** sound comes back on at the new volume.

---

### User Story 4 - PC play stays exactly as it is (Priority: P1)

A PC player using keyboard and mouse sees and plays the same game as before this feature: the same
controls, the same screens and layout, the same controls reminder and lists, and the same feel. Touch
additions never appear on a computer that is used only with keyboard and mouse, and a computer with a
touchscreen accepts both.

**Why this priority**: The owner asked for touch support "but also account for pc player on browser too".
PC is the main way the game is played and tested today, so it must not get worse. It shares P1 with US1
because it is a condition of shipping, not an extra.

**Independent Test**: On a desktop browser with keyboard and mouse, play a full round using every key and
mouse control, open Settings, and compare against spec 005: every control works the same, no touch-only
element is shown, and the fixed sample round's results are unchanged.

**Acceptance Scenarios**:

1. **Given** a desktop browser with no touch input used, **When** the player plays a round, **Then** no touch
   control (such as the on-screen pause control) is shown, and the controls reminder and lists read as they
   do today.
2. **Given** a laptop with a touchscreen, **When** the player mixes touch, keyboard and mouse in one round,
   **Then** each input works, and one input never blocks another.
3. **Given** the same inputs as before this feature, **When** a round is played, **Then** every result is
   identical to the results before this feature.

---

### User Story 5 - Install and play from the home screen (Priority: P3)

A player adds the game to their phone's home screen and opens it from there. It opens full screen,
without the browser's address bar, and plays offline after the first visit, as the PC install does today.

**Why this priority**: Installing gives a more game-like experience and more screen space, and the game
already has install and offline support on PC. It is not needed to play, so it comes last.

**Independent Test**: On a phone, add the game to the home screen from the published site, open it, and
play a round full screen; then turn on airplane mode, open it again, and play another round.

**Acceptance Scenarios**:

1. **Given** the game added to the home screen, **When** the player opens it, **Then** it opens full screen
   in landscape.
2. **Given** the game opened once while online, **When** the phone is offline, **Then** the installed game
   still opens and plays a full round.

---

### Edge Cases

- **A tap that starts, resumes or restarts play** must never also swing or start a load, the same rule
  clicks follow today.
- **Touch on a control during a pitch**: a touch that lands on the on-screen pause control pauses and never
  swings.
- **Several fingers at once**: only the first touch in the swing zone counts as a swing; extra fingers in
  either zone never cause a second swing on the same pitch or restart a load.
- **A thumb that slides between zones**: a touch belongs to the zone where it started. A load thumb that
  slides onto the swing side keeps loading and never swings; a swing touch that slides onto the load side
  never starts a load.
- **Both zones touched on the same moment** counts as an unloaded swing, the same as Shift and Space
  pressed together (spec 003 rule).
- **A thumb resting on the load zone from before the next pitch is ready** behaves the same as a Shift
  press held from before the pitch is ready: it never starts a load, however long it stays down. Only a
  touch that starts after the pitch is ready loads (spec 003 rule; spec 007 may change it for all inputs).
- **Touch cancelled by the system** (incoming call, notification pull-down, the browser taking the
  gesture) ends any load with no swing.
- **Rotating to portrait**: the game shows a "rotate your device" message instead of the game, and a round
  in progress pauses (ending any load). Rotating back to landscape shows the pause menu, and the player
  resumes by tapping.
- **Swapping the zones while paused**: the new sides apply when play resumes; any load in progress
  already ended when the round paused.
- **Opening the game in portrait** shows the rotate message until the phone is turned sideways.
- **Small screens and notches**: the scoreboard, controls reminder, load gauge and on-screen controls stay
  inside the visible, unobstructed area (clear of notches, rounded corners and the home indicator).
- **Browser address bar showing or hiding** while playing must not leave part of the game cut off or
  needing a scroll.
- **Sound on mobile**: phones only allow sound after the player touches the page; sound starts with the
  first tap, and nothing breaks if it is blocked.
- **Mixed input on one device**: on a computer with a touchscreen, touch controls appear after the first
  touch; if the player then uses only keyboard and mouse, PC controls keep working (the touch controls stay
  shown for the rest of the visit).
- **Muted by M, then played by touch**: on a touchscreen laptop or a tablet with a keyboard, a player can
  mute with M and then switch to touch; raising Volume by tap turns sound back on (FR-008a).
- **A phone or tablet with a keyboard or mouse attached** still shows the touch controls from the start,
  and its keyboard and mouse work as on PC.
- **A slow phone**: if the phone cannot keep up, swings are still judged on when the touch happened, not
  on when the frame was drawn.

## Requirements *(mandatory)*

### Functional Requirements

**Touch play**

- **FR-001**: Players MUST be able to play a complete round (start, 10 pitches, results, play again or
  return to title) using touch alone.
- **FR-002**: A touch swing MUST be judged by the same timing, contact and scoring rules as a keyboard or
  mouse swing, using the moment of the touch as the swing time.
- **FR-003**: In landscape on a touch device, the screen MUST be split down the middle into a load zone and a
  swing zone. By default the left half is the load zone and the right half the swing zone; the Touch zones
  setting (FR-003d) swaps them. A touch held on the load zone MUST load the swing and follow the same load rules,
  timings and gauge as a Shift or right-button load, and a touch on the swing zone MUST swing.
- **FR-003a**: A touch MUST belong to the zone where it started for as long as it lasts. Touching the load
  zone MUST never swing, and lifting the load thumb MUST end the load, as releasing Shift does.
- **FR-003b**: Only a load-zone touch that starts while the next pitch is ready or in flight MUST start a
  load, the same rule as a Shift press; a touch already down before then MUST NOT load until it is lifted
  and made again.
- **FR-003c**: On a touch device, faint "Load" and "Swing" labels MUST mark the two zones from the start of
  each round and fade out after the first 3 pitches of that round. They MUST never hide the batter, pitcher
  or pitch, and with reduced motion they disappear without a fade.
- **FR-003d**: Settings MUST have a "Touch zones" row with the values "Left loads" (default) and "Right
  loads". It MUST be saved and restored like the other settings, reset to "Left loads" by Restore defaults,
  and shown only while the touch controls are shown (FR-018), so the PC Settings panel is unchanged.
- **FR-004**: A touch that is cancelled by the system MUST end any load in progress without swinging.
- **FR-005**: Only one swing MUST count per pitch, however many fingers touch the screen.
- **FR-006**: A tap that starts, resumes, or restarts play, or that lands on a control, MUST NOT also count
  as a swing or start a load.

**Touch menus and controls**

- **FR-007**: A touch player MUST be able to pause a round in progress with an on-screen control.
- **FR-008**: Every menu action and every setting MUST be usable by tap, including the sound, reduced
  motion and camera view toggles that the M, V and C keys perform.
- **FR-008a**: While the touch UI shows, raising Volume in Settings while sound is muted (for example by
  an earlier M press) MUST turn sound back on at the new volume. With the touch UI off, Volume behaves
  exactly as in spec 005.
- **FR-009**: Every touch-operable control MUST be at least 44 by 44 CSS pixels at the default interface
  size, with enough space between neighbouring controls that a thumb does not hit two at once.
- **FR-010**: Controls MUST NOT stay in a highlighted hover look after being tapped.
- **FR-011**: On a touch device, the controls reminder and the title and pause controls lists MUST describe
  the touch controls.

**Browser behaviour on touch devices**

- **FR-012**: While the game is shown, touches MUST NOT zoom, scroll, pull-to-refresh, select text, or open
  the browser's long-press menu.
- **FR-013**: The game MUST fill the visible screen on phones and tablets without needing a scroll, and
  keep its text and controls inside the safe area clear of notches, rounded corners and system bars.
- **FR-014**: On phones and tablets the game MUST be played in landscape. In portrait it MUST show a "rotate
  your device" message in place of the game, and a round in progress MUST pause. Desktop browsers are not
  affected by this rule, whatever the window's shape.
- **FR-015**: The round MUST pause when the game is hidden (app switch, lock screen, call), as it does on
  desktop today.
- **FR-016**: Sound MUST start after the player's first touch where the browser requires it, without
  errors when sound is blocked.

**PC play unchanged**

- **FR-017**: All keyboard and mouse controls MUST keep working exactly as in spec 005.
- **FR-018**: The touch UI (the on-screen pause control, the zone labels, the Touch zones row, the touch
  minimum size and touch wording; elsewhere also called the touch controls) MUST be shown from the start on devices whose main input is touch (phones and tablets). On other devices they
  MUST appear only after the first touch in a visit, so a keyboard-and-mouse player sees the same screens
  as before.
- **FR-019**: On a device with both touch and keyboard or mouse, all of them MUST work in the same visit,
  and none may disable the others.
- **FR-020**: For the same inputs, game results MUST be identical to those before this feature (the fixed
  sample round is unchanged).

**Install and offline**

- **FR-021**: The game MUST be installable to a phone's home screen from the published site or a secure
  local address (such as `localhost` forwarded over USB), open full screen from there, and play offline
  after the first visit.

**Supported devices**

- **FR-022**: Touch play MUST be supported and validated on Android phones and tablets in Chrome, and on
  iPhone and iPad in Safari, with each result recorded (browser, device, viewport, input method).

### Key Entities

- **Touch input**: a finger touching the screen; has a start moment, an optional end or cancel moment, and
  where it started: on a control, in the load zone, or in the swing zone.
- **Touch zones**: the load zone and the swing zone, the two halves of the play area during a round, on
  touch devices only (left loads and right swings unless the Touch zones setting swaps them).
- **Touch zone side**: a saved player setting, "Left loads" or "Right loads", that decides which half of
  the screen is the load zone. It is kept with the other player settings and defaults to "Left loads".
- **Input mode**: whether touch-only controls and wording are shown: on from the start when the device's
  main input is touch, otherwise turned on by the first touch in a visit. It is not saved between visits.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A first-time player on a supported phone can start and finish a full 10-pitch round by touch
  alone, without instructions beyond the on-screen controls list, in under 3 minutes.
- **SC-002**: A touch swing shows on screen within 100 ms of the touch on a supported phone, the same limit
  as keyboard and mouse swings (spec 001 SC-004).
- **SC-003**: On a supported phone, a round plays at 60 frames per second for at least 95% of frames, with
  any device that falls short recorded with its result.
- **SC-004**: In a full round of normal play (tapping, holding, two-finger touches), the page zooms,
  scrolls, refreshes, selects text, or shows a browser menu zero times.
- **SC-005**: Every control a touch player needs is at least 44 by 44 CSS pixels and is hit on the first
  try in at least 9 of 10 taps during testing.
- **SC-006**: A keyboard-and-mouse player sees no difference from spec 005: every existing automated test
  still passes, the fixed sample round is unchanged, and a desktop browser check finds no new on-screen
  element.
- **SC-007**: On the owner's playtest, timing a swing by touch feels as fair as timing it with Space or a
  click.
- **SC-008**: The game's download grows by no more than 2% for this feature.

## Assumptions

- Touch play uses the same rules, pitch speed, and round length as PC play. Making the game easier or
  harder on touch is out of scope.
- "Supported phone" means a recent phone (about the last 4 years) running a current browser version. Older
  devices may work but are not tested.
- The swing is judged on the moment the swing-zone touch starts, recorded on the same rule clock as keyboard
  input, not on when the frame is drawn.
- Swapping the zones changes only which thumb loads and swings; the batter stays right-handed.
- On-screen controls such as the pause control sit outside both zones' active area, or take priority over
  them, so tapping a control never loads or swings.
- Tablets follow the same rules, zones and landscape-only rule as phones, scaled to their larger screen; there is no separate
  tablet layout.
- The interface size setting (spec 002) still applies on touch devices, and its default is chosen so
  controls meet the minimum touch size.
- The input mode is not saved, and there is no setting to force the touch UI on or off.
- An iPad with a trackpad attached reports a fine pointer, so it is treated like a touchscreen laptop: the
  touch UI appears after its first touch, and it does not get the rotate message in portrait. This is an
  accepted limit.
- Gamepads, on-screen keyboards, haptic feedback (vibration), and swipe gestures for menus are out of
  scope.
- The load rules themselves do not change here; spec 007 (the load timing tradeoff) builds on whatever
  touch load gesture this spec chooses.
- Phone testing needs the game reachable from the phone. The game has never been published (there is no
  git remote yet), so testing will use the local network or a first publish to GitHub Pages; install and
  offline checks (US5) need the published HTTPS site.
- Performance, browser versions, and download budgets are recorded in the plan, following the constitution.
