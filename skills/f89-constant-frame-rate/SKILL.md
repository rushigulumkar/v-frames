---
name: f89-constant-frame-rate
description: "Keep sound and picture together when phones or screen recorders changed their frame rate while recording. Use for phone clips, screen recordings, video calls and game captures."
---

# F89 · Variable to constant frame rate

## Goal

Lips match the words at the beginning, in the middle and at the end.

## When to use it

- Any phone or screen recording longer than about a minute.
- A clip that starts in sync and drifts later. That is the typical sign.
- A constant offset from the first second is a different fault: see steps 5 and 6.

## Look first

1. `study_material`: `frameRateChanges` says that the speed changed while recording, and between which rates. Odd rates such as 29.87 or 58.3 suggest the same.
2. Find three clear sync points: a clap, a word starting with p or b (closed lips), a key press. One near the start, one in the middle, one near the end.

## Steps

1. Import normally. The engine reads each frame's real time from the file, so most files need nothing.
2. Test it: at each sync point, `look` at 3 neighbouring frames and compare them with the word's time in the transcript.
3. In sync at all three: done. Save that with `remember`.
4. Drift that grows: ask the person to convert the file to a constant frame rate with a tool they trust, and add it again as a new material. Then replace the clip.
5. A gap of 1 or 2 frames: leave it. Nobody notices it, and lips judged from stills are easily wrong by that much, so a "repair" can do harm. Say what you saw, and let the person watch those seconds.
6. Constant offset of 3 frames or more, the same at every point: unlink and move only the sound by whole frames with `timeline.move` and `linked` false, then check again at all three points.
7. Do this before cutting. Repairing 80 pieces later is miserable.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Sound early, still unnoticed | Up to about 1 frame | Up to 1 frame |
| Sound late, still unnoticed | Up to about 2 frames | Up to 2 frames |
| Test points | 3, plus 1 every 10 minutes | 2 or 3 |
| Project rate | The nearest common rate | 30 or 60 |

## What separates good from poor

- Test the longest clip. Drift grows with time.
- For recordings of the same event on two devices, each one can drift alone (F95).
- Don't hide drift by cutting the sound into pieces, unless there is no other way.
- Set phones and recorders to a fixed rate next time, if they offer it.

## Check

After the final cut, repeat the test at the start, middle and end of the timeline. After export, the finished-file check compares the length. Sync itself needs eyes and ears.

## Limits today

`frameRateChanges` is only known for MP4 and MOV files, and v-frames has no converter. No automatic lip-sync check exists: you see stills, so the person has to watch the lips.

## Done when

Three points or more are in sync in the edit, and the person confirmed the end of the exported file.

## Related skills

- [F05 Shutter and natural motion blur](../f05-natural-motion-blur/SKILL.md)
- [F88 Resolution, ratio and frame rate](../f88-size-and-frame-rate/SKILL.md)
- [F95 Cut stages and multicam sync](../f95-cut-stages/SKILL.md)
- [F97 Final end-to-end check](../f97-final-check/SKILL.md)
- [H04 Source time and edit time](../h04-time-mapping/SKILL.md)
