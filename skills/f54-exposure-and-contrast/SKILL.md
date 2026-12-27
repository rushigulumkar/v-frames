---
name: f54-exposure-and-contrast
description: "Set brightness, shadows, midtones, highlights and contrast so the picture is clear without lost detail. Use as the first colour step on every clip."
---

# F54 · Exposure and contrast

## Goal

Clear faces, real blacks, clean whites, and detail in both.

## When to use it

- On all footage, before white balance is final and before any look.
- Not on finished graphics, logos or well-made screen recordings.
- People say: too dark, too bright, looks grey, can't see my face.

## Look first

1. `measure_colour` at 2 or 3 moments. Note the darkest and brightest levels, the average and any clipping.
2. `look` at the face or the main subject. Numbers describe the whole frame, not the subject.
3. Is it log or HDR footage? Then convert it first (F60).

## Steps

1. `effects.apply` with `lumetri`, then `effects.setParam` in this order:
2. `exposure` until the subject is right. Ignore the background for now.
3. `highlights` and `whites` down if a window or sky is too bright, `shadows` and `blacks` for the dark end.
4. `contrast` last, in small steps. For more control, build a gentle S shape with `curve_luma`, or use `wheel_shadows_l`, `wheel_midtones_l` and `wheel_highlights_l` for the three ranges.
5. Clipped white has no detail to bring back. Lowering it gives flat grey, so leave a small, bright window alone.
6. Make one clip in the scene right. Then match its neighbours to it (F62).

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Darkest real black | 2 to 5% | 2 to 5% |
| Face, light skin | 55 to 70% | 60 to 75% |
| Face, medium skin | 40 to 58% | 45 to 62% |
| Face, dark skin | 25 to 45% | 30 to 50% |
| Bright whites with detail | 85 to 95% | 88 to 96% |
| One `exposure` step | 0.1 to 0.3 | 0.1 to 0.3 |

These are places on a 0 to 100% brightness scale, as starting points for normal scenes. Night should look like night.

## What separates good from poor

- Judge the face first, the scene second, the scope third.
- Phones are watched in daylight, so vertical videos can be slightly brighter. Slightly.
- Stronger contrast also makes colours stronger. Check saturation again afterwards.
- Changes of more than about 1.5 stops bring out noise and blocks.

## Check

`measure_colour` again: no new clipping at either end. `compare` on the face and on the brightest part. `look` at the start and end of clips where the light changes.

## Limits today

The reading covers the whole frame. There is no separate reading for a face, so your eyes must place it.

## Done when

The subject is clear, blacks and whites keep detail where the source had it, and nothing new is clipped.

## Related skills

- [F53 Light on the subject](../f53-light-on-the-subject/SKILL.md)
- [F60 Colour spaces and log footage](../f60-colour-conversion/SKILL.md)
- [F61 White balance](../f61-white-balance/SKILL.md)
- [F62 Shot matching](../f62-shot-matching/SKILL.md)
- [F66 Reading colour measurements](../f66-scopes/SKILL.md)
