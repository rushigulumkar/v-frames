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

## Look first

1. Read the voice text and choose one drawing for each sentence, at most five strokes.
2. Divide the board: where does each drawing go, in reading order, so nothing must be moved later?

## Steps

1. Board: `graphics.newShape` with "rectangle" over the whole frame in white or warm grey, on V1.
2. Strokes: recipe `draw_line` with up to 60 `points`. A circle needs about 24 points. One recipe is one stroke; start the next when the last is done.
3. Boxes and rings round a word: recipe `callout` with "box" or "circle".
4. Words: `graphics.newText`, then `effects.apply` with `crop` and keyframe its `right` from the start of the word to its end, so the words appear from left to right.
5. Colour: draw the outline first, then fade in a filled shape behind it.
6. Each drawing takes as long as its sentence. Rest for a moment, then go on.
7. New part: fade the old drawings out, or slide the group away, always in the same way.
8. A quiet pen sound under the strokes helps (F75).

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Stroke | 0.4 to 1.2 s | 0.3 to 0.7 s |
| Line width | One for all | One for all |
| Drawings on the board | 3 to 5 | 1 to 3 |
| Rest after a drawing | 0.4 to 1 s | 0.2 to 0.4 s |
| Colours | Dark grey and one accent | Same |

## What separates good from poor

- Only one pen: two lines never draw at the same time.
- Strokes begin and go where a hand would begin and go.
- The drawing is finished when its word is spoken, not later.
- Slightly uneven points look drawn. Perfect circles look like software.

## Check

`look` at the middle and end of each drawing. Lines meet where they should, nothing overlaps, and the full board still reads in the right order.

## Limits today

There is no hand holding a pen, and drawings from outside can't be redrawn stroke by stroke; open those with `crop`. Handwriting letters need a handwriting font that is installed on this computer. If the text looks like the normal font, it isn't there.

## Done when

With the sound off, the finished board explains the idea.

## Related skills

- [F31 Lines that draw themselves](../f31-drawn-lines/SKILL.md)
- [F33 Staggered entrances](../f33-stagger/SKILL.md)
- [F34 Stop-motion look](../f34-stepped-motion/SKILL.md)
- [F35 Counters and charts](../f35-counters-and-charts/SKILL.md)
- [F75 Ambience and foley](../f75-ambience-and-foley/SKILL.md)
- [Explainer video](../explainer-video/SKILL.md)
