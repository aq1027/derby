# Contract: UI Screens, Actions, and Input

Defines what each screen shows, which actions it offers, focus order, and keyboard behavior. Extends
spec 001's `contracts/gameplay-states.md`; round states and their transitions are unchanged.

## State → screen

| RoundState | SettingsOverlay | Screen | Field dim |
|------------|-----------------|--------|-----------|
| Loading | – | Loading (web shell) | n/a |
| LoadFailure | – | Load failure | yes |
| Title | closed | Title | yes |
| Title | open | Settings (return to Title) | yes |
| Ready, PitchInFlight, Result | – | In-round HUD | no |
| Paused | closed | Paused | yes |
| Paused | open | Settings (return to Paused) | yes |
| Complete | – | Results | yes |

Only one menu panel is visible at a time. The settings overlay cannot open in any other state.

## In-round HUD layout (1280x720 reference, scaled by `UiScale`)

| Element | Zone | Shown in | Pointer |
|---------|------|----------|---------|
| Scoreboard: "Pitch N of 10", score, home runs | Top-left, at most 30% width × 14% height | Ready, PitchInFlight, Result, Paused | Ignored (not pickable) |
| Controls reminder: "Space / Click swing · Esc pause" | Bottom-left, one line, caption size | Ready only | Ignored |
| Result callout: timing label, outcome, distance, +points | Top-center, centered at 14% height; one too tall for the 2-26% zone starts at 2% (spec 007) | Result only | Ignored |
| Timing meter | Bottom-center, 84-95% height band, at most 40% width | Result only, when `timing_meter` is on | Ignored |

- No element may overlap the screen-space path from release point to plate or the batter; the browser
  smoke test checks this with a screenshot at 960x540 and 2560x1440 in every theme at Large size.
- No HUD element is pickable, so `src/presentation/input.rs` keeps receiving every click as a swing.
- No timing indicator is visible in Ready or PitchInFlight.
- With reduced motion, the callout and meter appear instantly; otherwise the callout may scale in over
  no more than 150 ms. Entrance animation and result sound play once per result, never on restyle.

## Menu screens

> **Changed by spec 011**: the controls lists on the title and the pause menu read each action first, then its key, with the keys
> lined up (spec 011 [spec.md](../../011-handedness/spec.md) FR-017).

Focus order is top to bottom, then left to right. The first listed action receives focus when the screen
opens (keyboard focus ring is visible only after a key press, per `InputFocusVisible`).

### Title
- Heading: "Home Run Derby". Subheading: "Best: N" only when a local best exists.
- Body: controls list (Space / Click swing, Esc pause, Enter start, R restart, M mute, V reduced motion)
  and scoring rule ("1 point per 4 ft, +100 per home run").
- Actions: **Start** (primary), **Settings**.

### Paused
- Heading: "Paused". Body: "Pitch N of 10 · Score S · HR H" and the controls list.
- Actions: **Resume** (primary), **Restart**, **Settings**, **Title**.

### Settings

> **Changed by spec 011**: the rows are in three tabs, General, Video and Audio, and only the shown tab's rows are drawn. Focus
> order is the three tabs, the shown tab's rows, Back, Restore defaults. The preview shows on Video only. New rows Batter and
> Pitcher are in General. See [settings-rows.md](../../011-handedness/contracts/settings-rows.md) for each tab's rows.

> **Changed by spec 012**: a fourth tab, Customization, comes after General, with the bat's rows and its picture. Focus order starts
> with the four tabs. See [customization-tab.md](../../012-wood-aluminum-bats/contracts/customization-tab.md).

> **Changed by spec 013**: Customization also has Team color and Skin tone, and a picture of the batter beside the bat's. See
> [team-and-skin.md](../../013-better-player-models/contracts/team-and-skin.md).

- Heading: "Settings". A live sample scoreboard and sample timing meter (IDEAL marker) preview the
  active theme and size.
- Rows (stepper = ◀ value ▶; toggle = value text that flips on activate):

| Row | Control | Values |
|-----|---------|--------|
| Theme | stepper | Ballpark Scoreboard, TV Broadcast, Clean Minimal, Retro Arcade |
| Volume | stepper with 10-segment bar | 0%-100% in 10% steps; label "Muted" when muted |
| Interface size | stepper | Small, Medium, Large |
| Reduced motion | stepper | Follow system (On/Off), On, Off |
| Camera shake | toggle | On, Off (shows "Off (reduced motion)" when overridden) |
| Timing meter | toggle | On, Off |

- Actions: **Back** (returns to `return_to`), **Restore defaults**.
- Every change applies and saves immediately; there is no Apply button.

### Results
- Heading: "Round Complete". Summary: score (display size), home runs, longest hit.
- New best: badge reading "NEW BEST" with an icon shape, or "Best: N" otherwise; omitted if no storage.
- Table: 10 rows `# | Timing | Result | Distance | Points`; Miss rows show "–" for distance.
- Actions: **Play again** (primary, same as Start), **Title**.

### Load failure
- Heading: "Couldn't load the game". Body: one-line reason. Action: **Retry** (primary).

## Keyboard map

| Key | Title | Settings | In round | Paused | Results | Load failure |
|-----|-------|----------|----------|--------|---------|--------------|
| Tab / Shift+Tab, Up / Down | move focus | move focus | – | move focus | move focus | – |
| Enter | activate focused (default Start) | activate focused | – | activate focused (default Resume) | activate focused (default Play again) | Retry |
| Space | activate focused | activate focused | swing (PitchInFlight only) | activate focused | activate focused | Retry |
| Left / Right | – | step focused stepper | – | – | – | – |
| Escape | – | close settings | pause | resume | – | – |
| R | – | – | – | restart | restart | – |
| M | mute toggle | mute toggle | mute toggle | mute toggle | mute toggle | – |
| V | reduced-motion toggle | reduced-motion toggle | reduced-motion toggle | reduced-motion toggle | reduced-motion toggle | – |

- "activate focused (default X)": with no focused action, Enter runs X, preserving spec 001 behavior.
- A stepper row is one focus stop (its ◀ and ▶ are not separate stops); Enter or Space on it steps
  it forward, like ▶. Toggles flip on Enter or Space and ignore Left/Right.
- Escape in Settings never also toggles pause in the same frame.
- A click or key that starts or resumes play is consumed and never becomes a swing in the same frame
  (spec 001 guard in `map_swing_input` is kept).
- All shortcuts produce `UiAction` messages through one dispatcher; settings changes from keys are
  reflected in the Settings screen on the same frame.
