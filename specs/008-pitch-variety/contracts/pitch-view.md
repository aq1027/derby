# Contract: Pitch View

What the player sees of a pitch. Extends spec 004's [contact-display.md](../../004-player-models/contracts/contact-display.md)
and spec 005's [plate-view.md](../../005-plate-view-camera/contracts/plate-view.md). Presentation only: it reads
the rules and never changes them.

## Timeline

> **Changed by spec 009**: in the plate view an unhit ball disappears when it reaches the catcher. See [end-of-pitch.md](../../009-plate-view-clarity/contracts/end-of-pitch.md).

| Step | Strike zone box | Ball | Review |
|------|-----------------|------|--------|
| Pause, 0 to 30 (set) | shown | in the glove | gone |
| 30 to 90 (windup) | fading out | glove, then hand | gone |
| 90 to 150 | gone | hand | gone |
| Release to the result | gone | on its path, laces turning | gone |
| Early miss, until the ball crosses the plate | gone | still on its path | name and speed only |
| Result, not hit | shown | held by the catcher, or off screen | shown |
| Result, hit | gone | the hit's flight | name and speed only |

Reduced motion: the box goes at step 30 with no fade. The ball and its laces still move.

## No hints (FR-013)

- The windup, the pitch sound and the ball's color are the same for every pitch.
- Nothing on screen depends on the pitch's type, speed or target before it resolves, apart from the ball's
  position, its shadow and its laces. The catcher's mitt waits in the middle until the ball is past the plate.
- The load meter fills at the same rate for every pitch in a mode.

## Strike zone box and review shapes

- Box: 0.6 × 0.8 at the plate's depth, thin light strips, drawn through nothing and casting no shadow.
- Ring: the plate view ball's radius, at the crossing point. It differs from the box by shape, not only color.
- Path line: from the release to the plate, about the same thickness on screen along its length.
- All three read against grass, dirt and the pitcher in every theme.
- Side view: the path line only.

## Callout

| Result | Headline | Lines under it |
|--------|----------|----------------|
| Hit or foul | unchanged | today's detail, then `Slider  \|  84 mph` |
| Swinging miss | `MISS` | today's detail, then the pitch line |
| Pitch let go, Starter or Medium | `NO SWING` | the pitch line |
| Pitch let go, Hard | `NO SWING` | the pitch line, then `In the zone` or `Outside the zone` |

- The Broadcast banner puts the pitch line in its own row under the bar.
- The callout stays clear of the box, the ring and the timing meter at 960x540, on a phone held sideways, and in
  every theme and size.
- The timing meter reads `Too late` for any swing after the window closed, and `No swing` with no marker for a
  pitch let go. A missed chase keeps its marker and reads `Miss`.

## Load meter

Twelve segments, four a part, with notches after the fourth and eighth. Each part fills evenly over its own time
for the mode. Starter reads exactly as it does today. The PWR column uses the same reading.

## Figures

> **Changed by spec 009**: the batter stands further from the plate, so a middle pitch's poses changed once. The limits
> below still hold. See [batter-and-boxes.md](../../009-plate-view-clarity/contracts/batter-and-boxes.md).

- **Batter**: leans toward or away from the plate by up to 0.45 or 0.20, and crouches by up to 0.3 for low contact.
  For every strike the bat passes within 0.05 of the contact point in the good-contact band, and within 0.1
  outside it. For a chased pitch it passes within 0.25. A missed chase swings visibly clear of the ball. Feet stay
  planted within spec 004's limits. A middle pitch gives exactly today's pose.
- **Catcher**: the mitt moves from the middle to the pitch after it passes the plate, and the caught ball sits in
  it.
- A late hit on a low pitch is met no lower than 0.45.

## Checks

| Check | Method |
|-------|--------|
| Ball on screen and not behind the batter from the release to the plate, for every type, the whole zone grid and Hard's places outside it | Test at 16:9, 4:3 and a phone's shape |
| Bat meets the ball, limbs reach, feet planted | Test over the zone grid and every offset |
| Box, fade and review follow the timeline; pausing freezes them | Test |
| The pitch is not published before it resolves | Test on the snapshot |
| Reading, color and overlap in every theme | Screenshots, then the owner's playtest |
