# Data Model: Wood and Aluminum Bats

## Bat (settings and drawing)

What the batter holds. Never read by the rules.

| Field | Values | Default |
|---|---|---|
| `material` | Wood, Aluminum | Wood |
| `wood_color` | Natural, Brown, Cherry, Mahogany, Walnut, Black | Natural |
| `aluminum_color` | Silver, Black, Blue, Red | Silver |
| `aluminum_shape` | One-piece, Two-piece | One-piece |

**Derived**: the color shown is the material's own. The shape is the picked one for aluminum and always one-piece for wood. Both colors
and the shape are kept while the other material is used.

**Transitions**: each field steps through its values both ways and wraps. Restore defaults sets all four. A change shows at once and
applies to the round in progress.

## Bat look (drawing)

| Part | From | Material |
|---|---|---|
| Grip part, knob included | The shape list, up to 0.30 | Wood's color, or the black grip |
| Body, one-piece or two-piece | The shape list, from 0.30 to 1.0 | Wood's color, or the metal |

The shape list is (distance from the bottom hand's end of the bat, radius), in lengths of the bat ([research.md](research.md) R1). Its
rules: distances never go back; the last point is at 1.0 with radius 0; past the knob the radius is at most 0.03 up to 0.4 and 0.055
after it; the knob is at most 0.05 below 0 and narrower than a hand.

## Bat sounds

| Sound | Wood | Aluminum | Replaces |
|---|---|---|---|
| Ordinary hit | `wood_hit.wav` | `aluminum_hit.wav` | `contact.wav` |
| Sweet-spot hit | `wood_sweet.wav` | `aluminum_sweet.wav` | `sweet_spot.wav` |
| Foul | `wood_foul.wav` | `aluminum_foul.wav` | `foul.wav` |

During User Story 2 only, aluminum has a second set, `aluminum_modern_*.wav` (research R4).

## Player settings (storage, changed)

`derby.settings` version 9 adds:

| Field | Stored as |
|---|---|
| `bat` | `"wood"`, `"aluminum"` |
| `wood_color` | `"natural"`, `"brown"`, `"cherry"`, `"mahogany"`, `"walnut"`, `"black"` |
| `aluminum_color` | `"silver"`, `"black"`, `"blue"`, `"red"` |
| `aluminum_shape` | `"one_piece"`, `"two_piece"` |

A missing or unknown value is that field's default, the rest kept. Versions 1 to 8 are read as today, with the default bat. Best scores
are unchanged.

## Settings rows (interface, changed)

| Row | Values | Place |
|---|---|---|
| Bat | Wood, Aluminum | Customization tab, first |
| Bat color | The material's colors | Customization tab, second |
| Bat shape | One-piece, Two-piece | Customization tab, third; only for aluminum |

The **Settings tab** list becomes General, Customization, Video, Audio.
