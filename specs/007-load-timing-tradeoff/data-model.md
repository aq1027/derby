# Data Model: Load Timing Tradeoff

Rule-owned types live in `src/game/` and are pure. App and presentation types are named where they
change. Units: rule-clock steps at 120 per second, feet, feet per second, degrees.

## LoadState (rules, revised; `src/game/hitting.rs`)

Derived at the swing from `held = fixed_step − load_started_step` (`LoadState::at`, unchanged: a load
starting after the swing, or on the same step, is `None`).

| Variant | Condition | Power | Notes |
|---------|-----------|-------|-------|
| `None` | no load, or `held < 1` | 0 | Unchanged |
| `Tap { fraction }` | `1 ≤ held < LOAD_PERFECT_FROM_STEPS` (42) | `TAP_POWER` (0.25) | `fraction = held / 42`; used only by the pose and the meter |
| `Perfect` | `42 ≤ held < LOAD_OVER_FROM_STEPS` (84) | 1 | Today's `Full` |
| `Over` | `held ≥ 84` | 1 | Never fades |

Removed: `Building`, `Full`, `Stale`, `LOAD_FULL_STEPS`, `LOAD_HOLD_STEPS`, `LOAD_FADE_STEPS`,
`LOAD_STALE_POWER_DROP`, and the load-quality spread (`LAUNCH_SD_MISLOAD_DEG`). Only `Building` and `Stale` had
load quality below 1, and the tap now uses the unloaded launch.

Methods:
- `from_held(held)` and `at(swing_step, start)`: as above.
- `power()`: the exit speed gain share (0, 0.25, 1, 1).
- `extra_ideal_steps()`: `TAP_EXTRA_IDEAL_STEPS` (2) for `Tap`, else 0.
- `timing()`: the `LoadTiming` before any crush (`None`, `Tap`, `Perfect`, `Over`).

## Contact (rules, revised)

`Contact::new(contact_step, ideal_step, window, extra_ideal_steps)` gains the last argument:

| Field | Change |
|-------|--------|
| `in_ideal_band` | `|offset| ≤ IDEAL_BAND_STEPS + extra` |
| `power` | Same curve, with the ideal edge at `IDEAL_BAND_STEPS + extra` |
| `in_perfect_band`, `quality`, `forced_foul`, `offset` | Unchanged; they ignore `extra` |

With `extra = 0` every field is exactly as today.

## Launch (rules, revised)

Gains `crush: bool` beside `sweet_spot` (at most one is true). `Launch::NONE.crush = false`.
`EXIT_SPEED_MAX` rises to 185 ft/s.

## LoadTiming (shown, revised)

| Variant | Shown as | When |
|---------|----------|------|
| `None` | None | Unloaded (name kept: the golden round's log hash depends on it, research R6) |
| `Tap` | Tap | `LoadState::Tap` |
| `Perfect` | Perfect, or Perfect* in the table for a sweet spot | `LoadState::Perfect` |
| `Over` | Over | `LoadState::Over` without a crush |
| `Crush` | Crush | `LoadState::Over` whose launch crushed |

`SwingResult::load_timing()` sets `Crush` from `launch.crush`. `SwingLogEntry` keeps its fields
(`load_timing`, `sweet_spot`); no field is added (research R6).

## Load meter reading (presentation, revised; `src/presentation/ui/hud.rs`)

`LoadGaugePhase` becomes `Tap | Perfect | Over` (words TAP, PERFECT, OVER).

`LoadGaugeReading::after(held)`:

| Held | Phase | Lit segments (of 12) |
|------|-------|----------------------|
| 0 | `Tap` | 0 |
| 1 to 41 | `Tap` | 1 to 4 |
| 42 to 83 | `Perfect` | 5 to 8 |
| 84 and more | `Over` | 9 to 12, then stays at 12 |

- `lit = min(floor(held × 12 / 126) + 1, 12)` for `held ≥ 1`. Each part starts on its first segment:
  segment 5 lights at 42 steps and segment 9 at 84, so the reading never runs ahead of the rules.
- Over stripes its lit segments in the over part only (segments 9 to 12). Tap and perfect are solid.
- `load_part_fill(index)` colors a lit segment by its part: `LoadLow` (1–4), `LoadGood` (5–8),
  `Danger` (9–12). The notches are `SurfaceRole::Mark`.
- Two `LoadGaugeNotch` markers sit after segments 4 and 8 and always show while the gauge shows.

## Callout (presentation, revised)

- `CRUSH_BADGE = "CRUSHED!"`.
- `shows_crush_badge(entry)` is true for `entry.load_timing == Crush` on a fair hit. It uses the sweet
  spot badge's slot; the two are never true together.

## Power column (presentation, new; FR-012b)

- `ContactCue.load_held: u64` (`src/app.rs`): rule steps the load was held at the press, `0` with no load
  (or a load started after the swing). Set by the rules with the contact cue, so it stays out of the
  swing log and the golden log hashes are unchanged.
- `SurfaceRole::Danger`: the palette's `danger` color, for lit over segments.
- `SurfaceRole::LoadLow` (the palette's `timing.ideal` at half strength over `surface_raised`),
  `SurfaceRole::LoadGood` (`timing.ideal`) and `SurfaceRole::Mark` (`surface_text`), shared by the load
  meter and the PWR column.
- `power_segment_surface(reading, index)`: `Track` if unlit, otherwise `load_part_fill(index)`.

## Tuning constants (new or changed; all in `src/game/hitting.rs`)

| Constant | Value | Research |
|----------|-------|----------|
| `LOAD_PERFECT_FROM_STEPS` | 42 | R1 |
| `LOAD_OVER_FROM_STEPS` | 84 | R1 |
| `TAP_POWER` | 0.25 | R2 |
| `TAP_EXTRA_IDEAL_STEPS` | 2 | R2 |
| `OVER_LOW_DEG` | 4 | R3 |
| `OVER_HIGH_DEG` | 55 | R3 |
| `OVER_SD_DEG` | 6 | R3 |
| `OVER_MISHIT_DEG` | 10 | R3 |
| `CRUSH_CHANCE` | 0.125 | R4 |
| `CRUSH_SPEED_MIN`, `CRUSH_SPEED_MAX` | 1.06, 1.10 (of the loaded top) | R4 |
| `CRUSH_LAUNCH_DEG` | 27 ± 2.5, clamped 22 to 32 | R4 |
| `EXIT_SPEED_MAX` | 185 (was 170) | R4 |
| `LOAD_METER_SPAN_STEPS` (presentation, `zones`) | 126 | R8 |
