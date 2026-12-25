---
name: f72-noise-reduction
description: "Calm the grain of dark or cheap footage without turning faces to wax. Use on indoor, night and lifted footage before grading and sharpening."
---

# F72 · Picture noise reduction

## Goal

Noise no longer disturbs, and skin, hair and cloth keep their texture.

## When to use it

- Coloured dots or crawling grain in dark areas.
- Not on clean footage, and not because grain exists. A little is normal and even pleasant.

## Look first

1. `look` at a dark, plain area and at a face in the same shot, at 3 neighbouring moments.
2. Is the noise mainly coloured (red and blue dots) or only light and dark? Coloured noise is uglier and easier to remove.
3. Was the shot brightened a lot? Less brightening may solve half of it.

## Steps

1. Try `time_denoise` first, with `strength` 40 and `frames` 2. It compares each frame with its neighbours, so noise goes and still detail stays.
2. Work before colour looks and sharpening.
3. Apply `median` with a very small `radius`. It removes single dots, and it quickly removes fine detail too.
4. Limit it with a mask to the dark or plain areas: background yes, face no (F70). Or use it on a copy above with 30 to 60 `opacity`.
5. Coloured noise in shadows: take colour out of the darkest areas with `luma_vs_sat` (F63). Often this is enough.
6. Lower `blacks` slightly. Darker shadows hide noise at no cost.
7. Even it out: very light grain over the cleaned shot matches it to its neighbours (F67).
8. If the shot is still ugly, use it shorter, smaller (split screen) or replace it.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| `median` `radius` | 1 | 1 to 2 |
| Strength through `opacity` | 30 to 60 | 40 to 70 |
| Colour removed in shadows | 30 to 60% | 30 to 60% |
| `time_denoise` `strength` | 30 to 60 | 30 to 60 |

## What separates good from poor

- Eyelashes, beard and fabric are still there. If skin looks like plastic, go back by half.
- Noise is similar in all shots of a scene. One perfectly clean shot looks strange too.
- For uploads, moderate cleaning helps: compression turns noise into blocks.

## Check

`compare` on the face and on a dark wall. `look` at 3 neighbouring frames: cleaned areas don't pump or crawl. Check the finished file, because small previews hide noise.

## Limits today

`time_denoise` cleans what stands still best. In fast movement it holds back, and noise stays there. Four frames on each side make the export clearly slower.

## Done when

Noise doesn't pull the eye at normal size, faces have texture, and the shot fits its neighbours.

## Related skills

- [F54 Exposure and contrast](../f54-exposure-and-contrast/SKILL.md)
- [F59 Flicker removal](../f59-flicker/SKILL.md)
- [F63 Colour density and saturation](../f63-colour-density/SKILL.md)
- [F67 Banding and dithering](../f67-smooth-gradients/SKILL.md)
- [F70 Mask feather and edge choke](../f70-mask-edges/SKILL.md)
- [F73 Sharpening and midtone detail](../f73-sharpening/SKILL.md)
