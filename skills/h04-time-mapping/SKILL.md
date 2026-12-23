---
name: h04-time-mapping
description: "Keep words, captions, markers and effects in the right place after cuts, moves and speed changes. Use whenever you convert a time, and after every change in timing."
---

# H04 · Source time and edit time

## Goal

The word, the picture and the caption still meet after the tenth edit.

## When to use it

- When turning a second in a file into a place in the edit, or back.
- After any trim, move, removed pause or speed change.

## Look first

Ask which clock a number belongs to. Source time counts from the start of the file. Edit time counts from the start of the video. A clip has a start in the edit and a start inside its source.

## Steps

1. Read the clip in `get_project`: `start` in the edit, its source start and its length.
2. Normal speed: edit time = clip start + (source time − source start).
3. Changed speed: edit time = clip start + (source time − source start) ÷ (speed / 100).
4. If the result lies outside the clip, that moment isn't in the edit. Don't place anything there.
5. Commands use ticks: seconds × 254016000000. Round to whole frames of the video.
6. Words already follow their clips, so prefer times from `get_transcript` over your own sums.
7. After a change in timing, repeat what was built from old times, in this order: captions, graphics on words, sound effects, ducking (F76), progress bar (F40), fades (F80), markers.
8. Read the project version again after every change. Old numbers are worthless.

## Starting values

| Thing | Allowed distance |
|---|---|
| Caption to its word | 2 frames |
| Graphic to its word | 3 frames |
| Sound effect to its event | 1 or 2 frames |
| Cut to a beat | 1 or 2 frames |

The same in long-form and short-form. Errors in long videos grow, so test near the end.

## What separates good from poor

- Make changes from the end to the start. Then earlier times stay valid.
- One removal shifts everything after it by the same amount. If only some things moved, something is unlinked.
- Write the clock next to the number in your notes: "source 31.2 s" or "edit 4.8 s".

## Check

Test three places: near the start, in the middle and near the end. Compare the word in the transcript, the caption, and the picture with `look`.

## Limits today

Graphics, sound effects and styled caption clips aren't tied to a word. If the speech moves without them, you must move them.

## Done when

All three test places agree within the values, and everything built from old times was repeated.

## Related skills

- [H08 One structured project](../h08-one-project/SKILL.md)
- [H11 Outdated edits](../h11-version-check/SKILL.md)
- [F20 Keyframes](../f20-keyframes/SKILL.md)
- [F29 Speed changes and ramps](../f29-speed-ramp/SKILL.md)
- [F36 Captions and subtitles](../f36-captions/SKILL.md)
- [F85 Dead air, fillers and breaths](../f85-dead-air/SKILL.md)
- [F89 Variable to constant frame rate](../f89-constant-frame-rate/SKILL.md)
