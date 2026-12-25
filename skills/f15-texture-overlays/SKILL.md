---
name: f15-texture-overlays
description: "Lay grain, dust, paper, light leaks or a soft glow over clean footage or flat graphics. Use when graphics feel sterile, when stock and phone clips must feel related, or when the style calls for a tactile look."
---

# F15 · Texture overlays

## Goal

A touch of the physical world that supports the style and never fights the text.

## When to use it

- Flat graphics, collage explainers, nostalgic or documentary styles.
- Tying clips from different sources together.
- Not on clean product, medical or software videos, unless the brand asks for it.

## Look first

Check the materials for the person's own textures. `look` at the darkest and brightest shots, since a texture behaves differently on each. Note where text sits.

## Steps

1. Choose one texture idea for the video. Two at most, such as grain with a rare light leak.
2. A supplied texture file: place it on a track above the footage with recipe `place` and `onto` "V3", then set `opacity` → `blend`. Dark backgrounds with bright marks: "Screen". Bright paper with dark marks: "Multiply". Mid-grey grain: "Overlay".
3. Built-in grain: `film_grain` on an adjustment layer (F13), with `amount`, `size` and `color`. Use `noise` only for a digital look.
4. Built-in light leak: `light_leaks` with lower `intensity` and slow `speed`. Use it at a change of scene, not all the time.
5. Lower the layer's `opacity` until you barely see it, then look at the whole video.
6. Keep textures below captions and logos.
7. A short texture must loop without a jump. Repeat it and hide the join under a cut.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| `noise` `amount` | 1 to 3 | 1.5 to 4 |
| Paper `opacity` | 10 to 25 | 15 to 35 |
| Dust `opacity` | 10 to 30 | 15 to 40 |
| Light leak | 1 per chapter, 0.5 to 1.5 s | 1 or 2 in a reel, 0.3 to 0.8 s |
| `film_grain` `amount` | 10 to 30 | 15 to 40 |

## What separates good from poor

- Grain moves. A still pattern looks like a dirty screen.
- Texture size suits the format: grain made for 1080p looks like dust in 4K.
- Heavy grain costs quality after an app compresses the video. Dark, noisy shots turn to blocks.
- Texture never hides a fault. Fix exposure and colour first.

## Check

`compare` on a dark, a bright and a text frame. Text must be as easy to read as before. If you notice the texture first, halve it.

## Limits today

`film_grain` is a model of grain: strongest in the middle tones, different in every frame. It doesn't copy one certain film stock. For that, use a texture file with its rights noted (F96).

## Done when

The texture is subtle on every kind of shot, text is untouched, and its source is recorded.

## Related skills

- [F13 Adjustment layers](../f13-adjustment-layer/SKILL.md)
- [F57 Glow, mist and halation](../f57-glow-and-mist/SKILL.md)
- [F67 Banding and dithering](../f67-smooth-gradients/SKILL.md)
- [F68 Blend modes](../f68-blend-modes/SKILL.md)
- [F96 Licences, credits, AI labels and video details](../f96-rights-and-details/SKILL.md)
