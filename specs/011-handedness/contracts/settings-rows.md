# Contract: The Batter and Pitcher Rows, the Round's Match-up, and Storage

Extends spec 010's [view-after-hit.md](../../010-hit-feel/contracts/view-after-hit.md) `Settings on a short screen` and spec 006's
[touch-ui.md](../../006-touch-mobile-controls/contracts/touch-ui.md). Reasons in [research.md](../research.md) R5 to R7.

## The rows

- **Batter**: `Right` or `Left`. **Pitcher**: `Right` or `Left`. Both after Ball flight, Batter first. Each steps both ways and
  wraps, by keyboard (Left/Right), mouse and touch (the arrows), like Ball flight.
- Right after Restore defaults.
- Focus order: Theme, Volume, Interface size, Reduced motion, Camera, Ball flight, Batter, Pitcher, Camera shake, Timing meter,
  Touch zones (touch only), then Back and Restore defaults.
- On a short screen, two columns: six and five with touch, six and five without. At the Large size under 600 high, the rows sit
  closer still. Touch buttons stay at least 44 px.

## The round's match-up

| When | Match-up used |
|---|---|
| Start, Play again, Restart | Taken from the settings at that moment |
| During the round, Settings changed from the pause menu | The round's own, unchanged |
| The next round | The new settings |

While a round is paused and a row's setting differs from the round's, its value reads `Left, next round` or `Right, next round`.
On the title it reads `Left` or `Right`.

## Storage

Version 8 adds `"batter_hand": "right" | "left"` and `"pitcher_hand": "right" | "left"`.

| Stored value | Result |
|--------------|--------|
| Versions 1 to 7 | Every field as that version reads today; both hands right |
| Version 8 | Each field; a missing or unknown hand reads as right, the rest kept |
| Version 0 or above 8, or not readable | All defaults |

## Rules the tests enforce

- Every screen of spec 009's list, every theme and size, every value of every row: the panel fits, and touch buttons are at least 44 px
  (SC-007).
- The rows step both ways by key, click and tap, and their values are saved at once.
- A v0.4.0 save (version 7) opens with both hands right and every other field and best score kept. An unknown hand reads as right.
- Changed while paused: the round in progress keeps its batter and pitcher to its last pitch; the next round uses the new ones; the
  row shows "next round" only while it differs.
- The first pitch after switching both hands to Left is at most 50 ms slower than the second, in the test browser (SC-004).
