# Feature Specification: Load Timing Tradeoff

**Feature Branch**: `007-load-timing-tradeoff`

**Created**: 2026-12-14

**Status**: Complete (2026-12-14; all tasks done, release gates pass (wasm +3,096 bytes gzipped, within
budget), and the playtest is recorded in `tests/browser-smoke.md`: the owner on a PC, and scripted touch
rounds on an emulated phone. Exceptions: no real phone was used, so the feel of each load was judged on
the PC only; on a phone the controls reminder covers the load meter's left border during the first pitch,
left for the phone interface spec with spec 006's exception)

**Input**: User description: "The load should be a timing tradeoff, not just a meter to fill. A tap (short
hold) gives a little extra power and better odds of good contact: the safe choice. The middle of the hold
is the perfect load; with perfect swing timing it gives the perfect swing. Holding to full and past it is
an overswing: contact is mostly worse, with a small chance of perfect contact past 100%: the risky
choice." (owner, 2026-12-13)

## Clarifications

### Session 2026-12-14

- Q: When the load is held past the perfect part (an overswing), what is the rare "past 100%" result, and
  what is the usual result? → A: A rare **crush**: about 1 in 8 overswings with good swing timing gives a
  hit even harder than the perfect load, the longest homers in the game. The usual overswing is still
  **hard** contact, not weak, but at a bad angle: mostly hard grounders and choppers, or high pop flies,
  some of them long.
- Q: What does a tap's "better odds of good contact" mean? → A: Forgiving timing: a slightly wider
  good-contact timing window, plus a little extra power. It does not also steady the launch angle.
- Q: Should starting the load at the pitcher's release and swinging on time still give the perfect load?
  → A: Yes. Real hitters load at about the release. At today's slow pitch speed the load can also wait a
  little after the release and still be perfect; against a much faster pitch a hitter loads sooner to
  catch up. Start from realism, then tune it to be slightly arcade.
- Q: How should the meter show the three parts while the load is held? → A: Marked zones: one bar that
  fills while held, with the tap, perfect and over parts marked on it, plus the word for the current
  part, so the player can see the perfect part coming.
- Q: How should the game show a crush when it happens? → A: A short "CRUSHED!" callout with the hit's
  result callout, plus Crush in the results. It uses the existing sounds.
- Q: Should a load button already held down before the next pitch is ready still not count? → A: Keep the
  rule for every input: the player presses the load fresh once the pitch is ready (the windup counts).
  This stops a resting thumb or a held Shift from loading every pitch by accident and overswinging.
- Q: After the swing, how does the player see how far the load got, without watching the meter mid-swing?
  → A: A small upright power column beside the timing bar, labeled PWR: the higher it is filled, the
  more power. It shows where the load meter was at the swing, with the tap and perfect parts in the
  accent color and the over part in red, as if maxed out.
- Q: Should the load meter's parts and notches have their own colors? (Playtest: in Retro Arcade the
  notches and the fill were the same color.) → A: Yes, in both the live load meter and the PWR column:
  a soft color for tap, green for perfect and red for over, so a low load looks low and too much looks
  maxed out, with the notches in a color of their own, apart from every fill.
- Q: Should the after-swing meter still spell out the load (`Load: none`)? (Playtest: it took room
  from the timing word, and the PWR column already shows it.) → A: No. The PWR column alone shows the
  load after the swing; the results table still names it.
- Q: Some loaded swings read as unloaded at random. (Playtest.) → A: A fix: letting go of the load a
  moment before the swing (up to 100 ms, one motion to the player) still counts, at the hold it had
  reached by the swing.

## Background: the load today

Spec 003 added the load (hold Shift or the right mouse button; spec 006 added the load half of the screen
for touch). Today the held time passes through four stages: no load, **building** (shown as "Late"),
**full** (0.35–0.65 s held, the only stage that can give the sweet spot) and **stale** (held too long:
power fades, nothing to gain). A short tap counts as an early "building" load with little power *and* a
wider spread of launch angles, so it is worse than not loading at all. The owner's intent is the
opposite: every way of loading should be a real choice with its own risk and reward.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Choose how long to load (Priority: P1)

A player holds the load control during a pitch and lets the swing go at a moment of their choosing. How
long they held decides what kind of swing they get:

- **No load**: the swing works as it does today.
- **Tap** (a short hold, then the swing): the safe choice. A little more power than no load, and the swing
  timing is more forgiving, so a slightly early or late swing still makes good contact.
- **Perfect load** (held into the middle part): the full-power swing. With a well-timed swing it gives the
  perfect swing: the deep, high-percentage home-run hit (today's sweet spot).
- **Overswing** (held past the perfect part): the risky choice. Contact is hard, but usually at a bad
  angle: hard grounders and choppers, or high pop flies. About 1 in 8 well-timed overswings is a
  **crush**, a hit harder than the perfect swing.

The player learns that holding longer is not always better, and picks a load to suit the moment: tap to
make sure of contact, aim for the perfect load to chase a homer, or gamble on an overswing.

**Why this priority**: This is the feature. Without it the load is a meter to fill every time, and a tap
is a trap. The other stories make the choice readable and fair, but this one changes how hitting plays.

**Independent Test**: Simulate many pitches with the same well-timed swing and each kind of load. Compare
the results: perfect loads hit farthest on average; taps make good contact more often than no load and
much more often than overswings; overswings hit hard but mostly as grounders, choppers and pop-ups, with
about 1 in 8 crushes.

**Acceptance Scenarios**:

1. **Given** a pitch in flight, **When** the player taps the load control and swings within the tap's
   part of the hold, **Then** the hit gets a little more power than an unloaded swing, and the launch is
   no wilder than an unloaded swing's.
2. **Given** a swing slightly outside the normal good-contact window, **When** the swing carries a tap,
   **Then** it still counts as good contact, where the same swing with no load or an overswing does not.
3. **Given** the player starts the load when the pitcher releases the ball, **When** they swing at the
   ideal moment, **Then** the load is perfect and the hit is the perfect swing.
4. **Given** a perfect load, **When** the swing is in the good-contact window, **Then** the result is the
   perfect swing, exactly as a full load with good timing gives today.
5. **Given** an overswing with good swing timing, **When** the hit resolves, **Then** it leaves the bat
   at least as hard as a perfect-load hit, and most such hits are grounders, choppers or pop flies.
6. **Given** many well-timed overswings, **When** the results are counted, **Then** about 1 in 8 is a
   crush, and the average crush travels farther than the longest perfect swing.
7. **Given** an overswing with poor swing timing (outside the good-contact window), **When** the hit
   resolves, **Then** it is never a crush.
8. **Given** an unloaded swing, **When** it resolves, **Then** the result is exactly what it is today for
   the same pitch and swing timing.

---

### User Story 2 - See which load you are in while holding (Priority: P2)

While the load control is held, the load meter shows how far along the hold is and which part it is in:
**TAP**, **PERFECT** or **OVER**. The three parts are marked on the meter, so the player can see the
perfect part coming and let the swing go at the right time. The meter reads without color (words and
patterns), in every theme and interface size, on keyboard, mouse and touch.

**Why this priority**: The tradeoff only works if the player can tell where they are. Without the meter
the player can still learn the feel, so it ranks after the rules.

**Independent Test**: Hold the load during a pitch and watch the meter: it fills through the tap part,
the perfect part and into the over part, and its word changes at each boundary. Check it in each theme,
in grayscale, and on a phone.

**Acceptance Scenarios**:

1. **Given** the load control is pressed during a pitch, **When** it is held, **Then** the meter fills
   steadily and shows TAP, then PERFECT, then OVER as the hold crosses each part.
2. **Given** the meter is showing, **When** the screen is viewed without color, **Then** the three parts
   and the current part can still be told apart.
3. **Given** a load is held, **When** the swing goes off, **Then** the meter hides and the PWR column
   after the swing shows how far the load got.

---

### User Story 3 - Read each swing's load in the results (Priority: P3)

The results table's Load column names each swing's load: None, Tap, Perfect or Over. A perfect swing is
marked (Perfect*), as the sweet spot is marked today (Full*), and a crush is named as one (Crush). After
each pitch, the PWR column shows how far the load got.

**Why this priority**: It helps the player learn which loads paid off, but the swing itself already shows
what happened.

**Independent Test**: Play a round using each kind of load and check that the Load column names each
one correctly and the PWR column shows it after each swing, including a perfect swing and, by a fixed test round, a crush.

**Acceptance Scenarios**:

1. **Given** a finished round with a tap, a perfect load, an overswing and an unloaded swing, **When** the
   results show, **Then** the Load column reads Tap, Perfect, Over and None for those swings.
2. **Given** a perfect swing, **When** the results show, **Then** its Load reads Perfect*.
3. **Given** a fair crush, **When** the hit resolves, **Then** a CRUSHED! callout shows with the result
   callout, and when the results show, its Load reads Crush.
4. **Given** a phone held sideways, **When** the results show, **Then** the new words fit their column
   without overlapping the next one.
5. **Given** a swing with a load held, **When** the hit resolves, **Then** a PWR column beside the timing bar
   shows where the load meter was at the swing: low for a tap, between the notches for a perfect load,
   and into the red over part for an overswing; an unloaded swing shows it empty.

---

### Edge Cases

- A load pressed and the swing made on the same rule step counts as no load (unchanged).
- A load held from before the pitch is ready does not count; the player presses it again once the pitch is
  ready, and a press during the windup counts (unchanged from specs 003 and 006, for every input; the
  owner confirmed it on 2026-12-14).
- Pausing, leaving the round, or the rotate message during a load cancels it (unchanged).
- Letting go of the load before swinging leaves the swing unloaded, unless it was let go at most 100 ms
  before the swing: letting go as the swing goes down is one motion, so that swing keeps the load.
- A load still held when the swing window ends gives a no-swing (unchanged).
- A very long hold stays an overswing; it never turns into a different result the longer it is held.
- A swing on the exact boundary between two parts belongs to the later part (a hold that just reaches the
  perfect part is perfect; one that just reaches the over part is an overswing).
- A crush still obeys the field: a crush hit foul is foul, and a crush can be caught short of the wall if
  its angle is poor.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The time the load is held before the swing MUST place the swing in exactly one of four load
  kinds: none, tap, perfect or over. The parts follow each other with no gaps, in that order.
- **FR-002**: Starting the load at the pitcher's release and swinging at the ideal moment MUST give a
  perfect load (as spec 004 FR-006 requires for a full load today). At today's pitch speed, starting the
  load a little after the release and swinging on time MUST also give a perfect load.
- **FR-002a**: The load parts MUST be fixed hold times, the same for every pitch, so a faster pitch (a
  later spec) naturally asks the hitter to start the load sooner, as real hitters do.
- **FR-003**: A tap MUST give more exit speed than an unloaded swing with the same timing, and less than a
  perfect load.
- **FR-004**: A tap MUST widen the good-contact timing window, so swings slightly outside the normal window
  still count as good contact. Its launch spread MUST be the same as an unloaded swing's with the same
  contact (the tap steadies timing, not the launch angle).
- **FR-005**: A perfect load MUST give the same results a full load gives today, including the perfect
  swing (sweet spot) when the swing is in the good-contact window.
- **FR-006**: An overswing MUST give exit speed at least equal to a perfect load with the same timing.
- **FR-007**: An overswing that is not a crush MUST usually launch at a bad angle: mostly grounders and
  choppers (low) or high pop flies, some of them long, and rarely the line drives and fly balls of good
  contact.
- **FR-008**: An overswing in the good-contact window MUST become a crush with a fixed chance of about 1 in
  8. A crush MUST leave the bat faster than any perfect swing and at a home-run angle. Overswings outside
  the good-contact window MUST never crush.
- **FR-009**: An unloaded swing MUST give exactly the result it gives today for the same pitch and swing
  timing.
- **FR-010**: Every load result MUST be deterministic: the same round, pitch, swing timing and load timing
  MUST always give the same hit, crushes included.
- **FR-011**: While the load is held, the load meter MUST show how far along the hold is, mark the tap,
  perfect and over parts, and show the current part's word (TAP, PERFECT, OVER). It MUST fill the tap
  part in a soft color, the perfect part in green and the over part in red, and draw the notches in a
  color apart from all three. It MUST be readable without color, in every theme and interface size, and with touch, keyboard and mouse.
- **FR-012**: The results table MUST name the load as None, Tap, Perfect,
  Perfect* (a perfect swing), Over (an overswing that is not a crush) or Crush.
- **FR-012a**: A fair crush MUST show a "CRUSHED!" callout with the hit's result callout, in every theme
  and with reduced motion (where it appears without its entrance animation). A crush hit foul reads FOUL,
  and the results still name it Crush. It uses the existing hit sounds.
- **FR-012b**: After each swing, the per-swing readout MUST show a power column beside the timing bar,
  labeled PWR, filled from the bottom to where the load meter stood at the swing (empty with no load).
  It MUST mark the tap/perfect and perfect/over boundaries with notches and use the load meter's part
  colors (soft tap, green perfect, red over) and notch color, in every theme and interface size. Without
  color it reads by its fill height against the notches. The after-swing meter shows no load text, so
  its label row keeps its room for the timing word.
- **FR-013**: The load controls MUST stay as they are: Shift or the right mouse button on a computer, the
  load half of the screen on touch.
- **FR-014**: Scoring MUST stay unchanged: points still come from the hit's result and distance.
- **FR-015**: The spec 003 fixed sample round, whose swings are all unloaded, MUST stay unchanged
  (FR-009). A second fixed sample round with one swing of each load kind, a perfect swing and a crush MUST
  be recorded once this spec is built, so later changes to loaded swings show up.

### Key Entities

- **Load kind**: which of the four kinds a swing's load was (none, tap, perfect, over), decided only by how
  many rule steps the load was held before the swing.
- **Load parts**: the hold-time boundaries between tap and perfect, and between perfect and over. Fixed
  game rules, tuned by playtest.
- **Crush**: a well-timed overswing that drew the rare result; harder and longer than a perfect swing.
- **Swing log entry**: each swing's record for the results table, now holding the load kind and whether
  the swing was a perfect swing or a crush.

## Success Criteria *(mandatory)*

### Measurable Outcomes

Measured by simulating at least 10,000 pitches for each load kind, with the swing timing spread evenly
across the good-contact window, unless stated otherwise.

- **SC-001**: Perfect loads have the longest average distance of the four kinds, and the highest share of
  home runs apart from crushes.
- **SC-002**: Taps make good contact (line drives and fly balls) more often than unloaded swings, and at
  least twice as often as overswings.
- **SC-003**: For swings just outside the normal good-contact window, taps make good contact clearly more
  often than unloaded swings with the same timing.
- **SC-004**: Overswings have an average exit speed at least equal to perfect loads, and at least 70% of
  non-crush overswings are grounders, choppers or pop flies.
- **SC-005**: Between 10% and 15% of overswings in the good-contact window are crushes, and the average
  crush travels farther than the longest perfect swing.
- **SC-006**: Unloaded swings give identical results to the current game for every pitch of the fixed
  sample round and across the simulated set.
- **SC-007**: In a playtest, the owner can tell which part the meter shows at a glance in every theme and
  on a phone, and finds each load kind worth choosing in some situations.

## Assumptions

- **The meter keeps its place** near the bottom center, where the load gauge is today.
- **Overswing does not get worse the longer it is held**: once in the over part, more holding changes
  nothing. The stale fade from spec 003 goes away.
- **Crush needs good timing**: only overswings in the good-contact window can crush, so a mistimed
  overswing is never rewarded.
- **The exact boundaries are tuning**: every hold shorter than the perfect part is a tap (a short
  hold, up to about 0.35 s), the perfect part is about as wide as today's full stage (about 0.35 s), and
  everything after it is over. The
  plan starts from how long real hitters load and records exact rule steps, then they are tuned by
  playtest to feel slightly arcade.
- **No new animation or sound**: the batter's existing load pose is used for every load kind; a crush uses
  the existing hit sounds (its moment is the CRUSHED! callout).
- **The ball flight, fielding and scoring rules are unchanged** apart from the new exit speeds and angles.
- **Hit feel**: the replay speed and the field stay as they are (see the shelved physics trial); a crush is
  a longer hit, not a faster-looking one.

## Out of Scope

- Pitch variety and difficulty modes (the next spec). That spec decides how pitch speed affects the load;
  with fixed load parts, a faster pitch means starting the load sooner (during the windup if needed).
- A setting to turn off or simplify the load (a "load assist").
- Changes to the swing control, the swing timing window for unloaded swings, or the touch zones.
- New batter animations for each load kind.
