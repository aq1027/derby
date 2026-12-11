# Contract: Theme Tokens

Every theme MUST define every token below. UI code reads tokens through roles; it never holds its own
colors, sizes, or spacing (FR-002, SC-001).

## Required tokens

### Palette
| Token | Use |
|-------|-----|
| `backdrop_dim` | Full-screen overlay behind menu panels (includes alpha) |
| `surface` | Panel and HUD background |
| `surface_raised` | Table header, stepper track, sample preview |
| `surface_text` | Primary text on `surface` / `surface_raised` |
| `muted_text` | Secondary text (captions, units) |
| `accent` | Primary button background, highlights, NEW BEST badge |
| `accent_text` | Text on `accent` |
| `secondary` | Second highlight: Broadcast's red tag blocks (score bug tag, result banner tag) |
| `secondary_text` | Text on `secondary` |
| `focus_ring` | Keyboard focus outline |
| `danger` | Load-failure heading |
| `border_color` | Panel and control borders |
| `timing.early/ideal/late/foul/miss/home_run` | Callout label, meter marker, results table timing cell |

### Layout
`layout`: `Cards` (scoreboard card top-left, callout card top-center) or `Broadcast` (one-bar score
bug `[DERBY][PITCH 3/10][SCORE 245][HR 1]` top-left, and a result banner with the headline on a
`secondary` tag followed by the timing label and "412 FT  +203 PTS"). Both use the same HUD zones
from `contracts/ui-screens.md`; only TV Broadcast uses `Broadcast`.

### Type
| Token | Reference size at 1280x720 | Use |
|-------|----------------------------|-----|
| `display` | 64 | Result callout headline, results score |
| `heading` | 40 | Screen headings |
| `title` | 26 | Scoreboard numerals, panel subheadings |
| `body` | 20 | Menu rows, table rows |
| `caption` | 15 | Controls reminder, units, hints |

Each theme maps `heading_font`, `numeral_font`, and `body_font` to a bundled face or the default face.
Sizes may vary by up to ±20% per theme to suit the face, but the order display > heading > title >
body > caption must hold.

### Space and edges
- `space.xs/sm/md/lg/xl`: increasing; reference 4 / 8 / 12 / 20 / 32 px.
- `edges.radius`, `edges.border_width`, `edges.strip_width` (0 when unused), `edges.shadow_offset`
  (0 when unused).

### Component states
`button.{default,hover,pressed,focused,disabled}.{background,text,border}` for primary and secondary
buttons, and the same set for steppers and toggles. `focused` must add a visible `focus_ring` outline of
at least 2 px in every theme.

## Contrast rules (tested)

Using WCAG 2.x relative luminance, blending translucent surfaces over both the darkest and lightest
field colors in `src/presentation/stadium.rs` and over `backdrop_dim`:

- `surface_text` and `muted_text` on `surface` and `surface_raised` ≥ 4.5:1.
- `accent_text` on `accent` ≥ 4.5:1.
- `secondary_text` on `secondary` ≥ 4.5:1.
- Every `timing.*` color on `surface` and `surface_raised` ≥ 4.5:1, because timing colors are used
  for body-size text (results table cells, meter labels). The 3:1 large-text allowance applies only
  to the display-size result callout headline and to non-text meter marker shapes. Each timing color
  is always paired with its text label.
- `focus_ring` against `surface` and `backdrop_dim` ≥ 3:1.
- Every button state's text on its background ≥ 4.5:1.

## Theme character (non-normative guide)

| Theme | Character |
|-------|-----------|
| Ballpark Scoreboard | Opaque deep navy panels, warm off-white text, gold accent and frame, bold condensed numerals |
| TV Broadcast | Translucent charcoal bars, white text, colored left strip, square corners, condensed sans; score bug and tagged result banner (`layout: Broadcast`) with red tags and a blue score block |
| Clean Minimal | Dark slate cards, soft white text, one soft field-green accent, rounded corners, hairline borders, dark dim, default face |
| Retro Arcade | Near-black panels, hard offset shadow, neon magenta/cyan, square borders, pixel face |

## Audit (SC-001)

- No color constructor and no numeric `font_size`, `Val::Px(`, or `Val::Percent(` literal appears
  under `src/presentation/ui/`; such values live only in `src/presentation/theme.rs`. Assigning a
  size from a token is allowed. 3D scene materials (`stadium.rs`, the ball in
  `animation.rs`) are out of scope because they are not interface. The grep is in `quickstart.md`.
- `web/index.html` CSS custom properties per `[data-theme]` match the Rust token values (unit test).
