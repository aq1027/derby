# Contract: Touch UI

**Covers**: FR-003c, FR-003d, FR-007–FR-011, FR-008a, FR-013–FR-015, FR-017, FR-018; US1, US3, US4.
Data types in [data-model.md](../data-model.md).

## Input mode

| Device | `touch_primary` | Touch UI shown |
|--------|-----------------|----------------|
| Phone or tablet (coarse pointer, no hover) | true | from the start |
| Touchscreen laptop, iPad with a trackpad | false | after the first touch of the visit |
| Keyboard-and-mouse computer, native build | false | never (no touches) |

"Touch UI" is everything below except the compact layout, which follows window height only.

## Pause control

- Top-right corner of the HUD, inside the HUD padding, during the in-round screen only.
- At least 44×44 logical pixels; two vertical bars drawn as nodes in the theme's surface text color on a
  `Surface` panel; uses the theme's radius, border and focus ring.
- Fires `UiAction::Pause` on a touch or click press (the same dispatcher as Esc).
- Carries `TouchControl`, so a touch starting on it never loads or swings.
- Not a keyboard focus stop (Esc already pauses).

## Zone labels

- Captions "Load" and "Swing" (sides follow `TouchZones`), centred horizontally in each half, at the
  height of the load gauge row's lower edge, in the muted text tone at 60% opacity.
- Visibility follows the table in the data model: shown for pitches 1–3, fading over 0.5 s from the 4th
  pitch's Ready, hidden at once with reduced motion, hidden outside a round.
- Never drawn over the batter, pitcher or the pitch's path at any supported phone, tablet or desktop
  size (checked at the quickstart layout sizes).

## Touch wording

> **Changed by spec 011**: the title and pause lists now read action then key or touch, for example `Swing` · `Right side`. The
> words are the same (spec 011 [spec.md](../../011-handedness/spec.md) FR-017).

| Place | Keyboard and mouse (unchanged) | Touch UI (LeftLoads; sides swap for RightLoads) |
|-------|-------------------------------|-------------------------------------------------|
| Controls reminder | `Space or click: swing  \|  Esc: pause` | `Left: load  \|  Right: swing  \|  Pause: top right` |
| Title list | as spec 005 | `Right side` Swing · `Hold left side` Load · `Start` Start · `Settings` Sound, motion, camera, zones |
| Pause list | as spec 005 | `Right side` Swing · `Hold left side` Load · `Resume` Resume · `Restart` Restart · `Settings` Sound, motion, camera, zones |

On a touchscreen laptop, once touch UI shows, the touch wording replaces the key wording for the rest of
the visit; the keys keep working.

## Minimum touch size

While touch UI shows: every `UiButton` (menu buttons, stepper arrows, toggles, the pause control) has
a minimum width and height of 44 logical pixels, applied as `44 / UiScale` node pixels, and buttons in
the same row or column are at least 8 logical pixels apart. Desktop sizes are unchanged when touch UI is
off.

## Touch zones row and settings version 4

> **Changed by spec 011**: Touch zones is the last row of the General tab. See [settings-rows.md](../../011-handedness/contracts/settings-rows.md).

| Item | Rule |
|------|------|
| Label / values | "Touch zones": "Left loads" / "Right loads" |
| Position | last row of Settings |
| Control | stepper; either arrow (or Left/Right with focus) flips it |
| Shown | only while touch UI shows (`Display::None` and no focus stop otherwise) |
| Saved | at once, as `touch_zones` in `derby.settings` version 4 |
| Restore defaults | "Left loads" |
| Applies | to classification from the next touch; a paused round uses it on resume |

Migration: versions 1, 2 and 3 load with `touch_zones = "left_loads"` and every other field kept.

## Unmute through Volume (FR-008a)

| Touch UI | Sound muted (`sound_enabled = false`) and Volume raised in Settings | Result |
|----------|----------------------------------------------------------------------|--------|
| shown | step up (arrow, Right key, or tap) | `sound_enabled = true` at the new `volume_percent`; row shows the percentage |
| shown | step down | stays muted (only raising unmutes) |
| not shown | either step | exactly as spec 005: `volume_percent` changes, sound stays muted |

## Rotate overlay

| Situation | Behaviour |
|-----------|-----------|
| `touch_primary`, window taller than wide | full-screen panel: heading "Rotate your device", one line "Derby plays in landscape."; covers every screen; touch, mouse and keyboard input do nothing |
| Entering portrait during a round | one `SuspendRequested`: the round pauses and any load ends |
| Back to landscape | overlay hidden; the screen underneath shows (the pause menu if a round was suspended) |
| Opening the game in portrait | overlay from the first frame |
| Desktop window of any shape | never shown |

## Compact layout (window height < 540 logical pixels)

> **Changed by spec 011**: Settings is in tabs, and its two columns hold only the shown tab's rows. Focus goes through the three
> tabs before the rows. See [settings-rows.md](../../011-handedness/contracts/settings-rows.md).

| Screen | Normal (unchanged) | Compact |
|--------|--------------------|---------|
| Settings | one column of rows beside a preview panel | rows in two columns (first half, second half, in order); no preview; Back and Restore defaults in one row |
| Results | one table of 10 swings | unchanged: one full-width table; the results area scrolls (see note) |
| Title | buttons above the controls list | buttons and controls list side by side |
| Paused | buttons above the controls list | buttons and controls list side by side |
| HUD | unchanged | unchanged (plus touch UI when shown) |

**Note (after release):** Results first shipped as two tables side by side (swings 1–5 and 6–10).
Playwright at 863x360 showed the half-width columns were too narrow: the headers ran into each other
("Timing" into "Hit", "Direction" into "Load") and cells wrapped. The column widths were sized for a
960-wide table (spec 003), so Results now keeps its one full-width table and scrolls.

Keyboard focus order in compact layout follows reading order (left column top to bottom, then right).

## Fit checks (quickstart)

At 740x360, 844x390 and 1024x768 (touch UI on) and at 960x540 and 1280x720 (touch UI off), at every
interface size and theme: every screen's content is visible without overlap or clipping, every touch
target is at least 44×44 logical pixels, and the scoreboard, reminder, gauge, pause control and zone
labels stay clear of the plate, both boxes, the batter, the pitcher and the pitch.

## Tests

- Input mode: the three device rows; `touch_seen` turns on at the first touch and stays on.
- Controls reminder and lists: key wording without touch UI (byte-for-byte as spec 005), touch wording
  with it, sides swapped for `RightLoads`.
- Pause control: present only with touch UI on the in-round screen; fires Pause; marked `TouchControl`.
- Zone labels: visibility per pitch number, reduced motion, outside a round.
- Minimum size applied only with touch UI, scaled by `UiScale`.
- Settings version 4: round trip; migration from 1–3; Restore defaults; the row hidden and out of the
  focus order without touch UI; flips both ways with it.
- Unmute through Volume: each row of its table, including no change with touch UI off.
- Rotate overlay: shown only for touch-primary portrait; suspend sent once on entering portrait mid-round;
  input ignored while shown.
- Compact layout: chosen below 540 only; desktop sizes 960x540 and up never compact.
