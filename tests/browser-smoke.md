# Browser Smoke Test Checklist

## Ten-Swing Round + Restart (T035)

- [ ] Launch the game in a supported browser build (`trunk serve` or release output).
- [ ] Verify the title view appears with a visible **Start Round** action.
- [ ] Start a round and confirm the in-round status shows swing count, score, and home runs.
- [ ] Complete exactly ten distinct swings (one outcome per pitch; no duplicate swing consumption).
- [ ] Confirm the results view appears after swing 10 with score, home runs, and longest hit.
- [ ] Confirm timing feedback text updates with the last result classification.
- [ ] Press **Start Round** on results and verify a fresh round starts at swing 0.
- [ ] During a round, press **Pause** and verify the paused status appears.
- [ ] From paused state, press **Resume** and verify play continues.
- [ ] From paused state, press **Restart Round** and verify score, swings, and result summary reset.

## Timing Feedback, Sound, and Reduced Motion (T044)

Timing is relative to the ball reaching the plate; the ideal band is ±6 fixed steps (±50 ms at 120 Hz).

| Swing timing | Expected banner | Expected sounds | Contact flash | Camera shake |
|--------------|-----------------|-----------------|---------------|--------------|
| Well before the plate, inside the window | `EARLY <distance> ft` (blue) | swing, contact | Blue | Small |
| As the ball reaches the plate | `IDEAL <distance> ft` (green) | swing, contact | Green | Small |
| Ideal timing that clears the fence | `HOME RUN! <distance> ft` (gold) | swing, contact, home run | Gold | Larger |
| Slightly after the plate, inside the window | `LATE <distance> ft` (orange) | swing, contact | Orange | Small |
| First step of the swing window | `FOUL <distance> ft` (gray) | swing, foul | Gray | Small |
| Outside the swing window | `MISS 0 ft` (red) | swing only | None | None |

- [ ] Before the first pitch, the Ready hint shows "Space or click to swing" and the timing guidance.
- [ ] The hint disappears while the pitch is in flight and never blocks input.
- [ ] Each pitch launch plays the pitch sound, and the bright ball and ground shadow are trackable to the plate.
- [ ] After each swing, the banner label matches the table and the summary row shows the same timing label.
- [ ] A tester can name the previous swing's classification before the next pitch begins.
- [ ] Press **M** to mute: active sounds stop and later results are silent; the banner, flash, and score still update.
- [ ] Reload the page: the mute setting persists. Press **M** again and confirm sound returns.
- [ ] Press **V**, or enable the OS reduced-motion preference: contact and home runs cause no camera shake, while the banner, flash, sounds, and score are unchanged.
- [ ] Reload the page: the reduced-motion override persists.
- [ ] With browser storage blocked, settings fall back to defaults and the round still completes.
