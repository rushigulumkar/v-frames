---
name: moving-backgrounds
description: "Put a slow, calm movement behind text or graphics: soft colour fields, drifting shapes or gentle light. Use for title cards, quotes, lists, podcasts and waiting screens without footage."
---

# Moving backgrounds

Category: Graphics & Components

## Goal

The picture lives, and nobody notices the background.

## When to use it

- Text or graphics on an otherwise empty frame.
- Not behind footage, and not when a still colour is stronger.
- People say: moving background behind my text, animated background, not a plain background.

## Look first

If the video has a design theme, its own background fits best: use recipe `theme_background` and go straight to the check. Which colours does the video already have (F65)? How long must it last, and must it repeat without a visible join (F87)? Where does the text stand?

## Steps

1. Base: a rectangle over the whole frame with `graphics.newShape` on V1.
2. Colour fields: apply `four_color_gradient`, set `c1` to `c4` to related colours and `blend` to 100. Keyframe `p1`, `p2` and `p4` along short, slow ways in different directions.
3. Loop: the last keyframe of every value equals the first one.
4. Other kinds:
   - waves: `turbulent_displace` on soft shapes, with `evolution` keyframed;
   - drifting shapes: 5 to 8 large, blurred circles at 10 to 20% `opacity`;
   - far dots: the sheets from `particles`, very slow;
   - light: `light_leaks` at low strength.
5. Text needs calm: a dark or light veil at 20 to 40% behind it (F39).
6. Against steps in the colours, use recipe `smooth_gradients` at the end (F67).

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| One round | 8 to 20 s | 6 to 12 s |
| Way of a colour field | 10 to 30% of the frame | 10 to 25% |
| Colours | 3 or 4 neighbours | 3 or 4 neighbours |
| Difference in brightness | Small, under 25% | Under 30% |
| Contrast to the text | 4.5 to 1 or more | Same |

## What separates good from poor

- If you look at the background first, it is too fast or too bright.
- Colours that lie next to each other. Opposite ones mix to grey between them.
- One kind of background in the whole video.
- It also looks good as a still picture.

## Check

`look` at the first and last frame of a round: they are the same. `look` at the brightest moment behind the text. Ask the person to watch 10 seconds, since only they can feel the speed.

## Limits today

The ready backgrounds belong to the design themes, and `find_graphics` lists them. Effects that change every frame make export slower. `cell_pattern` and strong noise often look like software; use them rarely.

## Done when

The text is the first thing seen at every moment, and the join of the loop can't be found.

## Related skills

- [F39 Backing pills, glass cards and shadows](../f39-text-backing/SKILL.md)
- [F65 Colour harmony and split toning](../f65-colour-harmony/SKILL.md)
- [F67 Banding and dithering](../f67-smooth-gradients/SKILL.md)
- [F87 Seamless loops](../f87-loops/SKILL.md)
- [F15 Texture overlays](../f15-texture-overlays/SKILL.md)
- [Confetti, snow and sparks](../particles/SKILL.md)
- [Design themes](../themes/SKILL.md): also for ready gradients that move
- [Audiogram](../audiogram/SKILL.md)
- [Countdown timer](../countdown-timer/SKILL.md)
- [Customer quote video](../testimonial-video/SKILL.md)
- [Year in review and personal recap](../year-in-review/SKILL.md)
