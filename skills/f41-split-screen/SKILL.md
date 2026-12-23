---
name: f41-split-screen
description: "Show two or more pictures at the same time. Use for a speaker with slides, reactions, before-and-after, comparisons and stacked vertical layouts."
---

# F41 · Split screen, picture-in-picture and grids

## Goal

The viewer can follow all pictures at once and knows which one to watch.

## When to use it

- Two things gain meaning side by side: person and screen, before and after, question and answer.
- Not when one picture after the other tells it better, and not with small details in every part.

## Look first

1. `look` at each source. Where is the subject, and does it survive the narrower crop?
2. The clips must be on different tracks and overlap in time. Check with `get_project`.
3. Do they share a moment that must match, such as the same step before and after? Line it up first.

## Steps

1. Put each clip on its own track at the same time with recipe `place` and `onto`.
2. Recipe `split_screen` with `clips` and `layout`: "stacked", "side_by_side", "grid" or "picture_in_picture".
3. Move the subject inside its part with `position`, and check that no neighbour is covered.
4. Keep one voice. Lower or mute the other sound with `clip.audioGain`.
5. Picture-in-picture: the speaker goes into the corner with the least information, away from app buttons and captions.
6. Animate from full screen into the layout once, over 10 to 15 frames, then hold still.
7. Go back to full screen when one side takes over.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Common layout | Side by side, or small speaker | Stacked, demo on top |
| Share | 50/50 or 65/35 | 50/50 or 60/40 |
| Small picture width | 18 to 28% | 30 to 40% |
| Gap between parts | 0 to 1% | 0 to 1.5% |
| Pictures at once | Up to 4 | Up to 3 |

## What separates good from poor

- Heads have the same size and eye height in both halves.
- People look towards each other, not out of the frame.
- Colour and brightness match, unless the difference is the message.
- Before is left or top, after is right or bottom, both labelled.
- Captions sit on the seam or in a fixed band, never across a face.

## Check

`look` at the start, middle and end: no gap, no stretched picture, no head cut off. `listen`: only the intended voice. Check the frame where one clip ends: no empty half.

## Limits today

The layouts are fixed. Other shares need `scale`, `position` and `crop` by hand. No tool marks who is speaking.

## Done when

Every part shows its subject in the right proportions, the layout has no holes, and the ear knows whom to follow.

## Related skills

- [F01 Shot size and framing](../f01-shot-size/SKILL.md)
- [F06 Thirds, headroom and lead room](../f06-composition/SKILL.md)
- [F62 Shot matching](../f62-shot-matching/SKILL.md)
- [F76 Music under speech](../f76-ducking/SKILL.md)
- [F88 Resolution, ratio and frame rate](../f88-size-and-frame-rate/SKILL.md)
