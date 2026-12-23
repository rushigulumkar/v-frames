---
name: f81-beat-sync
description: "Align cuts and reveals with music, and end the music properly. Use for montages, intros, reels with strong music and every ending."
---

# F81 · Cutting to the beat and musical endings

## Goal

Picture and music feel made for each other, and the end sounds like an end.

## When to use it

- Montages, product shots, travel, sports, openings.
- Not in speech: words are never cut or squeezed to hit a beat.

## Look first

1. `find_beats` for the music: beat times and tempo.
2. `study_material` for its loudest seconds. That is usually the chorus or the drop.
3. Count the pictures: tempo and length tell you how many you need. At 120 bpm a beat is 0.5 s.

## Steps

1. Choose the part of the music first. Its drop should meet the most important picture.
2. Montage: recipe `cut_to_beat` with `items` in order, `music` and `beats_per_cut`.
3. Vary it afterwards. Hold the best picture for 2 or 4 beats, and make faster cuts just before the drop.
4. In speech videos, sync only free elements: B-roll changes, graphics, punch-ins between sentences. Move them to the next beat with `timeline.roll` or `timeline.move`.
5. The picture may change 1 or 2 frames before the beat, never after it.
6. Ending: find the last note or a bar line, cut there, and let it ring. If the song has no ending, put `studio_reverb` on the last short piece, or fade out.
7. Shorten a song to a length with `clip.remix`, and `listen` at the join.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Beats per picture | 4 to 8 | 1 to 4 |
| Share of cuts on a beat | 40 to 70% | 60 to 90% |
| Allowed distance | 2 frames at 30 fps | 1 frame |
| End fade | 1 to 3 s | 0.2 to 0.8 s |

## What separates good from poor

- Not every cut hits. Constant hitting becomes a machine.
- Strong beats get strong pictures: movement peaks, faces, reveals.
- Fast music can carry slow pictures. Cut every 4th beat then.
- The music never stops in the middle of a bar without a reason.

## Check

Compare cut times from `get_project` with the beat list and count how many are within the distance. `listen` to the last 3 seconds: the level falls smoothly. `check_edit` for clips that are too short.

## Limits today

Beats are found, but bars, drops and singing aren't marked. The loudest part is only a hint for the drop.

## Done when

Planned cuts are on their beats, no word was harmed, the best picture has the best moment, and the ending resolves.

## Related skills

- [F08 Camera shake](../f08-camera-shake/SKILL.md)
- [F17 Stock footage, music stems and effect packs](../f17-music-and-stock/SKILL.md)
- [F29 Speed changes and ramps](../f29-speed-ramp/SKILL.md)
- [F44 Hard cuts](../f44-hard-cuts/SKILL.md)
- [F80 Micro-fades and crossfades](../f80-micro-fades/SKILL.md)
- [F87 Seamless loops](../f87-loops/SKILL.md)
