---
name: f94-track-order
description: "Keep the timeline readable with fixed lanes, clear names and markers. Use from the first clip onward, and as a tidy-up before handing the project over."
---

# F94 · Track order, markers and names

## Goal

Anyone, person or agent, understands the project in a minute.

## When to use it

- Always. It costs seconds now and saves hours later.
- Tidy before the approval, before handing over, and before copying a project as a template.

## Look first

`get_project`: which tracks exist, what is on them, which clips have camera names like "IMG_4821", and are there leftovers after the end?

## Steps

1. Use fixed lanes. Recipe `place` does this by itself: V1 main picture with sound on A1, A2 voiceover, A3 music, A4 effects. Put B-roll on V2, overlays on V3, text above, adjustment layers on top of what they change.
2. Name tracks with `timeline.setTrack` and `name`: "Main", "B-roll", "Text", "Voice", "Music", "Effects".
3. Name clips by content with `clip.rename`: "Close-up, hands kneading".
4. Add markers with `markers.add` for open questions, beats and notes to the person: `name`, `comment` and a fixed colour per meaning.
5. Chapters get `markers.addChapter` (F40).
6. Lock finished tracks with `timeline.setTrack` and `locked` true, and unlock them before the next change.
7. Remove empty tracks and hidden leftovers with `sequence.deleteTracks`, `video` "empty", `audio` "empty".
8. Give each edit a clear `label`. It becomes the entry in the undo history.

## Starting values

| Lane | Use |
|---|---|
| V1 and A1 | Main picture and its sound |
| V2 | Supporting shots |
| V3 | Overlays, pictures, stickers |
| V4 and higher | Text, captions, then shared look below them |
| A2, A3, A4 | Voiceover, music, effects |
| A5 | Ambience |

It is the same for long-form and short-form. Short videos simply use fewer lanes.

## What separates good from poor

- A track has one job. Music on the voice track breaks automatic lowering.
- Disabled clips aren't an archive. Delete them, or note why they stay.
- Marker colours have a meaning and are explained in the first marker.

## Check

Go through `get_project`: each clip is on its lane, no default names remain on important clips, nothing lies after the last picture, and no question marker is open.

## Limits today

No rule stops a clip on the wrong lane, and you can't put materials into folders from the chat.

## Done when

Lanes are clean, names speak for themselves, markers are answered, and the timeline ends where the video ends.

## Related skills

- [F14 Grouped clips (nested sequences)](../f14-grouped-clips/SKILL.md)
- [F40 Progress bars and chapter marks](../f40-progress/SKILL.md)
- [F95 Cut stages and multicam sync](../f95-cut-stages/SKILL.md)
- [F96 Licences, credits, AI labels and video details](../f96-rights-and-details/SKILL.md)
- [H12 Undo and history](../h12-undo-and-history/SKILL.md)
