---
name: f22-overshoot
description: "Give graphics physical weight with a small wind-up, a slight overshoot and a settle. Use for stickers, badges, icons, cards and playful text entrances."
---

# F22 · Anticipation and overshoot

## Goal

Things land like real objects: a little too far, then exactly right.

## When to use it

- Small elements that must catch the eye: stickers, numbers, badges, buttons.
- Energetic or friendly videos.
- Not for long text, name banners in serious videos, legal text, or anything larger than half the screen.

## Look first

Read the element's resting size and length. It needs at least 12 frames for the entrance, plus time to be read. `look` at what is near it: at 106% it must not touch the frame edge or other text.

## Steps

1. For whole clips use recipe `pop_in` with the `clips` and `stagger_frames`. It goes from 60% to 106% and settles at 100% within 12 frames, with a short fade.
2. For your own version, write three `scale` points on `motion`: start, overshoot, rest.
3. Anticipation: before a big exit or jump, move 3 to 6% in the opposite direction for 3 to 5 frames.
4. Follow-through: parts of a group finish 2 to 4 frames after the main part. The icon settles after its card.
5. A second, smaller swing (such as 106, 98, 100) suits only very playful styles.
6. Scale from the natural pivot (F24): a speech bubble from its tail, a badge from its corner.
7. Put a soft pop on the frame of the largest size, not on the first frame (F74).

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Overshoot | 102 to 104% | 105 to 112% |
| Time to overshoot | 6 to 9 frames at 30 fps | 4 to 7 frames |
| Settle | 5 to 8 frames | 3 to 6 frames |
| Wind-up | 2 to 3% | 3 to 6% |

## What separates good from poor

- The heavier the object, the smaller and slower the overshoot.
- It ends at exactly the resting value. A sticker that stays at 101% makes text soft.
- Don't bounce everything. If each caption, icon and card pops, nothing feels special.
- The exit doesn't bounce. It simply leaves.

## Check

Read the last keyframe: it equals the resting value and lies inside the clip. `look` at the overshoot frame for collisions and at a frame after settling.

## Limits today

There is no real spring simulation. The feeling is built with a few points, which is enough for one or two swings.

## Done when

The element settles exactly, inside its clip, without touching anything, and the amount fits the tone of the video.

## Related skills

- [F20 Keyframes](../f20-keyframes/SKILL.md)
- [F21 Easing and speed graphs](../f21-easing/SKILL.md)
- [F24 Pivot point](../f24-pivot-point/SKILL.md)
- [F30 Kinetic typography](../f30-moving-text/SKILL.md)
- [F33 Staggered entrances](../f33-stagger/SKILL.md)
- [F74 Small sound effects](../f74-sound-effects/SKILL.md)
