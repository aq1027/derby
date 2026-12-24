# Contract: Rounds, Modes and Best Scores

Extends spec 002's [ui-screens.md](../../002-unified-game-ui/contracts/ui-screens.md) and
[settings-storage.md](../../002-unified-game-ui/contracts/settings-storage.md). Data is in
[data-model.md](../data-model.md).

## Rounds

| Event | Swing count | Score and table | Next |
|-------|-------------|-----------------|------|
| Hit, foul or swinging miss | + 1 | One new row | `Ready`, or `Complete` after the 10th |
| Pitch let go | unchanged | unchanged | `Ready` |
| Press before the release, or after the pitch was let go | unchanged | unchanged | nothing happens |

A load held while a pitch is let go ends with it; the next pitch needs a fresh press (unchanged).

## Wording

| Where | Before | After |
|-------|--------|-------|
| Scoreboard and Settings preview | `Pitch 3 of 10` | `Swing 3 of 10` |
| Broadcast score bug caption | `PITCH` | `SWING` |
| Paused line | `Pitch 3 of 10  \|  Score ...` | `Swing 3 of 10  \|  Score ...` |
| Title best | `Best: 1880` | `Starter best: 1880` (the picked mode) |
| Results best | `Best: 1880` | `Starter best: 1880` (the round's mode) |
| Results heading | `Round Complete` | `Round Complete: Starter` |

The results table keeps its columns and always has 10 swings. Its "No swing" wording is removed.

## Title picker

- `< Starter >` under the heading, above the best score, with the mode's one-line description under it.
- Order: Starter, Medium, Hard. Left and Right wrap around, as in Settings.
- One focus stop, before Start. Enter with nothing focused still starts the round.
- Keyboard: Left and Right while it is focused, Enter or Space steps forward. Mouse and touch: the arrows, at the
  touch target size spec 006 set.
- Changing it updates the best score shown at once, and saves.
- It exists on the title only. The action is refused on every other screen, so a round's mode cannot change.
- Fits with the rest of the title at 960x540 and on a phone held sideways, in every theme and size.

## Storage

> **Changed by spec 009**: settings are now version 6, which adds `camera_height`. Version 5 settings load with every choice
> kept and the height at Middle. See [camera-height.md](../../009-plate-view-clarity/contracts/camera-height.md).

> **Changed by spec 014**: the bests are under `derby.record.park`, `derby.record.park.medium` and `derby.record.park.hard`. The
> older names are kept but no longer read. See [field-and-fence.md](../../014-field-scale/contracts/field-and-fence.md).

| Key | Contents |
|-----|----------|
| `derby.settings` | Version 5: version 4 plus `difficulty` |
| `derby.record` | Starter's best, format unchanged |
| `derby.record.medium`, `derby.record.hard` | The same format |

| Case | Result |
|------|--------|
| Settings version 1 to 4 | Starter; every other field kept |
| Unknown `difficulty` | Starter; every other field kept |
| Damaged record | That mode has no best; the others are unaffected |
| Storage unavailable | The picker works for the session; no best is shown |
| Older game version reads version 5 settings | It uses its defaults, and still finds Starter's best |

## Rules the tests enforce

| Test | Criterion |
|------|-----------|
| Ten swings | Rounds with any mix of pitches let go end with exactly 10 swings and 10 rows (FR-001, FR-002, SC-001) |
| Scoring | The same hit scores the same in every mode (FR-027) |
| Mode sticks | Starter for new and older settings; the last choice after a reload; restart and Play again keep it (FR-024) |
| Best by mode | A round is compared with, shown with and saved to its own mode only (FR-025, FR-026) |
| Picker | Works by keyboard, mouse and touch on the title, and is refused elsewhere (FR-023) |
| No storage | The picker still works for the session, and no best score shows (spec `Edge Cases`) |
