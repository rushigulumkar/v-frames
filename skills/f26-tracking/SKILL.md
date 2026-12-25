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
- A name or arrow that stays with a person or product.
- A picture on a screen, page, sign or wall while the camera moves.
- Not when the target turns away, leaves the frame or is hidden often. Choose another shot, or cover it whole.

## Look first

`look` at 8 moments. Note where the target is, how large it gets, when something passes in front, and the first and last frame where it is visible.

## Steps

1. Cut the clip to the range you need.
2. Following mask: apply the effect to the clip (`mosaic` or `gaussian_blur` to hide, `lumetri` for light). Add a mask on that effect with `masks.add` a little larger than the target, then `masks.set` with `feather`.
3. Start on the frame where the target is clearest. Run `masks.track` forward, then backward, with `method` positionScaleRotation and `wait` true.
4. `look` at 8 moments. Where it slips, set a new `path` at that `time` with `masks.set` and track again from there.
5. Something on a flat surface: recipe `on_surface` {clip: the footage, item: the picture or video, corners, second}. `look` at that second first. Give the corners as parts of the picture from 0 to 1: top left, top right, bottom right, bottom left. Choose a second where all four are sharp and visible.
6. Label near a moving thing: put the title where it should be when it begins. `look` at that exact second and note where the thing is. Then use recipe `follow_object` {clip: the title, at: [across, down], size}. `size` is the thing itself as a part of the shorter side: choose an area with clear edges, such as a head, a logo or a sign, not a plain wall. The title keeps its distance to the thing.
7. If either answer has `lostAt`, the target was hidden, blurred, turned or left the picture at that second. End the title or picture there, or cut and follow again from a later moment.
8. A light on a face needs no tracking by hand: recipe `light_face` (F55).

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Margin around a hidden face | 20 to 30% | 25 to 35% |
| `feather` for privacy | 10 to 25 px | 10 to 25 px |
| `feather` for light | 80 to 200 px | 80 to 200 px |
| `size` for `follow_object` | 0.1 to 0.2 | 0.1 to 0.2 |
| Longest tracked shot | About 10 s | About 4 s |

## What separates good from poor

- Privacy beats beauty. If one frame shows the face, the whole effort failed. Cover early, uncover late.
- Hide with a strong effect. A light blur can sometimes be read.
- A fake screen gets the brightness, blur and reflections of the real one, or it looks glued on.
- What moves in front of the surface is covered. For a person, use recipe `behind_person`; for fingers, choose another moment.

## Check

For privacy, `look` at every few frames of the full range, not only at the ends. For screens, check the corners at 6 moments. Ask the person to play the whole range once.

## Limits today

`follow_object` follows the place of a thing, not its size or turn, and it loses hands and things that change their shape. `on_surface` needs a flat surface with some detail on or right beside it. Fast, blurred movement can lose it or let it drift by some pixels, and bent or empty surfaces fail. It doesn't copy light or reflections.

## Done when

Every looked-at frame holds, private things are never visible, and the person has checked the range in motion.

## Related skills

- [F27 Cutting out a person or object](../f27-person-cutout/SKILL.md)
- [F55 Relighting with soft masks](../f55-relighting-masks/SKILL.md)
- [F70 Mask feather and edge choke](../f70-mask-edges/SKILL.md)
- [F71 Clean plates, removal and screen replacement](../f71-clean-up/SKILL.md)
- [H23 Safety and privacy](../h23-safety-and-privacy/SKILL.md)
