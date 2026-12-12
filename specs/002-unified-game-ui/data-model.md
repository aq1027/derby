# Data Model: Unified Game UI

**Feature**: [spec.md](spec.md) | **Plan**: [plan.md](plan.md) | **Date**: 2026-12-10

No rule-owned entity from spec 001 (`Round`, `Pitch`, `SwingResult`, `LocalRecord`) changes shape or
behavior. Everything below is presentation or settings data.

## ThemeId

| Value | Display name | Default |
|-------|--------------|---------|
| `Ballpark` | Ballpark Scoreboard | yes |
| `Broadcast` | TV Broadcast | |
| `Minimal` | Clean Minimal | |
| `Arcade` | Retro Arcade | |

- Serialized as the lowercase strings `ballpark`, `broadcast`, `minimal`, `arcade`.
- `ThemeId::ALL` gives the stepper order; Left/Right wrap around.

## Theme (token set)

Compile-time value returned by `Theme::get(ThemeId)`. Required fields are listed in
[contracts/theme-tokens.md](contracts/theme-tokens.md).

| Group | Fields |
|-------|--------|
| `palette` | `backdrop_dim`, `surface`, `surface_raised`, `surface_text`, `muted_text`, `accent`, `accent_text`, `focus_ring`, `danger`, `timing: TimingColors` |
| `timing` | `early`, `ideal`, `late`, `foul`, `miss`, `home_run` |
| `type` | `heading_font`, `body_font`, `numeral_font` (each a `FontFace` enum value, not a handle), `sizes: TypeScale { display, heading, title, body, caption }` |
| `space` | `xs`, `sm`, `md`, `lg`, `xl` |
| `edges` | `radius`, `border_width`, `strip_width` (Broadcast), `shadow_offset` (Arcade), `border_color` |
| `button` | per state (`default`, `hover`, `pressed`, `focused`, `disabled`): `background`, `text`, `border` |

**Fonts**: `FontFace` names a face (`Default`, `Display`, `Condensed`, `Pixel`). A `GameFonts`
resource, filled when the typefaces finish loading, maps each `FontFace` to its runtime handle;
`Default` maps to Bevy's built-in face. This keeps `Theme` a pure compile-time value.

**Fallback**: `Theme::get` returns the Ballpark tokens for any `ThemeId` whose token set is not yet
implemented, so a saved theme always renders.

**Validation (unit tests)**:
- Every text/background pair used by a role reaches 4.5:1 contrast (3:1 only for `display`/`heading`
  text and non-text marker shapes).
- `button` states are pairwise distinct in at least one of background, border, or text.
- All six timing colors are distinct within a theme.

## PlayerSettings (schema version 2)

Stored as JSON under local storage key `derby.settings`. See
[contracts/settings-storage.md](contracts/settings-storage.md).

| Field | Type | Default | Notes |
|-------|------|---------|-------|
| `schema_version` | u32 | 2 | Versions 1 and 2 are accepted on read; always written as 2 |
| `sound_enabled` | bool | true | Kept from v1; `false` means muted |
| `reduced_motion` | `Option<bool>` | `None` | Kept from v1; `None` follows the system preference |
| `theme` | ThemeId | `Ballpark` | Unknown value → default |
| `volume_percent` | u8 | 50 | Multiples of 10, 0-100; other values round to nearest step and clamp |
| `ui_size` | UiSize | `Medium` | `Small`, `Medium`, `Large`; unknown → default |
| `camera_shake` | bool | true | Ignored (treated as false) when reduced motion is effective |
| `timing_meter` | bool | true | Hides the post-swing meter only; the callout label stays |

**Derived values**:
- `effective_reduced_motion(system)` (unchanged from 001).
- `effective_camera_shake(system) = camera_shake && !effective_reduced_motion(system)`.
- `playback_gain() = if sound_enabled { 0.2 × volume_percent / 100 } else { 0 }`.

**Transitions**:
- `toggle_mute`: if muted or `volume_percent == 0`, unmute and, when volume is 0, set it to 50;
  otherwise mute.
- `restore_defaults`: all fields to defaults except `schema_version`.

## UiSize

| Value | Factor |
|-------|--------|
| `Small` | 0.85 |
| `Medium` | 1.0 |
| `Large` | 1.2 |

`UiScale = clamp(window_logical_height / 720, 0.75, 2.0) × factor`.

## Outcome

Derived from `SwingResult`, not stored: `HomeRun` if `is_home_run`; `Foul` if timing class is Foul;
`Miss` if timing class is Miss; otherwise `InPlay`.

## SwingLogEntry and SwingLog

Held in `GameplaySession` for the current round only; cleared on start, restart, and return to title.

| Field | Type | Source |
|-------|------|--------|
| `pitch_number` | u32 (1-10) | Round swings taken after the result is recorded |
| `timing` | TimingClass | `SwingResult::timing_class()` |
| `outcome` | Outcome | Derived |
| `distance_feet` | u32 | `SwingResult::distance()` rounded |
| `points` | u32 | `SwingResult::points()` |
| `contact_offset` | i64 | `SwingResult::contact_offset()` |
| `swung` | bool | `true` when the result came from a swing request, `false` when the pitch window expired |

**Invariant**: `SwingLog.len() == Round.swings_taken()` at all times; length never exceeds 10.

## TimingReading

Pure function of a `SwingLogEntry` plus constant window bounds, used by the meter.

| Variant | Condition | Meter rendering |
|---------|-----------|-----------------|
| `NoSwing` | `!swung` | "No swing" label, no marker |
| `OutsideEarly` | `swung` and offset < -15 | Marker pinned past the early edge, "Too early" |
| `OutsideLate` | `swung` and offset > 15 | Marker pinned past the late edge, "Too late" (never reached in play; see note) |
| `InWindow { position }` | otherwise | `position = offset / 15` in [-1, 1]; ideal band is |position| ≤ 0.4 |

**Note (2026-12-12, T040 playtest)**: `OutsideLate` cannot occur under the spec 001 rules, which
this feature does not change (SC-008). The pitch expires as an unswung Miss on the first step after
the window ends (step 88), and swing input is read only while the pitch is in flight, so a press after
the window never becomes a swing. A late swing therefore reads as `NoSwing` ("No swing", headline
`NO SWING`). The variant stays as a total, defensive mapping of `contact_offset` and keeps its unit
test; it needs no browser check. `OutsideEarly` is reachable: a swing after the pitch is released but
before step 57 (the first ~0.47 s of the 0.6 s pitch). A press during Ready, before the release, is
ignored, and that pitch also ends as `NoSwing`.

## PresentationSnapshot (revised)

Replaces 001's string-typed fields. Rule-owned values only; UI never recalculates them.

| Field | Type | Notes |
|-------|------|-------|
| `pitch_number` | u32 | Ready / PitchInFlight: swings taken + 1. Result / Complete: swings taken. Paused: per `paused_from`. Title: 0 (not shown) |
| `swing_limit` | u32 | 10 |
| `score`, `home_runs`, `longest_hit_feet` | u32 | Unchanged |
| `last_result` | `Option<SwingLogEntry>` | `None` before the first swing |
| `swing_log` | `Vec<SwingLogEntry>` (≤10) | Copied when it changes, not every frame |
| `is_new_local_record` | bool | Unchanged |
| `local_best_score` | `Option<u32>` | Unchanged |

## SettingsOverlay

UI-only resource; not a `RoundState`.

| Field | Type | Notes |
|-------|------|-------|
| `open` | bool | |
| `return_to` | `Title` or `Paused` | Screen restored on Back or Escape |
| `focused_row` | usize | Restored when reopening within a session |

Opening is allowed only from Title or Paused. While open, round state is unchanged (Paused rounds stay
frozen).

## UiScreen

Derived each frame from `RoundState` and `SettingsOverlay` (see
[contracts/ui-screens.md](contracts/ui-screens.md)): `Loading`, `LoadFailure`, `Title`, `Settings`,
`InRound` (Ready, PitchInFlight, Result), `Paused`, `Results`.
