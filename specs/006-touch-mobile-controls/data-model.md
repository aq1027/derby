# Data Model: Touch and Mobile Controls

**Feature**: [spec.md](spec.md) | **Plan**: [plan.md](plan.md)

Everything here is presentation or platform state. No rule types in `src/game/` change.

## TouchZones (saved setting)

Which half of the screen loads. Part of `PlayerSettings`.

| Value | Serialized | Load zone | Swing zone | Shown as |
|-------|------------|-----------|------------|----------|
| `LeftLoads` (default) | `"left_loads"` | left half | right half | "Left loads" |
| `RightLoads` | `"right_loads"` | right half | left half | "Right loads" |

- `next()` flips the value (either Settings arrow flips it, like Camera).
- Unknown strings load as `LeftLoads`.

## PlayerSettings, version 4

Version 3 plus one field. Saving and change detection are unchanged.

| Field | Type | Default | Notes |
|-------|------|---------|-------|
| `schema_version` | u32 | 4 | was 3 |
| `touch_zones` | `TouchZones` | `LeftLoads` | new; versions 1–3 load with the default |
| (all version 3 fields) | | | unchanged |

Volume step rule: while touch UI shows, stepping Volume up with `sound_enabled = false` also sets
`sound_enabled = true` (FR-008a); with touch UI off the step is unchanged from spec 005.

Validation: a missing or unreadable `touch_zones` takes the default without discarding the other
fields, the same rule earlier versions follow for new fields.

## InputMode (resource, not saved)

Decides whether touch-only UI is shown.

| Field | Type | Set by |
|-------|------|--------|
| `touch_primary` | bool | `platform/device.rs` at startup: `(hover: none) and (pointer: coarse)`; false on native |
| `touch_seen` | bool | the first touch of the visit; never turns off |

- `touch_controls()` = `touch_primary || touch_seen`.
- `portrait(window)` = `touch_primary && window.height() > window.width()`.
- An iPad with a trackpad reports a fine pointer, so `touch_primary` is false there (accepted limit).

## TouchClass

Fixed for a touch's whole life, from its start position.

| Value | When |
|-------|------|
| `Control` | started inside a visible in-round touch control (`TouchControl` marker, the pause control) |
| `Load` | started in the load zone (per `TouchZones`), not on a control |
| `Swing` | started in the swing zone, not on a control |

The zone line is `x = window.width() / 2`. A touch exactly on the line counts as the swing zone.
Touches are only classified as Load or Swing while touch controls show and the rotate overlay is not
up; otherwise they are `Control` (ignored by gameplay).

## TouchGestures (resource)

The pure state machine of [contracts/touch-input.md](contracts/touch-input.md).

| Field | Type | Meaning |
|-------|------|---------|
| `classes` | map touch id → `TouchClass` | every touch still down |

Per frame it takes a `TouchFrame` and returns `TouchSignals`:

| Input: `TouchFrame` | Meaning |
|---------------------|---------|
| `started` | list of (id, start position, on_control) for touches that began this frame |
| `ended` | ids released this frame |
| `canceled` | ids canceled this frame |

| Output: `TouchSignals` | Meaning |
|------------------------|---------|
| `load_just_pressed` | a `Load` touch started this frame |
| `load_held` | any `Load` touch is down after this frame |
| `swing_pressed` | a `Swing` touch started this frame |

Ended and canceled touches are removed. A canceled touch never produces a swing.

## Compact layout (derived)

`compact(window)` = `window.height() < 540.0` (logical pixels). Supported desktop windows start at
540, so desktop layouts never change. Drives the Settings, Results, Title and Paused arrangements in
[contracts/touch-ui.md](contracts/touch-ui.md).

## Rotate overlay (derived)

Shown while `InputMode::portrait(window)`. Entering portrait sends `SuspendRequested` once; the overlay
swallows touch, mouse and keyboard input while shown.

## Zone label visibility (derived)

| Round moment | Labels |
|--------------|--------|
| Ready or pitch in flight, pitches 1–3 | shown (faint) |
| From the 4th pitch's Ready | fade out over 0.5 s (hidden at once with reduced motion) |
| Title, Paused, Results, Settings, rotate overlay | hidden |
| Touch controls not shown | hidden |
