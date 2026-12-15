# Contract: Load and Swing Input

Implemented in `src/presentation/input.rs` (reading devices) and `src/game/hitting.rs` (turning the
recorded steps into a load state). Keyboard and mouse only (clarification 1).

## Controls

| Action | Keyboard | Mouse |
|--------|----------|-------|
| Swing (unchanged) | Space, pressed | Left button, pressed |
| Load | Shift (either), held | Right button, held |

A loaded swing is a swing pressed while the load control is held. Keyboard and mouse may be mixed
(for example, hold Shift and click). The web shell cancels the browser context menu on the game
canvas so the right button can be held.

## Load lifecycle (input layer)

> **Partly superseded by spec 007**: a swing within a short grace after letting go now keeps the load.
> See [load-model.md](../../007-load-timing-tradeoff/contracts/load-model.md).

```text
idle --load just pressed, state is Ready or PitchInFlight--> holding(start_step = rule step)
holding --load released--> idle
holding --pause, title, round end, or pitch resolved--> idle
holding --swing pressed in PitchInFlight--> SwingRequested { fixed_step, load_started_step: Some(start_step) } -> idle
idle --swing pressed in PitchInFlight--> SwingRequested { fixed_step, load_started_step: None }
```

- Only a fresh press starts a load (`just_pressed`); key repeat and a held key across a pause never
  start or restart one.
- If the load and the swing go down on the same rule step, `held = 0`: the swing is unloaded.
- A load held through the end of the window produces no swing; the pitch expires as a no-swing.
- Loading is never a swing (FR-020).

## Load gauge (presentation, FR-019)

> **Superseded by spec 007**: the Building, Full and Stale phases below are now Tap, Perfect and Over,
> with two notches. See
> [load-feedback.md](../../007-load-timing-tradeoff/contracts/load-feedback.md).

Shown at the bottom center, in the timing-meter zone, only while a load is held and before the swing
resolves. It is a themed track with:

| Phase | Fill | Marker | Text |
|-------|------|--------|------|
| Building | Grows from empty to the FULL mark | none | `LOAD` |
| Full | Full, accent fill | Notch at the FULL mark | `FULL` |
| Stale | Full, fading back toward half | Striped or hatched fill | `STALE` |

Readable without color: each phase has its own text and pattern. Uses the existing surface, text, and
timing roles; no new theme tokens are required. The gauge reads the same rule-clock steps as the rules
(`clock.step - start_step`), so what it shows at the swing matches the load state the rules compute.
