---
name: f68-blend-modes
description: "Choose how an upper layer mixes with the picture below, such as Screen, Multiply or Overlay. Use for light effects on black, paper textures, shadows, glows and grain."
---

# F68 · Blend modes

## Goal

The layer becomes part of the picture instead of lying on top of it.

## When to use it

- An effect clip has a black background (sparks, smoke, light leaks): Screen or Add.
- A drawing, shadow or paper has a white background: Multiply.
- A mid-grey texture should add contrast: Overlay or Soft Light.
- Not for a real transparent file. That needs "Normal" (F16).

## Look first

`look` at the layer alone. Is its background really pure black or white? If it is dark grey, "Screen" leaves a visible box. Then look at the darkest and the brightest shot below it.

## Steps

1. Put the layer on a track above the footage.
2. Set `effects.setParam` with `effect` "opacity", `param` "blend" and the name as `value`: "Screen", "Multiply", "Overlay", "Linear Dodge (Add)".
3. Background isn't pure: lower its `blacks` in `lumetri` until it is black, or raise `whites` for Multiply.
4. Set the strength with `opacity`. Start at 50.
5. Colour the layer to fit the scene: a light leak in the colour of the real light.
6. Keep text and logos above it with "Normal".

## Starting values

| Layer | Mode | Long-form | Short-form |
|---|---|---|---|
| Light leak, sparks | Screen | 30 to 60 | 40 to 80 |
| Strong flash | Linear Dodge (Add) | 40 to 70 | 50 to 90 |
| Paper, ink, shadow | Multiply | 20 to 50 | 30 to 60 |
| Grain, dust texture | Overlay | 8 to 25 | 10 to 35 |

Numbers are `opacity`.

## What separates good from poor

- Screen can't darken and Multiply can't brighten. If nothing happens, the mode is wrong for that background.
- On white footage, Screen disappears. On black footage, Multiply disappears. Test both ends.
- Add clips quickly. Watch the highlights.
- Every extra blended layer costs speed. Two or three are enough.

## Check

`look` at the layer's edges for a visible box. `measure_colour` for new clipping. Compare the player with a frame of the exported file: they must agree.

## Limits today

v-frames has the standard modes but no advice about which one fits. Your test on the darkest and brightest shot decides.

## Done when

No box or edge is visible on any shot below, highlights aren't clipped, and the strength fits the style.

## Related skills

- [F13 Adjustment layers](../f13-adjustment-layer/SKILL.md)
- [F15 Texture overlays](../f15-texture-overlays/SKILL.md)
- [F16 Transparent assets and mattes](../f16-transparent-assets/SKILL.md)
- [F57 Glow, mist and halation](../f57-glow-and-mist/SKILL.md)
- [F66 Reading colour measurements](../f66-scopes/SKILL.md)
