# Contract: Hitting Model

The rule-side contract between a swing and its hit. Implemented in `src/game/hitting.rs` (launch
model, load, random stream, tuning constants) and `src/game/ball_flight.rs` (flight). Pure functions
of their inputs; no Bevy systems, no rendering, no wall-clock time.

## Inputs and outputs

> **Partly superseded by spec 008**: there is no longer one pitch. A swing is resolved against its own pitch, which
> gives the ideal moment, the window and the location, and the location changes the direction, power and launch angle.
> The seed goes with the swing's number, not the pitch's. A pitch let go is not a miss and does not use a swing: a round
> is 10 swings, not 10 pitches. The formulas below still hold for a fastball down the middle in Starter. See
> [pitch-model.md](../../008-pitch-variety/contracts/pitch-model.md) and [round-and-modes.md](../../008-pitch-variety/contracts/round-and-modes.md).

```text
resolve(pitch_number, contact_step, load_started_step?, seed) -> SwingResult
  contact = Contact::from(contact_step)                     # offset, quality, ideal band, forced foul
  load    = LoadState::at(contact_step, load_started_step)   # data-model.md LoadState
  rng     = HitRng::for_pitch(seed, pitch_number)            # SplitMix64 stream
  launch  = launch(contact, load, rng)                       # research R2, R3, R6
  flight  = fly(launch)                                      # research R5
  result  = classify(contact, load, launch, flight)          # hit type, zone, fair, points
```

A swing outside the window is a miss and does not call `launch` or `fly` (unchanged behaviour). A
pitch that expires unswung is a miss with `swung = false` (unchanged).

## Tuning constants (starting values)

All in `src/game/hitting.rs`, named, with a one-line comment each. Changing one is a tuning change,
validated by the seeded tests below.

> **Load rows superseded by spec 007**: `LOAD_FULL_STEPS`, `LOAD_HOLD_STEPS`, `LOAD_FADE_STEPS` and
> `LAUNCH_SD_MISLOAD_DEG` are removed. The load is now a tap, perfect or over, set by how long it is
> held. `LOAD_POWER_GAIN` and `LOAD_LAUNCH_DROP_DEG` keep their values. See
> [load-model.md](../../007-load-timing-tradeoff/contracts/load-model.md).

> **Changed by spec 014**: the fence is 330 ft down the lines and 400 ft in center, and hits faster than 100 ft/s are scaled up
> toward it after everything here. See [field-and-fence.md](../../014-field-scale/contracts/field-and-fence.md).

| Constant | Starting value | Meaning |
|----------|----------------|---------|
| `SPRAY_RANGE_DEG` | 46 | Spray angle at the window edges |
| `SPRAY_JITTER_DEG` | 4 | Spray deviation at perfect contact (grows to 8 at the edges) |
| `FORCED_FOUL_SPRAY_DEG` | 60 to 75 | Window-start contact, pull side |
| `V_FLOOR`, `V_TOP` | 70, 140 ft/s | Unloaded exit speed at quality 0 and 1 |
| `LOAD_POWER_GAIN` | 0.18 | Full-load exit speed multiplier minus 1 |
| `LAUNCH_MEAN_DEG` | 30 | Unloaded mean launch angle |
| `LOAD_LAUNCH_DROP_DEG` | 6 (was 10; US3 tuning, research R6) | Mean launch drop at full load power |
| `LAUNCH_SD_BASE_DEG` | 6 | Launch deviation at perfect contact |
| `LAUNCH_SD_MISHIT_DEG` | 18 unloaded, 24 loaded | Extra deviation at quality 0 |
| `LAUNCH_SD_MISLOAD_DEG` | 12 | Extra deviation at load quality 0 |
| `SWEET_SPOT_LAUNCH_DEG` | 24 ± 3, clamped 15 to 32 | |
| `PERFECT_BAND_STEPS` | 2 | Perfect band half-width in steps (research R14) |
| `PERFECT_LAUNCH_DEG` | 28 ± 2.5, clamped 22 to 34 | Unloaded perfect-band launch |
| `PERFECT_SPEED` | 97% to 100% of unloaded top | Unloaded perfect-band exit speed |
| `IDEAL_INNER_POWER` | 0.86 | Power just outside the perfect band (±3) |
| `IDEAL_EDGE_POWER` | 0.78 | Power at the ideal band's edges (±6) |
| `SWEET_SPOT_SPEED` | 97% to 100% of loaded top | |
| `LOAD_FULL_STEPS`, `LOAD_HOLD_STEPS`, `LOAD_FADE_STEPS` | 42, 36, 48 | Load timeline |
| `K_DRAG` | 0.0014 per foot | Air resistance |
| `K_MAGNUS` | 0.03 | Spin force per 1,000 rpm |
| `SPIN_DECAY_SECONDS` | 6 | |
| `BACKSPIN_BASE_RPM`, `BACKSPIN_PER_DEG` | 1,200, 35 | |
| `SIDESPIN_AT_LINE_RPM` | 1,400 | Sidespin at a 45° spray |
| `GROUND_RESTITUTION`, `GROUND_KEEP`, `ROLL_DECEL` | 0.4, 0.75, 45 ft/s² | Grounder bounce and roll |
| `GROUNDER_MAX_FEET` | 180 | Hard stop (clarification 2) |
| `FENCE_FEET`, `FENCE_HEIGHT_FEET` | 325, 8 | Unchanged |

## Rules the tests enforce

> **Mistimed-load checks superseded by spec 007** (in `Load pays` and `Home-run balance`): see the
> tests in [load-model.md](../../007-load-timing-tradeoff/contracts/load-model.md).

> **Samples narrowed by spec 008**: these checks are for a fastball down the middle. The checks for other locations,
> pitches and modes are in [pitch-model.md](../../008-pitch-variety/contracts/pitch-model.md).

| Test | Criterion | Sample |
|------|-----------|--------|
| Spray is monotonic | Mean landing spray falls steadily from early to late (SC-001) | 31 offsets × 20 seeds |
| Every zone is reached | Each of five zones ≥ 10% of fair hits (SC-001) | 100 evenly timed swings |
| Hit mix | Grounder, line drive, fly ball, pop-up each ≥ 8%; fouls ≥ 5% (SC-002) | 200 swings, mixed load |
| Determinism | Same seed and inputs give equal `SwingResult`s (SC-003) | scripted round, twice |
| Timing matters | Ideal-band points ≥ 2× outer-quarter points; ≥ 90% of ideal-band swings fair (SC-004) | 400 swings |
| Load pays | Full-load well-timed distance ≥ 1.15× unloaded; mistimed load grounder+pop-up rate ≥ 1.5× unloaded (SC-005) | 400 swings |
| Sweet spot | Longest mean distance; ≥ 90% fair line drives or fly balls (SC-006) | 200 sweet-spot swings |
| Home-run balance | All sweet spot 6 to 10 HR per round; ideal unloaded (evenly across the band) 3 to 7; mistimed load between (SC-007) | 200 seeded rounds each |
| Perfect band | ≥ 90% of perfect-band unloaded swings are home runs; 25% to 75% of other ideal-band swings are; ≥ 10% of those home runs in each of left-center and right-center (SC-012) | 500 swings each |
| Visible curve | ≥ 10% of line-side flies and liners curve ≥ 0.24 ft (one ball-width) per second of flight; no path reverses or jitters (SC-008) | 200 swings |
| Grounders stop | Every grounder's scored distance ≤ 180 ft | 500 swings |
| Flights end | Every flight ends within 2,000 steps and 600 ft | 1,000 swings |
| Fair and foul | Landing exactly on ±45° is fair; a fair-to-foul curve is foul; a home run hooking foul after the fence is a home run | constructed launches |
| Forced foul | Window-start contact is always foul | 50 seeds |
| Scoring unchanged | `points == calculate_points(distance, is_home_run)` for fair balls; 0 for foul and miss | all samples |
