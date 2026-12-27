---
name: f48-whip-transitions
description: "Hide a cut inside a fast sideways or vertical blur. Use between places, items in a list or outfit changes in energetic videos."
---

# F48 · Whip-pan transitions

## Goal

Two shots feel connected by one quick camera move.

## When to use it

- Fast, playful or travel videos, at a real change of place or item.
- Real whip pans in the footage are always better than added ones.
- Not in calm interviews, not between two shots of the same scene, not at every cut.

## Look first

1. `look` at both shots. Which way does each camera or subject move?
2. Check spare footage on both sides with `get_project`. The transition eats frames.
3. Find the beat or word where the change should land.

## Steps

1. Real whips: cut from the blurriest frame of the first to the blurriest frame of the second, both going the same way.
2. Added: `sequence.applyVideoTransition` with `clip`, `edge` "out" and `effect` "whip". Set `frames`.
3. Softer alternatives: "directional_blur_transition", "push" or "zoom_blur" for forward movement.
4. Direction follows the story: right for the next item, left for going back. Use the same direction for the same meaning.
5. Add a whoosh (F74): its loudest point on the middle of the blur, its start 3 to 6 frames before it.
6. Let the new shot rest at once. No second movement in its first half second.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Length at 30 fps | 8 to 14 frames | 5 to 10 frames |
| How often | 1 to 3 in a video | Up to 4 in a reel |
| Whoosh level | 12 to 18 dB below the voice | 8 to 14 dB below |

## What separates good from poor

- Speed rises into the cut and falls out of it.
- Captions stay still while the picture whips.
- Both shots have similar brightness, or the middle flashes.
- One transition style in the video, plus hard cuts. A sample book of effects looks amateur.

## Check

`look` at 5 moments through the transition: blur in one direction, no empty edge, no single clear frame in the middle. `listen` for the whoosh covering a word.

## Limits today

The added whip is a transition effect. It doesn't read the real camera movement, so you must check that the directions agree.

## Done when

Both sides move the same way, the seam is inside the blur, and the sound peaks with it.

## Related skills

- [F05 Shutter and natural motion blur](../f05-natural-motion-blur/SKILL.md)
- [F23 Motion blur on added moves](../f23-added-motion-blur/SKILL.md)
- [F44 Hard cuts](../f44-hard-cuts/SKILL.md)
- [F51 Dissolves, fades and dips](../f51-dissolves-and-fades/SKILL.md)
- [F74 Small sound effects](../f74-sound-effects/SKILL.md)
- [Comfortable and safe motion](../comfortable-motion/SKILL.md)
