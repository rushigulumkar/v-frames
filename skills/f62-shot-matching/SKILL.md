---
name: f62-shot-matching
description: "Make neighbouring shots agree in brightness, contrast and colour. Use for several cameras, retakes, stock clips and any scene where the cut is visible because the picture changes."
---

# F62 · Shot matching

## Goal

Shots from one moment look like one moment.

## When to use it

- Every scene with more than one camera, day or source.
- Not between different places or times, where a difference is right.

## Look first

1. Choose the best and most typical shot of the scene as the reference. Save its time with `remember`.
2. `measure_colour` for the reference and for each shot to match.
3. `look` at both frames side by side: brightness of the face, black, white, colour of the wall, strength of colour.

## Steps

1. Convert and correct the reference first (F54, F60, F61).
2. Fast start: `lumetri.applyMatch` with the `clip` and the reference's time as `referenceTime`. It is a suggestion, not a result.
3. Correct by hand in this order: `exposure`, `blacks`, `whites`, `contrast`, `temperature`, `tint`, `saturation`. One value at a time.
4. Compare like with like: face with face, the same wall with the same wall. A dark jacket in one shot makes the average misleading.
5. Match sharpness and noise when it shows: a little less sharpening on the sharper clip is safer than more on the soft one.
6. Look at the whole scene in order, then add the shared look on one adjustment layer (F13).

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Difference in face brightness | Under 3% | Under 5% |
| Difference in black level | Under 2% | Under 3% |
| Red against blue difference | Under 3% | Under 4% |
| Rounds of correction | Up to 3 | Up to 2 |

## What separates good from poor

- Match to the best shot, not to the average of all.
- Skin comes first, then large surfaces, then details.
- A shot against a window will never equal one with the light behind the camera. Make them related, not identical.
- After changing one shot in the middle, check both of its cuts again.

## Check

`look` at the last frame of one clip and the first of the next, for each cut in the scene. Repeat `measure_colour` and list the differences. If you had to guess, would you say it is the same room?

## Limits today

The automatic match looks at the whole picture and can be fooled by different content. There is no report over all cuts at once, so you go through them one by one.

## Done when

Differences at each cut inside a scene are under the values, and faces look alike.

## Related skills

- [F13 Adjustment layers](../f13-adjustment-layer/SKILL.md)
- [F54 Exposure and contrast](../f54-exposure-and-contrast/SKILL.md)
- [F60 Colour spaces and log footage](../f60-colour-conversion/SKILL.md)
- [F61 White balance](../f61-white-balance/SKILL.md)
- [F64 Skin tones and selected colours](../f64-skin-and-selected-colours/SKILL.md)
- [F66 Reading colour measurements](../f66-scopes/SKILL.md)
