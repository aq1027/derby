# Implementation Plan: Unified Game UI

**Branch**: `002-unified-game-ui` | **Date**: 2026-12-10 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/002-unified-game-ui/spec.md`

## Summary

Replace the spec 001 text-only interface with a themed, role-based UI: a scoreboard HUD, distinct
panels for every menu state, a results table, a post-swing timing meter, and a settings menu offering
four switchable themes plus volume, interface size, reduced motion, camera shake, and timing-meter
options. The interface is rebuilt under `src/presentation/ui/` on Bevy 0.20.1's own headless widgets,
picking, and input-focus features. Every color, size, and spacing value comes from one `Theme` token
set per theme, applied by a restyle system so themes switch instantly. Game rules in `src/game/` are not
modified; the presentation snapshot becomes typed and gains a per-round swing log.

## Technical Context

**Language/Version**: Rust 1.98.0; edition 2024 (unchanged)

**Primary Dependencies**: Bevy 0.20.1, adding its `bevy_ui_widgets` and `ui_picking` features (no new
crates); serde / serde_json (unchanged); Trunk 0.22.2

**Storage**: Browser local storage; `derby.settings` moves to schema version 2 with v1 migration;
`derby.record` unchanged

**Testing**: `cargo test` (rule tests unchanged; new unit tests for tokens, contrast, settings
migration, timing readings, pitch numbering, swing log, keyboard map, CSS/token parity); manual browser
walkthrough recorded in `tests/browser-smoke.md`

**Target Platform**: Chrome 140+ and Firefox 141+ desktop (Edge verified in 001); WebAssembly build on
GitHub Pages; native desktop build for development

**Project Type**: Single-package Rust/Bevy game with a static PWA shell (unchanged)

**Performance Goals**: Spec 001 targets hold in every theme: 60 fps for 95% of play at 1280x720, swing
feedback under 100 ms; theme or size change visible within 100 ms (SC-010)

**Constraints**: Compressed download growth ≤ 5% including typefaces (about 450 KB on the current
9.1 MB build); offline-capable; no rule, timing, or scoring change (FR-020); HUD never intercepts swing
clicks (FR-005); desktop mouse and keyboard only

**Scale/Scope**: 4 themes × 7 screens, 6 settings, 3 interface sizes, up to 3 bundled subset
typefaces

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-checked after Phase 1 design.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. Browser-first playability | PASS | Every story has a browser walkthrough; the loading page is themed in the web shell itself; all checks recorded in `tests/browser-smoke.md` |
| II. Client-only by default | PASS | Settings stay in local storage; typefaces are bundled and cached for offline use |
| III. Vertical slices | PASS | Stories ship in order: HUD (P1) → screens (P1) → meter (P2) → settings and themes (P2) → keyboard (P3); each is playable on its own. No modes, progression, or unlockables |
| IV. Deterministic, testable rules | PASS | `src/game/` is untouched; the swing log and timing readings are pure functions of rule-owned results and are unit-tested; SC-008 compares identical input sequences |
| V. Performance and simplicity | PASS with gate | No new crates; Bevy features measured against a 250 KB gate with a documented fallback (research R1); font subsets ≤ 40 KB each; size measured before and after |
| Delivery: licensing | PASS | Only OFL typefaces, documented in `assets/README.md`; downloading them needs owner approval at task time |
| Delivery: budgets recorded | PASS | Size, frame rate, and latency budgets above and in quickstart |

Post-design re-check (after Phase 1): still PASS. The design adds one UI-only resource
(`SettingsOverlay`) instead of a new round state, keeps settings in the existing storage key, and
confines literals to one file, which keeps the code explicit enough to inspect (principle V).

## Project Structure

### Documentation (this feature)

```text
specs/002-unified-game-ui/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── checklists/
│   └── requirements.md
├── contracts/
│   ├── ui-screens.md
│   ├── theme-tokens.md
│   └── settings-storage.md
└── tasks.md              # created by /speckit-tasks
```

### Source Code (repository root)

```text
Cargo.toml                       # + bevy features: bevy_ui_widgets, ui_picking
src/
├── app.rs                       # typed PresentationSnapshot, SwingLog, pitch_number; font preload
├── game/                        # unchanged
├── platform/
│   └── persistence.rs           # PlayerSettings v2, migration, ThemeId/UiSize serde
└── presentation/
    ├── mod.rs
    ├── theme.rs                 # NEW: ThemeId, Theme tokens x4, contrast helpers, ActiveTheme
    ├── animation.rs             # result callout removed (moved to ui/hud.rs); sound gain from settings;
    │                            #   M toggle moved out
    ├── camera.rs                # shake gated by effective_camera_shake; V toggle moved out
    ├── input.rs                 # swing input, unchanged
    ├── stadium.rs               # unchanged
    └── ui/                      # replaces ui.rs
        ├── mod.rs               # GameplayUiPlugin, UiScreen derivation, SettingsOverlay, UiScale
        ├── roles.rs             # role components + restyle system
        ├── widgets.rs           # themed button, stepper, toggle, panel, table-row builders
        ├── input_map.rs         # Enter/Esc/R/M/V/Left/Right → UiAction; single dispatcher
        ├── hud.rs               # scoreboard, controls reminder, result callout, timing meter
        ├── screens.rs           # title, paused, results, load-failure panels
        └── settings.rs          # settings menu and live preview
assets/
├── fonts/                       # NEW: up to 3 OFL subset .ttf files
└── README.md                    # + font provenance
web/
└── index.html                   # data-theme bootstrap, per-theme CSS variables, @font-face
tests/
├── round_flow.rs                # + identical-input determinism across settings (SC-008)
└── browser-smoke.md             # + spec 002 walkthrough results
```

**Structure Decision**: Keep the single package. Split the 500-line `ui.rs` into a `ui/` module with
one file per concern so themed screens stay small and inspectable. Add `theme.rs` as the only home for
visual literals. Rules in `src/game/` are frozen for this feature.

## Phase 0 Decisions

See [research.md](research.md). Key decisions:

- R1: Bevy headless widgets + picking + input focus, behind a 250 KB size gate with a fallback.
- R2/R3: Role components and one restyle system; four compile-time themes.
- R4: Up to three OFL typeface subsets (≤ 40 KB each), preloaded; Minimal uses the default face.
- R5/R6: Settings schema v2 with field-wise fallback; volume steps of 10%, default 50% = 001 gain 0.1.
- R7: `UiScale` = viewport height factor × size factor.
- R8: Timing meter reads `contact_offset` and a new `swung` flag recorded outside the rules.
- R9/R10: Typed snapshot and a single shortcut dispatcher as 001-review groundwork.
- R11: Loading page themed from local storage before first paint, with a CSS/token parity test.
- R12: Settings is a UI overlay, not a round state.

## Phase 1 Design Summary

- [data-model.md](data-model.md): `ThemeId`, `Theme`, `PlayerSettings` v2, `UiSize`, `Outcome`,
  `SwingLogEntry`/`SwingLog`, `TimingReading`, revised `PresentationSnapshot`, `SettingsOverlay`,
  `UiScreen`.
- [contracts/ui-screens.md](contracts/ui-screens.md): state-to-screen table, HUD zones, menu contents,
  focus order, full keyboard map.
- [contracts/theme-tokens.md](contracts/theme-tokens.md): required tokens, contrast rules, audit.
- [contracts/settings-storage.md](contracts/settings-storage.md): v2 JSON, read and migration rules,
  web shell read.
- [quickstart.md](quickstart.md): baseline capture, tests, theme audit grep, size budget, walkthrough.

## Suggested Delivery Order

1. **Groundwork** (no visible change): baseline measurements; typed snapshot with `pitch_number` and
   swing log; settings v2 with migration; shortcut consolidation; Bevy feature size gate.
2. **US1**: `theme.rs` with Ballpark only, roles and restyle, scoreboard HUD.
3. **US2**: title, paused, results, and load-failure panels; themed web shell for Ballpark.
4. **US3**: result callout and timing meter.
5. **US4**: remaining three themes and fonts, settings menu with live preview, volume, size, shake,
   meter toggle.
6. **US5**: keyboard focus navigation and steppers by keyboard.
7. **Release gates**: audit grep, contrast tests, size budget, browser walkthrough in all themes, frame
   rate, offline settings restore.

## Risks

| Risk | Mitigation |
|------|------------|
| Bevy widget and picking features push WASM past budget | Size gate in groundwork; fallback to extended hit test (R1) |
| HUD zones overlap the pitch path at some aspect ratios | Zones in percentages, screenshot checks at 960x540 and 2560x1440; camera framing untouched |
| Picking captures clicks meant as swings | HUD entities are non-pickable; swing input reads raw mouse state as in 001; regression test on swing count |
| Theme colors fail contrast over translucent Broadcast bars | Contrast tests blend over the field's darkest and lightest colors |
| Font download licensing | OFL only, provenance table, owner approval before download |

## Complexity Tracking

No constitution violations require justification.
