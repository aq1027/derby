# Data Model: Clearer Pitches from the Plate View

No type in `src/game/` changes. Units: scene units, rule steps at 120 per second, degrees.

## CameraHeight (settings, new; `src/platform/persistence.rs`)

`High` | `Middle` (default) | `Low`.

| Height | Stored as | Shown as | Eye | Look at | Rise steps |
|--------|-----------|----------|-----|---------|------------|
| `High` | `high` | Plate, high | (0, 1.80, −5.5) | (0, 0.50, 5) | 50 |
| `Middle` | `middle` | Plate, middle | (0, 1.45, −5.5) | (0, 0.90, 5) | 53 |
| `Low` | `low` | Plate, low | (0, 1.10, −5.5) | (0, 1.20, 5) | 56 |

The stored name and the order live with the setting. The eye, aim and rise live in `plate_view.rs`, and the rise is worked
out from the eye (research R6). `High` uses today's numbers exactly.

`next()`: High → Middle → Low → High, for the H key.

## PlayerSettings (revised)

| Field | Change |
|-------|--------|
| `schema_version` | 6 |
| `camera_height` | New. Versions 1 to 5, and any unknown value, give `Middle` |

`camera_view` is unchanged. The Camera row shows both fields as one choice, in this order, wrapping:

| Choice | `camera_view` | `camera_height` |
|--------|---------------|-----------------|
| Plate, high | `plate` | `high` |
| Plate, middle | `plate` | `middle` |
| Plate, low | `plate` | `low` |
| Side view | `side` | left as it was |

Stepping from Side view goes to Plate, high (next) or Plate, low (previous). C goes back to the height left behind.

## PlateViewInputs (presentation, revised; `src/presentation/plate_view.rs`)

Gains `height: CameraHeight`. `pitch_shot(height, aspect)`, the follow's start and the return all use it. `PITCH_EYE` and
`PITCH_LOOK_AT` give way to per-height values. The pose stays a pure function of its inputs, so changing the height in the
middle of a hit gives the new pose for that step at once.

## ReviewPath (presentation, revised; `src/presentation/pitch_view.rs`)

`built_for` also records the height, so the path line is rebuilt when it changes.

## Batter (presentation, revised; `src/presentation/figures.rs`)

| Constant | Today | New |
|----------|-------|-----|
| `BATTER_SPINE_OFF_PITCH_LINE` | 0.80 | 1.03 |
| `NATURAL_STRIDE_MAX` | 0.17 | 0.22 |
| `BAT_SWEEP_REACH` | 1.35 | replaced by `sweep_reach(y)` (research R2) |

`LEAN_OUT_MAX`, `LEAN_IN_MAX`, `MAX_BAT_ANGLE` and the bat stay the same.

## Field (presentation, revised; `src/presentation/stadium.rs`)

| Constant | Today | New |
|----------|-------|-----|
| `BATTERS_BOX_CENTER` | (0.85, 0, −0.2) | (1.085, 0, −0.2) |
| `BATTERS_BOX_SIZE` | 0.8 × 1.3 | 1.27 × 1.91 |
| `HOME_DIRT_RADIUS` | 1.7 | 2.2 |

## Unhit ball (presentation, revised)

`PLATE_VIEW_BALL_EXIT_DEPTH`: −5.0 becomes `CATCHER_GLOVE_DEPTH` (−2.75).

| State | Drawn in the plate view |
|-------|-------------------------|
| Release to the glove | Yes, full strength |
| At the glove, until the next pre-pitch pause | No |
| Hit | The flight, as today |

## Camera distance

Not stored and not a setting. Only if the owner picks a closer one does the eye's depth and the angle of view change, for
all three heights (research R9).
