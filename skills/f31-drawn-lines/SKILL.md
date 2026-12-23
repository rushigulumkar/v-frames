---
name: f31-drawn-lines
description: "Draw underlines, arrows, circles, borders and routes across the screen over time. Use to lead the eye through documents, diagrams, steps and maps."
---

# F31 · Lines that draw themselves

## Goal

The line leads the eye to the right place at the right word, then stays out of the way.

## When to use it

- Underlining a sentence in a document, linking two steps, showing a route.
- Not where a still label is enough, or where the target itself moves (F26).

## Look first

`look` at the exact frame. Note the start and end of the line as fractions of the picture. Read the words at that second: the line should arrive with the word it proves.

## Steps

1. Underline: recipe `callout` with `mark` "underline" and an `area` around the text. It grows from the left in 0.4 s.
2. Straight connection between boxes: a thin rectangle with `graphics.newShape`, then keyframe `size` and `position` together with `graphics.set`, so one end stays fixed while the other travels.
3. A path with corners: one straight piece per direction, each starting when the one before arrives.
4. Freehand line on a picture: `write_on`, with `brush` keyframed along the path. Start with few points.
5. Circles, boxes and arrows: recipe `callout` with the matching `mark`. They pop or fly in instead of being drawn.
6. A reveal that looks drawn: place the finished line as a picture and open it with a mask or the `linear_wipe` transition.
7. Add a soft pen or tick sound only when it suits the style.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Drawing time | 0.4 to 0.9 s | 0.2 to 0.5 s |
| Line width | 0.4 to 0.7% of the short side | 0.6 to 1% |
| Stays after drawing | Until the sentence ends | 0.8 s or more |
| Lines at once | 1 being drawn | 1 being drawn |

## What separates good from poor

- It is drawn in reading direction, or in the direction something flows.
- Same width, colour and end style through the whole video.
- The end stops at the target with a small gap. It doesn't cross the text.
- Old lines fade back when a new one matters.

## Check

`look` at the start, the middle and the finished line. The end must touch or point at the right thing. In vertical video, make sure the line isn't under the app buttons.

## Limits today

Curved outlines and circles can't be drawn along their path automatically. Only straight growth, `write_on` strokes and reveals work.

## Done when

The line ends exactly at its target, with its word, in one consistent style.

## Related skills

- [F24 Pivot point](../f24-pivot-point/SKILL.md)
- [F33 Staggered entrances](../f33-stagger/SKILL.md)
- [F35 Counters and charts](../f35-counters-and-charts/SKILL.md)
- [F38 Callouts and pointers](../f38-callouts/SKILL.md)
