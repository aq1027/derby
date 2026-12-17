# Research: Hit Feel

Everything here was measured on 2026-12-16 in a throwaway copy of v0.3.0, deleted afterwards. The glide was built there for real,
the camera's checks were run against it, and the early drawing and the Settings panel were tried in a browser.

The hits are 12,400 simulated ones: 200 seeds, every contact step of the window, with no load and with a perfect one.

## R1. The shape of the glide (FR-001, FR-003, SC-002, SC-003)

**Decision**: The replay starts at today's 3 path points per rule step and eases to a slower rate `r`. After `k` rule steps it has
shown

`position(k) = r·k + (3 − r)·30·(1 − e^(−k/30))`

path points, so the change takes about a quarter of a second and never jumps. The strengths to try are **light, r = 1.8**,
**medium, r = 1.5** and **strong, r = 1.25**. Medium is the one to start with.

If a hit would take more than 504 rule steps (4.2 s) to reach the ground, its own `r` is raised so it takes exactly that. At medium
this touches 2.7% of pop-ups and nothing else. At strong it is 22% of pop-ups and under 2% of fly balls and home runs.

| Seconds on the screen, typical / longest | Today | Light | Medium | Strong |
|---|---|---|---|---|
| Home run, to the fence | 1.0 / 2.1 | 1.5 / 3.4 | 1.8 / 4.0 | 2.1 / 4.1 |
| Home run, to the ground | 1.5 / 2.2 | 2.3 / 3.5 | 2.7 / 4.2 | 3.2 / 4.2 |
| Fly ball, to the ground | 1.2 / 2.0 | 1.9 / 3.2 | 2.2 / 3.8 | 2.6 / 4.2 |
| Line drive, to the ground | 0.8 / 1.2 | 1.1 / 1.9 | 1.3 / 2.2 | 1.5 / 2.6 |
| Pop-up, to the ground | 1.7 / 2.4 | 2.6 / 3.9 | 3.1 / 4.2 | 3.6 / 4.2 |
| Grounder, until it stops | 0.6 / 0.9 | 0.9 / 1.4 | 1.0 / 1.6 | 1.2 / 1.8 |
| Distance covered in the first 1/20 s, least | 100% | 96% | 95% | 94% |
| Ten home runs take longer by | – | 8 s | 12 s | 17 s |

All three meet SC-002 and SC-003. Strong misses SC-005's 15 seconds only in a round of nearly all home runs.

**Alternatives considered**:
- A constant slower rate: that was the shelved trial's problem, a slow start.
- Changing gravity or speed in the flight model: it would move landings and scores (FR-002).
- Slowing by height or distance: more to tune, and grounders would need their own rule.

## R2. Showing the ball between path points (FR-001, FR-005)

**Decision**: The replay's position is a fraction, and the ball is drawn between the two nearest path points. One type,
`ReplayPace`, turns rule steps into a position and gives the end step. The rules' dwell, the drawn ball, its spin, the landing
marker, the follow camera and the reactions all ask it, in place of today's constant.

**Rationale**: Whole points would be uneven once the rate is not a whole number: 1 then 2 points per step at r = 1.5, which shows
as a stutter. With the constant rate of 3 the new type gives today's numbers exactly, so it can go in first and be proven to
change nothing.

## R3. After the landing (FR-006)

**Decision**: For fly balls, line drives and pop-ups, the replay counts as over 90 rule steps (0.75 s) after the ball first touches
the ground. The result's reading time (90 steps, unchanged) runs from there, and the ball keeps bouncing and rolling at the glide's
pace until the next pitch's pause clears it. A home run counts as over when it comes down beyond the fence, where its path already
ends. A grounder counts as over when it stops.

**Rationale**: At r = 1.5 a high fly's first bounce alone lasts longer than 0.75 s, so freezing the ball there would stop it in
the air. Letting it move on needs no trick, and the camera is already on its way back to the plate.

**Found on the way**: the "landing" of a home run is where it clears the fence, with the ball still high. The spec's table and
FR-006 took it for the ground and are corrected.

## R4. The spin (FR-004)

**Decision**: In the air, the turn per rule step is today's times the points shown in that step, divided by 3. On the ground it
already follows the distance moved.

## R5. The follow camera at the new speed (FR-008)

**Decision**: The follow keeps its numbers. Only the return gets longer, from 60 to **66** rule steps.

**Measured** with the spec 005 checks at all three camera heights, every sampled hit, the 16:9 and 4:3 windows, at r = 1.8, 1.5 and
1.25:
- The ball stays in the band and the marker in view. Eye and turn limits hold.
- The zoom on the return went over its limit by 1% (0.507° a step, limit 0.5), since the longer flight lets the follow zoom in
  fully. At 66 steps it is 0.490. The reading time of 90 steps still covers it.
- A few returns failed "no step over a tenth of the whole move". Those moves turn the camera less than 0.3° in all, and the step
  is the rounding of the test's own angle formula. The test should measure small angles with `atan2`, not loosen its limit.

Spec 009's pinned camera hash covers the follow, so it changes once, on purpose, when the glide goes in. It must not change when
`ReplayPace` goes in at the constant rate (R2).

## R6. Trying the strengths (FR-007)

**Decision**: While US1 is being tried, the game reads `?glide=today`, `light`, `medium` or `strong` from the page's address and
uses medium without it. This works on the phone too. Once the owner picks, the reading code and the other strengths are removed.

**Alternatives considered**: A temporary key or Settings row: no keyboard on the phone, and no room in Settings yet (R10).

## R7. What freezes (FR-009 to FR-011)

**Measured**, longest pause in milliseconds. Test browser: Chromium drawing without the graphics card, two runs each.

| | Test browser, today | Test browser, prepared early | Windows Chrome with the card, today | Prepared early |
|---|---|---|---|---|
| First hit | 359, 363 | 50, 55 | none over 60 | none over 60 |
| Second hit | 48, 56 | 48, 53 | none over 60 | none over 60 |
| First change of camera view | 378 | 57 | 149–172 | none over 60 |
| Added to loading | – | nothing measurable | – | about 175 |
| Browser steps as the title appears, first visit | about 1,250 | about 1,200 | 6,900–8,700 | 6,700–6,800 |

"Prepared early" drew every piece that starts hidden once, very small, in front of the camera during the first frames, and showed
the side view for a few frames.

**Conclusion**: In the test browser the first hit's pause is the browser preparing to draw things it has not drawn before, and
drawing them during loading removes it. The side view pauses for the same reason: it uses another kind of projection. This is the
likely cause on the iPhone, **but it is not proven there**.

**Other suspects on an iPhone**, for the recording to tell apart: the first contact sound, and the audio starting up.

**Decision**: Extend the frame rate script so that each pause is listed with what happened around it: the last input, sounds started
and how long the call took, and the first use of each graphics program. The owner records once with sound on and once muted. Then:

| The recording shows | Fix |
|---|---|
| New graphics programs at the pause, muted or not | R8 |
| The pause goes away when muted | Start each sound once, silently, on the first tap, plus R8 for the test browser's pause |
| No pause | Write that down. Build R8 anyway, since the test browser's pause is real, and ask the owner to watch for it |
| Something else | Stop and write it up. The owner decides |

**Tried 2026-12-16**: the owner could not make it freeze on the iPhone with v0.3.0 served over the home network, and asked whether the
first load from GitHub Pages is the cause. Over the home network nothing is saved for offline play, as that needs https. On the
published site a first visit, or the first after a release, downloads the whole game again for that while it loads.

Measured in the test browser on a limited connection, v0.3.0, two runs each:

| Connection | Title ready, home-network way | Title ready, published way |
|---|---|---|
| 12 Mbit/s | 6.7, 6.9 s | 12.9, 12.9 s |
| 3.2 Mbit/s | 24.0, 24.5 s | 47.4, 47.4 s |

So the second download doubles the first wait. It ended before the title in every run, and the pauses after Start were no worse with it.
It does not explain a freeze on the first hit there. Safari may differ, and the phone may have kept graphics it had prepared before.
**Open**: whether it still freezes on the published site.

## R8. Preparing behind the loading screen (FR-011 to FR-014, SC-006, SC-007)

**Decision**:
1. While the sounds and fonts load, and before the game leaves `Loading`, it draws every mesh that starts hidden once, in front of
   the camera and very small, in the plate view and the side view at once (one after the other at first, see `Opening time` below). The
   swing's streak has no shape until a swing, so a small strip stands in for it. The stand-ins are then removed.
2. It is done when the renderer has no graphics program waiting after a frame with everything in it. After 10 seconds it goes on
   anyway, so a problem here can never block the game.
3. The page's loading screen covers the canvas until the game says it is ready, which is a few frames after the title or the load
   failure screen is drawn. Today it disappears as soon as the canvas exists.
4. The loading screen says "Getting the field ready..." while this runs, with a bar moved by CSS `transform`. Browsers keep
   that moving while the page itself is busy. With reduced motion the bar stands still.

**Rationale**: The pieces are found by "starts hidden", so a new one is covered without anybody remembering it. It also hides
the PC's first-visit freeze behind the loading screen. That freeze is out of scope and does not get shorter, but a Start press can no
longer be lost in it (FR-013).

**Alternatives considered**:
- Asking the renderer to build the programs without drawing: the browser still finishes them at the first draw.
- Simpler materials: would change the look (FR-014).

**Built and measured 2026-12-16**, longest frame in milliseconds, test browser without the graphics card, two runs:

| | v0.3.0 | New |
|---|---|---|
| First hit | 367 | 50 |
| First change of camera view | 383 | 50 |
| Second change | 50 | 50 |
| Title ready after a 12 Mbit/s first visit | 12.9, 13.1 s, then a 1.2 s pause at Start | 10.8, 11.0 s, no pause at Start |
| Times the game is downloaded | 2 | 1 with a disk cache, 2 without one (the second while playing, with no pause seen) |

The offline copy now starts when the game is up, and hashed files come from the browser's cache. An update from v0.3.0 replaced the old
copy, and the game then started with the server off. Windows Chrome's pause of 144 and 148 ms at the first change of view is gone, and
its first-visit freeze of about 7 s is behind the loading screen. Safari was not tested.

**Opening time on the owner's PC** (SC-007), 2026-12-17, Windows Chrome with the graphics card, seconds until the title responds, builds
alternating, medians:

| | v0.3.0 | Views one after the other | Both at once | Longer | Allowed |
|---|---|---|---|---|---|
| First visit | 8.12 (20 runs) | 8.59 (5) | 8.32 (20) | 0.20 | 0.25 |
| Graphics data saved | 1.42 (8) | 1.92 (5) | 1.63 (8) | 0.21 | 0.25 |

The first build waited 4 frames in each view and missed the limit by 0.25 s on later visits. Fewer frames alone saved about 0.1 s. Now a
second camera, whose picture is thrown away, draws the other view in the same frames, and one frame with nothing left to build is
enough: all 10 graphics programs exist by the title, and none is built later. What is left is building the side view's two programs,
about 0.15 s, and cannot be avoided without the pause coming back. First visits vary by up to 2 s between runs, so only medians of
many runs say anything. The pauses stay gone, in the test browser and in Windows Chrome, and the title differs from v0.3.0's in 5 color
values out of 1.3 million, by at most 2 of 255.

## R9. The side view after a hit (FR-015 to FR-018, SC-008)

**Decision**:
- A saved choice, `hit_view`: `follow` (default) or `side`. Settings version 8, since Ball flight took 7.
- One small function works out which view is **shown** this step, from the settings, the rule step and the hit. Everything that asks
  "which view?" to draw something (camera, ball size, contact flash, catcher, strike zone box, ring and path line) uses it instead of
  the setting.
- With `side`, the follow camera runs as usual for the first **18** rule steps (0.15 s) after the contact, then the view cuts. The
  follow already keeps every hit in view in that time. With reduced motion the cut comes after the 2-step contact hold, so that the
  still shot is not shown for an instant.
- It cuts back when the next pitch's pause begins, 30 steps before the windup.
- C and H change the same settings as today while the plate view is shown. C during a hit then shows the side view, for the next pitch too.
- After the cut, flipping the camera setting would change nothing on the screen and then show the next pitch from the side. So C drops
  the cut for that hit, and H does nothing, as in the side view today (analyze, 2026-12-17).

**Rationale**: The side view's pan follows any ball, at any distance, by construction. The pre-drawing in R8 removes the pause of the
first cut.

**Alternatives considered**: Sweeping between the views: they show depth differently. Cutting right at the contact: the bat meeting
the ball is worth seeing. 18 steps is tuned by eye in the playtest.

## R10. Room in Settings (FR-019, SC-009)

**Measured today**: of the 48 layouts (four screens, four themes, three sizes), 15 overflow, all on phones. Labels run under the
arrows next to them, or Back is off the bottom of the screen.

**Decision**, for windows under 540 high (phones):
- Back and Restore defaults sit on the heading's line, at the right.
- The panel takes the full width, with small padding.
- The volume bar is hidden. The percentage stays.
- Nine rows, in columns of five and four: Theme, Volume, Interface size, Reduced motion, Camera | After a hit, Camera shake, Timing meter,
  Touch zones.

For windows under 600 high, which adds the smallest desktop window (960x540), the rows sit a little closer together.

**Measured** with the ninth row: all 48 layouts fit, with nothing overlapping and every touch button still 44 pixels. It was also
looked at in a browser at 844x390 and 740x360.

**Since then**: Ball flight became the ninth row and is built. After a hit will be the tenth: five and five.

**Alternatives considered**: Scrolling, as the results do: most of the panel is buttons that act on a press, so a drag would change
settings. Sharing the Camera row again: it would need eight choices.

## R11. Order, size and what stays

- US1 can be built and tried without waiting for the iPhone recording. US2 starts with the recording. US3 uses R8 for a smooth first
  cut, but works without it.
- The trial build was 9,430,137 bytes, 7,504 more than v0.3.0. The budget is 188,452 (2%).
- No new crates. `web-sys` gains the `Element` feature, for marking the page ready.
- Nothing in `src/game/` changes.
- The result text and the cheer appear at the contact. With the glide, "HOME RUN" shows about 1.8 s before the ball clears the
  fence (1.0 today). This feature leaves it so and asks the owner in the playtest whether it spoils the moment.
