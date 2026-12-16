# Contract: The End of the Pitch, and the Closer Camera

Replaces `Unhit pitch` in spec 005's [plate-view.md](../../005-plate-view-camera/contracts/plate-view.md) and its FR-002a. The
review after the pitch (spec 008) does not change. Reasons in [research.md](../research.md) R8 and R9.

## Unhit pitch in the plate view

- Drawn at full strength from the release until it reaches `CATCHER_GLOVE_DEPTH`. Hidden from then until the next pre-pitch
  pause. No fade.
- The same for a miss and a pitch let go, every type and location, every height, and with reduced motion.
- The swing window does not change. On a hit, the ball was drawn at every step up to contact.
- While drawn, it is at most a quarter of the screen's height.
- In the side view the ball still rests in the mitt.

## Closer camera: only if the owner asks

1. The owner plays with everything above and answers: is a closer camera still wanted?
2. **No**: record the answer in `tests/browser-smoke.md`. Add nothing.
3. **Yes**: show screenshots at today's 17 feet, 15 feet (z −4.92, 42.4°) and 13 feet (z −4.34, 47.6°) of the same moments:
   before the pitch, the release, an inside strike, a low strike, and early, on-time and late contact. Show the drift
   numbers from research R9 with them, and say which camera checks each distance does not pass yet.
4. The owner picks one or keeps today's. Record the choice. A closer one must pass every check in
   [camera-height.md](camera-height.md) at all three heights before it is kept.

10 feet is not offered: late contact is off the screen.

## Rules the tests enforce

- Over every type, mode and strike or outside place: drawn at every step before the glove, hidden at every step after it
  until the next pause (SC-010a).
- The deepest contact the window allows is in front of the glove, for every pitch.
