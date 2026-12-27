---
name: f55-relighting-masks
description: "Brighten a face or calm a distracting area with a soft, invisible mask that can follow movement. Use after basic correction, on speech, products and busy frames."
---

# F55 · Relighting with soft masks

## Goal

The eye goes to the subject, and nobody could say why.

## When to use it

- A face is slightly darker than its surroundings, or a bright corner pulls attention.
- After exposure and shot matching are done.
- Not to repair bad exposure of the whole picture.

## Look first

`look` at the frame and ask: where does my eye go first? If it isn't the subject, find what pulls it. Check how far the subject moves during the shot.

## Steps

1. A face: recipe `light_face` {clip, percent}. It finds the main face, puts a soft oval of light on it as a separate effect, and moves it along. 100 percent is one stop brighter; start at 20 to 40. Then go to the check.
2. Anything else by hand: apply `lumetri` as a new, separate effect on the clip, so the basic correction stays untouched.
3. `masks.add` on that new effect: use its `effect` index, `shape` "ellipse", `center` and `size` around the face, larger than the head.
4. `masks.set`: large `feather`, and `opacity` below 100 for a softer result.
5. Raise `exposure` slightly. A touch of warmth is possible, no more.
6. For a distracting area do the opposite: lower `exposure` or `saturation` inside a mask there.
7. Darken everything except the subject: `masks.set` with `inverted` true.
8. Moving subject: `masks.track` with `wait` true, then `look` at 5 moments and correct (F26).

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Face `exposure` | 0.15 to 0.4 | 0.2 to 0.5 |
| Surroundings | −0.1 to −0.4 | −0.1 to −0.3 |
| Oval size | 1.5 to 2 times the head | 1.5 to 2 times |
| `feather` at 1080 | 120 to 300 px | 120 to 300 px |
| Masks in one shot | 1 or 2 | 1 |

## What separates good from poor

- Turn it off and on in your mind. If the difference is obvious, halve it.
- The mask follows the light that is there. Brightening the shadow side against the light looks odd.
- The oval doesn't brighten the wall around the head. A glow around a person looks like a saint's picture.
- The strength is equal in all shots of the scene.

## Check

`compare` at the first, middle and last frame. `look` for a visible edge on plain walls and for the face leaving the mask. Then find where your eye goes first now.

## Limits today

`light_face` takes the largest, steadiest face; it can't be told to use another one, and it finds none when people turn away. Other masks are placed with numbers, because there is no mask drawing in the player, and quick movements can lose their track.

## Done when

The subject wins attention, no edge can be seen, and the mask holds through the shot.

## Related skills

- [F26 Motion and surface tracking](../f26-tracking/SKILL.md)
- [F53 Light on the subject](../f53-light-on-the-subject/SKILL.md)
- [F54 Exposure and contrast](../f54-exposure-and-contrast/SKILL.md)
- [F56 Vignette](../f56-vignette/SKILL.md)
- [F64 Skin tones and selected colours](../f64-skin-and-selected-colours/SKILL.md)
- [F70 Mask feather and edge choke](../f70-mask-edges/SKILL.md)
- [F58 Haze and atmospheric depth](../f58-haze-and-depth/SKILL.md)
