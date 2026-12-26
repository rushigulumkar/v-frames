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

1. Haze by real distance: recipe `haze` with `clip` and `percent`. What is as near as the person stays clear. The first look at a clip takes about ten times its length, so trim first.
2. Then adjust `depth_haze`: `start` is how far stays clear (50 to 70 when people in the middle turn grey), `color` comes from the light in the picture, `drift` makes slow patches.
3. Layered scenes (F28): this works really well. Make the far layers paler with `lumetri`: raise `blacks`, lower `contrast` and `saturation`, and cool `temperature`.
4. Flat shot with a clear horizon: put a pale, soft gradient above the footage with `opacity` → `blend` "Screen", strongest at the horizon and fading towards the camera. Use a mask with a wide `feather`.
5. Supplied fog footage on black: place it above and blend with "Screen" at low `opacity`.
6. Take the haze's colour from the sky or the light in the picture, never pure white.
7. Moving camera: the gradient must move with the horizon. If it can't, keep the effect to shots that stand still.
8. People in front must stay clear. Mask them, or choose another shot.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Haze `opacity` | 8 to 25 | 8 to 20 |
| `contrast` of far layers | −15 to −35 | −15 to −30 |
| `temperature` of far layers | −5 to −15 | −5 to −15 |
| Speed of moving fog | Very slow | Slow |
| `percent` of `haze` | 10 to 25 | 10 to 20 |

## What separates good from poor

- Haze is densest far away, near the ground, and around light.
- Near things keep full black. That is what creates depth.
- An even grey veil isn't haze. It is only a loss of contrast.

## Check

`compare` with the original. `look` at the outlines of people and roofs for a halo. `measure_colour`: black near the camera is unchanged.

## Limits today

Distance is estimated from the picture, not measured. Fine things such as branches and cables get a soft edge, and an estimate can flicker in fast shots. Look at the shot moving.

## Done when

Far and near are clearly separated, no halo surrounds people, and nobody was promised a real depth effect.

## Related skills

- [F16 Transparent assets and mattes](../f16-transparent-assets/SKILL.md)
- [F28 Parallax and depth layers](../f28-depth-layers/SKILL.md)
- [F54 Exposure and contrast](../f54-exposure-and-contrast/SKILL.md)
- [F67 Banding and dithering](../f67-smooth-gradients/SKILL.md)
- [F68 Blend modes](../f68-blend-modes/SKILL.md)
