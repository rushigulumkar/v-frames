---
name: maths-animation
description: "Explain maths, physics or statistics with axes, curves that draw themselves and formulas that change line by line. Use for lessons, exam help, science and data ideas."
---

# Formulas and graphs

Category: Animations

## Goal

The viewer sees why it is true, not only what the formula says.

## When to use it

- A relation, a function, a proof in steps, a geometric idea.
- Not for comparing a few numbers (F35).
- People say: explain a theorem, Pythagoras, equation, graph of a function, physics lesson.

## Look first

1. Work the whole example out and check it twice. A wrong sign ruins the video.
2. Choose the one picture that carries the idea: a graph, a triangle, an area.
3. Decide the scale: which numbers are at the left, right, top and bottom of the axes.

## Steps

1. Axes: two `draw_line` recipes with `arrow` true, then 3 to 5 numbers in small text.
2. Curve: calculate 30 to 60 points, turn each into [across, down] with your scale, and send them to recipe `draw_line`. Down is larger at the bottom, so turn the height round.
3. A point that moves on the curve: a small "ellipse" in its own clip, with `motion` → `position` keyframed through the same points.
4. Area or triangle: a "path" from `graphics.newShape` with 30 to 50% `opacity`, faded in after its outline. For a blackboard or notebook look, recipe `sketch` with "polygon" and `fill` does both; keep `wobble` at 0.5 or less where a length or angle matters.
5. Formula: `graphics.newText` with signs such as ×, √, π, ², ₁, ≤ and Σ. Each step of a proof gets its own line below the last one.
6. Colour ties things together: the letter in the formula has the colour of its line, with `graphics.setCharStyle`.
7. A changing value: recipe `counter`, or keyframes on `text`, while the picture changes with it.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Curve | 1 to 2 s | 0.6 to 1.2 s |
| New step | Every 3 to 6 s | Every 2 to 4 s |
| Formula lines at once | Up to 4 | Up to 3 |
| Colours with a meaning | 2 or 3 | 2 |
| Rest after an important step | 1 to 2 s | 0.7 s |

## What separates good from poor

- Picture first, formula second.
- Only the part that changes moves.
- One symbol, one colour, in the whole video.
- Silence after the key step gives time to think.

## Check

Put three known points into your scale and `look` whether the curve goes through them. Read every formula aloud, sign by sign.

## Limits today

There is no formula typesetting: large fractions, roots over long terms and matrices look poor as text. Ask the person for a see-through picture of them (F16). Formulas can't flow into one another; change them with a quick fade.

## Done when

All numbers are right, and the picture alone gives the idea.

## Related skills

- [F31 Lines that draw themselves](../f31-drawn-lines/SKILL.md)
- [F35 Counters and charts](../f35-counters-and-charts/SKILL.md)
- [F16 Transparent assets and mattes](../f16-transparent-assets/SKILL.md)
- [F33 Staggered entrances](../f33-stagger/SKILL.md)
- [Explainer video](../explainer-video/SKILL.md)
- [Diagrams and flowcharts](../diagram-animation/SKILL.md)
- [Design themes](../themes/SKILL.md)
