---
name: map-animation
description: "Show places on a map with pins that drop, routes that draw themselves, highlighted regions and a slow zoom. Use for travel, history, news, deliveries and any story where the place matters."
---

# Map animation

Category: Animations

## Goal

The viewer knows where it happens and in which order, after one look.

## When to use it

- A route, a spread, a distance or several places that belong together.
- Not for one well-known city. A name banner (F37) is quicker.
- People say: show the route, where we travelled, from Pune to Goa, countries on a map.

## Look first

1. v-frames has no maps of its own. Ask the person for a map picture, as large as possible and without small labels, and note its source and licence (F96).
2. `look` at it and note each place as [across, down] from 0 to 1. Check every position against a second landmark, such as a coast or a river.
3. Write the places in the order the voice names them.

## Steps

1. Place the map on V1 with recipe `place` and let it fill the frame.
2. Pin: `graphics.newShape` with `shape` "ellipse" at the place, or a drop made of `points`. Let it fall about 5% of the height in 8 frames and settle (F22), or use recipe `pop_in`.
3. Label: `graphics.newText` beside the pin, 4 to 6 frames later, with a `background` so it can be read on any colour.
4. Route: recipe `draw_line` with `points` along the way. Add points to follow roads or bend a flight path. Start when the first pin has landed and set `draw` so the line arrives as the voice says the second place.
5. Region: trace it as a "path" with `points`, fill it in the accent colour at 35 to 50% `opacity`, and fade it in. Darken the rest with an adjustment layer if it still competes.
6. Camera: put map, pins, lines and labels in one clip with recipe `group`, then zoom that group with recipe `push_in`, or keyframe `motion` → `scale` and `position`. Moved apart, the pins would slide off their places.
7. A drawn look: recipe `sketch` with `shape` "line" for the route, and "polygon" with a `fill` for a region. Its shading lets the map show through.
8. A paper style: `posterize_time` at 12 on pins and lines only, never on the map (F34).

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Places in one scene | 3 to 6 | 2 to 4 |
| Pin arrives in | 8 to 12 frames | 6 to 8 frames |
| Route | 0.8 to 2 s | 0.5 to 1.2 s |
| Zoom | 10 to 40% over 3 to 5 s | 10 to 30% over 1.5 to 3 s |
| Rest on the full picture | 1.5 s | 1 s |

## What separates good from poor

- One thing moves at a time: camera, then pin, then route.
- One colour means one thing through the whole video.
- Old pins stay, smaller or paler, so the way can be followed.
- Labels stay level and never cover the next place.

## Check

`look` after each pin and at the end of the zoom: every pin still sits on its place, and the map is sharp at its closest point. Compare all place names with the brief.

## Limits today

No live maps, no satellite flights and no search for places: the picture and the positions are yours to supply and check. Borders are drawn by hand with `points`, so they are simplified. Say so when exact borders matter.

## Done when

Places, order and names are right, nothing slides on the map, and the last picture shows the whole way.

## Related skills

- [F31 Lines that draw themselves](../f31-drawn-lines/SKILL.md)
- [F35 Counters and charts](../f35-counters-and-charts/SKILL.md)
- [F07 Slow zoom and push-in](../f07-slow-zoom/SKILL.md)
- [F25 Moving things together](../f25-linked-movement/SKILL.md)
- [F34 Stop-motion look](../f34-stepped-motion/SKILL.md)
- [F96 Licences, credits, AI labels and video details](../f96-rights-and-details/SKILL.md)
- [Design themes](../themes/SKILL.md)
