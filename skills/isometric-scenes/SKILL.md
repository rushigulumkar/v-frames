---
name: isometric-scenes
description: "Build small 3D-looking scenes from flat shapes: stacked layers, blocks, floors and parts that come apart. Use for software layers, buildings, products in parts and layered ideas."
---

# Block scenes seen from above

Category: Animations

## Goal

The scene looks solid, and its building order explains the idea.

## When to use it

- Things that lie on top of each other or fit into each other.
- Not for real objects that the camera must travel around.
- People say: 3D blocks, isometric building, city from above, layers of our software.

## Look first

Choose the parts, from the lowest to the highest, and one direction for the light. Write one colour for each part in three tones: light, middle and dark.

## Steps

1. All slanted edges follow one rule: 2 steps across, 1 step down. Never mix in another angle.
2. One block is three "path" shapes from `graphics.newShape` in one clip. With half width a, half depth a/2 and height h, the `points` are:
   - top: [0, −a/2], [a, 0], [0, a/2], [−a, 0], in the light tone;
   - left side: [−a, −a/2], [0, 0], [0, h], [−a, h − a/2], in the middle tone;
   - right side: the same as the left with a instead of −a, in the dark tone.
   The top's `position` is its middle; the `position` of both sides is the front corner of the top.
3. Stack from the bottom. A higher block needs a higher layer or track, and lies further up by its height.
4. Build: each block comes from about 10% higher, with a quick fade and a tiny overshoot, one after another.
5. Taking apart: move the clips up by growing distances. Putting together is the same in reverse.
6. Labels stand beside the stack, level, with a thin line (F38).
7. Life: recipe `group`, then a very slow move of the whole.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Blocks | 3 to 7 | 3 to 4 |
| Between blocks | 0.4 to 0.6 s, or their words | 0.2 to 0.4 s |
| Block width | 25 to 35% of the frame | 50 to 65% |
| Tones, light to dark | About 100, 75 and 55% bright | Same |
| Move of the whole | 1 to 2% | 1 to 2% |

## What separates good from poor

- The light comes from the same side on every block.
- Far things aren't smaller. That is what makes this style.
- Blocks move straight up and down, and are never made larger to look higher.
- Few blocks with much space.

## Check

`look` at each landing: no gap between the three faces, and no lower block over a higher one. While a block is fading in, the block behind shines through for a moment; keep that under 5 frames.

## Limits today

These are flat drawings. They can't turn, throw real shadows or show another side. `rotate_3d` tilts a flat picture, but doesn't make it solid.

## Done when

All angles and tones agree, and the building order matches the words.

## Related skills

- [F28 Parallax and depth layers](../f28-depth-layers/SKILL.md)
- [F32 Shape morphing](../f32-shape-change/SKILL.md)
- [F33 Staggered entrances](../f33-stagger/SKILL.md)
- [F22 Anticipation and overshoot](../f22-overshoot/SKILL.md)
- [Diagrams and flowcharts](../diagram-animation/SKILL.md)
- [Design themes](../themes/SKILL.md)
