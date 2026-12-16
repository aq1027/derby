# Contract: Camera Height

Extends spec 005's [plate-view.md](../../005-plate-view-camera/contracts/plate-view.md) and
[camera-setting.md](../../005-plate-view-camera/contracts/camera-setting.md), and the storage part of spec 008's
[round-and-modes.md](../../008-pitch-variety/contracts/round-and-modes.md). Numbers in [data-model.md](../data-model.md).

## The view

- High is today's pitch shot, number for number, unless the owner picks a closer camera ([end-of-pitch.md](end-of-pitch.md)).
- The eye stays at x = 0 and z = −5.5, with a 38° view, at every height. The plate stays centered left to right.
- A hit's follow starts from the chosen height and the return ends there. The reduced-motion still view does not change.
- The path line after a pitch is built to face the chosen eye, and rebuilt when the height changes.

## Storage: version 6

Version 5's value plus `"camera_height": "high" | "middle" | "low"`.

| Stored value | Result |
|--------------|--------|
| Versions 1 to 5 | Every field as that version reads today; height `middle`, even if a stray `camera_height` is present |
| Version 6 | Each field; an invalid one falls back to its own default |
| Version 0 or above 6, or not readable | All defaults |

Writing always gives version 6 with every field. If saving fails, the height holds for the session.

## Settings: the Camera row

- Text: `Camera: Plate, high`, `Plate, middle`, `Plate, low`, `Side view`. It steps both ways and wraps.
- No row is added, and the order and focus stops do not change.
- A change shows at once and is saved. From pause, the round's state, swing count, score and clock do not change.
- Restore defaults gives Plate, middle.

## The H key

| Where | H does |
|-------|--------|
| Screens where C works, in the plate view | Steps High → Middle → Low → High and saves |
| The same screens, in the side view | Nothing |
| Loading, load failure | Nothing |

- H is never a swing or a load. Pressed during a windup, pitch, load or hit, it changes only the picture.
- The title and pause lists gain `H` - `Camera height` after `C` - `Camera view`.
- C flips the view and leaves the height alone. V, M, R and the rest do what they do today.

## Rules the tests enforce

Spec 005's plate view checks run at each height:

- Framing: the plate, both boxes, the windup, every batter pose and every pitch until it crosses the plate are in view at
  960x540, 1280x720, 1920x1080, 2560x1440 and the phone sizes, and clear of the callout and the meter in every theme and
  size. Batter poses on late swings are checked against the screen's edge, without the margin (research R4).
- Past the plate, the middle pitch is in view to the deepest contact. The lowest pitches of Medium and Hard are not at High,
  in 16:9 and wider windows, and never were. Middle and Low never show less of them than High, and Low always shows some of
  the ball (research R4, found while building).
- The scoreboard and the pause button do not cover the waiting or loading batter. One accepted case: in Arcade at Large the
  scoreboard covers up to 2% of the batter. Measured: up to 0.2% at 740x360, and up to 1% at 960x540 and the larger 16:9 sizes
  while it reads `Swing 10 of 10`. It is left to the phone interface spec.
- The ball is not hidden by the batter, bat or pitcher once it leaves the hand.
- Follow, framing of the ball, smoothness and return: 200 seeds, every contact step, 16:9 and 4:3, within the existing
  limits. High's follow poses equal today's.
- The zone box, ring and path line match the pitch at each height.

New checks:

- A low strike ends at the catcher's depth at least 10% less far below the zone at Middle than at High, and at least 20% less
  at Low. Over all low strikes the average is at least 14% and 30% (SC-004).
- Storage round trips, a v0.2.0 version 5 value with every field kept, and each fallback above.
- The row's four texts, both directions, wrapping, and C after Side view.
- H on every screen in both views; H during a pitch records no swing and no load.
- The title and pause menus fit at 960x540 in every theme and size with the extra line.
