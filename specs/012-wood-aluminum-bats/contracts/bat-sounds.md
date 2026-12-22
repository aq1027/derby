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

A home run has no sound of its own: the hit is all that is heard. A hit's sound starts when it does today. The pitch and swing
whooshes play when they do today, 12 dB quieter.

## In Settings

- Changing Bat plays the new bat's ordinary hit once. Changing Volume plays the picked bat's. Both at once play it once.
- Bat color and Bat shape are silent. Nothing plays when muted or at 0%, and nothing plays when the saved settings are read.

## The files

- Mono, 16-bit, 22,050 Hz WAV, at most 30 KB each, made by `scripts/bat_sounds.py`, which gives the same bytes every time.
- Recorded in `assets/README.md` and listed in `web/service-worker.js`; the three replaced files are taken out of both and of `assets/`.
- All are loaded before the title. One that does not load shows the game's failure screen, as today.

| | Wood | Aluminum |
|---|---|---|
| Rings (to 30 dB below its loudest) | Ordinary and sweet spot at most 120 ms | Ordinary and sweet spot at least twice wood's; foul longer than wood's. Ordinary: 0.40 to 0.60 s |
| Starts | At half its loudest within 2 ms, as today's do | The same |
| Loudest 50 ms | Within 3 dB of today's sound of the same kind: −14.7 dB ordinary, −14.4 dB sweet spot, −8.7 dB foul | The same |

The pitch and swing whooshes are the same recordings at a quarter of their strength. Their loudest 50 ms is at least 3 dB below that of
every bat sound. `home_run.wav` is taken out of `assets/`, `assets/README.md` and `web/service-worker.js`.

## The ping

The owner picked the classic ping by ear on 2026-12-21, over a modern one half as long (research R4). There is no Ping row and no
`aluminum_modern_*` file.

## Rules the tests enforce

- Each result and bat gives the sounds in the first table.
- A home run gives only the hit's sound, and both whooshes are at least 3 dB below every bat sound.
- Each file keeps the table of the files; the offline list names every sound the game loads and no other.
