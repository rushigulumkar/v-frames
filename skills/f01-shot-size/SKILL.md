---
name: f01-shot-size
description: "Choose and vary how large the subject is in the picture (wide, medium, close-up, insert, over-the-shoulder, low, high or tilted angle). Use when planning shots, choosing between takes, cropping 16:9 footage to 9:16, or when a video feels flat because every shot looks the same size."
---

# F01 · Shot size and framing

## Goal

Each shot is the size its job needs, and the size changes often enough that the viewer always knows where to look.

## When to use it

- Planning a video, picking takes, or making a vertical version of wide footage.
- Three or more shots in a row have the subject at the same size.
- Not for a deliberate locked-off look, such as a comedy sketch or a before-and-after comparison, where the same frame is the point.

## Look first

1. `study_material` each video, then `look` at the middle of every shot it finds.
2. Name each shot: wide (place and whole body), medium (waist up), medium close-up (chest up), close-up (face), insert (a hand, screen or object). Note the angle too.
3. Save it with `remember`, giving the item and second: "12.4 s, medium close-up, eye level, looks left".

## Steps

1. Give each part of the story a size by its job. Place or scale: wide. Explaining: medium or medium close-up. Emotion, proof or the key sentence: close-up. A detail the words mention: insert.
2. Put different sizes next to each other. A change should be a clear step, about 20% or more, or a real change of angle. A tiny change looks like a mistake.
3. To make a closer shot from the same footage, raise the size and move the subject in one `edit` of `effects.setParam` on `motion`: `scale`, then `position`. `clip.fillFrame` sets a safe start without black edges.
4. For 9:16, reframe each shot by hand: keep the eyes and hands that matter, and lose the empty sides. For a two-person wide shot, cut between two crops or stack them (F41).
5. Low angles add power, high angles make a subject smaller, tilted angles add unease. Use them only when the story wants that feeling.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Opening | Wide or medium, then closer | Close enough to read the face at once |
| Most speech | Medium to medium close-up | Medium close-up to close-up |
| Face height in the frame | 20 to 45% | 30 to 55% |
| Same size in a row | Up to 4 shots | Up to 2 shots |
| Enlarging 1080p footage | Up to 120% | Up to 120%, 4K sources up to 200% |

## What separates good from poor

- The size follows the meaning: closer as the point gets more personal or exact, wider to breathe.
- Never cut a person at a joint. Crop between the joints: mid-chest, mid-thigh.
- Hands, products and screens stay whole when the words are about them.
- Going closer than the source allows looks soft. Find another take or an insert instead.

## Check

- `look` at both sides of every cut and compare the sizes.
- Shrink the picture in your mind to a phone: can you read the expression?
- `check_edit` finds slow stretches, but it can't judge shot size. That is your job.

## Limits today

v-frames doesn't find faces or judge sizes by itself. You look, decide, and save the label with `remember` and its `size`.

## Done when

Every shot has a size with a reason, no long run repeats one size, and nothing important is cropped.

## Related skills

- [F06 Thirds, headroom and lead room](../f06-composition/SKILL.md)
- [F41 Split screen, picture-in-picture and grids](../f41-split-screen/SKILL.md)
- [F46 Punch-ins on jump cuts](../f46-punch-ins/SKILL.md)
- [F84 Pattern interrupts](../f84-pattern-interrupts/SKILL.md)
- [H01 Footage index](../h01-footage-index/SKILL.md)
