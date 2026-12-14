# Research: Load Timing Tradeoff

All numbers below come from a throwaway simulation run on 2026-12-14 against the current hit model
(`src/game/hitting.rs`, `src/game/ball_flight.rs`). It ran 12,000 seeded swings per load kind, at three
timing spreads: the ideal band (offsets −6 to +6), just outside it (±7, ±8), and the whole window (−14 to
+15). The simulation was deleted afterwards. The implementation's tests re-check every number
(contracts/load-model.md `Rules the tests enforce`).

Units: rule steps at 120 per second; offsets are steps from the ideal contact step; the window is ±15.

## R1. Where the load parts sit (FR-001, FR-002, FR-002a)

**Decision**: Fixed hold times, the same for every pitch:

| Part | Held (rule steps) | Held (seconds) | Meter segments (of 12) |
|------|-------------------|----------------|------------------------|
| None | 0 | 0 | 0 |
| Tap | 1 to 41 | up to 0.34 | 1 to 4 |
| Perfect | 42 to 83 | 0.35 to 0.69 | 5 to 8 |
| Over | 84 and more | 0.70 and more | 9 to 12, then stays full |

Constants: `LOAD_PERFECT_FROM_STEPS = 42`, `LOAD_OVER_FROM_STEPS = 84`, and for the meter only
`LOAD_METER_SPAN_STEPS = 126`.

**Rationale**:
- The pitch reaches the ideal contact step 72 steps (0.6 s) after the release
  (`PITCH_IDEAL_CONTACT_STEP`). Loading at the release and swinging on time holds 72 steps, which is
  perfect, with 0.1 s to spare before over (FR-002).
- Starting up to 30 steps (0.25 s) after the release and swinging on time is still perfect (42 held).
  The owner asked for this: at today's slow pitch "the load can wait a bit".
- Starting more than 0.1 s before the release (late in the windup) overswings. The owner said a hitter
  facing a faster pitch "might load sooner to catch up". Because the parts are fixed times, a faster
  pitch in spec 008 shortens release-to-contact, so the hitter starts sooner, maybe in the windup. No
  scaling is needed (FR-002a).
- The perfect part is 42 steps (0.35 s), about as wide as today's full stage (36 steps), and starts at
  the same step (42). Today's "load at the release" timing keeps working (spec 004 FR-006).
- Realism: a real hitter's load and stride take roughly 0.3 to 0.5 s and start near the release.
  0.35 s for the perfect part, inside a 0.6 s pitch, is close to that and a little forgiving (arcade).
- The spec says the parts follow each other with no gaps. So the tap is every hold shorter than the
  perfect part, not only a quick press. The 1 to 41 steps of the tap part also cover today's "building"
  stage.

**Alternatives considered**:
- Scaling the parts with pitch speed: not needed (see above). Spec 008 can add it if playtests ask.
- A narrow tap (1 to 14 steps) with a "building" stage between it and perfect: rejected. It needs a fifth
  kind, and the spec requires the four parts to touch.
- Over getting worse the longer it is held (like today's stale fade): rejected by the spec (Assumptions).

## R2. What a tap does (FR-003, FR-004; clarification: forgiving timing)

**Decision**:
- `TAP_POWER = 0.25`: a tap multiplies exit speed by `1 + LOAD_POWER_GAIN × 0.25` (×1.045). A perfect
  load multiplies it by ×1.18.
- `TAP_EXTRA_IDEAL_STEPS = 2`: for a tap, the ideal band reaches ±8 instead of ±6. Contact power keeps
  the same shape over the wider band: 1 in the perfect band (±2, unchanged), easing from
  `IDEAL_INNER_POWER` at ±3 to `IDEAL_EDGE_POWER` at ±8, then down to 0 at the window edge.
- The tap's launch angle uses the unloaded formula, with the tap's contact. That includes the unloaded
  perfect-band launch, so the tap does not steady the angle (clarification 2).
- The timing label (Ideal, Early, Late) still comes from the real offset. A tap at +7 reads "Late", but
  the hit is a good one. The meter stays honest about the timing.
- The perfect band is not widened.

**Rationale** (simulated):

| Load | Spread | Mean distance | Home runs | Good contact* |
|------|--------|---------------|-----------|---------------|
| None | ideal band | 338 ft | 62.7% | 98.0% |
| Tap | ideal band | 364 ft | 81.0% | 98.4% |
| None | ±7 and ±8 | 244 ft | 0.0% | 81.3% |
| Tap | ±7 and ±8 | 322 ft | 54.4% | 95.6% |
| None | whole window | 245 ft | 27.2% | 76.1% |
| Tap | whole window | 279 ft | 42.5% | 78.0% |
| Perfect | whole window | 307 ft | 48.4% | 71.9% |

\* Good contact: a fair line drive or fly ball.

The tap is the safe choice: it barely misses good contact anywhere (SC-002, SC-003). It still falls
short of the perfect load on distance and home runs (SC-001).

**Alternatives considered**:
- Shrinking the offset by 2 steps for a tap. This also widened the perfect band to ±4. Taps then hit
  home runs on 93% of ideal-band swings and beat the perfect load across the window (306 ft against
  307 ft). Rejected.
- `TAP_POWER = 0.35`: it pushed tap home runs to 84% in the ideal band. Too close to perfect.
- Also steadying the launch for a tap: the owner chose timing only.

## R3. The overswing (FR-006, FR-007; clarification 1)

**Decision**: An overswing uses the perfect load's speed, but at a bad angle:
- **Exit speed**: in the ideal band, the same draw as a sweet spot (97% to 100% of the loaded top).
  Outside it, the loaded formula at full load power. So the contact is hard (FR-006).
- **Launch angle**: one normal draw `z` picks the side by its sign and the distance by its size:
  - `z < 0`: low, `OVER_LOW_DEG − spread` with `OVER_LOW_DEG = 4`: hard grounders and choppers.
  - `z ≥ 0`: high, `OVER_HIGH_DEG + spread` with `OVER_HIGH_DEG = 55`: high pop flies. The hardest of
    them carry out (long ones).
  - `spread = (OVER_SD_DEG + OVER_MISHIT_DEG × miss) × |z|`, with `OVER_SD_DEG = 6`,
    `OVER_MISHIT_DEG = 10`, and `miss` as in today's loaded launch (1 − power in the ideal band,
    1 − quality outside it).
- An overswing is never a sweet spot.

**Rationale** (simulated, crushes included):

| Load | Spread | Mean distance | Home runs | Exit speed | Grounders / pop-ups (non-crush) |
|------|--------|---------------|-----------|------------|---------------------------------|
| Perfect | ideal band | 446 ft | 100% | 162.7 | 0% / 0% |
| Over | ideal band | 275 ft | 37.9% | 164.7 | 49.5% / 50.5% |
| Over | whole window | 191 ft | 16.4% | 131.8 | 49.4% / 50.6% |
| Perfect | whole window | 307 ft | 48.4% | 131.0 | 15.2% / 7.3% |

- Most well-timed overswing home runs are crushes (12.5%). About 25% more are long, high pop flies that
  carry out: "some of them long".
- Every non-crush overswing is a grounder or a pop-up, well past SC-004's 70%. Playtests may lower
  `OVER_LOW_DEG` or `OVER_HIGH_DEG` to let a few line drives through.

**Alternatives considered**:
- A symmetric gap around the loaded mean (24° ± 16°): 46° to 50° shots stayed fly balls and went out.
  Overswings in the ideal band hit 55% home runs, nearly as many as no load (63%). Not risky enough.
- A high side at 46° or 48°: 53% to 54% home runs. Rejected for the same reason.
- A high side at 58° or 60°: 26% or 17% home runs; pop flies were never long. Rejected, because the owner
  wants some to be long.
- Weak contact on an overswing: the owner wants it hard (clarification 1).

## R4. The crush (FR-008; clarification 1)

**Decision**:
- An overswing in the raw ideal band (±6, not the tap's ±8), not forced foul, crushes when its first
  draw `u < CRUSH_CHANCE = 0.125`.
- A crush draws exit speed from `CRUSH_SPEED_MIN = 1.06` to `CRUSH_SPEED_MAX = 1.10` times the loaded top
  (V_TOP × 1.18 = 165.2 ft/s), so 175 to 182 ft/s.
- Its launch is 27° ± 2.5°, clamped to 22° to 32°.
- Its spray is the ordinary spray, so a crush can still go foul or be caught.
- `EXIT_SPEED_MAX` rises from 170 to 185 ft/s, so the crush is not clipped.

**Rationale** (simulated, ideal-band overswings):

| | Mean | Longest |
|---|------|---------|
| Perfect swing (sweet spot) | 446 ft | 501 ft |
| Crush | 524 ft | 562 ft |

- 12.5% of ideal-band overswings crushed (SC-005).
- The average crush beats the longest perfect swing (SC-005).
- These are the longest hits in the game, matching "the longest homers in the game".
- 1.06 to 1.10 keeps crushes within about 60 ft of today's best hits. 1.08 to 1.12 averaged 536 ft, past
  the replay and camera framing the owner already tuned (hit feel memory).

**Alternatives considered**: a fixed crush distance (it would break the flight model); 1.04 to 1.08 (too
close to the sweet spot to feel special).

## R5. The random stream (FR-009, FR-010)

**Decision**: Each pitch keeps its own stream (`HitRng::for_pitch`). Draw order by load kind:

| Load kind | Draws, in order |
|-----------|-----------------|
| None | spray, speed, angle, spin ×2 (unchanged) |
| Perfect | spray, speed, angle, spin ×2 (unchanged; same as today's Full) |
| Tap | spray, speed, angle, spin ×2 (same order; tap contact and gain) |
| Over | crush roll, then spray, speed, angle, spin ×2 |

**Rationale**:
- Unloaded and perfect swings take exactly the same draws as today, so their results are unchanged for
  the same inputs (FR-005, FR-009).
- The over path is new, so its extra first draw breaks nothing.
- Every result stays a pure function of (seed, pitch number, contact step, load start step) (FR-010).

## R6. The golden rounds (FR-015, SC-006)

**Finding**: Every swing in the spec 003 golden round (`tests/round_flow.rs`) has
`load_started_step: None`, so the round is all unloaded. Its log hash is taken over `{:?}` of the swing
log. That text includes `load_timing: None` and `sweet_spot: false`. The hash stays the same as long as:
- `LoadTiming` keeps a variant called `None`, and
- `SwingLogEntry` gains no field (a crush is recorded as `LoadTiming::Crush`, not as a new bool).

**Decision**:
- The golden round and its flight checksum stay exactly as they are; they are the SC-006 check.
- A second golden round, `spec_007_loaded_round_is_unchanged`, plays one scripted round with these
  swings, in order: none, tap, perfect (a sweet spot), over, a seed and pitch chosen to crush, an early
  tap at +7, an over outside the band, and three more of each. Its log is recorded once implementation
  passes, then frozen.

## R7. Names and where the kind is recorded (FR-012)

**Decision**:
- `LoadState` (rules) becomes `None | Tap { fraction } | Perfect | Over`.
- `LoadTiming` (shown) becomes `None | Tap | Perfect | Over | Crush`. `Early`, `Full` and `Late` go
  away.
- `SwingResult::load_timing()` returns `Crush` when the launch crushed. `Launch` gains a `crush: bool`
  beside `sweet_spot` (rules-only).
- Text, through `load_timing_text`: None, Tap, Perfect, Over, Crush. The results table adds `*` to
  Perfect for a sweet spot, as it does to Full today. The meter label: `Load: tap`, and so on.
- The longest Load cell is "Perfect*" (8 characters). It should fit the 12% Load column of the phone's
  957-pixel table, since "No swing" (8 characters) fits the 14% Timing column there. The Playwright
  phone run checks it.

## R8. The meter (FR-011; clarification 3)

**Decision**: The gauge keeps its place, its 12 segments and its notch widget.
- It fills one segment per `LOAD_METER_SPAN_STEPS / 12` (10.5 steps), starting with one lit segment:
  segments 1 to 4 are the tap part, 5 to 8 the perfect part, 9 to 12 the over part. It stays full after
  about 116 steps (data-model.md `Load meter reading`).
- Two notches mark the part boundaries (after segment 4 and after segment 8), always shown, so the
  perfect part is visible before it is reached.
- Without color, the parts are told apart by the two notches, the word and the pattern: lit segments are
  solid accent in the tap and perfect parts and striped in the over part (every other lit segment
  unlit, as `Stale` is today).

- The word shows TAP, PERFECT or OVER, with tones Muted, Accent and Primary (today's three phases).
- The gauge reads `LoadState::from_held`, the same function the rules use. What it shows at the swing is
  the load the swing gets (unchanged design).

**Alternatives considered**: a separate marker under the track (more nodes, no gain); words only (the
owner chose marked parts).

## R9. The batter's pose (Assumptions: no new animation)

**Decision**: `batter_load_pose` keeps its keys:
- Tap blends the stance into the coil over the tap part (as Building does now).
- Perfect and Over both hold the coil.
- The stale sag (`STALE_SAG_AT_ONSET`, `keys.sag`) goes away with the stale stage, because over does
  not weaken (clarification 1).

## R10. The CRUSHED! callout (FR-012a; clarification 4)

**Decision**: A crush shows a "CRUSHED!" badge beside the callout headline, on the accent surface. It
uses the slot and style the SWEET SPOT badge uses today (`SWEET_SPOT_BADGE`, `shows_sweet_spot_badge`):
a crush is never a sweet spot, so the two never show together.
- The badge appears and scales with the callout. With reduced motion it appears at once (existing
  callout rule).
- It shows on a fair crush, like the sweet-spot badge, which needs a fair hit. A crush hit foul reads
  FOUL with no badge; the results table still names it Crush.
- No new sound.

## R11. Size and speed

- New code is a few constants, one enum arm per kind, and two meter notches. No crates and no assets.
- The budget is 2% of the current release `.wasm` (9,386,813 bytes): at most **187,736 bytes** of
  growth, measured with a release build.
- Frame time: the rules run once per swing; the meter keeps its node count plus one notch. No
  measurable change is expected; checked by eye on a phone and with the perf script on desktop.
