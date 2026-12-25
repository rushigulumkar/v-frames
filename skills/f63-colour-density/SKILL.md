---
name: f63-colour-density
description: "Make colours rich and deep instead of loud. Use when footage looks pale after conversion, or when raising saturation makes it look cheap."
---

# F63 · Colour density and saturation

## Goal

Colours have weight, like dye in glass, and nothing glows like plastic.

## When to use it

- A film-like look, product colours, landscapes, food.
- After exposure, white balance and matching.
- Not on graphics and logos: their colours are fixed.

## Look first

`measure_colour` for clipped single colours, and `look` at the strongest colour in the frame, usually red, blue or neon green. It will break first.

## Steps

1. Quick way: `film_density` with `amount`. Strong colours get darker instead of brighter, and `protect` keeps skin as it is. Go on below only for finer control.
2. Begin with `vibrance` in `lumetri`. It raises weak colours more than strong ones, and is kinder to skin than `saturation`.
3. For density, make colours darker as they get stronger: lower the brightness of the strong colours with `hue_vs_luma`, for example blue and green slightly darker.
4. Reduce the strongest colours a little with `sat_vs_sat`, so they don't clip.
5. Take colour out of the very dark and very bright parts with `luma_vs_sat`. Neutral blacks and whites make the middle look richer.
6. Protect skin: check the face after each step. If it turns orange, use `hsl` selection (F64) and go back a little.
7. Judge the whole scene, not one pretty frame.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| `vibrance` | 5 to 20 | 8 to 25 |
| `saturation` | 95 to 110 | 98 to 115 |
| Darkening of strong colours | 5 to 15% | 5 to 12% |
| Colour in black and white areas | Reduce by 20 to 50% | Reduce by 20 to 40% |
| `film_density` `amount` | 15 to 40 | 20 to 50 |

## What separates good from poor

- One or two rich colours and calm surroundings look expensive. Everything strong looks like a toy shop.
- Detail stays inside coloured cloth and petals. A flat red patch means clipping.
- Apps compress strong red and blue badly. Hold them back in vertical videos.
- Compare with real memory: grass and skin are the viewer's reference.

## Check

`measure_colour`: no single colour clipped. `compare` on skin, sky and the strongest colour. `look` at it small, like in a feed.

## Limits today

`film_density` treats all colours alike. For one colour, use the curves above; they are written as points, so change them in small steps and look every time.

## Done when

Colours look deep, detail remains in the strongest one, skin is unchanged, and nothing clips.

## Related skills

- [F54 Exposure and contrast](../f54-exposure-and-contrast/SKILL.md)
- [F61 White balance](../f61-white-balance/SKILL.md)
- [F64 Skin tones and selected colours](../f64-skin-and-selected-colours/SKILL.md)
- [F65 Colour harmony and split toning](../f65-colour-harmony/SKILL.md)
- [F91 Colour detail and bit depth](../f91-chroma-and-bit-depth/SKILL.md)
