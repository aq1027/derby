# Contract: Team Color, Skin Tone and Storage

Extends spec 012's [customization-tab.md](../../012-wood-aluminum-bats/contracts/customization-tab.md). Reasons in
[research.md](../research.md) R6 to R8.

## The tab

- Rows, in order: Bat, Bat color, Bat shape, **Team color**, **Skin tone**. The new two step both ways and wrap, by keyboard, mouse
  and touch.
- Bat shape keeps its empty place for wood, so nothing moves when Bat changes.
- On a compact screen the bat's three rows are on the left, Team color and Skin tone on the right.
- Neither new row says "next round": the colors change at once.

## The pictures

- Under the rows, on one line, in the middle: the bat's picture as it is today, and the batter's to its right.
- The batter's shows the helmet, head and shoulders in the picked team color and skin tone, for the picked hand, with a thin lighter
  edge.
- It is 80 node pixels square (`Val::Px`, before `UiScale`) on every screen. The bat's keeps its size.
- Both change on the same frame as the rows' values. Both are on the Customization tab only, are not buttons and not focus stops.
- A color set for the theme never changes either.

## Storage

Version 10 adds `team_color` and `skin_tone`, with the values in [data-model.md](../data-model.md).

| Stored value | Result |
|--------------|--------|
| Versions 1 to 9 | Every field as that version reads today; Blue and Light |
| Version 10 | Each field; a missing or unknown value is its default, the rest kept |
| Version 0 or above 10, or not readable | All defaults |

## Rules the tests enforce

- The fit test over four tabs and both materials, with the two new rows and both pictures: every screen of the fit list, theme, size
  and value. The bat's picture is at least as big as spec 012 asks, and the batter's is square and at least 50 pixels.
- Focus goes from Bat color (wood) or Bat shape (aluminum) through Team color and Skin tone to Back.
- The batter's picture is first drawn behind the loading screen, then again only when a pick or the hand changes, and differs for
  each value.
- Restore defaults resets both from any tab.
- Each value is saved at once; a v0.6.0 save (version 9) opens with both defaults and every other field and best score kept.
- By keyboard, mouse and touch: from the title to a new team color and skin tone, and Back (SC-008).
- The first change of a pick, and the first pitch and first swing after it, are at most 50 ms slower than the second (SC-010).
