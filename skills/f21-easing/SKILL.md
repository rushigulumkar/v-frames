---
name: f21-easing
description: "Make animated moves speed up and slow down naturally instead of at constant speed. Use for every added move, and when motion feels robotic, sluggish or like a slide show."
---

# F21 · Easing and speed graphs

## Goal

Each move has weight: it leaves quickly, arrives softly, and never feels like a machine.

## When to use it

- Every entrance, exit, zoom and slide.
- Constant speed is right only for: a progress bar, a rolling list, a steady drift, a clock and colour changes.

## Look first

Read the existing `interp` of the points. Then decide what the thing is: arriving, leaving, or travelling between two places. Each has its own curve.

## Steps

1. Arriving: fast start, soft landing. First point `easeOut`, last point `easeIn`. The names describe the point, not the whole move: `easeOut` softens the way out of a point, `easeIn` softens the way into it.
2. For a crisp arrival, give the last point more influence with `effects.setKeyframe` and `inInfluence` 0.7 to 0.9, and the first point little (`outInfluence` 0.1 to 0.2).
3. Leaving: the opposite. Slow start, fast finish, and shorter than the entrance.
4. Travelling across the screen: soft at both ends, `easeOut` then `easeIn` with equal influence.
5. Snap changes, such as switching a label or a stop-motion look: `hold`.
6. Change an existing point with `effects.setInterpolation`.
7. Keep one family of curves through the video. Save it with `learn_taste` when the person likes it.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Card or title arriving | 0.35 to 0.6 s, soft | 0.2 to 0.4 s, crisp |
| Leaving | 0.2 to 0.35 s | 0.12 to 0.25 s |
| Zoom into a detail | 0.6 to 1.2 s | 0.3 to 0.6 s |
| `inInfluence` on landing | 0.5 to 0.7 | 0.7 to 0.9 |

## What separates good from poor

- Larger distance, slightly longer time. A small badge must not take as long as a full-screen panel.
- Nearby items share one curve but not one moment (F33).
- Bounce only where the subject is playful. A serious chart that bounces loses trust.
- `linear` left by accident is the most common sign of an unfinished edit.

## Check

`look` at 4 evenly spaced moments of the move. On a soft landing, the last steps are clearly smaller than the first. If the steps are equal, the move is still linear.

## Limits today

Curves are set by type and influence. There is no picture of the speed graph for you to read, so use the spacing test.

## Done when

No added move is linear by accident, arrivals are softer than exits, and the same kind of object always moves alike.

## Related skills

- [F20 Keyframes](../f20-keyframes/SKILL.md)
- [F22 Anticipation and overshoot](../f22-overshoot/SKILL.md)
- [F23 Motion blur on added moves](../f23-added-motion-blur/SKILL.md)
- [F33 Staggered entrances](../f33-stagger/SKILL.md)
- [H19 Style memory](../h19-style-memory/SKILL.md)
- [One movement style for a video](../movement-style/SKILL.md)
