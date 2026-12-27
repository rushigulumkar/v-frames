---
name: whiteboard-drawing
description: "Explain with simple sketches that draw themselves on a white board while the voice speaks. Use for lessons, how-it-works videos and ideas that need a picture more than footage."
---

# Whiteboard drawing

Category: Animations

## Goal

Each drawing grows with its sentence, so the viewer builds the idea step by step.

## When to use it

- An idea with 3 to 8 parts that simple shapes can show.
- Not for real places, products or people. Show them.
- People say: explain it on a whiteboard, hand-drawn arrows and boxes, sketch the idea, draw while I talk.

## Look first

1. Read the voice text and choose one drawing for each sentence, at most five strokes.
2. Divide the board: where does each drawing go, in reading order, so nothing must be moved later?

## Steps

1. Board: `graphics.newShape` with "rectangle" over the whole frame in white or warm grey, on V1.
2. Shapes: recipe `sketch` with `shape` "box", "circle", "line", "arrow" or "polygon". It wobbles and goes over its outline twice, like a hand. One recipe is one shape; `drawnAt` in its answer is the `start` of the next one.
3. Free curves: `sketch` with `shape` "line" and up to 60 `points`. A mark in footage that should stay clean: recipe `callout`.
4. Words: `graphics.newText` with the `font` "Caveat", "Gaegu" or "Permanent Marker", then `effects.apply` with `crop` and keyframe its `right` from the start of the word to its end, so the words appear from left to right.
5. Colour: give `sketch` a `fill`. The shading follows the outline by itself: "lines" as a rule, "crossed" for darker, "zigzag" for quick, "dots" for light, "solid" for flat colour. A word inside a shaded shape needs a `background` with `background_opacity` 100, or leave `fill` out there.
6. Each drawing takes as long as its sentence. Rest for a moment, then go on.
7. New part: fade the old drawings out, or slide the group away, always in the same way.
8. A quiet pen sound under the strokes helps (F75).

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Stroke | 0.4 to 1.2 s | 0.3 to 0.7 s |
| `wobble` | 1, one for all | 1, one for all |
| Drawings on the board | 3 to 5 | 1 to 3 |
| Rest after a drawing | 0.4 to 1 s | 0.2 to 0.4 s |
| Colours | Dark grey and one accent | Same |

## What separates good from poor

- Only one pen: two lines never draw at the same time.
- Strokes begin and go where a hand would begin and go.
- The drawing is finished when its word is spoken, not later.
- One `wobble` and one kind of shading for the same kind of thing. Above 2 it looks careless.

## Check

`look` at the middle and end of each drawing. Lines meet where they should, nothing overlaps, and the full board still reads in the right order.

## Limits today

There is no hand holding a pen, and drawings from outside can't be redrawn stroke by stroke; open those with `crop`. The three handwriting fonts come with v-frames, but letters are opened from left to right, not written along their lines.

## Done when

With the sound off, the finished board explains the idea.

## Related skills

- [F31 Lines that draw themselves](../f31-drawn-lines/SKILL.md)
- [Photo to pencil sketch](../photo-to-sketch/SKILL.md)
- [F33 Staggered entrances](../f33-stagger/SKILL.md)
- [F34 Stop-motion look](../f34-stepped-motion/SKILL.md)
- [F35 Counters and charts](../f35-counters-and-charts/SKILL.md)
- [F75 Ambience and foley](../f75-ambience-and-foley/SKILL.md)
- [Explainer video](../explainer-video/SKILL.md)
- [Design themes](../themes/SKILL.md)
