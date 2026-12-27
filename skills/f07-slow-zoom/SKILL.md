---
name: f07-slow-zoom
description: "Add a slow move to a still shot, photo, slide or screenshot so it feels alive. Use for photos, long talking shots, screenshots, and quiet emphasis on an important sentence."
---

# F07 · Slow zoom and push-in

## Goal

The picture is never dead, and the viewer feels the move without noticing it.

## When to use it

- A photo, slide or screenshot stays longer than about 2 seconds.
- A speaker builds towards an important sentence: move in during the build, not after it.
- Not on footage that already has camera movement, and not while the viewer reads small text.

## Look first

`look` at the first and last moment of the clip. Decide what the move ends on. A push-in without a target is decoration.

## Steps

1. Use recipe `push_in` with the clip ids and `percent`. A positive number moves closer, a negative one moves away.
2. Give long clips a little more, short clips less: aim for the same speed on every clip, about 0.5 to 1% each second.
3. If the subject isn't in the middle, also keyframe `motion` → `position` so the target drifts towards the centre while the size grows.
4. For photos, alternate: in on one, out on the next. Three moves in the same direction feel like a machine.
5. For screenshots, first show the whole screen, then move to the part the words mention, then hold still while it is read (F38).
6. A quick punch for a joke or a hit is a different tool: use F46 or a fast `scale` keyframe with F21.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Talking shot | 2 to 4% over the shot | 3 to 6% |
| Photo or slide | 4 to 8% | 6 to 12% |
| Speed | 0.3 to 0.8% per second | 0.8 to 2% per second |
| Hold at the end | 0.3 s or more for text | 0.2 s |

## What separates good from poor

- Large sources only. A 1080p photo blown up in a 4K video turns soft before the move ends.
- The move lasts the whole shot. A zoom that stops early and freezes looks like an error.
- Moving away starts larger, so no black edge appears.
- Not every clip: when everything drifts, nothing is emphasised.

## Check

`look` at the first frame, the last frame and one in between. Look for empty edges, a cropped head and soft detail. Read the two `scale` values back in `get_project` and work out the speed.

## Limits today

The move is straight in and out with soft starts and ends. Curved camera paths need your own `position` keyframes.

## Done when

Every still has a purposeful, slow move that stays sharp, covers the frame and ends on its target.

## Related skills

- [F20 Keyframes](../f20-keyframes/SKILL.md)
- [F21 Easing and speed graphs](../f21-easing/SKILL.md)
- [F28 Parallax and depth layers](../f28-depth-layers/SKILL.md)
- [F38 Callouts and pointers](../f38-callouts/SKILL.md)
- [F46 Punch-ins on jump cuts](../f46-punch-ins/SKILL.md)
- [Photo slideshow](../photo-slideshow/SKILL.md)
