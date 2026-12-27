---
name: diagram-animation
description: "Build a process, a system or a decision step by step with boxes, arrows and a moving dot. Use for how-it-works scenes, software, teams, money flows and causes with effects."
---

# Diagrams and flowcharts

Category: Animations

## Goal

The viewer follows one step after another and can explain the whole at the end.

## When to use it

- Parts that act on each other. The arrows carry the meaning.
- Not for a plain list (F33) and not for amounts (F35).
- People say: flowchart, our process step by step, how the system works, org chart.

## Look first

1. Write the parts and the arrows as a list: "Phone → Server: asks". Confirm it with the brief. Never add a step that nobody named.
2. Design the finished picture first, with all parts in their places. The animation only decides when each part appears.

## Steps

1. Boxes: `graphics.newShape` with "rectangle" and `corner_radius`, and the word on it with `graphics.newText`. Put both in one clip, so they move together.
2. Bring in the first box, then the arrow, then the next box: recipe `draw_line` with `arrow` true, ending just before the target.
3. Words on arrows come last, small and level.
4. Something travels: a small "ellipse" in its own clip, with `motion` → `position` keyframed along the same points as the line, at the same speed.
5. Focus: lower the parts that aren't meant to 35% `opacity` for the length of the sentence, then bring them back.
6. A diagram larger than the frame: recipe `group`, then move the group from part to part.
7. A friendly, hand-drawn diagram: recipe `sketch` for every box, circle and arrow instead, with the word on a `background` with `background_opacity` 100. Don't mix it with clean boxes.
8. Rest on the complete diagram.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Parts | 3 to 7 | 3 to 4, top to bottom |
| Box appears in | 6 to 10 frames | 4 to 8 frames |
| Arrow | 0.4 to 0.7 s | 0.3 to 0.5 s |
| Rest on each step | 0.5 to 1.5 s, or its sentence | 0.4 to 1 s |
| Rest at the end | 2 s | 1 s |

## What separates good from poor

- Everything flows one way: left to right, or down.
- Same kind of part, same shape and colour.
- An arrow never crosses a box or a word.
- One real example that travels through is clearer than a general scheme.

## Check

`look` at each step and at the end. Follow every arrow with your finger: right start, right end, right direction. Compare all words with the list.

## Limits today

Lines have straight pieces, and arrows don't hold on to boxes: if a box moves, move the arrow too. There is no import of diagram files; a picture of one can be opened part by part with `crop`.

## Done when

Every arrow is true, every step has its moment, and the last picture works as a poster.

## Related skills

- [F31 Lines that draw themselves](../f31-drawn-lines/SKILL.md)
- [F33 Staggered entrances](../f33-stagger/SKILL.md)
- [F35 Counters and charts](../f35-counters-and-charts/SKILL.md)
- [F38 Callouts and pointers](../f38-callouts/SKILL.md)
- [F25 Moving things together](../f25-linked-movement/SKILL.md)
- [Block scenes seen from above](../isometric-scenes/SKILL.md)
- [Design themes](../themes/SKILL.md)
- [Animated infographic](../animated-infographic/SKILL.md)
- [Explainer video](../explainer-video/SKILL.md)
- [Graphics over a talking person](../graphics-over-speech/SKILL.md)
- [Formulas and graphs](../maths-animation/SKILL.md)
