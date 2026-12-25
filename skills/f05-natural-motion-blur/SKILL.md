---
name: f05-natural-motion-blur
description: "Judge whether movement in footage is smooth, choppy or smeared, and match added moves to it. Use when footage stutters, when 60 fps and 30 fps clips are mixed, or before slowing a clip down."
---

# F05 · Shutter and natural motion blur

## Goal

Movement looks natural at normal speed, and moves you add feel shot with the same camera.

## When to use it

- Bright outdoor phone footage looks choppy, or indoor footage looks smeared.
- Clips with different frame rates share one timeline.
- You plan slow motion (F29) and need to know whether the footage can take it.

## Look first

1. `study_material` gives each file's frames per second, and `repeatedPictures`: the share of pictures that only repeat the one before. With 0.08 or more, `choppy` says so in words. `check_edit` warns about the same files in the video, and about clips with too few pictures a second.
2. `look` at a fast movement, such as a hand or a passing car. A crisp hand in every frame means a fast shutter (choppy). A long smear means a slow shutter.
3. One still can't show motion. Look at 4 or more moments a tenth of a second apart.

## Steps

1. Choose the timeline's frame rate from the main footage (F88) before editing.
2. Mixed rates: keep the main footage at its own rate. For the others set `clip.setTimeInterpolation` to `frameBlending`; try `opticalFlow` only on simple movement and look closely at the result.
3. A file with repeated pictures: use another take or a calmer part. `frameBlending` can't invent what is missing.
4. Choppy pans: shorten the shot, choose the slowest part of the pan, or cover it.
5. A soft echo of motion blur for a choppy but important shot: `directional_blur` with `direction` along the movement and a small `length`. Use it only while the movement lasts.
6. For moves you add yourself, apply `motion_blur` with `shutter` 180, so the blur matches a normal camera (F23).

## Starting values

| Timeline | Natural shutter | `shutter` |
|---|---|---|
| 24 or 25 fps | 1/50 s | 180 |
| 30 fps | 1/60 s | 180 |
| 60 fps | 1/125 s | 180 |
| Fast sports or a harsh look | shorter | 45 to 90 |

Long-form speech and B-roll suit 180. Short-form whips can go up to 270 for a softer smear.

## What separates good from poor

- Mixed shots move alike across the cut.
- Heavy smear can't be sharpened back. Use the take differently instead.
- Blur follows the direction of travel. Sideways blur on a falling object looks wrong at once.

## Check

`look` at several neighbouring moments of each fast shot, then ask the person to play that part. Smoothness is judged in motion.

## Limits today

The check finds repeated pictures and low frame rates. It can't tell a fast shutter from a slow one, or say whether a stutter was wanted. The AI tools see still frames only, so give the person the exact seconds to watch.

## Done when

Fast parts have been looked at frame by frame, mixed rates are handled on purpose, and the person knows which seconds to play.

## Related skills

- [F23 Motion blur on added moves](../f23-added-motion-blur/SKILL.md)
- [F29 Speed changes and ramps](../f29-speed-ramp/SKILL.md)
- [F48 Whip-pan transitions](../f48-whip-transitions/SKILL.md)
- [F88 Resolution, ratio and frame rate](../f88-size-and-frame-rate/SKILL.md)
- [F89 Variable to constant frame rate](../f89-constant-frame-rate/SKILL.md)
