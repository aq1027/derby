# Contract: Load Model

Replaces the load parts of spec 003's [hitting-model.md](../../003-hitting-model/contracts/hitting-model.md)
and [load-input.md](../../003-hitting-model/contracts/load-input.md). The inputs are unchanged: Shift or
the right mouse button, and the touch load zone (spec 006). So is the load lifecycle (a fresh press
once the pitch is Ready or in flight; released, paused or resolved ends it), with one change: a swing
within `LOAD_RELEASE_GRACE_STEPS` (12 steps, 100 ms) of letting go still carries the load's start, so
letting go as the swing goes down keeps the load (`src/presentation/input.rs`). Implemented in
`src/game/hitting.rs` and `src/game/swing.rs`. Pure functions; no Bevy systems.

## Flow

> **Partly superseded by spec 008**: a swing is resolved against its own pitch, with its location, and the seed goes with
> the swing's number. See `Flow` and `Draw order` in [pitch-model.md](../../008-pitch-variety/contracts/pitch-model.md).

```text
resolve(pitch_number, contact_step, load_started_step?, seed) -> SwingResult
  load    = LoadState::at(contact_step, load_started_step)         # None | Tap | Perfect | Over
  contact = Contact::new(contact_step, ideal, window, load.extra_ideal_steps())
  rng     = HitRng::for_pitch(seed, pitch_number)
  launch  = launch(contact, load, rng)                             # see "Launch by load kind"
  flight  = fly(launch)                                            # unchanged
  result  = classify(...)                                          # timing class from the raw offset
  result.load_timing = Crush if launch.crush else load.timing()
```

## Load kinds

> **Changed by spec 014**: the held steps follow the fastball's time: perfect is 45 to 90 in Starter, 39 to 104 in Medium and 36
> to 95 in Hard. Exit speeds over 100 ft/s are scaled toward the new fence. See
> [mound-and-timing.md](../../014-field-scale/contracts/mound-and-timing.md) and
> [field-and-fence.md](../../014-field-scale/contracts/field-and-fence.md).

> **Load times superseded by spec 008**: the held steps below are Starter's. In Medium and Hard a tap is 1–35 steps,
> perfect is 36–95 and over is 96 or more. A swing at a pitch outside the zone is never a sweet spot or a crush. See
> `Difficulty` in [data-model.md](../../008-pitch-variety/data-model.md) and
> [pitch-model.md](../../008-pitch-variety/contracts/pitch-model.md).

| Kind | Held (steps) | Contact | Exit speed | Launch angle | Can be |
|------|--------------|---------|------------|--------------|--------|
| None | 0 | ideal band ±6 | today's unloaded | today's unloaded | perfect-band liner/fly |
| Tap | 1–41 | ideal band ±8, same perfect band | unloaded × 1.045 | today's unloaded formula, tap contact | — |
| Perfect | 42–83 | ±6 | today's full load | today's full load | sweet spot (ideal band) |
| Over | 84+ | ±6 | sweet-spot draw in the band, else full-load formula | low (4° − spread) or high (55° + spread) by the sign of one normal draw | crush (1 in 8, ideal band, not forced foul) |

Crush: exit speed 1.06 to 1.10 × the loaded top (175 to 182 ft/s); launch 27° ± 2.5°, clamped 22° to 32°;
ordinary spray. Values in [data-model.md](../data-model.md) `Tuning constants`.

## Draw order (research R5)

| Kind | Draws |
|------|-------|
| None, Tap, Perfect | spray, speed, angle, spin, spin |
| Over | crush roll, spray, speed, angle, spin, spin |

## Rules the tests enforce

> **Samples narrowed by spec 008**: these checks are for a fastball down the middle in Starter. `Load leeway`, `Over stays
> possible` and `Chases` in [pitch-model.md](../../008-pitch-variety/contracts/pitch-model.md) cover the other pitches and modes.

| Test | Criterion | Sample |
|------|-----------|--------|
| Parts | `from_held` gives None at 0, Tap at 1 and 41, Perfect at 42 and 83, Over at 84 and 10,000 | boundaries |
| Release is perfect | Load started at the release step and a swing at the ideal step is Perfect; started 30 steps after the release, Perfect; 13 steps before, Over (FR-002) | constructed |
| Unloaded unchanged | Every unloaded `SwingResult` equals the pre-007 result; the spec 003 golden round and flight checksum pass unchanged (FR-009, SC-006) | golden round + 31 offsets × 50 seeds against recorded values |
| Perfect unchanged | Perfect-load results equal today's Full-load results for the same inputs (FR-005) | 31 offsets × 50 seeds against recorded values |
| Perfect goes farthest | Highest mean distance of the four kinds; highest home-run share apart from crushes (SC-001) | 10,000 per kind, whole window |
| Tap is safe | Good contact (fair liner or fly) rate above None's and ≥ 2× Over's (SC-002) | 10,000 per kind, whole window |
| Tap forgives | At offsets ±7 and ±8, tap good contact ≥ None's + 10 points (SC-003) | 10,000 |
| Tap is not wild | Tap launch angle equals the unloaded formula's for the same contact and draws (FR-004) | constructed |
| Tap power | Tap mean exit speed above None's and below Perfect's, same timing (FR-003) | 10,000 |
| Over is hard | Over mean exit speed ≥ Perfect's (SC-004) | 10,000, whole window |
| Over is badly angled | ≥ 70% of non-crush overswings are grounders or pop-ups (SC-004) | 10,000 |
| Crush rate | 10% to 15% of ideal-band overswings crush; none outside the band or forced foul (SC-005, FR-008) | 10,000 |
| Crush goes far | Mean crush distance > the longest perfect swing in the sample (SC-005) | same sample |
| Deterministic | Same inputs give equal results, crushes included (FR-010) | scripted loaded round, twice |
| Loaded golden round | `spec_007_loaded_round_is_unchanged` matches its recorded log and checksum (FR-015) | one scripted round |
| Scoring unchanged | `points == calculate_points(distance, is_home_run)` (FR-014) | all samples |

The spec 003 tests that assumed the old stages (mistimed load, stale, the load-quality spread) are
rewritten against the kinds above. The others stay.
