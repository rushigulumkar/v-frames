---
name: f35-counters-and-charts
description: "Show numbers that count up, bars that grow and data that builds step by step. Use for results, prices, comparisons, growth and proof in hooks."
---

# F35 · Counters and charts

## Goal

One number or comparison is understood in a second, and it is true.

## When to use it

- A figure is the proof of the claim.
- Not when the number is trivial, unsure or without a source. A big animated number makes a weak fact look strong.

## Look first

1. Get the exact figure, its unit, its time range and its source from the person. Never invent or round upwards.
2. Find the word in the transcript where the number is spoken.
3. Choose the form: one figure, a counter. Two to six values, bars. A change over time, a line supplied as a picture.

## Steps

1. Counter: recipe `counter` with `from`, `to`, `prefix`, `suffix`, `start` and `seconds`. It counts for 60% of its time, at most 2 s, slows down and rests on the final number.
2. Time it so the final number is reached as the voice finishes saying it: `start` = spoken end − counting time.
3. Bars: recipe `bar_chart` with `bars` (`label`, `value`), `start`, `seconds` and `color`. Order them largest first, or in time order.
4. Bars with pencil shading: one recipe `sketch` with "box" and `fill` for each bar. All stand on the same line, and you work out each height from its value yourself. Keep `wobble` at 1 or less.
5. Say what is measured. Add a short label with `graphics.newText`: "Orders per month, 2025".
6. Highlight only the bar that matters.
7. Put the source in small text for facts that need proof (F42).
8. A quiet rising tick can go with the count, and a soft hit on the final number.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Counting time | 1 to 2 s | 0.6 to 1.2 s |
| Final number stays | 1.5 s or more | 1 s or more |
| Bars | 3 to 6 | 2 to 4 |
| Number size | 12 to 20% of the short side | 16 to 24% |

## What separates good from poor

- Bars start at zero. A cut-off base is a lie.
- "12,500" is easier than "12500". Use the viewer's number style.
- Digits don't jump sideways while counting. Use equal-width figures or centre the text.
- Start from a meaningful number, not always 0: from last year's value to this year's.

## Check

`look` at the final frame: the number equals the source, digit by digit, including its unit. Compare bar lengths with the ratio of the values. `compare` isn't enough here, so read it aloud against the brief.

## Limits today

There is no recipe for a line chart or a map, and no live data. The skills `maths-animation` and `map-animation` show how to draw them. The counter is centred, so other places need `position` changes afterwards.

## Done when

The final values equal the source, the unit is visible, and the result stays long enough to read.

## Related skills

- [F21 Easing and speed graphs](../f21-easing/SKILL.md)
- [F24 Pivot point](../f24-pivot-point/SKILL.md)
- [F31 Lines that draw themselves](../f31-drawn-lines/SKILL.md)
- [F33 Staggered entrances](../f33-stagger/SKILL.md)
- [F42 End cards, watermarks and calls to action](../f42-end-cards-and-marks/SKILL.md)
- [F74 Small sound effects](../f74-sound-effects/SKILL.md)
- [Animated infographic](../animated-infographic/SKILL.md)
- [Formulas and graphs](../maths-animation/SKILL.md)
- [Map animation](../map-animation/SKILL.md)
- [Year in review and personal recap](../year-in-review/SKILL.md)
- [Countdown timer](../countdown-timer/SKILL.md)
