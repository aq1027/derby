# Contract: The Bat's Sounds

Replaces the three hit sounds in spec 003's [hit-readout.md](../../003-hitting-model/contracts/hit-readout.md). Reasons in
[research.md](../research.md) R4 and R7.

## Which sound plays

| Result | Sound, from the bat in the settings at that moment |
|---|---|
| In play or home run, not on the sweet spot | Ordinary hit |
| In play or home run, on the sweet spot | Sweet-spot hit, in its place |
| Foul | Foul |
| Miss | None |

The home run sound still follows the hit's. The pitch and swing sounds do not change. A hit's sound starts when it does today.

## In Settings

- Changing Bat plays the new bat's ordinary hit once. Changing Volume plays the picked bat's. Both at once play it once.
- Bat color and Bat shape are silent. Nothing plays when muted or at 0%, and nothing plays when the saved settings are read.

## The files

- Mono, 16-bit, 22,050 Hz WAV, at most 30 KB each, made by `scripts/bat_sounds.py`, which gives the same bytes every time.
- Recorded in `assets/README.md` and listed in `web/service-worker.js`; the three replaced files are taken out of both and of `assets/`.
- All are loaded before the title. One that does not load shows the game's failure screen, as today.

| | Wood | Aluminum |
|---|---|---|
| Rings (to 30 dB below its loudest) | Ordinary and sweet spot at most 120 ms | Ordinary and sweet spot at least twice wood's; foul longer than wood's. Ordinary: classic 0.40 to 0.60 s, modern 0.20 to 0.32 s |
| Starts | At half its loudest within 2 ms, as today's do | The same |
| Loudest 50 ms | Within 3 dB of today's sound of the same kind: −14.7 dB ordinary, −14.4 dB sweet spot, −8.7 dB foul | The same |

## Choosing the ping (User Story 2 only)

A temporary Ping row (Classic, Modern) on the Customization tab, not saved, for both materials. Changing it plays the
picked ping's ordinary hit once. The owner picks; then the row, the setting and the other
version's files are removed. A released build has no Ping row and no `aluminum_modern_*` file.

## Rules the tests enforce

- Each result and bat gives the sounds in the first table.
- Each file keeps the table of the files; the offline list names every sound the game loads and no other.
