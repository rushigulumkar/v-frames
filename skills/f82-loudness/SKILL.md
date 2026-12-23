---
name: f82-loudness
description: "Bring the finished sound to the right level for platforms, with safe peaks, and check that it works on one phone speaker. Use as the last sound step and after every export."
---

# F82 · Loudness, peaks and mono safety

## Goal

As loud as other videos, never distorted, and complete on a phone.

## When to use it

- After all cuts, levels, effects and music are final.
- Again on the exported file, because encoding can raise peaks.

## Look first

`listen` to the whole timeline in parts. Is the voice steady? Where are the loudest moments? Fix single problems first. A global change can't balance a bad mix.

## Steps

1. Balance: voice first, then music (F76), then effects (F74).
2. Bring the voice to its level: `essentialSound.autoMatch` with `target`.
3. Limiter as the last effect on the mix: `mixer.addInsert`, `strip` "Mix", `effect` "hard_limiter", then `max` −1.5 through `mixer.setInsert`.
4. Ask the person to export, and read the finished-file check: loudness, loudest moment, phone speaker, missing sound.
5. Too quiet or too loud: change the level by the difference. At −18 LUFS with a goal of −14, raise by 4 dB. If the limiter then works hard, reduce peaks with compression first (F78).
6. "Disappears on one speaker": find the stereo clip that causes it, usually wide music or a badly wired recording. Lower `stereo_width`, or use one side of it with `fill_left` or `fill_right`.
7. Export again and check again.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Whole video | −14 LUFS, ±1 | −14 to −16 LUFS |
| True peak | −1 dBTP or lower | −1 dBTP or lower |
| Speech target for `essentialSound.autoMatch` | −16 to −15 | −15 to −14 |
| Loss in mono | Under 3 dB | Under 3 dB |

Broadcast and cinema have their own rules. Ask for the delivery sheet.

## What separates good from poor

- Loudness is an average. A video with long silences measures quieter than its speech feels.
- Pushing above the goal gains nothing: platforms turn it down again.
- Deep bass alone doesn't exist on a phone. Important sounds need middle tones.

## Check

Use the finished-file check. It passes −17 to −12 LUFS and peaks up to −0.5 dB, which is wider than the goals here, so compare the numbers yourself. The person listens once on a phone.

## Limits today

Loudness in LUFS is measured only on the exported file. The peak it gives is the highest sample, not the true peak between samples, so leave extra room.

## Done when

The exported file is inside the target, peaks have room, the mono check passes, and somebody listened on a phone.

## Related skills

- [F76 Music under speech](../f76-ducking/SKILL.md)
- [F78 Compression and limiting](../f78-compression-and-limiting/SKILL.md)
- [F93 Keyframe spacing and sound format](../f93-seek-and-sound-specs/SKILL.md)
- [F97 Final end-to-end check](../f97-final-check/SKILL.md)
