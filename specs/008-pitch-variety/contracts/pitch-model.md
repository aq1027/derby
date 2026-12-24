# Contract: Pitch Model

Extends spec 003's [hitting-model.md](../../003-hitting-model/contracts/hitting-model.md) and spec 007's
[load-model.md](../../007-load-timing-tradeoff/contracts/load-model.md). Implemented in `src/game/pitching.rs`
(new), `pitch.rs`, `hitting.rs` and `swing.rs`. Pure functions; no Bevy systems. Values are in
[data-model.md](../data-model.md).

> **Changed by spec 014**: the pitcher lets go from further back, so the fastball takes 78, 66 and 54 steps to the plate. Every
> pitch still crosses where it did, and can be hit as early or late. See
> [mound-and-timing.md](../../014-field-scale/contracts/mound-and-timing.md).

## Flow

```text
pitch release:
  rng   = PitchRng(round seed, pitches thrown)            # salted; never the hitting stream
  plan  = script, or choose(difficulty, read, rng)        # type and location
  pitch = Pitch::new(difficulty, plan)                    # path, ideal step, window, let-go step

swing at contact_step, up to let_go_step:
  load    = LoadState::at(swing step, load start, difficulty.load_parts)
  contact = Contact::new(contact_step, ideal, window, load extra steps)     # outside the window: miss
  spot    = SpotRng(round seed, swing number)
  outside the zone and spot.uniform() < miss chance: miss
  launch  = launch(contact, load, location, HitRng(round seed, swing number), spot)
  flight, points: unchanged

no swing by let_go_step: the pitch was let go
```

The chase roll is drawn on every swing, strikes included, so a location never changes later draws.

## Draw order

| Stream | Draws |
|--------|-------|
| Pitcher, Starter | spot |
| Pitcher, Medium | fastball or not, other type, `u`, `v` |
| Pitcher, Hard | type, outside or not, three location draws |
| Spot | chase roll, corner |
| Hitting | unchanged from spec 007 |

Every draw in a row is taken whether or not it is used.

## Rules the tests enforce

| Test | Criterion | Sample |
|------|-----------|--------|
| Today's pitch | A Starter middle fastball's position at every step equals today's, bit for bit | all steps |
| Today's hits | At the middle in Starter, every load kind and offset gives the result recorded from today's code (FR-010) | 31 offsets × 4 loads × 50 seeds |
| Sample rounds | Spec 003's first eight swings and spec 007's ten are unchanged on middle fastballs (SC-005) | two rounds |
| Starter | Four-seam only, 72 steps, three spots, each at least 25% (FR-016, SC-002) | 10,000 |
| Medium | All strikes, 60% to 70% four-seam, each other type at least 5%, each ninth at least 5% (SC-002, SC-006) | 10,000 |
| Hard | 25% to 40% outside; never more than 3 outside or 3 of a type in a row; every type and an outside pitch can come first (SC-007, FR-018, FR-020) | 1,000 rounds, four player habits |
| Hard reacts | Early: at least 1.3 times the slow pitches. Late: at least 1.3 times the fastballs. Chasing: more outside than laying off (SC-008, FR-019) | 1,000 rounds each |
| Harder by mode | A human-like player's average score falls from Starter to Medium to Hard (SC-009) | 1,000 rounds each |
| Paths | Each type arrives at its target; the curveball rises first; the changeup leaves within 3.5° of the fastball; never below 0.12 | every type × zone grid |
| Ideal moment | Sooner inside, later outside, never more than 4 steps (FR-007) | zone grid |
| Directions | 90% of fair on-time hits go left off inner spots and right off outer spots (SC-003) | 10,000 each |
| Pulling | Homers to left: inner > middle > outer, and some to left center at `u` = −0.25 (SC-004) | 10,000 each |
| Corners | Inner and outer middle at least 80% of the middle's homer rate; corners above 0 and at most 50% (SC-004a) | 10,000 each |
| Height | Low against high by at least 1.2 times, both ways, for no load, tap and perfect; homers at both (SC-004c) | 10,000 each |
| Load leeway | Loads started 12 steps either side of the release are perfect at the ideal step, for every type and strike location in Medium and Hard (SC-004b) | grid |
| Over stays possible | In every mode a load started during the windup can overswing the fastball, and crush | grid |
| Window | Never reaches the glove; always at least 6 steps after the ideal step | every pitch |
| Chases | Never a home run, sweet spot or crush; more misses farther out (FR-021) | 10,000 per distance |
| Late swings | Window end + 1 to ideal + 30 is a miss; later, the pitch was let go and a press does nothing (FR-003) | boundaries |
| Deterministic | The same seed, mode and swings give the same pitches and results; pitches let go never change a later swing's hitting draws (FR-022) | scripted rounds, twice |
