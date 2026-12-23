# Research: Better Player Models

Read from the code at `origin/main` (`edb38ad`, v0.6.0) on 2026-12-22. The figures, the Settings rows and the batter's picture were
tried in a throwaway copy outside the repository, with its own build folder. The trial's code is not in the repository; its shapes
and colors are in [trial-shapes.md](trial-shapes.md), as a starting point.

## What the players touch today

| Thing | Where | Today |
|---|---|---|
| Shapes | `src/presentation/figures.rs` `PartMeshes`, the `*_SIZE` constants | 12 box meshes, hung on 12 joints |
| Colors | `PartMaterials`, `FigureKind::team_color` | Pants, skin, dark, mitt; one team material for each figure |
| Poses | `Pose`, the keyframe tables, `two_bone_solve` | Work on joints only. The boxes' sizes are used just for the ankle's height and the hand's reach |
| Left-handers | `reflected` | The right-hander's joints reflected, with the same meshes. Works because every mesh is its own mirror image |
| Clear space by the zone | `batter_part_corners`, used by spec 009's tests in `plate_view.rs` | The corners of the boxes |
| Tests that name boxes | `the_batters_part_corners_are_the_drawn_ones`, `every_figure_part_is_its_own_mirror`, the mitt tests | Expect boxes |
| Customization tab | `src/presentation/ui/settings.rs` | Three rows, the bat's picture under them |
| Saved settings | `src/platform/persistence.rs` | Version 9 |

The rules (`src/game/`) never see a figure. Nothing in this spec goes into them, so FR-009 and SC-001 hold by design.

## R1. Rounded parts on today's joints (FR-001 to FR-003, FR-010, FR-011)

**Decision**: Keep the joints, poses and motion exactly as they are, and change only what hangs on each joint. Every part is made in
code from a short list of **rings**: a height, a half-width, and a depth to the front and to the back. A smooth skin is laid over
the rings, 20 sides round. This is the bat's idea (spec 012 R1) with ovals in place of circles. A part can join several shapes, each
moved and turned to its place, as the trial needed for ears, brims, the ear flap and shoes. A shape's end can be hollow, for a
mitt's pocket; the trial did not try that.

**No gap can open, in any pose**, because the parts that meet at a joint overlap in one of three ways:

- **Elbow and knee**: both parts are round there and both hold a ball around the joint's center. However it bends, the ball fills
  it.
- **Shoulder, hip and neck**: the part that moves holds the ball, and the body reaches into it. The ball's center does not move on
  the body, so the overlap is the same in every pose.
- **Waist and the batter's wrists**: neither turns around a shared ball, so the overlap is measured in every pose. In the trial it was at least 0.049 at
  the waist and 0.039 at the wrists, over 1,115 poses.

| Joint | Ball's radius | Parts that meet |
|---|---|---|
| Elbow | 0.043 | Upper arm and forearm, both with the ball |
| Knee | 0.066 | Thigh and shin, both with the ball |
| Shoulder | 0.076 | Sleeve with the ball; the jersey reaches in |
| Hip | 0.092 | Thigh with the ball; the seat reaches round it |
| Neck | 0.05 | Neck with the ball; the jersey's collar reaches round it |
| Waist | none | The jersey's round bottom, in the belt and the seat |
| Batter's wrist | none | The glove's cuff on the forearm, in the fist on the bat |

At the elbow and the knee the two balls differ by about a millimeter in size. In the first trial they were equal, and the elbow
flickered between them.

**The hands belong to the bat, not to the arms.** The batter's two fists are made as rings round the handle and hang on the bat's
joint, where today's hands already are to the last digit. So they stay closed round the handle at every angle, and the wrist, a
ball, meets them. The pitcher's and the catcher's hands stay on the forearm.

**Tried**: all three bodies, in 15 key poses, most from two sides: the stance, the load, contact at the middle, the earliest and the
latest moment, the finish, six moments of the windup, and the crouch to standing. All read as people, with no gap. In the browser,
the plate view, the side view and the left-hander look right too.

**Left to tune while building**: the first trial's shoulders stood off from the body like pads. A wider yoke helped, but the arms
still look a little separate when they hang down.

**Alternatives considered**:
- One skin that bends over the bones: smoother at the elbow, but it needs a graphics program the game does not use, bone weights for
  every point, and more code to explain. Not needed at this size on the screen.
- Models made in Blender: a loader and a download the game does not have, and every pose to fit again. The owner chose against it.
- Bevy's own capsules: round, but the same width all along, so there is no calf, wrist, chest or waist.

## R2. Things with a left and a right (FR-005, FR-015)

A left-hander is drawn with the same meshes, so each has to be its own mirror image. The helmet's single ear flap is not, and
neither is a glove with a thumb. The trial showed it: the left-handed batter's flap was on the wrong ear.

**Decision**: A part that has a side is made twice, as itself and reflected, when the game loads. The figure's hand picks which one
is drawn, when the round's hands are set. Everything else stays its own mirror image. The test that checks mirrors now accepts
either.

**Alternative**: two ear flaps, as in youth leagues. Simple, but the spec asks for the flap that faces the pitcher.

## R3. The batter covers less than today (FR-012, SC-003)

**Measured** in the trial, over every waiting and loading pose, with the drawn points themselves:

| Camera | By the zone, today | Trial | To the nearest strike, today | Trial | To the nearest pitch off the plate, today | Trial |
|---|---|---|---|---|---|---|
| High | 2.01 | 2.25 | 1.59 | 1.83 | 1.05 | 1.29 |
| Middle | 2.05 | 2.29 | 1.60 | 1.83 | 1.06 | 1.28 |
| Low | 2.07 | 2.32 | 1.60 | 1.82 | 1.07 | 1.28 |

These are clear spaces, in widths of the ball: more is better, so the new batter hides less of the zone and of every pitch at every
height. Limbs are thinner than the boxes, so the batter is slimmer nearly everywhere. The one place outside today's outline is the
front shoulder, by under 4 pixels at 1280x720, and the spaces above count it.

**Decision**: spec 009's tests measure the drawn parts themselves (the outline round each part's points), not boxes. v0.6.0's batter
stays in the test code as it was drawn, so a test can compare the two: its blocks, and its round bat, not the bigger boxes that the
bat is measured by. The table above was measured again that way, and no number changed.

**The bat and the helmet** (FR-014): at their nearest, the bat's surface clears the helmet by 0.051 while waiting or loading, and
the head by 0.025 at the finish of a miss. The bat is 0.11 across at its widest. A test keeps both above zero.

## R4. Color and shine (FR-005 to FR-007, FR-017 to FR-020)

**Decision**: Plain colors, with the shine that spec 012 found (`reflectance`) kept low so that nothing turns pale.

| What | Roughness | Reflectance | Looks like |
|---|---|---|---|
| Jersey, socks, cap | 0.85 | 0.15 | Cloth |
| Pants | 0.9 | 0.15 | Cloth |
| Skin | 0.7 | 0.2 | Skin |
| Helmet | 0.25 | 0.5 | Hard and shiny: it tells the batter from the capped pitcher at a glance |
| Batting gloves, off-white | 0.7 | 0.2 | Stand out from the black grip and every wood |
| Shoes, belt | 0.7 | 0.2 | Dark leather |
| Glove, mitt | 0.8 | 0.2 | Brown leather |
| Catcher's mask, chest protector, shin guards | 0.6 | 0.2 | Dark gear, in the shoes' color, clear of a red or a blue jersey |

**Team colors**: Blue and Red are today's two. Green, Purple, Orange and Black were tried on the small picture with five skin tones,
and all thirty can be told apart. On the field, green against the grass and black against the dark backdrop are the ones to check in
the playtest.

**The other team** wears red, or today's blue when the batter is in red (FR-020): the pitcher's cap, jersey and socks, and the
catcher's helmet, jersey and socks. The catcher's helmet is the batter's kind of shell. The rest of the gear stays dark, for both
colors.

## R5. Nothing to build at the first pitch (FR-024, SC-010)

**Decision**: Every mesh and every material, all six teams and five skins included, is made with the figures while the game loads. A
change of color only points the drawn parts at another material that is already there.

The new meshes carry the same three attributes and index type as the boxes and the bat, and use the same kind of plain material, so
they draw with a graphics program already in use (spec 010 R8, spec 012 R3). The layout test covers them too.

**Size**: the trial's game file is 6,948 bytes bigger than v0.6.0's. The batter has 25 parts and about 6,200 points, against 18
parts and about 1,500 today. The frame rate is measured on the owner's PC after the batter alone and again at the end, as for
v0.6.0.

## R6. The Customization tab fits (FR-021, FR-023, SC-011)

**Measured** in the trial, with Team color and Skin tone added, and a square place for the batter's picture beside the bat's: every
screen of the fit list, theme and interface size, with the aluminum bat's three rows. **Every one of the 108 layouts passes.** The
bat's picture keeps its size, so the lip still shows.

| Screen | The largest square that fits (node pixels) |
|---|---|
| Large interface: PC and tablet windows from 1024x640 up | 80 to 96 |
| Large interface: 740x360 and 863x360 phones, 960x540 | 96 to 112 |
| Medium and Small interface, every screen | 128 or more |

**Decision**: the batter's picture is **80 node pixels** square, on every screen. That is 51 to 72 pixels on phones, 80 at 1280x720
and 144 at 1920x1080 Large. On a compact screen the bat's three rows are on the left, and Team color and Skin tone on the right.

## R7. The batter's picture (FR-021)

**Decision**: The game draws it itself, dot by dot, from the same parts and colors as the batter: helmet, head, neck, shoulders and
sleeves, seen from the front and a little to the side, with the ear flap showing. It is 240 dots square, so that it is sharp on
phones' fine screens, and it is drawn again only when a pick or the hand changes.

The bat's picture is worked out from its widths. A head is not a turned shape, so this one fills triangles and keeps the nearest,
about 40 lines. The trial drew all thirty of them, much finer than needed, in under a third of a second together, natively. The
first picture is drawn behind the loading screen. A later one is drawn at the change, so the browser test times the first change too
(SC-010).

**Seen in the trial**: at 80 dots every team color and skin tone reads at once. The black jersey is lost on the dark panel, so this
picture gets the bat's thin lighter edge. The face needs light from the front, not the field's light from above and behind.

**Alternative considered**: a second camera on the real batter: an extra view to get ready and draw, for a still picture.

## R8. Storage and applying (FR-021, FR-022)

**Decision**: `derby.settings` goes to **version 10** with two fields, the team color and the skin tone. Versions 1 to 9 are read as
today and give the defaults. An unknown value is that field's default. Spec 010's deferred "After a hit" setting takes the next free
version.

The colors come from the settings, not from the round, like the bat's, so a change shows as soon as play resumes. The batter's hand
still waits for the next round, as in spec 011; the picture shows the picked hand.

## R9. Proving it

| Criterion | How |
|---|---|
| SC-001 | Every rule test and recorded value passes unedited. No file in `src/game/` changes |
| SC-002 | A test of each joint's rule (R1), over every pose where the pose matters; the sheet of poses, looked at |
| SC-003 | Spec 009's gap and pitch tests on the drawn parts, and a comparison with v0.6.0's boxes |
| SC-004 | The existing contact, release and catch tests, whose numbers do not change |
| SC-005 to SC-007 | The owner: a side-by-side picture first, then the playtests |
| SC-008, SC-011 | Playwright by keyboard, mouse and touch; the fit test |
| SC-009, SC-010 | The release gates as for v0.6.0, with the frame rate also taken after the batter alone; the first-pitch check, with a pick changed first, and the first change itself |

**A sheet of poses**: the trial drew the real parts in every key pose without a browser, in a second. A small version of it is kept
as a test that is run by hand, so a shape can be tuned without a five-minute build.
