# Data Model: Plate-View Camera

Entities for [spec.md](spec.md), with the decisions in [research.md](research.md). Everything here is
presentation or settings: no rule data changes (FR-017).

## CameraView

The player's chosen gameplay view.

| Value | Stored as | Meaning |
|-------|-----------|---------|
| `Plate` | `"plate"` | Default. Perspective view from low behind the plate, with the follow (R3-R7) |
| `Side` | `"side"` | Today's orthographic side view, unchanged (FR-011) |

- `next()` flips between the two values, for the Settings stepper (either direction) and the C key.
- Row text: "Camera: Plate view" or "Camera: Side view".

## PlayerSettings (version 3)

Spec 002's settings with one new field. Full reading and writing rules are in
[contracts/camera-setting.md](contracts/camera-setting.md).

| Field | Type | Default | Notes |
|-------|------|---------|-------|
| `schema_version` | u32 | 3 | Was 2 |
| `camera_view` | `CameraView` | `Plate` | New; versions 1 and 2 load as `Plate` (FR-013) |
| (all spec 002 fields) | | | Unchanged |

## HitFlightCue (app resource)

The hit's flight as it is shown, published by the app when a hit resolves, so the camera follows what
the player sees without recomputing any rule (R5).

| Field | Type | Meaning |
|-------|------|---------|
| `shown` | `Vec<Vec3>` | Scene-unit positions of the shown ball for each path index: `FlightDisplay::shown` mapped to the scene, the same points the ball is drawn at |
| `landing_index` | usize | `FlightDisplay.landing_index`: where the landing marker appears |
| `replay_start_step` | u64 | Rule step the replay's index 0 is shown |

- `replay_end_step = replay_start_step + ceil(shown.len() / FLIGHT_PLAYBACK_RATE)`: the ball is at rest.
- Present from the hit's resolution until the next pre-pitch pause begins; cleared then, and on restart
  and on returning to the title. Absent for misses and no-swings.
- Pausing the game freezes the rule clock, so the cue and the camera both stay put.

## PlateViewPose

What the plate view draws for one frame.

| Field | Type | Meaning |
|-------|------|---------|
| `eye` | Vec3 | Camera position (scene units) |
| `look_at` | Vec3 | Point the camera faces; up is +Y |
| `vertical_fov_deg` | f32 | Vertical field of view, after the narrow-window widening (R3) |

## PlateShot (derived, not stored)

Which shot applies, worked out each frame from the rule step and the cues. Times are rule steps;
`meet` is `FigureCues.contact.meet_step`.

```text
          ┌──────────── pre-pitch pause begins / restart / title ─────────────┐
          ▼                                                                    │
     ┌─────────┐  hit resolves, step ≥ meet + HOLD   ┌────────┐  step ≥ replay_end  ┌────────┐
     │  Pitch  │ ──────────────────────────────────▶ │ Follow │ ──────────────────▶ │ Return │
     └─────────┘                                     └────────┘                     └────────┘
          │  (reduced motion) hit resolves,                                 eases back over
          │  step ≥ meet + HOLD                                             RETURN_STEPS, then
          ▼                                                                 holds the pitch shot
   ┌──────────────┐  next pre-pitch pause begins
   │ ReducedStill │ ─────────────────────────────▶ Pitch
   └──────────────┘
```

| Shot | Pose |
|------|------|
| `Pitch` | The still pitch shot (R3). Also used for misses, no-swings, the title, and menus |
| `Follow { rise }` | Eye eased from the pitch eye to `FOLLOW_EYE` by `rise` = smoothstep((step - meet - HOLD) / RISE_STEPS); the view turns from the pitch shot toward the lagged ball as a tracking camera with limited, gradually changing turn and zoom speeds; zoom by aim distance, widened to frame the ball (R5, R15) |
| `Return { back }` | The follow's last pose eased back to the pitch shot by `back` = smoothstep((step - replay_end) / RETURN_STEPS) (R6) |
| `ReducedStill` | One still pose fitted to the whole `shown` path and the landing marker (R7) |

Validation rules:

- In the follow the eye's depth is never greater than the pitch eye's: it moves up and back, never out
  over the field (FR-006).
- `Return` always reaches `back = 1` by the windup's start, `FigureCues.pause_started_step +
  WINDUP_START_STEP` (FR-008).
- No shot reads input, and every shot is the same for the same step and cues (R2).

## Catcher visibility and the unhit ball (presentation rules)

| View | Catcher figure | Unhit pitch after the glove depth |
|------|----------------|------------------------------------|
| Plate | Hidden | Drawn on along its line to `PLATE_VIEW_BALL_EXIT_DEPTH`, then hidden until the next pre-pitch pause (R4) |
| Side | Drawn (spec 004) | Held in the mitt until the next pre-pitch pause (spec 004) |

Switching views mid-pitch applies the other row at once; the ball's state is not changed, only how it
is drawn.

## UiAction::ToggleCamera

A new UI action mapped to the C key on the title, settings, in-round, paused, and results screens. It
sets `camera_view` to `camera_view.next()` and saves settings. It is never a swing or a load (FR-012a).
