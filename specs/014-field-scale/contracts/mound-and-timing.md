# Contract: The Mound and the Pitch's Timing (User Story 4)

Built last, and only if the earlier stories are accepted. Reasons in [research.md](../research.md) R7, R8.

- The mound, the rubber, the pitcher and the release point move back together. The rubber is 60.5 ft from the plate by the field scale.
- The pitcher's size, the windup's poses, the release's height and the arm it comes from do not change.
- The time from release to plate is one number for each difficulty. The meter, the load, the ideal moment and the let-go moment come from
  it.
- From the plate to the glove a pitch takes v0.7.0's time, so a swing may be as late as before.
- In the plate view the ball looks 0.65 as big at each share of the way in as it did in v0.7.0 (research R10).
- Each pitch type to each spot crosses the plate where it does today, for both hands of pitcher.
- The contact window, the perfect and ideal bands, and the hitting do not change. Neither do the speeds shown.
- No best score is reset by this story (FR-023).

## Rules the tests enforce

- Every pitch type, spot, difficulty and pitcher's hand crosses within 0.01 units of v0.7.0's place.
- For the same steps early or late, the same swing gives the same hit as before this story.
- The bat meets the ball at the plate, by spec 009's tests. From 3 steps early on, a swing does not
  wait for it. The earliest may wait up to 12 steps, a tenth of a second.
- The pitcher and the ball at release are inside the picture, not covered by the batter, on spec 009's screens.
- If the story is left out: v0.7.0's recorded pitches pass, unedited (SC-007).
