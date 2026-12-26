---
name: f32-shape-change
description: "Turn one shape, icon or panel into another without a hard swap. Use when two ideas are connected and the change itself carries meaning."
---

# F32 · Shape morphing

## Goal

The viewer understands that B came out of A.

## When to use it

- A button becomes a card, a dot becomes a chart, a number becomes a bar.
- Not between unrelated things. A cut is clearer.
- Not between complicated drawings. The middle of the change looks broken.

## Look first

List what A and B share: place, colour, outline, size. The more they share, the better it works. If they share nothing, change the idea.

## Steps

1. Box, circle, triangle and star: recipe `morph` with `shape`, `to_shape`, `area` and, when it should also travel, `to_area`. `change` is how long it takes, and `change_at` the second of the video when it begins; without it, the change is in the middle. The answer gives `changesFrom` and `changesTo` in seconds: put the words that belong to each shape outside them.
2. Other outlines: a shape layer has `morph` (0 is the first shape, 100 the second), `morph_shape`, `morph_size`, `morph_sides`, `morph_radius` and `morph_points`. Set them with `graphics.set` and keyframe `morph`.
3. Box to box: one rectangle whose `size`, `position` and corner radius are keyframed is enough.
4. Pictures and drawn icons: match place, colour and size at the change. Shrink A to a simple dot in 5 frames, swap, and grow B from that dot.
5. Under movement: let both move the same way and swap at the fastest frame with added blur (F23).
6. Contents wait: the old text leaves before the change and the new text enters after it.
7. If two drawings must melt into each other, ask the person for a transparent animation made elsewhere and place it (F16).

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Change | 0.5 to 0.9 s | 0.25 to 0.5 s |
| Contents out before | 4 to 6 frames | 2 to 4 frames |
| Contents in after | 6 to 10 frames | 4 to 6 frames |
| Dot size in a swap | 2 to 4% of the width | 3 to 6% |

## What separates good from poor

- The two shapes share one anchor point, or the change looks like a slide.
- Colour changes in the same time as the shape, not before.
- Use it for one relationship per video. Then it becomes a pattern the viewer understands.
- Corners of all panels end with the same radius.

## Check

`look` at 5 moments in the change. There is no empty frame, no double shape and no jump in colour. The last frame equals the design you planned.

## Limits today

Only shapes made in v-frames can turn into each other. Letters, logos and imported pictures can't; for them the change is a well-hidden swap. Say this when someone asks for a morph of a logo.

## Done when

The link between the two ideas is clear and no looked-at frame shows a broken middle.

## Related skills

- [F16 Transparent assets and mattes](../f16-transparent-assets/SKILL.md)
- [F21 Easing and speed graphs](../f21-easing/SKILL.md)
- [F23 Motion blur on added moves](../f23-added-motion-blur/SKILL.md)
- [F24 Pivot point](../f24-pivot-point/SKILL.md)
- [F47 Match cuts](../f47-match-cuts/SKILL.md)
