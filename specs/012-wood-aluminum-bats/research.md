# Research: Wood and Aluminum Bats

Read from the code at `origin/main` (`4f646e6`, v0.5.0) on 2026-12-21. The look, the Settings tab and the picture were tried in a
throwaway copy outside the repository, with its own build folder. None of the trial code is in the repository.

## What the bat touches today

| Thing | Where | Today |
|---|---|---|
| Shape | `src/presentation/figures.rs` `PartMeshes`, `BAT_*` constants | Two boxes on the `Grip` joint: handle 0.06 wide to 0.4 of the length, barrel 0.11 wide to 1.0 |
| Color | `figures.rs` `WOOD_COLOR` | One light wood material, shared by both boxes |
| Hands | `BAT_BOTTOM_HAND` 0.04, `BAT_TOP_HAND` 0.14 | Each hand is a 0.12 cube, so the hands cover the bat from −0.02 to 0.20 |
| Where it meets the ball | `bat_point`, `BAT_LENGTH` | Along the bat's middle line; the thickness plays no part |
| Tests that measure it | `batter_part_corners` (`figures.rs`), used by spec 009's gap tests in `plate_view.rs` | The corners of the two boxes |
| Hit sounds | `src/presentation/animation.rs` `SoundCue`, `result_sound_cues` | `contact.wav`, `sweet_spot.wav`, `foul.wav` |
| Sound of a volume change | `preview_volume_change` | Plays `Contact` |
| Loading and offline list | `GameAssets` in `src/app.rs`; `web/service-worker.js` | Every sound is loaded before the title; the offline list names each file |
| Settings | `src/presentation/ui/settings.rs` | Three tabs; the preview shows on Video only |
| Saved settings | `src/platform/persistence.rs` | Version 8 |

The rules (`src/game/`) never see the bat's shape, color or sound. Nothing in this spec goes into them, so FR-003 and SC-001 hold by
design and the existing tests only have to confirm it.

## R1. The bat's shape (FR-001, FR-004, FR-007, SC-006)

**Decision**: The bat is a **turned shape**: a list of (distance along the bat, radius) pairs, spun round the bat's middle line with 20
sides, made in code when the game starts. It has two parts, so each can have its own material: the **grip part**, from the knob to 0.30
of the length, and the **body**, from there to the rounded end. There are two bodies, one-piece and two-piece.

| Piece | Along the bat | Radius |
|---|---|---|
| Knob | −0.05 to −0.016 | up to 0.042 |
| Handle | to 0.30 | 0.025 to 0.027 |
| Taper, one-piece | 0.34 to 0.70 | 0.027 easing to 0.055 |
| Lip, two-piece | near 0.42 | a step from 0.0285 to 0.037, then the same taper |
| Barrel and rounded end | 0.70 to 1.0 | 0.055, closing over the last 0.05 |

These are the trial's numbers, which looked right in both views, except that the trial's taper began at 0.30 and came out 0.001 wider
than today's handle just before 0.4. They may be tuned while building, within these limits: no wider than
today's boxes at any point past the knob, and the end at 1.0 exactly.

**The knob sits below the bottom hand.** The bottom hand is a cube that covers the first tenth of the bat, so a knob at 0 would be hidden
inside it. The trial put the knob 0.05 past it, and it shows. The barrel's end, the hands and the point that meets the ball do not move.
FR-004 now says so.

**SC-006 holds by design**: past the knob the new bat is inside today's two boxes, so it covers no more of the screen; the knob is
narrower than the hand beside it. The measured corners stay today's two boxes plus a third for the knob, and a test checks that every
point of both drawn bats is inside them. Spec 009's gap tests then run unedited.

**Alternatives considered**:
- Move the hands up the bat so that the knob fits below 0: changes both arms in every pose and the tests that check them.
- A model file made in Blender: needs a loader the game does not have, and a download, for a shape twenty numbers describe.
- Bevy's own cylinders and cones, stacked: no smooth shading across the joins, and more pieces than one turned shape.

## R2. Wood and metal without a new picture of the sky (FR-005, FR-006, SC-004)

**The worry**: a metal surface mostly shows what is around it, and the game has no surroundings picture for it to show, so metal could
have come out black.

**Decision**: The game's own material is enough. The trial at 1280x720 in the plate view, with today's lights:

| Setting | Result |
|---|---|
| Fully metal, roughness 0.3 (silver, blue) | Reads as metal at once: a dark edge and one long bright line |
| Half metal | Also shiny, but silver looks like white paint |
| Wood, roughness 0.5 | Natural looks right. **The darker woods come out pale and pinkish**: the shine washes the color out |
| Grip, near black, roughness 0.85 | Reads as tape; a short band shows above the top hand |

So aluminum is fully metal with roughness near 0.3. The dark woods need deeper colors, less shine and more roughness than the trial's;
they are tuned while building User Story 3, with a screenshot of all ten side by side. Black wood is told from black aluminum by its
duller finish and by having no grip or lip.

Wood uses its one material for both parts; aluminum uses the grip material and the metal.

**Tuned in T024** (2026-12-21), on one sheet of all fourteen bats in the batter's hands: deeper colors and more roughness were not
enough. What washed the woods out was the light that bounces off before it takes the color (`reflectance`, 0.5 unless set). At 0.15 for
wood and the grip, each wood keeps its color. Black wood takes 0.05 and a deeper black, because at 0.15 it was the same gray as the
dark backdrop. The metals stay as in the trial. The lip is at 0.42, a step from 0.0285 to 0.037, as in R1.

## R3. Nothing to build at the first pitch (FR-016, SC-007)

**Decision**: Every bat mesh (one grip part, two bodies) and every material (six woods, four metals, one grip) is made when the figures
are. Changing the bat only points the two drawn parts at others already on the graphics card.

**Rationale**: a pause comes from building a new graphics program (spec 010 R8). The program depends on the mesh's layout and the kind of
material, not on its colors or numbers. The turned shape uses the same three attributes and the same index type as the boxes, and plain
opaque materials, so it draws with a program the title has already used. A test compares the layouts, so that a later change cannot
break this unseen; Playwright measures the first pitch and hit after a change.

**Alternative considered**: one mesh with a color at each point. It needs another program, built for the bat alone.

## R4. The sounds (FR-008, FR-008a, FR-009, SC-002, SC-003)

What real bats do, from Daniel Russell's bat acoustics pages (Penn State):
[crack and ping](https://www.acs.psu.edu/drussell/bats/crack-ping.html),
[the ping](https://www.acs.psu.edu/drussell/Demos/bats/bat2-ping.html),
[bending shapes](https://www.acs.psu.edu/drussell/bats/modal.html) and
[Acoustics Today, 2017](https://www.acs.psu.edu/drussell/bats/papers/AcousticsToday_Winter2017_Russell.pdf):

- **Aluminum's ping** is the hollow barrel ringing in and out like a hoop, near 2,000 Hz, where the ear hears best. A solid wood bat has
  no such sound.
- **Wood's crack** is a burst of noise from a short knock, with a smooth spread of pitches. The bat also bends: about 215, 670 and
  1,250 Hz for a small wood bat, dying away at once.

**Decision**: Six sounds replace today's three (`contact.wav`, `sweet_spot.wav`, `foul.wav`), made by a small Python script with the
standard library only, as `sweet_spot.wav` was, mono at 22,050 Hz.

| Sound | Made of |
|---|---|
| Wood, ordinary | A very short burst of noise and the three bending notes, each gone in about 50 ms. No steady high note |
| Wood, sweet spot | The same, fuller and deeper, with a sharper start |
| Wood, foul | Thinner and duller: a knock, less noise |
| Aluminum, ordinary | Two notes a few hertz apart near 2,250 Hz, two quieter ones above, a short click at the start |
| Aluminum, sweet spot | The same, brighter and ringing longest |
| Aluminum, foul | Lower and rougher, ringing briefly |

**Measured in a trial** (time until the sound is 30 dB below its loudest, and its loudest 50 ms):

| Sound | Rings for | Loudest 50 ms | Size |
|---|---|---|---|
| Today's ordinary, sweet spot | 100 ms, 165 ms | −14.7 dB, −14.4 dB | 11 KB, 19 KB |
| Trial wood | 40 ms | −13.2 dB | 7 KB |
| Trial classic ping | 435 ms | −7.3 dB | 27 KB |
| Trial modern ping | 195 ms | −8.3 dB | 15 KB |

So the lengths can be met (SC-003 asks for twice wood's). A ping holds its strength, so at the same peak it is about twice as loud as
the crack: each sound is levelled by its loudest 50 ms, **within 3 dB of today's sound of the same kind**, not by its peak. All six are
well under 120 KB together, against 43 KB for the three they replace.

The script is kept in the repository as `scripts/bat_sounds.py`, outside `assets/` so that it is not in the download. The owner is going
to judge these by ear, so making them again with one number changed has to be easy.

**Choosing the ping**: while User Story 2 is being accepted, a temporary **Ping** row on the Customization tab switches between Classic
and Modern in play. When the owner has picked, the row and the other version's three files are taken out, before User Story 2 is
committed as done.

**Changed by the T020 playtest** (2026-12-21): the owner could barely hear the bat. Measured, the loudest 50 ms of the home run sound was
−6.3 dB, of the swing whoosh −6.9 and of the pitch −8.8, against −13.7 for the wood crack and −15.7 for the classic ping. The home run
sound started with the hit, and so does the swing whoosh; the pitch's ends about 0.15 s before the ball arrives. So the home run
sound is taken out, and both whooshes are made 12 dB quieter (a quarter of the strength), at −20.9 and −19.0 dB. The bat sounds are not made
louder: the wood crack already peaks near full scale, and FR-009 keeps them about as loud as the ones they replace.

**The owner's pick** (2026-12-21): the **classic** ping, by ear, after the change above. The Ping row and the modern version are
taken out, so the game has six bat sounds, and aluminum's keep the plain names.

**Alternatives considered**:
- The modern ping, about a quarter of a second: made, played and not picked.
- Real recordings: they would need a license that allows this use, and none is needed for a crack and a ping.
- Making the sounds in the game as it runs: more code and work at the hit, to save under 100 KB.
- Playing today's crack with a ring laid over it: aluminum would crack too.

## R5. The Customization tab fits (FR-011, FR-013, SC-009)

**Measured** in the trial, with the fourth tab, three rows and the picture (R6), by spec 011's fit test: every screen of the fit list,
theme, size, tab and value. **Every layout passes**, the 740x360 phone at Large included, with the word "Customization" whole. No other
tab changes.

**Bat shape comes and goes with the material** (FR-007). Where the rows are in one column, hiding it would make the panel a row shorter
and move the arrow the player has just pressed. So there the row keeps its place, empty, when the bat is wood. It is not drawn, not
pressed and not a focus stop. On a compact screen the row is alone in the right column and moves nothing.

`SettingsTab::shown_rows` takes only touch today; it also needs to know the material.

## R6. The picture of the bat (FR-012)

**Decision**: The game draws the picture itself, dot by dot, from the same shape list as the bat (R1) and the same colors: a bat lying
down, knob to the left, lit from above, with soft edges. It is one image, drawn again when the bat changes, shown **under the rows**,
across the middle of the panel, on every screen.

**Measured** in the trial over the fit list: from 306x35 pixels (phones and the 960x540 window at Small) through 360x42 (phones at
Medium) and 480x56 (1280x720 at Medium) to 864x100 (1920x1080 at Large). The image is made 960 by 112 dots, twice the trial's, so that
it is sharp on the large screens and on phones with fine screens.

**Rationale**: a bat is long and thin, so under the rows it has the panel's width and takes about one row's height. In the trial it fits every
layout, so the spec's "where there is room" is not needed; FR-012 now asks for it everywhere. Using the same list keeps the picture and
the bat alike. An image in the interface draws with the program the panels already use.

**A black bat on the navy panel** shows by its line of light in the trial, but its lower edge is lost. The picture gets a thin lighter
edge all round, drawn for every bat.

**Alternatives considered**:
- A second camera filming the real bat: an extra view to prepare and draw, for a still picture.
- Ten picture files, twice for the two shapes: a download, and they could stop matching the bat.
- Beside the rows, like the theme preview: phones have no room there, and a bat 200 wide is 20 high.

## R7. Storage and applying (FR-010, FR-014, FR-015)

**Decision**: `derby.settings` goes to **version 9** with four fields: the material, the wood color, the aluminum color and the
aluminum shape. Versions 1 to 8 are read as today and give the default bat. An unknown value is that field's default. Spec 010's
deferred "After a hit" setting takes the next free version when built.

The bat is drawn from the settings, not from the round, unlike the hands: no result depends on it (FR-015). A sound is picked from the
settings at the moment of the hit. Changing the material plays that bat's ordinary hit through the same path as a volume change; when
both change at once (Restore defaults), it is heard once.

## R8. Proving it

| Criterion | How |
|---|---|
| SC-001 | Every existing rule test and recorded value passes unedited. No file in `src/game/` changes |
| SC-002, SC-004, SC-010 | The owner's playtests |
| SC-003, FR-009 | A test reads the six files: ring time, loudness against the recorded levels of today's, no more than 30 KB each |
| SC-005, SC-009 | Playwright by keyboard, mouse and touch; the fit test |
| SC-006 | The drawn bat is inside the measured boxes (R1); spec 009's gap tests |
| SC-007 | The first-pitch check of spec 011, with the bat changed first |
| SC-008 | The release gates, as for v0.5.0 |
