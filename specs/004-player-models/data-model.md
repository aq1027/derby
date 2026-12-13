# Data Model: Player Models and Animation

Presentation and app-layer state only. Terms: the *pre-pitch pause* is the `Ready` wait before each
pitch (`READY_DWELL_STEPS`); *pausing the game* is the pause menu or a hidden tab, which freezes the
rule clock. The rules' data (spec 003 `SwingResult`, `LoadState`,
`Pitch`, `RoundSeed`) is read, never changed. Lengths in scene units, times in 120 Hz rule steps.

## FigureKind

`Pitcher | Batter | Catcher`. Each has an anchor (world position and facing), team colors, and a
starting pose.

| Kind | Anchor (starting) | Facing | Colors |
|------|-------------------|--------|--------|
| Pitcher | Solved from the release point (research R4), on the mound | Toward home (-Z) | Red (today's pitcher color) |
| Batter | Spine 0.80 off the pitch line in the +X box, level with the ideal contact point (R5) | Toward the plate (-X) | Blue (today's batter color) |
| Catcher | On the pitch line: body (pelvis) at depth -3.30, the mitt held out in front with its pocket at depth -2.75 (R8) | Toward the pitcher (+Z) | Red (fielding side) |

## Joint

`Pelvis` (root) → `Spine` → `Neck`; `Spine` → `ShoulderL/R` → `ElbowL/R`; `Pelvis` → `HipL/R` →
`KneeL/R`; batter only: `Grip` (on `Spine`), holding the bat. Each joint is an entity whose local
rotation comes from the current `Pose`. Part sizes and joint offsets are named constants
([contracts/figures.md](contracts/figures.md)).

## Pose

A rotation per joint plus a root offset (used for the batter's stride and lunge, and the catcher's
rise).

- `Pose::lerp(a, b, t)` slerps each joint and lerps the root offset; `t` is clamped to [0, 1].
- Arms that hold something (bat grip, glove, throwing point) are solved each frame with a two-bone
  solve so hands land on their target (R2); the stored pose gives the elbow's bend direction.
- **Validation**: every sampled pose is finite; joint rotations are unit quaternions.

## Keyframe table

An ordered list of `(step, Pose)` with strictly increasing steps; sampling at step `s` blends the two
keyframes around `s` with smoothstep easing, holds the first before its step and the last after.

## PitcherState (derived each frame)

From `FigureCues` and the rule clock:

```text
Set (steps 0-29 of the pre-pitch pause) → Windup (30-149) → Release (step 150 = launch) → FollowThrough
(launch + 0-29) → Hold → [hit: React] → next pre-pitch pause → Set
```

The ball is drawn at the glove, then the throwing hand, from the start of the pre-pitch pause until the release
(R4).

## BatterState (derived each frame)

```text
Stance ──load pressed──> Load { stage: Building(f) | Full | Stale(fade) } ──load released──> Stance
Stance | Load ──accepted swing at step s──> Swing { contact: ContactPose, since: s }
Swing ──follow-through done (s + 18)──> Finish ──[hit] watch──> Watch ──next pre-pitch pause──> Stance
```

- `Load.stage` is `LoadState::from_held(clock - load_start)` from the same input-layer load tracking
  as the gauge (R9).
- `ContactPose` is `batter_contact_pose(point)` for contact, or the square pose for a miss (R5, R6).

## CatcherState (derived each frame)

```text
Crouch (glove up at the pitch's crossing point) ──unhit pitch reaches the glove──> Caught (ball held)
Crouch ──hit──> Rise and watch ──next pre-pitch pause──> Crouch
```

## FigureCues (app layer, read-only to presentation)

Published by the app after the rules run each step (R10).

| Field | Meaning |
|-------|---------|
| `pause_started_step: Option<u64>` | Rule step the current pre-pitch pause began; `None` outside a round. Not affected by pausing the game, which freezes the rule clock |
| `release_step: Option<u64>` | `pause_started_step + READY_DWELL_STEPS`: the launch step |
| `contact: Option<ContactCue>` | The current pitch's resolved swing, if any |

`ContactCue { step: u64, meet_step: u64, point: Vec3, kind: Contact | Miss }`: the press step, the
step the bat meets the ball (later than the press only for contact further out front than the bat
reaches from the box), and `point = Pitch::position_at(meet)` for contact (scene units). The
follow-through counts from `meet_step`; the streak from `step`.

- **Invariants**: `release_step` equals the step the rules launch the pitch; `contact` is cleared at
  each new pre-pitch pause.

## Flight display (app layer)

Added to the session's replay state when a hit resolves (R7):

| Field | Meaning |
|-------|---------|
| `display_offset_feet: Vec3` | `(contact.point - PITCH_CONTACT_POSITION) / SCENE_UNITS_PER_FOOT` |
| `landing_index: usize` | Path index nearest the scored landing (first ground contact, or the fence crossing for a home run) |
| `blend_end: usize` | `max(landing_index, MIN_BLEND_POINTS)`; `MIN_BLEND_POINTS` = 22 (*starting*), the fewest path points that keep the blend within 0.5 units per rule step for the largest offset |

Shown point `i`: `path[i] + display_offset_feet × w(i)`, `w(i) = 1 - smoothstep(0, blend_end, i)`.

- **Invariants**: shown point 0 is the contact point; when `landing_index ≥ MIN_BLEND_POINTS` (about
  99% of hits) shown point `landing_index` equals `path[landing_index]`; otherwise it is within
  `display_offset_feet × w(landing_index)` of it (at most about 8 feet); the blend adds at most 0.5
  scene units to the shown ball's movement per rule step (`FLIGHT_PLAYBACK_RATE` path points); the
  rules' `SwingResult` and path are unchanged.

## Unhit pitch carry-on (app layer)

After a swung miss or a no-swing, the displayed ball keeps moving along the pitch
(`release + velocity × t`) until it reaches the glove depth, then holds at the glove (R8). Cleared at the
next pre-pitch pause.
