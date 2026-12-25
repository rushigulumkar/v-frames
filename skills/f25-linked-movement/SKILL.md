---
name: f25-linked-movement
description: "Make several layers move, zoom or shake as one while keeping their own small animations. Use for a caption with its background and icon, a diagram the camera travels through, or a stacked card."
---

# F25 · Moving things together

## Goal

Parts that belong together behave like one object.

## When to use it

- Text, backing shape and icon enter as one.
- A camera-like move over a flowchart or map.
- Not when parts have separate jobs or leave at different times.

## Look first

`get_project`: are the parts layers in one graphic, or separate clips on separate tracks? One graphic is already one object. Separate clips need a controller or a group.

## Steps

1. Simple case: build the parts as layers of one graphic. Add each new layer with `graphics.newText` or `graphics.newShape` and the same `clip` id. Then animate that clip's `motion`.
2. Keep a backing shape fitted to changing text with `graphics.pin`: the shape's `layer`, `to` the text layer, `edges` "all".
3. Separate clips on their own tracks: recipe `controller` {clips} adds one invisible clip that they all follow. Change or keyframe only its `motion`: they move, turn and grow around its middle, and each keeps its own animation. Recipe `release_controller` {clips} ends that.
4. If the parts also need one shared effect, mask or opacity, use recipe `group` (F14) and animate the group.
5. Small inner moves come first, inside the graphic or group. The shared move comes after, on the outside.
6. Travelling through a diagram: build it large in one graphic or picture, group it, then keyframe the group's `position` and `scale` from one node to the next. Hold on each node long enough to read it.
7. Centre a node at [x, y] of the diagram: the wanted `position` is the frame centre minus (node − diagram centre) × `scale` / 100.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Move between nodes | 0.7 to 1.2 s | 0.4 to 0.7 s |
| Hold on a node | 2 s or reading time | 1.2 s or reading time |
| Zoom on a node | 150 to 250% | 180 to 300% |

## What separates good from poor

- The source is large enough for the closest view. Text and shapes made here stay sharp inside a graphic; pictures don't.
- One shared move at a time. Zoom, turn and shake together confuse.
- Return to the whole diagram at the end, so the viewer sees how the parts connect.

## Check

`look` at each stop: the right node is centred, readable and not cut. `look` halfway: the parts have kept their distances.

## Limits today

A controller passes on position, size and turn, not opacity or effects. Only whole clips can follow it, not single layers of a graphic. To change the inside of a group, the person has to open it from the list of videos at the top.

## Done when

All parts keep their relation through the whole move, and each stop can be read.

## Related skills

- [F14 Grouped clips (nested sequences)](../f14-grouped-clips/SKILL.md)
- [F20 Keyframes](../f20-keyframes/SKILL.md)
- [F24 Pivot point](../f24-pivot-point/SKILL.md)
- [F28 Parallax and depth layers](../f28-depth-layers/SKILL.md)
- [F38 Callouts and pointers](../f38-callouts/SKILL.md)
