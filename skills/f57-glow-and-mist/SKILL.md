---
name: f57-glow-and-mist
description: "Add a soft shine around bright areas for warmth, dream or film character. Use on lamps, windows, night scenes and nostalgic styles."
---

# F57 · Glow, mist and halation

## Goal

Highlights breathe a little, while faces stay clear and text stays sharp.

## When to use it

- Practical lamps, sunsets, neon, memories, beauty shots.
- Not on interviews with a bright white background, documents, screens or already hazy footage.

## Look first

`measure_colour` for clipped highlights, and `look` at where the bright areas are. The glow will come from exactly there: a white shirt will shine too.

## Steps

1. Apply `wonder_glow` to the clip and set a high `threshold`, so only real lights glow.
2. Set `radius` wide and `intensity` low. Mode "Screen" is softer than "Add".
3. Mist look: lower the threshold a little, reduce the intensity, and lift `blacks` slightly in `lumetri`.
4. Halation look: turn on `use_color` and choose a red-orange, such as #ff5a28, with a small radius and low intensity. This imitates the red edge of film. It isn't an exact copy.
5. Keep captions and logos above the effect.
6. If the white shirt glows, use a mask on the effect to keep it off the person.
7. Rays from a window: `volumetric_rays` with a `center` at the light. Use it once, not everywhere.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| `threshold` | 70 to 85 | 70 to 85 |
| `intensity` | 10 to 35 | 15 to 45 |
| `radius` | 2 to 4% of the short side | 2 to 4% |
| Halation `intensity` | 8 to 20 | 8 to 25 |

## What separates good from poor

- Lights look brighter, not the whole picture foggy.
- Blacks stay black, unless mist is the wish.
- Eyes and skin keep their detail.
- The effect belongs to a scene or a look, and doesn't switch on for single shots.

## Check

`compare` a frame with a lamp and a face. `measure_colour`: clipped area hardly larger than before. `look` at any text on screen.

## Limits today

There is no real film halation. The coloured glow is an approximation. Heavy glow makes the export slower.

## Done when

Only real highlights shine, faces and text are clear, and the amount is equal through the scene.

## Related skills

- [F13 Adjustment layers](../f13-adjustment-layer/SKILL.md)
- [F15 Texture overlays](../f15-texture-overlays/SKILL.md)
- [F54 Exposure and contrast](../f54-exposure-and-contrast/SKILL.md)
- [F68 Blend modes](../f68-blend-modes/SKILL.md)
- [F70 Mask feather and edge choke](../f70-mask-edges/SKILL.md)
