---
name: f28-depth-layers
description: "Give a flat photo, screenshot or cut-out scene depth by moving its layers at different speeds. Use for old photos, product cut-outs, maps, collages and layered screenshots."
---

# F28 · Parallax and depth layers

## Goal

Near things move more than far things, so a flat picture feels like a small stage.

## When to use it

- You have separate layers: background, subject, foreground.
- A documentary photo or a product scene needs quiet life.
- Not with one flat photo and no layers. Use a slow zoom (F07) instead.

## Look first

Check which layers exist as transparent files (F16). `look` at the background behind the subject: is it complete, or is there a hole or a second copy of the subject?

## Steps

1. One picture or one locked shot, no layers: recipe `parallax` with `clip`, `percent`, and `circle` for a small round move. Near things then move more than far ones. The first look at a clip takes about ten times its length, so trim first.
2. Ask for the parts if they are missing: background with the subject removed, subject with transparency, optional foreground.
3. Put them on V1, V2 and V3 in depth order with recipe `place` and `onto`.
4. Enlarge each layer beyond the frame, the background most, so no edge appears during the move.
5. Choose one camera direction. Keyframe `position` on each layer in that direction with the same times and curves, but different distances: far little, middle more, near most.
6. For a push-in, scale the layers by different amounts instead: far 103%, middle 107%, near 115%.
7. Blur the nearest layer slightly for a lens feeling.
8. For a gentle tilt of a card or screenshot, use `rotate_3d` with `rot_y` and `perspective`, or `basic_3d`.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Far layer | 0.5 to 1% of the width | 1 to 2% |
| Middle layer | 2 to 3% | 3 to 5% |
| Near layer | 5 to 8% | 8 to 12% |
| Shot length | 4 to 8 s | 1.5 to 3 s |
| `rot_y` for a card | 4 to 8 degrees | 6 to 14 degrees |
| `percent` of `parallax` | 1.5 to 3 | 2 to 4 |

## What separates good from poor

- All layers use one direction and one timing. Different curves feel like sliding paper.
- Shadows belong to the surface they fall on, and move with it.
- Three layers are enough. Six small ones look like clutter.
- Don't turn a historical photo into an event that didn't happen. Movement is fine, new content isn't.

## Check

`look` at the first and last frame: no hole behind the subject, no empty edge, no repeated person. At the middle, the gap between the layers has clearly changed.

## Limits today

`parallax` stretches what lies behind an edge; it doesn't invent the hidden part. Above about 4 percent the edges of near things begin to smear. A real move around a subject needs supplied layers. There is no virtual camera.

## Done when

Near and far move by clearly different amounts, no gap shows, and the move helps the story.

## Related skills

- [F07 Slow zoom and push-in](../f07-slow-zoom/SKILL.md)
- [F16 Transparent assets and mattes](../f16-transparent-assets/SKILL.md)
- [F20 Keyframes](../f20-keyframes/SKILL.md)
- [F25 Moving things together](../f25-linked-movement/SKILL.md)
- [F27 Cutting out a person or object](../f27-person-cutout/SKILL.md)
- [Moving illustration and collage](../moving-illustration/SKILL.md)
