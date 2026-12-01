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

## Install, Subpath, and Offline (T046)

Serve the release output from a repository-style subpath, for example by linking `dist/` to
`/tmp/pages/derby` and running `python3 -m http.server --bind 127.0.0.1` from `/tmp/pages`, then
open `http://127.0.0.1:<port>/derby/`. Use `localhost` or `127.0.0.1` so the page is a secure context.

- [ ] The loading region shows "Loading Derby..." with a progress bar, then the title view replaces it.
- [ ] DevTools > Application > Manifest lists name, short name, standalone display, theme color, and 192/512 icons with no errors.
- [ ] The manifest `start_url` and `scope` resolve to the subpath (`/derby/`), not the site root.
- [ ] DevTools > Application > Service workers shows an activated worker scoped to `/derby/` that controls the page.
- [ ] Cache storage holds exactly one `derby-<version>` cache with the shell, manifest, icons, audio, and hashed JS/WASM.
- [ ] The browser offers to install the app; the installed window opens standalone at the subpath.
- [ ] Stop the server (or enable DevTools offline mode) and reload: the title view appears.
- [ ] Offline, complete a full 10-swing round, then restart and start another round.
- [ ] Offline, the mute and reduced-motion settings and the local best persist across reloads.
- [ ] Complete a round: "New local best!" appears only on the results view, and the title shows `Best <score>`.
- [ ] Deploy a build with a new revision: after reload, only the new `derby-<revision>` cache remains.
- [ ] Corrupt or block the `.wasm` file: the loading region shows a failure message and a focused **Retry** button.
- [ ] With browser storage blocked, the round still completes and no record is shown.

## Release Verification Against `contracts/pwa-shell.md` (T056)

Recorded 2026-11-30 against `trunk build --release --public-url ./ --dist <tmp>`, using the stamp step
from `.github/workflows/deploy-pages.yml`. Served at `http://127.0.0.1:8766/derby/` in Chromium
(VS Code integrated browser, Linux, software WebGL2).

| Contract item | Result | Evidence |
|---------------|--------|----------|
| Named loading region before init | Pass | `main#loading` with `role="status"`, "Loading Derby..." and progress bar |
| Relative URLs at a subpath | Pass | All emitted references start with `./`; the game loaded at `/derby/` |
| Failure shows actionable retry | Pass | With a corrupted `.wasm`: "Derby could not start..." plus a focused Retry button |
| No cross-origin services or remote assets | Pass | Every request is same-origin |
| Manifest names, scope, standalone, colors, icons | Pass | `start_url`/`scope` resolve to `/derby/`; 192 and 512 PNG icons |
| Activation claims and removes stale caches | Pass | Bumping the version left only `derby-fedcba987654` |
| Navigation network-first with shell fallback | Pass | With the server stopped, reload served the cached shell |
| Same-origin assets cached, never opaque/cross-origin | Pass | Precache contains shell, icons, audio, and hashed JS/WASM; only `basic` responses are stored |
| Relative registration in secure contexts only | Pass | `register("service-worker.js")`, guarded by `isSecureContext`; scope is `/derby/` |
| Offline: title, full round, restart, persisted best | Pass | Offline relaunch played a full round; "New local best!" then `Best 777` after reload |
| Static `dist/` only, no route fallback | Pass | The workflow uploads `dist/` via `upload-pages-artifact` |
| Build records source revision | Pass | `dist/version.txt` and the SW `CACHE_VERSION` are stamped with the commit SHA |

Not covered in this run (manual install prompt; Firefox, which does not install PWAs on desktop): see T061 and T064.
