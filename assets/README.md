# Asset provenance

The audio files in `audio/` are short, original synthesized sound effects created for this
project. They are mono, 16-bit PCM WAV files at 22,050 Hz. They contain no samples or recordings
from third-party works.

| File | In-game use | Source / license |
|------|-------------|------------------|
| `audio/pitch.wav` | Pitch approach | Original synthesized project asset; no third-party license |
| `audio/swing.wav` | Swing input | Original synthesized project asset; no third-party license |
| `audio/contact.wav` | Ball contact | Original synthesized project asset; no third-party license |
| `audio/foul.wav` | Foul contact | Original synthesized project asset; no third-party license |
| `audio/home_run.wav` | Home run | Original synthesized project asset; no third-party license |
| `audio/sweet_spot.wav` (18,566 bytes) | Sweet-spot contact, in place of `contact.wav` | Original synthesized project asset; no third-party license |

`audio/sweet_spot.wav` was synthesized on 2026-12-12 with a Python standard-library script (no
samples): 0.42 s of seeded white noise through a one-pole 900 Hz high-pass with a 1 ms attack and
7 ms decay (the crack), plus sine partials at 1,760, 2,637, 3,520, and 5,274 Hz decaying over
20 to 60 ms with a slight downward glide (the ring), a quiet 90 ms noise tail, normalization to
about -1 dBFS, and a 20 ms fade-out. It has almost no energy below 300 Hz, so it has no low thud.

## Fonts

`fonts/` holds three typefaces licensed under the SIL Open Font License 1.1, subset to Basic Latin
plus a few symbols to keep the download small (research R4). Each license travels with its font as
`fonts/OFL-*.txt`. Text not set in these faces, including the whole Clean Minimal theme, uses
Bevy's built-in default font from the Bevy dependency.

| File | Theme / role | Source font | License |
|------|--------------|-------------|---------|
| `fonts/BebasNeue-Regular-subset.ttf` (9,188 bytes) | Ballpark headings and numerals (`FontFace::Display`) | Bebas Neue Regular, (c) 2010 Dharma Type | OFL 1.1, `fonts/OFL-BebasNeue.txt` |
| `fonts/BarlowCondensed-SemiBold-subset.ttf` (16,188 bytes) | Broadcast headings and numerals (`FontFace::Condensed`) | Barlow Condensed SemiBold, (c) 2017 The Barlow Project Authors | OFL 1.1, `fonts/OFL-BarlowCondensed.txt` |
| `fonts/DerbyPixel-Regular-subset.ttf` (7,804 bytes) | Arcade headings and numerals (`FontFace::Pixel`) | Press Start 2P Regular, (c) 2012 The Press Start 2P Project Authors | OFL 1.1, `fonts/OFL-PressStart2P.txt` |

Sources, downloaded 2026-12-11 from the `google/fonts` repository at commit
`97b86ff6f36da243cc5de16185f9e82eebec2970` (SHA-256 of the original files):

- `https://raw.githubusercontent.com/google/fonts/main/ofl/bebasneue/BebasNeue-Regular.ttf`
  (`08e4623805102d819f58601e46e345648846075e363b2ceb23313c2d1c83ec73`)
- `https://raw.githubusercontent.com/google/fonts/main/ofl/barlowcondensed/BarlowCondensed-SemiBold.ttf`
  (`7b619d14bc2327509a9ef32b0890f709626f7ecc9ff61191c2a4314c5499d2d9`)
- `https://raw.githubusercontent.com/google/fonts/main/ofl/pressstart2p/PressStart2P-Regular.ttf`
  (`034c77f1f05ec89421e4a63f0e3a4ca1ecf852cc6d2bf611f126f275728e017d`)

Subset command (fontTools 4.69.1), run once per font:

```sh
pyftsubset <source>.ttf \
  --unicodes="U+0020-007E,U+00B7,U+2013,U+2022,U+25B6,U+25C0,U+2605" \
  --layout-features=kern --no-hinting --name-IDs='*' \
  --output-file=<name>-subset.ttf
```

Code points a font lacks are skipped. Only the pixel face has `◀`, `▶`, and `★`.

Press Start 2P declares the Reserved Font Name "Press Start 2P", and the OFL treats a subset as a
Modified Version, so the subset is renamed "Derby Pixel" (name table IDs 1, 3, 4, 6, and 16 set
to `Derby Pixel`, `Derby Pixel Regular`, or `DerbyPixel-Regular` with fontTools after subsetting).
Its copyright notice and license are kept unchanged. Bebas Neue and Barlow Condensed declare no
Reserved Font Name and keep their names.

The install icons in `web/icons/` are original project artwork generated for this game and are
not sourced from external icon packs.
