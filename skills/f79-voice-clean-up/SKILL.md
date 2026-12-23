---
name: f79-voice-clean-up
description: "Reduce hiss, hum, echo, sharp S sounds and background noise in speech. Use first in the sound chain, on recordings from untreated rooms, phones and streets."
---

# F79 · Voice cleaning

## Goal

The words are clear, and the voice still sounds human.

## When to use it

- Fans, air conditioning, mains hum, bathroom echo, street noise, hissing S.
- Not on clean recordings "to be safe". Every tool takes something away.

## Look first

1. `study_material`: its quiet stretches show the noise without speech.
2. `listen` there: how far is the noise below the voice? More than 40 dB: leave it alone. 20 to 40: gentle cleaning. Less than 15: expect damage, and look for another recording.
3. Name the fault. Constant hiss, low hum, echo, S sounds and passing cars need different tools.

## Steps

1. Work in this order: hum, noise, echo, S sounds. Then equaliser, then compression.
2. Hum: `dehummer` with `freq` 50 Hz or 60 Hz, depending on the country's mains power.
3. Constant noise: `denoise` with a low `amount`.
4. Echo: `dereverb` with a low `amount`. It is the most damaging one.
5. S sounds: `deesser` with `frequency` around 5000 to 8000 and a careful `reduction`.
6. Clicks: `declicker`. General help: `speech_enhance` with `mix` below 100, so some of the original stays.
7. Or use the simple switches: `essentialSound.setType` "dialogue", then `essentialSound.set` with keys such as "repair.noise.on" and "repair.noise.amount". Use one way only.
8. Give room tone the same treatment (F12).
9. Single noises between words: cut them out and fill with room tone.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| `denoise` `amount` | 15 to 35 | 20 to 45 |
| `dereverb` `amount` | 10 to 30 | 15 to 40 |
| `deesser` `reduction` | 3 to 6 dB | 4 to 8 dB |
| `speech_enhance` `mix` | 40 to 70 | 50 to 80 |

## What separates good from poor

- Some noise is natural. A voice from nowhere sounds false on a street.
- Warning signs: watery sound, missing word ends, lisping, changing background.
- Same cleaning through one scene, or each cut can be heard.
- Music can cover the rest. Don't clean to perfection what nobody will hear.

## Check

`listen` in the quiet stretches before and after: the noise fell, the speech level hardly changed. Give the person one sentence to compare. Only ears can find a robotic voice.

## Limits today

There is no AI separation of a voice from music or a crowd. Strong wind and overlapping voices can't be repaired here.

## Done when

Noise no longer disturbs, word ends are intact, scenes are even, and the person accepts the sound.

## Related skills

- [F12 Room tone](../f12-room-tone/SKILL.md)
- [F77 Equaliser for voice](../f77-voice-eq/SKILL.md)
- [F78 Compression and limiting](../f78-compression-and-limiting/SKILL.md)
- [F85 Dead air, fillers and breaths](../f85-dead-air/SKILL.md)
