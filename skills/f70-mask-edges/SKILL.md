---
name: f70-mask-edges
description: "Make the edges of masks, keys and cut-outs clean by softening them or pulling them inward. Use whenever a cut-out shows a hard, bright or coloured rim."
---

# F70 · Mask feather and edge choke

## Goal

The border between two pictures can't be found.

## When to use it

- After every mask, key or imported cut-out.
- Not on deliberate hard shapes, such as split screens and stickers.

## Look first

`look` at the edge on a light and on a dark background. Name the fault:
- Hard steps: needs feather.
- White, black or green rim: needs choke, meaning a smaller edge.
- Shimmer from frame to frame: needs a steadier mask or a softer edge.
- Missing fingers or hair: the mask is too small.

## Steps

1. Masks: `masks.set` with `feather` in pixels and `expansion`: negative pulls inward, positive pushes outward.
2. Pull inward first, then soften. Softening first spreads the rim colour.
3. Green screen: `ultra_key` with `choke`, then `soften`, both from about 20 to 50. For a pale green line, raise `spill` to 60 to 80. Setting any of these turns `setting` to "Custom". Judge the edge with the clip enlarged for a moment. For green on skin near the edge, lower green there with a second masked `lumetri`.
4. Transparent files with a rim: a mask slightly smaller than the shape, or ask for a clean export.
5. Match the softness of the lens: an edge in focus is about 1 to 3 px soft at 1080, an edge out of focus much more.
6. Light and colour masks (F55) need the opposite: huge feather.
7. Check at the video's real size. 4K needs about double the pixels.

## Starting values

| Edge at 1080 px short side | `feather` | `expansion` |
|---|---|---|
| Person in focus | 2 to 6 | −1 to −3 |
| Hair | 6 to 14 | −1 to −2 |
| Product, hard object | 1 to 3 | −1 |
| Light or colour mask | 120 to 300 | 0 |
| Privacy cover | 10 to 25 | +5 to +15 |

Long-form and short-form need the same edges. Short, fast shots forgive slightly more softness.

## What separates good from poor

- Different parts deserve different edges: hair soft, shoulder firm. Use two masks if needed.
- A blurred fast hand needs a blurred edge.
- An edge that is too soft shows the old background as a ghost.

## Check

Put the cut-out over plain white, then over plain black for a moment, and `look` at both. Then on the real background at the start, middle and end of the movement.

## Limits today

There is no separate edge tool for whole cut-outs and no automatic removal of colour spill. One mask has one feather value all around.

## Done when

No rim, step or shimmer shows on light or dark, and no part of the subject is missing.

## Related skills

- [F16 Transparent assets and mattes](../f16-transparent-assets/SKILL.md)
- [F26 Motion and surface tracking](../f26-tracking/SKILL.md)
- [F27 Cutting out a person or object](../f27-person-cutout/SKILL.md)
- [F55 Relighting with soft masks](../f55-relighting-masks/SKILL.md)
- [F69 Light wrap](../f69-light-wrap/SKILL.md)
