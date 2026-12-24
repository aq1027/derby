# Browser Smoke Test Checklist

## Ten-Swing Round + Restart (T035)

- [ ] Launch the game in a supported browser build (`trunk serve` or release output).
- [ ] Verify the title view appears with a visible **Start Round** action.
- [ ] Confirm the infield has home plate, three bases around a grass diamond, a round mound, and two foul lines.
- [ ] Check landscape and portrait windows: the camera is close to the infield, the pitcher and batter remain visible, and the pitch travels right to left across roughly a quarter of the screen width or more. Distant outfield cropping is intentional.
- [ ] Hit a ball: after it leaves the infield, the camera follows it into the outfield without losing it behind the HUD or screen edges; pause freezes that view, and the next pitch restores the infield framing.
- [ ] Start a round and confirm the in-round status shows swing count, score, and home runs.
- [ ] Complete exactly ten distinct swings (one outcome per pitch; no duplicate swing consumption).
- [ ] During the final hit's flight, pause and verify the ball freezes; resume and verify the flight finishes before the results view appears.
- [ ] Confirm the results view appears after swing 10 with score, home runs, and longest hit.
- [ ] Confirm timing feedback text updates with the last result classification.
- [ ] Confirm each hit is labeled **In play**, **Home run**, or **Foul**, and the scoring rule and points are visible.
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
- [ ] Sound effects play at the reduced level (10% of the original playback amplitude), including when a previously saved sound setting is enabled.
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

## Polish Browser and Performance Measurements (T061-T063)

Recorded 2026-12-01 with the release build at `/derby/` and the optimized combined fence mesh.
Browser: VS Code embedded Chromium 150.0.7871.250 (Electron 43.8.10); display 1280x720, device
pixel ratio 1.25, browser content viewport 1024x576; NVIDIA GeForce RTX 3050 / Direct3D 11.
Firefox was not available in the integrated browser or installed in the workspace, so the Firefox
portion of T061 remains unverified.

| Check | Result | Measurement / evidence |
|-------|--------|-------------------------|
| Chrome title/game smoke | Pass | Release shell, manifest, service worker, and game loaded from `/derby/`; no uncaught application errors |
| Subpath worker scope and metadata | Pass | Worker controlled `http://127.0.0.1:8766/derby/`; manifest resolves within `/derby/`; build metadata showed the local stamp values below |
| Cached initializer update | Pass | Replaced the cached initializer with stale bytes; online reload fetched the current file, passed SRI, and started the game |
| Full offline round and restart | Pass | Stopped the server, reloaded from the `derby-<revision>` cache, completed ten swings, and restarted into another round |
| 25 Mbps cold WASM boot | Pass for WASM initialization | Throttled the WASM response to 3,125,000 bytes/s; compressed response 9,183,224 bytes, transfer 2,981.8 ms, WASM-ready marker 3,120.7 ms |
| Cached WASM boot | Pass for WASM initialization | Cache hit (0 transferred bytes), resource duration 17.6 ms, WASM-ready marker 271.7 ms |
| Swing-input feedback latency | Pass (render-opportunity proxy) | 52 Space inputs; keydown to next animation-frame callback: median 16.7 ms, p95 28.0 ms, max 28.9 ms |
| 60-second displayed-frame sample | Not measurable against SC-003 in this harness | 60,004 ms; 31.85 FPS, p50 31.2 ms, p95 31.7 ms; 0% of frames <=16.7 ms. A blank page in the same browser was capped at 32.02 FPS (p50 31.2 ms), and the available content viewport was below 1280x720, so this does not establish the game's performance on the specified baseline. |
| Scene draw-call tuning | Implemented, target unverified | Combined the 11 static fence segments into one mesh/entity in `src/presentation/stadium.rs`; the browser harness refresh cap masks any resulting FPS gain. |

T062 records the measurements but SC-003 still needs a 60 Hz browser/device at 1280x720 or larger.
T061 remains open until Firefox smoke is verified; T064 remains open until an actual browser
installation/relaunch is verified.

The local release-stamping simulation used build version `11` and the test-only SHA
`9876543210abcdef9876543210abcdef98765432`; the deployed workflow substitutes the real run number and
commit SHA.

## Follow-up Gameplay and Offline Check

Recorded 2026-12-07 using the release build at a local subpath in the VS Code embedded Chromium
150.0.7871.250 (Electron 43.8.13), Windows browser host, 1001x525 viewport at device pixel ratio 1.25,
with keyboard input and sound muted. The final build loaded, accepted a timed swing, displayed a home run,
score and scoring rule, and remained controlled by the subpath service worker. After stopping the server,
the page reloaded, completed a ten-opportunity round including a home run, displayed results, retained the
local best and mute preference, and started a new round.

This does not verify audible volume subjectively, Firefox, an installed app, a live GitHub Pages deployment,
or performance on the specified 1280x720 hardware baseline. T061, T063, and T064 remain open.

## Cross-Browser Smoke (T061)

Recorded 2026-12-09 by the project owner against the build at commit `3769d3b` (field layout and
infield camera). The game was played in Microsoft Edge, Google Chrome, and Mozilla Firefox on desktop,
and all three worked correctly. This closes T061. T063 (SC-003 frame rate on a 60 Hz 1280x720 baseline)
and T064 (installing the app and relaunching it) still need separate evidence.

## Release-Gate Follow-up (T063-T064)

Recorded 2026-12-09 against the release output at `/derby/` in the integrated Chromium browser.
At a 1280x720 CSS viewport, device pixel ratio 1.25, and NVIDIA GeForce RTX 3050 / Direct3D 11,
the page reported visible and rendered the game. A 60-second `requestAnimationFrame` sample produced
476 callbacks (7.93 callbacks/s), p50 31.3 ms, p95 999.9 ms, with 0% of intervals at or below 16.7 ms.
The one-second callback stalls make this run unsuitable to attribute performance to the scene; the
prior blank-page comparison in the same harness was capped near 32 FPS. T063 therefore remains open
until measured on an unthrottled 60 Hz baseline.

The subpath build resolved the manifest `start_url` and `scope` to `/derby/`, and an activated
service worker at `/derby/service-worker.js` controlled the page with the `derby-dev` cache. The
offline reload attempt did not return in the integrated browser, and its CDP endpoint does not
support `Browser.installPWA`; an installed-window launch was not verified. The subpath portion passed,
but T064 remains open for offline round completion and actual app installation/relaunch.

## Frame-Rate Measurement on a 240 Hz Display (T063)

Recorded 2026-12-10 by the project owner. The release build was served from WSL and opened over the LAN
in Google Chrome (exact version not recorded) on a separate desktop PC with a 240 Hz monitor. A
60-second `requestAnimationFrame` sample was taken while playing a full round at `/derby/`:
239.95 FPS, p50 4.2 ms, p95 4.3 ms, 100% of frames at or below 16.7 ms.

This meets SC-003 (60 FPS at 1280x720 or larger) with large margin; no further scene tuning is needed.
The earlier 32 FPS readings were a Remote Desktop cap: a blank page in that session measured the same
(32.05 FPS, p50 31.2 ms). The window size, GPU, and exact Chrome version were not recorded for this run.
T063 is closed. T064 (installed-app relaunch) remains open.

## Install and Offline Relaunch (T064)

Recorded 2026-12-10 by the project owner using Microsoft Edge (version not recorded) with the release
build served from a nested local path (`/derby/`) on `127.0.0.1`. The app installed from the browser,
launched from the installed window, and played correctly, including offline relaunch from the installed
app. Together with the subpath load, manifest scope, and service-worker results above, this completes the
offline, install, and repository-subpath release gate. A live GitHub Pages deployment was not exercised.

## Spec 002 US1: Ballpark Scoreboard (T024)

Recorded 2026-12-11 by the project owner, who reported the checks below as passing. Browser, version,
viewports, and input method were not recorded. Theme Ballpark, size Medium.

- [x] The scoreboard reads "Pitch 1 of 10" in Ready before the first pitch and advances once per result
      through "Pitch 10 of 10"; score and HR match each result.
- [x] The scoreboard stays legible over grass, dirt, and sky, and the controls reminder shows only before
      each pitch.
- [x] The scoreboard and reminder do not overlap the pitcher, the pitch path, or the batter.
- [x] Every click during a pitch is still a swing, including clicks on the scoreboard.
- [x] Pause mid-pitch: the scoreboard stays visible under the Paused panel.

## Spec 002 US2: Menu Screens in Ballpark (T034)

Recorded 2026-12-11 by the project owner, who reported the checks below as passing. Browser, version,
viewports, and input method were not recorded. Theme Ballpark, size Medium.

- [x] Loading: the web shell shows the Ballpark panel, heading, and progress bar before the game starts.
- [x] Load failure: the danger heading "Couldn't load the game", a one-line reason, and Retry.
- [x] Title: heading, "Best: N" only when a best exists, controls list, scoring rule, and Start.
- [x] Paused: pitch, score, and HR line, controls list, and Resume, Restart, and Title.
- [x] Results: score, home runs, longest hit, NEW BEST badge or best line, ten-row table, Play again
      and Title.

## Spec 002 US3: Timing Meter Walkthrough (T040) - passed

Recorded 2026-12-12 by the project owner: Chrome 159 on Windows 10 over Remote Desktop, screen
2560x1440 (browser viewport 2005x1305), Ballpark Scoreboard theme, Medium size; plus 960x540 and
2560x1440 in the DevTools device toolbar. Swing input method not recorded; V toggled reduced motion.
Every check below passed. The first attempt found that "Too late" never shows; the table and
data-model.md were corrected (a late press reads as No swing) before this pass.

Record browser, viewport, input method, theme (Ballpark), and size (Medium). The meter track runs
EARLY (left) to LATE (right); the darker middle band is the ideal zone.

| Swing | Callout headline | Meter marker | Meter label |
|-------|------------------|--------------|-------------|
| Soon after the release, well before the plate | `MISS` | Bar pinned left of the track | Too early |
| Early inside the window | `EARLY` | Circle left of the band | Early |
| At the plate | `IDEAL` or `HOME RUN!` | Diamond inside the band | Ideal |
| Late inside the window | `LATE` | Square right of the band | Late |
| No swing, or a press after the ball passes | `NO SWING` | No marker | No swing |
| A press before the pitcher releases | `NO SWING` | No marker | No swing |

A late press can never show "Too late": the pitch expires unswung when the window ends, under the
unchanged spec 001 rules (data-model.md TimingReading note).

- [x] Each row above matches; markers for a very early and a slightly early swing land in that order.
- [x] Nothing (callout or meter) shows in Ready or while the pitch is in flight.
- [x] The callout scales in quickly (at most 150 ms) and the contact flash matches the timing color.
- [x] Timing meter Off (Settings > Timing meter): the callout still shows, the meter does not.
- [x] Reduced motion on (V): the callout appears at once, with no scale-in.
- [x] The callout and meter do not cover the pitch path or the batter at 960x540 and 2560x1440.

## Spec 002 US4: Settings and Themes (T052) - pending

Record browser, version, viewport, and input method. Headings and numerals use Bebas Neue
(Ballpark), Barlow Condensed (Broadcast), and Derby Pixel (Arcade); Clean Minimal and all body
text use the built-in face.

- [ ] Title and Paused each show a Settings button; it opens the Settings panel, and Back or Esc
      returns to the screen it came from.
- [ ] Each of the four themes (Ballpark Scoreboard, TV Broadcast, Clean Minimal, Retro Arcade) looks
      right on Title, Settings, the in-round HUD, Paused, Results, and the loading page. Broadcast
      shows a blue left strip on panels and HUD boxes; Arcade shows a hard magenta offset shadow.
- [ ] The preview (sample scoreboard and IDEAL meter) changes at once with theme and size.
- [ ] Each interface size (Small, Medium, Large) fits the Settings panel at 960x540 and 1280x720.
- [ ] Volume steps by 10% with the 10-segment bar, plays the contact sound at the new level, and
      reads "Muted" when muted (M).
- [ ] Reduced motion steps Follow system (On/Off), On, Off; Camera shake reads
      "Off (reduced motion)" while reduced motion is on.
- [ ] Timing meter Off hides the post-swing meter; the callout stays.
- [ ] Restore defaults resets every row.
- [ ] Reload restores every setting; an offline relaunch restores them too, and switching to each
      theme while offline still shows its typeface.
- [ ] A spec 001 value (`{"schema_version":1,"sound_enabled":false,"reduced_motion":true}` in
      `derby.settings`) loads as muted with reduced motion on.
- [ ] Pause mid-flight, change the theme in Settings, go Back and resume: the pitch number, score,
      and pitch continue unchanged.

## Spec 002 Performance: Frame Rate and Switch Time (T062) - partial

Recorded 2026-12-12 by the project owner with `tests/t062-perf-console.js` (method in the file
header: requestAnimationFrame intervals, input to the frame after the next for drawn feedback, and a
`derby.settings` write marking the frame a theme or size change was applied). Chrome 159 on
Windows 10, viewport 2005x1305, device pixel ratio 1, screen 2560x1440, **over Remote Desktop**.
An earlier run the same day was discarded: the script timed mouse switches from the previous click's
release (game buttons fire on press) and did not count click swings.

| Check | Result | Measurement |
|-------|--------|-------------|
| Frame rate, every theme | Not measurable in this session | 32.00 FPS in all four themes (102.7 s total; p50 31.2 ms, p95 31.6 ms), the same Remote Desktop cap as spec 001 (blank page 32.05 FPS). Needs a run on the desktop itself. |
| Swing input to drawn frame, Clean Minimal | Pass | 16 clicks; p50 50.7 ms, max 61.1 ms |
| Swing input to drawn frame, Retro Arcade | Pass | 6 clicks; p50 56.4 ms, max 57.8 ms |
| Swing input to drawn frame, Ballpark | Pass | 6 clicks; p50 45.7 ms, max 56.3 ms |
| Swing input to drawn frame, TV Broadcast | Pass | 6 clicks; p50 49.5 ms, max 53.1 ms |
| Theme switch, input to visible (SC-010), all four themes in turn by mouse | Pass | 82.5-88.2 ms (applied 52.1-57.7 ms); longest frame in the next second 31.7 ms, so no hitch |
| Interface-size switch (SC-010) | Not recorded | No size change in this run |
| Partially restyled frame seen by eye (SC-010) | Not recorded | |

At the 32 FPS cap each frame is about 31 ms, so these latencies are close to the worst a supported
display would show; at 60 FPS or more they shrink in step with the frame time. Still open for T062:
a frame-rate sample on the desktop itself, an interface-size switch, and the by-eye check.

## Spec 002 Owner Sign-off (T064)

Recorded 2026-12-12. The project owner played the feature through on the desktop itself (not over
Remote Desktop) and accepted it: "its good to me". This is a general playthrough, not the itemized
checklists. Passed and recorded: T040 (timing meter) and the swing and theme-switch latency part of
T062. Not recorded item by item: T052 (settings walkthrough above), T057 (keyboard-only and mouse
states), T061 (layout matrix and Edge/Firefox), and the T062 frame-rate sample and interface-size
switch. Automated gates pass (T058-T060). The spec is marked Complete on this acceptance; any issue
found later is fixed under a follow-up.

## Spec 003 US1: Hits Go Where the Timing Sends Them (T021) - played, items not itemized

Recorded 2026-12-12: the project owner played the US1 build (commit `b159272`) and reported that it
plays OK. Browser, viewport, input method, theme, and size were not recorded, and the items below
were not confirmed one by one, so they stay unchecked; re-run them with the US2 check (T033).

Quickstart steps 1-3, direction only (hit types, curve, and callout zones come in US2 and US4).
Ballpark theme, Medium size, 1280x720, Chrome; record browser, viewport, input method, and result.

The gameplay camera sits on the first-base side, so left field is the far side of the field (away
from the camera) and right field the near side. The batter now stands in the right-handed box, on the
far side of the plate.

- [ ] The batter stands on the far (third-base) side of the plate and still turns and steps on a swing.
- [ ] Ten swings spread from early to late inside the window: landings move steadily from left field
      (far side) through center to right field (near side).
- [ ] An ideal swing goes up the middle (left-center to right-center).
- [ ] A swing at the very start of the window: foul past the left-field line, scored `FOUL` with +0.
- [ ] A very late swing: down or past the right-field line; one that lands outside the line reads `FOUL`
      with +0.
- [ ] A flat ring marks the landing spot from the moment the ball lands until the next pitch; it sits
      where the ball came down, and a home run's ring sits at the fence where the ball left.
- [ ] No ring after a miss or a no-swing; the ring takes the result's timing color in each theme.
- [ ] Landings near either foul line at the fence stay on screen as the camera follows the ball.

## Spec 003 US2 and Phase 4b: Hit Types, Flight, Perfect Band (T033, T064) - played, items not itemized

Recorded 2026-12-12. The owner played the US2 build (commit `4f9b9a5`) and reported that some swings
the meter called ideal ended as pop-ups, warning-track outs, or barely home runs, and that every home
run went to center. Measured: 0% home runs at ±4 to ±6 steps, inside the ideal band. That led to the
Phase 4b revision (research R14). The owner then played the revised build (commit `ae00d91`) and
reported that it plays better. Browser, viewport, input method, theme, and size were not recorded, and
the items below were not confirmed one by one, so they stay unchecked.

US2 (T033):

- [ ] Every hit type appears over a round or two: grounder, line drive, fly ball, pop-up.
- [ ] A fly ball or line drive hit toward a line visibly curves toward that line.
- [ ] Grounders bounce, roll, and stop well short of the outfield.
- [ ] The landing marker's shape matches the hit: ring (fly ball, pop-up), dash (line drive), dot
      where a grounder stops, X for a foul.
- [ ] The wait between pitches does not drag now that bounces and rolls play out.

Phase 4b (T064):

- [ ] Perfect-band swings nearly always leave the park, up the middle; the meter label reads `Perfect`.
- [ ] Slightly early and slightly late ideal swings often homer toward left-center and right-center;
      the rest are mostly deep fly balls.
- [ ] The meter shows the perfect band inside the ideal band in all four themes.

## Spec 003 US3: Timed Load and Sweet Spot (T044) - passed

Recorded 2026-12-12: the project owner played the build at commit `9c9050e` in Chrome at 1280x720
with keyboard and mouse, mostly in Ballpark Scoreboard at Medium size, and reported that every item
below passed.

Quickstart steps 4-8. Ballpark theme, Medium size, 1280x720, Chrome; record browser, viewport,
input method, theme, size, and result.

- [x] Hold Shift during a pitch: the bottom-center load gauge fills and reads `LOAD`, then `FULL`
      with a notch, then `STALE` with a striped fill. Release: the gauge disappears and the next swing
      reads `Load: none` on the meter.
- [x] Hold the right mouse button and left-click: a loaded swing, and no browser context menu appears.
- [x] Mixed input works: hold Shift and left-click; hold the right button and press Space.
- [x] A full load with an ideal-band swing: `SWEET SPOT` badge, the sweet-spot sound instead of the
      contact sound, and the larger, longer flash.
- [x] With reduced motion on, a sweet spot still plays its sound and shows the badge, with the normal
      flash.
- [x] Pause while holding a load, then resume: the gauge is gone and a swing is unloaded until the
      load is pressed again.
- [x] Hold a load through the whole pitch without swinging: `NO SWING`.
- [x] Loaded rounds hit farther, with more grounders and pop-ups when the load is mistimed, than
      unloaded rounds.

## Spec 003 US4: Read Every Hit (T050) - passed

Recorded 2026-12-12, same session as T044 (commit `9c9050e`, Chrome 1280x720, keyboard and mouse,
mostly Ballpark Scoreboard at Medium size): the owner reported that every item below passed.

Quickstart step 9 plus the callout rows of `contracts/hit-readout.md`. Check in all four themes
(Ballpark Scoreboard, TV Broadcast, Clean Minimal, and Retro Arcade) at 1280x720, then the results table at
960x540 in every interface size.

- [x] Fair hits: the headline names the hit type (`GROUNDER`, `LINE DRIVE`, `FLY BALL`, `POP-UP`)
      and the detail reads zone, distance, and points, for example `Left-center | 362 ft | +90`.
- [x] Home run: `HOME RUN!` with zone, distance, and points; foul: `FOUL` with `Foul | +0`; miss and
      no swing unchanged.
- [x] TV Broadcast: the banner tag shows the headline and the bar shows the detail line.
- [x] The meter's label row shows `Load: none`, `Load: early`, `Load: full`, or `Load: late` to match
      the swing.
- [x] Results table: seven columns (`#`, Timing, Hit, Direction, Load, Distance, Points), the summary
      in one row above it, and the Load column showing None, Early, Full, Late, and `Full*` for a
      sweet spot.
- [x] At 960x540, no table text wraps or clips in any theme or interface size (`Right-center` in Retro
      Arcade's face is the tightest case).

## Spec 003 Performance: Frame Rate and Swing Latency (T055) - passed

Recorded 2026-12-13 01:19 by the project owner with `tests/t062-perf-console.js`, on the release build
(code at commit `9ffea6d`, docs-only commits since) served from WSL at `/derby/`. Chrome 159 on
Windows 10, viewport 1365x945, device pixel ratio 1, screen 1920x1080, Retro Arcade theme. The
display ran at 60 Hz (not a Remote Desktop cap: that shows 32 FPS). Which PC and monitor was not
recorded.

| Check | Result | Measurement |
|-------|--------|-------------|
| Frame rate, Retro Arcade (SC-010) | Pass | 42.2 s sampled; 60.00 FPS, p50 16.7 ms, p95 16.8 ms |
| Swing input to drawn frame, Retro Arcade (SC-010) | Pass | 8 Space, 2 clicks; next frame p50 10.6 ms, max 16.0 ms; drawn p50 27.2 ms, p95 32.7 ms, max 32.7 ms (budget 100 ms) |
| Theme or interface-size switch | Not run | Not part of T055 |

The script first reported the frame rate as **Fail**, with 49.3% of frames at 16.7 ms or less. That
was the threshold, not the game: a 60 Hz frame is 16.67 ms and `requestAnimationFrame` timestamps
jitter by about 0.1 ms, so a steady 60 Hz display reports 16.6 and 16.8 ms about equally. A p95 of
16.8 ms means no dropped frames (a dropped frame at 60 Hz is about 33 ms). The script now allows
0.8 ms of jitter (`SMOOTH_MS = 17.5`); under that rule this run passes, since 95% of frames took
16.8 ms or less.

## Spec 003 Playtest: Variety and Direction (T056, SC-009) - passed, with a feel follow-up

Recorded 2026-12-13. One player, the project owner, playing the same build as T044 and T050 (commit
`9c9050e`, Chrome 1280x720, keyboard and mouse, mostly Ballpark Scoreboard at Medium). SC-009 asks
for 80% of players; with one player this is the owner's answers.

- [x] Hits feel more varied than before spec 003: yes.
- [x] Says which way swings go after a round: early goes to left field, late goes to right field.

Owner critique, for a follow-up: some balls still show a pattern, and some are "super fast, almost
like a pinball". The owner wants a balance that feels real-ish and satisfying, with some arcade feel
kept, and suggested more real physics: ball weight, bat speed, and where the ball meets the bat
setting trajectory and speed.

Likely cause of the pinball look: the result replays the flight at three simulated steps per rule
step (`FLIGHT_PLAYBACK_RATE = 3` in `src/app.rs`), so every ball moves on screen at 3x real speed,
grounder bounces included. The exit speeds are realistic (unloaded up to 140 ft/s, about 95 mph; a
full load about 113 mph). A bat-ball collision model (ball mass, bat speed, contact point on the bat)
is new scope beyond spec 003 and fits the planned player-model spec.

## Spec 004 US1: Time the Load off the Windup (T016) - played, items not itemized

Recorded 2026-12-13 by the project owner on commit `ad5bf7c`, served locally with `trunk serve`.
The owner reported the windup "feels good". Browser, viewport, theme, and size were not recorded;
the suggested setup was Chrome at 1280x720, Ballpark theme, Medium size, keyboard and mouse. The
items below were the checklist given; they were not confirmed one by one.

Quickstart steps 1, 2, and 7 in `specs/004-player-models/quickstart.md`.

- [ ] Before each pitch the pitcher sets (feet together, ball in the glove at the chest), then winds
      up: rocks back, turns, lifts the front leg, strides, cocks the arm, and throws.
- [ ] The ball is seen in the glove, moves to the throwing hand as the hands break, and leaves the
      hand at the release with no jump.
- [ ] Every windup has the same rhythm across a round.
- [ ] Start the load (Shift) as the ball leaves the hand and swing at the ideal moment: the gauge
      reads `FULL`.
- [ ] Start the load at the very start of the windup: the gauge reaches `STALE` by the ideal moment.
- [ ] Pause mid-windup (Escape), wait, resume: the windup continues from where it stopped and
      releases on time.
- [ ] The pitcher stands on the mound with the rubber under the pivot foot, and reads clearly at
      960x540.

## Spec 004 US2: See the Batter Load, Swing, and Hit (T029) - passed

Recorded 2026-12-12: the project owner played the build at commit `9ede840` (game code identical to
`528870e`), served locally with `trunk serve`, and reported that everything below works. Browser,
viewport, theme, and size were not recorded; the suggested setup was Chrome at 1280x720, Ballpark
theme, Medium size, keyboard and mouse.

Quickstart steps 2 to 5 in `specs/004-player-models/quickstart.md`.

- [x] Start the load (Shift) as the ball leaves the hand and swing at the ideal moment: the gauge
      reads `FULL` and the batter holds a tight coil.
- [x] Start the load at the very start of the windup: the gauge reaches `STALE` and the batter sags.
- [x] Ideal swing: the bat snaps to the ball with a streak, square, and follows through.
- [x] Slightly early: the bat comes round toward left, with no lunge.
- [x] Slightly late: the bat is behind, toward right, with no lunge.
- [x] Very early: the batter stays in the box with the bat out front and the ball comes on to meet it.
- [x] Very late: the batter leans back to meet the ball.
- [x] On every hit the ball leaves from the bat with no jump and lands on its marker (a chopped ball
      may bounce a little short of or past it, FR-010a).
- [x] Far too early and far too late (misses): the bat clearly misses.
- [x] On misses and a pitch let go, the ball carries on into the catcher's mitt and stays there until
      the next windup.

## Spec 004 US3: The Catcher and the Players React (T036) - played, items not itemized

Recorded 2026-12-12 by the project owner, served locally with `trunk serve`. On commit `87e2b79`
the owner found the catcher's glove inside its chest; commit `b286efd` moved the catcher back to
depth -3.30 and gave it a visible brown catcher's mitt that the ball is caught in. On that build the
owner reported "think this is good". Browser, viewport, theme, and size were not recorded; the
suggested setup was Chrome at 1280x720, Ballpark theme, Medium size, keyboard and mouse. The items
below were the checklist given; they were not confirmed one by one.

Quickstart steps 5 and 6 in `specs/004-player-models/quickstart.md`.

- [x] The catcher crouches behind the plate holding a visible mitt out in front, clear of its body.
- [ ] Swing far too early and far too late (misses), and let one pitch go: the bat clearly misses,
      and the ball carries on into the catcher's mitt and stays there until the next windup.
- [ ] On hits, the pitcher turns to follow the ball, the batter watches it, and the catcher rises.
- [ ] With reduced motion on: no idle bob or reactions; the windup, load pose, swing, and catch
      still play.

## Spec 004 Performance: Frame Rate and Swing Latency (T041) - passed

Recorded 2026-12-13 05:33 by the project owner with `tests/t062-perf-console.js`, on the build at
commit `1829d7e` (game code identical to `528870e`) during a round in Retro Arcade, with all three
figures animating. Chrome 159 on Windows 10, viewport 1365x945, device pixel ratio 1, screen
1920x1080. The display ran at 60 Hz, so this was not the Remote Desktop cap (that shows 32 FPS).

| Check | Result | Measurement |
|-------|--------|-------------|
| Frame rate, Retro Arcade (SC-006) | Pass | 52.5 s sampled; 60.00 FPS, p50 16.7 ms, p95 16.8 ms |
| Swing input to drawn frame, Retro Arcade (SC-004) | Pass | 10 Space, 2 clicks; next frame p50 8.6 ms, max 15.9 ms; drawn p50 25.2 ms, p95 32.6 ms, max 32.6 ms (budget 100 ms) |
| Theme or interface-size switch | Not run | Not part of T041 |

The console printed the frame rate as **Fail**, with 60.1% of frames at 16.7 ms or less. The copy
of the script pasted into the console predated the jitter allowance added in spec 003 T055 (its
header still read "Frames <= 16.7 ms"). As recorded there, a steady 60 Hz display reports 16.6 and
16.8 ms about equally, and a p95 of 16.8 ms means no dropped frames (a dropped frame at 60 Hz is about
33 ms). Under the script's current rule (`SMOOTH_MS = 17.5`) this run passes. Against spec 003's run
on the same setup (60.00 FPS, p95 16.8 ms, drawn p50 27.2 ms), the figures cost no frame rate or
latency.

## Spec 004 Figures in View Across Themes and Sizes (T042) - passed

Recorded 2026-12-12: the project owner reported checking this on the desktop itself. Browser and
input method were not recorded, and the results were reported as a whole, not per theme and
viewport.

Quickstart step 8 in `specs/004-player-models/quickstart.md` (FR-001).

- [x] The pitcher, batter, and catcher stay in view in all four themes at 960x540 and at 2560x1440.
- [x] A full lean back with the bat out stays in view, and so does the catcher.
- [x] At 960x540 the limbs and the bat can be told apart.

## Spec 004 Playtest: Windup and Contact (T043, SC-008) - passed

Recorded 2026-12-12. One player, the project owner, after playing the finished feature. SC-008 asks
for the owner and at least 80% of any other players; with one player these are the owner's answers.

- [x] The windup makes the load easier to time: yes.
- [x] Seeing the bat meet the ball makes hits more satisfying: yes.

No new feel critique was given. Spec 003's hit-feel follow-up (balls that look "pinball" fast)
stays open on its own track.

## Spec 005 US1: See the Pitch Come In from Behind the Plate (T013) - passed

Recorded 2026-12-13 by the project owner, served locally with `trunk serve`, in the default plate view.
On commit `8435535` the owner found it "really good for a first attempt" and gave four notes: the ball
looked like a softball, the camera could come a bit closer, the foul lines and batter's boxes should
look part of the ground, and home plate should sit slightly above the ground or level with it. Commit
`7317f37` made those changes (research R14: ball radius 0.08 in the plate view, eye at depth -5.5,
flat chalk and ground layers, plate 0.01 above the dirt). On that build the owner reported "Looks
good". Browser, viewport, theme, and size were not recorded; the suggested setup was Chrome at
1280x720, Ballpark theme, Medium size, keyboard and mouse, with `derby.settings` cleared.

Quickstart steps 1 to 3 in `specs/005-plate-view-camera/quickstart.md`.

- [x] Start a round: the plate is centered near the bottom, the batter stands in the left box, the
      pitcher winds up in the distance, and no catcher is drawn. The windup and release are easy to
      follow.
- [x] Watch a pitch: the ball grows as it nears and is never hidden. Load at the release and swing at
      the ideal moment: `FULL`, and the timing reads at least as well as from the side.
- [x] Swing far too early and far too late, and let one pitch go: the bat misses, and the ball passes
      the plate and leaves the bottom of the screen without filling it.

## Spec 005 Performance: Frame Rate, Swing Latency, and Camera Switch (T034) - accepted with a known first-use stall

Recorded 2026-12-13 by the project owner with `tests/t062-perf-console.js`, on the build at commit
`9d498cf` (game code unchanged since), served locally with `trunk serve`, during rounds in Retro
Arcade. Chrome 159 on Windows 10, viewport 1365x945, device pixel ratio 1, screen 1920x1080. The
display ran at 60 Hz.

Three runs in the same session:

1. 15:54, an old copy of the script (before spec 003's jitter allowance; no camera tracking): plate
   view only, 50.0 s, 59.78 FPS, p50 16.7 ms, p95 16.8 ms. Its frame-rate **Fail** (61.5% at 16.7 ms
   or less) is that copy's threshold, as in spec 004 T041, not the game. Swing latency: 10 Space and 1
   click, drawn p50 26.9 ms, but one input took **214.1 ms**. No camera switch was recorded.
2. 15:56, a fresh copy (`spec 005 T034`), in the same tab, plate view only: 49.2 s, 60.00 FPS, p95
   16.8 ms, longest frame 17.0 ms, none over 25 ms. Swing latency: 10 Space and 1 click, drawn p50
   21.1 ms, max 34.4 ms. Pass. No camera switch was recorded.
3. 15:58, a fresh copy, right after a page reload, in both views, with camera switches. This is the
   run of record:

| Check | Result | Measurement |
|-------|--------|-------------|
| Frame rate, plate view (SC-008) | Pass | 23.0 s; 59.74 FPS, p50 16.7 ms, p95 16.8 ms, 99.9% of frames 17.5 ms or less; 1 frame over 25 ms (116.5 ms) |
| Frame rate, side view (SC-008) | Pass | 38.7 s; 59.84 FPS, p50 16.7 ms, p95 16.8 ms, 100.0% of frames 17.5 ms or less; 1 frame over 25 ms (116.7 ms) |
| Swing input to drawn frame, plate view (SC-006) | Accepted, 1 over budget | 1 Space, 5 clicks; next frame p50 9.8 ms, max 13.0 ms; drawn p50 29.3 ms, max **126.3 ms** (a click at 8.8 s) |
| Swing input to drawn frame, side view (SC-006) | Accepted, 1 over budget | 9 Space, 1 click; next frame p50 9.4 ms, max 16.5 ms; drawn p50 28.8 ms, max **121.2 ms** (Space at 22.6 s) |
| Camera switch, input to visible (SC-005, 100 ms) | 4 of 5 pass | Settings row by mouse: plate -> side **143.1 ms** (the first switch), side -> plate 45.4 ms; C key: 39.8, 37.5, and 42.1 ms. No hitch in the second after any switch (longest frame 16.8 ms) |

Every input that went over budget was read on the next frame (16.5 ms or less) and then waited on a
single frame of about 117 ms. Each stall happened once after the page load and did not come back in
the warm run 2. Likely cause: Bevy builds separate mesh shaders for perspective and orthographic
cameras (`MeshPipelineKey::VIEW_PROJECTION_*` in bevy_pbr 0.20.1), and WebGL2 compiles them on the
frame they are first needed. The plate view is now the default, so the side view's shaders are built
on the first switch to it (the 143 ms switch, very likely the 126 ms click at 8.8 s too). Pieces
hidden until a hit (the landing marker, the bat streak) are built on the first hit (the 121 ms swing,
the first hit of the session). This was not confirmed by a profile.

**Owner decision (2026-12-13)**: accept the once-per-load stall and record it; no fix in spec 005.
Possible follow-up: draw every piece once from both camera types behind the loading screen, so the
shaders exist before play. Partially restyled frame seen by eye: not recorded.

## Spec 005 US2, US3, Layout, and Playtest (T022, T030, T035, T036) - passed

Recorded 2026-12-13. The project owner played the build at commit `9d498cf` (game code unchanged
since), served locally with `trunk serve`, and reported "feels good" and that every check below
passed. The results were reported as a whole, not item by item; viewport, theme, size, and input
method per item were not recorded. The Firefox and Edge checks in T030 were reported as passed with
the rest.

### US2: Follow the hit out to where it lands (T022)

Quickstart steps 4 and 5 in `specs/005-plate-view-camera/quickstart.md`.

- [x] Grounders, line drives, fly balls, a foul to each side, a pop-up, and a home run: the contact is
      seen from behind the plate, then the camera rises and turns to follow the ball, which stays in
      view to its landing; the landing marker and distance read clearly; the camera is back behind
      the plate, still, before the next windup.
- [x] Reduced motion on (V): a hit cuts to one still raised view of the whole flight, then cuts back
      for the next pitch; camera shake stays off.

### US3: Switch back to the side view (T030)

Quickstart steps 6 and 7.

- [x] C during a pitch flips to the side view, which looks and plays as before spec 005; the pitch,
      load, and swing are unaffected. C during a follow flips with the ball in view.
- [x] Settings reads "Camera: Side view" and changes back; the panel fits with its seven rows.
- [x] After a reload the last camera choice is kept.
- [x] The C key and the Camera row work in Chrome, Firefox, and Edge.

### The plate view across themes and sizes (T035)

Quickstart step 8 (FR-016, SC-001).

- [x] In every theme at 960x540 and 2560x1440 and at every interface size, the plate, both batter's
      boxes, the batter, the pitcher, and the pitch stay clear of the scoreboard, the controls
      reminder, and the load gauge.

### Playtest (T036, SC-009)

Quickstart step 10. One player, the project owner; SC-009 asks for the owner and at least 80% of any
other players, so these are the owner's answers.

- [x] The pitch is as easy or easier to time from the plate view: yes.
- [x] Following the hit makes it more exciting to watch: yes.
- [x] The replay speed needs no retune in this view: none asked for (spec 003's 3x replay is kept).

New feel critique, for a later spec: the load should be a timing tradeoff (a tap safe, the middle
perfect, an overhold risky), which the current load model does not match. Not part of spec 005.

## Spec 006 Touch and Mobile Controls (T022, T030, T041, T044, T049-T052) - passed, with accepted exceptions

Recorded 2026-12-13. The project owner tested the build at commit `96fd17f` (game code unchanged
since) on an iPhone, a tablet, and desktop browsers (Chrome, Firefox, and Edge with keyboard and
mouse), and reported that everything passed apart from the exceptions below. The results were
reported as a whole, not item by item; browser versions, viewports, themes, and sizes per item were
not recorded. No Android phone was used: the Android steps in T022, T030, and T041 were covered on the
iPhone instead.

Quickstart steps in `specs/006-touch-mobile-controls/quickstart.md`.

- [x] Desktop regression (step 1, T049): keyboard and mouse play as before in Chrome, Firefox, and Edge.
- [x] Touch round (step 2, T022): start by tap, swing by tapping the swing half, Play again, Title; no
      browser zoom, scroll, or menu during play.
- [x] Touch load (step 3, T030): hold the load half to load, swing with the other half.
- [x] Touch menus (step 4, T041): pause, Settings, Touch zones, Resume, Restart, and Title by tap.
- [x] Rotation (step 6): the rotate overlay in portrait.
- [x] Layout (step 7, T050) on iPhone, tablet, and desktop, and iPhone and tablet in Safari (step 8),
      with the exception below.
- [ ] Install and offline (step 9, T044): **not tried**. Accepted by the owner; the service worker
      precache was checked by reading the code (T042).
- [x] Performance (step 10, T051): play felt smooth on each device by eye. **The perf script was not
      run**, so the 60 fps and 100 ms figures are unmeasured. Accepted by the owner.
- [x] Playtest (step 11, T052): the owner played touch rounds and judged them playable.

**Accepted exception, for a later spec**: on phones (and less so on tablets) the interface is too big
and crowded for the screen. `UiScale` is window height / 720 but never below 0.75
(`MIN_VIEWPORT_SCALE`), so a landscape phone about 360-390 px tall is drawn as if it were 540 px tall;
only Title, Settings, and Results have a compact layout, the HUD has none.

## Spec 007 Load Timing Tradeoff (T033) - passed on desktop and an emulated phone, no real phone

Recorded 2026-12-14 at commit `35c46b6`; only the callout fix below (T042) came after. Quickstart steps in
`specs/007-load-timing-tradeoff/quickstart.md`.

**Desktop**: the project owner played this commit on a PC and reported that it is good. The result was
given as a whole, not step by step; browser, viewport, and input were not given.

**Phone**: at the owner's request this part was run by Claude, not a person, on an **emulated** phone:
headless Chromium as a Pixel 7 on its side (863x360 at 2.625x), about 43 fps, with scripted two-finger
touches on the release build. Five ten-pitch rounds (30 of the swings were overswings), plus the load
meter and a sweet spot in each theme. No page or console errors. No real phone was used.

- [x] Meter (step 1): TAP, PERFECT, and OVER with both notches and the over stripes in all four themes,
      and told apart in grayscale (a grayscale copy of the screenshots).
- [x] Load at the release and a little after (steps 2 and 3): Perfect, the PWR column into its green
      part, and the SWEET SPOT badge on well-timed swings. Letting go 50 ms before the swing kept it.
- [x] Tap (step 4): the PWR column fills only its soft part, also when let go 50 ms before the swing.
      Two taps swung about 7 steps early and late were a home run and a line drive.
- [x] Overswing (step 5): red PWR part; grounders and pop-ups, some of the high pop flies clearing the
      fence (FR-007). 5 of 30 crushed, with the CRUSHED! badge, at 510 to 539 ft; the longest sweet spot
      was 491 ft.
- [x] Results (step 6): None, Tap, Perfect, Perfect*, Over, and Crush all shown. `Perfect*` is close to
      the Distance column but does not touch it.
- [x] Feel (step 7, SC-007): the owner's desktop verdict, "good"; no tuning asked for. Not judged on a
      phone.

Findings on the phone layout, both cosmetic:

- **Fixed (T042)**: with a SWEET SPOT or CRUSHED! badge, the top edge of the result callout's panel was
  off the screen in Ballpark, Minimal, and Arcade. Rechecked by Claude on the same emulated phone: the
  whole panel shows in all four themes with SWEET SPOT, and in Ballpark with CRUSHED! (4 of 20 more
  overswings). At 1280x720 in Chromium with the keyboard it is still centered at 14% of the height.
- **Left for a later spec**, with spec 006's accepted exception (the interface is too big for a phone):
  during the first pitch the controls reminder covers the left border of the load meter in Ballpark,
  Broadcast, and Minimal. The meter's segments stay clear.

## Spec 008 Starter and Medium (T032, T054) - accepted by the owner

Recorded 2026-12-15, for User Story 1 (commit `dcf3a00`) and User Story 2 (not yet committed when played). Quickstart
steps 1 to 10 in `specs/008-pitch-variety/quickstart.md`.

The project owner played both modes and reported that it is "looking great", with no complaints or critique. The result
was given as a whole, not step by step, and no tuning was asked for.

Not given, so not claimed here:

- Browser, device, viewport and input, and whether a real phone was used.
- How many of 10 Medium pitches could be named before the name showed (SC-010).
- Whether the review was read on a phone-sized screen without the wait feeling slow (SC-010a).

**Phone-sized screens**: checked by Claude only, on an emulated Pixel 7 on its side (863x360) in Chromium: the title
picker, the zone box and the review of a pitch let go showed with no overlap and no console errors. One flaw is left
alone: at the Large interface size in Broadcast, a hit's result banner covers the edge of the home run count.

## Spec 008 Hard (T066) - accepted by the owner

Recorded 2026-12-15, for User Story 3, played before it was committed. Quickstart steps 11 to 14 in
`specs/008-pitch-variety/quickstart.md`.

The project owner's verdict on Hard was "really good and fun". It was given as a whole, not step by step, and no tuning was
asked for.

Not given, so not claimed here:

- Browser, device and input, and whether a real phone was used.
- Separate answers on the pitcher's shifting mix (step 12), whether waiting for a good pitch is too easy (step 13), and
  whether losing feels earned (step 14, SC-011).

**Checked by Claude only**, 2026-12-15, in headless Chromium on the release build. The browser tests passed on an emulated
Pixel 7 and a Galaxy Tab S9 on their sides and on desktop: pitches let go, then ten swings to the Results, with the best
saved under Hard only and no page or console errors. Also seen in captured frames:

- The zone line after a pitch let go, and no zone line after a swing.
- A well-timed chase of a low changeup: the bat passed well under the ball, `Miss` showed with the meter's marker, and the
  ring sat below the box.
- A scripted player who swung early saw mostly curveballs and changeups after the first few pitches.

**Fixed**: on the phone the callout's parts ran together (`94 mph Outside the zone`, and `+0 Slider` since User Story 2).

## Spec 008 every mode (T069) - accepted by the owner

Recorded 2026-12-15. Quickstart step 15 in `specs/008-pitch-variety/quickstart.md`: every theme, reduced motion, the side
view, and pausing in the middle of a pitch, on desktop and a phone.

The project owner's verdict was "looks good", given as a whole, not step by step. Device, browser and input were not given,
nor whether a real phone was used, so none of that is claimed here.

Two suggestions, for after spec 008:

- A hit ball does not turn in the air, so it looks like a knuckleball. Its laces keep the turn they had at contact.
  **Fixed** the same day (research R12); the owner then looked at it: "looks good".
- The plate view's camera is a bit high, which makes it hard to tell whether a knee-high fastball is in the zone. The owner
  suggests a height setting: today's height as the highest, and two lower ones, with the middle one the default.
  **Planned as spec 009** (owner, 2026-12-15), after the v0.2.0 release.

**Checked by Claude only**, 2026-12-15, at commit `a0813bc`, in headless Chromium on the release build, in Hard, at
1280x720 with a keyboard and on an emulated Pixel 7 on its side (863x360). No real phone was used. No page or console
errors.

- [x] Themes: in all four, the box shows and fades before the throw, and the review of a pitch let go shows the box, the
      ring, the path line, the name, the speed and the zone line, clear of the box and the meter.
- [x] Reduced motion (Ballpark): the box goes at once with no faded frame seen, and the review still shows.
- [x] Side view (Ballpark): the review shows the path line only, with no box or ring.
- [x] Pausing: at four moments in each of the 12 runs, two captures 1.2 seconds apart while paused were identical, and
      play carried on after. The moments were not matched to the pitch, so none is known to be in mid-flight.

Finding, cosmetic and left alone: in Arcade on the phone, the callout for `Two-seam fastball`, `Outside the zone` comes
within a few pixels of the scoreboard. `Four-seam fastball`, one letter longer, would slightly overlap its edge. It belongs
with spec 006's accepted exception (the interface is too big for a phone).

## Release v0.2.0 (spec 008 and the hit-ball spin) - checks passed, run by Claude

Recorded 2026-12-15 on `008-pitch-variety` at `5e82050` plus the version change to 0.2.0. No real phone was used.

- [x] The CI checks: format, lints, `cargo test` (533 and 25 passed, 1 ignored) and the wasm check.
- [x] The release build with the deploy workflow's version and cache stamps. `.wasm` 9,422,391 bytes: 32,482 more than
      v0.1.0, within spec 008's 187,798.
- [x] Playwright on that stamped build: 14 passed, 1 skipped (the touch round on desktop, as expected).
- [x] Updating from v0.1.0 (desktop Chromium, both release builds on one local address): the first visit loads v0.2.0 and
      removes the old offline cache, the saved best shows as the Starter best, the Arcade theme is kept, and the title
      screen then loads with the server stopped. No console errors.

## Spec 009 User Story 1: the batter's new spot (T007, T008) - accepted by the owner

Recorded 2026-12-15 on `009-plate-view-clarity`, before the commit of T001-T008.

**Owner playtest (T008)**, 2026-12-15, steps 1-4 of `specs/009-plate-view-clarity/quickstart.md`: "I think this feels good",
given as a whole, not step by step. No tuning was asked for, so the batter stays at 1.03. Browser, device, viewport and
input were not given, nor a separate answer on the late lean below, so none of that is claimed here.

**Checked by Claude only** (T007). No real phone was used.

- [x] `cargo test` (539 and 25 passed, 1 ignored), format, lints and the wasm check. High's pinned camera, and every
      recorded value in `src/game/` and `tests/round_flow.rs`, pass unedited.
- [x] Release `.wasm` 9,422,393 bytes: 2 more than v0.2.0.
- [x] Playwright on the release build: 14 passed, 1 skipped (the touch round on desktop, as expected).
- [x] Frames of the stance, an inside strike, a Hard inside ball, and early (12 steps), on-time and late (10 steps) contact
      on inner, outer, high and low pitches, in both views, and a Hard slider chased off the outside edge. Taken in headless
      Chromium at 1280x720 from a throwaway copy that swings on an exact step and freezes. The bat is on the ball in each
      hit, and no limb looks stretched.

Pointed out to the owner before the verdict: late swings lean back further than in v0.2.0 (numbers in
`specs/009-plate-view-clarity/research.md` R2). The clearest case is a far outside pitch chased in Hard and hit a few steps
late, still called `Ideal`: the batter slides well back and the front leg runs off the bottom of the screen.

## Spec 009 User Story 2: camera heights (T020-T022) - accepted by the owner

Recorded 2026-12-15 on `009-plate-view-clarity`, before the commit of T009-T021.

**Owner playtest (T022)**, 2026-12-15, steps 5-10 of `specs/009-plate-view-clarity/quickstart.md`: "looking good", given as
a whole, not step by step. No tuning was asked for, so Middle and Low stay as planned. Browser, device, viewport and input
were not given, nor whether a real phone was used, nor separate answers on the low strike against the pitcher's trousers or
the scoreboard in Arcade at Large, so none of that is claimed here.

Found afterwards: `trunk serve` on port 8080 had been serving a build of Claude's throwaway copy since 19:43, which Claude had
built into the project's `target` folder by mistake. It had the same game code as this story plus a test hook that does
nothing unless a `derby.debug` value is saved in the browser, so the verdict stands for this story's code.

**Checked by Claude only.** Headless Chromium on desktop and emulated Android phone and tablet. No real phone and no WebKit.

- [x] `cargo test` (555 and 25 passed, 1 ignored), format, lints and the wasm check. High's pinned camera, and every
      recorded value in `src/game/` and `tests/round_flow.rs`, pass unedited.
- [x] Release `.wasm` 9,423,114 bytes: 723 more than v0.2.0.
- [x] Playwright on the release build: 23 passed, 1 skipped (the touch round on desktop, as expected), no console errors.
      Settings saved by v0.2.0 keep every choice and gain the height at Middle.
- [x] Screenshots at each height on desktop, phone and tablet: no overlap that High does not also have. On the phone the
      callout covers the bat and the top of the batter's head in the review at all three heights, which belongs with spec
      006's accepted exception (the interface is too big for a phone).
- [x] Frames of the ball from the release to the plate, at each height: always drawn in front of the pitcher. A low strike
      crosses the edge of the white trousers and is harder to pick out there (research R4).

Not to be released before User Story 3's T024: an unhit ball flies past the camera larger than spec 005 allows, and the
lower cameras make it more frequent (research R8).

## Spec 009 User Story 3: the end of the pitch (T023-T026) - accepted by the owner

Recorded 2026-12-15 on `009-plate-view-clarity`, before the commit of T023-T025.

**Checked by Claude only.** Headless Chromium on desktop and emulated Android phone and tablet. No real phone and no WebKit.

- [x] `cargo test` (557 and 25 passed, 1 ignored), format, lints and the wasm check. High's pinned camera, and every
      recorded value in `src/game/` and `tests/round_flow.rs`, pass unedited.
- [x] Release `.wasm` 9,423,444 bytes: 1,053 more than v0.2.0.
- [x] Playwright on the release build: 23 passed, 1 skipped (the touch round on desktop, as expected), no console errors.
- [x] Frames of a low Medium fastball at each height, from a throwaway copy that freezes on an exact step: drawn solid at
      steps 68 and 71, gone at 74 and 77, and the review still shows the box, ring and line. The phone matches at 77 and in
      the review. Late hits (12 steps) on a low and a high strike still show the ball at the bat or leaving it, except where
      the meter covers a low one at High.

The unhit ball no longer flies past the camera, so the hold on releasing User Story 2 is lifted once this is accepted.

**Owner's notes on the contact flash (T026, in progress)**, 2026-12-15:

1. "The contact pop thing is too far back, it looks like it's right in front of our face." Claude made it 17% of the screen's
   height on every hit; it had been up to half the screen on late ones.
2. "Pop looks pretty much the same as last time", "it does not look like it's right at the contact point", and the released
   v0.2.0 "looks the same", so spec 009 did not cause it. Frames after contact showed the flash staying in the air alone for
   over 20 steps once the bat and ball had gone. **Changed**: in the plate view it now lasts 0.08 s, not 0.18, at 11% of the
   screen's height, so it goes with them (research R12).

The results above are from after this change, apart from the frames of the pitch's end, which it does not touch.

3. After the second change: "feel and looks a lot better". **Accepted.**

**Owner playtest (T026)**, recorded 2026-12-16, steps 11-15 of `specs/009-plate-view-clarity/quickstart.md`: **accepted**.

- As a whole: "I did playtest it and its good to me".
- SC-009: the inside ball feels "better and not like its going to hit the batter or that it was too inside off the plate
  like it did before". Middle was not changed or complained about.
- The contact pop: "much better too".
- Not answered separately, so not claimed: whether the ball vanishing at the catcher is too sudden, the ball on late swings,
  and SC-008's count of 20 pitches on Hard. Browser, device, viewport and input were not given.
- **Closer camera (FR-016, SC-010)**: shown research R9's numbers for 17, 15 and 13 feet, the owner wants to try it, then
  play it and decide whether to keep it. So T027 goes ahead.

## Spec 009 closer camera (T027) - the owner keeps today's 17 feet

Recorded 2026-12-16. Claude made pictures of the same nine moments at 17, 15 and 13 feet at Middle, from a throwaway copy in
headless Chromium at 1280x720, and a playable copy that switched between the three. Neither closer distance passed every
camera check (research R9).

**Decision (FR-020, SC-010)**: "ok lets leave it 17 ft". The owner decided after seeing the pictures and Claude's view that
closer brings the "too inside" look back for little gain. They did not say whether they played the copy. Nothing was added, and
T028 and T029 are skipped.

## Spec 009 every theme and height (T032) - checked by Claude only

Recorded 2026-12-16 at commit `9dcca34`, on the release build in headless Chromium, in Medium, at 1280x720 and on an emulated
Pixel 7 on its side (863x360). 36 runs: the four themes, reduced motion (Ballpark) and the side view (Ballpark), each at High,
Middle and Low, on both. No real phone was used. No page or console errors.

- [x] Themes: at every height the box, the review of a pitch let go and a hit's follow show as they should. On desktop the
      scoreboard, the callout and the meter are clear of each other and of the box.
- [x] Reduced motion: the pitch is seen from the chosen height, and a hit cuts to one still shot.
- [x] Side view: the height changes nothing, and the review shows the path line only.
- [x] Pausing: every run was paused about 0.3 s after the release. Two captures a second apart were identical, and on resuming
      the ball was still on its way and went on to the review.

Findings, neither new in this spec, which changed only tests in `hud.rs`. Both belong with spec 006's accepted exception (the
interface is too big for a phone):

- In Arcade on the phone, a hit's callout runs under the scoreboard, which hides the start of its detail line. Spec 008 noted
  the same for a pitch let go.
- On the phone, the callout covers the batter's head or bat in the review, at every height.

Three phone runs stalled on loading in the PC's graphics mode, with no error (`tests/e2e/gpu.js`), and passed in a fresh browser.

## Spec 009 completion (T033) - accepted by the owner, with two exceptions

Recorded 2026-12-16. Asked whether to mark the spec complete without these two checks, the owner answered "Yes, finish it":

- The frame rate was not measured on a real phone, only on an emulated Pixel 7 using the PC's graphics card.
- SC-008's count of 20 pitches on Hard at Middle (the aim is 16 called right) was not done.

## Release v0.3.0 (spec 009) - checks passed, run by Claude

Recorded 2026-12-16 on `009-plate-view-clarity` at `d1410ec` plus the version change to 0.3.0. No real phone was used.

- [x] The CI checks: format, lints, `cargo test` (557 and 25 passed, 1 ignored) and the wasm check.
- [x] The release build with the deploy workflow's version and cache stamps. `.wasm` 9,422,633 bytes: 242 more than
      v0.2.0, within spec 009's 188,447.
- [x] Playwright on that stamped build: 23 passed, 1 skipped (the touch round on desktop, as expected), no retries.
- [x] Updating from v0.2.0 (desktop Chromium, both release builds on one local address): the first visit loads v0.3.0 and
      removes the old offline cache. The settings (Arcade, Hard, 40% volume, no camera shake) and the Hard best are kept, and
      the camera height starts at Middle. The title screen then loads with the server stopped. No console errors.

## Spec 010 glide (T009) - the owner picked medium, and asked for a setting

Recorded 2026-12-16. The trial build offered light, medium, strong and v0.3.0's speed. The owner did not say which ones they
played.

- "it was a pick of light and medium, but I think we can choose medium".
- Asked for a speed-up setting: medium as the default, light one step faster, and v0.3.0's speed the fastest, with better names.
  Built as Ball flight: Natural, Quick, Turbo. Then: "also the ball flight is good".
- Played on (owner, 2026-12-18): "I would have used chrome on my pc and safari on my iphone and ipad". The input and the
  window size were not said.
- Not answered, so not claimed: the wait after a landing, and whether "HOME RUN" at the contact spoils the flight.

## Spec 010 iPhone freeze (T013) - not reproduced over the home network

Recorded 2026-12-16, v0.3.0 from the PC: "with my phone I could not reproduce the issue, maybe its something with first loading
the stuff from github pages?" No report was sent. Not yet tried again on the published site. See research R7.

## Spec 010 every browser (T035) - scripted runs, counted by the owner in place of the pass by hand

Recorded 2026-12-18. **Checked by Claude only**, 2026-12-17, on the owner's PC (Windows 10, GTX 980), in headless Chrome 159,
Edge 159 and Firefox 161/162 (Firefox updated itself between visits), at commit `ebb86c4` with the build the Playwright run used.
Window 1280x720: viewport 1280x635 in Firefox, about 1260x625 in Chrome and Edge (from the screenshots). Input: keyboard only,
sent by a script. No mouse, and nobody looked at it live.

| Step of `Every browser, by hand` | Chrome 159 | Edge 159 | Firefox 161/162 |
|---|---|---|---|
| 1. Loading screen covers the canvas until the title works; Start at once starts a round | Pass | Pass | Pass, 16.0 s to the title (accepted, spec.md SC-007) |
| 2. First hit, longest frame | 17 ms, line drive | 17 ms, fly ball (second run; the first missed by script timing) | 25 ms, fly ball |
| 2. First camera change, longest frame | 31 ms | 29 ms | 34 ms |
| 3. Ball flight steps both ways by keyboard and is kept after a reload | Pass | Pass | Pass |
| 4. Server off: the title shows and a round starts | Pass | Pass | Pass |

The screenshots of every step were looked at and agree with the numbers. The owner played the glide and the Ball flight setting
before, in Chrome on the PC and in Safari on the iPhone and iPad (T009). Asked whether these runs should count for the pass by
hand, since nothing changed that a player would see apart from the loading screen and offline play, the owner answered
"Yes, count them". Safari by touch stays with T020, on the published site.

## Release v0.4.0 (spec 010 User Stories 1 and 2) - checks passed, run by Claude

Recorded 2026-12-18 on `010-hit-feel` at `6504cd1` plus the version change to 0.4.0. No real phone was used.

- [x] The CI checks: format, lints, `cargo test` (574 and 25 passed, 1 ignored) and the wasm check.
- [x] The release build with the deploy workflow's version and cache stamps. `.wasm` 9,437,313 bytes: 14,680 more than
      v0.3.0, within spec 010's 188,452.
- [x] Playwright on that stamped build: 30 passed, 9 skipped (the touch rounds on desktop and the phone-only tests, as
      expected), no retries. The freeze test's first swing hit (no MISS), longest frames 67 and 50 ms at the camera changes.
- [x] Updating from v0.3.0 (desktop Chromium, both release builds on one local address): the first visit loads v0.4.0 and
      removes the old offline cache. The settings (Arcade, Hard, 40% volume, no camera shake, low camera height) and the Hard
      best are kept, and Ball flight starts at Natural. The title screen then loads with the server stopped. No console errors.
- [x] Windows Chrome, Edge and Firefox by script (T035 above), counted by the owner. Firefox's 16 s opening accepted.
- Not checked, known before release: the iPhone freeze (SC-006, T013 and T020), which only the published site can settle,
  and the frame rate on a real phone. The glide's wait after a landing and the "HOME RUN" text at the contact were not
  answered (T009).

## Spec 011 User Story 1: the left-handed batter (T014) - accepted by the owner on the PC, phone checked by Claude

Recorded 2026-12-19 on `011-handedness` at `db982b5`. Steps from `Left-handed batter (after US1)` in
`specs/011-handedness/quickstart.md`.

**Owner playtest (PC)**: the owner played the left-handed batter on the PC and said "looks good". The answer covered
everything at once, not each step. The browser, the window size and the input were not given. The owner chose not to
play on the phone: "typically if its good on pc its good on phone". They asked Claude to play it there as a second
opinion.

**Phone and tablet, checked by Claude only, emulated, no real phone.** Headless Chromium 159 (Playwright 1.65.2),
launched as `tests/e2e/playwright.config.js` does. Two devices held sideways: a Pixel 7 at 863x360 and 2.625x, and a
Galaxy Tab S9 at 1024x640 and 2.5x. Touches were scripted, with Touch zones on Left loads: hold the left half to
load, tap the right half to swing. Built from the same code as `db982b5` (the release build in
`target/e2e-dist`). There were no page or console errors in any run.

- [x] Setting by touch (step 1): on the phone, a tap on Settings opens it in two columns, with Batter: Right under
      Ball flight. A tap on Batter's ▶ shows Left and saves `batter_hand: "left"` at once. Back, then Start: the
      round has the left-handed batter. On the tablet, the Batter row shows after Ball flight in the panel beside
      the preview.
- [x] Stance and swing (step 2): in the plate view, the batter stands in the first-base box and swings as the
      mirror of a right-hander, on both devices. In the side view, the camera looks from the first-base side at
      the batter's front.
- [x] Early, on time, late (step 3): early hits went to the right line and right-center (phone and tablet). An
      ideal hit in the phone's side view was a home run to right-center, and the camera pans toward the
      right-field pole. A late hit on the tablet went down the left line, the opposite field. Misses too early and
      too late showed the mirrored follow-through.
- Each swing was timed from the Start tap, one pitch per page load. The timing drifted between runs, so the exact
  timing (Early, Perfect, Late) was luck, not chosen.
- Software drawing (llvmpipe) at the tablet's size ran so slowly that game time fell behind, and timed touches
  missed the pitch. The tablet runs that count used the WSL2 GPU (`DERBY_E2E_GPU=1`). One of those stalled for
  good, which is known for that GPU path, and the rerun went through.
- Not judged on a phone: how it feels, and the frame rate on a real device.

Before that, on the PC (T013, 2026-12-18): format, lints, `cargo test` (602 and 25 passed, 1 ignored), the wasm check,
and Playwright (30 passed, 9 skipped). The release `.wasm` was 9,439,323 bytes. Claude looked at frames of the
stance, load, contact and follow-through at each height and in the side view, with reduced motion off and on, at
1280x720 in headless Chromium with the keyboard.

## Spec 011 User Story 2: all four match-ups (T022) - accepted by the owner on the PC, phone checked by Claude

Recorded 2026-12-19 on `011-handedness` at `0fce499`. Steps from `All four match-ups (after US2)` in
`specs/011-handedness/quickstart.md`.

**Owner playtest (PC)**: the owner played the four match-ups on the PC and said "works good on pc". The answer
covered everything at once, not each step. The browser, the window size and the input were not given. As for T014,
the owner plays on the PC only, and Claude played the phone part as a second opinion.

**Phone, checked by Claude only, emulated, no real phone.** Headless Chromium 159 (Playwright 1.65.2), launched as
`tests/e2e/playwright.config.js` does, on a Pixel 7 held sideways at 863x360 and 2.625x, with scripted touches.
Built from the same code as `0fce499` (the release build in `target/e2e-dist`). There were no page or console errors.

- [x] Setting by touch (step 1): Settings opens in two columns, with Batter and Pitcher at the top of the right
      column. A tap on Pitcher's ▶ shows Left and saves `pitcher_hand: "left"` at once, with `batter_hand` still
      `"right"`. Back, then Start: the round has the left-hander on the mound, throwing from his left hand.
- [x] Pitches (step 2): a run of Starter four-seam fastballs with no swing; each was thrown, crossed and was caught.
- Not judged on the phone: Hard rounds of each match-up (step 3), how it feels, and the frame rate on a real device.

Before that, on the PC (T021, 2026-12-19): format, lints, `cargo test` (614 and 25 passed, 1 ignored), the wasm check,
and Playwright (30 passed, 9 skipped). The release `.wasm` was 9,439,449 bytes. Claude looked at frames from a
throwaway build that throws each kind in turn, at 1280x720 in headless Chromium with the keyboard: every kind from each
pitcher in the plate and side views (mirrored paths and crossings), reduced motion on, the four match-ups' stances,
and zoomed windups (the left-hander lifts his right leg, holds the ball in the glove on his right hand and throws with
his left).

## Spec 011 User Story 4: Settings in tabs (T037) - accepted by the owner on the PC, phone and tablet checked by Claude

Recorded 2026-12-19 on `011-handedness`, from the working tree after `f07f55d` (not committed yet). Steps from
`Settings tabs (after US4)` in `specs/011-handedness/quickstart.md`.

**Owner playtest (PC)**, 2026-12-19: "works good on pc", recorded at the end of this section.

**Phone and tablet, checked by Claude only, emulated, no real device.** Headless Chromium 159 (Playwright 1.65.2),
launched as `tests/e2e/playwright.config.js` does, with the release build in `target/e2e-dist`. The new Playwright
test (`Settings in tabs`) finds the buttons on the canvas by colour (`tests/e2e/settings-layout.js`). There were no
page or console errors.

- [x] Pixel 7 held sideways (863x360, 2.625x), by touch: Settings from the title opens on General. Each tab, shown by a
      tap, has its rows (General five with Touch zones, Video five, Audio one) and Back and Restore defaults on the
      screen. A tap on Batter's, Camera's and Volume's ▶ saves the change at once. Back returns to the title.
- [x] Galaxy Tab S9 held sideways (1024x640), by touch: the same.
- [x] Desktop (1280x720), by keyboard and then, in a new visit, by mouse: the same; by keyboard, Enter on a focused
      tab shows it.
- Not judged: how it feels, the frame rate on a real device, and Safari on the owner's iPhone (T029).

Before that, on the PC (T036, 2026-12-19): format, lints, `cargo test` (623 and 25 passed, 1 ignored), the wasm check,
and Playwright (33 passed, 9 skipped). The release `.wasm` was 9,442,412 bytes (5,099 more than v0.4.0). Claude looked
at Settings in each tab at every size of the fit list (960x540, 844x390, 863x360, 740x360, 1280x720, 1366x768,
1920x1080, 1024x640 and 1194x834), at Small, Medium and Large, with touch where the list has it, in headless Chromium
with the keyboard: nothing cut off, the shown tab gold, the preview beside the rows except on compact screens and on
the 1194x834 tablet at Large in General and Video (research R9).

The preview on the Video tab only (owner's ask, 2026-12-19): it shows Theme and Interface size, so it no longer takes
room on General and Audio, and where it is hidden the rows sit in the middle of the panel. Format, lints, `cargo test`
(624 and 25 passed, 1 ignored) and the wasm check passed; the release `.wasm` is 9,442,458 bytes (5,145 more than
v0.4.0). Playwright: 32 passed and 9 skipped in the full run; the desktop tabs test failed both tries there, as Enter
on Video did not show it within 15 seconds, while Claude's screenshot run used the same machine. Alone it passed (in
22 seconds), and the same keys by hand showed Video. Claude looked at each tab at Small, Medium and Large at 960x540,
863x360, 1280x720, 1024x640 and 1194x834: the preview only on Video, hidden there only on the 1194x834 tablet at Large,
and the rows centred wherever it is hidden.

The controls lists read action then key (owner's ask, 2026-12-19; T038, T039, FR-017): the title's and pause menu's lists,
for keys and for touch, show each action first and its key just after it, with the keys lined up past the widest action.
On a short screen the actions take only their longest word, so on the phone "Sound, motion, camera, zones" wraps and the
keys keep the room; "Hold left side" still takes two lines there. Format, lints, `cargo test` (625 and 25 passed, 1
ignored) and the wasm check passed; the release `.wasm` is 9,442,720 bytes (5,407 more than v0.4.0). Claude looked at the
title at 1280x720, 960x540, 863x360 and 1024x640.

Owner on the PC (2026-12-19): "works good on pc", after the preview moved to the Video tab and the controls lists changed.
Browser, window size and input were not given.

## Spec 011 User Story 3: the choice is kept (T027) - accepted by the owner on the PC, phone and tablet checked by Claude

Recorded 2026-12-20 on `011-handedness`, from the working tree after `ef41cff` (not committed yet). Steps from
`The setting (after US3)` in `specs/011-handedness/quickstart.md`.

**Owner playtest (PC)**, 2026-12-20: "Works good on PC", given as one answer for the story's steps (both rows by keyboard and
mouse, kept after a reload; the batter changed mid-round). The owner did not say which browser or window size.

**Phone and tablet, checked by Claude only, emulated, no real device.** Headless Chromium (Playwright 1.65.2), launched as
`tests/e2e/playwright.config.js` does, with the release build in `target/e2e-dist`. There were no page or console errors.

- [x] Pixel 7 held sideways (863x360, 2.625x), by touch: Batter and Pitcher set to Left by their arrows are saved at once and
      still Left after a reload, and the round has a left-handed batter. Paused mid-round, Batter changed to Left reads
      "Left, next round"; the round keeps its right-handed batter to the last pitch; Play again has the left-hander, and
      Settings then reads "Left". Every tab fits (the `Settings in tabs` test).
- [x] Galaxy Tab S9 held sideways (1024x640), by touch: the same.
- [x] Desktop (1280x720): the rows by keyboard and by mouse, the mid-round change by keyboard: the same.
- [x] A v0.4.0 save (version 7), on all three: opens right against right, with every setting and the three best scores kept.
- [x] 740x360 at Large, the tightest of the fit list: "Right, next round" takes two lines between its arrows, nothing cut off.
- Not judged: how it feels, a real phone, and Safari on the owner's iPhone (T029).

Before that, on the PC (T026, 2026-12-20): format, lints, `cargo test` (628 and 25 passed, 1 ignored), the wasm check, and
Playwright (43 passed, 11 skipped). The release `.wasm` was 9,443,293 bytes (5,980 more than v0.4.0). After switching both
hands to Left, the longest frame was 50 ms for the first pitch and for the second, and 50 ms for each swing, the first a hit
(SC-004 allows 50 ms more than the second).

## Spec 011 every browser (T029, computer part) - scripted runs, as the owner chose

Recorded 2026-12-20. The owner chose "Script the PC browsers" for Chrome, Edge and Firefox, as was counted for spec 010's T035.
**Checked by Claude only**, on the owner's PC (Windows 10, GTX 980), in headless Chrome 159, Edge 159 and Firefox 162, each with
a fresh profile, from the working tree after `ef41cff` (not committed yet), with the release build Playwright used
(`target/e2e-dist`, `.wasm` 9,443,293 bytes). Window 1280x720: viewport 1264x625 in Chrome, 1256x628 in Edge, 1280x635 in
Firefox. A script in the page sent the keys and the mouse moves and clicks; nobody watched live. Each browser played four visits,
each a reload of the one before in the same browser: (1) both hands set to Left by keyboard, then a round started by a click on
Start; (2) the hands checked, then each tab shown by keyboard (Shift+Tab and Enter), a row changed in each, and Back by Enter
from Audio; (3) both hands by their arrows, each tab clicked, a row changed in each, and Back clicked from every tab;
(4) everything from visit 3 kept, and a round. The buttons were found by colour (`tests/e2e/settings-layout.js`), and the batter by
the side of the screen his blue shirt is on.

| Step of `Every browser, by hand` | Chrome 159 | Edge 159 | Firefox 162 |
|---|---|---|---|
| 1. Both hands to Left in Settings, by key, saved at once | Pass | Pass | Pass |
| 1. First pitch, longest frame (second pitch) | 38 ms (17) | 48 ms (17) | 35 ms (19) |
| 1. First swing, longest frame (second swing); the first a hit | 17 ms (17), home run | 17 ms (17), fly ball | 24 ms (20), line drive |
| 1. Batter left-handed (on the right of the screen), pitcher left-handed (glove on his right hand) | Pass | Pass | Pass |
| 2. Reload: both still Left; again after visit 3's changes by mouse, and the round has the left-hander | Pass | Pass | Pass |
| 3. By key: General, Video and Audio shown, each with its rows (4, 5, 1), Back and Restore defaults in view | Pass | Pass | Pass |
| 3. By key: Batter, Camera shake and Volume changed, each saved at once; Back leaves Settings | Pass | Pass | Pass |
| 3. By mouse: each tab clicked, its rows and both buttons in view; Batter, Pitcher, Camera shake and Volume clicked, each saved at once | Pass | Pass | Pass |
| 3. By mouse: Back leaves Settings from General, Video and Audio; Settings opens again on the tab it was left on | Pass | Pass | Pass |
| 3. After a reload Settings opens on General | Pass | Pass | Pass |

SC-004 allows the first pitch 50 ms more than the second. Firefox took 15 to 18 s to reach the title on each visit (spec 010's
accepted exception). The second swing of each round was not timed to the pitch and did not always hit, which the check does not
need. There were no page errors. Claude looked at every screenshot. Not judged: how it feels, and a real mouse and keyboard.
Safari is in the next section.

The first scripted run in Chrome had faults in the script, not the game: Shift+Tab was sent as one key, which the game reads as
Shift held and then Tab, and the browser was closed hard between visits, losing what had just been saved. The runs above send
Shift on its own and reload in the same browser, as a player does.

## Spec 011 every browser (T029, iPhone part) - emulated iPhone in WebKit, as the owner chose

Recorded 2026-12-20. Asked to check Safari on the iPhone by hand, the owner said: "I dont want to check the iphone, hoping its
something you can do with playwright, I will trust you to test it". **Checked by Claude only, emulated, no real iPhone.**
Playwright 1.65.2's WebKit (build 2388, Safari's engine on Linux, its system packages installed by the owner for this) under WSL,
as Playwright's `iPhone 15 landscape`: viewport 734x343 at 3x, touch, an iPhone Safari user agent. From the working tree after
`ef41cff` (not committed yet), with the release build (`target/e2e-dist`, `.wasm` 9,443,293 bytes). Every input was a tap.

`DERBY_WEBKIT=1 npx playwright test --project=iphone`: 13 passed, 5 skipped (desktop only), none failed. Two of them are steps 2
and 3: "the hands picked by key, click or tap are kept after a reload" and "Settings in tabs: each tab fits, a row changes in
each, and Back leaves". Step 1's timing has no test of its own on a phone (T024's test runs on the desktop only), so Claude ran
one more, by tap, from a scratch copy of `smoke.spec.js` that was deleted afterwards.

| Step of `Every browser, by hand` | Emulated iPhone 15, WebKit |
|---|---|
| 1. Settings opens on General (5 rows with Touch zones); Batter and Pitcher tapped to Left, each saved at once; Back tapped | Pass |
| 1. First pitch, longest frame (second pitch) | 104 ms (103) |
| 1. First swing, longest frame (second swing); the first a hit | 102 ms (105), home run, Ideal |
| 1. Batter left-handed (on the right of the screen), pitcher left-handed (glove on his right hand) | Pass |
| 2. Reload: both still Left, and the round has the left-hander | Pass |
| 3. By tap: General, Video and Audio shown, each with its rows, Back and Restore defaults in view; a row changed in each, saved at once; Back leaves Settings from every tab | Pass |

The frames are long because WebKit draws without a graphics card here, at about 10 a second. They say nothing about a real
phone, but the first pitch and swing are no slower than the second, which is what SC-004 asks. The second swing was too early,
which the check does not need. There were no page errors. Claude looked at every screenshot. Not judged: a real iPhone (the
notch, the moving address bar, its frame rate), and how it feels.

## Spec 011 release gates (T030) - passed, run by Claude; no real phone

Recorded 2026-12-20 on `011-handedness`, from the working tree after `ef41cff` (User Story 3, T028 and T029 not committed yet).
v0.4.0 was built from its tag in a scratch folder with its own target, at the same settings, for the comparisons.

- [x] Format, lints (`-D warnings`), the wasm check, and `cargo test`: 628 and 25 passed, 1 ignored (v0.4.0: 574 and 25). No
      recorded value in `src/game/`, `tests/round_flow.rs` or the camera hash was edited; the lines changed there are the
      mirror's code.
- [x] `.wasm` (SC-006): 9,443,293 bytes, 5,980 more than v0.4.0's 9,437,313 (rebuilt from the tag, the same size as
      released). The limit is 188,746.
- [x] Playwright with WebKit (`DERBY_WEBKIT=1 npm test`): 69 passed, 21 skipped (tests for other devices), no retries, on
      desktop, the Android phone and tablet, and the emulated iPhone and iPad. The first-swing checks: longest frames 67 and 67
      ms at the camera changes, swings 50 and 67, pitches after switching to left-handers 67 and 67; no MISS on either first
      swing.
- [x] Opening time (SC-005), Windows Chrome 159 on the owner's PC with the graphics card, headless, 1280x720, a fresh profile
      for each run, builds alternating, seconds until the title responds (spec 010's method, its script rebuilt from the old
      session):

      | 16 runs each, medians | v0.4.0 | Spec 011 | Longer | Allowed |
      |---|---|---|---|---|
      | First visit | 8.165 | 8.157 | -0.008 | 0.25 |
      | Graphics data saved | 1.457 | 1.461 | 0.004 | 0.25 |

- [x] Frame rate on a computer (SC-005), the same Chrome, a round of 10 swings, every frame time from the Start click to 2.5 s
      after the last swing (35.7 s):

      | | Frames | Frames a second | Median | 99% within | Longest | Over 20 ms (over 33) |
      |---|---|---|---|---|---|---|
      | v0.4.0, right-handers | 1993 | 55.8 | 18 ms | 18.2 ms | 42 ms | 2 (1) |
      | Spec 011, right-handers | 1994 | 55.8 | 18 ms | 18.2 ms | 41 ms | 2 (1) |
      | Spec 011, both Left | 1994 | 55.8 | 18 ms | 18.2 ms | 48 ms | 2 (1) |

      An empty page in the same headless Chrome runs at 54.7 frames a second, median 18 ms: that pace is the headless
      browser's, not the game's. The game keeps up with every frame it is given, the same as v0.4.0, with left-handers too.
      The screenshots show the right-hander in the first round and the left-hander, with the left-handed pitcher, in the
      second. Chrome with a window (60 a second) was not measured.
- Not checked: the frame rate on a real phone, as for v0.4.0. The emulated phones draw without a graphics card (about 10
  frames a second in WebKit), so they say nothing about it. To be named as an exception in T031 if the owner accepts it.

## Spec 011 completion (T031) - accepted by the owner, with one exception

Recorded 2026-12-20. Asked to accept the frame rate on a real phone as an exception and finish the spec, the owner answered
"Accept, start T031":

- The frame rate was not measured on a real phone. On the PC the game keeps up with every frame headless Chrome gives it (T030),
  the same as v0.4.0, and the emulated phones draw without a graphics card, so they cannot say.

Chosen by the owner earlier, not exceptions: Chrome, Edge and Firefox were checked by a script on the owner's PC, and Safari by
Claude on an emulated iPhone in WebKit (T029).

## Release v0.5.0 (spec 011) - checks passed, run by Claude

Recorded 2026-12-20 on `011-handedness` at `5ebe3fb` plus the version change to 0.5.0. No real phone was used.

- [x] The CI checks and the rest of the release gates: T030 above, on the same code.
- [x] The release build at 0.5.0: `.wasm` 9,443,682 bytes (the version string adds 389), 6,369 more than v0.4.0, within spec
      011's 188,746. Playwright on desktop: 17 passed, 1 skipped (the touch round), no retries.
- [x] Updating from v0.4.0 (desktop Chromium, both builds stamped as the deploy stamps them, on one local address): the first
      visit loads v0.5.0 and replaces v0.4.0's offline copy. The settings v0.4.0 wrote (Arcade, Hard, 40% volume, small
      interface, no camera shake, no timing meter, low camera, Turbo, Right loads) and the Hard best are kept, and both hands
      start at Right (settings version 8). The title screen then loads with the server stopped. No console errors.
- Not checked, known before release: the frame rate on a real phone (T031's accepted exception), and the iPhone freeze from
  spec 010 (T013 and T020), which only the published site can settle.

## Spec 012 User Story 1: the bat (T013) - accepted by the owner on the PC, phone and tablet checked by Claude

Recorded 2026-12-21 on `012-wood-aluminum-bats`, from the working tree after `34f1529` (not committed yet). Steps from
`The bat (after US1)` in `specs/012-wood-aluminum-bats/quickstart.md`.

**Owner playtest (PC)**, 2026-12-21: "looks good", given as one answer for all four steps. The owner did not say which browser,
window size or input.

**Phone, tablet and desktop, checked by Claude only, emulated, no real device.** Headless Chromium 159 (Playwright 1.65.2),
launched as `tests/e2e/playwright.config.js` does, with the release build in `target/e2e-dist`. There were no page or console
errors.

- [x] Pixel 7 held sideways (863x360, 2.625x), by touch: Bat changed to Aluminum on the Customization tab is saved at once and
      kept after a reload; the picture turns from wood to a silver barrel with a black grip, and so does the bat in the round.
- [x] Galaxy Tab S9 held sideways (1024x640), by touch: the same.
- [x] Desktop (1280x720), by keyboard and by mouse: the same.
- [x] Changed while paused in a round (step 4), on all three, right-handed in the plate view and left-handed in the side view:
      the new bat shows behind the open menu at once and is in the batter's hands on Resume.
- [x] Both bats, both hands, on the desktop, frames looked at: stance, load, contact, follow-through, a miss and a pitch let go.
      Round, held by the handle, bat on the ball, and the metal shines. With motion on, contact itself was caught at the middle
      height and in the side view; at High and Low the camera follows the ball, so only the frames just after a hit show the bat.
- [x] The tab fits on all nine screens of the fit list with the aluminum bat.
- Not judged: a real phone. The two bats still sound the same (User Story 2).

Before that, on the PC (T012, 2026-12-21): format, lints, `cargo test` (660 and 25 passed, 1 ignored), the wasm check, and no
change in `src/game/`. The release `.wasm` was 9,456,700 bytes (13,018 more than v0.5.0; the sounds are unchanged). Playwright
passes on the desktop, the Android phone and tablet, and the emulated iPhone 15 and iPad Pro 11 in WebKit. It was not one clean
run: two tests failed at first, both by the tests' own fault, and those and every other test that uses the changed helpers were
run again after the fix.

- Desktop, `Settings in tabs`: the test let go of Shift+Tab after 40 ms. In a slow frame the game then sees Tab without Shift.
  It now holds Shift until Tab is seen. The frame times are the same as v0.5.0's on the title and in Settings (median 50 ms).
- iPad, `a batter changed mid-round`: the pause menu's four buttons in a line were taken for the four tabs. The finder now also
  asks for the Back row, and the test checks that the pause menu is not taken for Settings.

First pitch after picking Aluminum (FR-016, SC-007): in 8 timed runs the longest frame of the first and of the second pitch was
50 or 67 ms, the same as 8 runs with wood. The test itself failed once in 5 runs, with one 133 ms frame on the first pitch
(second pitch 67 ms, 117 allowed). It did not come back and has no known cause.

## Spec 012 User Story 2: the sounds (T019a, T020, T021) - accepted

Recorded 2026-12-21 on `012-wood-aluminum-bats`, from the working tree after `1a535db` (not committed yet). Steps from
`The sounds (after US2)` in `specs/012-wood-aluminum-bats/quickstart.md`.

**Owner playtest (PC)**, by ear, first listen, 2026-12-21: "hard to hear it with the pitch ball sound being too loud and the
home run sound being too loud". The owner asked for a quieter pitch swoosh and no home run sound. Browser, window size and
input not given. So T019a: the home run sound is taken out, and the pitch and swing whooshes are 12 dB quieter. The swing's
was not named, but it is the one that plays over the hit. Second listen, the same day, after that change: "much better, keep
the classic ping". **Ping picked: Classic.** The owner did not answer the separate questions (each kind of hit told apart, a
crack, a bing) or give a score for the ten hits without looking.

**Checked by Claude, who cannot hear them.** What the game sent to the speakers was recorded in headless Chromium 159
(Playwright 1.65.2, desktop, 1280x720, keyboard), with the release build in `target/e2e-dist`, at 50% volume, on the
Customization tab:

| Change | Rings for | Strongest note |
|---|---|---|
| Nothing, for a second | silence | - |
| Bat to Aluminum | 490 ms | 2,250 Hz |
| Bat to Wood | 35 ms | 215 Hz, next to nothing at 2,250 Hz |
| Ping to Modern, wood in hand | 225 ms | 2,250 Hz |
| Bat to Aluminum, with Modern | 225 ms | 2,250 Hz |

The files, by `scripts/bat_sounds.py` (the same bytes on a second run) and by the tests:

| Sound | Rings for | Loudest 50 ms |
|---|---|---|
| Wood: ordinary, sweet spot, foul | 40, 75, 65 ms | -13.7, -13.4, -11.4 dB |
| Aluminum, Classic: the same three | 499, 564, 215 ms | -15.7, -15.0, -11.4 dB |
| Aluminum, Modern: the same three | 234, 274, 135 ms | -15.0, -14.4, -11.4 dB |
| Pitch, swing, home run, at the first listen | - | -8.8, -6.9, -6.3 dB |
| Pitch, swing, after T019a (home run taken out) | - | -20.9, -19.0 dB |

Before that, on the PC (T019, 2026-12-21): format, lints, `cargo test` (670 and 25 passed, 1 ignored), the wasm check, and no
change in `src/game/`. The release `.wasm` was 9,457,058 bytes (13,376 more than v0.5.0). The sounds are 202,942 bytes with both
pings, and 160,476 if Classic stays (51,288 more than v0.5.0). Playwright, with WebKit: 81 passed, 17 skipped (tests for other
devices), counting one desktop test run again after its list of rows was given the temporary Ping row. After picking Aluminum the
longest frame was 67 ms for the first pitch and 50 for the second, and 50 for each swing.

**The final version**, with the home run sound, the Ping row and the modern ping taken out and the whooshes quieter (T019a, T021,
2026-12-21): format, lints, `cargo test` (669 and 25 passed, 1 ignored), the wasm check, and no change in `src/game/`. The release
`.wasm` is 9,456,855 bytes and the sounds 122,066: together 26,051 bytes more than v0.5.0, of 188,873 allowed. Playwright, with
WebKit, on emulated devices: 81 passed, none failed or retried. The longest frames of the first and second pitch with Aluminum were 67 and
50 ms, and of the swings 67 and 67.

## Spec 012 User Story 3: colors and shape (T026, T027) - accepted

Recorded 2026-12-21 on `012-wood-aluminum-bats`, from the working tree (not committed yet). Steps from `Colors and shape (after US3)`
in `specs/012-wood-aluminum-bats/quickstart.md`.

**Owner playtest (PC)**, 2026-12-21: "Looks good", one answer for all three steps. Browser, window size and input not given.

**Checked by Claude, emulated**, in headless Chromium and WebKit (Playwright 1.65.2), with the release build in `target/e2e-dist`:

- Every bat (six woods, four metals in both shapes), at 1280x720 on the desktop, in the plate view, the side view and the picture, in
  all four themes: each looks like its name and is told from the others. The closest two are cherry and mahogany. The lip shows in the
  picture and in the batter's hands in the plate view; in the side view the bat is too small to see it. Both black bats are clear of the
  batter and the field.
- By touch on a phone (Android and iPhone, sideways) and a tablet (Android and iPad), and by key and mouse on the desktop: a red
  two-piece aluminum bat from the title and back in 5.6 to 15.7 s (20 allowed), kept after a reload; wood hides Bat shape, a press on its
  empty place does nothing, and going back to aluminum brings back red and two-piece.

**Gates** (2026-12-21): format, lints, `cargo test` (681 and 25 passed, 1 ignored), the wasm check, and no change in `src/game/`. The
release `.wasm` is 9,459,206 bytes and the sounds 122,066: together 28,402 bytes more than v0.5.0, of 188,873 allowed. Playwright, with
WebKit: 84 passed and 2 failed, both on the Android tablet, twice each, with three browsers running at once: a round did not end
within the test's 150 s, and picking the bat took 20.5 and 22.5 s. Run again with nothing beside them, both passed the first time, and
picking the bat took 8.9 s. With a red two-piece bat the longest frames were 67 ms for the first and second pitch, and 67 for each swing.

## Spec 012 every browser (T029, computer part) - scripted runs, as the owner chose for spec 011

Recorded 2026-12-21. **Checked by Claude only**, on the owner's PC (Windows 10, GTX 980), in headless Chrome 159, Edge 159 and
Firefox 162, each with a fresh profile, from the working tree after `1a535db` (User Stories 2 and 3 not committed yet), with the
release build Playwright used (`target/e2e-dist`, `.wasm` 9,459,206 bytes; the owner's playtest of T027 was on the same bytes).
Window 1280x720: viewport 1264x625 in Chrome, 1256x628 in Edge, 1280x635 in Firefox. A script in the page sent the keys and the mouse
moves and clicks; nobody watched live. The three browsers ran at the same time. Each played four visits, each a reload of the one
before: (1) a red two-piece aluminum bat picked by keyboard, then a round; (2) the bat checked, then each tab by keyboard
(Shift+Tab and Enter), a row changed in each; (3) the same by clicks, with the bat to Wood and back; (4) the bat checked, and a
round. The game's sound was recorded as it was sent to the speakers: how long 2,250 Hz, the ping's note, rings.

| Step of `Every browser` | Chrome 159 | Edge 159 | Firefox 162 |
|---|---|---|---|
| 1. Aluminum, Red and Two-piece by key, each saved at once | Pass | Pass | Pass |
| 1. First pitch, longest frame (second pitch) | 44 ms (17) | 53 ms (17) | 31 ms (21) |
| 1. First swing, longest frame (second swing); the first a hit | 17 ms (17), home run | 17 ms (17), home run | 20 ms (19), line drive |
| 1. The first hit pings: rings for | 220 ms | 220 ms | 220 ms |
| 2. Reload: the same bat, in the save, the rows, the picture and the batter's hands | Pass | Pass | Pass |
| 3. By key: General, Customization, Video and Audio, each with its rows (4, 3, 5, 1), Back and Restore defaults in view | Pass | Pass | Pass |
| 3. The picture in view, by key, after a reload and by mouse | Pass | Pass | Pass |
| 3. By key: Batter, Bat color, Camera shake and Volume changed, each saved at once; Back leaves Settings | Pass | Pass | Pass |
| 3. By mouse: each tab clicked, a row changed in each, Back from every tab | Pass | Pass | Pass |
| 3. By mouse: Bat to Wood: a crack with no ping, no Bat shape row, and a click on its empty place does nothing | Pass | Pass | Pass |
| 3. By mouse: Bat back to Aluminum: the ping, and still red and two-piece | Pass | Pass | Pass |

SC-007 allows the first pitch and hit 50 ms more than the second. The first pitch's longest frame includes the click on Start, as
in spec 011. The second swing was not timed to the pitch and did not always hit, which the check does not need. There were no page
errors. Claude looked at every screenshot. Not judged: how it sounds and feels, and a real mouse and keyboard.

One check failed in a first run in Chrome through a fault in the script: it called the ping over below a fixed loudness, after the
script itself had turned the volume down. It now measures against the ping's own strength.

## Spec 012 every browser (T029, iPhone part) - emulated iPhone in WebKit, as the owner chose for spec 011

Recorded 2026-12-21. **Checked by Claude only, emulated, no real iPhone.** Playwright 1.65.2's WebKit (Safari's engine on Linux)
as `iPhone 15 landscape`: viewport 734x343 at 3x, touch, on the same release build (`.wasm` 9,459,206 bytes). Every input was a
tap. The whole iPhone suite: 16 passed, 7 skipped (desktop only), none failed or retried. Step 1's round has no test of its own on a
phone, so Claude ran one more, from a scratch copy of `smoke.spec.js` that was deleted afterwards.

| Step of `Every browser` | Emulated iPhone 15, WebKit |
|---|---|
| 1. Aluminum, Red and Two-piece by tap, each saved at once, from the title and back in 4.0 s | Pass |
| 1. First pitch, longest frame (second pitch) | 109 ms (102) |
| 1. First swing, longest frame (second swing); the first a hit | 106 ms (108), fly ball |
| 1. The first hit pings: rings for | 220 ms |
| 2. Reload: the same bat | Pass |
| 3. By tap: the four tabs, each with its rows, Back and Restore defaults in view, a row changed in each; the picture in view | Pass |

The frames are long because WebKit draws without a graphics card here. They say nothing about a real phone, but the first pitch and
hit are no more than 50 ms slower than the second, as SC-007 asks. There were no page errors. Claude looked at the screenshots. Not
judged: a real iPhone, and how it sounds and feels.

## Spec 012 release gates (T030) - passed, run by Claude; no real phone

Recorded 2026-12-21 on `012-wood-aluminum-bats`, from the working tree after `1a535db` (User Stories 2 and 3, T028 and T029 not
committed yet). v0.5.0 was built from its tag at the same settings, for the comparisons.

- [x] Format, lints (`-D warnings`), the wasm check, and `cargo test`: 681 and 25 passed, 1 ignored. No change in `src/game/`.
- [x] Size (SC-008): `.wasm` 9,459,206 bytes and the sounds 122,066, together 28,402 more than v0.5.0, of 188,873 allowed.
- [x] Playwright with WebKit, on the same build: 84 passed. The other 2, on the Android tablet, failed with three browsers running at
      once and passed the first time when run alone (User Story 3's record above).
- [x] Opening time (SC-008), Windows Chrome 159 on the owner's PC with the graphics card, headless, 1280x720, a fresh profile for
      each run, builds alternating, seconds until the title responds:

      | 10 runs each, medians | v0.5.0 | Spec 012 | Longer | Allowed |
      |---|---|---|---|---|
      | First visit | 8.097 | 8.076 | -0.021 | 0.25 |
      | Graphics data saved | 1.411 | 1.410 | -0.001 | 0.25 |

- [x] As smooth as v0.5.0 (SC-008), the same Chrome, a round of 10 swings, every frame from the Start click to 2.5 s after the last
      swing (35.7 s):

      | | Frames | Frames a second | Median | 99% within | Longest | Over 20 ms (over 33) |
      |---|---|---|---|---|---|---|
      | v0.5.0 | 1990 | 55.7 | 18 ms | 18.1 ms | 116 ms | 2 (2) |
      | Spec 012, natural wood | 1994 | 55.8 | 18 ms | 18.1 ms | 47 ms | 2 (1) |
      | Spec 012, red two-piece aluminum | 1994 | 55.8 | 18 ms | 18.2 ms | 41 ms | 1 (1) |

      That pace is the headless browser's own (spec 011's T030). In runs shortly before, Chrome gave 60 a second and both builds kept
      up as well (v0.5.0 2144 frames, longest 30 ms; spec 012 2143, longest 38 ms); the red bat's round of those runs did not count,
      because the script's save was not valid and the game opened with the wood bat.
- [x] Updating from v0.5.0 (desktop Chromium, both builds stamped as the deploy stamps them, on one local address): the first visit
      loads the new build and replaces v0.5.0's offline copy. The settings v0.5.0 wrote (Arcade, Hard, 40% volume, small interface,
      no camera shake, no timing meter, low camera, Turbo, both hands Left, Right loads) and the Starter and Hard bests are kept, and
      the bat is natural wood (settings version 9). The title then loads with the server stopped. No console errors.
- Not checked: the frame rate on a real phone, as for v0.5.0.
- SC-002, the ten hits without looking, was not done: see the completion below.

## Spec 012 completion (T031) - two exceptions

Recorded 2026-12-21.

- SC-002, naming the bat of ten hits without looking, was not done. Asked for the score, the owner answered "Skip the test", told that it
  would then be listed as an accepted exception. The owner had accepted the sounds by ear in T020 ("much better, keep the classic
  ping").
- The frame rate was not measured on a real phone. The owner accepted this for spec 011, was told it would be listed again unless they
  objected, and did not object. On the PC the game keeps up with every frame headless Chrome gives it, the same as v0.5.0 (T030).

The owner's playtest answers were one for all steps each time, without browser, window size or input.

## Release v0.6.0 (spec 012) - checks passed, run by Claude

Recorded 2026-12-21 on `012-wood-aluminum-bats` at `3e7c266` plus the version change to 0.6.0. No real phone was used.

- [x] The CI checks on this version: format, lints (`-D warnings`), the wasm check, and `cargo test`: 681 and 25 passed, 1 ignored.
      The rest of the release gates: T030 above, on the same code.
- [x] The release build at 0.6.0: `.wasm` 9,458,659 bytes and the sounds 122,066, together 27,855 more than v0.5.0, within spec 012's
      188,873. Playwright on desktop: 22 passed, 1 skipped (the touch round), no retries. With a red two-piece bat the longest frames
      were 50 and 67 ms for the first and second pitch, and 50 for each swing.
- [x] Updating from v0.5.0 (desktop Chromium, both builds stamped as the deploy stamps them, on one local address): the first
      visit loads v0.6.0 and replaces v0.5.0's offline copy. The settings v0.5.0 wrote (Arcade, Hard, 40% volume, small
      interface, no camera shake, no timing meter, low camera, Turbo, both hands Left, Right loads) and the Starter and Hard bests are
      kept, and the bat starts as natural wood (settings version 9). The title screen then loads with the server stopped. No
      console errors.
- Not checked, known before release: the frame rate on a real phone and the ten hits without looking (T031's exceptions), and the
  iPhone freeze from spec 010 (T013 and T020), which only the published site can settle.

## Spec 013 User Story 1: the rounded batter (T010) - checks passed, run by Claude; the owner's playtest (T011) is open

Recorded 2026-12-22 on `013-better-player-models` at `2f4b659` plus the uncommitted changes of T005 to T009. No real phone was used.

- [x] Format, lints (`-D warnings`), the wasm check, and `cargo test`: 702 lib and 25 `round_flow` passed, 2 ignored (run by hand).
      `git diff --stat main -- src/game` is empty. No recorded value was edited.
- [x] Playwright 1.65.2 with the release build, Chromium and WebKit beside each other: 86 passed, 29 skipped, the baseline's
      numbers, no retries.
- [x] The `.wasm` is 9,468,928 bytes, 10,269 more than v0.6.0, and the sounds are unchanged: within the 189,173 allowed.
- [x] Frame rate, alone, Windows Chrome on the owner's PC (headless, 1280x720, RTX 3050), a round of ten swings by script, v0.6.0 and
      this build twice each in turn: 60.0 frames a second and a median of 16.7 ms every time, no frame over 20 ms in either build.
- [x] Screenshots, looked at one by one: stance, load, contact, follow-through and finish; a hit, a miss and a pitch let go; the plate
      view at the three heights and the side view; both hands; natural, black and walnut wood, silver and black aluminum; the four
      themes; reduced motion off and on. No gap, no part through another, the gloves closed round every handle, and the ear flap on
      the pitcher's side for either hand. At the finish the right sleeve's hem folds against the jersey, as cloth would.
- [x] Phone and tablet, **emulated, checked by Claude only**, Chromium with touch on, the swings by script keys: 667x375 at 2x,
      863x360 at 2.625x (left-handed) and 1024x640 at 2.5x (plate and side view). The batter is as easy to see as on the PC. The
      full rounds by touch are Playwright's, above.
- Not caused by this change: with Mesa's `d3d12` driver under WSL (`DERBY_E2E_GPU=1`), Broadcast and Arcade never finish loading, in
  v0.6.0 as in this build. Those themes were taken with the renderer the tests use, where both builds open.

### T011, first look by the owner (2026-12-22): "somewhat better", but the arms and legs are too thin

From the side-by-side picture or a round; the owner did not say which, so the playtest's record (browser, device, viewport, input,
result) is still to be made. The arms, sleeves, thighs, calves and socks were made thicker in `body.rs`, and shown again next to v0.6.0
and the first try.

- `cargo test` 702 lib and 25 `round_flow` passed, 2 ignored; format, lints and the wasm check clean. The shoulder keeps its first
  size, since a bigger one left a high pitch less clear space than v0.6.0 does.
- `the_folded_arm_does_not_come_out_of_the_jerseys_back` now looks out to the armpit: a thicker elbow had shown there.
- The release build is as large as before to within 100 bytes.

### T011, second look by the owner (2026-12-22): "Yes, looks good"

The owner accepted the batter with the stronger arms and legs. Whether from the side-by-side picture or from a round was not said, so
no browser, device, viewport or input is recorded for it.

- Playwright on the accepted batter: 85 passed, 1 passed on its second try, 29 skipped. The retry: on the emulated tablet, picking the
  red two-piece bat took 20.2 s of the 20 allowed, while `cargo test` ran on the same PC.
- Frame rate as in T010: 60.0 a second in both builds, no frame over 20 ms.

## Spec 013 User Story 2: the rounded pitcher and catcher (T017) - checks passed, run by Claude; accepted by the owner (T018)

Recorded 2026-12-22 on `013-better-player-models` at `2f4b659` plus the uncommitted changes of T005 to T016. No real phone was used.

- [x] Format, lints (`-D warnings`), the wasm check, and `cargo test`: 707 lib and 25 `round_flow` passed, 2 ignored (run by hand).
      `git diff --stat main -- src/game` is empty. No recorded value was edited.
- [x] Playwright 1.65.2 with the release build, Chromium and WebKit: 86 passed, 29 skipped, the baseline's numbers, no retries.
- [x] The `.wasm` is 9,469,469 bytes, 10,810 more than v0.6.0, and the sounds are unchanged: within the 189,173 allowed.
- [x] Frame rate, Windows Chrome on the owner's PC (headless, 1280x720, RTX 3050), a round of ten swings by script: 55.8 frames a
      second and a median of 18.0 ms in this build and in v0.6.0 alike. One frame over 20 ms (32) in this build, none in v0.6.0.
- [x] The windup in the plate view next to v0.6.0's, seven moments from the set to the follow-through, at 1280x720 and on the smallest
      phone (667x375 at 2x, **emulated**), right-handed and left-handed: the same moments with the hand and the ball in the same
      places, and the glove, the socks and the lifted leg easier to make out.
- [x] All three players in the side view, both pitcher's hands, a left-handed batter, and the four themes in both views: told apart at
      a glance, and the ball of a pitch let go ends in the mitt.
- As in T010, the game now and then did not finish loading in the first 20 s with Mesa's `d3d12` driver under WSL; it opened on the
  next try.

### T018, the owner's playtest (2026-12-22): "Yes, looks good"

Asked, after a round, whether all three players look better than in v0.6.0 (SC-006). The build was the one checked above, served by the
owner's own `trunk serve --release` on the PC. The owner named no browser, viewport or input, and nothing to change. Phone and tablet:
emulated, checked by Claude only, above.

## Spec 013 User Story 3: team color and skin tone (T027) - checks passed, run by Claude; accepted by the owner (T028)

Recorded 2026-12-22 on `013-better-player-models` at `2f4b659` plus the uncommitted changes of T005 to T026. No real phone was used.

- [x] Format, lints (`-D warnings`), the wasm check, and `cargo test`: 725 lib and 25 `round_flow` passed, 2 ignored (run by hand).
      `git diff --stat main -- src/game` is empty. One scripted round is the same in every team color and skin tone.
- [x] Playwright 1.65.2 with the release build, Chromium and WebKit, in three parts at the same time: Android 36 passed, desktop 25
      (2 of them on a retry), iPhone and iPad 36; 33 skipped, for other devices. The two retried were smoothness tests of specs 010
      and 012. All four smoothness tests then passed twice each with nothing beside them and no retries: the first change of a team
      color or a skin tone took no longer than the second (83 ms at most, software drawing), nor did the first pitch and swing after.
- [x] SC-008, from the title to a purple team and the tan skin, and Back: 6 to 13 s by key, mouse and touch (20 allowed).
- [x] The `.wasm` is 9,478,269 bytes, 19,610 more than v0.6.0, and the sounds are unchanged: within the 189,173 allowed.
- [x] Frame rate, Windows Chrome on the owner's PC (headless, 1280x720, RTX 3050): 55.6 to 55.8 frames a second and a median of
      18.0 ms, as in v0.6.0. One frame of 135 ms in five rounds of this build, and two (108 and 138) in four of v0.6.0: the PC's own.
- [x] Looked at: all six team colors and all five skin tones in a round and in the picture; black and green with a black bat and the
      dark skin in the other three themes; red in the side view, with the catcher in blue; the tab at 1280x720, 960x540 at the Large
      size, and 667x375 with touch (**emulated**). Each color told apart, the darkest face seen under the helmet.

### T028, the owner's playtest (2026-12-22): "Yes, looks good"

Asked, after a round, whether the team colors and skin tones look right (SC-007), with the four `Team color and skin` steps listed. One
answer for all of them; no browser, viewport or input was named. The build given was the one checked above, on the PC. Phone and tablet:
emulated, checked by Claude only, above.

## Spec 013 every browser (T030) - scripted runs and an emulated iPhone, as for spec 012

Recorded 2026-12-22. **Checked by Claude only**, on the owner's PC, in headless Chrome 159, Edge 159 and Firefox 162, each with a
fresh profile, on the release build above. Window 1280x720: viewport 1264x625 in Chrome, 1256x628 in Edge, 1280x635 in Firefox. A
script in the page sent the keys, the mouse moves and the clicks; nobody watched live. The three ran at the same time, four visits
each: picks by keyboard and a round; the picks checked and every tab by keyboard; the same by mouse; the picks checked and a round.

| Step of `Every browser` | Chrome 159 | Edge 159 | Firefox 162 |
|---|---|---|---|
| 1. A red team and the tan skin by key, each saved at once; the batter in red | Pass | Pass | Pass |
| 1. First pitch, longest frame (second pitch) | 43 ms (18) | 38 ms (19) | 32 ms (18) |
| 1. First swing, longest frame (second swing) | 19 ms (19) | 18 ms (19) | 18 ms (18) |
| 2. Reload: the same picks, in the save, the picture and the round | Pass | Pass | Pass |
| 3. Four tabs by key and by mouse: every row, Back and Restore defaults in view | Pass | Pass | Pass |
| 3. The batter's picture in view, and a click on it does nothing | Pass | Pass | Pass |

In Edge's last visit, after a reload with nothing changed, one swing had a frame of 92 ms (19 for the next); the first visit, the one
the step is about, had none. Safari: Playwright's WebKit as an **emulated** iPhone 15 landscape (734x343 at 3x, touch): the picks by
tap in under 20 s, kept after a reload, then a round with the batter in purple; passed. No real iPhone.

## Spec 013 release gates (T031) - passed, run by Claude; no real phone

Recorded 2026-12-22 on `013-better-player-models` at `2f4b659` plus the uncommitted changes of T005 to T029, on the build of T027.

- [x] Format, lints, the wasm check, `cargo test`, Playwright with WebKit, size and frame rate with all three new players: T027 above.
      `.wasm` and sounds together 19,610 bytes more than v0.6.0, of 189,173 allowed.
- [x] Opening time (SC-009), Windows Chrome 159 on the owner's PC with the graphics card, headless, 1280x720, a fresh profile for
      each run, builds alternating, seconds until the title responds:

      | Medians of 10 runs each | v0.6.0 | Spec 013 | Longer | Allowed |
      |---|---|---|---|---|
      | First visit, first set | 8.055 | 8.095 | 0.040 | 0.25 |
      | First visit, second set | 8.287 | 8.406 | 0.119 | 0.25 |
      | Graphics data saved, first set | 1.450 | 1.453 | 0.003 | 0.25 |
      | Graphics data saved, second set | 1.613 | 1.673 | 0.060 | 0.25 |

      The second set was run because one return visit of the first took 7.847 s in the new build, with the pause of a first visit
      (6.7 s of preparing graphics). It did not come back in the other 19. Likely, not proven: the script closed Chrome before it had
      saved its graphics data.
- [x] Updating from v0.6.0 (desktop Chromium, both builds given their own offline version, on one local address): the first visit
      replaces v0.6.0's offline copy. The settings v0.6.0 wrote (Arcade, Hard, 40% volume, small interface, no camera shake, no timing
      meter, low camera, Turbo, both hands Left, Right loads, a red two-piece aluminum bat) and the Starter and Hard bests are kept,
      with the blue team and the light skin (settings version 10). The title then loads with the server stopped. No console errors.
- [x] The playtests (T011, T018, T028) and the browser checks (T030) are recorded above.
- Not checked: the frame rate on a real phone, as for v0.6.0.

## Release v0.7.0 (spec 013) - checks passed, run by Claude

Recorded 2026-12-23 on `release-v0.7.0`: `main` at `b3489a3`, the same code as spec 013's `4f0285b`, plus the version change to 0.7.0.
No real phone was used.

- [x] The CI checks on this version: format, lints (`-D warnings`), the wasm check, and `cargo test`: 725 and 25 passed, 2 ignored.
      CI itself passed on `main` at `b3489a3`. The rest of the release gates: T031 above, on the same code.
- [x] The release build at 0.7.0: `.wasm` 9,478,250 bytes and the sounds 122,066, together 19,591 more than v0.6.0, within spec 013's
      189,173. Playwright on desktop, in two halves at the same time: 25 passed, 1 skipped (the touch round), no retries. The
      longest frames after a changed team color or skin tone were 67 and 83 ms for the first and second pitch, and the same for the
      swings.
- [x] Updating from v0.6.0 (desktop Chromium, both builds given their own version and offline copy, on one local address): the first
      visit loads v0.7.0 and replaces v0.6.0's offline copy. The settings v0.6.0 wrote (those listed in T031) and the Starter and
      Hard bests are kept, with the blue team and the light skin (settings version 10). The title screen then loads with the server
      stopped. No console errors.
- Not checked, known before release: the frame rate on a real phone (T031), and the iPhone freeze from spec 010 (T013 and T020), which
  only the published site can settle.

## Spec 014 starting point (T001) - v0.7.0, run by Claude

Recorded 2026-12-23 on `014-field-scale` at `29d2908`, before any code of spec 014. That build is kept outside the repository.

- [x] Format, lints, the wasm check, and `cargo test`: 725 and 25 passed, 2 ignored. `.wasm` 9,478,250 bytes, sounds 122,066.
- [x] Playwright with WebKit, in two halves at the same time: 96 passed, 33 skipped. The tablet's red two-piece bat took over 20 s, twice,
      while the PC was compiling; alone it took 9.2 s and passed. Two desktop smoothness tests passed on their second try.

## Spec 014 User Story 1, the bigger field (T012) - passed, run by Claude; phones and tablets emulated

Recorded 2026-12-23 on `014-field-scale` at `29d2908` plus the uncommitted changes of T002 to T011.

- [x] Format, lints, the wasm check, and `cargo test`: 736 and 25 passed, 2 ignored. Every recorded pitch, hit, flight and round of
      v0.7.0 unedited (SC-002). `src/game` differs from `main` only by the scale's name (T002) and tests (T003).
- [x] The follow over at least 16,700 hits, three camera heights and two window shapes: the ball in the frame at every step, and spec 005's
      limits on each step kept.
- [x] Playwright with WebKit, in two halves at the same time: 97 passed, 33 skipped, no retries.
- [x] `.wasm` 9,480,493 bytes, 2,243 more than v0.7.0. The sounds are the same.
- [x] Frame rate, Windows Chrome on the owner's PC (headless, 1280x720), a round's first four swings: 60.0 frames a second, a median of
      16.7 ms and no frame over 20 ms, in three runs of this build and two of v0.7.0. A third run of v0.7.0 failed to load.
- [x] Looked at: waiting, grounders, line drives, fly balls, home runs and misses in both views at 1280x720; the other three themes; an
      **emulated** iPhone 15 landscape and a 1194x834 window; reduced motion in both views, one of them with a left-handed batter. No
      flicker seen in still pictures, no edge of the world that v0.7.0 did not have. The reduced-motion ball was a speck and is fixed.
- Not looked at: a foul, and a home run that only just clears the fence (both are covered by the sweep in `cargo test`). No real phone.

### T013, the owner's playtest (2026-12-23): "looks good, but I do see two problems"

Asked, after a round in each view next to v0.7.0, whether the bigger field looks and plays right (SC-001), with the three `The bigger
field` steps listed. No browser, viewport or input was named. The build given was the one checked above, on the PC. Phone and tablet:
emulated, checked by Claude only, above.

- The foul lines ran through the batter's boxes to the plate, as in v0.7.0. Fixed: they start at the boxes' front chalk, with a test.
- The mound is too close to home. Known, and told before the playtest: User Story 4 moves it (T027 to T033).

## Spec 014 User Story 2, the real fence (T021) - passed, run by Claude; phones and tablets emulated

Recorded 2026-12-23 on `014-field-scale` at `29d2908` plus the uncommitted changes of T002 to T020 and the foul lines.

- [x] The new code with v0.7.0's numbers (325 ft all round, no boost) first: every recorded pitch, hit, flight and round passed
      unedited. Only then were the numbers changed, and the hits and rounds they change recorded again (T018).
- [x] Format, lints, the wasm check, and `cargo test`: 742 and 25 passed, 2 ignored. The directions, angles and spins of all hits, and
      the speeds of those of 100 ft/s or less, are v0.7.0's.
- [x] Home runs per ten, 20,000 simulated swings for each load and difficulty, v0.7.0 then now (SC-008 allows 1.0), for no load, tap,
      perfect load and overswing. Starter: 6.5 6.5, 8.1 8.1, 9.2 9.1, 3.4 2.8. Medium: 4.2 4.2, 5.9 5.9, 8.3 8.2, 2.8 2.2. Hard: 3.2 3.2,
      4.7 4.8, 7.5 7.5, 2.4 2.0.
- [x] The camera sweeps of T007 and T011 over the harder hits: the ball in the frame at every step, spec 005's limits unedited.
- [x] Playwright with WebKit, in two halves at the same time: 97 passed, 33 skipped, no retries. A Hard round now starts a new best and
      leaves v0.7.0's three byte for byte.
- [x] `.wasm` 9,481,617 bytes, 3,367 more than v0.7.0.
- [x] Frame rate, Windows Chrome on the owner's PC (headless, 1280x720), four swings: 55.9 frames a second, a median of 18.0 ms and no
      frame over 20 ms, in two runs of this build and one each of v0.7.0 and User Story 1.
- [x] Looked at: a foul, line drive, fly ball, pop-ups, home runs and a miss, over both views and all four themes; reduced motion from
      the plate; a 1194x834 window; an **emulated** iPhone 15 landscape. The foul lines stop at the boxes.
- Not looked at: a home run that only just clears the fence (covered by `cargo test`). No real phone.

### T022, the owner's playtest (2026-12-23): "Keep it"

Asked whether to keep the real fence with the scaled hitting, next to User Story 1's build with the 325 ft fence, with the steps of `The
real fence` listed. **Kept** (FR-014, SC-009), so best scores start new. No browser, viewport or input was named. The build given was the
one checked above, on the PC. Phone and tablet: emulated, checked by Claude only, above.

## Spec 014 User Story 3, how hits feel (T025) - passed, run by Claude; phones and tablets emulated

Recorded 2026-12-23 on `014-field-scale` at `29d2908` plus the uncommitted changes of T002 to T023. T023 adds a test only: the `.wasm` is
byte for byte T021's (9,481,617 bytes). Two paces are ready for the owner: A, that build (Natural 1.5 and Quick 1.8 path points a step),
and B, 1.65 and 2.0, built outside the repository. Turbo is 3.0 in both.

- [x] Format, lints, the wasm check, and `cargo test`: 743 and 25 passed, 2 ignored. T023: every setting starts faster than Natural
      glides, and Natural, Quick and Turbo take less time in that order, on the longest and shortest hit of each type. One exception: the
      longest pop-ups take the 4.2 s limit on both Natural and Quick.
- [x] A typical home run to the fence, A: 2.38, 2.03 and 1.32 s. B on Natural: 2.18 s. Over B, only the recorded follow and the time
      windows in the tests differ; the camera's limits all pass unedited.
- [x] Playwright with WebKit, in two halves at the same time: 97 passed, 33 skipped, two of them on the second try. The tablet's touch
      round had an error from the PC's audio device, and the desktop smoothness test one frame of 217 ms. Alone, both passed first time,
      with the first pitch and hit as smooth as the second (83 ms each; 50 ms more is allowed).
- [x] Frame rate, Windows Chrome on the owner's PC (headless, 1280x720), four swings: 55.8 frames a second, a median of 18.0 ms and no
      frame over 20 ms, the same for A, B and v0.7.0.
- [x] Looked at, 1280x720: a line drive, a pop-up and a fly ball from the plate, home runs in the side view, and a fly ball and a home run
      with reduced motion, whole in one still shot.
- Not looked at: hits next to v0.7.0 as recordings. No real phone.

### T026, the owner's playtest (2026-12-23): "A: as it is"

Asked which pace feels better on Natural, with the four `The hits` steps listed and v0.7.0 on the same page. **A is kept**: Natural 1.5,
Quick 1.8 and Turbo 3.0 path points a step, from a start of 1.7 (SC-006). No browser, viewport or input was named. The build given was the
one checked above, on the PC. Phone and tablet: emulated, checked by Claude only, above.

## Spec 014 User Story 4, the mound and the timing (T032) - passed, run by Claude; phones and tablets emulated

Recorded 2026-12-23 on `014-field-scale` at `29d2908` plus the uncommitted changes of T002 to T031, with the middle pitch times (fastball
90, 75 and 68 steps). Two more builds, fast (72, 60, 54) and slow (113, 94, 85), were made outside the repository.

- [x] Where every pitch crosses, how early and late it can be hit, the speed shown, and the hit that each swing gives were recorded before
      the mound moved, and pass with all three times. So do the golden rounds, with their results unedited (FR-021).
- [x] Format, lints, the wasm check, and `cargo test`: every one of 747 and 25 passed, 2 ignored. Three tests that failed in the full run
      or with the slow times had hold times written for a 72-step pitch; they were edited and run again on their own.
- [x] The same tests with the other two times: all passed but recorded paths and poses, tests with hold times for one pitch time, and two
      real differences. Fast: the earliest swings wait 11 steps for the ball, not 10. Slow: in Hard, an overswing needs a load begun at
      the very start of the windup.
- [x] Playwright with WebKit, in three groups at the same time and the tests that measure time alone after them: 97 passed, 33 skipped,
      no retries. The first pitch and swing are as smooth as the second.
- [x] `.wasm` 9,481,777 bytes, 3,527 more than v0.7.0.
- [x] Frame rate, Windows Chrome on the owner's PC (headless, 1280x720), four swings: 55.8 to 56.1 frames a second and a median of 18.0 ms
      in four runs, as before this story. One run had one frame of 120 ms; it did not come again in the next three.
- [x] Looked at: the windup, the release and the pitch in both views at 1280x720 and from the plate at 844x390, next to User Story 3's
      build; line drives and a home run, one with both hands left. The ball was 28% smaller at the release and is now drawn as big as before.
- Not looked at: Medium's and Hard's pitches in pictures. No real phone.

### T033, the owner's playtest (2026-12-23): the mound is kept, with their own pitch times

"I like fast and the new distance, however wondering if starter is 0.65, medium is 0.55, and hard is 0.45?" The new distance is **kept**
(FR-022, SC-007), and the fastball takes 78, 66 and 54 steps. No browser, viewport or input was named. They had not yet played these
exact times when this was written: Hard's is the fast build's, and the other two are 0.05 s longer than it.

The checks of T032 again, with these times:

- [x] Format, lints, the wasm check, and `cargo test`: 747 and 25 passed, 2 ignored; one of them after its limit was changed, on its
      own. A swing at the window's start now waits up to 11 steps for the ball on Starter and 12 on Medium and Hard, and the test covers
      all three; it covered Starter only.
- [x] Playwright with WebKit, in four groups and the timed ones alone: 97 passed, 33 skipped. "A batter changed mid-round" needed a second
      try twice. On the emulated tablet its round had not ended in the 150 s the test allowed; the same round takes 123 and 153 s on this
      build and 115 and 126 s on User Story 3's, so it was slow, not stuck, and the limit is now 240 s. On desktop, Settings was not seen
      in 15 s once, while the other groups ran; it passed three times out of three after that.
- [x] `.wasm` 9,481,833 bytes, 3,583 more than v0.7.0.
- [x] Frame rate, as in T032: 60.0 frames a second, median 16.7 ms, none over 20 ms, the same as User Story 3's build beside it.
- Not looked at again in pictures. No real phone.

"Yes, finish the spec" (2026-12-24), asked whether these times feel right, with a build that has them on the page.

## Spec 014 every browser (T036) - scripted runs and an emulated iPhone, as for spec 013

Recorded 2026-12-24. **Checked by Claude only**, on the owner's PC, in headless Chrome, Edge and Firefox, each with a fresh profile, on
the build of T033. Window 1280x720: viewport 1264x625 in Chrome, 1256x628 in Edge, 1280x635 in Firefox. A script in the page sent the
clicks and the keys; nobody watched live. The three ran at the same time, five visits each, with a swing at the first pitch in each.

| Step of `Every browser` | Chrome | Edge | Firefox |
|---|---|---|---|
| 1. Plate view, started by mouse: first pitch, longest frame (later play) | 27 ms (19) | 26 ms (20) | 20 ms (21) |
| 1. Plate view: first swing and hit, longest frame (second swing) | 32 ms (17) | 37 ms (17) | 28 ms (18) |
| 1. Side view, started by key: first pitch (later play) | 21 ms (20) | 20 ms (25) | 26 ms (25) |
| 1. Side view: first swing and hit (second swing) | 23 ms (17) | 23 ms (17) | 31 ms (23) |
| 2. Ballpark, Arcade, Broadcast and Minimal: the ball seen in the far field, no flicker in three frames in a row | Pass | Pass | Pass |
| The bests v0.7.0 saved are untouched | Pass | Pass | Pass |

- Arcade's visit failed at first in all three: the script looked for a gold Start button, and Arcade's is not gold. Started by key, it
  passed. The pictures looked at were Chrome's and Firefox's; Edge's were checked by the script only. Flicker was looked for in still
  pictures, not in video.
- 3. Safari: Playwright's WebKit as an **emulated** iPhone 15 landscape (734x343, touch): three or four pitches in each view. The mound,
  the pitcher and the let-go are seen in both, and a home run was hit from the plate. No page errors. No real iPhone.
- Seen there, and the same in v0.7.0: on a phone, a long result message reaches under the score box. Not from this spec, not fixed.

## Spec 014 release gates (T037) - passed, run by Claude; no real phone

Recorded 2026-12-24 on `014-field-scale` at `29d2908` plus the uncommitted changes of T002 to T035, on the build of T033. After that
build only one unit test, one browser test's time limit and documents changed.

- [x] User Stories 1 and 3 accepted (T013, T026), 2 and 4 kept (T022, T033). One release (FR-024).
- [x] Format, lints, the wasm check, and `cargo test`: 747 and 25 passed, 2 ignored, in one full run.
- [x] Playwright with WebKit: 97 passed, 33 skipped, two on a second try, explained in T033 above.
- [x] `.wasm` 9,481,833 bytes and sounds 122,066, together 3,583 more than v0.7.0, of 96,003 allowed.
- [x] Frame rate: T033 above.
- [x] Opening time (SC-010), as for spec 013, builds alternating, medians of 10 runs each:

      | Seconds until the title responds | v0.7.0 | Spec 014 | Longer | Allowed |
      |---|---|---|---|---|
      | First visit | 8.216 | 8.328 | 0.112 | 0.25 |
      | Graphics data saved | 1.460 | 1.454 | -0.006 | 0.25 |
- [x] Updating from v0.7.0 (desktop Chromium, both builds given their own offline version, on one local address): the first visit
      replaces v0.7.0's offline copy. Every setting is kept (settings version 10, unchanged). The Starter and Hard bests are still saved
      under their old names, and no best is shown under the new ones. The title then loads with the server stopped. No console errors.
- Not checked: a real phone, as for v0.7.0.

## Spec 014, a smaller ball (T039) - passed, run by Claude; phones and tablets emulated

Recorded 2026-12-24 on `014-field-scale` at `2e5a4e0` plus the uncommitted change. After playing the finished build the owner said of the
ball: "it sort of looks like a beachball in side view, and a bit too big in plate view". Three sizes were on one page to play, the one of
that build, "Smaller" and "Smallest", and they picked "Smallest" (sizes in `specs/014-field-scale/research.md` R10). No browser, viewport
or input was named.

- [x] Format, lints, the wasm check, and `cargo test`: 747 and 25 passed, 2 ignored, in one full run. The tests of the ball's size have the
      new sizes. The clear space beside the zone is still measured in v0.7.0's ball widths, so the check asks for as much as before.
- [x] Playwright with WebKit, in four groups and the timed ones alone: 97 passed, 33 skipped. "The hands picked by key, click or tap" needed
      a second try once on desktop: a hand was not saved within 15 s while the other groups ran. It then passed four times out of four alone.
- [x] `.wasm` 9,481,806 bytes, 3,556 more than v0.7.0.
- [x] Frame rate, Windows Chrome on the owner's PC (headless, 1280x720), four swings: 55.8 frames a second, median 18.0 ms, none over
      20 ms, the same as the build before beside it.
- [x] The `Every browser` script again, in headless Chrome, Edge and Firefox at the same time, five visits each: every check passed in all
      three, in both views and all four themes.
- [x] Playwright's WebKit as an **emulated** iPhone 15 landscape, both views: no page errors, the ball seen in the hand.
- [x] Looked at: the ball in the glove, in the hand, on its way in, just off the bat, far out and in the mitt.
- Not run again: opening time and updating from v0.7.0. The change adds no file, material or saved value. No real phone. In the side view
  the ball is 3 to 4 pixels wide in a 1280x720 window, which the owner was told before picking.

## Release v0.8.0 (spec 014) - checks passed, run by Claude

Recorded 2026-12-24 on `release-v0.8.0`: `main` at `67bbd02`, the same code as spec 014's `0ddd630`, plus the version change to 0.8.0.
No real phone was used.

- [x] The CI checks on this version: format, lints (`-D warnings`), the wasm check, and `cargo test`: 747 and 25 passed, 2 ignored.
      CI itself passed on `main` at `67bbd02`. The rest of the release gates: T037 and T039 above, on the same code.
- [x] The release build at 0.8.0: `.wasm` 9,481,839 bytes and the sounds 122,066, together 3,589 more than v0.7.0, of 96,003 allowed.
      Playwright on desktop, in two halves at the same time and the timed ones alone: 25 passed, 1 skipped (the touch round), no retries.
- [x] Updating from v0.7.0 (desktop Chromium, both builds given their own version and offline copy, on one local address): the first
      visit loads v0.8.0 and replaces v0.7.0's offline copy. Every setting is kept (settings version 10, unchanged). The Starter and Hard
      bests are still saved under their old names, and are not shown, since bests start new with the real fence. The title screen then
      loads with the server stopped. No console errors.
- Not checked, known before release: any of it on a real phone, and the iPhone freeze from spec 010 (T013 and T020), which only the
  published site can settle.
