---
name: f39-text-backing
description: "Keep text readable on busy or bright footage with a pill, a card, a gradient, an outline or a shadow. Use whenever text sits on moving pictures."
---

# F39 · Backing pills, glass cards and shadows

## Goal

The text is readable on its worst frame, with the least possible covering of the picture.

## When to use it

- Bright, detailed or changing backgrounds.
- Not where the footage is already calm and dark. Extra boxes look heavy.

## Look first

Find the worst frame, not the average one. `look` at 4 to 8 moments while the text is visible and pick the one with the most similar brightness or detail behind the letters. Judge everything on that frame.

## Steps

Try the lightest help first and stop as soon as the worst frame works:
1. Move the text to a calmer place.
2. A soft shadow: `drop_shadow` on the text clip, or the text's own `shadow` with `graphics.set`.
3. A dark outline: `stroke` and `stroke_width`.
4. A soft dark gradient behind the lower or upper part of the picture: a black to clear picture, or a dark rectangle with a feathered mask at 30 to 50% `opacity`.
5. A pill: a rounded rectangle layer behind the text, joined with `graphics.pin`, so it follows the text size.
6. A frosted card: recipe `glass_card` with `area`, `text`, `start` and `seconds`. It blurs what is behind and adds a thin light edge.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Contrast, small text | 4.5 to 1 or more | 4.5 to 1 or more |
| Contrast, large text | 3 to 1 or more | 4.5 to 1 if it moves |
| Dark pill `opacity` | 60 to 80 | 65 to 85 |
| Space inside a pill | 0.5 of the text height at the sides, 0.3 above | Same |
| Shadow | `opacity` 40 to 60, soft | 50 to 70 |

## What separates good from poor

- One backing style in the whole video.
- Corners, padding and margins are equal on all cards.
- White glass on a white shirt disappears. Use a dark card there.
- Hard black shadows look dated. Large, soft and light works better.
- A card in front of a face hides the best part of the shot.

## Check

`look` at the worst frame again. Estimate contrast from the text colour and the lightest or darkest area behind it, helped by `measure_colour`. Check that the backing covers the longest line.

## Limits today

There is no automatic contrast reading for text on moving footage. `measure_colour` describes the whole frame, so your eyes decide.

## Done when

The worst frame is clearly readable, the backing style is the same everywhere, and nothing important is hidden.

## Related skills

- [F30 Kinetic typography](../f30-moving-text/SKILL.md)
- [F36 Captions and subtitles](../f36-captions/SKILL.md)
- [F37 Lower thirds](../f37-name-banners/SKILL.md)
- [F43 Safe areas](../f43-safe-areas/SKILL.md)
- [F91 Colour detail and bit depth](../f91-chroma-and-bit-depth/SKILL.md)
