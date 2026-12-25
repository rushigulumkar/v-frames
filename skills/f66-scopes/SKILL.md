---
name: f66-scopes
description: "Judge exposure, colour balance and clipping with numbers instead of trust in the eye. Use before, during and after each colour change."
---

# F66 · Reading colour measurements

## Goal

Decisions rest on a measurement and a look, never on only one of them.

## When to use it

- Before the first change, after each change, and across cuts.
- When you and the person disagree about a colour: the numbers help both.

## Look first

Choose honest moments: not a transition, not a frame full of graphics. Use the same second for before and after.

## Steps

1. `measure_colour` with the `second`. It returns levels for red, green and blue, clipping and the overall tint.
2. Read brightness first: where are the darkest and the brightest parts? Is a large area stuck at either end?
3. Read red, green and blue in the dark, middle and bright parts. On neutral things they should be nearly equal. Blue higher in the dark part means blue shadows.
4. Read the clipping for each colour. One clipped colour, such as red, loses detail even if the brightness is fine.
5. `look` at the same second and ask what in the picture explains the numbers. A blue wall isn't a colour cast. Measure again with the `area` of something white or grey: only there does a difference between red, green and blue prove a cast.
6. Change one thing, measure again, `compare`.
7. A person can open "Colour graphs" in the player to see the waveform, parade and colour circle.

## Starting values

| Reading | Healthy for most scenes |
|---|---|
| Darkest parts | 0 to 5% |
| Brightest parts with detail | 85 to 96% |
| Clipped area, `burntOutPercentOfArea` | Under 0.5% of the picture, except lamps and sun |
| Red, green, blue on neutral things | Within 3% |
| Difference across a cut in one scene | Under 3 to 5% |

These are the same for long-form and short-form. Night, snow and silhouettes break them on purpose.

## What separates good from poor

- Numbers find faults. They don't find beauty.
- A foggy morning shouldn't be stretched to full black and white.
- Measure 3 moments in long shots. Light changes.
- Your impression of a small picture is weak for fine differences. This is why the reading exists.

## Check

After the last colour step, go through each scene with one reading per shot and write down the exceptions with a reason for each.

## Limits today

You choose the `area`. The levels in the dark, middle and bright parts are only for the whole frame, and no number tells you whether a face looks right.

## Done when

Every graded shot has a reading before and after, no unexplained clipping remains, and exceptions have a reason.

## Related skills

- [F54 Exposure and contrast](../f54-exposure-and-contrast/SKILL.md)
- [F61 White balance](../f61-white-balance/SKILL.md)
- [F62 Shot matching](../f62-shot-matching/SKILL.md)
- [F63 Colour density and saturation](../f63-colour-density/SKILL.md)
- [F92 Colour tags and brightness shift](../f92-colour-tags/SKILL.md)
