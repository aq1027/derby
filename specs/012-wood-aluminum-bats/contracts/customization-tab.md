# Contract: The Customization Tab and Storage

Extends spec 011's [settings-rows.md](../../011-handedness/contracts/settings-rows.md). Reasons in [research.md](../research.md) R5 to
R7.

## The tab

> **Changed by spec 013**: Team color and Skin tone come after Bat shape, on the right of a compact screen with all three bat rows on
> the left. With wood, focus goes from Bat color to Team color, not to Back. See [team-and-skin.md](../../013-better-player-models/contracts/team-and-skin.md).

- The tab line is **General, Customization, Video, Audio**. Everything spec 011 says of tabs holds for four.
- Rows, in order: **Bat** (Wood, Aluminum), **Bat color**, **Bat shape** (One-piece, Two-piece). All step both ways and wrap, by
  keyboard, mouse and touch.
- Bat color steps through the picked material's colors, in the order of [data-model.md](../data-model.md). Each material keeps its own.
- Bat shape is shown only for aluminum. For wood it is not drawn, cannot be pressed and is not a focus stop. In one column its place
  stays empty, so nothing moves when Bat changes.
- On a compact screen, Bat and Bat color are on the left and Bat shape on the right.
- None of the three says "next round": the bat changes at once.

## The picture

> **Changed by spec 013**: the batter's picture is to the right of the bat's, and the two together are in the middle. See
> [team-and-skin.md](../../013-better-player-models/contracts/team-and-skin.md).

- Under the rows, in the middle, on every screen: the picked bat lying down, knob to the left, with its color, grip and lip, and a thin
  lighter edge all round.
- It changes on the same frame as the rows' values. It is on the Customization tab only, is not a button and not a focus stop.
- It is 480 node pixels wide (`Val::Px`, before `UiScale`), or as wide as fits, and keeps its proportions.
  A color set for the theme never changes it.

## Storage

> **Changed by spec 013**: settings are now version 10, and 11 is the first version not read. See
> [team-and-skin.md](../../013-better-player-models/contracts/team-and-skin.md) `Storage`.

Version 9 adds `bat`, `wood_color`, `aluminum_color` and `aluminum_shape`, with the values in [data-model.md](../data-model.md).

| Stored value | Result |
|--------------|--------|
| Versions 1 to 8 | Every field as that version reads today; the default bat |
| Version 9 | Each field; a missing or unknown bat value is its default, the rest kept |
| Version 0 or above 9, or not readable | All defaults |

## Rules the tests enforce

- Spec 011's fit test over four tabs, for both materials: every screen of the fit list, theme, size and value. The picture is inside the
  panel, covers nothing, and is at least 300 pixels wide and 34 high.
- With wood, focus goes from Bat color to Back. With aluminum it goes through Bat shape. The panel's size and Back's place are the same
  for both.
- Colors and shape come back after switching material and back; Restore defaults resets all four from any tab.
- Each value is saved at once; a v0.5.0 save (version 8) opens with the default bat and every other field and best score kept.
- By keyboard, mouse and touch: from the title to a red two-piece aluminum bat, and Back (SC-005).
- The first pitch and first hit after changing the bat are at most 50 ms slower than the second (SC-007).
