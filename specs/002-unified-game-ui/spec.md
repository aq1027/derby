# Feature Specification: Unified Game UI

**Feature Branch**: `002-unified-game-ui`

**Created**: 2026-12-10

**Status**: Complete (accepted by the project owner 2026-12-12; the itemized browser checks T052, T057,
T061, and the frame-rate part of T062 were not recorded, see `tests/browser-smoke.md`)

**Input**: User description: "Review spec 001 and the current state of the game and find improvements. Gameplay feels good, but the UI is very basic with no uniformity. Give every screen and in-round display one consistent, readable visual language without changing how the game plays."

## Context

Spec 001 (Browser Home Run Derby) is complete: all tasks and release gates are closed and the timing,
contact, and scoring loop is considered good. A review of the shipped interface found these problems,
which this feature addresses:

- Every screen uses the same stack of unbacked text lines in the top-left corner. Title, in-round,
  paused, and results states differ only by wording, so there is no visual hierarchy and text can be
  hard to read over the bright field.
- Type sizes, colors, and spacing are chosen independently in each place (status, summary, hint,
  buttons, result banner, loading page), so nothing looks like part of one design.
- The previous-swing summary, scoring rule, and full control list are shown in every state,
  including the title screen before any swing ("Last: None | None | 0 ft") and during the pitch.
- The pitch counter shows swings already taken ("Swing 0/10" while the first pitch is coming).
- The results screen is one line of text, with no per-swing breakdown.
- The swing result banner (EARLY, IDEAL, LATE...) is styled and placed separately from the rest of
  the interface and does not show how far from ideal the swing was.
- Buttons have no hover, pressed, or keyboard focus treatment, and sound and reduced-motion settings
  have no visible state; reduced motion can only be toggled with an undocumented key.
- The page shown while the game loads uses a different look from the game itself.

## Clarifications

### Session 2026-12-10

- Q: Which visual direction should the shared UI style follow? → A: Players can switch between
  several complete themes from a dedicated settings menu instead of one fixed style.
- Q: Which themes ship in the first release? → A: All four: Ballpark Scoreboard (default),
  TV Broadcast, Clean Minimal, and Retro Arcade.
- Q: What should the settings menu include besides theme, sound, and reduced motion? → A: A volume
  level, interface size, a timing-meter on/off toggle, and a camera-shake on/off toggle.
- Q: Should the timing meter show only after the swing or also live during the pitch? → A: After the
  swing only; no timing indicator appears before the swing resolves, so difficulty is unchanged.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Read the Round at a Glance (Priority: P1)

During a round, the player sees a compact, consistent scoreboard that shows which pitch is coming,
the score, home runs, and the last result, readable over any part of the field and never in the way
of the pitch.

**Why this priority**: The in-round display is on screen for most of play time. A clear scoreboard is
the smallest change that makes the whole game feel finished and is the base every other screen reuses.

**Independent Test**: Start a round, play ten swings, and confirm the scoreboard always shows the
correct upcoming pitch number, score, and home runs, stays legible over grass, dirt, and sky, and never
covers the pitcher, the ball's path to the plate, or the batter.

**Acceptance Scenarios**:

1. **Given** a round has just started, **When** the first pitch is being prepared, **Then** the
   scoreboard shows "Pitch 1 of 10" (not zero), a score of 0, and 0 home runs.
2. **Given** a swing has resolved, **When** the next pitch is prepared, **Then** the pitch number
   advances by exactly one and score and home runs reflect the resolved swing.
3. **Given** any point in the round, **When** the player looks at the scoreboard, **Then** its text sits
   on a backing surface that keeps it readable regardless of the scene behind it.
4. **Given** a pitch is in flight, **When** the player clicks anywhere, including on the scoreboard,
   **Then** the click counts as a swing exactly as before this feature.
5. **Given** a round is in progress, **When** the player is mid-round, **Then** the full control list
   and scoring rule are not shown; at most a one-line reminder of the swing and pause controls appears.

---

### User Story 2 - Clear Screens for Every State (Priority: P1)

Title, paused, results, loading, and load-failure screens each use a centered panel with a clear
heading, the information that matters for that state, and consistently styled actions.

**Why this priority**: These screens frame every session. Making them distinct and consistent fixes
the "everything looks the same" problem and gives the results screen enough detail to motivate replay.

**Independent Test**: Visit each state (loading, load failure, title, paused, results) and confirm each
has its own heading and layout built from the active theme's colors, type, spacing, and button style,
and that the results screen shows a per-swing breakdown. The Settings action in scenarios 1 and 2 is
delivered with User Story 4; until then this story is tested without it.

**Acceptance Scenarios**:

1. **Given** the title screen, **When** it appears, **Then** it shows the game name as a heading, the
   local best score if one exists, a primary Start action, a Settings action, the controls, and the
   scoring rule, and does not show any "last swing" information.
2. **Given** a round is paused, **When** the pause screen appears, **Then** the field is visibly dimmed,
   the current pitch number and score remain visible, and Resume is the primary action alongside
   Restart, Settings, and Title.
3. **Given** the tenth swing has resolved, **When** the results screen appears, **Then** it shows total
   score, home runs, longest hit, whether a new local best was set, and a row for each of the ten swings
   with its timing, outcome, distance, and points.
4. **Given** a new local best was set, **When** the results screen appears, **Then** the new best is
   called out with a distinct highlight that does not rely on color alone.
5. **Given** the game is loading or failed to load, **When** the page is shown, **Then** it uses the
   colors and type of the player's saved theme (or the default theme on first visit), and load failure
   offers a Retry action.

---

### User Story 3 - See How Close the Swing Was (Priority: P2)

After each swing, the result callout and a timing meter show not only whether the swing was early,
ideal, late, foul, or missed, but roughly how far from ideal it was, so the player can correct on the
next pitch.

**Why this priority**: Timing is the core skill. Gameplay already feels good; showing the size of the
error after the fact makes learning faster without changing any rule or the difficulty.

**Independent Test**: Take deliberately very early, slightly early, ideal, slightly late, and very late
swings and confirm the meter marker lands in visibly different positions in the expected order, that no
indicator appears before each swing resolves, and that the callout matches the scoreboard's style.

**Acceptance Scenarios**:

1. **Given** a swing resolves, **When** the result appears, **Then** a horizontal timing meter shows
   early on one side, late on the other, the ideal zone in the center, and a marker at the swing's
   position.
2. **Given** two swings that were early by different amounts, **When** each resolves, **Then** the
   marker for the earlier swing sits further toward the early side.
3. **Given** a pitch passes with no swing, **When** the miss resolves, **Then** the meter indicates
   "no swing" rather than placing a misleading marker.
4. **Given** a pitch is in flight, **When** the player has not yet swung, **Then** no timing meter,
   marker, or other timing indicator is shown.
5. **Given** a resolved hit, **When** the result callout appears, **Then** it shows the timing label,
   outcome (home run, in play, foul, miss), distance, and points earned in the active theme's style,
   and it does not cover the ball's flight path.
6. **Given** reduced motion is active, **When** a result appears, **Then** the callout and meter appear
   without animated scaling or sliding but contain the same information.
7. **Given** the timing meter is turned off in settings, **When** a swing resolves, **Then** the meter is
   hidden and the result callout still shows the timing label.

---

### User Story 4 - Choose a Look and Tune the Game in Settings (Priority: P2)

From the title or pause screen, the player opens a dedicated settings menu where they can switch
between four complete themes with an immediate preview and adjust volume, interface size, reduced
motion, camera shake, and the timing meter. Choices are remembered on the device.

**Why this priority**: Personalization and comfort make the game feel polished and let players pick the
look they enjoy. It builds on the shared style from stories 1-2, so it follows them.

**Independent Test**: Open settings from the title screen, switch through all four themes and see the
menu, backdrop, and a sample scoreboard change immediately; change every other setting; reload the
page and confirm every choice is restored; repeat from the pause screen mid-round and confirm the round
resumes unchanged.

**Acceptance Scenarios**:

1. **Given** the title or pause screen, **When** the player chooses Settings, **Then** a settings menu
   opens showing every setting with its current value as text (for example "Theme: TV Broadcast",
   "Volume: 60%", "Camera shake: Off").
2. **Given** the settings menu, **When** the player changes the theme, **Then** every visible screen
   element, including a live sample of the in-round scoreboard and timing meter, switches to the new
   theme immediately without a reload.
3. **Given** the settings menu, **When** the player adjusts volume, **Then** the level changes in steps
   of 10% from 0% to 100% and a short sample sound plays at the new level (unless muted).
4. **Given** the settings menu, **When** the player changes interface size between Small, Medium, and
   Large, **Then** all text and panels resize immediately and remain unclipped.
5. **Given** camera shake is turned off, **When** a hit resolves, **Then** the camera does not shake;
   **and given** reduced motion is on, **Then** the camera never shakes regardless of the shake setting.
6. **Given** settings were opened from the pause screen, **When** the player closes them, **Then** they
   return to the pause screen with the round, pitch number, score, and ball position unchanged.
7. **Given** any settings were changed, **When** the game is reloaded or relaunched offline, **Then**
   all choices are restored.
8. **Given** the settings menu, **When** the player chooses "Restore defaults", **Then** every setting
   returns to its default value and the change is shown immediately.

---

### User Story 5 - Accessible Menu Controls (Priority: P3)

The player can operate every menu, including settings, with the keyboard alone, and gets clear hover,
pressed, and focus feedback on every action.

**Why this priority**: Improves comfort and accessibility for all players once the screens exist.

**Independent Test**: Using only the keyboard, move focus through every action on the title, pause,
settings, and results screens, change every setting, and start a round; then repeat with the mouse and
confirm hover and pressed states.

**Acceptance Scenarios**:

1. **Given** any menu screen, **When** the player presses Tab/Shift+Tab or Up/Down, **Then** focus moves
   between actions in visual order and the focused action has a visible focus indicator.
2. **Given** a focused action, **When** the player presses Enter or Space, **Then** that action runs.
3. **Given** a focused setting with several values (theme, volume, interface size), **When** the player
   presses Left/Right, **Then** the value steps to the previous or next option.
4. **Given** the pointer is over an action, **When** it hovers or presses, **Then** the action shows
   distinct hover and pressed states.
5. **Given** the existing shortcuts (Enter, Escape, R, M, V), **When** the player uses them, **Then** they
   keep working, Escape closes the settings menu back to the screen that opened it, and the shortcuts
   are listed on the title and pause screens.

---

### Edge Cases

- Scores and distances with four or more digits fit without wrapping or clipping in the scoreboard and
  results rows, in every theme and interface size.
- Resizing or changing the window between 960x540 and 2560x1440 mid-round keeps all panels legible,
  unclipped, and away from the pitch path, including at the Large interface size.
- Pausing while the ball is in flight keeps the pause and settings panels above the frozen scene;
  resuming restores the in-round display with no duplicated result callout.
- Switching theme while paused with a result callout or timing meter on screen restyles them in place
  without replaying their entrance animation or sound.
- Restarting or returning to the title while a result callout is showing clears it immediately.
- If local storage is unavailable, settings still work for the session, the title and results screens
  omit the best score instead of showing an empty or zero value, and nothing blocks play.
- Settings saved by the spec 001 version load with their sound and reduced-motion choices kept and every
  new setting at its default; an unknown or damaged saved theme falls back to the default theme.
- Volume at 0% and mute are both silent; pressing M while at 0% restores the last non-zero level (or the
  default level if none).
- A round with zero home runs and all misses still shows a complete ten-row results table.
- Space pressed on a focused menu action runs that action and does not also count as a swing.
- Clicking a menu action does not become a swing when that action starts or resumes play.
- Muting while a sound is playing updates the visible volume or mute text on the same frame.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The game MUST provide four complete themes: Ballpark Scoreboard (default), TV Broadcast,
  Clean Minimal, and Retro Arcade. Each theme MUST define the full palette (surfaces, text, accent,
  one color per timing class), type, spacing steps, corner and edge treatment, and component styles.
- **FR-002**: Every screen and in-round display MUST draw its colors, type, spacing, and component
  styles only from the active theme; no screen may introduce its own values outside a theme.
- **FR-003**: The in-round scoreboard MUST show the upcoming or current pitch number counted from 1
  ("Pitch N of 10"), score, and home-run count, and MUST place them on a backing surface.
- **FR-004**: In-round displays MUST NOT cover the pitcher, the pitch path to the plate, the batter, or
  the first portion of the ball's flight after contact.
- **FR-005**: In-round displays MUST NOT intercept pointer input: a pointer click during a pitch MUST
  remain a swing exactly as in spec 001.
- **FR-006**: The title, paused, settings, results, loading, and load-failure states MUST each present a
  distinct heading and a centered panel layout built from the active theme.
- **FR-007**: Information MUST be shown only in the states where it is meaningful: no last-swing
  details before the first swing, no full control list or scoring rule during active play.
- **FR-008**: The results screen MUST show total score, home runs, longest hit, new-local-best status,
  and one row per swing with timing label, outcome, distance, and points.
- **FR-009**: Each resolved swing MUST show a result callout with timing label, outcome, distance, and
  points, styled consistently with the scoreboard.
- **FR-010**: When enabled, each resolved swing MUST show a timing meter that places a marker
  proportional to how early or late the swing was relative to the ideal moment, using only the result
  already determined by the game rules, with a "no swing" state for pitches taken without a swing. No
  timing indicator of any kind may appear before the swing resolves.
- **FR-011**: Every action MUST have distinct default, hover, pressed, focused, and (where applicable)
  disabled appearances in every theme.
- **FR-012**: Every menu action and setting MUST be reachable and operable with the keyboard alone, with
  a visible focus indicator, and existing shortcuts (Enter, Escape, R, M, V) MUST keep their spec 001
  meaning; Escape additionally closes the settings menu.
- **FR-013**: A settings menu MUST be reachable from the title and pause screens and MUST offer: theme,
  volume (0-100% in 10% steps), interface size (Small, Medium, Large), reduced motion (follow system,
  on, off), camera shake (on, off), timing meter (on, off), and Restore defaults. Each setting MUST
  show its current value as text.
- **FR-014**: Every settings change MUST take effect immediately without reload and MUST NOT alter the
  state, timing, or score of a paused round.
- **FR-015**: Settings MUST persist on the device and be restored on the next launch, including offline;
  settings stored by spec 001 MUST load with their existing values kept and new settings defaulted.
- **FR-016**: Status that is conveyed by color (timing class, new best, toggle state, focused action)
  MUST also be conveyed by text or shape.
- **FR-017**: When reduced motion is active, interface transitions and camera shake MUST be removed or
  replaced by instant changes without hiding any information.
- **FR-018**: The browser loading and failure page MUST use the colors and type of the player's saved
  theme, or the default theme when none is saved.
- **FR-019**: Interface layout MUST scale with the viewport and the chosen interface size so text stays
  legible and unclipped from 960x540 to 2560x1440.
- **FR-020**: This feature MUST NOT change pitch timing, swing windows, contact resolution, ball flight,
  scoring, round length, or the local best record format. The default volume MUST match the spec 001
  loudness.

### Key Entities

- **Theme**: A named, complete visual style (palette with one color per timing class, typefaces, type
  scale, spacing steps, edge treatment, and component styles for panel, button, toggle, slider, table
  row, and meter). Exactly one theme is active at a time.
- **Player Settings**: The spec 001 local preferences extended with theme, volume level, interface size,
  camera shake, and timing meter visibility. Stored on the device, versioned, and readable from older
  saved versions.
- **Swing Log**: The ordered list of the current round's resolved swing results, already produced by the
  game rules, displayed on the results screen. It is presentation-only and is not saved.
- **Timing Reading**: The signed difference between the swing moment and the ideal moment, plus the
  window bounds, taken from the rule-owned swing result and shown on the timing meter.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: An audit of all nine interface states (loading, load failure, title, settings, ready,
  pitch in flight, result, paused, results) in each of the four themes finds zero colors, type sizes,
  or spacing values outside the active theme.
- **SC-002**: At least 90% of playtesters can state the current pitch number, score, and home-run count
  within 2 seconds of being asked mid-round.
- **SC-003**: At least 90% of playtesters can say whether their previous swing was early or late and
  whether it was "a little" or "a lot" off before the next pitch begins.
- **SC-004**: In every theme, all interface text has a contrast ratio of at least 4.5:1 (3:1 for large
  headings) against its backing surface.
- **SC-005**: Every action and setting on every menu screen can be reached and changed with the
  keyboard alone in a manual walkthrough, with focus visible at every step.
- **SC-006**: No text is clipped, overlapping, or wrapped mid-number at window sizes of 960x540,
  1280x720, 1920x1080, and 2560x1440, in every theme and interface size.
- **SC-007**: The spec 001 performance targets (60 displayed frames per second and swing feedback within
  100 milliseconds on the desktop baseline) still pass in every theme, and the compressed initial
  download, including all theme typefaces, grows by no more than 5%.
- **SC-008**: All existing deterministic rule tests pass unchanged, and an identical sequence of swing
  inputs produces identical results and scores before and after this feature, in every theme and with
  every settings combination.
- **SC-009**: The immediate-replay rate measured for spec 001 (SC-008, at least 80%) is maintained or
  improved.
- **SC-010**: A theme or interface-size change is fully visible within 100 milliseconds of the input,
  with no reload and no partially restyled frame left on screen.
- **SC-011**: In a reload and offline-relaunch test, 100% of changed settings are restored.

## Assumptions

- Theme character: Ballpark Scoreboard uses dark navy panels, warm off-white text, a gold accent, and
  bold numerals; TV Broadcast uses slim translucent bars with a colored edge strip; Clean Minimal uses
  flat neutral cards, light type, and generous spacing; Retro Arcade uses a pixel typeface, saturated
  colors, and hard shadows. Exact values are set during planning and must meet SC-004.
- Typography: each theme may bundle at most one original or permissively licensed typeface, documented
  in the asset provenance file; themes may share the existing default face. The combined size stays
  within SC-007.
- Default settings: Ballpark Scoreboard theme, the spec 001 loudness as the default volume, Medium
  interface size, reduced motion following the system preference, camera shake on, timing meter on.
- Input scope stays desktop mouse and keyboard as in spec 001. Touch controls and phone layouts are a
  separate future feature.
- Audio assets are unchanged; only how loud they play and how that is controlled changes.
- The swing log is held only for the current round and cleared on restart; local best storage keeps its
  spec 001 format.
- No new game modes, progression, unlockable cosmetics, or gameplay assists are in scope
  (constitution principle III); all themes are available from the start.
- Code-quality groundwork found during the 001 review (timing results passed to the interface as plain
  text labels and matched by string in several places, and interface shortcuts handled in unrelated
  modules) will be addressed in the plan as part of delivering this feature rather than as a separate
  spec 001 change.
