---
name: f58-haze-and-depth
description: "Add light mist that separates near from far, or decide on an honest substitute. Use for landscapes, buildings, moody scenes and layered graphics."
---

# F58 · Haze and atmospheric depth

## Goal

Distance can be felt: far things are paler, softer and cooler than near things.

## When to use it

- Wide views, architecture, forests, streets at dawn, scenes made of layers.
- Not in small rooms with one speaker, and not where the haze would change facts, such as air quality or a property advert.

## Look first

`look` at the shot and sort it into near, middle and far. Is there a clear border, such as a horizon or a roof line? Does anything near cross that border? Does the camera move?

## Steps

1. Layered scenes (F28): this works really well. Make the far layers paler with `lumetri`: raise `blacks`, lower `contrast` and `saturation`, and cool `temperature`.
2. Flat shot with a clear horizon: put a pale, soft gradient above the footage with `opacity` → `blend` "Screen", strongest at the horizon and fading towards the camera. Use a mask with a wide `feather`.
3. Supplied fog footage on black: place it above and blend with "Screen" at low `opacity`.
4. Take the haze's colour from the sky or the light in the picture, never pure white.
5. Moving camera: the gradient must move with the horizon. If it can't, keep the effect to shots that stand still.
6. People in front must stay clear. Mask them, or choose another shot.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Haze `opacity` | 8 to 25 | 8 to 20 |
| `contrast` of far layers | −15 to −35 | −15 to −30 |
| `temperature` of far layers | −5 to −15 | −5 to −15 |
| Speed of moving fog | Very slow | Slow |

## What separates good from poor

- Haze is densest far away, near the ground, and around light.
- Near things keep full black. That is what creates depth.
- An even grey veil isn't haze. It is only a loss of contrast.

## Check

`compare` with the original. `look` at the outlines of people and roofs for a halo. `measure_colour`: black near the camera is unchanged.

## Limits today

v-frames can't read depth from footage, so there is no true haze by distance. Offer the layer or gradient version, and say what it can't do.

## Done when

Far and near are clearly separated, no halo surrounds people, and nobody was promised a real depth effect.

## Related skills

- [F16 Transparent assets and mattes](../f16-transparent-assets/SKILL.md)
- [F28 Parallax and depth layers](../f28-depth-layers/SKILL.md)
- [F54 Exposure and contrast](../f54-exposure-and-contrast/SKILL.md)
- [F67 Banding and dithering](../f67-smooth-gradients/SKILL.md)
- [F68 Blend modes](../f68-blend-modes/SKILL.md)
