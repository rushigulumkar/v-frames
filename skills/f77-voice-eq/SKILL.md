---
name: f77-voice-eq
description: "Remove rumble and boxiness and add clarity to speech. Use on every voice after cleaning and before compression."
---

# F77 · Equaliser for voice

## Goal

The voice sounds like the person standing in front of you, on any speaker.

## When to use it

- Rumble from traffic, desk knocks or air, boxy rooms, dull or thin microphones.
- Not as a cure for echo, clipping or strong noise (F79).

## Look first

1. `listen` over speech and pauses, and read `tone`. In a natural voice, compared with "middle" in the loud parts: "warmth" is within 3 dB, "clarity" is 7 to 11 dB lower, "low" is 4 to 10 dB lower and "rumble" at least 20 dB lower. What is far off is the fault. The person's words ("muffled", "boomy", "like in a box") must agree with it.
2. Same microphone in all clips? Then one setting fits all. If not, one setting per microphone.

## Steps

1. `effects.apply` with `parametric_eq` to all voice clips of one microphone.
2. Rumble: `hp_on` true and `hp_freq` at the values below.
3. Boxy or muddy: use one band in the low middle: `b1_on` true, `b1_freq` 300, `b1_gain` −2 to −4, `b1_q` 1.
4. Clarity: `b4_on` true, `b4_freq` 3000, `b4_gain` +1 to +3.
   Then `listen` again and compare `tone`. If a band is still more than 3 dB off, correct by the rest of the difference. A strong fault needs more than the starting values.
5. Sharp or hissing: lower 5 to 8 kHz slightly or use the `deesser` (F79). Don't boost clarity and then fight the hiss.
6. Air, only on clean recordings: `high_on` true, `high_freq` 10000, `high_gain` +1 to +2.
7. Quick alternative: `essentialSound.setType` "dialogue", then `essentialSound.set` with `key` "clarity.eqPreset" and "Balanced Voice", "Warm Voice", "Clear Muddiness" or "Soften Harshness". Use the preset or your own bands, not both.
8. Music under a voice: one gentle cut of 2 to 4 dB around 2500 Hz.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| `hp_freq`, deep voice | 60 to 80 Hz | 80 to 100 Hz |
| `hp_freq`, high voice | 90 to 120 Hz | 100 to 140 Hz |
| Mud cut | −2 to −4 dB at 250 to 400 Hz | −2 to −5 dB |
| Clarity lift | +1 to +3 dB at 2 to 5 kHz | +2 to +4 dB |

## What separates good from poor

- Cut before you boost. Three small moves beat one large one.
- Judge at equal loudness. Louder always seems better.
- Long videos need gentler clarity than short ones: ears get tired.
- The person still sounds like themselves.

## Check

`listen` before and after: `tone` is closer to a natural voice, and the level is the same. Then ask the person to compare one sentence on headphones and on a phone speaker, and give the exact seconds.

## Limits today

`tone` shows six wide bands, not a single ringing note. Music or noise under the voice changes the reading, so measure the voice alone.

## Done when

Rumble is removed, no change is larger than about 5 dB unless `tone` asks for it, all clips from one microphone match, and the person has heard it.

## Related skills

- [F76 Music under speech](../f76-ducking/SKILL.md)
- [F78 Compression and limiting](../f78-compression-and-limiting/SKILL.md)
- [F79 Voice cleaning](../f79-voice-clean-up/SKILL.md)
- [F82 Loudness, peaks and mono safety](../f82-loudness/SKILL.md)
