# Asset provenance

The audio files in `audio/` are short, original synthesized sound effects created for this
project. They are mono, 16-bit PCM WAV files at 22,050 Hz. They contain no samples or recordings
from third-party works.

| File | In-game use | Source / license |
|------|-------------|------------------|
| `audio/pitch.wav` | Pitch approach | Original synthesized project asset; no third-party license |
| `audio/swing.wav` | Swing input | Original synthesized project asset; no third-party license |
| `audio/wood_hit.wav`, `audio/aluminum_hit.wav` | A hit off the wood or the aluminum bat | Original synthesized project asset; no third-party license |
| `audio/wood_sweet.wav`, `audio/aluminum_sweet.wav` | A sweet-spot hit, in place of the ordinary one | Original synthesized project asset; no third-party license |
| `audio/wood_foul.wav`, `audio/aluminum_foul.wav` | A foul | Original synthesized project asset; no third-party license |

The bats' sounds are made by `scripts/bat_sounds.py` (2026-12-21, Python standard library only, no
samples), which writes the same bytes every time and holds every number they are made from. Each is
a sum of sine notes that die away at their own pace, plus a short burst of seeded, filtered noise for
the knock, levelled by its loudest 50 ms. Wood is mostly knock, with three low bending notes gone
within about 50 ms. Aluminum rings: two notes a few hertz apart near 2,250 Hz, and two quieter ones
above. The pitches follow published measurements of real bats (spec 012 research R4); no bat, maker
or recording was copied.

`audio/pitch.wav` and `audio/swing.wav` were made 12 dB quieter on 2026-12-21, each sample divided by 4,
so that the bat is heard over them (spec 012). The louder originals are in the git history.

## Players

The batter, the pitcher and the catcher, clothes and gear included, are made for this project, in code:
`src/presentation/body.rs` lists the rings that every part is made from (spec 013). There is no model file,
no picture and no outside source, and no real team's, player's or maker's name, logo, number or uniform
was copied.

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
