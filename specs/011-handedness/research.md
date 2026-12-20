# Research: Handedness

Read from the code at `origin/main` (v0.4.0) on 2026-12-18. The Settings fit was tried in a throwaway copy outside the repository,
with its own build folder.

## What has a side today

| Thing | Where | Today (right-handed pitcher, right-handed batter) |
|---|---|---|
| Pitch target and break | `src/game/pitching.rs` `Location::target`, `PitchType::bend` | +X is the right-handed batter's side. Two-seam and changeup run to +X, slider to −X |
| When the ideal swing is | `Location::ideal_shift` | Sooner for `u > 0`, the inside to a right-hander |
| Where Hard misses | `pitching.rs` miss sides | Inside (+X) for the two-seam, away (−X) for the slider, in the pitcher's terms |
| Pull side of a hit | `src/game/hitting.rs` `spray_deg`, `location_spray_deg` | Positive spray is left field (+X); inside pitches pulled more |
| Curve of a hit | `hitting.rs` `spin_rpm` | Sidespin signed by the spray, plus a random part |
| Field zone in the result | `FieldZone::from_spray_deg` | From the world landing; positive is left |
| Release point | `src/game/pitch.rs` `PITCH_RELEASE_POSITION` | On the pitch line, x = 0. The pitcher's figure is placed so its hand is there |
| Batter's boxes | `src/presentation/stadium.rs` | Both boxes are drawn already |
| Batter's figure | `src/presentation/figures.rs` `BATTER_ANCHOR` | In the +X box; a compile-time check says "the batter is right-handed" |
| Pitcher's figure | `figures.rs` `RELEASE_HAND` | Throwing hand at figure-local x = −0.28, landing on x = 0 |
| The pitch's spin, as drawn | `src/app.rs` `pitch_spin_axis` | Slider spins about −Z |
| Plate, follow and reduced-motion views | `src/presentation/plate_view.rs` | All on the pitch line, x = 0 |
| Side view | `src/presentation/camera.rs` `CAMERA_POSITION` | x = −28, the first-base side, facing a right-hander's front |
| Fence and foul lines | `src/game/ball_flight.rs`, `hitting.rs` | Symmetric: one fence distance, fair to ±45° |

Everything else that draws the ball, its trail, its marker or the follow camera takes world positions from the rules, so it is
right for any hand as long as the rules give world positions.

## R1. Where the hands enter the rules (FR-002, FR-004, FR-005, FR-006, SC-001 to SC-003)

**Decision**: The rules take a **match-up** (batter's hand, pitcher's hand) and give **world positions**, as today:

- **The pitch** is built in the pitcher's terms, as today, then mirrored across the pitch line for a left-handed pitcher: the target's
  side and the break's side flip. A left-hander's pitch is the exact mirror of a right-hander's.
- **The hit** is worked out in the batter's terms, as today: the location's side is measured from the batter, so for a left-handed
  batter the world side is flipped before it is used. The resulting launch (its spray and its sidespin, random part included) is
  then mirrored for a left-handed batter. The ideal swing moment uses the same batter-side location.
- **Hard's choices** are made in the pitcher's terms and recorded that way, so it throws the same mix and misses to the side that
  suits each break for every match-up (FR-014).
- `Pitch::new` keeps its meaning, right-handed against right-handed, so every existing test and recorded value stays as it is. The
  match-up comes in through a second constructor.

**Rationale**: The rules already hand world positions to everything that draws. Putting the mirror in the rules keeps that true, so
the ball, trail, marker, follow camera, landing and field zone need no change, and the mirror is a pure, tested function (constitution
IV). Right against right goes through the same code with no flips, which is what SC-001 checks.

**Alternatives considered**:
- Mirror only in the drawing: every place that draws the ball, its marker, its trail and the follow camera would need the flip, and
  the field zone in the result would be wrong unless flipped too. Easy to miss one.
- A negative scale on the whole scene: Bevy 0.20 always culls back faces (`bevy_pbr` mesh pipeline, `cull_mode: Some(Face::Back)`);
  the sign of a mirrored model matrix is used only for tangents. Mirrored meshes would be drawn inside out.

## R2. Left-handed figures (FR-003, FR-006, FR-011)

**Decision**: Each figure is posed in its own right-handed terms, as today, from inputs mirrored into those terms, and the pose is
mirrored back out: the anchor and every joint's local transform are reflected across the pitch line (translation x negated, rotation
`(x, y, z, w)` → `(x, −y, −z, w)`). The held ball and the swing streak are mirrored with their figure. The batter follows the
batter's hand and the pitcher the pitcher's; when the hands differ, the figures are posed in two passes. The catcher does not change and is always posed from the real ball,
since its mitt reaches for the pitch. `meet_contact_step` in `src/app.rs`, which uses the batter's reach to decide when an early
swing meets the ball, takes the ball mirrored into the batter's terms too (found by analyze).

**Rationale**: Every part of every figure is a box (`figures.rs`, `Cuboid` meshes), which is its own mirror image, so reflecting the
transforms draws an exact left-hander with **the same meshes and materials**. Nothing new has to be prepared for the graphics card,
so the first pitch after a switch cannot pause for it (FR-011). The keyframes, the swing solver and every figure test keep working in
right-handed terms. The pitcher's throwing hand lands on x = 0, so the mirrored pitcher releases at the same point.

**Alternatives considered**:
- Left-handed keyframes: twice the poses to tune and keep in step.
- A negative scale on the figure: drawn inside out (R1), and it would give the mirrored parts a different pipeline to prepare.

## R3. The views (FR-007)

**Decision**: The side view's camera moves to the mirror of its spot, x = +28, for a left-handed batter, so it faces the batter's
front. The plate, follow and reduced-motion views sit on the pitch line and do not change. Both batter's boxes are already drawn.

## R4. The pitch's spin as drawn (FR-006)

**Decision**: For a left-handed pitcher the drawn spin axis is mirrored as a turning axis is: `(x, y, z)` → `(x, −y, −z)`. The
four-seam's backspin and the curveball's topspin keep their axis, and the slider spins the other way.

## R5. Settings with two more rows (FR-001, FR-012, SC-007)

**Decision**: Two stepper rows, **Batter** and **Pitcher**, each Right or Left, after Ball flight. At the Large interface size on
screens under 600 high, the rows close up a little more, so that eleven rows fit where nine do today.

**Measured** 2026-12-18 in the throwaway copy, with the two rows added and spec 010's fit test (every screen, theme, size and value):
**12 of 48 layouts overflow, all at Large**, every theme:

| Screen | Overflow | Rows per column |
|---|---|---|
| 960x540, keyboard and mouse | 9 px at the bottom (Timing meter) | 11, one column |
| 863x360, touch | 6 px (Ball flight's arrow) | 6 and 5 |
| 740x360, touch | 15 px (Ball flight's label) | 6 and 5 |
| 844x390, touch | fits | 6 and 5 |

Small and Medium fit everywhere. The three other Settings tests that failed list the rows' order and change on purpose.

**Rationale**: 15 px over six rows is under 3 px a row, which the gaps between rows can give without shrinking a touch button below 44
px. It keeps the owner's answer of two rows.

**Alternatives considered**:
- One "Match-up" row stepping through four values: fits as it is, but the owner chose two rows.
- Scrolling the panel: rows hidden below the edge on a phone, and a new kind of control.
- Pages or tabs in Settings: more to build and learn than the problem needs.

**Note**: spec 010's deferred "After a hit" row would make twelve. It will need the same check when it is built.

**Superseded in part** (2026-12-19, R9): this measured only spec 009's four screens. The rows ran off a tablet and a computer
window, so Settings moved to tabs, and the closer rows at Large were taken out.

## R6. One match-up per round (FR-009)

**Decision**: The round takes the match-up from the settings when it starts, as it takes the difficulty, and keeps it to the end.
While a round is paused, a row whose choice differs from the round's shows its value with "next round" after it.

## R7. Storage (FR-010)

**Decision**: `derby.settings` goes to version 8 with `batter_hand` and `pitcher_hand`, each `"right"` or `"left"`. A missing or
unknown value is right; older saves are read as today and both hands start right. Best scores are unchanged (FR-013).

**Note**: Spec 010's deferred User Story 3 had planned version 8 for its setting. It will take the next free version when built.

## R8. Proving the mirror (SC-001 to SC-004)

**Decision**:
- **SC-001**: every existing test passes unedited, the recorded camera hash of spec 009 included, and the sample rounds are
  unchanged.
- **SC-002 and SC-003**: rule tests compare each match-up with its mirror over the whole swing window, every location of every
  difficulty, loaded and not, and every pitch kind.
- **SC-004**: the freeze test of spec 010 gains a round started after switching both hands in Settings.

## R9. Settings in tabs (User Story 4, FR-012, FR-015, FR-016, SC-007, SC-009)

**Found** 2026-12-19, while writing US3's browser checks: with eleven rows, Settings ran off the bottom of the screen on the test
tablet and the test computer window. R5 had measured only spec 009's four screens. The interface scales with the window's height
(720 px is the reference), so the fit hardly depends on the screen's size; it depends on the interface size and touch. Measured
with spec 010's layout harness, lowest piece past the panel's edge, worst theme:

| Screen | v0.4.0 (nine rows) Medium / Large | With the two rows, Medium / Large |
|---|---|---|
| 1280x720, keyboard and mouse | fits / 21 px | 13 px (Back cut) / 155 px |
| 1920x1080, keyboard and mouse | fits / 32 px | 15 px / 237 px |
| 1024x640 tablet, touch | 27 px / 83 px | 140 px / 204 px |
| 1194x834 tablet, touch | fits / 103 px | 76 px / 260 px |

v0.4.0 already ran over at Large; the two rows made it far worse, and on a tablet Back could not be reached.

**Decision**: Three tabs at the top of Settings, under the heading: **General**, **Video**, **Audio** (owner, 2026-12-19). A tab is a
button: the shown tab is drawn as the primary (filled) button, the others as secondary buttons. Only the shown tab's rows are
displayed; the others are `Display::None`, so they are not focus stops, as Touch zones is without touch today. The tab shown is kept
for the visit in the Settings overlay, beside the row focus it already keeps, and is not saved. The compact two columns split the
shown tab's rows (first half, rounded up, on the left). The preview, Back and Restore defaults stay where they are.

**Measured** 2026-12-19 in a throwaway copy, with a three-button line under the heading and only one tab's rows shown, on the fit
list (spec 009's four screens, 1280x720, 1366x768, 1920x1080, and the 1024x640 and 1194x834 tablets), every theme and size: **every
tab fits every layout**. Room under the lowest button at Large:

| Screen | With R5's closer rows at Large | Without them |
|---|---|---|
| 960x540 | 15 px | 35 px |
| Phones (844x390, 863x360, 740x360) | 5 to 6 px | 8 to 9 px |
| 1280x720 / 1366x768 / 1920x1080 | 43 / 47 / 67 px | the same |
| 1024x640 / 1194x834 tablets | 38 / 52 px | the same |

So R5's exceptions at Large under 600 high (closer panel and rows, no volume bar, a 48 px top line) are taken out: tabs fit with
more room without them, and the code is simpler.

**Found while building** (2026-12-19, T035): the probe above measured only the room under the buttons, not whether pieces cover
one another or stay inside the panel side to side. Spec 010's fit test, run over the fit list and every tab (T033), found two
more, both fixed:

- **740x360 at Large, Video tab**: the right column's two long labels (Camera shake, Reduced motion) left the left column's Theme
  stepper 199 px where it needs 212, so its ▶ covered the Camera shake label by 13 px. On a compact screen the control columns now
  never get less than their narrowest (`fr` tracks, whose least is the content's), and a label may wrap at a word break instead:
  there Reduced motion takes two lines. The 844 and 863 px phones look as before.
- **1194x834 at Large**: General's and Video's rows leave the preview 140 to 168 node pixels where its widest line (EARLY Ideal
  LATE) needs about 190, so it ran 16 to 66 px past the panel in every theme. This was so before the tabs too (all the rows were as
  wide), but the tablet was on no fit list. The preview now shows only where the rows leave it at least 200 node pixels, read from
  the last layout (the rows' width does not depend on the preview). On the fit list that hides it only on the 1194x834 tablet at
  Large, on the General and Video tabs; everywhere else it shows as before, with at least 229.
- **The preview on every tab** (owner, after the first build): it took room on General and Audio, where nothing it shows can
  change. It now shows only on Video, which holds Theme and Interface size; on the other tabs, and wherever it does not fit, the
  rows sit in the middle of the panel instead of against its left edge. The room rule above still holds on Video.

**Rationale**: At most five rows per tab fit every screen at every size with room to spare, and a later setting goes into its tab
or a new one. No new kind of control: a tab is the game's own button, by keyboard, mouse and touch, with the focus rules it already
has.

**Alternatives considered**:
- One column that scrolls: the owner's other idea. Needs wheel, touch drag and keeping the focused row in view, none of which the
  game has; and rows hidden below the edge.
- Two columns wherever one does not fit: would need scrolling too once more settings come.
- Closer rows only: fixes the computer at Medium, not the tablet or Large.

**Tests change on purpose**: Settings tests that reach a row pick its tab first, and the focus-order lists become the tabbed order
(the tabs, the shown tab's rows, Back, Restore defaults). The compact split test splits each tab. No number in a test changes.
