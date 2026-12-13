# Contract: Touch Input

**Covers**: FR-001–FR-006, FR-003a–c, FR-019; US1, US2. Data types in [data-model.md](../data-model.md).

## Where it runs

`map_swing_input` (in `presentation/input.rs`, before `GameRulesSet`) builds a `TouchFrame` from
`Touches`, steps `TouchGestures`, and ORs the resulting `TouchSignals` into the existing signals:

```text
load buttons  = keyboard Shift | right mouse button | touch (load_just_pressed, load_held)
swing request = Space just pressed | left click just pressed | touch swing_pressed
```

Everything after that is today's code: `LoadControl::update`, then a `SwingRequested` only while the
round is `PitchInFlight`, carrying `LoadControl::take_for_swing()`.

## Classification

| Touch starts… | Class |
|---------------|-------|
| inside a visible `TouchControl` node | `Control` |
| touch controls not shown, or rotate overlay up | `Control` |
| left of the middle, `TouchZones = LeftLoads` | `Load` |
| right of (or on) the middle, `LeftLoads` | `Swing` |
| left of (or on) the middle, `RightLoads` | `Swing` |
| right of the middle, `RightLoads` | `Load` |

A touch keeps its class until it ends or is canceled, wherever it moves.

## Signals, frame by frame

| Event this frame | `load_just_pressed` | `load_held` | `swing_pressed` |
|------------------|---------------------|-------------|-----------------|
| `Load` touch starts | true | true | – |
| `Load` touch held | – | true | – |
| last `Load` touch released or canceled | – | false | – |
| one of two `Load` touches released | – | true | – |
| `Swing` touch starts | – | (unchanged) | true |
| `Swing` touch held, moved, released | – | – | – |
| `Swing` touch canceled | – | – | – (never a swing) |
| `Control` touch, any event | – | – | – |

## Rules the existing code already gives touch

| Situation | Result | Why |
|-----------|--------|-----|
| Load touch starts while Ready or PitchInFlight | load starts at that rule step | `LoadControl::update` |
| Load touch already down when the pitch becomes Ready | no load until lifted and touched again | only a fresh press starts a load |
| Load touch lifted or canceled | load ends, no swing | `held` false clears it |
| Round paused (button, hidden page, portrait) | load ends | state leaves Ready/PitchInFlight |
| Load and swing touches start on the same frame | unloaded swing | load read first, same step gives held = 0 |
| Swing touch during Ready, Result, menus | nothing | swing only in PitchInFlight |
| Tap on Start, Resume, Play again, Restart | that action only, no swing | state is read before UI requests apply |
| Tap on the pause control mid-pitch | pause only | `Control` class |
| Several swing touches in one pitch | one swing | the rules accept one swing per pitch |
| Keyboard, mouse and touch mixed | each works; signals are ORed | FR-019 |

## Button presses by touch (widgets)

`update_buttons` also fires the topmost enabled visible button under any touch that **starts** this
frame (logical position × window scale factor, the physical hit test the mouse uses). A button shows
pressed while a touch that started on it stays inside it. Touch never sets `hovered`. A touch that
fires a button is not reused by gameplay: in-round, the only button is the pause control, which is a
`TouchControl`.

## Tests (pure unless noted)

- Classification for each row of the table, both `TouchZones` values, the exact middle, and with touch
  controls off.
- A load touch that slides into the swing half never swings; a swing touch that slides into the load
  half never loads.
- Two load touches: releasing one keeps the load; releasing both ends it.
- Canceled swing and load touches produce no swing.
- Same-frame load and swing starts give an unloaded swing (app test, Load column None).
- App tests feeding `TouchInput` through Bevy's touch system: a full 10-pitch touch round reaches
  Results; a touch load gives the same `LoadTiming` as Shift with the same steps; a touch on the pause
  control mid-pitch pauses with no swing; taps on Title, Paused and Results buttons fire their actions;
  the tap on Start does not swing; `MouseButton` and keyboard resources are untouched by touches.
