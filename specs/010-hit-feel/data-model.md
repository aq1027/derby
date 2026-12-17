# Data Model: Hit Feel

No type in `src/game/` changes. Units: scene units, rule steps at 120 per second, path points (one per 1/120 s of real flight).

## Glide (constants, new; `src/app.rs`)

| Constant | Value | Meaning |
|----------|-------|---------|
| `GLIDE_START_RATE` | 3.0 | Path points per rule step off the bat: today's speed |
| `glide_rate(flight)` | Natural 1.5, Quick 1.8, Turbo 3.0 | Path points per rule step it eases to |
| `GLIDE_EASE_STEPS` | 30 | How quickly it eases |
| `GLIDE_LONGEST_STEPS` | 504 | No hit takes longer than this to reach the ground |
| `AFTER_LANDING_STEPS` | 90 | How long a ball that stays in the park is waited for after it touches the ground |

`FLIGHT_PLAYBACK_RATE` goes away. `RESULT_LINGER_STEPS` (90) is unchanged.

`BallFlight` (`src/platform/persistence.rs`): `Natural` (default), `Quick`, `Turbo`, saved as `"ball_flight"` in settings version 7.
Versions 1 to 6 load as Natural, a stray value included. Turbo ends after a landing as the others do.

## ReplayPace (new; `src/app.rs`)

How far a hit's replay has come, for everything that shows it. Worked out once, when the hit resolves.

| Field | Meaning |
|-------|---------|
| `rate` | `glide_rate(flight)`, or higher if the ball would need more than `GLIDE_LONGEST_STEPS` to reach the ground |
| `end_step` | Rule steps after the replay's start when it counts as over |

| Method | Gives |
|--------|-------|
| `position(steps)` | The path position, a fraction: `rate·k + (3 − rate)·30·(1 − e^(−k/30))` |
| `step_of(index)` | The first rule step that shows path point `index` |

`end_step` by kind of hit:

| Hit | Over when |
|-----|-----------|
| Grounder | It stops (the path's last point) |
| Home run | It comes down beyond the fence (the path's last point) |
| Fly ball, line drive, pop-up | `AFTER_LANDING_STEPS` after the first point on the ground, or at the path's end if that is sooner |

## Types that use it (revised; `src/app.rs`)

| Type | Change |
|------|--------|
| `GameplaySession` | Holds the hit's `ReplayPace`. The result's dwell is `end_step + RESULT_LINGER_STEPS + meet_wait` |
| `FlightDisplay` | `shown` and `offset_at` take a fraction and blend the two nearest points |
| `HitFlightCue` | Gains the pace. `position_at(step)` replaces `index_at`; `shown_at` takes a fraction; `replay_end_step()` is `replay_start_step + end_step` |
| `FlightReplay` | `index` becomes `position`. `has_landed()` is `position >= landing_index` |
| `HitSpin` | `turn` takes fractions. In the air the turn is today's times the points shown ÷ 3 |

The ball's position holds at the path's last point once it is past it, as today.

## Follow camera (revised; `src/presentation/plate_view.rs`)

| Constant | Today | New |
|----------|-------|-----|
| `RETURN_STEPS` | 60 | 66 |

## HitView (settings, new; `src/platform/persistence.rs`)

| Value | Stored as | Shown as |
|-------|-----------|----------|
| `Follow` (default) | `follow` | Follow camera |
| `Side` | `side` | Side view |

## PlayerSettings (revised)

| Field | Change |
|-------|--------|
| `schema_version` | 7 with Ball flight (built), 8 with `hit_view` |
| `ball_flight` | New in version 7. Versions 1 to 6, and any unknown value, give `Natural` |
| `hit_view` | New in version 8, whether or not version 7 has been released. Versions 1 to 7, and any unknown value, give `Follow` |

## ShownView (resource, new; `src/presentation/camera.rs`)

The `CameraView` drawn this frame, from a pure function of the settings, reduced motion, the rule step and the hit's cues:

| `camera_view` | `hit_view` | Hit | Shown |
|---------------|-----------|-----|-------|
| Side | any | any | Side |
| Plate | Follow | any | Plate |
| Plate | Side | none, or before the cut | Plate |
| Plate | Side | from `meet_step + HIT_VIEW_CUT_STEPS` (18) until its cue is cleared | Side |

One thing comes before the table. `cut_dropped`: set by C while the side view is shown only because of `hit_view`. The rest of that hit
shows `Plate`. Cleared with the hit's cue. `camera_view` and `hit_view` keep their values.

With reduced motion the cut is at `meet_step + FOLLOW_HOLD_STEPS` (2). The cue is cleared when the next pitch's pause begins, on a
restart and on the title.

## Settings rows (revised; `src/presentation/ui/settings.rs`)

`SettingRow::BallFlight`, "Ball flight", a stepper, after Camera: nine rows, the last (Touch zones) for touch only. Built.
`SettingRow::HitView`, "After a hit", comes with US3, between Camera and Ball flight, and makes ten: five and five on phones. Without touch there are nine.

## Preparing (new; `src/presentation/prepare.rs`)

| Frame | What happens |
|-------|--------------|
| 1 | A second camera, `OtherViewCamera`, starts drawing the view the settings do not use. Its picture is never shown |
| 2 | A stand-in for every mesh that starts hidden goes up in front of the gameplay camera. Both cameras draw them |
| 3 on | Done once `SETTLED_FRAMES` (1) frame has been drawn with no graphics program waiting. The stand-ins and the second camera go |

The gameplay camera draws the player's own view throughout.

`PREPARE_LIMIT_SECONDS` = 10: past it, preparing counts as done. `AssetsReady` waits for that as well as for
the sounds and fonts.

## Page state (revised; `web/index.html`)

The `data-ready` attribute on `<html>`, set by the game on the second frame (`READY_FRAMES`) after it first draws the title or the load failure screen. `#loading` covers the canvas
until then.
