# Data Model: Hitting Model and Ball Flight

Rule-owned types live in `src/game/` and are pure (no Bevy systems, no rendering). App-layer types
live in `src/app.rs`. Units: feet, feet per second, degrees, rule-clock steps at 120 per second.

## SwingRequested (revised message)

| Field | Type | Notes |
|-------|------|-------|
| `fixed_step` | u64 | Rule-clock step of the swing (unchanged) |
| `load_started_step` | Option<u64> | Rule-clock step at which the held load control went down; `None` if not held at the swing |

Validation: a `load_started_step` later than `fixed_step` is treated as `None`.

## RoundSeed

| Field | Type | Notes |
|-------|------|-------|
| `0` | u64 | Chosen by the app when a round starts or restarts; stored on the session |

Rules derive a per-pitch random stream from `(seed, pitch_number)` (research R4). Never shown to the
player.

## LoadState (rule-derived at the swing)

| Variant | Condition (`held = fixed_step - load_started_step`) | Power | Load quality |
|---------|-----------------------------------------------------|-------|--------------|
| `None` | no load, or `held < 1` | 0 | — |
| `Building { fraction }` | `1 ≤ held < LOAD_FULL_STEPS` (42) | `fraction = held / 42` | `fraction` |
| `Full` | `42 ≤ held < 42 + LOAD_HOLD_STEPS` (78) | 1 | 1 |
| `Stale { fade }` | `held ≥ 78` | `1 - 0.5 × fade`, `fade = min(1, (held - 78) / 48)` | same |

`LoadTiming` (shown to the player) maps from it: `None` → none, `Building` → late, `Full` → full,
`Stale` → early.

## Contact

| Field | Type | Notes |
|-------|------|-------|
| `offset` | i64 | `contact_step - 72`, from -15 to +15 inside the window (unchanged meaning) |
| `quality` | f32 | `1 - |offset| / 15`, from 0 to 1; sets the spray jitter |
| `power` | f32 | 1 in the perfect band; 0.86 at ±3 falling to 0.78 at the ideal band's edges, then to 0 at the window's edges (research R14); sets exit speed, and launch spread inside the ideal band |
| `in_ideal_band` | bool | `|offset| ≤ 6` |
| `in_perfect_band` | bool | `|offset| ≤ 2` (research R14) |
| `forced_foul` | bool | contact at the window's first step |

## Launch

| Field | Type | Notes |
|-------|------|-------|
| `spray_deg` | f32 | Horizontal angle from center field; positive toward left field |
| `launch_deg` | f32 | Vertical angle above horizontal, clamped -20 to 80 |
| `exit_speed` | f32 | Feet per second, clamped to at most 170 |
| `backspin_rpm` | f32 | Negative values are topspin |
| `sidespin_rpm` | f32 | Positive curves toward left field |
| `sweet_spot` | bool | Ideal band and full load |

Derived by `hitting::launch(contact, load, rng)`, per research R2, R3, R6.

## Flight (revised `BallFlight` summary)

> **Changed by spec 014**: `crossed_fence` is judged at the fence's own distance in that direction, 330 to 400 ft, still at 8 ft
> high. See [field-and-fence.md](../014-field-scale/contracts/field-and-fence.md).

| Field | Type | Notes |
|-------|------|-------|
| `path` | Vec<Vec3> | One position per rule step, contact to rest; replayed by the presentation |
| `landing` | Vec3 | First ground contact, or the fence point for a ball stopped at or leaving over the wall |
| `scored_distance` | f32 | Carry to first landing; rest distance for grounders (at most 180) |
| `landing_spray_deg` | f32 | Spray angle of the landing or fence point |
| `peak_height` | f32 | Highest point of the flight |
| `crossed_fence` | bool | Crossed 325 feet at or above 8 feet |
| `fair` | bool | `|landing_spray_deg| ≤ 45` |

State transitions: `Airborne → (Bouncing → Rolling) → AtRest` for grounders; `Airborne → Landed` for
other hits (bounces after landing are shown, not scored); `Airborne → LeftField` over the fence;
`Airborne → AtWall` when the fence is reached below its height. Every flight ends within 2,000 steps.

## HitType

`Grounder` (launch below 10°), `LineDrive` (10° to 25°), `FlyBall` (25° to 50°), `PopUp` (above 50°).
Display overrides: a foul shows as FOUL and a home run as HOME RUN, with the underlying type kept in
the log.

## FieldZone

By `landing_spray_deg`: `LeftLine` (27 to 45), `LeftCenter` (9 to 27), `Center` (-9 to 9),
`RightCenter` (-27 to -9), `RightLine` (-45 to -27). Fouls have no zone. Boundaries belong to the
zone nearer center, except ±45, which is the line zone.

## SwingResult (revised)

Keeps: `timing_class`, `contact_offset`, `distance`, `is_home_run`, `points`. Replaces the
single `launch_speed` and `launch_direction` with `launch: Launch`. Adds:

| Field | Type | Notes |
|-------|------|-------|
| `hit_type` | Option<HitType> | `None` for a miss |
| `zone` | Option<FieldZone> | `None` for a miss or a foul |
| `fair` | bool | `false` for a miss or a foul |
| `load_timing` | LoadTiming | |
| `sweet_spot` | bool | |
| `landing` | Option<Vec3> | For the landing marker |

Invariants: a miss has zero distance, zero points, no hit type. A foul has zero points and is never a
home run. `points == calculate_points(distance, is_home_run)` for fair balls (unchanged rule).

## Outcome (revised)

`InPlay`, `HomeRun`, `Foul` (window-start contact **or** a ball ruled foul), `Miss`.

## SwingLogEntry (revised)

Adds `hit_type: Option<HitType>`, `zone: Option<FieldZone>`, `load_timing: LoadTiming`,
`sweet_spot: bool`, `landing: Option<Vec3>` to the spec 002 fields. One entry per resolved pitch;
invariant unchanged (`len == swings_taken`, at most 10).
