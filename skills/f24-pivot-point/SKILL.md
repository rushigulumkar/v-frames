---
name: f24-pivot-point
description: "Set the point that an element grows, turns or swings from. Use for bars that grow upwards, hinged icons, badges in corners, speech bubbles and rotations that wobble off centre."
---

# F24 · Pivot point

## Goal

Movement comes from the place where the object would really be attached.

## When to use it

- A bar grows from its base, a line from its start, a sign swings from its nail.
- A sticker in a corner should open out of that corner.
- Not needed when the middle is the natural place, as for a round badge in the centre.

## Look first

Read `motion` → `anchor`, `position`, `scale` and `rotation`. The anchor is in pixels of the source picture. The position is in pixels of the video. Mixing them up makes the element jump.

## Steps

1. Choose the pivot in the source: for a 1000 × 600 picture, the bottom centre is [500, 600].
2. Work out where that same point is on screen now. Offset from the old anchor, times `scale` / 100, plus the old position. With rotation, turn that offset too.
3. Set `anchor` and `position` together in one `edit`, so the picture doesn't visibly move.
4. Now animate `scale` or `rotation`.
5. For growth in one direction only, set `uniform_scale` to false and animate only the height or `scale_width`.
6. Shape and text layers in a graphic: grow a bar by keyframing `size` and `position` together with `graphics.set`, as the bar chart recipe does.
7. For charts use recipe `bar_chart`: its bars already grow from the base.

## Starting values

| Element | Pivot |
|---|---|
| Vertical bar | Bottom centre |
| Underline, progress line | Left end |
| Speech bubble | Tip of the tail |
| Corner badge | The nearest corner |
| Pendulum, tag, sign | Top centre |
| Clock hand | Its lower end |

The same in long-form and short-form. Swings of 3 to 8 degrees are enough in either.

## What separates good from poor

- The pivot stays fixed on screen for the whole move. If it drifts, the numbers are wrong.
- Items of one kind share one kind of pivot.
- Text turned by a few degrees needs slightly more size to stay readable.

## Check

`compare` straight after step 3: before and after must be identical. Then `look` at the start, middle and end: the attached point hasn't moved.

## Limits today

There is no command that moves the pivot and corrects the position for you. You do the sum, so always compare.

## Done when

Changing the pivot caused no jump, and the attached point stays still through the move.

## Related skills

- [F20 Keyframes](../f20-keyframes/SKILL.md)
- [F22 Anticipation and overshoot](../f22-overshoot/SKILL.md)
- [F25 Moving things together](../f25-linked-movement/SKILL.md)
- [F31 Lines that draw themselves](../f31-drawn-lines/SKILL.md)
- [F35 Counters and charts](../f35-counters-and-charts/SKILL.md)
