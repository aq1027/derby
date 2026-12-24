# Data Model: Pitch Variety and Difficulty

Rule-owned types live in `src/game/` and are pure. App, storage and presentation types are named where they
change. Units: rule steps at 120 per second, scene units, degrees, feet per second.

## Difficulty (rules, new; `src/game/pitching.rs`)

`Starter` (default) | `Medium` | `Hard`. Read from the settings when a round starts or restarts, then fixed for
the round.

> **Changed by spec 014**: the fastball takes 78, 66 and 54 steps, and the load parts follow it: 45, 91 in Starter, 39, 105 in
> Medium, 36, 96 in Hard. See [mound-and-timing.md](../014-field-scale/contracts/mound-and-timing.md).

| Field | Starter | Medium | Hard |
|-------|---------|--------|------|
| `fastball_steps` | 72 | 60 | 54 |
| `fastball_mph` | 85 | 91 | 97 |
| `load_parts` | 42, 84 | 36, 96 | 36, 96 |
| Name | Starter | Medium | Hard |
| Title line | One speed, three spots | Faster, with off-speed pitches | Fastest, and some miss the zone |

## PitchType (rules, new)

`FourSeam` | `TwoSeam` | `Slider` | `Changeup` | `Curveball`, each with a speed ratio and a break (research R2).

| Type | Shown as | Slow pitch | Fastball |
|------|----------|------------|----------|
| `FourSeam` | Four-seam fastball | no | yes |
| `TwoSeam` | Two-seam fastball | no | yes |
| `Slider` | Slider | no | no |
| `Changeup` | Changeup | yes | no |
| `Curveball` | Curveball | yes | no |

## Location (rules, new)

| Field | Meaning |
|-------|---------|
| `u` | Across the zone: +1 inner edge, 0 middle, −1 outer edge |
| `v` | Up the zone: +1 top, 0 middle height, −1 bottom |

Both finite. `Location::MIDDLE` is (0, 0). Derived:
- `is_strike()`: both within ±1. `outside()`: how far past the nearest edge, 0 for a strike.
- `target()`: the scene point `(0.3u, 1.1 + 0.4v)` at the plate's depth.
- `ideal_shift()`: `−round(4u)` steps, `u` held to ±1.
- `corner()`: 0 to 1 (research R5).

## PitchPlan (rules, new)

What the pitcher decided: `kind: PitchType`, `location: Location`. `PitchPlan::MIDDLE_FASTBALL` is today's pitch.

## Pitch (rules, revised; `src/game/pitch.rs`)

| Field | Change |
|-------|--------|
| `plan`, `mph` | New |
| `plate_step` | New: the step the ball crosses the plate |
| `bend` | New: zero gives today's straight line, bit for bit |
| `ideal_contact_step` | `plate_step + ideal_shift()` |
| `valid_window` | Ideal − 15 to the earlier of ideal + 15 and the last step before the glove |
| `let_go_step` | New: ideal + 30. `is_expired()` is true after it |

`position_at(step)` adds the bend and holds the height at 0.12 or more. `velocity()` gives way to `crossing()`
(the point at the plate) and `glove_point()` (the point at the catcher's depth).

## PitcherRead (rules, new)

What the Hard pitcher remembers this round. Cleared when a round starts, restarts or is left.

| Field | Contents |
|-------|----------|
| `kinds` | The last 3 pitch types |
| `outside` | Whether each of the last 3 pitches was outside the zone |
| `timing` | The last 5 swings' offset ÷ 8, held to ±1 |
| `chases` | For the last 5 pitches outside the zone, whether the player swung |

`choose(difficulty, read, rng) -> PitchPlan` (research R9).

## LoadParts (rules, new; `src/game/hitting.rs`)

`perfect_from`, `over_from`, with `0 < perfect_from < over_from`. `LoadState::from_held` and `LoadState::at` take
it in place of the two constants.

## Contact and Launch (rules, revised)

`launch(contact, load, location, rng, spot_rng)`. After today's draws:

| Step | At (0, 0) | Otherwise |
|------|-----------|-----------|
| Direction | + 0 | + 16° × `u` (held to ±1), not on a forced foul |
| Exit speed | × 1 | × `1 − corner × (0.06 + 0.36 × spot draw)` |
| Launch angle | + 0 | + 3° × `v` (held to ±1), then the launch limits |
| Outside the zone | no | 60% speed, at most 95 ft/s; no sweet spot, no crush |

Spin is worked out from the final angle and direction, as today. `spot_rng` is a separate stream, so `rng` keeps
today's draws. Its draws are: chase roll, corner draw.

## Round (rules, revised; `src/game/state.rs`)

| Field or method | Change |
|-----------------|--------|
| `swings_taken` | Counts swings only |
| `pitches_thrown` | New: every pitch, used to seed the pitcher's stream |
| `let_go()` | New: `PitchInFlight` to `Result` without adding a swing |
| `advance_after_result()` | Unchanged: `Complete` at 10 swings, otherwise `Ready` |

States and transitions are unchanged.

## PitchReview (app, new; `src/app.rs`)

`PresentationSnapshot.last_pitch: Option<PitchReview>`, set when a pitch resolves and cleared at the next windup's
pause, on restart and on the title.

| Field | Contents |
|-------|----------|
| `kind`, `mph`, `location` | From the pitch |
| `path` | The pitch, for the path line |
| `swing` | `Some(SwingLogEntry)`, or `None` for a pitch let go |
| `too_late` | The swing came after the window closed |

`last_result` is the swing that just resolved, or `None` after a pitch let go. `difficulty` joins the snapshot.

**Not published before the pitch resolves**: the kind, mph and location. The presentation reads only the ball's
position and spin while a pitch is in flight (FR-013).

## FigureCues (app, revised)

`passed: Option<Pitch>`: the pitch, published only once its ball has crossed the plate unhit, and until the next
pause starts. The catcher's mitt and the plate view's ball after the plate follow it. Before that it is `None`, so
nothing can point at the target early (FR-013).

## BallPresentation (app, revised)

`Pitch { position }` gains `spin`: how far the ball has turned since the release, as a rotation, from the pitch's
type and the rule clock (research R12). It is the only part of a pitch's type published while it is in flight.
`Flight { offset_feet }` gains `spin` too: the same turn carried on with the hit's own spin, then rolling once it lands.

## SwingLogEntry (app, revised)

`pitch_number` becomes `swing_number`. `swung` is removed: every entry is a swing (research R10).

## PlayerSettings (storage, version 5; `src/platform/persistence.rs`)

Adds `difficulty`: `"starter"`, `"medium"` or `"hard"`. Versions 1 to 4, and any unknown value, give `"starter"`
and keep every other field. `restore_defaults` keeps it.

## LocalBest (storage, revised)

One `Option<LocalRecord>` per difficulty. The record format (version 1) is unchanged.

> **Changed by spec 014**: the bests are under `derby.record.park`, `derby.record.park.medium` and `derby.record.park.hard`, and
> start new, because the fence is further out. The three below are kept but no longer read. See
> [field-and-fence.md](../014-field-scale/contracts/field-and-fence.md).

| Difficulty | Key |
|------------|-----|
| Starter | `derby.record` (today's) |
| Medium | `derby.record.medium` |
| Hard | `derby.record.hard` |

`submit(difficulty, record)` writes only that difficulty's key.

## Test hook (app, new)

`PitchScript(Vec<PitchPlan>)`: when present, the round throws these in order, repeating, in place of the
pitcher's choice. `build_app()` inserts one middle fastball, so existing tests keep the pitch they were written
for. Tests of the pitchers remove it. `build_render_app()` never has it.

## Tuning constants

| Constant | Value | Research |
|----------|-------|----------|
| `ZONE_HALF_WIDTH`, `ZONE_HALF_HEIGHT` | 0.3, 0.4 | R1 |
| `LOCATION_SHIFT_STEPS` | 4 | R4 |
| `LOCATION_SPRAY_DEG` | 16 | R4 |
| `CORNER_FROM` | 0.5 | R5 |
| `CORNER_LOSS_MIN`, `CORNER_LOSS_MAX` | 0.06, 0.42 | R5 |
| `HEIGHT_TILT_DEG` | 3 | R5 |
| `CHASE_MISS_BASE`, `CHASE_MISS_PER_OUT`, `CHASE_MISS_MAX` | 0.45, 0.6, 0.95 | R6 |
| `CHASE_SPEED`, `CHASE_SPEED_MAX` | 0.6, 95 ft/s | R6 |
| `INNER_MISS` | 0.3 | R1 |
| `CONTACT_HEIGHT_MIN` | 0.45 | R2 |
| `LEAN_OUT_MAX`, `LEAN_IN_MAX` | 0.45, 0.20 | R11 |
| `LOW_CROUCH_FROM`, `LOW_CROUCH_MAX` | 0.9, 0.3 | R11 |
| `LET_GO_STEPS` | 30 | R8 |
| `READ_SWINGS`, `READ_EARLY_GAIN`, `READ_LATE_GAIN` | 5, 1.2, 2.6 | R9 |
| `REPEAT_WEIGHT`, `MAX_SAME_IN_A_ROW`, `MAX_OUTSIDE_IN_A_ROW` | 0.6, 3, 3 | R9 |
| `REVIEW_LINGER_STEPS` | 144 | R13 |
| `ZONE_BOX_FADE_STEPS` | 60 | R13 |
