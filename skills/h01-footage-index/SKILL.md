---
name: h01-footage-index
description: "Study every file and write down what it shows, so any moment can be found again by time. Use when new material arrives and before planning any video."
---

# H01 · Footage index

## Goal

You can answer "where does she laugh?" with a file and a second, without opening everything again.

## When to use it

- Once for each new file, before the plan.
- Again only if the file was replaced.
- For a tiny job with one clip, two or three notes are enough.

## Look first

`get_project` lists the materials and the notes already saved. Read those notes first. Don't study a file twice.

## Steps

1. `study_material` for each file you may use. Keep the size, frame rate, shots, loudest parts, quiet stretches and tempo.
2. Speech: `get_transcript` with `item` gives the sentences of one file, also when it is not on the timeline. If there is none, call `speech_to_text`. For exact word times add `from` and `to`.
3. `look` at one moment per shot, up to 8 in one call. Long shots need the start, middle and end.
4. Write one note per useful moment with `remember`: `item`, `second`, the shot `size`, and a `text` in a fixed form: subject, action, direction, quality. "Hands fold dough, moves left, sharp, usable 12 to 16". Use plain words that a search would use.
5. Note faults as well: blur, wind noise, a logo, a face that must be hidden.
6. Mark the best moments with "BEST" at the start of the note, so they stand out in the list.
7. Later, search with `find_footage` instead of reading every note.
8. References, videos or pictures: note rhythm and style only, as [references](../references/SKILL.md) says. They never go into the edit.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Pictures per minute of footage | 4 to 8 | 8 to 15 |
| Notes per minute of footage | 1 to 3 | 2 to 5 |
| Best moments marked | 10 to 20 in total | 5 to 8 |

## What separates good from poor

- Describe what is visible, not what you guess. "Person in a red coat", not a name you assumed.
- Seconds are times in the source file, so later cuts don't make them wrong.
- The same words for the same thing: always "close-up", never sometimes "tight shot".
- A note that only says "nice shot" can't be found again.

## Check

Pick three notes and `look` at the file and second they name. They must show exactly that. Every material you plan to use has a note.

## Limits today

`find_footage` searches your notes, the spoken words and the file names, not the pictures themselves. Anything you didn't look at is unknown. The search names those files, so say so.

## Done when

Every usable file is described with exact seconds, faults are noted, and the best moments are marked.

## Related skills

- [H02 Look and listen on demand](../h02-look-and-listen/SKILL.md)
- [H03 Evidence memory](../h03-evidence-memory/SKILL.md)
- [H06 Story and shot plan](../h06-story-plan/SKILL.md)
- [F01 Shot size and framing](../f01-shot-size/SKILL.md)
- [F11 Main speech and B-roll](../f11-main-and-supporting-shots/SKILL.md)
