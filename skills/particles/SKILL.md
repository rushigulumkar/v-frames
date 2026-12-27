---
name: particles
description: "Add many small moving pieces for a celebration, weather, magic or a hit. Use for wins, sales, seasons and reveals, for a short moment."
---

# Confetti, snow and sparks

Category: Animations

## Goal

A short burst of feeling that never covers the message.

## When to use it

- A goal reached, a prize, a birthday, winter, a spark on impact.
- Not on serious subjects, and not as lasting decoration.
- People say: confetti, snow, sparkles, fireworks, hearts.

## Look first

1. Is there a clip of real confetti, snow or smoke in the materials, or can you find one with `find_free_media`? It looks better than anything drawn. On black, set `opacity` → `blend` to "Screen"; if it is see-through, just place it.
2. Find the exact second of the event, and the area that must stay clear.

## Steps

1. Without a clip, make three sheets, each one graphic clip: small pieces far away, middle, and large ones near.
2. Each sheet gets 10 to 14 pieces from `graphics.newShape`, spread unevenly from 0 to one frame height above the picture. The first uses `newClip`, the others the same `clip`.
3. Confetti: narrow "rectangle" pieces, each with its own `rotation` and one of 3 or 4 colours. Snow: white "ellipse" pieces with less `opacity`. Sparks: thin, bright lines.
4. Fall: keyframe each sheet's `motion` → `position` down in a straight line, the near sheet fastest. All pieces must have left the frame at the end.
5. Snow also drifts a little sideways and back. Confetti can use a small `wiggle`.
6. A burst: all pieces start at one point and fly out in 6 frames with `position` on each layer, then the sheet falls.
7. Place the sheets under the text, or keep the text's area free. Add one soft sound (F74).

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Pieces | 30 to 40 | 25 to 35 |
| Size | 0.7, 1.2 and 1.8% of the width | 1.2, 2 and 3% |
| Fall through the frame, far to near | 4, 3 and 2 s | 3, 2.2 and 1.6 s |
| Snow | Half as fast | Half as fast |
| Whole effect | 2 to 4 s | 1.5 to 2.5 s |

## What separates good from poor

- Three sizes and speeds give depth. One size looks like wallpaper.
- Uneven gaps. No rows.
- Colours come from the video's palette.
- It ends. The last piece leaves and the picture is calm.

## Check

`look` at the start, the fullest moment and the end. Faces and words are clear, and no piece hangs in the frame.

## Limits today

There is no particle generator: pieces don't meet, turn by themselves or follow wind. Hundreds of pieces are too many to build. Ask for a real clip then.

## Done when

The moment feels bigger, the message is still read, and nothing is left over.

## Related skills

- [F16 Transparent assets and mattes](../f16-transparent-assets/SKILL.md)
- [F17 Stock footage, music stems and effect packs](../f17-music-and-stock/SKILL.md)
- [F68 Blend modes](../f68-blend-modes/SKILL.md)
- [F74 Small sound effects](../f74-sound-effects/SKILL.md)
- [F28 Parallax and depth layers](../f28-depth-layers/SKILL.md)
- [F15 Texture overlays](../f15-texture-overlays/SKILL.md)
- [Free videos, pictures, music and sounds](../free-media/SKILL.md)
- [Design themes](../themes/SKILL.md)
- [Moving backgrounds](../moving-backgrounds/SKILL.md)
