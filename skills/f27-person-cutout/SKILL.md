---
name: f27-person-cutout
description: "Separate a subject from its background, so text or a new background can sit behind it. Use for headlines behind a speaker, thumbnails and hero shots, and to decide when not to try."
---

# F27 · Cutting out a person or object

## Goal

Convincing depth between the subject and what is behind, without a shimmering edge.

## When to use it

- A hook with a large headline partly hidden by the speaker.
- A short, important shot with a still subject and clear edges.
- Footage in front of a green or blue screen.
- Not for loose hair in wind, fast hands, or long shots. Use the honest replacements below.
- People say: remove the background behind me, change my background, no green screen, text behind me.

## Look first

`look` at 8 moments. Judge three things: does the subject stay in one place, are the edges clear, is the background evenly coloured? Two "no" answers mean: don't cut it out.

## Steps

1. A person, any background: recipe `remove_background` with `clip` and `color`, or `behind` for a material. With neither, the tracks below show. The first look at a clip takes about ten times its length, so trim first.
2. Text behind a person: recipe `behind_person`, then put the text on a track between the two copies.
3. Edge too wide or too hard: `person_cutout` has `edge` (below 0 is tighter) and `feather`.
4. Green or blue screen: apply `ultra_key`, set `key_color` from the background near the face, then raise `choke` and `soften` slightly. Set `output` to the alpha view while judging: subject pure white, background pure black.
5. Still subject, no green screen: place the same clip again on a higher track at the same time, and draw a mask around the subject on the upper one with `masks.add` on `opacity`. Put the headline on a track between the two.
6. Mask only what the headline touches. A headline behind head and shoulders needs no mask around the waist.
7. Soften and tighten the edge with `masks.set`: `feather` 4 to 10 and `expansion` slightly below 0.
8. Follow small movements with `masks.track`, then correct by hand.
9. If the person can supply a cut-out video with transparency, use that instead (F16).
10. Replacement: put the headline in empty space beside the subject, or reveal it from behind a straight edge, such as a table, with `crop`.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Length | Under 5 s | 1 to 3 s |
| Covered part of the headline | 10 to 25% | 10 to 30% |
| `choke` | 5 to 15 | 5 to 15 |
| `feather` | 4 to 10 px | 4 to 10 px |

## What separates good from poor

- The words can still be read. Cover parts of letters, never the letters that carry the meaning.
- The edge stays the same width on every frame. Flicker is worse than softness.
- Green reflected on skin is removed, or the subject gets a green outline.
- The new background matches the subject's light direction and sharpness.

## Check

`look` at hair, ears and fingers over 8 moments, on the final background. `compare` with the plain shot. Then ask the person to play it at full size.

## Limits today

The cutout finds people only. Anything else needs a green screen, or a mask on a subject that stands still. Known weak spots: things of the same colour that touch the person, loose hair, glass, and people far away. The person downloads the model once, in Effects under "Person, depth, sound and clean-up".

## Done when

The edge holds at each moment you looked at, the headline is readable, or an honest replacement was chosen.

## Related skills

- [F16 Transparent assets and mattes](../f16-transparent-assets/SKILL.md)
- [F26 Motion and surface tracking](../f26-tracking/SKILL.md)
- [F28 Parallax and depth layers](../f28-depth-layers/SKILL.md)
- [F69 Light wrap](../f69-light-wrap/SKILL.md)
- [F70 Mask feather and edge choke](../f70-mask-edges/SKILL.md)
- [Photo to pencil sketch](../photo-to-sketch/SKILL.md)
