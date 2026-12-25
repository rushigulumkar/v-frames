---
name: f75-ambience-and-foley
description: "Build a believable sound world with quiet backgrounds and the sounds of visible actions. Use for B-roll without sound, animated scenes, walkthroughs and location changes."
---

# F75 · Ambience and foley

## Goal

Each place can be heard, and nobody thinks about it.

## When to use it

- Silent footage, drone shots, 3D scenes, animations.
- A change of location that should be felt.
- Not under a full, loud music track in a fast reel. It would be lost.

## Look first

1. `look` at each scene. What would you hear there? Name 1 background and at most 3 actions.
2. `listen`: does the footage have usable sound of its own? Real sound beats a library.
3. Check the materials for supplied ambience, and list what is missing. `make_sound` can make a place or a single action from words, if the sound maker is installed.

## Steps

1. Use the real sound if possible: place the clip's own sound on a free audio track, low.
2. Place the ambience on its own track, starting 5 to 15 frames before the scene and ending after it, with fades (F45).
3. Short file: set its level and kind first, then recipe `loop_sound` with `clip` repeats it to the end. Every copy keeps the level, and the joins overlap by up to half a second on two tracks. Choose a stretch without single noticeable sounds, such as one bird or horn.
4. Foley: put each action sound on the exact frame of contact: foot on floor, cup on table, key pressed.
5. Match distance: far things are quieter, duller (`lowpass`) and have more room (`studio_reverb`).
6. Mark the clips: `essentialSound.setType` with "ambience" or "sfx".
7. Lower the ambience under speech a little, but never switch it off.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Ambience below the voice | 22 to 32 dB | 20 to 28 dB |
| Ambience in pictures without speech | 10 to 14 dB louder than that | 8 to 12 dB louder |
| Fade between places | 15 to 45 frames at 30 fps | 5 to 15 frames |
| Foley below the voice | 12 to 20 dB | 10 to 16 dB |

## What separates good from poor

- The ambience has the right time of day and country. A foreign siren is noticed.
- The loop has no rhythm. Shift the join, or use two different pieces.
- Few, exact actions. If you hear every step, it becomes comedy.
- Don't add sounds that change what happened in real footage, such as applause or a scream.

## Check

`listen` over scene changes: gentle steps, no dead silence, no peak at the loop point. `look` at the contact frame of each foley sound.

## Limits today

You can't hear a loop point or judge realism. Give the person two or three places to listen to with headphones.

## Done when

Every scene has a fitting sound floor, actions are in time, and speech isn't disturbed.

## Related skills

- [F12 Room tone](../f12-room-tone/SKILL.md)
- [F17 Stock footage, music stems and effect packs](../f17-music-and-stock/SKILL.md)
- [F45 J-cuts and L-cuts](../f45-split-edits/SKILL.md)
- [F74 Small sound effects](../f74-sound-effects/SKILL.md)
- [F76 Music under speech](../f76-ducking/SKILL.md)
- [F80 Micro-fades and crossfades](../f80-micro-fades/SKILL.md)
