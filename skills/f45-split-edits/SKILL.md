---
name: f45-split-edits
description: "Let sound and picture change at different moments: hear the next scene early, or keep a voice running over the next picture. Use for conversations, B-roll and smooth scene changes."
---

# F45 · J-cuts and L-cuts

## Goal

The ear leads the eye across the cut, so the join disappears.

## When to use it

- J-cut (sound first): the next person's answer, a new place, building curiosity.
- L-cut (sound stays): show what the speaker describes, or a listener's reaction.
- Not at a hard break, a punchline or a chapter change. Those want both to change together.

## Look first

1. `get_project` for both clips and their linked sound. Is there spare sound beyond the cut? Without it, nothing can be extended.
2. `get_transcript`: is there a word in that spare part? Extending over a stray word doubles the speech.

## Steps

1. Make the straight cut first, exact and gap-free.
2. J-cut: extend the start of the next clip's sound to the left with `timeline.trim`, `edge` "in", `linked` false, negative `deltaFrames`. Put that sound on another audio track if it would overwrite the last words.
3. L-cut: extend the end of the first clip's sound to the right, `edge` "out", `linked` false. Or move only the picture cut with `timeline.roll` and `followLinks` false.
4. For B-roll over a voice, nothing needs splitting: lay the picture on V2 and leave the voice alone (F11).
5. Add a short fade where the sound now starts or ends: `sequence.applyAudioTransition`, `constant_power`, 3 to 6 frames.
6. Never slide linked sound sideways. Only its edges move, or the lips stop matching.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Conversation | 6 to 15 frames at 30 fps | 3 to 8 frames |
| New scene, sound first | 0.5 to 1.5 s | 0.2 to 0.5 s |
| Voice over supporting shots | As long as needed | As long as needed |
| Less than this isn't noticed | 3 frames | 2 frames |

## What separates good from poor

- Vary the amount and the direction. The same offset on each cut becomes a pattern.
- Two voices don't overlap by accident. A planned interruption is fine.
- The room sound changes softly between places (F12).
- In interviews, show the listener at the important moment, not always the speaker.

## Check

`look` at the speaker's mouth 1 second after the cut and compare it with the word at that time. `listen` through the overlap for doubled speech or a sudden step. Read clip starts back: picture and sound still have the same source offset.

## Limits today

There is no recipe for this. It is made with trims, and it only works if the source has spare sound.

## Done when

Lips match, no word is doubled, and the sound crosses the cut without a step.

## Related skills

- [F11 Main speech and B-roll](../f11-main-and-supporting-shots/SKILL.md)
- [F12 Room tone](../f12-room-tone/SKILL.md)
- [F44 Hard cuts](../f44-hard-cuts/SKILL.md)
- [F76 Music under speech](../f76-ducking/SKILL.md)
- [F80 Micro-fades and crossfades](../f80-micro-fades/SKILL.md)
