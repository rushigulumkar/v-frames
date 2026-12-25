---
name: f80-micro-fades
description: "Put tiny fades on each sound cut so nothing clicks. Use after all cuts are done, and again after any later change."
---

# F80 · Micro-fades and crossfades

## Goal

The ear can't find a single edit.

## When to use it

- Every cut in speech, music, ambience and effects.
- Not on a drum hit or the first sound of a word, where a long fade would soften the start.

## Look first

`get_project`: how many sound clips are there, how short is the shortest, and which cuts already have a transition? `listen` around the cuts for sudden jumps in level.

## Steps

1. Recipe `smooth_sound_cuts`. It puts a 3-frame fade on each free edge of every sound clip and 1 frame where two pieces touch, and reports how many it did and how many it left alone.
2. Look at those left alone: clips shorter than the fade, or cuts that already have one.
3. For single cuts use `sequence.applyAudioTransition` with `clip`, `edge`, `frames` and "constant_power". For two pieces of the same steady sound, "constant_gain" can be more even.
4. Music joined to music: longer, and on a beat (F81).
5. Two different rooms: a longer crossfade of the ambience, not of the words.
6. If a word loses its first letter, shorten that fade to 1 frame or move the cut earlier.
7. Do it last. After later cuts, run the recipe again.

## Starting values

| Join | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Speech, free edge, at 30 fps | 2 to 4 frames | 1 to 3 frames |
| Speech, two pieces touching | 1 frame | 1 frame |
| Room tone and ambience | 6 to 20 frames | 4 to 10 frames |
| Music to music | 0.5 to 2 s, or a cut on the beat | 0.1 to 0.5 s |
| End of the video | 0.5 to 2 s | 0.1 to 0.5 s |

At 60 fps use double the frames.

## What separates good from poor

- Fades sit in the quiet beside the word, not in it.
- A crossfade needs spare sound on both sides. Check that no stray word is in there.
- The level doesn't dip in the middle of steady sounds.
- Clicks can also be inside the recording. Those need `declicker` (F79).

## Check

Read back the recipe's numbers: smoothed plus left alone equals all edges. `listen` for jumps. Read the first word after some cuts in the transcript, and ask the person to hear 3 of them.

## Limits today

The finished-file check has no click detector. It finds silence, peaks and loudness only.

## Done when

Each sound edge has a fade or a reason not to, no first letter is lost, and the recipe ran after the last cut.

## Related skills

- [F12 Room tone](../f12-room-tone/SKILL.md)
- [F44 Hard cuts](../f44-hard-cuts/SKILL.md)
- [F45 J-cuts and L-cuts](../f45-split-edits/SKILL.md)
- [F79 Voice cleaning](../f79-voice-clean-up/SKILL.md)
- [F81 Cutting to the beat and musical endings](../f81-beat-sync/SKILL.md)
