---
name: f84-pattern-interrupts
description: "Reset attention with a deliberate change of picture, size, graphic or sound before the viewer drifts away. Use in the fine cut and when check_edit reports a slow stretch."
---

# F84 · Pattern interrupts

## Goal

Attention is renewed at the right moments, and the message stays clear.

## When to use it

- One picture has been unchanged for too long.
- A new thought, a turn or an important sentence begins.
- Not in an emotional moment, a demonstration that needs time, or while text is being read.

## Look first

1. `get_project`: list all moments where something changes: cut, size, text, sound.
2. Find the longest distance between two changes.
3. `get_transcript`: where do the thoughts change? Those are the natural places.

## Steps

1. Mark the thought changes first. An interruption there feels like clarity, not noise.
2. Choose the smallest change that works: change of size (F46), supporting shot (F11), word on screen (F30), callout (F38), sound (F74), music stop, new place.
3. Don't use the same kind twice in a row.
4. Keep the strongest one, such as a complete stop of the music, for the most important point.
5. Fill too long stretches by meaning, not by the clock.
6. Then remove. If two changes are closer than the values below and don't belong together, delete one.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Longest unchanged stretch | 20 to 60 s for strong speech | 3 to 5 s |
| Usual distance | 8 to 20 s | 1.5 to 4 s |
| Strong interruption | Every 1 to 3 minutes | 1 or 2 in a reel |
| Changes at one moment | Up to 2 | Up to 3 |

## What separates good from poor

- The rhythm varies: some quick changes, then a calm hold. The calm gives the next change its effect.
- Every change supports the sentence. A random zoom is noise.
- Older or learning audiences need more calm. Ask about the audience.
- A great speaker telling a great story needs less help than you think.

## Check

`check_edit` reports stretches over 6 seconds without a change in vertical videos. For long videos, work it out from `get_project`. Then read the list of changes aloud with their reasons.

## Limits today

The check counts changes. It can't tell whether they are tiring or helpful. A person must watch it once without stopping.

## Done when

No stretch is longer than planned, every change has a reason, and the person wasn't tired or bored.

## Related skills

- [F11 Main speech and B-roll](../f11-main-and-supporting-shots/SKILL.md)
- [F38 Callouts and pointers](../f38-callouts/SKILL.md)
- [F46 Punch-ins on jump cuts](../f46-punch-ins/SKILL.md)
- [F74 Small sound effects](../f74-sound-effects/SKILL.md)
- [F83 Hook and open loops](../f83-hook/SKILL.md)
- [F85 Dead air, fillers and breaths](../f85-dead-air/SKILL.md)
