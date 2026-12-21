# Contract: Figure Timeline

When each figure moves, relative to the rules' steps (120 Hz). Implemented in
`src/presentation/figures.rs`, driven by `FigureCues` and `RuleClock` from `src/app.rs`. All motion is
a pure function of rule steps, so it freezes when the game is paused or suspended and resumes where it stopped
(FR-013).

> **Changed by spec 011**: the batter and the pitcher can each be left-handed. Every step below is the same for both hands: a
> left-hander is posed as the right-hander, then reflected across the pitch line, so a left-handed pitcher throws with the left
> hand. The catcher is never reflected and reaches for the ball where it really is. See [mirror-figures.md](../../011-handedness/contracts/mirror-figures.md).

## Pre-pitch pause and windup (FR-003 to FR-006)

`READY_DWELL_STEPS` = 150 (was 90). `p` = steps since the pre-pitch pause began.

| `p` | Pitcher | Ball |
|-----|---------|------|
| 0-29 | Set: feet together, glove at the chest | In the glove |
| 30-79 | Rock back, front leg lifts to its peak at 80 | In the glove |
| 80-134 | Stride toward home, hands break, throwing arm cocks | Moves to the throwing hand at the break (`p` = 95) |
| 135-149 | Arm whips forward | In the throwing hand |
| 150 | **Release**: first step of `PitchInFlight` (the rules' launch) | Leaves the hand at `PITCH_RELEASE_POSITION` |
| launch + 0-29 | Follow-through, then fielding stance | In flight (rules) |

Every pitch uses this timeline unchanged (clarification: same rhythm).

**Load timing it gives** (from spec 003 `LoadState`, ideal contact at launch + 72): a load started
from 5 steps before to 30 steps after the release is full at the ideal moment; one started at `p` = 30
(the windup's start) is stale (research R3; SC-002).

## Batter (FR-007 to FR-011)

| Trigger | Pose | Notes |
|---------|------|-------|
| Pre-pitch pause begins | Stance, bat up | Idle bob unless reduced motion |
| Load pressed (Ready or PitchInFlight) | Load: Building → Full → Stale | Stage = the gauge's phase on the same step (R9) |
| Load released | Stance (eased over 6 steps) | |
| Accepted swing at step `s` | Contact pose on the first frame drawn after `s`; streak for 8 steps | Contact: solved to the ball (R5); miss: square pose |
| `s` + 0-18 | Follow-through to the finish | Eased out |
| `s` + 18 until the next pre-pitch pause | Finish, then watch the ball on a hit | Watch dropped with reduced motion |

A swing press during the pre-pitch pause is ignored by the rules, and no swing plays.

## Catcher (FR-017)

| Trigger | Pose |
|---------|------|
| Pre-pitch pause begins | Crouch, glove up at the pitch's crossing point |
| Unhit pitch reaches the glove depth | Caught: the ball is held in the glove until the next pre-pitch pause |
| A hit resolves | Rises and turns to watch (dropped with reduced motion) |

## Pitcher after the release (FR-017)

On a hit, the pitcher turns toward the ball's horizontal direction, eased over 30 steps, at most 150°
(dropped with reduced motion). Otherwise it holds the fielding stance.

## Reset (FR-012)

Every figure is in its starting pose when a pre-pitch pause begins, on a restart, and on a new round. Return to
title shows no figures in motion.
