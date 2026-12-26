---
name: f93-seek-and-sound-specs
description: "Make the file easy to seek, stream and process, with standard sound. Use when a delivery sheet gives technical limits, or when a platform or player has problems with a file."
---

# F93 · Keyframe spacing and sound format

## Goal

The file starts quickly, jumps cleanly to any point, and keeps its sound quality after upload.

## When to use it

- Client or broadcast delivery sheets.
- Jumping in the video is slow or shows blocks.
- Sound drifts, or a platform refuses the file.

## Look first

1. Get the delivery sheet, if there is one. Read it line by line.
2. Which sample rates do the sources have? Music often has 44.1 kHz, video normally 48 kHz.
3. Is the project's sound set to 48,000? See `get_project`.

## Steps

1. Set the project sound to 48 kHz with `sequence.settings` and `sampleRate` 48000. Sources are converted once, at the end.
2. Deliver stereo for web video, even when the voice is mono. The voice then sits in the middle.
3. Leave the spacing of full pictures to the export's standard, unless a delivery sheet demands a number. Ask for 1 to 2 seconds in that case.
4. If the sheet asks for something the export window doesn't offer, export ProRes as a master and tell the person which final conversion is still needed.
5. Compare the finished file with the sheet: `finishedFileChecks` in `get_project` gives size, frame rate, data rate, colour marks, the time between full pictures and the sound format. Note each line: met, not met, can't be checked here.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Full picture every | 1 to 2 s | 1 to 2 s |
| Sound format | AAC-LC, stereo | AAC-LC, stereo |
| Sample rate | 48 kHz | 48 kHz |
| Sound data rate | 256 to 320 kbps | 256 to 320 kbps |

## What separates good from poor

- One sample rate through the whole project.
- Shorter spacing makes files larger or worse at the same data rate. Don't go under 1 second without need.
- Good sound data can't repair a poor recording, but low data can ruin a good one.

## Check

The person jumps to 5 places in the exported file: does it start cleanly each time? The finished-file check compares length, loudness and silence. Sync at the end shows sample rate trouble (F89).

## Limits today

By default an H.264 export has a full picture every 2 seconds and 320 kbps AAC sound. The export window has no field to change that. The finished-file check reports what the file really has.

## Done when

Sound is 48 kHz stereo, jumping works, and every line of a delivery sheet has an honest answer.

## Related skills

- [F82 Loudness, peaks and mono safety](../f82-loudness/SKILL.md)
- [F89 Variable to constant frame rate](../f89-constant-frame-rate/SKILL.md)
- [F90 Container, codec and bitrate](../f90-export-settings/SKILL.md)
- [F97 Final end-to-end check](../f97-final-check/SKILL.md)
