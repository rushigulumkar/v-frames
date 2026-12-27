---
name: f16-transparent-assets
description: "Use pictures and videos with see-through areas, and mattes that control what shows. Use for logos, stickers, icons, smoke, animated overlays, text filled with video, and shaped reveals."
---

# F16 · Transparent assets and mattes

## Goal

Cut-out material sits in the scene with clean edges, and reveals follow the shape exactly.

## When to use it

- Adding a logo, icon, sticker, cut-out photo or effect clip.
- Showing footage inside text or a shape.
- Not for a file with a painted white or checkerboard background. Ask for a real transparent file.

## Look first

1. `look` at the item itself and then on the timeline over a bright and a dark shot.
2. Check its size with `study_material`. A 200-pixel icon can't fill a third of a 4K frame.

## Steps

1. Place it on a free track above the footage with recipe `place` and `onto`, such as "V3".
2. Recipe `place` fills the frame by default. Set the real size with `motion` → `scale` and the place with `position`.
3. Give it an entrance: recipe `pop_in` for stickers, a short fade for logos (F22, F33).
4. Light effects on black, such as sparks or smoke: set `opacity` → `blend` to "Screen" instead of cutting them out.
5. Matte: put the shape or text on a track above the footage, apply `track_matte` to the footage, set `matte` to the track of the shape, and choose Matte Alpha for see-through files or Matte Luma for black-and-white ones. Use `reverse` to swap inside and outside.
6. A thin white or dark line around the cut-out: pull the edge in a little with a mask (F70) or ask for a cleaner file.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Corner logo width | 6 to 10% of the frame | 10 to 16% |
| Icon beside text | 1 to 1.5 times the text height | 1.2 to 2 times |
| Sticker on screen | 1 to 3 s | 0.6 to 2 s |
| Soft shadow | `opacity` 30 to 45, `softness` 20 to 40 | Same |

## What separates good from poor

- A cut-out gets light and shadow that fit the shot: `drop_shadow` with a direction like the real light.
- Never stretch a logo, change its colours or redraw it. Use the supplied file.
- Icons in one video share one style and line weight.
- Transparent video keeps its frame rate; mixing 12 and 60 fps stickers looks accidental.

## Check

`look` over the brightest and the darkest frame it touches. Zoom your attention to the edges: no fringe, no box. Check the last frame: nothing should vanish suddenly unless it is on a cut.

## Limits today

v-frames can cut out people by itself (F27), but no objects: ask for a file with transparency for those. An export with transparency needs the ProRes 4444 choice, and only if the export window offers it; otherwise keep the layer inside the video.

## Done when

Edges are clean on light and dark, sizes and colours match the original asset, and mattes show exactly the intended part.

## Related skills

- [F27 Cutting out a person or object](../f27-person-cutout/SKILL.md)
- [F39 Backing pills, glass cards and shadows](../f39-text-backing/SKILL.md)
- [F42 End cards, watermarks and calls to action](../f42-end-cards-and-marks/SKILL.md)
- [F68 Blend modes](../f68-blend-modes/SKILL.md)
- [F70 Mask feather and edge choke](../f70-mask-edges/SKILL.md)
- [F96 Licences, credits, AI labels and video details](../f96-rights-and-details/SKILL.md)
- [Photo to pencil sketch](../photo-to-sketch/SKILL.md)
