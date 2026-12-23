---
name: f73-sharpening
description: "Add clarity to eyes, products and text without bright outlines. Use late, on slightly soft or enlarged footage, and before heavy upload compression."
---

# F73 · Sharpening and midtone detail

## Goal

The important detail is easier to see, and nobody sees the sharpening.

## When to use it

- Slightly soft lenses, footage enlarged by 10 to 25%, 1080p clips in a 4K video.
- Not on out-of-focus shots. They only get harder edges.
- Not on phone footage that is already sharpened: look for thin white lines around dark edges.

## Look first

`look` at eyes, hair and an edge against a bright background. Is there already a white line? Then don't sharpen. Compare with the sharpest shot of the video. That is your target, not more.

## Steps

1. Do it after noise reduction, colour and enlarging.
2. Fine detail: `unsharp_mask` with a small `radius`, moderate `amount` and a `threshold` that leaves plain areas and skin alone.
3. Clarity in the middle tones: `unsharp_mask` with a large `radius` and a very small `amount`. Good for products and buildings, unkind to faces.
4. Only the eyes or the product: add a mask to the effect with a soft edge (F55).
5. Whole video: put it on an adjustment layer below text and logos.
6. The simple alternative is `sharpen` in `lumetri`, in small amounts.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Fine: `amount` | 30 to 70 | 40 to 90 |
| Fine: `radius` at 1080 | 0.6 to 1.2 | 0.6 to 1.2 |
| `threshold` | 2 to 5 | 2 to 5 |
| Clarity: `amount` and `radius` | 8 to 20, radius 20 to 50 | 10 to 25, radius 20 to 50 |

At 4K, double the radius.

## What separates good from poor

- Skin pores aren't the subject. Protect faces with the threshold or a mask.
- No white line around heads and roofs.
- Soft and sharp shots become more alike, not less.
- Text and graphics made here are already sharp. Leave them out.

## Check

`compare` on eyes, on a hard edge against the sky, and on a noisy dark area. Then check a frame of the finished file: compression can make edges harsher.

## Limits today

`look` pictures are smaller than the video, so fine sharpening is hard to judge there. Ask the person to view one frame at full size.

## Done when

Eyes or product read clearly, there are no bright outlines, and noise wasn't raised.

## Related skills

- [F01 Shot size and framing](../f01-shot-size/SKILL.md)
- [F55 Relighting with soft masks](../f55-relighting-masks/SKILL.md)
- [F62 Shot matching](../f62-shot-matching/SKILL.md)
- [F72 Picture noise reduction](../f72-noise-reduction/SKILL.md)
- [F88 Resolution, ratio and frame rate](../f88-size-and-frame-rate/SKILL.md)
