---
name: f69-light-wrap
description: "Let a little background light spill over the edges of a cut-out subject, so it sits in the scene. Use after keying or masking. Includes the manual substitute, because no automatic tool exists yet."
---

# F69 · Light wrap

## Goal

The subject looks filmed in that place, not glued on.

## When to use it

- Green-screen shots, product cut-outs and people in front of a bright new background.
- Not on graphic, sticker or collage styles, where a clear edge is the style.
- Not when the background is dark: then there is no light to spill.

## Look first

1. `look` at the cut-out on its final background. Where is the background bright next to the subject?
2. Is the edge itself clean (F70)? Light wrap doesn't hide green or white fringes.
3. Do light direction and colour fit? If not, correct that first. It matters more.

## Steps

1. Match the subject to the background: `exposure`, `temperature`, black level (F62). This is most of the effect.
2. Match sharpness: blur the background slightly, or sharpen it less than the subject.
3. Soften the subject's edge a little with `feather` or the key's `soften`.
4. Manual wrap: put a copy of the background on the track above the subject, apply a wide `gaussian_blur`, and set `opacity` → `blend` to "Screen" with low strength.
5. Limit this copy to a thin band along the bright side of the subject with a mask: narrow, with a wide `feather`.
6. Add a contact shadow where the subject touches the ground: a dark, blurred ellipse with "Multiply".
7. Put the same light grain over everything, so both layers share one texture (F67).

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Width of the wrap | 0.5 to 1.5% of the frame width | 0.8 to 2% |
| `opacity` of the copy | 10 to 25 | 12 to 30 |
| `blurriness` at 1080 | 30 to 80 | 30 to 80 |
| Contact shadow `opacity` | 25 to 45 | 25 to 45 |

## What separates good from poor

- It appears only where the background is bright, never evenly all around. An even glow is a halo.
- It takes the background's colour.
- If the subject moves much, leave it out. A mask that slides off is worse than none.

## Check

`compare` with and without it. `look` at shoulders, hair and the point of contact with the ground at 4 moments. If you can point to the glow, halve it.

## Limits today

There is no light-wrap effect and no automatic cutout (F27). The manual version suits short, still shots. Say so before promising it.

## Done when

Brightness, colour and sharpness of subject and background agree, and no glow ring can be seen.

## Related skills

- [F16 Transparent assets and mattes](../f16-transparent-assets/SKILL.md)
- [F27 Cutting out a person or object](../f27-person-cutout/SKILL.md)
- [F62 Shot matching](../f62-shot-matching/SKILL.md)
- [F67 Banding and dithering](../f67-smooth-gradients/SKILL.md)
- [F70 Mask feather and edge choke](../f70-mask-edges/SKILL.md)
