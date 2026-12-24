# Data Model: Field Scale

## Scales (drawing)

| Name | Units a foot | Used by | Changes |
|---|---|---|---|
| **Players' scale** | 0.318 | Players, bat, plate, boxes, bases | Never |
| **Field scale** | 0.318, the owner's pick | Base paths, infield, dirt round home, lines, grass, track, fence, hits, landing marks | US1 |
| **Pitch scale** | 0.1538, as a number of its own | Mound, rubber, pitcher's place, the pitch | Gone in US4: the field scale is used, with 60.5 ft to the rubber |
| **Growth** | field scale ÷ 0.1538 | The far-size rule and the side view's zoom | Follows the field scale |

Rule: hits in `src/game/` work in feet and never read the field scale. The pitch is in scene units, so from US4 `src/game/pitch.rs` holds
the number, for the rubber's place.

## Fence shape

| | Distance from home at an angle from center | Height |
|---|---|---|
| Today, and if US2 is turned down | 325 ft | 8 ft |
| Real (US2) | 330 + 70 × cos(2 × angle) ft, to 45° either side; 330 ft past the lines | 8 ft |

The rules and the drawing read the same function. It is the same for both hands.

## Hitting scale (US2)

| Number | Value | Meaning |
|---|---|---|
| Boost | 0.15 | Most extra exit speed, toward center |
| Reach | 100 to 122 ft/s | From no boost to all of it |
| Low | 58 to 68° of launch angle | From all of the boost to none: pop-ups cannot reach the fence |
| Perfect-load taper | 142 to 168 ft/s, down to 0.4 | Hardest hits get less |

Input: a finished exit speed, the launch's direction and angle, and the load. Output: the exit speed, still at most 185 ft/s. No random draw.
The numbers are a starting point, and `cargo test` holds them to SC-008.

## Hit view

| Value | From | Rule |
|---|---|---|
| Far size, plate view | The camera's follow place, or its still place with reduced motion; the point drawn | Distance now ÷ distance on today's field, at least 1 |
| Far size, side view | Distance from home in feet | Equal to the zoom |
| Side zoom | Distance from home in feet | 1.35 up to 20 ft, growth from 180 ft, smooth between; 1.35 when no hit is shown. Against v0.7.0's width |
| Glide start | Growth | 3.0 on v0.7.0's field; 1.7 at full scale; above 1.5 |

All are functions of what is shown at that step, so a paused hit resumes the same.

## Best score

| Difficulty | Today, and if US2 is turned down | With the real fence |
|---|---|---|
| Starter | `derby.record` | `derby.record.park` |
| Medium | `derby.record.medium` | `derby.record.park.medium` |
| Hard | `derby.record.hard` | `derby.record.park.hard` |

The value's fields do not change. With the real fence, the old three are neither read nor written.

## Pitching (US4)

| Value | Today | US4 |
|---|---|---|
| Rubber to plate | 75 ft by the pitch scale, 11.54 units | 60.5 ft by the field scale, 19.24 units at full |
| Fastball: steps from release to plate | 72, 60, 54 | 78, 66, 54, the owner's own pick (research R7) |
| Fastball: steps from the plate to the glove | 15.9, 13.3, 11.9 | As today, whatever the time before the plate |
| Load: perfect from, overswing from | 42 and 84 of 72 steps; 36 and 96 of 60; 36 and 96 of 54 | The same shares of the fastball's time |
| Ball's size on its way in, plate view | Its own | 0.65 of its size on the screen at the same share of the way in v0.7.0 (research R10) |
| Where it crosses, window, speed shown | | As today |
