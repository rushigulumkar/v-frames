---
name: f85-dead-air
description: "Remove pauses, \"um\", false starts and repeats while keeping the person's natural rhythm. Use first in every speech edit."
---

# F85 · Dead air, fillers and breaths

## Goal

The speaker sounds clear and quick, and still like a human being.

## When to use it

- Every recorded talk, interview or voiceover.
- Gentle on emotional, funny or thoughtful parts. There the pause is the content.
- People say: remove the silence, cut out the ums, pauses, too long.

## Look first

1. `get_transcript`. If it is empty, call `speech_to_text`.
2. Read all of it. Mark: false starts, repeated sentences, weak side stories, best sentences.
3. `listen` for pauses the transcript doesn't show, and for laughter.

## Steps

1. Content first: remove whole repeats and side stories with `transcript.extract`, `from` and `to` word numbers. Keep the last complete take, unless an earlier one is clearly better.
2. Work from the end to the start, because word numbers change after every removal. Or read the transcript again each time.
3. `transcript.removeFillers` with the `fillers` you choose. "Um" and "uh" are safe. "Like", "so" and "you know" often carry meaning, so read each case.
4. `transcript.removePauses` with `minSeconds` and `keepSeconds`.
5. Give pauses back where they work: after a joke, before a number, after a hard sentence.
6. Leave the breath before a sentence. Remove loud gasps only.
7. Then hide the jumps (F46, F11), smooth the cuts (F80) and fill gaps (F12).

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| `minSeconds` | 0.8 to 1 | 0.4 to 0.6 |
| `keepSeconds` | 0.35 to 0.5 | 0.12 to 0.25 |
| Pause for effect | 0.7 to 1.5 s | 0.4 to 0.8 s |
| Speech speed after it | 140 to 175 words a minute | 160 to 200 |
| Removed in total | Usually 10 to 35% | Usually 20 to 60% |

## What separates good from poor

- Meaning is protected. Never cut "not", a condition or a doubt so that the statement changes.
- Pauses have different lengths. Equal gaps sound like a machine.
- Someone's stutter or accent isn't a fault to erase. Ask how they want it.
- After tightening, the first word of each sentence is complete.

## Check

Read the new transcript as a text: does it make sense, is anything missing? Search for leftover fillers. `listen` for gaps. Name three risky joins for the person to hear.

## Limits today

Speech recognition often leaves out "um", so some stay. It can also place words a tenth of a second wrong. You can't hear a clipped word.

## Done when

The text reads well and is still what the person meant, pauses fit the format, no word is clipped, and jumps are covered.

## Related skills

- [F11 Main speech and B-roll](../f11-main-and-supporting-shots/SKILL.md)
- [F12 Room tone](../f12-room-tone/SKILL.md)
- [F44 Hard cuts](../f44-hard-cuts/SKILL.md)
- [F46 Punch-ins on jump cuts](../f46-punch-ins/SKILL.md)
- [F80 Micro-fades and crossfades](../f80-micro-fades/SKILL.md)
- [F84 Pattern interrupts](../f84-pattern-interrupts/SKILL.md)
