# Contract: Figures

What the figures are made of and the checks their poses must pass. Implemented in
`src/presentation/figures.rs`. Every size is a named constant (the values below are *starting*; tune
them freely as long as the checks pass).

## Build (FR-001, FR-002, FR-016)

> **Changed by spec 012**: the bat is no longer two blocks of light wood. It is one round, turned shape with a knob, handle, barrel
> and rounded end, inside the two blocks' size past the knob, in the material, color and shape picked in Settings. See
> [bat-look.md](../../012-wood-aluminum-bats/contracts/bat-look.md).

> **Changed by spec 013**: the players are rounded, not blocky, in clothes and gear made from rings in code, and the batter's team
> color and skin tone are picked in Settings. The joints, poses and timing below have not changed. See
> [players-look.md](../../013-better-player-models/contracts/players-look.md).

Blocky figures from shared cuboid meshes; no assets, no third-party art.

| Part | Size (w × h × d) | Parent joint |
|------|------------------|--------------|
| Head | 0.28 × 0.28 × 0.28 | Neck |
| Torso | 0.40 × 0.55 × 0.24 | Spine |
| Pelvis block | 0.38 × 0.18 × 0.22 | Pelvis |
| Upper arm / forearm | 0.15 × 0.30 / 0.28 × 0.15 | Shoulder / Elbow |
| Hand | 0.12 cube | end of forearm |
| Thigh / shin | 0.18 × 0.42 / 0.42 × 0.18 | Hip / Knee |
| Foot | 0.16 × 0.08 × 0.26 | end of shin |
| Bat (batter) | 1.0 long: handle 0.06 thick, barrel 0.11 thick | Grip |
| Glove (pitcher) | 0.18 × 0.18 × 0.08 on the glove hand | end of forearm |
| Catcher's mitt | 0.30 wide × 0.30 tall × 0.10 along the forearm, face down the arm; a caught ball sits seated in its face | end of forearm |
| Cap (all) | 0.30 × 0.08 × 0.34 | Neck |

Standing height about 1.75 units (today's block height). Colors: team color for torso, sleeves, and
cap; a neutral for pants; a skin tone for head and hands; dark for shoes and the pitcher's glove; brown leather for the catcher's mitt; light wood for the
bat. Colors are constants in `figures.rs` and do not change with the theme (spec 002 leaves the 3D
scene unthemed). The spec 002 UI audit (`src/presentation/ui/`) is unaffected.

## Kinematics checks (unit tests)

> **Changed by spec 009**: the batter stands further from the plate, in a bigger box, so the natural stride below is now
> up to +0.22. The bat's reach comes from the height of the ball being met. See [batter-and-boxes.md](../../009-plate-view-clarity/contracts/batter-and-boxes.md).

> **Changed by spec 014**: the drawn ball is smaller, so one ball radius below is 0.052, the plate view's. See
> [research.md](../../014-field-scale/research.md) R10.

| Check | Tolerance | Spec |
|-------|-----------|------|
| Pitcher's throwing hand at the release keyframe equals `PITCH_RELEASE_POSITION` | 0.01 | SC-001, FR-004 |
| For every contact step in the window (31 steps), the batter's bat point equals the pitched ball's position | 0.14 (one ball radius; SC-003 says radius) | SC-003, FR-010 |
| Within the ideal band (±6 steps) the solved pose has no lunge (root offset within the natural stride, -0.30 to +0.17) | exact | FR-010 |
| For early and ideal contact the batter's feet stay inside the batter's box | exact | FR-010 |
| Through the follow-through the bat never passes through the head, and the finish has the hands high on the front side and the bat behind | geometric | research R6 |
| Outside the ideal band the bat angle is capped at ±50° and the root offset makes up the rest | exact | research R5 |
| Early contact solves to a positive bat angle (pull side), late to negative | sign | research R5 |
| A miss's square pose keeps the bat at least 1.0 unit from the ball | 1.0 | FR-011 |
| The catcher's glove is behind the deepest in-window contact point | depth < -2.60 | FR-017 |
| The catcher's mitt stays clear of its chest and head, crouched and rising, and faces the pitcher (within 45°) | 0.03 | FR-017 |
| Every sampled pose over a full pitch cycle is finite with unit joint rotations | exact | data model |
| The load pose's stage equals `LoadState::from_held` phase for held 0-130 | exact | SC-004a |
| Sampling the windup at the same pre-pitch pause step gives the same pose on every pitch | exact | FR-005 |

## Arm solve

Arms holding the bat, a glove, or the ball use a two-bone solve (upper arm, forearm) toward the target,
with the pose's elbow direction as the bend hint. If a target is out of reach, the arm straightens
toward it, and the kinematics checks above make sure the figures' targets stay in reach.
