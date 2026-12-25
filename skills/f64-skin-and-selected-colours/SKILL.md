---
name: f64-skin-and-selected-colours
description: "Change only one range of colour: protect skin, calm a green wall, deepen a sky, or correct a brand colour in footage. Use after the general correction."
---

# F64 · Skin tones and selected colours

## Goal

Skin looks healthy and true for each person, and the selection can't be seen.

## When to use it

- Skin turned orange, grey, green or magenta after a look.
- One colour distracts.
- Not to lighten, slim or "beautify" people. Skin keeps its own depth and texture.

## Look first

1. `look` at each person in the scene separately.
2. Check white balance first (F61). Most skin problems are a cast on the whole picture.
3. `measure_colour` with the `area` of the cheek or forehead gives `hueDegrees`. Natural skin is usually about 5 to 30, and near 5 only in cool light. From 340 to 3 it is too red, over 35 too yellow. Compare with a good shot of the same person if there is one.
4. What else has a skin-like colour? Wood, sand, brick and beige walls are often caught too.

## Steps

1. Add a second `lumetri` effect for this job, and turn on its selection with `lumetri.setSection`, `section` "hsl".
2. Pick the range: `hsl_hue`, `hsl_hue_range`, `hsl_sat_min`, `hsl_luma_min` and `hsl_luma_max`. For skin, start with hue 20 and a range of 25.
3. Make the selection visible with `hsl_show_mask`, `look`, and correct until mostly skin remains.
4. Soften it: `hsl_soft` and a little `hsl_blur`.
5. Turn the mask view off. Then change gently: `hsl_hue_shift`, `hsl_temp`, `hsl_tint`, `hsl_sat`. Measure the same `area` again and go on until its hue is well inside the natural range, about 10 to 20 after a red fault.
6. Wood or walls caught too: add a mask around the person on this effect (F55).
7. For a sky or a wall use the same way with its own hue: green about 120, blue about 210 to 230.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Skin `hsl_hue_shift` | Up to ±6 for taste, as much as the reading needs for a fault | Same |
| Skin `hsl_sat` | 90 to 110 | 92 to 112 |
| `hsl_soft` | 20 to 40 | 20 to 40 |
| `hsl_blur` | 5 to 20 | 5 to 20 |

## What separates good from poor

- Natural skin of all depths lies along the same hue direction, between red and yellow. Depth and strength differ from person to person.
- Lips and cheeks stay a little redder than the forehead. Flat skin looks like make-up.
- Two people with different skin need one shared light, not one shared skin tone.
- The selection doesn't flicker on noisy footage. Clean it first (F72).

## Check

`look` at the mask view and then at the picture, at three moments. `compare` before and after on every person. Turn your attention to hair edges and the neck: no border.

## Limits today

You choose the skin `area` yourself: colour tools don't find faces. Only `light_face` and `follow_face` do. `hsl_show_mask` must be off before export, so check it twice.

## Done when

Each person looks natural, the mask view is off, and no other object changed colour.

## Related skills

- [F55 Relighting with soft masks](../f55-relighting-masks/SKILL.md)
- [F61 White balance](../f61-white-balance/SKILL.md)
- [F62 Shot matching](../f62-shot-matching/SKILL.md)
- [F63 Colour density and saturation](../f63-colour-density/SKILL.md)
- [F72 Picture noise reduction](../f72-noise-reduction/SKILL.md)
