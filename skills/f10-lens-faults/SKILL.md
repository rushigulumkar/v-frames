---
name: f10-lens-faults
description: "Correct bent lines, coloured fringes and leaning verticals, or choose around them. Use for buildings, products, screens, action-camera clips and fast phone pans."
---

# F10 · Lens and rolling-shutter faults

## Goal

Straight things look straight and edges are clean, without a visible repair.

## When to use it

- Walls, shelves, tables or screens curve.
- Purple or green edges show around windows or branches.
- Upright lines lean during fast pans.
- Not on faces alone, where slight bending is rarely noticed.

## Look first

`look` at frames with a straight line near an edge, and at the fastest part of every pan. Write down which fault it is. Each one has a different answer.

## Steps

1. Bent lines: apply `lens_distortion` and move `curvature` a few points at a time, checking the same line each time. Negative straightens lines that bulge outward, positive those that bend inward. Use `h_decentering` or `v_decentering` only when the bend isn't centred. A positive value leaves empty corners: enlarge with `motion` → `scale` to hide them.
2. A screen or sign filmed at an angle: `corner_pin` can square it up. Set `upper_left`, `upper_right`, `lower_left` and `lower_right` in small steps.
3. Coloured fringes that grow towards the corners: `fringe_repair`, with `red` and `blue` in steps of half a pixel until the edges are clean. A colour that sits too far out needs a positive value, one that sits too far in a negative one. For purple edges round bright things, raise `purple`. If one colour is left, use `lumetri`: turn the `hsl` section on with `lumetri.setSection`, pick the purple with `hsl_hue` and `hsl_hue_range`, check it with `hsl_show_mask`, then lower `hsl_sat`. Turn the mask view off again.
4. Leaning lines in a pan: `rolling_shutter`, with `readout` near 50 for phones. If the lean gets worse, use the negative value. If it still shows, use the slow part of the pan, cut away before the fast part, or hide it in a whip transition (F48).
5. Correct one clip, look, then use the same values on the other clips from that camera.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Action camera | `curvature` −15 to −30 | −10 to −25 |
| Phone ultra-wide | −5 to −15 | −5 to −10 |
| Fringe colour strength | `hsl_sat` 20 to 50 | 20 to 50 |
| `readout` | 30 to 70 | 30 to 70 |
| `red` and `blue` | −4 to 4 px | −4 to 4 px |

If the fault gets worse, use the opposite sign.

## What separates good from poor

- Correct before grading and before adding graphics that must line up.
- Check what else has the fringe's colour. A purple shirt must not turn grey.
- For screen recordings, use the original recording instead of a filmed screen.

## Check

`compare` on a frame with a straight line. `look` at all four corners. Hold an imaginary ruler along the line: does it bend anywhere?

## Limits today

There are no lens profiles, so every value is found by eye. `rolling_shutter` straightens lines that lean in a sideways pan; it can't repair wobble from vibration.

## Done when

The fault is gone or hidden at normal size, no corner is empty, and other colours are untouched.

## Related skills

- [F02 Lens and distance look](../f02-lens-look/SKILL.md)
- [F09 Stabilise shaky footage](../f09-stabilise/SKILL.md)
- [F26 Motion and surface tracking](../f26-tracking/SKILL.md)
- [F48 Whip-pan transitions](../f48-whip-transitions/SKILL.md)
- [F64 Skin tones and selected colours](../f64-skin-and-selected-colours/SKILL.md)
