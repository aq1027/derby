# Research: Hitting Model and Ball Flight

Decisions made while planning spec 003, from reading the current code (`src/game/`, `src/app.rs`,
`src/presentation/`) and the spec's clarifications. Every number marked "starting value" is a tuning
constant: it lives in one place (`src/game/hitting.rs`) and is adjusted during implementation until
the seeded statistical tests for SC-001 to SC-008 pass.

## R1. Field orientation and batter handedness

**Finding**: The scene uses Bevy's right-handed, Y-up coordinates with the plate at the origin of the
flight frame and +Z toward center field. Looking out from home along +Z, +X is the **left-field**
side (third base) and -X the right-field side (first base). Today the batter stands in the -X box
(`stadium.rs`, `Transform::from_xyz(-0.8, ...)`) and early contact leaves along -X
(`swing.rs`, `Early => (-0.2, 0.5)`): the current game behaves like a **left-handed** batter, while
the spec assumes right-handed.

**Decision**: Follow the spec. Move the batter to the +X box and make pull (early) contact go toward
+X. The spray angle is measured in degrees from straight away center, positive toward left field.

**Rationale**: The spec, the callout wording ("pull side is left field"), and the zone names all
assume a right-hander; fixing the scene now avoids a second flip when player models arrive (004).

**Alternatives considered**: Change the spec to a left-handed batter (rejected: the owner's
description talks about left-center and right-center symmetrically and expects a conventional
right-handed hitter); add a handedness option (out of scope per spec Assumptions).

## R2. Spray direction from timing (FR-001 to FR-003)

**Decision**: Spray angle `θ = -SPRAY_RANGE × (offset / 15) + jitter`, where `offset` is the existing
`contact_offset` (fixed steps from the ideal step 72, -15 at the window start, +15 at the end).
Starting value `SPRAY_RANGE = 46°`, so offset -15 aims just past the left-field line (+46°), offset 0
at center, offset +15 just past the right-field line. Jitter is drawn from the round's random stream
(R4): starting standard deviation 4°, scaled up by `1 + (1 - quality)` for poorer contact.

The earliest contact step (window start, today's `TimingClass::Foul`) stays a forced foul: its spray
angle is set beyond the pull-side line (starting value 60° to 75°), so it lands foul (FR-002).

Five zones by the **landing** spray angle (the angle of the landing or fence-crossing point, not the
launch angle, because spin curves the ball): left line 27° to 45°, left-center 9° to 27°, center -9°
to 9°, right-center -27° to -9°, right line -45° to -27°. Outside ±45° is foul; exactly ±45° is fair.

**Rationale**: A linear map is easy to explain and test ("earlier swings pull further"), satisfies
SC-001's monotonic requirement, and with jitter spreads evenly timed swings across all five zones.

**Alternatives considered**: An S-curve map (more center hits, but weakens the "where you time it is
where it goes" lesson); a lookup table per timing class (the current problem).

## R3. Launch angle, exit speed, and hit types (FR-004, FR-005)

**Decision**: Contact quality `q = 1 - |offset| / 15`, from 1 at ideal to 0 at the window edges.

- **Exit speed** (feet per second, the unit the rules already use): `v = V_FLOOR + (V_TOP - V_FLOOR)
  × q^1.3`, then multiplied by the load power (R6), with ±3% jitter. Starting values: `V_FLOOR = 70`,
  `V_TOP = 140` unloaded; a full load multiplies by 1.18 (about 165 ft/s, roughly 112 mph).
- **Launch angle** (degrees above horizontal): `α = μ + σ × z`, with `z` a standard normal draw from
  the round stream (R4). Unloaded: `μ = 30°`, `σ = 6° + 18° × (1 - q)`. Loaded: `μ = 30° - 6° × power` (10° before US3 tuning, see R6),
  `σ = 6° + 24° × (1 - q) + 12° × (1 - load_quality)`. Poor contact therefore spreads both ways, into
  grounders (topped) and pop-ups (under the ball). Clamped to -20° to 80°.
- **Hit type** by launch angle, using the common broadcast thresholds: grounder below 10°, line drive
  10° to 25°, fly ball 25° to 50°, pop-up above 50°. Foul and home run are results that override the
  type for display (a foul pop-up shows as FOUL).

**Rationale**: Three continuous launch values cover every hit type without special cases, and the
spec's "contact quality comes from timing" falls out of `q`. Normal draws keep most hits near the
expected type while still giving surprises (FR-011).

**Alternatives considered**: Picking a hit type first and then a launch (more control over the mix,
but the flight would not explain the type); a full bat-ball collision model (too complex, spec says
"somewhat real but arcade-y").

## R4. Controlled randomness and determinism (FR-011, FR-012, constitution IV)

**Decision**: A hand-written SplitMix64 generator in `src/game/hitting.rs` (about 20 lines, no new
crate). A `RoundSeed(u64)` is chosen when a round starts or restarts; each pitch derives its own
stream from `seed` and the pitch number, so a pitch's draws never depend on how many draws earlier
pitches made. Normal draws use Box-Muller on two uniform draws.

The seed is chosen in the app layer, not the rules: on `StartRound` and `RestartRound`, the app mixes
the time since launch (Bevy's web-safe `bevy::platform::time::Instant`) with a per-session round
counter. Tests construct the seed directly. The rules only ever receive the seed, so the same seed and
inputs give identical hits, landing spots, and scores (SC-003).

**Rationale**: SplitMix64 is tiny, fast, well distributed, and easy to read; per-pitch streams make
replays robust. Keeping entropy outside the rules keeps them pure.

**Alternatives considered**: The `rand` crate (a dependency for 20 lines of code, against principle
V); `getrandom` with the `js` feature (same objection, and the seed need not be secure);
`std::time::SystemTime` (panics on `wasm32-unknown-unknown`).

## R5. Ball flight physics (FR-006 to FR-010, FR-013)

**Decision**: Extend `BallFlight` in `src/game/ball_flight.rs` with drag and spin while keeping its
fixed 120 Hz semi-implicit Euler step and the per-step path the presentation already replays.

- **Drag**: `a = -K_DRAG × |v| × v`. A real baseball is about 0.0020 per foot; starting value
  `K_DRAG = 0.0014` (lighter, so arcade carry stays generous).
- **Spin (Magnus)**: `a = K_MAGNUS × (rpm / 1000) × (axis × v)`, with a unit spin axis. Starting value
  `K_MAGNUS = 0.03`. Backspin (axis along the batter's horizontal) lifts fly balls and line drives;
  sidespin (axis tilted toward vertical) curves the ball. Spin decays with a 6-second time constant.
- **Spin at launch**: backspin `1200 + 35 × α` rpm for `α > 0` (grounders get topspin, which pushes
  them down sooner); sidespin `1400 × (θ / 45°)` rpm, signed so a pulled ball hooks toward the
  left-field line and an opposite-field ball slices toward the right-field line, plus jitter.
- **Fence**: the wall stays a 325-foot circle, 8 feet high. Crossing above it in fair territory is a
  home run judged at the crossing (FR-010, edge cases). Reaching it below that height stops the
  ball at the wall, where it drops; distance is 325 feet.
- **Grounders**: on ground contact, a ball with launch angle below 10°, or any ball still rolling,
  bounces with vertical restitution 0.4 and keeps 75% of its horizontal speed, then rolls with a
  constant deceleration of 45 ft/s² until it stops. A hard limit stops any grounder at 180 feet
  (FR-008, clarification 2). Other hit types end the scored flight at first landing; their bounce
  is shown but not scored.
- **Fair or foul**: by the spray angle of the landing point, or of the fence crossing for balls that
  leave the field. On the line is fair (FR-009).
- **Safety**: the existing 2,000-step limit (about 16.7 s) and the 600-foot distance cap stay, and a
  flight that reaches either ends where it is.

**Rationale**: Three short force terms give the requested behaviour (slowing, carrying, curving)
with constants that are easy to tune and explain. The path is still computed once by the rules, so
the ball on screen lands where it was scored (FR-013, SC-011).

**Alternatives considered**: Velocity-dependent drag coefficients and spin-rate-dependent lift (more
real, many more constants, no visible benefit at arcade speeds); an analytic arc with a sideways
offset (cannot produce a fair-to-foul curve or a sinking liner convincingly).

## R6. The timed load (FR-014 to FR-020, clarifications)

**Decision**: The input layer records the rule-clock step at which the load control went down
(`Shift`, or the right mouse button), or nothing if it is not held. `SwingRequested` gains
`load_started_step: Option<u64>`. The rules turn `held = swing_step - load_started_step` into a load
state at the swing (starting values at 120 steps per second):

| Held time | State | Power | Load quality | Load timing shown |
|-----------|-------|-------|--------------|-------------------|
| less than 1 step | none | 0 | n/a | none |
| 1 to 41 steps (under 0.35 s) | building | `held / 42` | `held / 42` | late |
| 42 to 77 steps (0.35 s to 0.65 s) | full | 1 | 1 | full |
| 78 steps and more | stale | falls from 1 to 0.5 over the next 48 steps | falls the same way | early |

A **sweet spot** is a swing in the ideal band (`|offset| ≤ 6`, the existing rule) with a full load. It
uses exit speed at 97% to 100% of the loaded top speed and a launch angle drawn around 24° with a
3° deviation, clamped to 15° to 32° (FR-017).

The load may start any time from the Ready state onward. Releasing the control clears the recorded
step (a later swing is unloaded). Pausing clears it. Only `just_pressed` starts a load, so key repeat
never restarts it.

**Tuning result** (US3, `report_distribution` and the SC-005 to SC-007 tests): with the R3 starting
drop of 10°, a nearly full building load (41 steps) still homered only 65% of the time on ideal
swings, against 63% unloaded, because its mean launch fell to about 20°; mistimed-load rounds averaged
5.95 home runs, below the 6.3 of unloaded rounds, so SC-007's "in between" failed. `LOAD_LAUNCH_DROP_DEG`
is now 6°: mistimed loads average 6.66 home runs per round, between unloaded (6.3) and sweet-spot
rounds (9.995), and a mistimed load still tops or pops up the ball at least 1.5 times as often as an
unloaded swing (SC-005). A drop of 4° also passed; 6° is the smaller change. The sweet spot's 165 ft/s
at 24° homers on almost every swing, inside SC-007's 6 to 10 but at its top.

**Rationale**: Passing the load start as a rule-clock step keeps the whole load calculation inside
the deterministic rules and testable without input devices. The full window (0.3 s) is wide enough
to learn and narrow enough that a sweet spot needs both timings.

**Alternatives considered**: Tracking the load as a rule-side state machine fed by press and release
messages (more messages and state for the same result); measuring load time in wall-clock time
(not deterministic).

## R7. Right-click and Shift in the browser

**Finding**: A right-click on the canvas opens the browser's context menu, which would steal the
mouse during a pitch. Shift alone has no browser default on a canvas.

**Decision**: The web shell (`web/index.html`) cancels `contextmenu` on the game canvas. Shift and
the right button are read through Bevy's `ButtonInput` like Space and the left button.

## R8. Seeing where the ball goes (SC-001, SC-009, FR-013)

**Finding**: The gameplay camera sits on the first-base side (`camera.rs`, position `(-28, 21.5,
-0.5)` looking toward `(0, 5.5, 8.5)`) with an orthographic projection, so the screen's horizontal
axis is mostly toward center field and the left-right spray is mostly depth: a pulled ball and an
opposite-field ball can look alike.

**Decision**: Keep the camera (spec 005 replaces it) but add two cues: a landing marker on the field
where the ball first lands, shaped by hit type and styled from the theme, and the zone named in the
callout (FR-022). Extend the existing camera test so landing points at ±45° and 325 feet stay in view.

**Alternatives considered**: Re-aim the side camera now (it would be thrown away in 005); an overhead
mini-map (more UI than the spec asks for).

## R9. Sweet-spot sound and flash (FR-017, clarification 3)

**Decision**: One new original synthesized sound, `assets/audio/sweet_spot.wav`, made the same way as
the existing effects (mono, 16-bit PCM, 22,050 Hz; a short, bright crack with no low "thud"), at most
30 KB, recorded in `assets/README.md`. The contact flash becomes 1.6 times larger and slightly longer
for a sweet spot; with reduced motion on, the larger flash is dropped and the sound and callout stay.

## R10. Results, log, and scoring (FR-021 to FR-024)

**Decision**: Scoring is unchanged (`calculate_points(distance, is_home_run)`). `SwingResult` gains
the launch, the flight summary (landing point, landing spray angle, fair, peak height), the hit type,
the zone, the load timing, and the sweet-spot flag. `SwingLogEntry` copies the display fields.
`Outcome::Foul` now also covers balls that land foul, not only window-start contact. The 002 results
table grows from five to seven columns: `# | Timing | Hit | Direction | Load | Distance | Points`.
To fit them at 960x540 the round summary sits in a row above the table instead of beside it, and the
word columns use the body face (contracts/hit-readout.md, Results table).

## R11. Flight playback speed

**Finding**: The presentation replays the rule path at three rule steps per frame step
(`FLIGHT_PLAYBACK_RATE = 3`). With drag and higher launches, real hang times grow to about 4 to 6
seconds; at triple speed that is 1.3 to 2 seconds, close to today's pace.

**Decision**: Keep the playback rate; the result dwell already scales with path length.

## R12. Performance and size (SC-010)

**Decision**: Each hit simulates at most 2,000 steps once, at contact (well under a millisecond).
New code and one sound file should add under 60 KB compressed, against a 2% budget (about 185 KB of
the 9.28 MB build). Measured with the spec 002 method in quickstart.

## R14. Perfect band and ideal power (US2 playtest revision)

**Finding**: In the US2 playtest, swings the meter called ideal often fell short. Measured over 2,000
seeds per offset with the R3 model: offset 0 gave 93% home runs, ±2 gave 63%, ±3 gave 30%, and ±4 to
±6 (still labelled Ideal) gave 0%, with most of those on the warning track. Exit speed fell with
every step off perfect, so the ideal band had a dead zone, and the only home-run timings aimed within
about 9° of center, so pull and opposite-field home runs could not happen unloaded.

**Decision**: Split contact quality into two values. `quality` (unchanged, linear in the offset)
still sets the spray jitter. A new `power` sets exit speed and the launch-angle spread:

| Offset | Band | Power |
|--------|------|-------|
| 0 to ±2 | perfect | 1 |
| ±3 to ±6 | ideal | `IDEAL_INNER_POWER` (0.86) at ±3, falling linearly to `IDEAL_EDGE_POWER` (0.78) at ±6 |
| ±7 to ±15 | outside | from `IDEAL_EDGE_POWER` at ±6, falling linearly to 0 at ±15 |

A perfect-band swing (`|offset| ≤ PERFECT_BAND_STEPS`, starting value 2) uses exit speed at 97% to
100% of the unloaded top speed and a launch angle drawn around 28° with a 2.5° deviation, clamped to
22° to 34°, like a smaller version of the sweet spot (R6). Other swings use R3 with `power` in place
of `quality` for exit speed; the launch spread follows `power` inside the ideal band and `quality`
outside it, so mishits still spread into grounders and pop-ups (SC-002). Direction (R2) is unchanged, so ideal swings at ±3 to
±6 aim 9° to 18° off center, plus jitter and curve: the pull-side and opposite-field gaps.

The meter draws the perfect band as a nested region inside the ideal band, on the accent surface, and
its label reads "Perfect" for a perfect-band swing; the timing class stays Ideal so colors, the
callout, and the results table are unchanged.

**Tuning result** (`report_distribution`, 1,000 seeds per offset): ±0 to ±2 99.8% home runs; ±3
61%; ±4 49%; ±5 33%; ±6 17%; ±7 and beyond 0%. Unloaded swings spread evenly across the ideal band
average about 6.4 home runs per ten (SC-007's 3 to 7). The starting edge value 0.85 alone gave 58%
to 87% across ±3 to ±6 (about 8 per ten); 0.75 alone left ±6 at 4%, so the inner step was added.

**Rationale**: Players read the ideal band as "I got it"; a plateau keeps that promise with strong
power while leaving room for a near-certain reward at its center. Keeping direction linear preserves
SC-001 and the "where you time it is where it goes" lesson. The sweet spot (R6) still applies across
the whole ideal band, so the load becomes the way to drive home runs from the edges of the band and
down the lines.

**Alternatives considered**: Retuning `V_TOP` and the launch spread only (closes the dead zone but
gives no perfect target and keeps home runs centered); a new `Perfect` timing class (ripples through
theme tokens, the callout, and the results table for a distinction the meter label already shows).

## R13. Testing the statistical criteria

**Decision**: SC-001, SC-002, and SC-004 to SC-008 become seeded unit tests over the rule functions
only (no app, no rendering), each sampling hundreds of swings from fixed seeds. Because the seeds are
fixed, the tests are deterministic and never flaky, and retuning a constant shows up as a clear pass
or fail. SC-003 is an app-level test replaying a scripted round twice from one seed.
