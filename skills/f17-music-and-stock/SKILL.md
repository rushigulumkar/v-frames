---
name: f17-music-and-stock
description: "Choose, check and use outside material: stock shots, music, separate music parts and sound effects. Use when the person's own material leaves a gap or when music must support speech."
---

# F17 · Stock footage, music stems and effect packs

## Goal

Every outside file fits the story, is allowed to be used, and sounds or looks like it belongs.

## When to use it

- The plan has a gap that the person's footage can't fill.
- Picking music, or changing its parts under speech.
- Not to decorate. An unnecessary stock shot makes real footage feel fake too.

## Look first

1. `get_project` for the materials, and which have a source and licence.
2. `study_material` music to get tempo and loudest parts, and `find_beats` for exact beats.
3. For stock footage, check size, frame rate and whether its light fits the neighbours.

## Steps

1. List the gaps first, as exact requests: "2 s, hands typing, close, daylight". Ask the person to supply or approve files. For free stock, read [free-media](../free-media/SKILL.md) and follow it: `find_free_media` searches, and the person adds what they like.
2. Judge music by its job: mood, tempo, space for a voice, a clear start and a real ending. Choose the 30 seconds that have the right build, not always the beginning.
3. Shorten music by cutting on a bar line, or with `clip.remix` and the wanted `seconds`. `listen` across the join.
4. Separate parts: recipe `split_music` {clips} puts drums, bass, melody and vocals on their own tracks and switches the song off. Lower the melody or vocals under dense speech and keep the rhythm.
5. If the song can't be split: cut a gentle dip at 1 to 4 kHz with `parametric_eq` on the music, so the voice has room (F77), and use recipe `duck_music` (F76).
6. Match stock shots to your footage in colour and brightness (F62), and crop out watermarks only if the licence covers a clean copy. A watermark means it isn't licensed yet.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Music under speech | 18 to 24 dB below the voice | 14 to 20 dB below |
| Tracks used | One mood per chapter | One track |
| Stock share | Under 25% | Under 30% |
| Tempo | 70 to 110 bpm for explaining | 100 to 140 bpm |

## What separates good from poor

- Music changes when the story changes.
- Sung words don't compete with spoken words.
- Stock people aren't presented as real customers or staff.
- A trending sound inside an app may not be allowed for business accounts. Say so.

## Check

`listen` for speech covered by music. `check_edit` names each file without a noted source. Compare the stock shot with its neighbours using `measure_colour`.

## Limits today

There are six simple effects made by v-frames (recipe `sound_effect`). `find_free_media` finds stock videos only when the person has saved a free key for Pexels or Pixabay; `problems` says so when one is missing. The libraries limit searches, Openverse the most, so choose plain words. You see titles and sizes, not the works: ask the person to look. Videos come in Full HD. Pictures from Pixabay are often only 1280 pixels wide. `split_music` needs a free model that only the person can download, takes about half as long as the song, and leaves faint traces of the other parts. `silent` names parts the song doesn't have. `make_sound` makes an instrumental from words if the sound maker is installed. Made music has no singer and can end a few seconds early. You can't judge whether it is good: ask the person to listen.

## Done when

Each outside file has a purpose, a recorded source and licence, and matching level and colour.

## Related skills

- [F11 Main speech and B-roll](../f11-main-and-supporting-shots/SKILL.md)
- [F62 Shot matching](../f62-shot-matching/SKILL.md)
- [F74 Small sound effects](../f74-sound-effects/SKILL.md)
- [F76 Music under speech](../f76-ducking/SKILL.md)
- [F81 Cutting to the beat and musical endings](../f81-beat-sync/SKILL.md)
- [F96 Licences, credits, AI labels and video details](../f96-rights-and-details/SKILL.md)
