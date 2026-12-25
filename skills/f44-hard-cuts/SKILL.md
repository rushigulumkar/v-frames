---
name: f44-hard-cuts
description: "Place straight cuts on the right frame so they feel invisible or deliberate. Use for every edit: it is the default join between shots."
---

# F44 · Hard cuts

## Goal

The viewer follows the thought or the movement, not the join.

## When to use it

- By default, between nearly all shots.
- Choose something else only for a reason: time passing (F51), hiding a jump (F46), linking sound (F45).

## Look first

1. `get_transcript` around the join: where does the word really end, and where is the breath?
2. `listen` around it with `every` 0.02 for one or two seconds. One call shows where the word ends and the next begins. Word times can be off by a tenth of a second or two; quiet in the sound is the safer place.
3. `look` at the last frame out and the first frame in.

## Steps

1. In speech, cut in the quiet after the word. Leave the breath before the next sentence with that sentence.
2. Split with `timeline.razor`, trim with `timeline.trim` (`mode` ripple closes the gap), or cut whole word ranges with `transcript.extract`.
3. In action, cut while something moves: just after a hand starts, or just before it lands. The movement hides the join.
4. To move a cut without changing the length, use `timeline.roll`. To change the content but not the place, use `timeline.slip`.
5. In a silent montage, cut on the beat (F81).
6. After a series of cuts, close leftovers with `sequence.closeGap`.
7. Finish with recipe `smooth_sound_cuts`.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Room after the last word | 3 to 8 frames at 30 fps | 1 to 4 frames |
| Room before the next word | 2 to 5 frames | 1 to 3 frames |
| Average shot | 4 to 8 s | 1 to 3 s |
| Shortest useful shot | 0.6 s | 0.3 s |

## What separates good from poor

- Shot lengths vary. Equal lengths feel mechanical, whatever the speed.
- Each cut brings something new: information, angle, size or reaction. If nothing changes, don't cut.
- Never clip the end of a word: final s, t and d are easily lost.
- The first frame in is clear at once. Skip blinks and half-open mouths.

## Check

`check_edit` for black gaps and clips so short they flash. Read the transcript across each cut for half words. `listen` for steps in level. `look` at both sides of the most important cuts.

## Limits today

You can't hear a clipped word. When the transcript and the sound level disagree, name the second and ask the person to listen.

## Done when

There are no gaps, flashes or clipped words, and every cut has a reason you can name.

## Related skills

- [F45 J-cuts and L-cuts](../f45-split-edits/SKILL.md)
- [F46 Punch-ins on jump cuts](../f46-punch-ins/SKILL.md)
- [F80 Micro-fades and crossfades](../f80-micro-fades/SKILL.md)
- [F81 Cutting to the beat and musical endings](../f81-beat-sync/SKILL.md)
- [F85 Dead air, fillers and breaths](../f85-dead-air/SKILL.md)
- [F86 Eye trace and continuity](../f86-eye-trace/SKILL.md)
