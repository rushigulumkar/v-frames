---
name: f88-size-and-frame-rate
description: "Set the right canvas and frame rate, and fill it without stretching. Use at the start of each project, when mixing sources, and when making a vertical version."
---

# F88 · Resolution, ratio and frame rate

## Goal

The video has the right shape for its platform, is as sharp as the source allows, and moves smoothly.

## When to use it

- Before the first edit. Changing it later moves graphics and rounding.
- When a long video becomes a short one.
- People say: make it vertical for Instagram, square version, YouTube Shorts size, resize.

## Look first

1. Read the brief and the person's taste. The person's own delivery size always beats the general values below.
2. `study_material` each source: size and frames per second.
3. Which source carries the video? It decides the frame rate.

## Steps

1. New shape: recipe `format` with `width` and `height`. It fills the frame and never stretches.
2. Second version: the same recipe with `copy` true. With the same size, the copy looks exactly like the original. The original stays as it was. Read the project again afterwards, since the copy is now open. The person can switch between the two in the list of videos at the top.
3. Frame rate: `sequence.settings` with `fps`. Match the main footage. 24, 25, 30, 50 and 60 are all fine; mixing without need isn't.
4. After changing the shape, reframe each shot by hand (F06), and move captions and banners into the new safe areas (F43).
5. Wide footage that can't be cropped: use a stacked layout (F41), or put it whole over a blurred, enlarged copy of itself.
6. Don't enlarge a small source to pretend it is 4K. Tell the person what is real.
7. Speed: 60 fps doubles the work of the export and needs more data (F90).

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Common size | 1920 × 1080 or 3840 × 2160 | 1080 × 1920 |
| High-quality master | 3840 × 2160 | 2160 × 3840 |
| Frame rate | 24, 25, 30 or 60 | 30 or 60 |
| Largest enlargement | 120% | 120% |

## What separates good from poor

- One frame rate for the whole project. 24 in 30 shudders in slow pans.
- Circles stay round: that is the quickest test for stretching.
- Every number is even. Odd sizes can fail in encoders.
- The export size equals the project size.

## Check

`look` at every shot after the change: no empty edge, no cut head, no stretched face. After export, the finished-file check compares size, frame rate and length.

## Limits today

The recipe scales from the middle. It doesn't find the subject, so the vertical version always needs your own reframing.

## Done when

Size and frame rate match the brief, no shot is stretched or empty at the edge, and the exported file confirms it.

## Related skills

- [F05 Shutter and natural motion blur](../f05-natural-motion-blur/SKILL.md)
- [F06 Thirds, headroom and lead room](../f06-composition/SKILL.md)
- [F41 Split screen, picture-in-picture and grids](../f41-split-screen/SKILL.md)
- [F43 Safe areas](../f43-safe-areas/SKILL.md)
- [F90 Container, codec and bitrate](../f90-export-settings/SKILL.md)
- [Ad versions for testing](../ad-versions/SKILL.md)
