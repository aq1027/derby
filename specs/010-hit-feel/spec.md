# Feature Specification: Hit Feel

**Feature Branch**: `010-hit-feel`

**Created**: 2026-12-16

**Status**: Draft

**Input**: User description: "The ball is a bit pinball, maybe just a bit fast. Wondering if we get more of a glide in the
hit, as typically it does jump off the bat then sort of glides its distance. I kind of like the side view, especially for a
mode where after the hit that view is the zoomed-out view. The game does have that first pitch issue of freezing for like a
second or two. The vibration on phone and maybe tablets would be awesome if it's easy to do." (owner, 2026-12-16, condensed)

## Clarifications

### Session 2026-12-16

- Q: When does the freeze happen? → A: At the first pitch, on the owner's iPhone (made exact below: on its hit).
- Q: Should the side view after a hit be for everyone or a choice? → A: A choice, off at first. Today's follow camera stays
  the default.
- Q: Which hits should glide? → A: All hits. The ball keeps its fast start off the bat. Today it is too quick to leave the
  field or land, so it should land where it was going to land, but slower, the way gravity would bring it down.
- Q: May the lighting look slightly different if that makes the first load on a PC much faster? → A: The PC is not a problem for
  the owner; the freeze to fix is the iPhone's. So the PC's first-visit freeze is out of scope, and the look stays as it is.
- Q: How often does the iPhone's freeze happen? → A: Just once, on the hit of the first pitch. After that there are no issues.
- Q: After the ball lands, should the bounce and roll be cut short or shown in full at the slower speed? → A: Cut short. Grounders
  still show their whole roll.
- Q: Should vibration stay in this feature, even if it may only work on Android? → A: No, save it for later.

## Background: hits and the freeze today

**Hits replay at three times real speed, from contact to rest.** The flight itself is realistic. Played at three times the
speed, though, the ball seems to fall about nine times as hard as it should, which is the pinball look. Measured over about
12,400 simulated hits, across the whole swing window, with and without a load:

| Hit | Time to land today, typical | Time to land today, longest | Real time, typical |
|-----|------------------------------|------------------------------|--------------------|
| Home run, until it clears the fence | 1.0 s | 2.1 s | 3.0 s |
| Home run, until it comes down | 1.5 s | 2.2 s | 4.4 s |
| Line drive | 0.8 s | 1.2 s | 2.3 s |
| Fly ball | 1.2 s | 2.0 s | 3.7 s |
| Pop-up | 1.7 s | 2.4 s | 5.0 s |
| Grounder, until it stops | 0.6 s | 0.9 s | 1.9 s |

Full real time was tried after spec 003 and shelved: it felt slow, with the ball "gliding" off the bat. So the start has to
stay fast, and only the rest slows down.

The landing marker of a home run appears where the ball clears the fence, while the ball is still in the air. The result text, the
distance and the home run cheer appear at the contact, not at the landing.

**The freeze is on the first hit.** The owner sees it on their iPhone for a second or two, once, and then never again in that
session. No iPhone is available to the tests. Measured on the owner's PC on 2026-12-16, with the v0.3.0 build:

- **A pause of about 0.36 seconds on the first hit, and none on the second**, in two runs out of two, in the browser the tests use
  when it draws without the graphics card. It is the same moment as on the iPhone, so it can be used to test a fix. The time is
  spent inside the browser's drawing, not in the game's own code.
- No freeze on the first hit in Chrome on Windows with the graphics card.
- **A different freeze, of about 7 seconds, just as the title appears**, in Chrome, Edge and Firefox, when the browser has no
  saved graphics data for the game, as on a first visit. Two graphics programs take about 3.2 seconds each to prepare. On later
  visits it is about 0.25 seconds.
- The first switch to the side view stalls for about 0.15 seconds there, and for about 0.38 seconds in the test browser.
- The frame rate script drops any pause longer than a second, so it could never have recorded the owner's freeze.

Several things are drawn for the first time on a hit: the contact flash, the swing's streak and the landing marker. Preparing the
browser to draw them is the likely cause on the iPhone too, but that is a guess until it is measured there. The owner sees no
problem on the PC, so this feature fixes the iPhone's freeze only.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The ball jumps off the bat, then glides (Priority: P1)

A player connects. The ball jumps off the bat as fast as it does today, then settles into a glide: it hangs, curves and
comes down in a way that looks like gravity, and lands exactly where it would have landed. A home run takes long enough to
enjoy. Grounders skip off the bat and then slow, instead of rattling across the infield.

**Why this priority**: It affects every hit, and it is the owner's oldest open complaint (spec 003's playtest).

**Independent Test**: Play a round and watch one of each kind of hit. Each leaves the bat as fast as today, takes longer to
land, and lands at the same spot for the same score.

**Acceptance Scenarios**:

1. **Given** any hit, **When** the ball leaves the bat, **Then** its speed on the screen at that moment is the same as today.
2. **Given** a hit in the air, **When** it flies, **Then** it eases smoothly into a slower speed, with no sudden change the
   player can see, and takes clearly longer to land than today.
3. **Given** the same round, difficulty and player actions, **When** it is played before and after this change, **Then** every
   path, landing spot, distance, result and score is the same.
4. **Given** a grounder, **When** it bounces and rolls, **Then** it also starts fast and slows, and stops where it does today.
5. **Given** a hit in the air that stays in the park, **When** it lands, **Then** the landing marker appears, the ball bounces on, and
   the next pitch comes without waiting for it to roll to a stop. A home run is shown until it comes down beyond the fence.
6. **Given** the plate view or the side view, **When** the camera follows a hit, **Then** it keeps the ball in view and stays
   smooth at the new speed.
7. **Given** the owner has played at least three strengths of glide, **When** one is picked, **Then** it is what every player starts
   with, and Settings offers the others the owner kept (FR-007).

---

### User Story 2 - No freeze when play starts on an iPhone (Priority: P2)

A player opens the game on an iPhone, waits for it to load, and presses Start. From then on nothing freezes: not on the first
hit, the first pitch or the first change of camera. Anything slow happens behind the loading screen, which shows that the game
is still working.

**Why this priority**: A freeze on the first hit spoils the best moment of a new round. It comes second because only the owner's
iPhone can show for certain that it is fixed.

**Independent Test**: On the owner's iPhone, open the game as on a first visit, press Start and play one round, with the
recording script on. No pause longer than a tenth of a second shows up after Start. In the test browser, drawing without the
graphics card, the first hit no longer pauses longer than later hits do.

**Acceptance Scenarios**:

1. **Given** the recording script, **When** a pause of any length happens while the page is in view, **Then** the report lists
   how long it was and what was happening in the game.
2. **Given** the owner's iPhone and today's game, **When** the freeze is recorded, **Then** its length, moment and cause are
   written down before anything is changed for it.
3. **Given** a first visit on the owner's iPhone, **When** the game loads, **Then** the loading screen stays up until
   the game can be played, and does not give way to a frozen title.
4. **Given** the title is showing, **When** the player presses Start at once, **Then** the press counts and the round starts.
5. **Given** a round after a first visit on that iPhone, **When** the first pitch, swing, hit, landing and camera change happen,
   **Then** none of them freezes the game.

---

### User Story 3 - See the hit from the side (Priority: P3)

A player who likes the zoomed-out view turns on "After a hit: side view" in Settings. They still hit from behind the plate.
Once the bat meets the ball, the game cuts to the side view and follows the ball from there, then cuts back before the next
windup.

**Why this priority**: The owner likes the look, but it is an extra choice, and it gains the most once hits glide.

**Independent Test**: Turn the choice on, play a round in the plate view, and hit each kind of ball. Each hit is seen from the
side, and each pitch from behind the plate. Turn it off: the follow camera is back.

**Acceptance Scenarios**:

1. **Given** a new player or settings saved before this feature, **When** the game starts, **Then** the follow camera is used
   after a hit and every other setting is kept.
2. **Given** the choice is on and the plate view is used, **When** the bat meets the ball, **Then** the contact is seen from
   behind the plate, then the view cuts to the side view and follows the ball until the hit ends.
3. **Given** such a hit has ended, **When** the next windup starts, **Then** the camera is already back behind the plate, at the
   chosen height.
4. **Given** the choice is on, **When** a pitch is missed or let go, **Then** the camera stays behind the plate for the review.
5. **Given** the side view is used for pitches too, **When** a ball is hit, **Then** nothing changes from today.
6. **Given** the Settings panel on a phone held sideways, in any theme and interface size, **When** it is open, **Then** the new
   choice and every other row and button can be reached and read in full.

---

### Edge Cases

- **Very high pop-ups** take the longest. They must not keep the player waiting so long that the round drags.
- **An early swing**: the pitch comes on to the bat first. The glide starts only when the ball leaves the bat.
- **Pausing during a hit** freezes the glide exactly, and resuming carries on from the same place at the same speed.
- **Reduced motion**: the ball still glides. The plate view keeps its one still shot of the hit, unless the side view after a hit
  is on, in which case the cut replaces it.
- **Changing the camera during a hit** with C, H or Settings never loses the ball or leaves the wrong view for the next pitch. C always
  changes what is on the screen (FR-018).
- **The last hit of a round** is shown like any other, with its landing and the time to read it, before the results.
- **Restarting or going to the title during a hit** drops the flight and puts the camera back.
- **A slow device or connection**: the loading screen stays up as long as it needs to, and still shows the failure message with
  Retry if loading fails.
- **A browser that has the game's graphics data already** loads about as quickly as today (SC-007).

## Requirements *(mandatory)*

### Functional Requirements

**The glide**

- **FR-001**: Every hit MUST leave the bat at today's on-screen speed, then ease without a visible step into a slower one.
- **FR-002**: The change MUST be in how the flight is shown only. Paths, landing spots, distances, results, scores and every
  random draw MUST stay the same.
- **FR-003**: The glide MUST apply to fly balls, line drives, pop-ups and grounders, fair and foul.
- **FR-004**: The ball's turning MUST slow with its flight, so that it does not spin faster than it travels.
- **FR-005**: The landing marker, the players' reactions and the camera MUST stay in step with the ball as shown. The result text,
  the distance and the sounds MUST keep appearing at the contact, as today.
- **FR-006**: For fly balls, line drives and pop-ups, the game MUST wait at most about three quarters of a second after the ball
  first touches the ground, then give the time to read the result, as today, then go on to the next pitch. A home run MUST be shown
  until it comes down beyond the fence. The ball MUST NOT jump to a new place or stop dead in the air: it keeps moving while the
  result is read. Grounders MUST show their whole roll, since it decides their distance.
- **FR-007**: The owner MUST play at least three strengths of glide and pick the default. *Decided 2026-12-16*: the middle
  one, and the owner asked for a setting too. "Ball flight" in Settings MUST offer Natural (the pick, and the default), Quick (the
  lighter glide) and Turbo (v0.3.0's speed, no glide). It MUST be saved, MUST apply from the next hit, and MUST change nothing scored.
  The easing (FR-001, FR-004) and SC-002's time to the fence are for Natural and Quick. Turbo has neither, by the owner's choice
- **FR-008**: The limits on camera motion and on keeping the ball in view from spec 005 MUST hold at the new speed. This replaces
  spec 005's FR-018, which kept the replay speed as it was.

**The freeze**

- **FR-009**: The recording script MUST report every pause while the page is in view, however long, with the moment in the game.
  It MUST still leave out time when the page was hidden.
- **FR-010**: The freeze on the owner's iPhone MUST be recorded there, with today's game, before a fix is chosen. If it cannot be
  reproduced, that MUST be written down.
- **FR-011**: Whatever the recording shows to freeze play on the iPhone MUST be prepared before the loading screen goes away, so that
  no pitch, swing, hit, landing or change of camera view waits for it.
- **FR-012**: While it prepares, the loading screen MUST stay readable and MUST NOT look as if the game has crashed.
- **FR-013**: A Start press made once the title can be seen MUST NOT be lost.
- **FR-014**: The fix MUST NOT change how the game looks, and MUST NOT make loading on a PC noticeably slower (SC-007). If the recording shows that the
  iPhone can only be fixed by changing the look, the owner decides first.
- **FR-020**: A first visit MUST download the game's files once, where the browser keeps what it downloads. The copy for offline play
  MUST be made after the game is up. Playing offline after that, and updating from an earlier release, MUST keep working. *Added
  2026-12-16*, when the second download was found to double the first wait (research R7); the owner agreed to it with the fix.

**The side view after a hit**

- **FR-015**: Settings MUST offer what is shown after a hit in the plate view: the follow camera, which is the default, or the
  side view. It MUST be changeable by keyboard, mouse and touch, and remembered.
- **FR-016**: With the side view chosen, the game MUST show the contact from behind the plate, cut to the side view, follow the
  ball as the side view does today, and cut back before the next windup.
- **FR-017**: The choice MUST NOT affect pitches, misses, pitches let go, or players who use the side view throughout.
- **FR-018**: C and H MUST keep working as they do today: C changes the view on the screen, and H steps the height only while the plate
  view is shown. So while a hit is shown from the side by this choice, C brings back the plate view for the rest of that hit and
  saves nothing, and H does nothing. *Claude's choice, to be judged in story 3's playtest.*
- **FR-019**: Every Settings row and button MUST be readable and reachable in every theme and interface size, on the screen sizes
  spec 009 checked. This includes the overflow spec 009 found (its research R7).

### Key Entities

- **Glide**: how the shown speed of a hit changes from the bat to rest.
- **Ball flight**: which glide a player sees. A saved setting: Natural by default, Quick or Turbo.
- **View after a hit**: the follow camera or the side view. A saved setting, the follow camera by default.
- **Pause record**: how long the game stopped, and what was happening at the time.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In a playtest, the owner says hits no longer look like pinball and do not feel slow.
- **SC-002**: At Natural and Quick, a typical home run takes between 1.4 and 2.1 seconds to clear the fence on the screen (1.0 today), and no hit takes
  more than 4.5 seconds to reach the ground.
- **SC-003**: In its first twentieth of a second after the bat, every hit covers at least 90% of the distance on the screen that it
  covers today.
- **SC-004**: The fixed sample rounds from specs 003 and 007 give the same result as today for every swing, and every recorded
  pitch, hit and flight is unchanged.
- **SC-005**: A ten-swing round takes at most 15 seconds longer than today with the same swings.
- **SC-006**: On the owner's iPhone, on a first visit (a private tab, or after clearing the site's data), no pause longer than 100
  milliseconds happens from the Start press to the results.
- **SC-006a**: In the test browser without the graphics card, the longest pause around the first hit is no more than 50 milliseconds
  longer than around the second (about 310 longer today). The same holds for the first change of camera view (about 320 longer today).
- **SC-007**: On the owner's PC, the time from opening the game to a title that responds is at most a quarter of a second longer
  than today, with graphics data saved or not. Met 2026-12-17: 0.20 and 0.21 seconds longer (research R8), in Chrome. Accepted
  exception, the owner's decision of 2026-12-17: in Firefox, which keeps no graphics programs between visits, every visit takes
  16.0 s against v0.3.0's 8.4 s, and the 7.8 s freeze v0.3.0 had at the first camera change is gone (tasks.md T035).
- **SC-008**: With the side view chosen, every hit of a sample covering all hit types and directions is in view from contact
  until it ends, and the camera is behind the plate before every windup.
- **SC-009**: Every Settings row and button fits on every screen size spec 009 checked, in every theme and interface size.
- **SC-010**: The game keeps the frame rate and download budget its plan sets, on a computer and a phone.
- **SC-011**: In the test browser, with its disk cache, a first visit asks the server for the game file once. With the server then off, the
  title shows and a round starts.
- **SC-012**: Before a release, the loading screen and every new Settings row have been used by hand in Chrome, Firefox and Edge, and in
  Safari on the owner's iPhone, and the results are recorded.

## Assumptions

- **The glide ends at about one and a quarter to two times real speed.** At one and a half, a typical home run would clear the fence
  in about 1.75 seconds and the slowest pop-up would come down in about 4.6, so the slowest hits need a little help to meet SC-002.
  These are starting points for the owner's trial.
- **SC-002, SC-003 and SC-005 are starting targets, not owner decisions.** If the owner picks a glide that misses one, the
  target changes to match, with the reason.
- **The view cuts rather than sweeps to the side.** The two views show depth differently, so a smooth move between them would
  look odd.
- **The contact is worth seeing from behind the plate**, so the cut comes a moment after it. The exact moment is tuned by eye.
- **The owner can run the recording script on their iPhone** from a bookmark, as spec 006 described. If that proves awkward, the plan
  may use a test page instead.
- **The iPhone's freeze is taken to come back each time the game is opened.** The owner said it happens once and then not again, which
  could also mean only on the first visit. The recording will show which.

## Out of Scope

- Any change to where hits go, how far, the fence, the score, the load or the swing timing.
- A new collision or flight model (the shelved physics trial). A setting for the replay speed was out of scope too, until
  the owner asked for one (FR-007).
- Left-handed batters and pitchers, bats of different materials, new models, the field's scale, and fielders. Each is a
  candidate for its own spec.
- The PC's freeze of about 7 seconds on a first visit. It is recorded above, and may improve if the iPhone's fix happens to help.
- A smaller interface for phones, beyond making Settings fit.
- Vibration. The owner saved it for later: it is easy on Android, but iPhones have no official way for a web page to vibrate.
