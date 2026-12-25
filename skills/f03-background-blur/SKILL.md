---
name: f03-background-blur
description: "Make the subject stand out with real or added blur behind it. Use when a background is distracting, when choosing the sharpest take, or when someone asks for a cinematic blurred background."
---

# F03 · Depth of field and background blur

## Goal

The eye goes to the subject first, and the blur looks like a lens made it.

## When to use it

- The background is busy, or there is text or a logo behind the speaker that pulls the eye.
- Pick real blur from the footage before adding any.
- Not when the background is part of the message: a workshop, a shop, a demonstration.

## Look first

1. `look` at each take at full attention to the eyes. If the eyes are soft, no tool here will repair them: choose another take.
2. Check whether the subject moves. A person may move freely (F27). Any other subject needs a mask, and has to stand still.

## Steps

1. For a person: recipe `blur_background` with `clip` and `percent`. It finds the person in every frame, so they may move. The first look at a clip takes about ten times its length, so trim first.
2. When things stand at several distances: recipe `focus`. It blurs more the further something is from the face, and works without a person when you give a place with `at`.
3. Prefer the take with sharp eyes and natural blur.
4. For a mild effect on a still subject: put the same clip on the track above with `timeline.place`, blur the lower one with `bokeh_blur` or `gaussian_blur`, then draw a soft mask around the subject on the upper one with `masks.add` (effect `opacity`, shape `ellipse` or `polygon`) and `masks.set` for `feather`.
5. If the subject moves a little, run `masks.track` and look at every second of the result.
6. When the cutout can't hold, use a cheaper honest answer: a closer crop, a gentle vignette (F56), or a darker background through a mask (F55).
7. For text over busy footage, blur only behind the text with recipe `glass_card` (F39).

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Blur at 1080 px short side | `blurriness` 8 to 20 | 8 to 15 |
| Mask `feather` | 40 to 90 px | 40 to 90 px |
| Length of a masked shot | Under 8 s | Under 4 s |
| `percent` of `blur_background` | 30 to 60 | 30 to 60 |

Double the pixel values for a 2160 px short side.

## What separates good from poor

- The floor and the chair near the subject stay fairly sharp; blur grows with distance. One flat blur right up to the shoulders looks like a video call.
- Feet and tables that touch the subject give a fake away first. Frame them out.
- The amount stays the same in every shot of one scene.
- Bright points should become soft discs (`bokeh_blur`), not a grey smear.

## Check

`look` at the hair, ears and hands at the start, middle and end, and at any fast move. `compare` before and after. If the edge shimmers, remove the effect.

## Limits today

The cutout finds people, not objects or animals. Things of the same colour that touch the person can stay sharp with them. Loose hair and see-through things are the hardest: look closely. The person downloads the two models once, in Effects under "Person, depth, sound and clean-up".

## Done when

The eyes are sharp, the edge holds on every frame you looked at, and nobody would ask whether it was added.

## Related skills

- [F04 Rack focus](../f04-rack-focus/SKILL.md)
- [F27 Cutting out a person or object](../f27-person-cutout/SKILL.md)
- [F55 Relighting with soft masks](../f55-relighting-masks/SKILL.md)
- [F56 Vignette](../f56-vignette/SKILL.md)
- [F70 Mask feather and edge choke](../f70-mask-edges/SKILL.md)
