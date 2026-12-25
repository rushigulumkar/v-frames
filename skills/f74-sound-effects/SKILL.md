---
name: f74-sound-effects
description: "Place whooshes, risers, hits, pops and clicks exactly on movements and reveals. Use after picture timing is final, for graphics, transitions and key moments."
---

# F74 · Small sound effects

## Goal

Graphics feel solid, important moments land, and the voice stays clear.

## When to use it

- A card arrives, a number lands, a transition happens, a reveal opens.
- Not on each caption word, and not on serious or intimate moments.

## Look first

1. Which effects has the person supplied? See the "Sound effects" in the materials. You can't download any.
2. `study_material` each one: find its loudest second. A whoosh peaks late, a click at once.
3. List the events with exact times from `get_project`: landing frames, not start frames.

## Steps

1. Choose by meaning: movement, whoosh. Tension, riser. Reveal, low hit. Small item, pop. Interface, click.
2. Built-in sound: recipe `sound_effect` with the `sound` and all its moments in `at`. It moves each one so that its peak meets the moment, and picks a free track from A4 down. A supplied file: place it on A4 with recipe `place`, at time = event − time of the peak inside the sound.
3. A riser ends exactly on the reveal, and stops there. Silence for a few frames before the hit makes it stronger.
4. Set the level with `level` in the recipe, or later with `clip.audioGain`. Start low.
5. Trim silence before and after, and add short fades.
6. Repeated events: change between 2 or 3 similar sounds, or vary the level by 1 to 3 dB.
7. If a word is spoken at that moment, lower the effect or move the graphic.
8. Remove every third effect and listen again: usually nothing is missing.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Number | 1 to 3 per minute | 6 to 15 per 30 s |
| Whoosh, below the voice | 12 to 18 dB | 8 to 14 dB |
| Hit, below the voice | 6 to 10 dB | 3 to 8 dB |
| Pop or click, below the voice | 14 to 20 dB | 10 to 16 dB |
| Riser length | 1.5 to 4 s | 0.6 to 1.5 s |

## What separates good from poor

- One family of sounds in the video. Cartoon pops and film booms don't mix.
- Size matches: small icon, small sound.
- Deep hits can't be heard on phones. Pick one that also has a clear middle.
- An effect a frame early is fine, a frame late feels broken.

## Check

Compare the peak time with the landing frame: within 1 or 2 frames. `listen` for effects as loud as speech. Give the person the seconds of the three loudest ones to judge.

## Limits today

Six sounds are built in: whoosh, pop, click, hit, riser and ding. They are plain. For a special sound the person supplies a file, or `make_sound` makes one from words if the sound maker is installed. Name one event and its material, such as "a ceramic cup set down on a wooden table". You can measure level and time, but not whether a sound is nice.

## Done when

Each effect meets its event, none covers a word, and every file has a noted source.

## Related skills

- [F17 Stock footage, music stems and effect packs](../f17-music-and-stock/SKILL.md)
- [F22 Anticipation and overshoot](../f22-overshoot/SKILL.md)
- [F48 Whip-pan transitions](../f48-whip-transitions/SKILL.md)
- [F76 Music under speech](../f76-ducking/SKILL.md)
- [F82 Loudness, peaks and mono safety](../f82-loudness/SKILL.md)
- [F96 Licences, credits, AI labels and video details](../f96-rights-and-details/SKILL.md)
