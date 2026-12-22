#!/usr/bin/env python3
"""Makes the bat's hit sounds into assets/audio/ (spec 012 research R4).

    python3 scripts/bat_sounds.py [folder]

Standard library only, no samples or recordings, and the same bytes every time. To change a sound,
change its numbers in SOUNDS and run it again; `cargo test` checks the files against
specs/012-wood-aluminum-bats/contracts/bat-sounds.md.

A bat's sound is a sum of notes, each dying away at its own pace, and a burst of noise for the
knock. Wood is mostly knock, with its three low bending notes gone at once. Aluminum is the hollow
barrel ringing like a hoop near 2,250 Hz, as two notes a few hertz apart.
"""

import math
import random
import struct
import sys
import wave
from pathlib import Path

RATE = 22_050
PEAK = 0.89  # The loudest a sample may be: about -1 dB.

# notes: (hertz, strength, seconds to fall by 30 dB)
# noise: (strength, seconds to fall by 30 dB, lowest hertz, highest hertz)
# loudness: the loudest 50 ms, in dB. length: seconds, the last fifth of it a fade.
SOUNDS = {
    # A short, dry crack.
    "wood_hit": {
        "notes": [(215, 0.50, 0.050), (670, 0.55, 0.045), (1250, 0.45, 0.035)],
        "noise": (1.6, 0.032, 700, 6500),
        "loudness": -13.7,
        "length": 0.16,
    },
    # Fuller and deeper, with a sharper start.
    "wood_sweet": {
        "notes": [(165, 0.85, 0.085), (520, 0.80, 0.070), (1080, 0.55, 0.050)],
        "noise": (2.1, 0.030, 900, 9000),
        "loudness": -13.4,
        "length": 0.20,
    },
    # Thin and dull: a knock, with less noise.
    "wood_foul": {
        "notes": [(330, 0.45, 0.060), (820, 0.75, 0.065), (1480, 0.35, 0.040)],
        "noise": (0.6, 0.025, 400, 2600),
        "loudness": -11.4,
        "length": 0.16,
    },
    # The ping, about half a second (the owner's pick over one half as long, 2026-12-21).
    "aluminum_hit": {
        "notes": [(2247, 1.0, 0.50), (2253, 0.55, 0.52), (3910, 0.30, 0.22), (5480, 0.16, 0.12)],
        "noise": (0.9, 0.012, 1500, 9000),
        "loudness": -15.7,
        "length": 0.62,
    },
    "aluminum_sweet": {
        "notes": [(2247, 1.0, 0.62), (2252, 0.60, 0.64), (3910, 0.55, 0.36), (5480, 0.32, 0.22)],
        "noise": (1.2, 0.012, 1500, 9500),
        "loudness": -15.0,
        "length": 0.69,
    },
    # Lower and rough: notes far enough apart to rattle.
    "aluminum_foul": {
        "notes": [(1610, 1.0, 0.21), (1684, 0.80, 0.20), (2530, 0.45, 0.13), (640, 0.45, 0.06)],
        "noise": (0.9, 0.025, 600, 5000),
        "loudness": -11.4,
        "length": 0.30,
    },
}


def fall(seconds):
    """How much is left after each sample, for a fall of 30 dB in `seconds`."""
    return 10 ** (-30 / 20 / (seconds * RATE))


def noise_band(count, low, high, seed):
    """White noise between two pitches, by a one-pole filter at each end, twice."""
    source = random.Random(seed)
    samples = [source.uniform(-1, 1) for _ in range(count)]
    for _ in range(2):
        for hertz, keep_low in ((high, True), (low, False)):
            share = 1 - math.exp(-2 * math.pi * min(hertz, RATE * 0.49) / RATE)
            smooth = 0.0
            for i, sample in enumerate(samples):
                smooth += share * (sample - smooth)
                samples[i] = smooth if keep_low else sample - smooth
    strongest = max(map(abs, samples))
    return [sample / strongest for sample in samples]


def loudest_50_ms(samples):
    window = int(0.05 * RATE)
    total = [0.0]
    for sample in samples:
        total.append(total[-1] + sample * sample)
    return max(total[i + window] - total[i] for i in range(len(samples) - window + 1)) / window


def decibels(power):
    return 10 * math.log10(power)


def ring(samples):
    """Seconds to the last 5 ms within 30 dB of the loudest 5 ms."""
    window = int(0.005 * RATE)
    levels = [
        sum(x * x for x in samples[i : i + window]) / len(samples[i : i + window])
        for i in range(0, len(samples), window)
    ]
    floor = max(levels) / 1000
    return max(i for i, level in enumerate(levels) if level >= floor) * window / RATE


def make(name, notes, noise, loudness, length):
    count = int(length * RATE)
    samples = [0.0] * count
    for hertz, strength, seconds in notes:
        left = fall(seconds)
        for i in range(count):
            samples[i] += strength * left**i * math.cos(2 * math.pi * hertz * i / RATE)
    strength, seconds, low, high = noise
    left = fall(seconds)
    for i, sample in enumerate(noise_band(count, low, high, seed=name)):
        samples[i] += strength * left**i * sample
    fade = count // 5
    for i in range(fade):
        samples[count - 1 - i] *= i / fade

    # To the loudness asked for. A knock too sharp to fit is rounded off, never cut, so the gain is
    # found by halving the gap.
    def at(gain):
        return [PEAK * math.tanh(gain * sample / PEAK) for sample in samples]

    low, high = 0.0, 100.0
    for _ in range(40):
        gain = (low + high) / 2
        if decibels(loudest_50_ms(at(gain))) < loudness:
            low = gain
        else:
            high = gain
    return at(low)


def main():
    folder = Path(sys.argv[1] if len(sys.argv) > 1 else Path(__file__).parent.parent / "assets/audio")
    print(f"{'':24}{'rings':>8}{'loudest 50 ms':>16}{'peak':>8}{'bytes':>8}")
    for name, numbers in SOUNDS.items():
        samples = make(name, **numbers)
        path = folder / f"{name}.wav"
        with wave.open(str(path), "wb") as file:
            file.setnchannels(1)
            file.setsampwidth(2)
            file.setframerate(RATE)
            file.writeframes(b"".join(struct.pack("<h", round(x * 32_767)) for x in samples))
        print(
            f"{name:24}{ring(samples) * 1000:5.0f} ms{decibels(loudest_50_ms(samples)):13.1f} dB"
            f"{max(map(abs, samples)):8.2f}{path.stat().st_size:8}"
        )


if __name__ == "__main__":
    main()
