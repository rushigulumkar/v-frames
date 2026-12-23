---
name: f51-dissolves-and-fades
description: "Blend shots or pass through black or white to show time, mood or a new part. Use for section breaks, quiet montage, endings and memories."
---

# F51 · Dissolves, fades and dips

## Goal

The viewer understands that time or place has changed, without a word.

## When to use it

- Cross dissolve: time passes, or soft pictures flow into each other.
- Dip to black: a chapter ends. Dip to white: a flash, a memory, a jump in energy.
- Fade in and out: the start and end of the video.
- Not to hide a bad cut. The viewer then sees a bad cut slowly.

## Look first

1. Spare footage: half of the length is needed beyond the cut on each side. Without it the transition shows frozen frames or fails.
2. `look` at both frames laid over each other: two faces in the same place create a ghost.

## Steps

1. `sequence.applyVideoTransition` with `clip`, `edge`, `effect` and `frames`. Use "cross_dissolve", "film_dissolve", "dip_to_black", "dip_to_white" or "luma_fade".
2. Missing spare frames: trim both clips by half the length first, if the story allows it.
3. Give the sound its own fade: `sequence.applyAudioTransition` with "constant_power". Usually it is longer than the picture's.
4. Ending: fade the picture on the last clip with `edge` "out" and end the music with it (F81).
5. White flash in short videos: 3 to 5 frames on a beat, with a hit.
6. Fades of text and logos use `opacity` keyframes, not a transition.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Soft montage | 12 to 24 frames at 30 fps | 5 to 10 frames |
| Time passes | 20 to 45 frames | 8 to 15 frames |
| Dip between parts | 20 to 40 frames | 6 to 12 frames |
| End fade | 1 to 2 s | 0 to 0.5 s |
| Share of all joins | Under 10% | Under 5% |

## What separates good from poor

- One meaning for one transition through the whole video.
- Dissolves between a bright and a dark shot jump in the middle. Match them or use a dip.
- Moving camera shots dissolve well if they move the same way.
- Black lasts long enough to be a pause, or is so short that it is a blink. In between looks like an error.

## Check

`look` at the start, middle and end. No ghost face, no frozen frame, no leftover of a third shot. `check_edit` may report black: confirm that it is intended.

## Limits today

The finished-file check marks black longer than about 0.4 s. Tell the person when a dip is planned, so the warning is understood.

## Done when

Each dissolve or dip has one clear meaning, enough spare frames, and a clean middle.

## Related skills

- [F44 Hard cuts](../f44-hard-cuts/SKILL.md)
- [F48 Whip-pan transitions](../f48-whip-transitions/SKILL.md)
- [F80 Micro-fades and crossfades](../f80-micro-fades/SKILL.md)
- [F81 Cutting to the beat and musical endings](../f81-beat-sync/SKILL.md)
- [F87 Seamless loops](../f87-loops/SKILL.md)
