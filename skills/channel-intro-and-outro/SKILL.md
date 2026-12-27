---
name: channel-intro-and-outro
description: "Make a short branded opening and a closing plate with free space for the clickable boxes of YouTube. Use for channels, podcasts and series that should start and end the same way each time."
---

# Channel intro and outro

Category: Graphics & Components

## Goal

Regular viewers feel at home, new viewers aren't kept waiting, and the last seconds lead to the next video.

## When to use it

- A series or channel with a fixed look.
- Not at the start of short vertical videos. The hook comes first there.
- People say: intro for my YouTube channel, outro, subscribe screen, opening of every episode.

## Look first

1. Name, logo, colours, font and sound from the brief or from their saved taste.
2. An earlier episode, if there is one. The series must stay the same.
3. The length of the video: YouTube allows end boxes only in videos of 25 seconds or more, in the last 5 to 20 seconds.

## Steps

1. Order: hook, then intro, then content. An intro at second 0 loses people (F83).
2. Intro in three beats: a build with a riser, the logo exactly on the hit (`logo-reveal`), and a short rest. Then cut hard into the content.
3. Match picture to sound: recipe `sound_effect` with "riser" and "hit" at the second of the logo.
4. Outro: a calm plate that lasts 10 to 20 seconds. Put your own name, face or thanks in the left third.
5. Keep the right two thirds empty for the boxes: one video and the subscribe circle. Keep the lowest tenth and the corners empty too.
6. Keep talking or keep music under the outro, and say which video to watch and why.
7. Join each part into one clip with recipe `group`, name it, and save its title with `save_look`. Next time only the episode name changes.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Intro | 2 to 4 s | None, or a mark of 0.5 s |
| Logo stands at | 0.8 to 1.2 s after its start | None |
| Outro | 10 to 20 s | 1 to 2 s (F42) |
| Space for one video box | 32% wide, 32% high | None |
| Space for the subscribe circle | 15% wide | None |

## What separates good from poor

- Every episode has the same intro, not a new idea.
- The outro gives one reason to go on, not five wishes.
- Movement in the outro is slow and stays in the left third.
- The sound of the intro isn't louder than the speech after it.

## Check

`look` at the logo frame, and at the start, middle and end of the outro. Draw two test boxes with recipe `callout` where YouTube will put its own, look, and delete them.

## Limits today

v-frames can't add the clickable boxes; the person places them in YouTube Studio after upload. YouTube may change sizes and rules, so tell the person to check there.

## Done when

The intro is under 5 seconds, sits on its sound, and nothing lies under the future boxes.

## Related skills

- [F42 End cards, watermarks and calls to action](../f42-end-cards-and-marks/SKILL.md)
- [F83 Hook and open loops](../f83-hook/SKILL.md)
- [F18 LUTs and reusable looks](../f18-luts-and-templates/SKILL.md)
- [F74 Small sound effects](../f74-sound-effects/SKILL.md)
- [F43 Safe areas](../f43-safe-areas/SKILL.md)
- [Logo reveal](../logo-reveal/SKILL.md)
- [Design themes](../themes/SKILL.md)
