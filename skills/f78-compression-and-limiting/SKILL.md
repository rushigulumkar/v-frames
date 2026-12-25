---
name: f78-compression-and-limiting
description: "Even out quiet and loud speech and stop sudden peaks. Use on every voice after the equaliser, and as the last safety step before export."
---

# F78 · Compression and limiting

## Goal

The viewer sets the volume once and never touches it again.

## When to use it

- Speech that swings between whisper and laugh, several speakers, distance changes.
- Not to rescue clipped recordings. Distortion stays.
- Not twice at full strength on the same sound.

## Look first

`listen` through the whole voice. Note the quietest useful sentence, the loudest one, and any peak near 0. If one sentence alone is far too quiet, correct that clip first with `clip.audioGain`. If loud and quiet sentences are in one clip, set keyframes on `volume` → `level`, in the pauses and not inside a word.

## Steps

1. Bring clips to a similar level first: `essentialSound.setType` "dialogue" and then `essentialSound.autoMatch` with a `target`.
2. Apply `single_band_compressor` or `dynamics` to the voice clips. Set `threshold` so that only louder words are reduced.
3. Set `ratio`, `attack` and `release` as below. Slow enough to keep the start of words, fast enough to be done by the next one.
4. Make up the lost level with `output`.
5. Last: `hard_limiter` on the voice or the whole mix. `max` is the ceiling, `release` about 100. For the whole mix use `mixer.addInsert` with `strip` "Mix".
6. If the limiter works all the time, lower the level. It is a safety net, not a volume knob.
7. Measure loudness afterwards (F82).

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| `ratio` | 2 to 3 | 3 to 4 |
| `threshold` | About 6 dB below the loudest words | About 8 dB below |
| `attack` | 8 to 20 ms | 5 to 12 ms |
| `release` | 100 to 200 ms | 80 to 150 ms |
| Reduction on loud words | 3 to 6 dB | 4 to 8 dB |
| Limiter `max` | −1.5 dB | −1.5 dB |

## What separates good from poor

- Laughing is still louder than whispering, only less so.
- Breath and room noise don't rise between words. If they do, use a lower ratio, or clean first.
- Every speaker ends at the same level, not with the same settings.
- Two gentle steps sound better than one hard one.

## Check

`listen` again: quiet and loud sentences are now within about 6 dB of each other, and no reading is near 0. Compare two speakers in neighbouring sentences.

## Limits today

You can't see how many dB the compressor takes away at a given moment, and you can't hear pumping. Use moderate values and let the person listen.

## Done when

Speech level is steady, speakers match, peaks stay below the ceiling, and nothing sounds squeezed to the person.

## Related skills

- [F76 Music under speech](../f76-ducking/SKILL.md)
- [F77 Equaliser for voice](../f77-voice-eq/SKILL.md)
- [F79 Voice cleaning](../f79-voice-clean-up/SKILL.md)
- [F82 Loudness, peaks and mono safety](../f82-loudness/SKILL.md)
