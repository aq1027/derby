# Research: Field Scale

Read from the code at `origin/main` (`29d2908`, v0.7.0) on 2026-12-23. The field sizes, the hits' look and the scaled hitting were tried
in a throwaway copy outside the repository, with its own build folder. The trial's code is not in the repository.

## What the scale touches today

| Thing | Where | Today |
|---|---|---|
| The scale | `src/game/pitch.rs` `SCENE_UNITS_PER_FOOT` | 50 / 325 = 0.1538 units a foot, worked out **from the fence's distance**. Players use 0.318 |
| Pitch and mound | `PITCHING_DISTANCE_FEET` 75, `PITCH_RELEASE_POSITION`, `stadium.rs` | The same scale: 11.54 units, 36 ft next to the players |
| Field drawing | `src/presentation/stadium.rs` | Bases by the scale; the infield's arc, grass bands, warning track, dirt round home, poles and bases are numbers in units |
| Drawn ground | `stadium.rs` | Ends 26 ft past the fence. The longest hits land beyond it |
| Hits | `flight_scene_position` in `src/presentation/animation.rs` | The flight in feet, times the scale |
| Cameras | `plate_view.rs`, `camera.rs` | The follow's zoom, the reduced-motion shot and the side view are tuned to today's distances |
| The rules | `src/game/` | In feet. No drawn size reaches them, except the pitch's path, which is in units |
| The fence | `check_fence` in `ball_flight.rs` | A circle, 325 ft |

With the field drawn at full scale and the pitch left alone, 716 of the 725 library tests passed unchanged, every hitting and scoring
test among them. So FR-007 holds by design. The nine that failed are listed in R2, R4 and R5.

## R1. Three scales with three names (FR-001, FR-005, FR-019)

**Decision**: Split the one constant into the **players' scale** (0.318, which exists already), the **field scale** (picked by the
owner), and the **pitch scale** (today's 50 / 325, written as a number of its own and no longer worked out from the fence). The mound,
the rubber, the pitcher and the pitch use the pitch scale; everything else on the ground uses the field scale. In User Story 4 the
pitch scale goes away and the mound uses the field scale.

**Rationale**: User Stories 1 to 3 must not move the pitch by a hair (SC-002). Without the split, a real fence would also change the
scale, because the scale comes from the fence's distance.

**Alternatives**: Scaling the finished field's drawing up as one object: the mound, the plate and the boxes would grow too, and lines and
bases would become too thick. Shrinking the players: ruled out by the spec.

## R2. The size, and the field's drawing (FR-002 to FR-006, FR-008)

**Decision**: Full scale, 0.318, picked by the owner on 2026-12-23 after playing these three trial fields in both views:

| | Today | Middle | Full |
|---|---|---|---|
| Units a foot | 0.1538 | 0.236 | 0.318 |
| Times today's | 1 | 1.53 | 2.07 |
| Base path next to the players | 44 ft | 67 ft | 90 ft |
| 325 ft fence, in units | 50 | 76.7 | 103.4 |

- Every number in units in `stadium.rs` that belongs to the field becomes a number in feet, times the field scale.
- **Bases** are drawn 0.48 units wide: 18 in by the players' scale, a real base since 2023. Today's are 23 in.
- **The dirt round home** is 13 ft in radius, a real one's, by the field scale. The plate and the boxes on it do not change.
- **The drawn ground** reaches past 600 ft in fair territory, where the rules end every flight. Its outline in foul territory only grows.

**Rationale**: From the plate the picture hardly changes while waiting: the camera is close to home, so a fence twice as far and twice as
high looks as high as before. The batter, the pitcher and the zone are in the same place. The bases move out of the picture's edges.
In the side view the change is plain, and the players look right on it.

**Test changes**: `diamond_uses_regulation_distances...` and `fence_distance_flight_reaches...` measure by the new names.
`infield_view_keeps_players_and_bases_visible...` asks for all four bases in the waiting side view, and keeps doing so with R5's wider
view. If they cannot all fit on every screen, it asks for them on the PC sizes, and for the players, the plate and the mound on the rest.

**Alternatives**: The middle size, where the infield fitted the side view better: the owner preferred full size, and R5 gives it that
framing.

## R3. A real fence and hitting to match (FR-010 to FR-014)

**Decision, the fence**: `330 + 70 × cos(2 × angle)` feet, where the angle is measured from dead center: 400 ft in center, 330 ft down both
lines (45°), about 380 ft in the gaps between (22.5°). Past the lines it stays 330. The ball crosses the fence when its distance from home
passes the fence's distance *in the ball's direction*, between two steps, as today.

**Decision, the hitting**: The last thing a launch does is multiply its exit speed by

`1 + 0.15 × need × reach × low × taper`

- `need`: how much further the fence is than 325 ft in the launch's direction, as a share of 75 ft. 1 in center, 0.07 down the lines.
- `reach`: 0 up to 100 ft/s and 1 from 122, smooth between. Weak hits, grounders' speeds and chased pitches (at most 95) do not change.
- `low`: 1 up to a launch angle of 58° and 0 from 68°, smooth between. A pop-up cannot reach the fence; with the boost it only went 30%
  higher, out of the camera's reach (found in T021). Lower limits cost overswings their high home runs.
- `taper`: for a **perfect load only**, from 1 at 142 ft/s down to 0.4 at 168, because those hits already reach a 400 ft fence.

Launch angles, directions, spins and random draws do not change, so neither does the mix of grounders, liners, flies and pop-ups.

**Measured**: 20,000 simulated swings for each load and difficulty, with that difficulty's real strikes, batters of both hands, and timing
with a spread of 4 steps. The trial scaled finished launches.

**As built (T018, 2026-12-23)**: the real code gives the same within 0.1, held by `every_load_homers_about_as_often_as_in_v0_7_0`:
Starter 6.5, 8.1, 9.1 and 2.8; Medium 4.2, 5.9, 8.2 and 2.2; Hard 3.2, 4.8, 7.5 and 2.0, in the table's order of loads.

| Home runs per ten | No load | Tap | Perfect load | Overswing |
|---|---|---|---|---|
| Starter: v0.7.0 | 6.6 | 8.1 | 9.2 | 3.4 |
| Starter: real fence, today's hitting | 0.1 | 2.0 | 8.4 | 1.3 |
| **Starter: real fence, scaled** | **6.5** | **8.2** | **9.2** | **2.8** |
| Medium: v0.7.0, then scaled | 4.2, 4.2 | 6.0, 6.0 | 8.3, 8.2 | 2.8, 2.2 |
| Hard: v0.7.0, then scaled | 3.1, 3.1 | 4.8, 4.8 | 7.6, 7.5 | 2.4, 2.0 |

| Starter | No load | Tap | Perfect load | Crush |
|---|---|---|---|---|
| Home run distance in the middle, before and after | 372, 446 ft | 388, 463 ft | 448, 486 ft | |
| Longest, before and after | 409, 488 ft | 433, 512 ft | 501, 539 ft | |
| Average distance, before and after | | | | 523, 547 ft |

Fouls stay at 0.4 to 0.5% of swings. A perfect load still goes 16% further than no load (spec 003 SC-005 asks for 15%), and the average
crush still beats the longest perfect hit (spec 007 SC-005), by 8 ft.

**What the owner will notice**: home runs come as often, but go about 75 ft further, 40 with a perfect load. At 1 point for 4 feet, that
is 10 to 20 points more for each.

**Alternatives**:
- *One boost for every hit*: perfect loads would pass 550 ft, and singles would turn into doubles for no reason.
- *No taper*: more overswing home runs are kept, but the longest perfect hit beats the average crush.
- *Boosts by load*: the same swing speed would mean different things, and it takes more numbers.
- *Lighter gravity or air*: changes every hit's shape, and spec 010's owner-approved glide with it.

## R4. Hits on a bigger field, from the plate (FR-015 to FR-017)

**What happens untuned at full scale**: The path in units is 2.07 times as long, in the same time. In the first tenth of a second after
contact the ball can outrun the camera.

| Start of the glide, path points a step | Steps with the ball off the screen | Worst, as a share of the screen |
|---|---|---|
| 3.0 (today) | 16,765 of 28.0 million, up to step 14 | 0.60 |
| 2.2 | 3,246 of 29.4 million, up to step 12 | 0.32 |
| 1.6 | 71 of 30.4 million, up to step 10 | 0.08 |
| 1.45 (today's speed in units) | 8 of 30.7 million, up to step 8 | 0.02 |
| 1.2 | 0 | 0 |

**Decision**: Start the glide more gently, and let the follow turn sooner in those first steps to cover the rest. The three settings'
glide rates stay (1.5, 1.8, 3.0). The start must stay above Natural's 1.5, or a hit would lose its jump off the bat. The owner's playtest
settles the pair.

**As built (T011, 2026-12-23)**: the plan's 2.0 still lost steep pop-ups at the top of the screen for a few steps, with any camera inside
spec 005's limits. What passes over the whole sweep, 0 steps lost and no limit edited:

- The glide starts at 1.7. In units that is 1.17 times v0.7.0's start, so a hit still leaves the bat faster on the screen. A typical home
  run on Natural takes 1.98 s to the fence, 0.2 s longer than before; Turbo eases up to its 3.0 instead of starting there.
- The follow waits 1 step after contact, not 2 (one frame at 60 Hz is 2 steps).
- Near the screen's edge its turn may change speed by up to 6° a step instead of 1.5°. The turn itself stays within 4° a step.
- It looks up to 65°, not 55°: a pop-up over home now goes twice as high on the screen.
- It keeps the landing mark on the screen, not inside the ball's band, so a short pop-up's bounce does not need a wide view of both.
- Its zoom begins 10 units out as before, and ends at 50 units times the growth.
- With the real fence's harder hits (T021) the follow turns toward the ball by 0.18 of what is left each step, not 0.2, to stay within
  spec 005's limits. A home run on Natural takes 2.4 s to that fence, Quick 2.0 and Turbo 1.3: it is up to 75 ft further.
- The turn back to the pitch shot is spread evenly when it is under a degree. `Quat::from_rotation_arc` takes such an arc for none.

- **Size far away**: the ball, its shadow and the landing mark are drawn bigger the further they are, by exactly as much as the bigger
  field took from them: the distance from the camera now, over the distance the same point had on today's field, and never less than 1.
  At the bat it is 1. So a ball at 400 ft looks as big as at 400 ft today, on every screen (SC-005).

- **On the mound**: today a rolling ball is drawn 0.64 units above the grass, higher than the mound (0.26). At full scale it is 0.15, so it
  would sink into the mound. The ball, its shadow and its mark are lifted by the mound's height under them. A ball drawn bigger far away
  would also sit half in the grass as it rolls, so it is never drawn lower than its own radius above the ground.

**Test changes**: `the_high_camera_is_exactly_the_recorded_one` gets a new recorded value for the follow only, and keeps the pitch's.
`the_follow_keeps_the_ball_framed...` and `every_follow_and_return_is_smooth` keep their limits: the camera is tuned until they pass.
At a 1.45 start both still fail in a few hits, by under 1% of the screen and of the allowed step.
`after_a_hit_the_pitcher_turns...` picks its near and far landings by where the pitcher stands on the new field.

**Alternatives**: Raising the camera's speed limits, which spec 005 set against motion sickness. Slowing the whole hit to today's speed in
units: hits would last twice as long, the floating the owner turned down in spec 010.

## R5. The side view and reduced motion (FR-018)

**Decision, the waiting side view**: It shows 1.35 times as much of the field, with the batter in the same place on the screen. The infield
then looks as it did on the middle trial field (0.318 / 0.236 = 1.35), which is what the owner liked. The players look about a quarter
smaller there, and the pitched ball keeps today's size on the screen.

**Decision, side view during a hit**: It zooms out as a hit leaves the infield, from the waiting view at 20 ft from home to the field's
growth at 180 ft and beyond,
smoothly and by the ball's distance only. The ball, its shadow and mark grow by the same amount. The hit then crosses the screen as it
does today. In the trial a home run could be followed to where it landed. A high ball by the near foul line is further to
that side than the camera is, so the view also draws what is behind the camera's place.

**Decision, reduced motion**: The still shot moves up and back until the longest hit fits, with the same limits on its angle: from
(0, 12, -35) to (0, 20, -72). The ball and its mark are sized for that eye, or they would be half as big as today near home. Today's
place loses balls near home at the bottom of the screen at full scale (204 cases).

**Test changes**: `every_glide_starts_as_fast...` measures the start in units and allows Quick and Turbo to
speed up, `turbo_...` checks the speed it eases to, and `every_glide_lands...` allows the 0.2 s. `infield_view_keeps...` asks for second
base on PC shapes only: at 4:3 it is just past the edge. `the_side_view_keeps_its_spec_004_pose...` allows the zoom during a hit and keeps the rest.
`reduced_motion_cuts_to_one_still_shot...` keeps its rule with the new place.

**Alternatives**: No zoom: hits cross the side view at twice today's speed, the pinball look. Showing twice as much while waiting too: the
players and the pitch would be half as big, and the spec puts the pitch first.

## R6. Best scores (FR-009, FR-023)

**Decision**: If the real fence is kept, bests are saved under new names, `derby.record.park`, `.park.medium` and `.park.hard`. The old
three are never read, written or removed. If it is turned down, nothing changes. The settings' version stays 10.

**Rationale**: An older version of the game still finds its own bests, and nothing is lost if the owner changes their mind.

**Alternatives**: A version number inside the same record: an older version would drop or overwrite it.

## R7. The mound and the timing (FR-019 to FR-023)

**Decision**: The rubber moves to 60.5 ft by the field scale. At full scale that is 19.24 units, 1.67 times today's 11.54. The release
point moves with it at the same height, and each pitch still ends at today's spot, so its bend is over the same share of the way. The
owner plays three pitch times, on each difficulty:

| Steps from the release to the plate, fastball (seconds) | Starter | Medium | Hard |
|---|---|---|---|
| Today's time: the ball looks 1.57 times as fast | 72 (0.60) | 60 (0.50) | 54 (0.45) |
| Between, the first to play | 90 (0.75) | 75 (0.63) | 68 (0.57) |
| Today's look: more time to swing | 113 (0.94) | 94 (0.78) | 85 (0.71) |

A real 90 mph fastball takes about 0.4 s, so even today's time is not too fast for real life. The other pitch types follow by their
ratio, as today. The meter, the load and the ideal moment are worked out from the same number, so they follow. How far off a swing may
be stays the same in steps, and so do the speeds shown.

The pitcher will look about a third smaller from the plate. If the release is hard to read on a phone, the ball gets R4's size rule on its
way in too; the pitcher does not (FR-019).

**As built (T029 to T031, 2026-12-23)**:

- The plan took the release for the rubber. FR-019 puts the rubber at 60.5 ft, and the pitcher lets go 1.08 units in front of it, as
  before. The ball's way to the plate is then 18.16 units, 1.57 times v0.7.0's 11.54, and the third row above follows from that.
- **Past the plate**: a pitch that is faster on its way in would be in the glove sooner, and the window for a late swing ends there. Hard's
  outer pitches could then not be hit more than 3 to 5 steps late, where v0.7.0 allows 7. So from the plate to the glove a pitch
  takes v0.7.0's time, 15.9, 13.3 and 11.9 steps for a fastball. It slows as it passes the bat, over the last 2.5 units. Every window and
  every hit is then v0.7.0's, by a value recorded before the mound moved (T027).
- **The load's parts** follow the fastball's time by the same ratio, so a load begun at the same point of the pitch is worth the same.
- **The ball's size**: at the release it was 28% smaller on the screen, some 5 px across on a phone. It is drawn bigger on its way in by
  as much as it is further from the eye, so it looks as it did at the same share of the way, and is its own size at the plate.
- An early swing waits for the ball to come to the bat, as before, but longer, since the ball is further out by then: with the picked
  times up to 11 steps on Starter (9 in v0.7.0) and 12 on Medium and Hard, and at most 3 in the ideal band. From 3 steps early on, none.

**Picked by the owner (T033, 2026-12-23)**: the new distance stays, with 78, 66 and 54 steps (0.65, 0.55 and 0.45 s). They liked the first
row best, and asked for a little more time on Starter and Medium. The ball looks 1.45, 1.43 and 1.57 times as fast as in v0.7.0. A real
97 mph fastball, the speed shown on Hard, takes about 0.40 s.

**Alternatives**: Moving the mound in User Story 1: it would change the timing before the size is settled, and could not be left out.

## R8. How two stories can be left out (FR-014, FR-022, FR-024)

**Decision**: User Stories 2 and 4 are each built in changes of their own, on top of an accepted state, and decided before anything else is
built on them. US2 is decided before US3 begins, and US4 is last. Leaving one out means taking back its own changes; the tests of
SC-002 then show that nothing of it is left. No switch stays in the released game.

**Rationale**: A switch would mean two fences, two hittings and two sets of recorded values to keep and test for good.

## R9. Smoothness and size (FR-025, SC-010)

**Decision**: No new shape, material, file or crate. The field is the same number of meshes, made while loading. The trial's `.wasm` was
1,014 bytes bigger than v0.7.0's. The ground's flat layers are looked at from far away for flicker, on the PC and an emulated phone.

## R10. A smaller ball (T039, after the first commits)

**The problem**: R4, R5 and R7 kept the ball's size on the screen while the players around it got smaller in the side view and at the
mound. The owner, on the finished build (2026-12-24): "it sort of looks like a beachball in side view, and a bit too big in plate view".
Beside the players it was as wide as this, where a real ball is 2.9 in:

| Width beside the players | v0.7.0 | R4 to R7 | Picked |
|---|---|---|---|
| Side view, until the hit | 10.6 in | 14.3 in | 6.0 in |
| Side view, a hit 180 ft out or more | 10.6 in | 21.8 in | 12.1 in |
| Plate view, at the plate | 6.0 in | 6.0 in | 3.9 in |
| Plate view, at the release | 6.0 in | 8.4 in | 5.5 in |

**Decision**: the smallest of the three sizes the owner was given to play (as it was, "Smaller" with 8.6 in and 4.8 in, and "Smallest").
The side view's ball has a radius of 0.08 units and the plate view's 0.052. A hit grows on its way out, by the side view's zoom distances
(20 to 180 ft): twice in the side view, where the view zooms out 1.53 times, and 1.385 times in the plate view on top of R4's rule, since
it is only a dot there. On the screen that is 0.42 to 0.55 of v0.7.0's size from the side, and 0.65 to 0.9 from the plate.

**What moves with it**: the ball sits deeper in the pitcher's glove and the catcher's mitt, on the pocket's floor. The ring that shows where
a pitch crossed is the ball's size, so it shrinks too. The landing mark does not change, and no rule does.

**Known**: the bat's middle passes through the ball's middle at contact, and its barrel is as thick as the plate view's ball, so the ball is
inside the bat for the one step in which they meet, under the flash. The latest moment the lowest changeup can be hit has the ball just
under the bottom of a 16:9 screen at the Low camera, by a fifth of a pixel.

**Alternatives**: a real ball's size, 3 or 4 pixels at the release in a 1280x720 window: too hard to see.
