# Feature Specification: Wood and Aluminum Bats

**Feature Branch**: `012-wood-aluminum-bats`

**Created**: 2026-12-21

**Status**: Complete (2026-12-21; all tasks done, release gates pass (`.wasm` and sounds +28,402 bytes, within budget; opening time
and smoothness the same as v0.5.0), and the owner played and accepted User Stories 1 to 3 on the PC, recorded in
`tests/browser-smoke.md`. Chrome, Edge and Firefox were checked by a script and Safari by Claude on an emulated iPhone, as the owner
chose for spec 011. Exceptions: SC-002, the ten hits without looking, was skipped by the owner, who had accepted the sounds by ear;
and the frame rate was not measured on a real phone, as for spec 011, only in headless Chrome on the PC.)

**Input**: User description: "start spec 012 for wood and aluminum bats, with this we should try to make a better bat model, wood
typically a few know colors, like black, natural, brown, mahogany, walnut, cherry etc, then aluminum could be more colors, and
both can be two tone, dont know we need a full customizer but maybe some basic all one color wood bats, and maybe some common two
tone aluminum, mainly with a black bat tape hand and the barrel from the handle like silver and maybe some few other colors. also
the sound differences need to be there, where wood is crack sound, and aluminum is like a bing sound. the model of it is a bit
different, as wood is one piece and is smooth tapering, whereas aluminum has some that are smooth tapering and some with a lip of
the two piece of the bat. so dont know if we do all of this in the bat spec or mix some of it both bat spec and better models
spec" (owner, 2026-12-21)

## Background: one bat today

- **The bat's look**: two square blocks, a thin one for the handle and a thicker one for the barrel, both the same light wood
  color. There is no taper, no knob, no rounded end and no grip. The owner called it "kind of bad" after v0.3.0.
- **Its sounds**: one sound for an ordinary hit, one for a sweet-spot hit and one for a foul. The sweet-spot sound is a crack with
  a metal-like ring on top, so today's one bat already sounds a little like both.
- **Choosing**: there is nothing to choose.

**What belongs here and what waits**: everything about the bat is in this spec: its shape, its colors, its two materials and its
sounds. The batter and pitcher models stay as they are and wait for the better models spec. The bat is one separate object that
the hands hold, so it can be finished without touching the players, and the colors and shapes asked for here would have to be
redone if the better bat came later.

## Clarifications

### Session 2026-12-21

- Q: Should all of this be in the bat spec, or some of it in the better models spec? → A: Everything about the bat is here; only
  the players wait (Claude's proposal, for the reasons above; the owner had left it open).
- Q: Should wood and aluminum bats hit differently? → A: No. Look and sound only, so one best score per difficulty stays fair.
- Q: How does the player get a one-piece or a two-piece aluminum bat? → A: By its own row, shown only for aluminum, so any color
  can have either shape.
- Q: Where does the player pick the bat? → A: In a new Settings tab named **Customization** (owner: "maybe the tab is called
  "Customization"?").
- Q: Should Batter and Pitcher (the hands) move to Customization too? → A: No. Customization holds only the bat; the hands stay in
  General.
- Q: Which barrel colors does aluminum come in? → A: Silver, Black, Blue and Red, each with the black grip.
- Q: Should wood also come in two-tone finishes? → A: No, one color only for now.
- Q: What kind of "bing" does aluminum make? → A: Two are made, a classic loud ping that rings for about half a second and a short
  modern one of about a quarter of a second. The owner plays both and picks one by ear; only that one is kept. (Picked
  2026-12-21: the classic ping.)
- Q: The bat was hard to hear in the T020 playtest: the pitch swoosh and the home run sound are too loud. What changes? → A: The
  pitch swoosh is made quieter, and the home run sound is taken out (owner, 2026-12-21). The swing whoosh is made quieter by the same
  amount, because it is the one that plays over the hit (Claude's reading of the same complaint).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Pick a wood or an aluminum bat that looks real (Priority: P1)

The batter holds a real-looking bat: round, with a knob at the bottom, a thin handle that swells smoothly into the barrel, and a
rounded end. The player picks its material in Settings. The wood bat is one piece of one color. The aluminum bat has a black taped
grip where the hands go, and a shiny metal barrel from the grip up.

**Why this priority**: It is the better bat the owner asked for, seen before every pitch, and the choice that the sounds and
colors build on.

**Independent Test**: Start a round with the wood bat and look at it in the stance, the swing and the follow-through, in both
camera views. Pick aluminum in Settings and do the same. Each looks like a real bat of its kind, and they are told apart at a
glance.

**Acceptance Scenarios**:

1. **Given** a player who has never picked a bat, **When** a round starts, **Then** the batter holds a natural wood bat with a
   knob, a smooth taper and a rounded barrel end, with no blocks or steps to be seen.
2. **Given** Settings, **When** the player picks Aluminum, **Then** the batter holds a bat with a black grip and a silver barrel
   that shines like metal.
3. **Given** either bat, **When** the batter waits, loads, swings, hits and follows through, **Then** both hands stay on the
   handle and the bat meets the ball where it does today.
4. **Given** either bat and either batter's hand, **When** a strike comes in the plate view, **Then** the waiting bat covers no
   more of the zone and the pitch than today's bat does.
5. **Given** the player's pick, **When** they reload, update the game or play offline, **Then** the same bat is in the batter's
   hands.

---

### User Story 2 - Wood cracks and aluminum pings (Priority: P2)

Each material has its own sound off the bat. Wood gives a crack: short, dry and deep, with no ring. Aluminum gives a "bing": a
bright metal ping that rings on for a moment. A sweet-spot hit sounds like the best hit that bat can give, and a foul like a poor
one, so the player still hears how well they hit it.

**Why this priority**: The owner said the sound differences need to be there. It needs the pick from User Story 1 to have a
meaning.

**Independent Test**: Without looking at the screen, listen to an ordinary hit, a sweet-spot hit and a foul with each bat. The
material is clear each time, and within a material the three hits are told apart.

**Acceptance Scenarios**:

1. **Given** the wood bat, **When** the ball is hit, **Then** a crack is heard with no metal ring, at the moment the bat meets the
   ball.
2. **Given** the aluminum bat, **When** the ball is hit, **Then** a ping is heard that rings on after the hit, at the moment the
   bat meets the ball.
3. **Given** either bat, **When** the hit is on the sweet spot, **Then** a fuller sound of the same material is heard in place of
   the ordinary one; **When** it is a foul, **Then** a weaker sound of the same material is heard.
4. **Given** Settings, **When** the player changes the material, **Then** the picked bat's ordinary hit is heard once, at the set
   volume, or nothing when the sound is off.
5. **Given** either bat, **When** the swing misses or the hit is a home run, **Then** the swing's whoosh and the home run's cheer
   are today's.

---

### User Story 3 - Pick the bat's color and shape (Priority: P3)

The player picks a color from a short list for each material. Wood comes in six one-color finishes: Natural, Brown, Cherry,
Mahogany, Walnut and Black. Aluminum comes in four barrel colors, Silver, Black, Blue and Red, each with the black grip. An
aluminum bat is also either one-piece, with a smooth taper, or two-piece, with a small lip where the barrel meets the handle.

**Why this priority**: It adds the variety the owner described, and the game is already complete with one good bat of each
material.

**Independent Test**: Go through every color of both materials and both aluminum shapes in Settings, and look at each bat in the
batter's hands. Each matches its name and is told apart from the others.

**Acceptance Scenarios**:

1. **Given** the wood bat, **When** the player goes through its colors, **Then** the six wood finishes are offered, and the whole
   bat takes the picked one.
2. **Given** the aluminum bat, **When** the player goes through its colors, **Then** the four barrel colors are offered, and the
   grip stays black.
3. **Given** the aluminum bat, **When** the player picks Two-piece, **Then** a small lip shows all the way round where the barrel
   meets the handle; **When** they pick One-piece, **Then** the taper is smooth.
4. **Given** the wood bat, **When** Settings shows, **Then** no shape is offered, since a wood bat is always one piece.
5. **Given** a color picked for each material, **When** the player switches from one material to the other and back, **Then** each
   material still has the color picked for it, and aluminum its shape.
6. **Given** the bat's rows in Settings, **When** the player changes any of them, **Then** a picture of the bat under the rows
   shows the change at once.

---

### Edge Cases

- **Changing the bat during a round** (from the pause menu): since the bat changes no result, the new one is in the batter's hands
  and heard as soon as play resumes, and the score goes on.
- **The first pitch and the first hit after a change** show no pause, and the first hit is heard on time, with any bat.
- **A black bat** (wood, or aluminum with its black grip) still stands out from the dark parts of the field and the batter, in
  every theme.
- **A save that names a material, color or shape the game does not know** opens with that one at its default and everything else
  kept.
- **Restore defaults** brings back the natural wood bat, and silver one-piece for aluminum.
- **Sound off or volume at zero**: no bat sound, in play or in Settings.
- **Changing the volume** in Settings is heard, as today, with the picked bat's hit.
- **The two-piece lip** is small on the screen: it shows in the Settings picture and up close in the plate view, and need not show
  in the side view or on a small phone.
- **A pitch let go, a miss and a very early hit**, where the ball comes on to the bat, look right with every bat.
- **Reduced motion** changes nothing about the bat's look or sounds.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The bat MUST be drawn as one round bat with a knob, a handle, a smooth taper into the barrel and a rounded end, for
  both materials.
- **FR-002**: The player MUST be able to pick the bat's material, Wood or Aluminum, in Settings, by keyboard, mouse and touch. The
  default is Wood. The title screen does not change.
- **FR-003**: With any bat, every swing, hit, flight, result and score MUST be exactly as in v0.5.0 for the same inputs. The bat
  changes only what is seen and heard.
- **FR-004**: The bat's end MUST be where today's is, the bat MUST be nowhere wider than today's barrel, both hands MUST stay on its
  handle in every pose, and the bat MUST meet the ball where today's does. The knob shows just below the bottom hand, which adds
  at most a twentieth of the bat's length there (research R1).
- **FR-005**: A wood bat MUST be one color from the knob to the end, with a wood finish: Natural, Brown, Cherry, Mahogany, Walnut
  or Black. The default is Natural.
- **FR-006**: An aluminum bat MUST have a black grip covering the part of the handle the hands hold, and from there to the end one
  metal color with a visible metal shine: Silver, Black, Blue or Red. The default is Silver.
- **FR-007**: An aluminum bat MUST be either One-piece, with a smooth taper, or Two-piece, with a small lip all the way round
  where the barrel meets the handle. The default is One-piece. The choice MUST show only while the material is Aluminum.
- **FR-008**: Each material MUST have its own ordinary hit, sweet-spot hit and foul sounds. Wood's MUST be a short, dry crack with
  no metal ring. Aluminum's MUST be a bright metal ping that rings on. Within a material, the three MUST be told apart by ear.
- **FR-008a**: Aluminum's sounds MUST be made in two versions for the owner to choose from by playing: a classic ping whose
  ordinary hit rings for about half a second, and a modern one whose ordinary hit rings for about a quarter of a second. The game
  MUST be released with only the picked version, and players are not offered the choice.
- **FR-009**: The two materials' sounds MUST be about as loud as each other and as today's, and MUST start at the moment the bat
  meets the ball. The pitch and swing whooshes MUST be clearly quieter than every bat sound, and a home run MUST sound like the
  hit alone, with no sound of its own (changed by the T020 playtest).
- **FR-010**: Changing the material in Settings MUST play that bat's ordinary hit once at the set volume, and changing the volume
  MUST be heard with the picked bat's hit.
- **FR-011**: Settings MUST show the bat's rows in a new tab, Customization, after General: Bat (Wood or Aluminum), Bat color and,
  for aluminum, Bat shape, in that order. The other tabs keep their rows and their order.
- **FR-012**: The Customization tab MUST show a picture of the picked bat, with its color, grip and shape, under the
  rows, that changes at once with them, on every screen size of the fit list (measured to fit, research R6).
- **FR-013**: Settings MUST still fit, in every tab, with four tabs, on every screen size of spec 011's fit list, in every theme
  and interface size, with touch buttons at least 44 pixels.
- **FR-014**: The material, the color of each material and the aluminum shape MUST be saved with the other settings and kept after
  a reload, an update and offline play. A save from v0.5.0 or earlier MUST open with the natural wood bat and everything else
  kept, and an unknown value MUST open at its default without losing the rest.
- **FR-015**: A change of bat MUST apply as soon as play resumes, in the middle of a round too.
- **FR-016**: The first pitch and the first hit after a change of bat MUST NOT pause longer than any other: whatever any bat needs
  is made ready behind the loading screen.
- **FR-017**: Every bat MUST work the same for a right- and a left-handed batter, in both camera views and at every camera height.
- **FR-018**: The bat's look and all its sounds MUST be made for this project, with no maker's name, logo or model copied from a
  real bat, and their source recorded with the other assets.
- **FR-019**: Best scores MUST stay one per difficulty, shared by every bat.

### Key Entities

- **Bat**: what the batter holds: a material, a color and, for aluminum, a shape. Changes only the look and the sounds.
- **Material**: Wood or Aluminum. Saved; Wood by default. Decides the finish, the grip, the colors offered and the sounds.
- **Bat color**: one of its material's list. Saved for each material; Natural and Silver by default.
- **Aluminum shape**: One-piece or Two-piece. Saved; One-piece by default. A wood bat has none.
- **Bat sounds**: three for each material: ordinary hit, sweet-spot hit and foul.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Every recorded pitch, hit, flight and sample round of v0.5.0 is reproduced exactly with every bat: no recorded value
  changes.
- **SC-002**: Hearing ten hits with the screen hidden, five of each material in a mixed order, the owner names the material of all
  ten.
- **SC-003**: Aluminum's ordinary and sweet-spot hits can be heard for at least twice as long as wood's, in both versions the owner
  chooses from.
- **SC-004**: Shown each of the six wood and four aluminum colors in the batter's hands, the owner says each looks like its name
  and can tell it from the others of its material.
- **SC-005**: A player changes from the default bat to a red two-piece aluminum bat, starting from the title screen, in under 20
  seconds, by keyboard, by mouse and by touch.
- **SC-006**: Waiting in the plate view at every camera height, no bat covers more of the strike zone than today's bat, for either
  hand.
- **SC-007**: The longest pause at the first pitch and the first hit after changing the bat is no more than 50 milliseconds longer
  than at the second, in the browser the tests use.
- **SC-008**: The whole download grows by no more than 2% over v0.5.0, opening the game on the owner's PC takes at most a quarter
  of a second longer, and play stays as smooth as in v0.5.0.
- **SC-009**: Settings fits, in every tab, on every screen size of the fit list, in every theme and interface size (all
  combinations pass).
- **SC-010**: The owner plays a round with each material and says the bat looks better than v0.5.0's and that wood cracks and
  aluminum pings.

## Assumptions

- The bat is for looks and sound only. Real aluminum bats hit harder, but one best score per difficulty stays fair only if every
  bat hits the same.
- The Customization tab holds only the bat's rows for now. Batter and Pitcher (the hands) stay in General, where spec 011 put
  them, since they change how the game plays. Later choices of look, such as uniforms, can join the bat there.
- A short list of ready-made colors is enough, as the owner said; there is no full customizer.
- Wood bats are one color in this spec, as the owner suggested to start with. Two-tone wood can be added to the list later without
  changing anything else.
- "Black bat tape" is read as a black grip over the part of the handle the hands hold, on every aluminum bat. Wood bats have no
  tape.
- Metal colors other than silver are painted metal, so they shine too.
- The colors are the same in every theme, like the rest of the players and the field.
- A round, smooth bat suits the blocky players: it is the thing the player looks at most, and the players may follow in the better
  models spec.
- The sounds are made for the project, as all of today's are, not recorded from a real bat.
- The owner picks between the two aluminum pings while accepting User Story 2, so User Story 3 is built with the picked one.

## Out of Scope

- Better batter, pitcher and catcher models, hands and gloves: the better models spec.
- Bats that hit differently, bats earned by playing, and best scores per bat.
- A full customizer: free color choice, separate handle and barrel colors, grip color, logos, names or engraving.
- Two-tone wood bats, wood grain that can be read up close, and composite bats as a third material.
- Broken bats, bat flips and dropping the bat to run.
- New pitch and swing whooshes (today's are only made quieter), a new home run sound, and a crowd.
