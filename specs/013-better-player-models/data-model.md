# Data Model: Better Player Models

## Ring and part (drawing)

| Thing | Fields | Rules |
|---|---|---|
| **Ring** | `height` along the shape, `half_width`, `front` and `back` depths | Widths and depths above 0 |
| **Shape** | `rings` from one end to the other; `place` and `turn` in the joint's frame; `hollow`, at one end or not at all | Heights go one way only, except the rings of the hollow end, which go back into the shape. Closed at both ends. A hollow never comes out at the other side |
| **Part** | `joint`, `shapes` (one or more), `finish` (research R4), `side` or none | Hangs on one joint. Its shapes are joined into one mesh with one finish. A part with a side is made twice, as itself and reflected, unless its figure is never reflected (the catcher) |

`place` and `turn` are for shapes that are not on the joint's line or run another way: a brim, an ear, the ear flap, a nose, a
thumb, a shoe. `hollow` is for the pocket of the glove and of the mitt.

A figure is a list of parts. The joints, the poses and the motion are spec 004's and do not change.

## Figures

| Part | Batter | Pitcher | Catcher | Made of |
|---|---|---|---|---|
| Head, neck, ears, nose | yes | yes | yes | Skin |
| On the head | Helmet, one ear flap (has a side) | Cap with a brim | Helmet and mask | Shell in the team color; team cloth; shell in the team color and dark gear |
| Jersey, short sleeves | yes | yes | yes, chest protector over it | Team cloth; dark gear |
| Upper arms, forearms | yes | yes | yes | Skin |
| Hands | Two batting gloves on the bat | Bare throwing hand; glove (has a side) | Bare hand; round mitt with a pocket | Off-white; skin; leather |
| Belt | yes | yes | yes | Dark |
| Seat, thighs, shins | yes | yes | yes, shin guards over the shins | Pants; dark gear |
| Socks | yes | yes | under the guards | Team cloth |
| Shoes | yes | yes | yes | Dark |

## Picks (settings)

| Field | Values, in order | Default | Changes |
|---|---|---|---|
| `team_color` | Blue, Red, Green, Purple, Orange, Black | Blue | The batter's helmet, jersey and socks; the other team, below |
| `skin_tone` | Fair, Light, Tan, Brown, Dark | Light (today's) | All the batter's skin |

**Derived**: the pitcher's cap, jersey and socks and the catcher's helmet, jersey and socks are Red, or Blue when `team_color` is
Red. Their skin is always Light.

**Transitions**: each steps both ways and wraps. Restore defaults sets both. A change shows at once and applies to the round in
progress. Never read by the rules.

## Player settings (storage, changed)

`derby.settings` version 10 adds:

| Field | Stored as |
|---|---|
| `team_color` | `"blue"`, `"red"`, `"green"`, `"purple"`, `"orange"`, `"black"` |
| `skin_tone` | `"fair"`, `"light"`, `"tan"`, `"brown"`, `"dark"` |

A missing or unknown value is that field's default, the rest kept. Versions 1 to 9 are read as today, with both defaults. Best
scores are unchanged.

## Settings rows (interface, changed)

| Row | Values | Place |
|---|---|---|
| Bat, Bat color, Bat shape | Unchanged | Customization tab, first to third |
| Team color | The six above | Fourth |
| Skin tone | The five above | Fifth |
