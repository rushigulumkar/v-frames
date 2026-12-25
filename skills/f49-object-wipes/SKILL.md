---
name: f49-object-wipes
description: "Reveal the next shot behind something that crosses the frame, such as a pole, a wall, a door or a person. Use for walkthroughs, travel and hidden cuts."
---

# F49 · Object wipes and mask transitions

## Goal

The passing object seems to pull the next scene in.

## When to use it

- An object fills the whole height of the frame while passing, or the lens is covered for a moment.
- Not when the object covers only part of the frame, crosses slowly with a ragged edge, or turns back before it has left.

## Look first

1. `look` at 6 to 8 neighbouring moments. Find the first frame the object enters, the frame it covers most, and the last.
2. Note its edge: straight or curved, sharp or blurred? Fast, blurred and dark edges are the easiest.

## Steps

1. Full cover: if one frame is completely covered, use a plain hard cut there. It is the cleanest version of this trick.
2. Partial cover, still camera: recipe `object_wipe` {clip: the shot with the pass near its end}. It finds the pass, follows the edge and pulls the next shot forward, so the video gets shorter. `coversPercent` says how high the object is.
3. If it refuses and you still want the wipe, do it by hand: put the next shot below, and the shot with the object above it. Overlap them for the length of the pass.
4. On the upper clip, add a mask with `masks.add` on `opacity`, shape `polygon` or `bezier`, whose edge lies on the back edge of the object.
5. Move it along: `masks.set` with `path` and `time` every 1 to 3 frames, or `masks.track` first and correct after.
6. Add `feather` as wide as the object's own blur.
7. If it fails after two tries, use the `linear_wipe` or `push` transition in the same direction, hidden by a whoosh.
8. Match the movement: the new shot already moves the same way.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Length of the pass | 10 to 24 frames at 30 fps | 6 to 15 frames |
| `feather`, sharp edge | 3 to 8 px | 3 to 8 px |
| `feather`, blurred edge | 20 to 60 px | 20 to 60 px |
| How often | 1 or 2 in a video | 1 or 2 |

## What separates good from poor

- The mask edge lies slightly inside the object, never outside it.
- Shadows and reflections of the object pass with it.
- Light changes are believable. From night to noon needs a full cover.
- A loop can end on the same object that opens the video (F87).

## Check

`look` at every second frame of the pass. The old scene must never show behind the object. Ask the person to play it at half speed.

## Limits today

`object_wipe` needs a still camera and something that crosses from one side to the other and is at least half as high as the picture. The old scene stays visible above a lower object until it has passed. There is no mask drawing in the player, so everything else is patient work with numbers.

## Done when

No frame of the pass shows a gap or a leftover of the old scene, and the movement continues.

## Related skills

- [F26 Motion and surface tracking](../f26-tracking/SKILL.md)
- [F48 Whip-pan transitions](../f48-whip-transitions/SKILL.md)
- [F51 Dissolves, fades and dips](../f51-dissolves-and-fades/SKILL.md)
- [F70 Mask feather and edge choke](../f70-mask-edges/SKILL.md)
- [F87 Seamless loops](../f87-loops/SKILL.md)
