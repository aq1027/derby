# Contract: The Bat as Drawn

Replaces the bat of spec 004's figures. Reasons in [research.md](../research.md) R1 to R3.

## Shape

- One round bat: knob, handle, smooth taper, barrel, rounded end. Two-piece has one lip all the way round, between the grip and the
  barrel.
- The end is at `BAT_LENGTH`. The hands stay at `BAT_BOTTOM_HAND` and `BAT_TOP_HAND`. The knob ends at most 0.05 below the bottom
  hand's end of the bat.
- `bat_point`, `bat_point_nearest`, every pose, the swing streak and the contact step do not change.

## Finish

| Bat | Grip part | Body |
|---|---|---|
| Wood | The wood color | The wood color, not metal, a dull shine |
| Aluminum | Black, no shine | The barrel color, metal, a bright line of light |

- The same in every theme.
- The grip shows above the top hand.

## Changing it

- The bat follows the settings on the next frame, in the title, in a round and while paused, for either batter's hand.
- No mesh and no material is made after the game has loaded.

## Rules the tests enforce

- Both shape lists keep the rules in [data-model.md](../data-model.md) `Bat look`; only two-piece has a step in it.
- Every point of both bats is inside the measured boxes (today's two and the knob's), which spec 009's gap tests use.
- Both bats are their own mirror image across the pitch line, as every other part is, so a left-hander holds the same meshes.
- The bat's mesh layout, index type and material kind are the boxes'.
- For every bat in turn, the two drawn parts use the expected mesh and material, and the number of meshes and materials stays the same.
- Every existing figure, contact and gap test passes with no number changed.
