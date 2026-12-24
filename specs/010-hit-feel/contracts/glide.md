# Contract: The Glide

Replaces the replay speed in spec 005's FR-018 and plate-view contract, and in spec 004's contact display contract. Numbers in
[data-model.md](../data-model.md).

## What the player sees

> **Changed by spec 014**: the field is about twice as big and the fence further out, so a hit starts at 1.7 path points a step, not
> 3, and takes longer to reach the fence. The rates and times below are replaced by
> [hit-view.md](../../014-field-scale/contracts/hit-view.md).

- Off the bat the ball is as fast as in v0.3.0. Over about a quarter of a second it eases to the glide's speed and stays there.
- It lands where it always would have. The landing marker appears when the ball as drawn gets there. For a home run that is where it
  clears the fence.
- A ball that stays in the park bounces on. Three quarters of a second after it first touches the ground the game starts the time to
  read the result, and the camera starts back. The ball keeps moving until the next pitch's pause clears it.
- A home run is shown until it comes down. A grounder is shown until it stops.
- The ball's spin slows with its flight.
- The result text, distance, score and sounds appear at the contact, as before.

## What does not change

- `src/game/`, every path, landing, distance, result, score and random draw.
- The wait before the ball leaves the bat on an early swing. The glide starts after it.
- The time to read the result (0.75 s), the pause before a pitch, and everything about pitches.
- Pausing: the rule clock stops, so the replay does too.

## The setting

- Row "Ball flight", after Camera: Natural (default), Quick, Turbo. It steps both ways and wraps, and Restore defaults resets it.
- It applies from the next hit. A change during a hit leaves that hit's replay as it is.
- Quick eases to a faster glide. Turbo keeps v0.3.0's speed all the way. Both still end soon after a landing.
- Saved as `"ball_flight": "natural" | "quick" | "turbo"` in settings version 7. An older version loads as Natural.

## Rules the tests enforce

Over 200 seeds, every contact step, with and without a perfect load:

- Turbo gives v0.3.0's shown points exactly.
- The same seed gives the same hit, distance and score at every Ball flight.
- The first 6 rule steps cover at least 90% of v0.3.0's distance (SC-003).
- The points shown per step never rise while the ball is in the air, and change by at most 0.06 from one step to the next (FR-001).
- Typical home run to the fence: Natural 1.65 to 1.85 s, Quick 1.4 to 1.6 s, Turbo 0.95 to 1.05 s. Any hit to the ground: at most 4.5 s (SC-002).
- From the bat to the next pitch's pause, no step shows more than 3 path points, and the ball is never held still in the air (FR-006).
- A grounder's last shown point before the reading time is its path's last point.
- A sample round of ten swings takes at most 15 s longer than at a constant rate of 3 (SC-005).
- The landing marker shows on the first step whose position reaches the landing.
- The spin per step in the air is proportional to the points shown.
- Follow camera, at each height, in 16:9 and 4:3: spec 005's framing, smoothness and return checks, with small turns measured
  by `atan2` (research R5). The return ends before the next windup.
- The recorded values in `src/game/` and `tests/round_flow.rs` pass unedited (SC-004).
