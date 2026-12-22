# Contract: Hit Readout

How each result is shown. Implemented in `src/presentation/ui/hud.rs`, `src/presentation/ui/screens.rs`,
and `src/presentation/animation.rs`, using the spec 002 roles and tokens in every theme.

## Callout (FR-022)

| Result | Headline | Detail line |
|--------|----------|-------------|
| Fair, not a home run | Hit type in capitals: `GROUNDER`, `LINE DRIVE`, `FLY BALL`, `POP-UP` | `Left-center  \|  362 ft  \|  +90` |
| Home run | `HOME RUN!` | `Left line  \|  402 ft  \|  +200` |
| Foul | `FOUL` | `Foul  \|  +0` |
| Miss (swung) | `MISS` | unchanged |
| No swing | `NO SWING` | unchanged |
| Sweet spot (any fair result) | Headline as above, plus a `SWEET SPOT` badge on the accent surface | as above |

Zone names: `Left line`, `Left-center`, `Center`, `Right-center`, `Right line`.

The TV Broadcast banner (spec 002 layout token) shows the same headline in its tag and the detail in
its bar. The timing meter keeps its marker and label and adds the load timing on its label row:
`Load: none`, `Load: early`, `Load: full`, or `Load: late`.

The meter track draws the perfect band (research R14) as a nested region on the accent surface,
centered inside the ideal band, `PERFECT_BAND_STEPS / 15` of the half-track either side of center.
For a swing in the perfect band the meter label reads `Perfect` instead of `Ideal`; the marker color
and the callout headline stay those of an ideal swing (FR-029).

## Sweet-spot effects (FR-017, clarification 3)

> **Changed by spec 012**: the hit sounds come from the bat. Wood and aluminum each have an ordinary hit, a sweet-spot hit and a foul
> of their own, in place of `contact.wav`, `sweet_spot.wav` and `foul.wav`, and a home run has no sound of its own. See
> [bat-sounds.md](../../012-wood-aluminum-bats/contracts/bat-sounds.md).

- Plays `sweet_spot.wav` in place of `contact.wav`.
- Contact flash 1.6 times larger and 50% longer; dropped (normal flash) under reduced motion.
- The `SWEET SPOT` badge never relies on color: it is a text badge.

## Landing marker (research R8)

A flat themed mark on the field at `SwingResult.landing`, shown from first landing until the next
pitch: a ring for fly balls and pop-ups, a dash for line drives, a dot for grounders (at the rest
point), and an X for fouls. Not shown for a miss or a no-swing.

## Results table (FR-023)

Seven columns, as shares of the row:

| Column | Header | Content | Width |
|--------|--------|---------|-------|
| 1 | `#` | Pitch number | 6% |
| 2 | `Timing` | Early, Ideal, Late, Foul, Miss, No swing | 14% |
| 3 | `Hit` | Grounder, Line drive, Fly ball, Pop-up, Home run, Foul, or a dash | 16% |
| 4 | `Direction` | Zone name, or a dash | 18% |
| 5 | `Load` | None, Early, Full, Late; `Full*` marks a sweet spot | 12% |
| 6 | `Distance` | `362 ft`, or a dash | 18% |
| 7 | `Points` | `+90` | 16% |

No text wraps at 960x540 in any theme or interface size (spec 002 SC-006 still applies).

Layout (owner decision, 2026-12-12, during T049): the round summary (score, home runs, longest hit,
best or NEW BEST) moves from a column beside the table to one row above it, so the table spans the
panel. Beside the summary the table got about 600 px at 960x540, leaving the Direction column about
108 px for `Right-center` (about 144 px in the body face, 228 px in Arcade's pixel face). Word columns
(Timing, Hit, Direction, Load) use the body face; `#`, Distance, and Points keep the theme's numeral
face. The panel is taller; T050 checks it at 960x540 in every interface size.
