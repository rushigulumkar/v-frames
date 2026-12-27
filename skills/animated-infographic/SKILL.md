---
name: animated-infographic
description: "Bring one designed page of icons, key numbers and short words to life in a clear order. Use for facts, survey results, tips and summaries that people may pause or save."
---

# Animated infographic

Category: Animations

## Goal

The viewer takes away one insight and three to five facts, and the last picture works alone.

## When to use it

- Several different facts that support one statement.
- Not for one number or one chart (F35), and not for a process (`diagram-animation`).
- People say: infographic with icons and numbers, statistics, facts about us, survey.

## Look first

1. Write the one statement on top. Every fact must support it; drop the others.
2. Collect number, unit and source for each fact. Without a source, ask.
3. Collect icons in one style with `find_graphics`, or take the person's own (F16).

## Steps

1. Design the finished page first and `look` at it while everything stands still. Only then animate.
2. Title first and alone. Rest for a second.
3. For each fact in order: icon with recipe `theme_icon`, brought in by `pop_in`, then the number, then its short label.
4. Count up the most important numbers with keyframes on `text`; the recipe `counter` always stands in the middle, so use it for a page with one number. Never count two at once.
5. "7 of 10 people": ten equal icons, seven change colour one after another. Set the old colour again one frame before each change, or it fades slowly from the beginning.
6. Join facts that lead to one another with recipe `draw_line`, drawn between the two.
7. Rest on the full page. Nothing moves.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Facts | 3 to 5 | 3, under each other |
| Each fact | 1.5 to 3 s, or its sentence | 1.2 to 2 s |
| Icon to number to label | 4 to 6 frames apart | 3 to 5 frames |
| Number size to label size | 3 to 1 | 3 to 1 |
| Rest at the end | 2 to 3 s | 1.5 to 2 s |

## What separates good from poor

- The order of appearing is the order of importance.
- One grid: icons, numbers and labels share their edges.
- Two colours and one accent. The accent marks only the main fact.
- Size shows truth: twice the amount isn't four times the area.

## Check

`look` at the last frame as if it were a poster. Compare each number, unit and source with the material, digit by digit.

## Limits today

There are no ready templates for a whole page. A page you like can be kept with `save_look`, title by title.

## Done when

A screenshot of the last frame would be worth sharing, and every number is proven.

## Related skills

- [F33 Staggered entrances](../f33-stagger/SKILL.md)
- [F35 Counters and charts](../f35-counters-and-charts/SKILL.md)
- [F22 Anticipation and overshoot](../f22-overshoot/SKILL.md)
- [F65 Colour harmony and split toning](../f65-colour-harmony/SKILL.md)
- [F16 Transparent assets and mattes](../f16-transparent-assets/SKILL.md)
- [Diagrams and flowcharts](../diagram-animation/SKILL.md)
- [Design themes](../themes/SKILL.md)
