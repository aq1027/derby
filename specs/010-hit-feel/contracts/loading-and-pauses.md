# Contract: Loading and Pauses

Extends spec 001's loading screen and spec 006's [web-shell.md](../../006-touch-mobile-controls/contracts/web-shell.md).

## The recording script (`tests/t062-perf-console.js`)

- Every gap between frames longer than 100 ms while the page is in view is listed, however long. A gap that includes hidden time
  is left out (FR-009).
- For each: when, how long, and what happened from half a second before it to its end: the last key, tap or click; sounds started, and
  how long that call took; graphics programs used for the first time; the swing's number.
- The frame rate table keeps leaving out gaps over a second, and says how many it left out.
- `derbyPerf.report()` starts with the list of pauses. With none it says `No pause over 100 ms`.
- It still works pasted in a console and from a phone bookmark.
- It only reads and times. It sends nothing anywhere.

## Loading

| Moment | The page shows |
|--------|----------------|
| Download | The loading screen with its progress bar, as today |
| Game started, still loading or preparing | The same screen, "Getting the field ready...", with a moving bar |
| Title drawn | The title. The loading screen is gone |
| Sounds or fonts fail | The game's own failure screen with Retry |
| The game itself fails to download or start | The page's failure message with Retry, as today |

- The moving bar uses CSS `transform`, so it moves while the page is busy. With `prefers-reduced-motion` it stands still.
- The stand-ins drawn while preparing are never seen: the loading screen covers the canvas.
- Preparing makes no sound, saves nothing, changes no setting and does not move the rule clock.
- It never takes more than 10 seconds. After that the game goes on without it.
- A Start by key, click or tap made once the title can be seen starts the round (FR-013).
- A retry after a failure does not prepare again.
- The copy kept for playing offline is made once the game is up, from what the page has just downloaded where the browser kept it
  (FR-020). Spec 001's "one complete successful online load" now ends when that copy is made, a little after the title shows.

## If the recording points at sound

**Open**: there is no recording yet, muted or not, so this is neither needed nor ruled out (T013, T018).

Each sound is started once at zero volume on the player's first tap or key, so that the first contact does not wait for it. This part
is built only if the muted recording has no pause and the one with sound does (research R7).

## Rules the tests enforce

- Every entity that has a mesh and a standard material and starts hidden gets one stand-in with the same mesh layout and material
  settings, the streak's strip included. After preparing, no stand-in is left.
- `AssetsReady` is not sent before preparing is done, and is sent after 10 seconds at the latest.
- Settings, snapshot and rule clock are the same after preparing as before.
- Playwright, every browser: the loading screen is still up when the canvas first exists; Enter, or a tap on Start, the moment it goes
  starts a round.
- Playwright, Chromium without the graphics card: the longest pause around the first hit is at most 50 ms longer than around the
  second, and the same for the first and second camera change (SC-006a).
- Playwright, Chromium with its disk cache and the offline worker allowed: a first visit asks the server for the `.wasm` once. With the
  server off, the title shows and a round starts. A visit after a new build replaces the old copy (SC-011).
