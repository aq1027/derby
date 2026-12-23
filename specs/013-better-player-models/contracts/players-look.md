# Contract: The Players as Drawn

Replaces the blocks of spec 004's [figures.md](../../004-player-models/contracts/figures.md). Its joints, poses, timing and arm
solve stay. Reasons in [research.md](../research.md) R1 to R5. The parts are listed in [data-model.md](../data-model.md) `Figures`.

## Shape

- Every part is smooth and rounded, made in code from one or more shapes of rings, and hangs on one of today's joints.
- Where two parts meet, they follow the rule of that joint (research R1):

| Joint | Rule |
|---|---|
| Elbow, knee | Both parts hold a ball around the joint's center, and the two balls are never exactly the same size |
| Shoulder, hip, neck | The moving part holds a ball around the joint's center, and the body it hangs on reaches at least 0.02 into it |
| Waist | The jersey is round at the bottom and reaches at least 0.02 into the belt or the seat, in every pose |
| The batter's wrists | The glove's cuff, on the forearm, reaches at least 0.01 into the fist, on the bat, in every pose |
| Other wrists, ankles | The hand and the foot are on the forearm's and the shin's joint, so they do not move apart |

- The batter's fists are on the bat's joint, centered at `BAT_BOTTOM_HAND` and `BAT_TOP_HAND`, round the handle.
- The mitt's pocket, a hollow, is at `CATCHER_MITT_POCKET` and the glove's at `GLOVE_POCKET`, where the ball already goes.
- Heads have ears, a nose and a jaw, and no eyes or mouth.

## What does not change

Every joint, pose, keyframe, contact point, release point, catch point, timing constant and cue.

## Sides

- A part with a side (the helmet's ear flap, the pitcher's glove) has a reflected twin. The catcher is never reflected, so the mitt
  needs none. The figure's hand picks the one drawn.
- Every other part is its own mirror image.
- A left-handed figure is the exact reflection of the right-handed one, gear included.

## Colors

- As research R4, the same in every theme. The helmet shines; cloth and skin do not.
- The batter wears the picked team color, on the helmet, jersey and socks, and the picked skin tone. The pitcher's cap, jersey and
  socks and the catcher's helmet, jersey and socks are red, or blue against red. The mask, chest protector and shin guards are
  always dark.
- A change shows on the next frame, in the title, in a round and while paused.
- No mesh and no material is made after the game has loaded.

## Rules the tests enforce

- Each part's rings and shapes keep the rules in the data model.
- Every joint keeps its rule in `Shape`. Those that say "in every pose" are measured over the whole windup, load, catch, and swings
  from the earliest to the latest; the others cannot change with the pose. So no pose opens a gap.
- Every part is its own mirror image, or has a twin that is.
- Spec 009's gap and pitch tests, on the drawn parts. The clear space by the zone is at least v0.6.0's, as v0.6.0 drew it (its
  blocks and its round bat), at every camera height.
- The drawn shoes are inside the batter's box wherever v0.6.0's feet are.
- No bat of spec 012 touches the head or the helmet in the stance, the load or the follow-through, or the body in the stance or the
  load.
- The mitt is clear of the chest protector and the mask in every catch.
- The meshes' layout, index type and kind of material are the bat's.
- For each team color and skin tone, every part has the expected material, and the number of meshes and materials stays the same.
- Every existing pose, contact, release and catch test passes with no number changed.
