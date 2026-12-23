# Contract: View After a Hit, and Room in Settings

Extends spec 005's [camera-setting.md](../../005-plate-view-camera/contracts/camera-setting.md), spec 009's
[camera-height.md](../../009-plate-view-clarity/contracts/camera-height.md) and spec 006's
[touch-ui.md](../../006-touch-mobile-controls/contracts/touch-ui.md) `Compact layout`. Numbers in [data-model.md](../data-model.md).

## The setting

> **Changed by spec 011**: settings version 8 went to the batter's and pitcher's hands, so `hit_view` takes version 9 when this is
> built: versions 1 to 8 then read as `follow`. Settings is also in tabs now, with Camera in Video and Ball flight in General, so
> the row can no longer sit between them and a tab has to be picked for it. See [settings-rows.md](../../011-handedness/contracts/settings-rows.md).

> **Changed by spec 012**: settings version 9 went to the bat, so `hit_view` takes version 10 when this is built: versions 1 to 9 then
> read as `follow`. There are four tabs now. See [customization-tab.md](../../012-wood-aluminum-bats/contracts/customization-tab.md).

> **Changed by spec 013**: settings version 10 went to the team color and the skin tone, so `hit_view` takes version 11 when this is
> built: versions 1 to 10 then read as `follow`. See [team-and-skin.md](../../013-better-player-models/contracts/team-and-skin.md).

- Row "After a hit": `Follow camera` or `Side view`, between Camera and Ball flight. It steps both ways and wraps, by keyboard, mouse and touch.
- Follow camera by default and after Restore defaults.
- It can be changed while the side view is used for everything. It then shows its value and does nothing until the plate view is back.
- Settings are saved as version 8, which adds `"hit_view": "follow" | "side"`. Version 7 has `ball_flight` and is already saved on the
  owner's devices, so it is not changed again.

| Stored value | Result |
|--------------|--------|
| Versions 1 to 7 | Every field as that version reads today; `follow`, even if a stray `hit_view` is present |
| Version 8 | Each field; an invalid one falls back to its own default |
| Version 0 or above 8, or not readable | All defaults |

## The view, with Side view chosen and the plate view used

> **Changed by spec 011**: for a left-handed batter the side view is seen from the mirror of its spot, on the third-base side, so it
> still faces the batter's front. See [mirror-figures.md](../../011-handedness/contracts/mirror-figures.md).

| Moment | Shown |
|--------|-------|
| Windup, pitch, swing | Behind the plate, at the chosen height |
| Contact, and 0.15 s after | Behind the plate: the follow camera as it is today |
| Then, until the next pitch's pause begins | The side view, following the ball as it does today |
| The next pitch's pause, 0.25 s before the windup | Behind the plate |
| A miss, or a pitch let go | Behind the plate throughout |

- It cuts. It never sweeps.
- Everything drawn differently in the two views changes with the cut: the ball's size, the contact flash, the catcher, the strike zone box.
- With reduced motion the cut comes as soon as the contact hold ends, in place of the still shot.
- Shake follows the shown view.
- While the plate view is shown, C flips the camera setting and H steps the height, as today, also during a hit.
- While the side view is shown only because of this setting, C goes back to the plate view for the rest of that hit, and H does nothing.
  Neither saves anything. C once more works as today. (To be judged in the playtest.)
- Neither key changes "After a hit". The next pitch is always seen in the view the settings say.
- Changed from the pause menu during a hit, "After a hit" and Camera take effect at once.
- Pause during a hit keeps the shown view. Restart and the title go back to the settings' view at once.
- After the last swing the hit is shown the same way, then the results.

## Settings on a short screen

> **Changed by spec 011**: the two columns now hold only the shown tab's rows: three and two for General with touch and for Video,
> one for Audio. Focus goes through the three tabs first, then the rows as below. The fit is checked on nine screens, not four.
> See [settings-rows.md](../../011-handedness/contracts/settings-rows.md).

Under 540 high:
- The heading is at the left of the top line, with Back and Restore defaults at its right.
- The panel takes the full width. No volume bar, no preview.
- Rows in two columns: five and five with touch, five and four without. Focus goes down the left column, down the right, then Back, then Restore defaults.

Under 600 high the rows sit closer together. At 600 and above, only the new rows are different.

## Rules the tests enforce

- The table above, as a pure function, for each combination of settings, reduced motion and moment.
- With Side view chosen: every hit of the sample is in view at 16:9, 4:3 and the phone sizes, from contact until it ends, and the plate
  view is back before every windup (SC-008).
- C and H during a hit, before the cut, after it, and after C has dropped it. The saved settings change only where the text above says.
- With Side view chosen, both views are still drawn while the game prepares, so the first cut does not pause.
- Follow camera chosen: every pose is the same as without the setting.
- Side view used for everything: both choices give the same view.
- The storage table, and that a v0.3.0 save keeps every choice.
- Settings fits: four screens, four themes, three sizes, with every value of every row. Nothing leaves the panel or overlaps, and
  touch buttons are at least 44 pixels (SC-009).
