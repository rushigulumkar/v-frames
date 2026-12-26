---
name: f12-room-tone
description: "Fill cuts and gaps in speech with the quiet sound of the same room, so nothing drops into dead silence. Use after trimming speech, under pauses you add, and for L-cuts and J-cuts."
---

# F12 · Room tone

## Goal

The background sound never disappears. The viewer doesn't notice any edit in the voice.

## When to use it

- After cutting pauses or words, whenever there are gaps in the speech track.
- When you add a pause for effect.
- Not needed where a full music bed hides everything, and not between scenes that should sound different.

## Look first

1. `listen` across the cuts. A gap shows as a level far below the pauses in the speech.
2. `study_material` the main recording and read its quiet stretches. A stretch with breathing, chairs or traffic isn't clean.
3. If the voice was cleaned (F79), the room is quieter now. Room tone must get the same cleaning.

## Steps

1. Finish the speech cuts first. Any later change of timing opens new gaps.
2. Use recipe `room_tone`. It takes the quietest usable second of the main recording and fills the gaps between its clips: on A1, or on the first track where one recording stops and goes on. The answer names the track.
3. If the result repeats audibly, place a longer clean stretch by hand on another audio track with `timeline.place`, using `sourceIn`, `duration` and `video` false.
4. Run recipe `smooth_sound_cuts` so each join has a short fade.
5. If the speech clips have effects such as `denoise` or `parametric_eq`, apply the same ones to the new pieces.
6. For a recording with no clean second, use a soft ambience from the person's materials instead (F75), and say so.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Clean source piece | 2 to 5 s if you place it by hand | 1 to 2 s |
| Level | Same as the pauses in the speech | Same |
| Fade at each join | 3 frames | 2 to 3 frames |

## What separates good from poor

- Same room, same microphone, same day. Another room's silence sounds like a new place.
- Room tone isn't louder than the real pauses. You should miss it, not hear it.
- Two locations need two room tones, changed on the picture cut.

## Check

`listen` again over each filled gap: the level should sit near the speech pauses, with no drop to nothing. Ask the person to listen with headphones to two of the joins, and give the seconds.

## Limits today

The recipe fills the gaps of one track, using one second repeated. It refuses recordings where no part is quiet enough. You can't hear, only measure.

## Done when

No gap on the speech track falls to digital silence, and no repeat or step in level shows in the readings.

## Related skills

- [F45 J-cuts and L-cuts](../f45-split-edits/SKILL.md)
- [F75 Ambience and foley](../f75-ambience-and-foley/SKILL.md)
- [F79 Voice cleaning](../f79-voice-clean-up/SKILL.md)
- [F80 Micro-fades and crossfades](../f80-micro-fades/SKILL.md)
- [F85 Dead air, fillers and breaths](../f85-dead-air/SKILL.md)
