---
name: f13-adjustment-layer
description: "Put one effect layer over many clips, for a shared look, a flash, a shake or grain. Use when the same change is needed on everything, or for a fixed range of time."
---

# F13 · Adjustment layers

## Goal

One change in one place controls the look of everything beneath it.

## When to use it

- A final look, light grain or slight sharpening over the whole video.
- A flash or a shake at one moment across all layers.
- Not for correcting single shots. Fix each clip first (F61, F62), then add the shared look.

## Look first

`get_project` for the order of the tracks. Decide what must stay untouched. Captions, logos and brand colours usually must.

## Steps

1. Use recipe `adjustment_layer`. It covers the whole video from the top.
2. For a shorter range, trim it with `timeline.trim` on both edges.
3. If captions or logos must keep their colours, move it below them with `timeline.move` to a lower video track. Make a free track first with `sequence.addTracks` if needed.
4. `effects.apply` the effect to the layer, then set values with `effects.setParam`.
5. Control the strength with the layer's `opacity`: 100 is the full effect, 50 is half.
6. Rename it by purpose with `clip.rename`, such as "Look: warm" or "Hit 12.4 s".
7. Keep one job per layer. Grain, look and flash on three layers can be judged and removed one by one.

## Starting values

| Job | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Shared look | `opacity` 40 to 70 | 50 to 80 |
| White flash on a beat | Rare, 3 to 5 frames | 2 to 4 frames |
| Grain (`noise`) | 1 to 3 | 1 to 3 |
| Layers in use | 1 or 2 | 1 or 2 |

## What separates good from poor

- Clips are matched before the shared look. The same look on unmatched clips makes the difference larger.
- Order matters: what is above the layer isn't changed.
- A layer that ends one frame early leaves a visible jump. Check the last frame.
- Many heavy effects over the full length slow the preview and the export.

## Check

`look` at a frame just before, inside and just after the layer's range. `measure_colour` to be sure the look hasn't pushed blacks or whites into clipping. Check that brand colours on graphics are unchanged.

## Limits today

The recipe always starts with the full length and on top. Placement and trimming are your next step.

## Done when

The layer covers exactly the intended clips and times, has one named job, and leaves captions and logos as intended.

## Related skills

- [F15 Texture overlays](../f15-texture-overlays/SKILL.md)
- [F18 LUTs and reusable looks](../f18-luts-and-templates/SKILL.md)
- [F54 Exposure and contrast](../f54-exposure-and-contrast/SKILL.md)
- [F67 Banding and dithering](../f67-smooth-gradients/SKILL.md)
- [F94 Track order, markers and names](../f94-track-order/SKILL.md)
