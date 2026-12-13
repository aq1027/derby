# Contract: Web Shell

**Covers**: FR-012, FR-013, FR-016, FR-021; US1, US5. Research R5, R6, R10.

All changes are in `web/index.html` and `web/manifest.webmanifest`. None of them change what a desktop
keyboard-and-mouse player sees.

## Viewport

```html
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover" />
```

## CSS additions

| Rule | Purpose |
|------|---------|
| `html, body { overscroll-behavior: none; }` | no pull-to-refresh or bounce |
| `body { height: 100%; height: 100dvh; box-sizing: border-box; padding: env(safe-area-inset-top) env(safe-area-inset-right) env(safe-area-inset-bottom) env(safe-area-inset-left); }` | follow the visible height; keep clear of notches and the home indicator (all insets are 0 on desktop) |
| `body { user-select: none; -webkit-user-select: none; -webkit-touch-callout: none; -webkit-tap-highlight-color: transparent; }` | no text selection, long-press callout or tap flash |
| `canvas { touch-action: none; }` | no scroll, pinch or double-tap zoom on the game |

The existing `contextmenu` handler on the canvas stays. The loading panel and the Retry button keep
working by touch (they are HTML).

## Audio shim

A small inline script, before the game loads:

1. Wraps `window.AudioContext` (and `webkitAudioContext` if present) so each created context is kept
   in a list.
2. On the first `pointerup`, `touchend` or `keydown` on the window, calls `resume()` on every listed
   context still `suspended`, then removes its listeners.
3. Never throws: every step is guarded, and a missing `AudioContext` leaves everything as it is.

## Manifest

`"orientation": "landscape"` (was `"any"`). Nothing else changes.

## Checks

- Desktop Chrome, Firefox, Edge: the page looks and behaves as in spec 005 (insets are 0; selection and
  callouts were never part of play).
- Phones: no zoom, scroll, refresh, selection, callout or tap flash during a round (SC-004); the game is
  clear of the notch and home indicator; it follows the address bar without cut-off or scroll; sound
  starts after the first tap.
- Installed on Android (from the published site or `localhost` over USB port forwarding): opens in
  landscape, full screen, and plays offline.
