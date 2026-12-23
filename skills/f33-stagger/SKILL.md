---
name: f33-stagger
description: "Bring grouped items in one after another with small, even delays. Use for lists, cards, icons, table rows and any scene with three or more parts."
---

# F33 · Staggered entrances

## Goal

The viewer reads the items in the right order without feeling the delay.

## When to use it

- Three or more similar items appear.
- Not for two items, which can come together, and not when the list waits for speech. Then time each item to its word.

## Look first

Count the items and decide the order: the order of speech, or left to right and top to bottom. Work out how long the last item stays. It needs full reading time.

## Steps

1. Items as separate clips: recipe `pop_in` with the `clips` in reading order and `stagger_frames`.
2. Items as layers in one graphic: keyframe each layer with `graphics.set`, moving every start by the same number of frames.
3. If the speaker names each item, start each one 2 frames before its word instead of an even delay.
4. Same move, curve and length for every item. Only the start changes.
5. Large groups: move in rows or columns, not one by one.
6. Leave together, or in the same order with half the delay.
7. One sound for the first item, or soft ticks that get quieter. A full pop for each of eight items is noise.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Delay | 3 to 5 frames at 30 fps | 2 to 4 frames |
| Whole group arrives in | Under 1 s | Under 0.6 s |
| Items at once | 5 to 7 | 3 to 4 |
| Last item stays | Reading time + 1 s | Reading time + 0.5 s |

## What separates good from poor

- Delay times number of items stays under the limit. With more items, shorten the delay.
- Items overlap in time. If each waits for the one before to finish, it feels slow.
- All final positions are aligned, with equal gaps. `graphics.distribute` helps with layers.
- The most important item may come last, with slightly more weight.

## Check

Read back the start times: equal differences, right order. `look` halfway through (some items in, some on the way) and at the end (all complete, aligned, readable).

## Limits today

`pop_in` works on whole clips and allows a delay of 0 to 30 frames. Each clip needs at least 12 frames plus its delay.

## Done when

Order and spacing are even, every item is fully visible long enough to read, and the group feels like one gesture.

## Related skills

- [F21 Easing and speed graphs](../f21-easing/SKILL.md)
- [F22 Anticipation and overshoot](../f22-overshoot/SKILL.md)
- [F30 Kinetic typography](../f30-moving-text/SKILL.md)
- [F35 Counters and charts](../f35-counters-and-charts/SKILL.md)
- [F74 Small sound effects](../f74-sound-effects/SKILL.md)
