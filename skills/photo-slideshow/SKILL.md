---
name: photo-slideshow
description: "Turn a set of photos into a film with order, music and a different slow move for each picture. Use for weddings, travel, birthdays, memories, portfolios and house tours."
---

# Photo slideshow

Category: Pacing, Structure & Retention

## Goal

It feels like a story, not like a folder.

## When to use it

- Ten to sixty photos, with or without short clips between them.
- For one photo use F07, and for depth in a photo F28.
- People say: wedding photos with music, birthday video from pictures, album of our trip, only have photos.

## Look first

1. `look` at every photo. Remove doubles, blurred ones and closed eyes, and tell the person which ones.
2. Note for each: who or what, upright or wide, where the face is, and its size.
3. Find an order: time, places, or from calm to lively. Mark the 3 strongest for the opening, the middle and the end.
4. `find_beats` for the music.

## Steps

1. Place the photos in order with recipe `cut_to_beat`, with several beats for each. It gives all the same time and fills the frame. For a strong photo that stays longer, move the later ones by whole beats.
2. Move each one slowly with recipe `push_in`, some in and some out. For a slide sideways, keyframe `motion` → `position` with the picture a little larger. Never the same move twice in a row.
3. Move towards the face, never away from it over the edge.
4. Upright photo in a wide video: show it whole with `clip.fitToFrame`, and put the same photo on the track below, filling the frame, with `gaussian_blur`. Never stretch, and don't cut heads.
5. Two or three related upright photos: recipe `split_screen`.
6. One kind of join: cuts on the beat, or short dissolves (F51). Black only between chapters.
7. Match brightness and colour of neighbours (F62). Old photos keep their look.
8. Title at the start, one closing picture, names and dates only if given. The music ends properly (F81).

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| One photo | 3 to 5 s | 1 to 2 s |
| Strong photo | 5 to 7 s | 2 to 3 s |
| Movement | 4 to 10% | 6 to 12% |
| Dissolve | 0.5 to 1 s | 0.2 to 0.3 s, or cuts |
| Length in all | 1.5 to 4 min | 15 to 40 s |

## What separates good from poor

- Large and small: place, people, detail, people.
- Faces look towards the next picture, not away from it (F86).
- The fastest part is in the middle, and the end is calm.
- Fewer photos, more feeling. Forty good ones beat a hundred.

## Check

`look` at the start and end of each move: no cut heads, no black edge, not soft. `check_edit` for gaps. Compare all names and dates with what was said.

## Limits today

v-frames doesn't sort by date or choose the best photo by itself. Your own look does. Small photos can't be made truly sharper.

## Done when

Every photo has a reason, no move repeats, and the last picture and the last note belong together.

## Related skills

- [F07 Slow zoom and push-in](../f07-slow-zoom/SKILL.md)
- [F28 Parallax and depth layers](../f28-depth-layers/SKILL.md)
- [F81 Cutting to the beat and musical endings](../f81-beat-sync/SKILL.md)
- [F51 Dissolves, fades and dips](../f51-dissolves-and-fades/SKILL.md)
- [F62 Shot matching](../f62-shot-matching/SKILL.md)
- [F86 Eye trace and continuity](../f86-eye-trace/SKILL.md)
- [H07 Whole-video shot assignment](../h07-shot-assignment/SKILL.md)
- [Design themes](../themes/SKILL.md)
- [Photo to pencil sketch](../photo-to-sketch/SKILL.md)
