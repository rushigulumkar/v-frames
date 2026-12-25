---
name: f60-colour-conversion
description: "Turn flat log or HDR footage into normal colours once, in the right order. Use when clips look grey and washed out, or when phones and cameras are mixed."
---

# F60 · Colour spaces and log footage

## Goal

Every clip starts from a correct, normal picture before anybody makes it beautiful.

## When to use it

- Flat, pale footage from a camera's log setting.
- HDR phone clips that look too bright or washed out next to others.
- Not for normal footage that is only underexposed.

## Look first

1. `look` at each source. Log looks grey, with low contrast and no real black.
2. `study_material` and the file name may tell the camera. Ask the person which setting was used: S-Log3, V-Log, C-Log, D-Log, HLG. Guessing gives wrong colours.
3. `measure_colour`: log footage uses only the middle of the scale.

## Steps

1. Set the video's own colour space first. For the web it is normal BT.709: `sequence.settings` with `workingSpace` "rec709".
2. If the engine knows the source's colour space, tell it with `clip.interpretFootage` and `colorSpace`. Then no LUT is needed.
3. Otherwise use the camera maker's conversion LUT: recipe `lut` with the clips and its `name` (F18).
4. Never do both. Two conversions give crushed, neon pictures.
5. HDR clips in a normal video: turn on `autoToneMap` in `sequence.settings` and compare faces.
6. Correct exposure and white balance after the conversion (F54, F61). If the light part is already clipped after it, lower `exposure` and check whether detail returns.
7. Save the result with `remember`: "Camera A: S-Log3, converted with the LUT, done".

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Delivery colour space | BT.709 | BT.709 |
| Conversion strength | 100% | 100% |
| Number of conversions per clip | Exactly 1 | Exactly 1 |

## What separates good from poor

- Conversion is a technical step, not a look. The result should look plain and correct.
- The order is fixed: convert, correct, match, look.
- Screen recordings, graphics and stock clips are normally BT.709 already.

## Check

After conversion `look` at skin, sky and something white. `measure_colour`: real blacks and whites, no large clipped area. Give it the `area` of something white or grey: red, green and blue are nearly equal there. Go through all sources in `get_project`: each one is known or converted.

## Limits today

v-frames doesn't recognise log footage by itself, and it has no maker's LUTs. The person supplies the setting or the .cube file.

## Done when

Every clip has a known colour space, is converted at most once, and looks normal before any look is added.

## Related skills

- [F18 LUTs and reusable looks](../f18-luts-and-templates/SKILL.md)
- [F54 Exposure and contrast](../f54-exposure-and-contrast/SKILL.md)
- [F61 White balance](../f61-white-balance/SKILL.md)
- [F62 Shot matching](../f62-shot-matching/SKILL.md)
- [F92 Colour tags and brightness shift](../f92-colour-tags/SKILL.md)
