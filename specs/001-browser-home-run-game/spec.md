# Feature Specification: Browser Home Run Derby

**Feature Branch**: `001-browser-home-run-game`

**Created**: 2026-11-23

**Status**: Complete

**Input**: User description: "A browser-first, client-only home run derby game with a simple 3D stadium, a 10-swing scoring round, desktop mouse and keyboard input, and installable offline PWA delivery on GitHub Pages."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Complete a Derby Round (Priority: P1)

A player opens the game, starts a round, watches each pitch, swings with predictable controls, sees the
result of the hit, and finishes a 10-swing round with a score and summary.

**Why this priority**: A complete and satisfying round is the smallest version that delivers the
product's core value and validates whether the timing interaction is enjoyable.

**Independent Test**: A player can load the game, begin a round, take exactly 10 swings, and reach a
results screen without needing any other feature.

**Acceptance Scenarios**:

1. **Given** the title screen, **When** the player starts a derby, **Then** the game enters a ready state
   and clearly indicates how to swing.
2. **Given** an incoming pitch, **When** the player swings, **Then** the game shows an immediate contact,
   foul, or miss result that corresponds to the timing of the input.
3. **Given** a ball was struck, **When** it completes its flight or lands, **Then** the game reports
   whether it was a home run and how far it traveled.
4. **Given** the player has taken the tenth swing, **When** the result resolves, **Then** the game presents
   total home runs, score, longest hit, and a restart action.
5. **Given** a round is in progress, **When** the player pauses, **Then** gameplay stops without consuming
   a swing and can be resumed or restarted.

---

### User Story 2 - Judge and Learn Timing (Priority: P2)

A player receives clear visual and audio cues for pitch approach and swing quality, allowing them to learn
the timing window and improve across rounds without reading a long tutorial.

**Why this priority**: The game is driven by timing; feedback determines whether contact feels fair and
whether the player wants another round.

**Independent Test**: A first-time player can distinguish early, late, and well-timed swings from the
on-screen result and replay another round immediately.

**Acceptance Scenarios**:

1. **Given** a pitch is active, **When** the ball approaches the batter, **Then** its path and location are
   visible from a stable 3D camera view.
2. **Given** the player swings before, within, or after the ideal window, **When** contact resolves,
   **Then** the game communicates early, well-timed, late, or missed timing in plain language or an
   equally unambiguous visual treatment.
3. **Given** a completed result, **When** the player waits, **Then** the next pitch does not begin before
   they have had enough time to understand the result.
4. **Given** sound is enabled, **When** a pitch, swing, contact, or home run occurs, **Then** distinct cues
   reinforce the corresponding event.

   **Changed by spec 012**: a home run has no sound of its own; the hit is all that is heard, so that the bat is not drowned out.
   See [bat-sounds.md](../012-wood-aluminum-bats/contracts/bat-sounds.md).

---

### User Story 3 - Install and Play Offline (Priority: P3)

A returning player installs the game from a supported browser and launches the same local experience
without an application server or a connection after the initial installation.

**Why this priority**: Reliable static hosting and offline use are part of the product promise rather than
an optional deployment detail.

**Independent Test**: After one successful online load and installation, the player can disconnect the
device, relaunch the game, complete a round, and restart it.

**Acceptance Scenarios**:

1. **Given** a supported browser, **When** the player first loads the deployed game, **Then** the browser
   can offer an install action with a game name and icon.
2. **Given** the game has been successfully loaded once, **When** the device is offline and the game is
   reopened, **Then** the title screen and a full round remain available.
3. **Given** a static-host deployment under a repository subpath, **When** the game loads, **Then** all game
   assets and install resources resolve from that same subpath without server-side routing.

---

### Edge Cases

- Repeated swing inputs during one pitch consume only one swing and cannot trigger multiple hits.
- Starting a round while a prior result animation is resolving resets the round to a consistent state.
- Closing or obscuring the browser tab pauses timing-sensitive play rather than silently consuming swings.
- A missed connection during first load presents a clear retry state instead of a permanently blank screen.
- A local-record storage failure does not prevent rounds from completing or restarting.
- Reduced-motion preference removes nonessential camera movement and screen effects without hiding gameplay information.
- A very poor or very short hit still resolves into a bounded result and allows the next pitch.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The game MUST provide a start, active-round, paused, and completed-round flow.
- **FR-002**: A round MUST contain exactly 10 player swing opportunities.
- **FR-003**: The player MUST be able to swing with mouse or keyboard input and MUST receive an unambiguous
  indication of the current control before the first pitch.
- **FR-004**: Each pitch MUST have a visible trajectory that can be tracked in the 3D playfield.
- **FR-005**: Swing timing MUST resolve each opportunity as early contact, ideal contact, late contact,
  foul contact, or a miss.
- **FR-006**: Contact quality MUST influence the resulting flight direction, height, and distance in a way
  that players can learn through repeated play.
- **FR-007**: Every completed ball flight MUST produce a distance and either a home-run or in-play outcome.
- **FR-008**: The game MUST calculate a round score using home runs and hit distance with a consistent,
  visible rule.
- **FR-009**: The results screen MUST show total score, home-run count, longest hit, and a restart action.
- **FR-010**: The player MUST be able to pause and resume without advancing the current pitch or swing count.
- **FR-011**: The player MUST be able to mute and restore sound without restarting the round.
- **FR-012**: Core gameplay MUST not require accounts, an application server, or remote data services.
- **FR-013**: The game MUST store only a player's local preferences and local best result when storage is
  available; storage failure MUST be non-blocking.
- **FR-014**: A successfully installed game MUST support launching and completing rounds while offline.
- **FR-015**: The deployed experience MUST work when hosted beneath a repository subpath.
- **FR-016**: The game MUST expose loading, ready, failure, and retry states rather than remaining blank on
  initialization or asset-load failure.
- **FR-017**: The game MUST respect reduced-motion preferences while preserving all timing and scoring information.

### Key Entities

- **Round**: One attempt containing 10 swing opportunities, cumulative score, home-run count, and longest hit.
- **Pitch**: A timed ball approach associated with one swing opportunity and a valid input window.
- **Swing Result**: The classification, contact timing, travel distance, home-run outcome, and points from one swing.
- **Player Settings**: Local sound, reduced-motion, and input preferences.
- **Local Record**: The best completed score and associated summary stored on the current device.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A first-time desktop player can complete a 10-swing round, including learning the controls,
  in 3 minutes or less without outside assistance.
- **SC-002**: At least 90% of test players can identify whether their previous swing was early, ideal, late,
  a foul, or a miss before the next pitch begins.
- **SC-003**: On the supported desktop baseline at 1280x720 or larger, the active round maintains 60 displayed
  frames per second for at least 95% of a 60-second play sample under normal scene load.
- **SC-004**: A valid swing input produces visible feedback within 100 milliseconds on the supported desktop
  baseline.
- **SC-005**: The initial online load reaches an interactive title screen within 10 seconds on a 25 Mbps
  connection, and subsequent cached starts reach it within 3 seconds.
- **SC-006**: After the game has loaded successfully once, a tester can complete and restart a round with
  networking disabled and no degraded gameplay behavior.
- **SC-007**: A production build loads, installs, and plays correctly from a GitHub Pages repository subpath.
- **SC-008**: At least 80% of playtest participants choose to replay the round immediately at least once.

## Assumptions

- The first supported input scope is desktop mouse and keyboard; touch and mobile layout are follow-up work.
- The MVP uses one low-detail 3D ballpark, one batter, and one automatic pitcher.
- A round always proceeds through exactly 10 swings, even if none of the hits are home runs.
- The score formula and ideal contact window may be tuned during implementation if their behavior remains
  consistent and visible to the player.
- Local records are convenience features only and are neither competitive nor synchronized between devices.
- All visual and audio assets used in the MVP are original, generated for the project, or have documented
  permissive licenses.
- Supported browser versions and the midrange desktop baseline will be made concrete in the implementation plan.
