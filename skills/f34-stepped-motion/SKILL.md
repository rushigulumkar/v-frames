---
name: f34-stepped-motion
description: "Lower the frame rate of chosen layers to about 8 to 15 pictures a second for a hand-made feel. Use for collage, paper, sketch and scrapbook styles."
---

# F34 · Stop-motion look

## Goal

The graphics feel made by hand, while speech and footage stay smooth.

## When to use it

- Cut-out photos, paper, scribbles, stickers, retro titles.
- Not on talking faces, screen recordings, fast captions or clean product styles.

## Look first

Decide exactly which layers belong to the hand-made world, and check that they are separate clips. If text and footage are in one clip, separate them first.

## Steps

1. Apply `posterize_time` to each chosen clip and set `rate`.
2. For several layers together, group them with recipe `group`, then apply it to the group, so they all step at the same moment.
3. Don't use an adjustment layer for it unless everything below, including people, should step.
4. Switch off added motion blur on these layers. Real stop-motion has none.
5. Add tiny changes: `wiggle` with a small `rotation` and low `frequency`, or a slight turn at each step with `hold` keyframes.
6. Entrances work best in 2 to 4 clear positions with `hold`, not with smooth curves.
7. Paper texture and hard, short shadows complete the look (F15).

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| `rate` | 12 | 12 to 15 |
| Very rough look | 8 | 8 to 10 |
| Extra turn per step | 0.3 to 1 degree | 0.5 to 1.5 degrees |
| Shadow distance | 4 to 10 px at 1080 | 6 to 12 px |

## What separates good from poor

- The rate divides the video's frame rate evenly: 12 in 24, 15 or 10 in 30, 12 or 15 in 60. Uneven steps look like a playback fault.
- One rate for the whole hand-made world.
- A camera move over the scene stays smooth, or the whole picture seems to stutter.
- Use it as a style for the whole video, not as a surprise in one shot.

## Check

`look` at neighbouring frames: the layer repeats, then jumps. A face or video next to it must change on every frame. Tell the person it is on purpose, so nobody reports a fault.

## Limits today

You see stills. The rhythm must be judged by the person in the player.

## Done when

Only the chosen layers step, in one even rate, and all speech and footage stays smooth.

## Related skills

- [F14 Grouped clips (nested sequences)](../f14-grouped-clips/SKILL.md)
- [F15 Texture overlays](../f15-texture-overlays/SKILL.md)
- [F20 Keyframes](../f20-keyframes/SKILL.md)
- [F23 Motion blur on added moves](../f23-added-motion-blur/SKILL.md)
