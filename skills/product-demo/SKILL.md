---
name: product-demo
description: "Turn clean screenshots into a moving demo with a frame, a smooth mouse pointer, clicks and zooms. Use for apps, websites and new features when no good screen recording exists."
---

# Product demo from screenshots

Category: Pacing, Structure & Retention

## Goal

The viewer sees what to click, what happens and what it is good for.

## When to use it

- A short way through a program: 1 to 5 steps.
- With a good screen recording, use it with F38 and F07.
- People say: show how my website works, app walkthrough, screenshots of our software, show the features.

## Look first

1. Ask for a picture of each state: before the click and after it, at twice the video's size if possible.
2. Hide names, mail addresses, amounts and keys (H23).
3. Note for each picture the exact place of the click as [across, down], and the one advantage it shows.

## Steps

1. Background in a brand colour. On it a window: a "rectangle" from `graphics.newShape` with `corner_radius` and `shadow`, and a bar on top. Phones get a tall frame.
2. Place the screenshot inside it with recipe `place`, and set `motion` → `scale` and `position`. Clip its corners with `rounded_crop`.
3. Pointer: a small arrow, a "path" with a white edge, in its own clip on top. Keyframe `motion` → `position` with a soft start and landing. Let it rest before the click.
4. Click: a ring that grows from 20 to 150 pixels and fades in 0.45 s, a "click" with recipe `sound_effect`, and the next screenshot on the same frame.
5. Zoom: join window, screenshot and pointer with recipe `group`, then keyframe the group towards the place of interest. Hold there. Move out before the next step.
6. Advantage: 2 to 5 words beside or below the window, during the hold.
7. Between steps use one kind of transition: a cut on the click, or a short push.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Rest before the pointer moves | 0.5 to 1 s | 0.3 to 0.5 s |
| Pointer's way | 0.5 to 0.9 s | 0.4 to 0.6 s |
| Zoom | 130 to 200% | 150 to 220% |
| Hold on the detail | 2 to 4 s | 1.2 to 2.5 s |
| One step in all | 4 to 7 s | 2.5 to 4 s |

## What separates good from poor

- Either the pointer moves or the picture. Never both.
- It ends with the result, not with the last button.
- Real, sensible example content. No empty lists.
- The parts of the program that don't matter stay out of the frame.

## Check

`look` at the click frame: the tip of the pointer is on the button. `look` at the end of each zoom: text is sharp and readable at phone size. Follow the order against the real program.

## Limits today

There are no ready device frames, and nothing in a screenshot moves by itself: menus and lists need a picture for each state. Beyond twice its size, a screenshot becomes soft.

## Done when

A new user could do it afterwards, every click hits, and no private data is visible.

## Related skills

- [F38 Callouts and pointers](../f38-callouts/SKILL.md)
- [F07 Slow zoom and push-in](../f07-slow-zoom/SKILL.md)
- [F39 Backing pills, glass cards and shadows](../f39-text-backing/SKILL.md)
- [F89 Variable to constant frame rate](../f89-constant-frame-rate/SKILL.md)
- [H23 Safety and privacy](../h23-safety-and-privacy/SKILL.md)
- [Typed code and terminal scenes](../typed-code/SKILL.md)
- [Design themes](../themes/SKILL.md)
