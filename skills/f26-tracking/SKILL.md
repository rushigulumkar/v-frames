---
name: f26-tracking
description: "Make a mask, blur, label or fake screen follow something that moves. Use for hiding faces or number plates, following a face with light, or replacing the picture on a phone or laptop."
---

# F26 · Motion and surface tracking

## Goal

The added thing sticks to its target on every frame, as if it had been there while filming.

## When to use it

- Privacy: a face, address, plate or password must stay covered.
- Light or colour that follows a face (F55).
- A picture on a screen that moves a little.
- Not when the target turns away, leaves the frame or is hidden often. Choose another shot, or cover it whole.

## Look first

`look` at 8 moments. Note where the target is, how large it gets, when something passes in front, and the first and last frame where it is visible.

## Steps

1. Cut the clip to the range you need.
2. Following mask: apply the effect to the clip (`mosaic` or `gaussian_blur` to hide, `lumetri` for light). Add a mask on that effect with `masks.add` a little larger than the target, then `masks.set` with `feather`.
3. Start on the frame where the target is clearest. Run `masks.track` forward, then backward, with `method` positionScaleRotation and `wait` true.
4. `look` at 8 moments. Where it slips, set a new `path` at that `time` with `masks.set` and track again from there.
5. Fake screen: put the new picture on a track above and apply `corner_pin`. Key the four corners at the start and the end, then add keys where they drift.
6. Label near a moving thing: keyframe the label's `position` by hand every 5 to 15 frames, and let it lag slightly instead of shaking along.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Margin around a hidden face | 20 to 30% | 25 to 35% |
| `feather` for privacy | 10 to 25 px | 10 to 25 px |
| `feather` for light | 80 to 200 px | 80 to 200 px |
| Longest tracked shot | About 10 s | About 4 s |

## What separates good from poor

- Privacy beats beauty. If one frame shows the face, the whole effort failed. Cover early, uncover late.
- Hide with a strong effect. A light blur can sometimes be read.
- A fake screen gets the brightness, blur and reflections of the real one, or it looks glued on.
- Fingers in front of the screen need a mask, or the effect is broken.

## Check

For privacy, `look` at every few frames of the full range, not only at the ends. For screens, check the corners at 6 moments. Ask the person to play the whole range once.

## Limits today

Tracking works on masks. Text and stickers can't follow a target automatically, and there is no true surface tracking for `corner_pin`.

## Done when

Every looked-at frame holds, private things are never visible, and the person has checked the range in motion.

## Related skills

- [F27 Cutting out a person or object](../f27-person-cutout/SKILL.md)
- [F55 Relighting with soft masks](../f55-relighting-masks/SKILL.md)
- [F70 Mask feather and edge choke](../f70-mask-edges/SKILL.md)
- [F71 Clean plates, removal and screen replacement](../f71-clean-up/SKILL.md)
- [H23 Safety and privacy](../h23-safety-and-privacy/SKILL.md)
