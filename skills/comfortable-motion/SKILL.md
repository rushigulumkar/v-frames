---
name: comfortable-motion
description: "Avoid flashes and movement that make people dizzy or ill, while the video stays lively. Use for every video with flashes, shake, fast zooms or spins, and always for public, school and health work."
---

# Comfortable and safe motion

Category: Motions & Keyframes

## Goal

Nobody gets ill from the video, and nobody misses its meaning.

## When to use it

- Flashes, strobes, glitch effects, camera shake, whips, spinning, large zooms.
- When the person, a client or a law asks for accessible video.
- People say: flashing makes people sick, too much shaking, safe for epilepsy, dizzy.

## Look first

Find the risky places: fast cuts between light and dark, white flashes, `camera_shake`, `spin`, large moves over the whole frame. Note their seconds.

## Steps

1. Flashes: never more than three in any one second. Fewer is better. That is the limit of the web guideline WCAG 2.3.1.
2. Make a flash safer: less bright, smaller, or a soft fade of 6 frames. Avoid strong red flashes altogether.
3. Shake: short, small, and on a real hit (F08).
4. Large zooms and spins: slower and smaller, or a plain cut or fade.
5. Keep something still in the frame, such as the horizon, a title or a face.
6. Never tell something through movement or colour alone. Add a word or a sign.
7. Text rests while it is read, and stays long enough for slow readers.
8. Important sounds appear in the captions (F36).
9. If the flashes must stay, put a warning before them and in the description.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Flashes | 0 to 1 in a second, never over 3 | Same |
| Shake | Under 0.4 s | Under 0.3 s |
| Full-frame zoom | Up to 10% in a second | Up to 20% in a second |
| Spin of the whole picture | None | None, or once |
| Reading time | 0.4 s per word + 0.5 s | 0.3 s per word + 0.5 s |

## What separates good from poor

- Energy comes from cuts, sound and content, not from flicker.
- The calm version doesn't look like a poorer version.
- The rule is kept in the hook too, where most flashes live.

## Check

`look` at 8 moments inside one second where something flashes, and count the changes between light and dark. Run `check_edit`. Say clearly that this is no medical or legal test.

## Limits today

v-frames doesn't measure flashes by itself, and your single pictures can miss some. For television or a legal duty, the person needs a proper flash test of the exported file.

## Done when

No second has more than three flashes, and no meaning hangs on movement or colour alone.

## Related skills

- [F08 Camera shake](../f08-camera-shake/SKILL.md)
- [F23 Motion blur on added moves](../f23-added-motion-blur/SKILL.md)
- [F36 Captions and subtitles](../f36-captions/SKILL.md)
- [F48 Whip-pan transitions](../f48-whip-transitions/SKILL.md)
- [F84 Pattern interrupts](../f84-pattern-interrupts/SKILL.md)
- [F97 Final end-to-end check](../f97-final-check/SKILL.md)
- [Design themes](../themes/SKILL.md)
