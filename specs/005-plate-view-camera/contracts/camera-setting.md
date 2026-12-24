# Contract: Camera Setting and the C Key

Extends spec 002's [settings-storage contract](../../002-unified-game-ui/contracts/settings-storage.md)
and its settings panel and shortcut map. Decisions in [research.md](../research.md) R9.

> **Changed by spec 009**: the Camera row now steps through four choices (Plate, high; Plate, middle; Plate, low; Side view),
> H steps the height, and settings are stored as version 6 with `camera_height`. C is unchanged. See [camera-height.md](../../009-plate-view-clarity/contracts/camera-height.md).

> **Changed by spec 014**: while waiting and during a pitch the side view shows 1.35 times as much as before, so that the bigger
> infield fits. See [hit-view.md](../../014-field-scale/contracts/hit-view.md).

## Version 3 value (written)

```json
{
  "schema_version": 3,
  "sound_enabled": true,
  "reduced_motion": null,
  "theme": "ballpark",
  "volume_percent": 50,
  "ui_size": "medium",
  "camera_shake": true,
  "timing_meter": true,
  "camera_view": "plate"
}
```

## Reading rules

| Stored value | Result |
|--------------|--------|
| Missing key, storage unavailable, or unparseable JSON | All defaults (unchanged) |
| `schema_version` 1 | As spec 002; `camera_view` is `plate` |
| `schema_version` 2 | Every spec 002 field as stored; `camera_view` is `plate` (FR-013) |
| `schema_version` 3 | Use each field; any single invalid field falls back to its own default |
| `schema_version` > 3 or 0 | All defaults (never guess at a future format) |
| `camera_view` not `plate` or `side` | `plate` |

Writing always produces version 3 with every field present, on any change, as before. The web shell
still reads only `theme` and is unchanged.

## Settings row

| Row | Kind | Values | Text |
|-----|------|--------|------|
| Camera | stepper (wraps) | Plate view, Side view | "Camera: Plate view" / "Camera: Side view" |

- Placed directly before "Camera shake", so the order is Theme, Volume, Interface size, Reduced motion,
  Camera, Camera shake, Timing meter.
- Left and Right both flip the value (two values); the change applies at once and is saved (FR-012).
- Restore defaults sets it to Plate view.
- Opening Settings from the pause menu and changing it leaves the round's state, pitch number, score,
  and rule clock unchanged (US3 scenario 5).

## The C key

| Screen | C does |
|--------|--------|
| Title, Settings, In round, Paused, Results | `ToggleCamera`: flips `camera_view` and saves settings |
| Loading, Load failure | Nothing |

- C is never a swing and never a load: the swing stays Space and the primary click, the load Shift and
  the secondary button (FR-012a).
- Pressing C during the windup, the pitch, or while the load is held changes only the view; the pitch,
  the load gauge, and any swing are unchanged.
- The title and pause screens' controls lists gain the line `C` - `Camera view`, after `V` - `Reduced
  motion`.

## Tests

- Round trip of `camera_view` in both values; version 2 value from spec 002 loads with every field kept
  and `camera_view` `plate`; version 1 as before; invalid `camera_view`; version 4 gives defaults.
- Row text for both values; the stepper flips both ways; Restore defaults.
- The C key maps to `ToggleCamera` on exactly the screens above and nowhere else; it is not a swing in
  round (a C press during a pitch records no swing).
- The controls lists include the C line.
- Changing the camera from Settings while paused leaves the round state, pitch number, score, and rule
  clock unchanged.
