---
name: logo-reveal
description: "Bring a logo in with one clear, short movement that ends on the exact, untouched mark. Use for openings, endings, brand films and product reveals."
---

# Logo reveal

Category: Graphics & Components

## Goal

The viewer recognises the brand, and the logo ends exactly as its owner designed it.

## When to use it

- The first appearance of a brand, or the last picture of a film.
- Not on every logo in a video. A corner mark just fades in (F42).
- People say: animate my logo, logo intro, show our brand.

## Look first

1. Get the approved file, see-through and large. Never redraw or retype a logo (F16).
2. Read the brand rules: space around it, allowed colours, what is forbidden.
3. Is there a sound for it? `listen` with `every` 0.02 and find its loudest moment. That is the second on which the logo must stand.

## Steps

1. Choose one kind of movement:
   - rise: fades in while growing from 92 to 100%, for quiet brands;
   - uncover: `crop` with keyframes on `right`, from left to right, for names in letters;
   - build: mark first, name second, when the person has them as separate files;
   - line first: recipe `draw_line` or `morph` leads the eye to the place, then the logo replaces it.
2. Build the last picture first: logo in place, right size, much space.
3. Keyframe backwards from it. Position, size and turn end on exact round values.
4. With a hit in the sound, let it reach 103% on the hit and settle to 100% in 5 frames. Leave this out for serious brands.
5. A `glint` across the finished mark once is the most it needs.
6. Rest. Then text such as a slogan, then the end or the cut.
7. Keep it with `save_look`, so the next video uses the same one.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Movement | 0.8 to 1.8 s | 0.4 to 0.9 s |
| Rest | 1.5 to 2 s | 0.8 to 1.2 s |
| Width of the logo | 25 to 40% | 45 to 65% |
| Free space around | Half its height or more | Same |
| Overshoot | 0 to 3% | 0 to 5% |

## What separates good from poor

- One idea. A logo that spins, glows and explodes looks cheap.
- It is never stretched, tilted for good, or coloured anew.
- The movement fits the brand: a bank glides, a game snaps.
- It can be read for longer than it moves.

## Check

`look` at the last frame beside the original file: same shape, colours and proportions. `look` at the frame of the sound's peak. Check it on the brightest and darkest background it gets.

## Limits today

The parts inside one picture can't move by themselves, and the outline of a picture can't draw itself. For that, ask for separate files, or for a see-through animation made elsewhere.

## Done when

The last frame equals the approved logo and sits exactly on the sound.

## Related skills

- [F16 Transparent assets and mattes](../f16-transparent-assets/SKILL.md)
- [F22 Anticipation and overshoot](../f22-overshoot/SKILL.md)
- [F42 End cards, watermarks and calls to action](../f42-end-cards-and-marks/SKILL.md)
- [F74 Small sound effects](../f74-sound-effects/SKILL.md)
- [F32 Shape morphing](../f32-shape-change/SKILL.md)
- [Channel intro and outro](../channel-intro-and-outro/SKILL.md)
- [Design themes](../themes/SKILL.md)
- [Launch and release video](../launch-video/SKILL.md)
