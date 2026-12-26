---
name: f11-main-and-supporting-shots
description: "Decide what carries the story and lay supporting shots over it. Use for any video with a speaker or voiceover, when jump cuts need covering, or when the picture is dull while the words are good."
---

# F11 · Main speech and B-roll

## Goal

The voice carries the story without gaps, and each supporting shot shows what the words mean at that second.

## When to use it

- Any interview, explainer, vlog or voiceover video.
- Covering a cut in speech, or showing proof of a claim.
- Not over the most personal sentence or the punchline. There the face is the best picture.

## Look first

1. `get_transcript` for the words with times.
2. `study_material` every supporting clip, `look` at each shot and `remember` what it shows, with its best seconds.

## Steps

1. Finish the speech first: right order, tight pauses (F85). Don't place supporting shots on a story that may still change.
2. Go through the transcript and mark words you can show: objects, actions, places, numbers, screens. Match each to a real shot. Search with `find_footage`, using the thing in the picture and other words for it. List words without a shot, and tell the person what is missing.
3. Put supporting shots on V2 with recipe `place` and `onto` "V2". They come without their own sound, so the voice stays. Use `sourceIn` with `timeline.place` to start on the best moment.
4. Start the shot a few frames before the word it shows. Leave after the idea ends, not in the middle of a word.
5. Cover every jump cut that punch-ins don't solve (F46).
6. Build small sequences: wide, closer, detail. Three related shots tell more than one long one.
7. Come back to the speaker regularly so the viewer stays connected to a person.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Length of a shot | 2.5 to 6 s | 0.8 to 2.5 s |
| Share of the video | 30 to 60% | 40 to 80% |
| Start before the word | 3 to 8 frames | 2 to 5 frames |
| Face again after | 20 to 40 s | 6 to 12 s |

## What separates good from poor

- Exact beats pretty. A plain shot of the real thing beats a beautiful general one.
- Don't use the same shot twice unless it means something the second time.
- Movement direction and light fit the neighbours (F62, F86).
- Never show something that contradicts the words, or a stock person as if they were the real customer.

## Check

`look` at the middle of each supporting shot and read the words at that second. Search `get_project` for the same item and source time used twice. `check_edit` finds black gaps.

## Limits today

`find_footage` searches your notes, the spoken words and the file names. It can't see: footage nobody looked at yet is listed as such, not found.

## Done when

Each supporting shot has a word it explains, no repeats are accidental, and missing material is reported, not invented.

## Related skills

- [F17 Stock footage, music stems and effect packs](../f17-music-and-stock/SKILL.md)
- [F45 J-cuts and L-cuts](../f45-split-edits/SKILL.md)
- [F62 Shot matching](../f62-shot-matching/SKILL.md)
- [F84 Pattern interrupts](../f84-pattern-interrupts/SKILL.md)
- [F85 Dead air, fillers and breaths](../f85-dead-air/SKILL.md)
- [H01 Footage index](../h01-footage-index/SKILL.md)
- [H06 Story and shot plan](../h06-story-plan/SKILL.md)
- [Graphics over a talking person](../graphics-over-speech/SKILL.md)
