---
name: f38-callouts
description: "Point at one exact area with a box, circle, underline, arrow, spotlight or zoom. Use in tutorials, screen recordings, documents, product details and reactions."
---

# F38 · Callouts and pointers

## Goal

The viewer finds the right detail at once and can read it on a phone.

## When to use it

- The words refer to something small or one item among many.
- Not when a close crop shows only that thing anyway.

## Look first

1. `look` at the exact second. Read where the target is as fractions: `x`, `y`, `width`, `height` from 0 to 1.
2. Does the page scroll or the camera move while it is pointed at? Then freeze the frame (F29) or track it (F26).
3. Is the target large enough? Text lower than about 2.5% of the frame height must be enlarged.

## Steps

1. Small target: zoom first with `scale` and `position` keyframes, hold still, then mark it. After the zoom, measure the area again.
2. Recipe `callout` with `mark`, `area`, `start`, `seconds` and `color`. Choose by job:
   - "box" for a field, a button or a paragraph.
   - "circle" for a face, an icon or a number.
   - "underline" for words.
   - "arrow" for one point in a busy picture.
   - "spotlight" to darken everything else.
3. A mark that looks drawn by a person: recipe `sketch` with "circle", "box" or "arrow" and a bright `color`, without `fill`, so the target stays clear. Good for teaching and reactions; for software and serious work keep `callout`.
4. Give the area a small margin, so the line doesn't touch the target.
5. Start with the word that names it, or 2 to 4 frames earlier.
6. Remove it before the next step begins. Return to the full view so the viewer stays oriented.
7. Add a short label when the reason isn't obvious.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Stays | 1.5 to 4 s | 0.8 to 2 s |
| Margin around the target | 1 to 2% of the width | 2 to 3% |
| Zoom for screens | 130 to 200% | 180 to 300% |
| Marks at once | 1 | 1 |

## What separates good from poor

- One mark style per video, or one per meaning: red box for wrong, green for right.
- Never point at private data. Cover names, emails and keys first (F26).
- Zooms land on the target in the centre and rest before the explanation starts.
- An arrow comes from the empty side and doesn't cross other content.

## Check

`look` after the entrance is finished: the mark encloses the right thing, all of it. Judge readability at phone size. Check the last frame before the callout leaves: the target hasn't moved.

## Limits today

Both recipes mark a fixed area. They don't follow scrolling or movement. There is no automatic search for a word on a screenshot.

## Done when

Each mark sits on the right target from the first to the last frame, and the detail is readable on a phone.

## Related skills

- [F07 Slow zoom and push-in](../f07-slow-zoom/SKILL.md)
- [F26 Motion and surface tracking](../f26-tracking/SKILL.md)
- [F29 Speed changes and ramps](../f29-speed-ramp/SKILL.md)
- [F31 Lines that draw themselves](../f31-drawn-lines/SKILL.md)
- [F43 Safe areas](../f43-safe-areas/SKILL.md)
- [Product demo from screenshots](../product-demo/SKILL.md)
