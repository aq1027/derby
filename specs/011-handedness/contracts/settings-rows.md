# Contract: The Batter and Pitcher Rows, the Settings Tabs, the Round's Match-up, and Storage

Extends spec 010's [view-after-hit.md](../../010-hit-feel/contracts/view-after-hit.md) `Settings on a short screen` and spec 006's
[touch-ui.md](../../006-touch-mobile-controls/contracts/touch-ui.md). Reasons in [research.md](../research.md) R5 to R7 and R9.

## The rows

- **Batter**: `Right` or `Left`. **Pitcher**: `Right` or `Left`. Both after Ball flight, Batter first. Each steps both ways and
  wraps, by keyboard (Left/Right), mouse and touch (the arrows), like Ball flight.
- Right after Restore defaults.
- Both are in the General tab (below).

## The tabs (User Story 4)

> **Changed by spec 012**: there are four tabs, General, Customization, Video and Audio. Customization holds Bat, Bat color, Bat shape
> (only for aluminum) and the bat's picture; the other tabs keep their rows. See
> [customization-tab.md](../../012-wood-aluminum-bats/contracts/customization-tab.md).

| Tab | Rows, in order |
|---|---|
| General | Batter, Pitcher, Ball flight, Timing meter, Touch zones (only while touch controls show) |
| Video | Theme, Interface size, Camera, Camera shake, Reduced motion |
| Audio | Volume |

- A line of three buttons under the heading, General, Video, Audio, on every screen. The shown tab is the filled (primary) button;
  the others are secondary. Enter or Space on a focused tab, a click or a tap shows it. Focus stays on that tab's button.
- Only the shown tab's rows are displayed. The others are not drawn and are not focus stops.
- Focus order: General, Video, Audio, the shown tab's rows in order, Back, Restore defaults.
- Settings opens on General the first time in a visit, then on the tab it was left on. Focus opens where it was left if that stop is
  shown, as today, and otherwise on the shown tab's button. A reload starts again from General.
- Back and Restore defaults show on every tab. Restore defaults resets every setting in every tab and keeps the tab shown.
- The preview shows only on the Video tab (it shows Theme and Interface size), beside the rows where they leave it room: at least
  200 node pixels (`Val::Px`, before `UiScale`), and never on a compact screen. On the fit list it is hidden on Video only on the
  1194x834 tablet at the Large size (research R9). Where it is hidden, the rows sit in the middle of the panel.
- On a compact screen a label may wrap at a word break where the controls need its width (research R9).
- On a compact screen (under 540 high), the shown tab's rows split into two columns, the first half rounded up on the left: three
  and two for General with touch and for Video, one for Audio. The volume bar shows except on a compact screen, as in spec 010.
- R5's closer rows, hidden volume bar and 48 px top line at the Large size under 600 high are taken out (R9).

## The fit list

Spec 009's four screens (960x540 without touch; 844x390, 863x360 and 740x360 with touch), computer windows of 1280x720, 1366x768 and
1920x1080 without touch, and tablets of 1024x640 and 1194x834 with touch.

## The round's match-up

| When | Match-up used |
|---|---|
| Start, Play again, Restart | Taken from the settings at that moment |
| During the round, Settings changed from the pause menu | The round's own, unchanged |
| The next round | The new settings |

While a round is paused and a row's setting differs from the round's, its value reads `Left, next round` or `Right, next round`.
On the title it reads `Left` or `Right`.

## Storage

> **Changed by spec 012**: settings are now version 9, which adds the bat. Version 8 settings load with every choice kept and the
> natural wood bat. See [customization-tab.md](../../012-wood-aluminum-bats/contracts/customization-tab.md) `Storage`.

> **Changed by spec 013**: settings are now version 10, which adds the team color and the skin tone, and Customization has a row for
> each. See [team-and-skin.md](../../013-better-player-models/contracts/team-and-skin.md).

Version 8 adds `"batter_hand": "right" | "left"` and `"pitcher_hand": "right" | "left"`.

| Stored value | Result |
|--------------|--------|
| Versions 1 to 7 | Every field as that version reads today; both hands right |
| Version 8 | Each field; a missing or unknown hand reads as right, the rest kept |
| Version 0 or above 8, or not readable | All defaults |

## Rules the tests enforce

- Every screen of the fit list, every theme and size, every tab, every value of every row: the tabs, the shown rows and both buttons
  are inside the panel and the window without covering each other, and touch buttons are at least 44 px (SC-007).
- Each tab shows its rows and no others; the focus order is the tabbed order; Settings opens on General, then on the tab left; Restore
  defaults from any tab resets every setting.
- On the test computer by keyboard and by mouse, and on the test tablet and phone by touch: open Settings, change a row in each tab,
  leave by Back (SC-009).
- The rows step both ways by key, click and tap, and their values are saved at once.
- A v0.4.0 save (version 7) opens with both hands right and every other field and best score kept. An unknown hand reads as right.
- Changed while paused: the round in progress keeps its batter and pitcher to its last pitch; the next round uses the new ones; the
  row shows "next round" only while it differs.
- The first pitch after switching both hands to Left is at most 50 ms slower than the second, in the test browser (SC-004).
