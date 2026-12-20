# Data Model: Handedness

## Hand (rules)

Right or left. `Right` is the default.

| Method | Meaning |
|---|---|
| `sign()` | +1 for right, −1 for left: the factor on x that takes right-handed terms to this hand's |

## Match-up (rules)

The two hands of a round, fixed from its start to its end (FR-009).

| Field | Type | Notes |
|---|---|---|
| `batter` | Hand | Where the batter stands, the pull side, which side of the plate is inside |
| `pitcher` | Hand | The throwing arm, which way each pitch breaks |

**Default**: right against right, which is every round today.

**Derived**: whether the hands are the same. A pitch's side as the batter sees it flips when they differ.

## Pitch (rules, changed)

Built from a plan in the pitcher's terms and a match-up.

| Field | Change |
|---|---|
| target, break | Mirrored across the pitch line for a left-handed pitcher |
| location (world) | New accessor: where the pitch really crosses, for the review (spec acceptance 2.4) |
| location (batter's terms) | Sets the ideal swing moment and the pull from location: + is inside to this batter |
| plan | Unchanged, in the pitcher's terms; Hard reads and records it as today (FR-014) |

## Launch (rules, changed)

| Method | Meaning |
|---|---|
| `mirrored()` | Spray and sidespin negated; speed, launch angle, backspin, sweet spot and crush kept |

A left-handed batter's launch is the right-handed launch from the same draws, mirrored (research R1).

## Player settings (storage, changed)

`derby.settings` version 8 adds:

| Field | Stored as | Default and reading rules |
|---|---|---|
| `batter_hand` | `"right"` or `"left"` | `"right"`; missing or unknown reads as right |
| `pitcher_hand` | `"right"` or `"left"` | `"right"`; missing or unknown reads as right |

Versions 1 to 7 are read as today, and both hands start right. Every other field and the best scores are kept (FR-010, FR-013).

## Figure poses (drawing, changed)

| Piece | Change |
|---|---|
| Batter's pose, swing and streak | Worked out in right-handed terms, then reflected when the batter is left-handed |
| Pitcher's pose and held ball | Worked out in right-handed terms, then reflected when the pitcher is left-handed |
| Catcher | Unchanged; always posed from the ball where it really is |

Reflection across the pitch line: a translation's x is negated; a rotation `(x, y, z, w)` becomes `(x, −y, −z, w)`.

## Settings rows (interface, changed)

| Row | Values | Place |
|---|---|---|
| Batter | Right, Left | General tab, first |
| Pitcher | Right, Left | General tab, after Batter |

While a round is paused and a row's value differs from the round's, its value reads "Left, next round" or "Right, next round".

## Settings tab (interface, new; User Story 4)

General, Video or Audio. Which rows each holds is in [contracts/settings-rows.md](contracts/settings-rows.md) `The tabs`.

| Field | Where | Notes |
|---|---|---|
| shown tab | The Settings overlay, beside the row focus it keeps | General when the page opens; kept until a reload; not saved |

**Transitions**: picking a tab shows it. Leaving Settings keeps it. A reload goes back to General. Restore defaults does not change it.
