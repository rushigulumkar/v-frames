---
name: f61-white-balance
description: "Remove colour casts so whites are neutral and skin looks natural. Use on every scene, and first of all under mixed or indoor light."
---

# F61 · White balance

## Goal

White things look white, skin looks alive, and the mood of the place stays.

## When to use it

- Orange indoor footage, blue shade, green office light.
- Clips from two cameras in the same place.
- Not on a sunset, candles or coloured stage light, where the colour is the story.
- People say: too orange, too blue, wrong colours.

## Look first

1. Find something that should be neutral: paper, a white shirt, a grey wall, teeth, the white of an eye.
2. `measure_colour` with the `area` of that thing: more red than blue is warm, more green than red and blue is green. The reading of the whole frame can mislead: a blue shirt hides an orange cast.
3. `look` at the skin. In mixed light, one side can be warm and the other cool.

## Steps

1. Convert log footage first (F60), and set the exposure roughly (F54).
2. Recipe `white_balance` with the `clips`, the `second` and the `area` of the neutral thing. It works out temperature and tint, also for a very strong cast, and gives all these clips the same correction. Choose a spot that is not burnt out, and in the same light as the face.
3. Nothing neutral in the picture, or a little warmth to put back: set `temperature` (negative is cooler) and `tint` (negative is greener) in `lumetri` by hand, in steps of 3 to 5.
4. Look at skin, not only at the white object. If white is perfect and the face looks ill, trust the face.
5. Mixed light: correct for the face. Treat the other area with a mask (F55), or leave it as background colour.
6. Use the same correction on all clips from the same camera, place and time.
7. For a deliberate mood, make it neutral first and add the mood later on purpose (F65).

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Correction by hand | Up to ±15 `temperature`, ±8 `tint` | Same |
| Red, green and blue on a neutral thing | Within 3% of each other | Within 4% |
| Warmth left for a friendly face | 2 to 5 | 2 to 6 |

## What separates good from poor

- Many people prefer skin slightly warm. Perfect grey can look cold.
- All skin tones follow the same hue direction. Only depth and strength differ.
- Changes during a shot, when a camera corrects itself, need keyframes or a cut.
- Brand colours and food show mistakes first.

## Check

`compare` on a frame with skin and something neutral. `measure_colour` on the neutral `area` again, and on a second neutral thing elsewhere: both within the values. Then `look` at the clips before and after it: does the colour jump at the cut?

## Limits today

v-frames can't tell by itself what should be white. You choose the spot, so `look` first. A burnt-out spot has lost its colour and is refused.

## Done when

Neutral things are neutral within the values, skin is natural, and neighbouring clips agree.

## Related skills

- [F54 Exposure and contrast](../f54-exposure-and-contrast/SKILL.md)
- [F55 Relighting with soft masks](../f55-relighting-masks/SKILL.md)
- [F60 Colour spaces and log footage](../f60-colour-conversion/SKILL.md)
- [F62 Shot matching](../f62-shot-matching/SKILL.md)
- [F64 Skin tones and selected colours](../f64-skin-and-selected-colours/SKILL.md)
- [F66 Reading colour measurements](../f66-scopes/SKILL.md)
