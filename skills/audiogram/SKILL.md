---
name: audiogram
description: "Turn a podcast moment, a voice note or music into a video with a sound wave, a title and captions. Use when good sound has no picture and should be posted as a video."
---

# Audiogram

Category: Audio & Sound Design

## Goal

Without sound, people see that somebody speaks, read the words and want to listen.

## When to use it

- Podcast quotes, interviews, voice messages, songs.
- Not if there is footage of the speaker. A face is stronger.
- People say: podcast clip without a picture, voice note, only sound, sound wave.

## Look first

1. `speech_to_text`, then choose one thought of 15 to 60 seconds that stands alone and starts strongly (F83).
2. Clean and level the voice first (F79, F82).
3. Collect the cover picture, the name of the show, the guest's name and the brand colours.

## Steps

1. Background: brand colour, or the cover enlarged with `gaussian_blur`.
2. Cover and title in the upper part, small. Captions in the middle or below: `add_captions` with style "words".
3. Read the loudness: `listen` over the clip, in 40 to 60 steps of equal length with `every`. Ask for parts if it is long.
4. Turn each reading into a height: quietest is 8%, loudest is 100%.
5. Wave: one "path" from `graphics.newShape`. Its `points` run along the top from left to right, then back along the bottom with the same heights. Use a pale colour.
6. Place the same shape again above it in the accent colour. Apply `crop` and keyframe `right` in a straight line from the wave's left edge to its right edge, from the first to the last second. The colour then runs with the voice.
7. End with the name of the show and where to hear it (F42).

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Length | 30 to 90 s | 15 to 45 s |
| Wave width | 60 to 80% | 75 to 85% |
| Wave height | 10 to 18% of the frame height | 6 to 10% |
| Captions | 1 or 2 lines | 2 to 4 words |
| Cover | 15 to 25% of the width | 30 to 45% |

## What separates good from poor

- The wave belongs to this sound. A made-up wave is noticed at every pause.
- The words are larger than everything else.
- First line and strongest word come within 2 seconds.
- Quiet background, one accent colour.

## Check

Find a clear pause with `listen`: the wave is low there, and the colour reaches it at that second. `look` at the start, middle and end. Compare the captions with the transcript.

## Limits today

Bars that jump live with the voice aren't built in: every jump would need its own keyframe. The wave that fills with colour shows the same sound truthfully.

## Done when

It works with and without sound, and the wave, the words and the voice agree.

## Related skills

- [F36 Captions and subtitles](../f36-captions/SKILL.md)
- [F79 Voice cleaning](../f79-voice-clean-up/SKILL.md)
- [F82 Loudness, peaks and mono safety](../f82-loudness/SKILL.md)
- [F83 Hook and open loops](../f83-hook/SKILL.md)
- [F40 Progress bars and chapter marks](../f40-progress/SKILL.md)
- [F42 End cards, watermarks and calls to action](../f42-end-cards-and-marks/SKILL.md)
- [Moving backgrounds](../moving-backgrounds/SKILL.md)
- [Design themes](../themes/SKILL.md)
