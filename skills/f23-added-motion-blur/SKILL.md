---
name: f23-added-motion-blur
description: "Smear fast-moving text, cards and pictures so quick moves look smooth instead of jumpy. Use for whips, slides, flying cards and fast zooms."
---

# F23 · Motion blur on added moves

## Goal

Fast moves read as one smooth sweep. Anything standing still is perfectly sharp.

## When to use it

- An element crosses more than about a tenth of the frame width in one frame step, or a move shows several separate copies.
- Not on slow drifts, on resting text, or in a deliberate stop-motion look (F34).

## Look first

`look` at three neighbouring frames in the fastest part. Estimate how far the element jumps between frames. That distance decides how much blur is right.

## Steps

1. Best way: animate the move with the `transform` effect instead of `motion`. Apply it, keyframe its `position` or `scale_height`, set `shutter_override` true and `shutter_angle` 180. The blur then follows the real speed.
2. Don't also animate `motion` for the same move, or the element travels twice.
3. For a picture or clip that already moves another way, apply `directional_blur`, set `direction` along the path, and keyframe `length`: 0 at rest, highest at top speed, 0 on arrival.
4. For a zoom, use the transition `zoom_blur` between clips, or a short keyframed `gaussian_blur` for a soft effect.
5. For entrances with the ready-made `move` effect, set its `motion_blur`.
6. Remove any blur the moment the move ends. Text must be sharp on its first resting frame.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| `shutter_angle` | 180 | 180 to 270 |
| `length` at top speed | About half the distance moved in one frame | Up to the full distance |
| Blurred part of a move | Middle 60% | Middle 70% |

## What separates good from poor

- Direction matches the path, including the curve of a turning object.
- Both sides of a cut blur the same way and at the same strength (F48).
- Captions that change in place need no blur at all.
- At 60 fps you need less blur than at 30 fps, because each step is shorter.

## Check

`look` at the fastest frame: a clean smear, not separate ghosts. `look` at the first resting frame: sharp edges. `compare` with the version before.

## Limits today

Blur isn't added automatically. It has to be set for each move, and it makes the export slower.

## Done when

The fastest frames smear along the path, resting frames are sharp, and nothing moves twice.

## Related skills

- [F05 Shutter and natural motion blur](../f05-natural-motion-blur/SKILL.md)
- [F20 Keyframes](../f20-keyframes/SKILL.md)
- [F21 Easing and speed graphs](../f21-easing/SKILL.md)
- [F34 Stop-motion look](../f34-stepped-motion/SKILL.md)
- [F48 Whip-pan transitions](../f48-whip-transitions/SKILL.md)
