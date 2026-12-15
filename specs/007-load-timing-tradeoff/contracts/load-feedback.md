# Contract: Load Feedback

What the player sees of the load: the meter while it is held, the PWR column after the swing, the CRUSHED!
badge, and the results table. Replaces the gauge table in spec 003's
[load-input.md](../../003-hitting-model/contracts/load-input.md). Implemented in
`src/presentation/ui/hud.rs`, `src/presentation/ui/mod.rs`, `src/presentation/ui/screens.rs` and
`src/presentation/figures.rs`.

## Load meter (FR-011)

Same place (bottom center, in the timing-meter zone), same rule: shown only while a load is held and
before the swing resolves. Same 12-segment track, now covering 126 rule steps of hold.

```text
 TAP part        PERFECT part       OVER part
[■][■][■][■] | [■][■][■][■] | [■][ ][■][ ]      word: TAP / PERFECT / OVER
  1   2  3  4  ^  5  6  7  8  ^  9 10 11 12
              notch          notch            (both notches always shown)
```

| Phase | Held (steps) | Lit | Pattern | Word | Tone |
|-------|--------------|-----|---------|------|------|
| Tap | 0–41 | 0–4 | solid | TAP | Muted |
| Perfect | 42–83 | 5–8 | solid | PERFECT | Accent |
| Over | 84+ | 9–12 | over segments striped | OVER | Primary |

Lit segments take the color of the part they sit in, so a long hold reads soft, then green, then red:

| Part | Segments | Fill (`SurfaceRole`) | Color |
|------|----------|----------------------|-------|
| Tap | 1–4 | `LoadLow` | the theme's ideal green, faded halfway into the track |
| Perfect | 5–8 | `LoadGood` | the theme's ideal green |
| Over | 9–12 | `Danger` | the theme's danger red |
| Notches | — | `Mark` | the theme's main text color, apart from every fill |

In every theme the soft fill stands out from unlit segments (contrast at least 2:1), green is brighter
than soft (at least 1.5:1, so the fill also reads in grayscale), and the notch color is well apart from
all three fills.

- The reading comes from `LoadState::from_held`, the rules' own function, so the meter at the swing
  shows the load the swing gets.
- Readable without color: the notches show where the parts are, the stripes mark over, and the word names
  the current part.
- Works in every theme and interface size, with reduced motion (it has no animation), and with keyboard,
  mouse and touch. The touch load zone feeds the same `LoadControl`.

## Batter pose (no new animation)

| Kind | Pose |
|------|------|
| None | stance |
| Tap | stance blended toward the coil by `fraction` |
| Perfect, Over | coil |

The stale sag is removed.

## Readout after the swing (FR-012)

The timing meter's label row shows only `EARLY`, the timing word and `LATE`: no load text. The PWR
column (below) shows the load; the results table names it.

## Power column (FR-012b)

Beside the timing bar, at its right end, inside the after-swing meter: a small upright column of the same
12 segments as the load meter, filled from the bottom, with the label `PWR` beside it.

```text
  [▒]  12   over part: red
  [▒]  11
  [▒]  10
  [▒]   9
  ═══       notch (perfect/over), the notch color
  [■]   8   perfect part: green
  [■]   7
  [■]   6
  [■]   5
  ═══       notch (tap/perfect)
  [■]   4   tap part: soft
  [ ]  ...
  [ ]   1                       PWR
```

| Load at the swing | Column |
|-------------------|--------|
| None (or no swing) | empty |
| Tap | 1–4 lit, soft |
| Perfect | 5–8 lit: 1–4 soft, the perfect segments green |
| Over, Crush | 9–12 lit: soft, green, then the over segments red |

- Lit count is `LoadGaugeReading::after(held)` for the hold at the swing, the live meter's own reading.
- The same part colors and notch color as the load meter. Solid segments, no stripes: the red and the
  notches mark over.
- It shrinks to the timing bar's height; the timing bar keeps its size. It hides with the meter.

## Callout (FR-012a)

| Hit | Headline | Badge |
|-----|----------|-------|
| Fair crush | as today (HOME RUN!, FLY BALL, …) | CRUSHED! (accent surface, the sweet spot badge's slot) |
| Sweet spot | as today | SWEET SPOT (unchanged) |
| Foul crush | FOUL | none |

A callout with a badge stays fully on the screen: where it is too tall to center in its zone (a phone
held sideways), it starts at the top of the zone and grows downward.

The badge enters with the callout. With reduced motion it appears at once. No new sound.

## Results table (FR-012, US3)

Load column words: `None`, `Tap`, `Perfect`, `Perfect*` (a perfect swing, the sweet spot), `Over`,
`Crush`. Same column and width (12%). They must not overlap the Distance column at 863×360 (Playwright
phone) or at 960×540.
