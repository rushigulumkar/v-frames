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
2. Circle, box or arrow around something: recipe `callout` with the matching `mark`. The outline draws itself once around.
3. A connection, a route or a path with corners: recipe `draw_line` with `points` in the order of drawing, each [across, down] from 0 to 1. Set `arrow` true for a head at the end and `draw` for the seconds it takes. Two points make a straight line; many close points look like a curve.
4. By hand: recipe `sketch` draws a wobbly box, circle, line, arrow or polygon, with shading if you give it a `fill`. Use it for lessons, stories and friendly brands, not for luxury or serious news.
5. Any outline of your own: `graphics.newShape` with a stroke, then keyframe `trim_end` from 0 to 100 with `graphics.set`. Move `trim_start` too, and only a piece runs along the outline. `open` true leaves the last side out.
6. Freehand line on a picture: `write_on`, with `brush` keyframed along the path. Start with few points.
7. A reveal that looks drawn: place the finished line as a picture and open it with a mask or the `linear_wipe` transition.
8. Add a soft pen or tick sound only when it suits the style.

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

`draw_line` joins its points with straight pieces, and it and `sketch` stay where they are when the picture under it moves. Outlines of letters and of imported pictures can't be drawn along their path.

## Done when

The line ends exactly at its target, with its word, in one consistent style.

## Related skills

- [F24 Pivot point](../f24-pivot-point/SKILL.md)
- [F33 Staggered entrances](../f33-stagger/SKILL.md)
- [F35 Counters and charts](../f35-counters-and-charts/SKILL.md)
- [F38 Callouts and pointers](../f38-callouts/SKILL.md)
- [Map animation](../map-animation/SKILL.md)
- [Whiteboard drawing](../whiteboard-drawing/SKILL.md)
- [Diagrams and flowcharts](../diagram-animation/SKILL.md)
