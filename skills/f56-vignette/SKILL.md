---
name: f56-vignette
description: "Darken the edges softly to hold the eye on the subject. Use as a late, subtle step on interviews, portraits and atmospheric shots."
---

# F56 · Vignette

## Goal

The middle feels important, and no dark ring is visible.

## When to use it

- Bright or busy corners, a subject near the middle.
- Not on screen recordings, white backgrounds, product shots on white, or subjects near the edge.
- Not on top of a real lens vignette. Look first.

## Look first

`look` at the corners. `measure_colour` for the overall level. A dark shot loses detail in the corners quickly. Is there text near the edges?

## Steps

1. For one clip: `effects.apply` with `lumetri` and set `vignette_amount`, `vignette_midpoint`, `vignette_roundness` and `vignette_feather`.
2. For the whole video: use an adjustment layer (F13) below captions and logos, so white text isn't dimmed.
3. Set the feather first, wide. Then raise the amount until you just see it, and go back by a third.
4. Off-centre subject: a vignette always sits in the middle. Use a soft mask around the subject instead (F55).
5. In 9:16, make it rounder or wider, so the narrow sides don't turn dark next to the face.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| `vignette_amount` | −0.4 to −1 | −0.3 to −0.8 |
| `vignette_midpoint` | 40 to 60 | 50 to 70 |
| `vignette_feather` | 70 to 100 | 75 to 100 |
| Corners darker than the middle by | 5 to 15% | 5 to 12% |

## What separates good from poor

- It belongs to the mood. Bright, cheerful videos often need none.
- All shots of one scene get the same amount.
- Dark, smooth corners can show bands after upload. Add light grain (F67).
- White vignettes look like old wedding videos. Avoid them unless asked.

## Check

`compare` one frame. If the first word in your mind is "dark corners", it is too much. `look` at a shot with a plain wall: this is where rings show. Check that text near the edge keeps its brightness.

## Limits today

The shape stays centred on the frame. There is no way to attach it to a subject.

## Done when

The eye rests on the subject, no ring shows on plain walls, and text isn't dimmed.

## Related skills

- [F13 Adjustment layers](../f13-adjustment-layer/SKILL.md)
- [F54 Exposure and contrast](../f54-exposure-and-contrast/SKILL.md)
- [F55 Relighting with soft masks](../f55-relighting-masks/SKILL.md)
- [F67 Banding and dithering](../f67-smooth-gradients/SKILL.md)
