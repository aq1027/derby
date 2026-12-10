# Contract: Settings Storage

Local storage key `derby.settings` (unchanged from spec 001). The local best key `derby.record` and its
format are unchanged.

## Version 2 value (written)

```json
{
  "schema_version": 2,
  "sound_enabled": true,
  "reduced_motion": null,
  "theme": "ballpark",
  "volume_percent": 50,
  "ui_size": "medium",
  "camera_shake": true,
  "timing_meter": true
}
```

## Reading rules

| Stored value | Result |
|--------------|--------|
| Missing key or storage unavailable | All defaults; play continues; writes are attempted and failures ignored |
| Unparseable JSON | All defaults |
| `schema_version` 1 (spec 001) | Keep `sound_enabled` and `reduced_motion`; every new field at its default |
| `schema_version` 2 | Use each field; any single invalid field falls back to its own default |
| `schema_version` > 2 or 0 | All defaults (never guess at a future format) |
| `theme` not one of `ballpark`, `broadcast`, `minimal`, `arcade` | `ballpark` |
| `ui_size` not one of `small`, `medium`, `large` | `medium` |
| `volume_percent` not a multiple of 10 or > 100 | Round to nearest 10, clamp to 0-100 |

Writing always produces version 2 with every field present, and happens on any change (not on first
load), as in spec 001.

## Web shell read

`web/index.html` runs before the game loads and reads only `theme` from the same value to pick
`data-theme` for the loading and failure page. Any error or unknown value uses `ballpark`. The shell
never writes settings.

## Tests

- Round-trip of every field.
- Version 1 value from spec 001 (`{"schema_version":1,"sound_enabled":false,"reduced_motion":true}`)
  loads as muted, reduced motion on, other fields default.
- Each invalid-field case above.
- Future version and malformed JSON fall back to defaults.
