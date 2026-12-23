---
name: f86-eye-trace
description: "Keep the viewer's gaze and sense of space steady across cuts. Use when a sequence feels confusing, for conversations, demonstrations and fast montages."
---

# F86 · Eye trace and continuity

## Goal

After each cut, the eye is already in the right place.

## When to use it

- Conversations, actions over several shots, tutorials, fast sequences.
- Break it on purpose only to confuse, surprise or show conflict.

## Look first

For each cut `look` at the last frame out and the first frame in. Note: where does the eye rest (0 to 1), which way do people look or move, and where is the camera in the room?

## Steps

1. Bring the next point of interest near the last one. Move it with `position` and `scale`, or choose another moment with `timeline.slip`.
2. If the eye must cross the frame, give it a leader: a look, a hand, a moving object or an arrow.
3. Direction: someone walking to the right keeps walking to the right in the next shot. To turn around, show the turn or put a neutral shot in between.
4. Conversation: both people look towards each other. If both look the same way, the camera crossed the line between them. Use a wide shot or an insert between.
5. Same subject in two shots: change the angle clearly (30 degrees or more) or the size clearly (F01). A little of both looks like a jump.
6. Continue the action: leave in the middle of the movement and enter at the same point of it.
7. Don't mirror a shot with `horizontal_flip` if there is text, a logo, a watch or a known place in it.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Eye jump at normal cuts | Under 25% of the width | Under 15% of the height |
| Eye jump at fast cuts, under 1 s | Under 12% | Under 10% |
| Size change on the same subject | 20% or more | 15% or more |
| Overlap of an action | 2 to 4 frames | 1 to 3 frames |

## What separates good from poor

- Emotion comes first. If the best reaction is slightly wrong in continuity, use it.
- Small object errors, such as a cup changing hands, are hidden by a closer size or an insert.
- Captions and graphics also pull the eye. They belong near the action, not opposite to it.

## Check

For the 5 most important cuts, write down both eye positions and the distance. `look` at the frames in order, as a strip: can you follow the story without sound?

## Limits today

Nothing measures the eye position for you. Your estimate from two pictures is the tool.

## Done when

No important cut makes the eye search, directions are consistent, and any broken rule has a reason.

## Related skills

- [F01 Shot size and framing](../f01-shot-size/SKILL.md)
- [F06 Thirds, headroom and lead room](../f06-composition/SKILL.md)
- [F44 Hard cuts](../f44-hard-cuts/SKILL.md)
- [F47 Match cuts](../f47-match-cuts/SKILL.md)
- [F52 Smash cuts and parallel editing](../f52-contrast-and-parallel-cuts/SKILL.md)
