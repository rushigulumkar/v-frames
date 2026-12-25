---
name: f06-composition
description: "Place the subject in the frame with the right space above the head and in front of the eyes. Use when cropping, when adding graphics beside a speaker, and for every vertical reframe."
---

# F06 · Thirds, headroom and lead room

## Goal

The frame feels balanced, the eyes sit where the viewer looks first, and there is planned room for text.

## When to use it

- Every speaking shot, every crop and every change of format.
- Not for deliberate symmetry, such as architecture or a product on a plinth. There, dead centre is right.

## Look first

`look` at the shot at its start, middle and end, because people lean and walk. Measure by eye from 0 to 1: where are the eyes, how much space is above the hair, which way does the person look?

## Steps

1. Recipe `follow_face` with `clip` and `percent` closer fills the frame, puts the main face in the middle with the eyes about a third from the top, and moves only if the person does. It doesn't leave room in front of a look: do that by hand below.
2. Set the size first (F01), then the place. Change `motion` → `position` with `effects.setParam`. It is in pixels of the video, and it moves the whole picture.
3. Put the eyes on the upper third line, or a little above it in vertical video.
4. Leave more space on the side the person looks or moves towards.
5. If a graphic will sit beside the speaker, move the speaker to the other third for that whole shot, not in the middle of a sentence.
6. If the person walks across the frame, keyframe `position` gently, or try `auto_reframe` and then correct what it misses.
7. After every move, make sure `scale` still covers the frame. If an edge shows, use `clip.fillFrame` and start again.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Eyes, from the top | 30 to 38% | 28 to 40% |
| Space above the hair | 5 to 12% | 8 to 16% |
| Sideways place | On a third, or centred for direct address | Centred, up to 8% off |
| Space in front of the look | About 60% of the width | Slight, 52 to 55% |
| Keep free for apps | Bottom 10% | Top 12%, bottom 20%, right 12% |
| `percent` of `follow_face` | 0 to 15 | 0 to 20 |

## What separates good from poor

- Headroom stays equal between shots of the same person. A jump of the eye line is felt on every cut.
- Close-ups may cut the hair, never the chin.
- Nothing grows out of the head: lamps, poles and shelf lines. Shift the crop a little.
- Level the horizon with `rotation` in steps of half a degree, then enlarge to hide the corners.

## Check

`look` at the last frame of one shot and the first of the next, and compare eye height. `check_edit` warns about text under app buttons, faces that are cut off, heads that touch the top, and faces that sit low.

## Limits today

`follow_face` and `check_edit` see faces, not products, animals or a person from behind. `check_edit` looks at the middle of each clip on V1 only, for the first 40 clips. Lead room in front of a look is still your judgement.

## Done when

Eyes and headroom are inside the ranges at the start, middle and end of each shot, with no empty edge.

## Related skills

- [F01 Shot size and framing](../f01-shot-size/SKILL.md)
- [F43 Safe areas](../f43-safe-areas/SKILL.md)
- [F46 Punch-ins on jump cuts](../f46-punch-ins/SKILL.md)
- [F86 Eye trace and continuity](../f86-eye-trace/SKILL.md)
- [F88 Resolution, ratio and frame rate](../f88-size-and-frame-rate/SKILL.md)
