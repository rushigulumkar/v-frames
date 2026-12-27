---
name: f76-ducking
description: "Lower music automatically while somebody speaks and let it rise in the gaps. Use whenever music and voice share the timeline."
---

# F76 · Music under speech

## Goal

Every word is easy to understand, and the music still feels alive.

## When to use it

- Any mix of speech and music.
- Not when the music is already quiet and even through the whole video. A constant level is then calmer.
- People say: music is too loud when I speak, lower the music.

## Look first

1. `listen` to the speech parts, then to the music-only parts, and note the difference.
2. `get_transcript` for pauses. Pauses shorter than a second aren't worth raising the music.
3. Does the music have singing? Then it needs a lower level, or another part of the song.

## Steps

1. Bring the voice to its final level first (F78). Music follows the voice, not the reverse.
2. Set the music's base level with `clip.audioGain`.
3. Recipe `duck_music`. It marks speech and music and writes the volume changes.
4. Change the depth if needed: `essentialSound.set` on the music with `key` "ducking.reduceDb", then `essentialSound.generateDucking` again. `ducking.fadeS` sets the length of the fades.
5. After any later change in the speech, run it again. The old changes don't move along.
6. Make room as well as lowering: cut the music gently at 1 to 4 kHz (F77).
7. Let the music rise on purpose at the opening, between parts and at the end.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Music below the voice | 18 to 24 dB | 14 to 20 dB |
| Reduction while speaking | 8 to 12 dB | 6 to 10 dB |
| Going down | 0.2 to 0.4 s, before the word | 0.1 to 0.25 s |
| Coming back | 0.6 to 1.2 s | 0.3 to 0.6 s |
| Shortest gap worth rising for | 1.5 s | 0.8 s |

## What separates good from poor

- No pumping: the music doesn't jump up in every breath.
- The first word isn't covered. The fade ends before it.
- Sound effects and ambience are separate decisions, not part of this.
- A phone speaker makes music relatively louder in the voice range. When in doubt, go lower.

## Check

`listen` across three speech starts, three pauses and the loudest music part. The readings must show the difference above. Ask the person to test one part on a phone.

## Limits today

The reading shows total level each half second, not voice and music separately. Measure a speech-only and a music-only second and compare.

## Done when

Speech stands clearly above the music everywhere, changes are smooth, and the recipe was run after the last speech edit.

## Related skills

- [F17 Stock footage, music stems and effect packs](../f17-music-and-stock/SKILL.md)
- [F45 J-cuts and L-cuts](../f45-split-edits/SKILL.md)
- [F77 Equaliser for voice](../f77-voice-eq/SKILL.md)
- [F78 Compression and limiting](../f78-compression-and-limiting/SKILL.md)
- [F82 Loudness, peaks and mono safety](../f82-loudness/SKILL.md)
- [Voiceover from a script](../voiceover/SKILL.md)
