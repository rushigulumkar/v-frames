---
name: f42-end-cards-and-marks
description: "Close the video with one clear next step, and show logos, badges and credits correctly. Use for endings, brand marks, source credits and subscribe or contact prompts."
---

# F42 · End cards, watermarks and calls to action

## Goal

The viewer knows the one thing to do next, and the brand appears exactly as its owner supplied it.

## When to use it

- The brief asks for an ending, a logo, a contact line or a credit.
- Never add branding, a logo, a slogan or an end card that nobody asked for or approved.
- People say: follow me at the end, call to action, watermark.

## Look first

1. Read the brief for the action, the exact words, the address and the brand colours. Ask once if something is missing.
2. Find the approved logo among the materials. `look` at it. Don't redraw or recolour it.
3. Check whether the video should loop (F87). A closing card breaks a loop.

## Steps

1. End card: recipe `end_card` with `title`, `subtitle`, `seconds` and `color`. It adds time at the end.
2. One action only: follow, or visit, or comment. Say it in the voice too, if there is one.
3. Watermark: recipe `watermark` with `item` (a logo from the materials) or `text`, and a `corner`.
4. In vertical video, keep the logo away from the right side and the lower fifth, where the app draws buttons.
5. YouTube: leave calm space during the last 5 to 20 seconds where the site can lay its own clickable boxes, and keep talking or music under it.
6. Credits for sources: small text, on screen while the fact is shown.
7. Let the music finish: fade or end on a beat (F81).

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| End card | 5 to 20 s | 1 to 2.5 s, or none |
| Watermark `opacity` | 40 to 70 | 40 to 70 |
| Watermark width | 6 to 10% | 10 to 16% |
| Source text height | 2.5 to 3% | 2.5 to 3.5% |

## What separates good from poor

- The action repeats the value: "Save this for your next trip" beats "Like and subscribe".
- Web addresses are short, spelled right and stay for reading time.
- The logo has space around it, about half its height on each side.
- The last second isn't an empty leftover. Trim it.

## Check

Compare every letter and number of contact lines with the brief. `look` at the watermark over the brightest and darkest shots. `look` at the last frame.

## Limits today

v-frames can't make clickable boxes. They are added on the platform after upload. One end card design exists; change it with `graphics.set`.

## Done when

One clear action is shown, all brand parts are the approved files, contact details are exact, and nothing was invented.

## Related skills

- [F16 Transparent assets and mattes](../f16-transparent-assets/SKILL.md)
- [F37 Lower thirds](../f37-name-banners/SKILL.md)
- [F43 Safe areas](../f43-safe-areas/SKILL.md)
- [F81 Cutting to the beat and musical endings](../f81-beat-sync/SKILL.md)
- [F87 Seamless loops](../f87-loops/SKILL.md)
- [F96 Licences, credits, AI labels and video details](../f96-rights-and-details/SKILL.md)
- [Logo reveal](../logo-reveal/SKILL.md)
- [Channel intro and outro](../channel-intro-and-outro/SKILL.md)
- [Design themes](../themes/SKILL.md)
