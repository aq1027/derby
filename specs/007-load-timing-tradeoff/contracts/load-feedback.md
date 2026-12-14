# Contract: Load Feedback

What the player sees of the load: the meter while it is held, the readout after the swing, the CRUSHED!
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

The timing meter's label row reads `Load: none | tap | perfect | over | crush`.

## Callout (FR-012a)

| Hit | Headline | Badge |
|-----|----------|-------|
| Fair crush | as today (HOME RUN!, FLY BALL, …) | CRUSHED! (accent surface, the sweet spot badge's slot) |
| Sweet spot | as today | SWEET SPOT (unchanged) |
| Foul crush | FOUL | none |

The badge enters with the callout. With reduced motion it appears at once. No new sound.

## Results table (FR-012, US3)

Load column words: `None`, `Tap`, `Perfect`, `Perfect*` (a perfect swing, the sweet spot), `Over`,
`Crush`. Same column and width (12%). They must not overlap the Distance column at 863×360 (Playwright
phone) or at 960×540.
