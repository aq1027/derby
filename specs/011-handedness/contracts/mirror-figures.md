# Contract: Left-handed Figures and the Side View

Extends spec 004's figure timeline and spec 009's batter and boxes. Reasons in [research.md](../research.md) R2 and R3.

## Posing

1. The inputs a figure reads from the world (the ball, the hit's landing) are mirrored into its right-handed terms when its hand is
   left.
2. The figure is posed exactly as today.
3. Its anchor, every joint's local transform, the ball it holds and its swing streak are reflected across the pitch line.

The batter uses the batter's hand, the pitcher the pitcher's. When the hands differ each is posed in its own pass. The catcher is
unchanged and always posed from the ball where it really is, never from a mirrored pass: its mitt reaches for the real pitch.

The rules' check of how far out front the batter reaches, which decides when an early swing meets the ball (`meet_contact_step`),
also takes the ball mirrored into the batter's terms.

## Looks

> **Changed by spec 012**: the bat is round, not made of blocks. Both shapes are still their own mirror image, so a left-hander holds
> the same meshes. See [bat-look.md](../../012-wood-aluminum-bats/contracts/bat-look.md).

> **Changed by spec 013**: a few parts of the players have a side, such as the helmet's ear flap and the pitcher's glove, so each has a
> mirrored twin, made while loading and shown for the other hand. All the others are still shared. See
> [players-look.md](../../013-better-player-models/contracts/players-look.md).

- Same meshes, materials and colours. Nothing is added for the graphics card to prepare.
- The left-handed batter stands in the first-base box at the mirror of today's spot, facing the plate; the bat is held and swung as
  the mirror of today's.
- The left-handed pitcher stands at the mirror of today's spot, glove on the right hand, and the ball leaves the left hand at the
  release point, which is on the pitch line as today.

## The views

| View | Right-handed batter | Left-handed batter |
|---|---|---|
| Plate view, every height | Today's | Today's (on the pitch line) |
| Follow and reduced-motion views | Today's | Today's (on the pitch line) |
| Side view | Today's, first-base side | The mirror of today's spot, third-base side, looking at the same point mirrored |

## Rules the tests enforce

- Every figure part is a box, so a reflected figure is drawn by the same meshes.
- For each hand: the bat meets the ball at every contact step, a miss swings clear, the batter shows nothing of the location before
  the bat meets the ball, and the batter stays inside the box's checked window (the spec 009 tests, run for both hands).
- For each hand of the pitcher: the ball is in the hand at the release and leaves it on the path.
- For every match-up: the catcher's mitt meets an unhit pitch where it really is, and an early hit meets the ball at the same step as
  its mirror.
- A left-hander's pose is the reflection of the right-hander's for the same moment, to the last joint.
- The side view faces the batter's front for both hands: the batter's chest is turned toward the camera.
