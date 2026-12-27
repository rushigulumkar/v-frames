---
name: f36-captions
description: "Turn speech into accurate, readable text on screen or into a subtitle track. Use for every video with speech, in short and long form."
---

# F36 · Captions and subtitles

## Goal

A person with the sound off understands everything, and no name is spelled wrong.

## When to use it

- Any speech. Short videos get styled captions in the picture. Long videos get a normal caption track and only a few styled words.
- Not twice: burned-in captions and an identical subtitle file on the same upload cover each other.
- People say: subtitles, words on the screen, captions like TikTok.

## Look first

1. Finish all speech cuts first. Captions follow the words.
2. `get_transcript`. If it is empty, call `speech_to_text` with the materials that hold speech.
3. Read the whole transcript against the brief: names, brands, numbers, technical words. Note each error.

## Steps

1. Short: `add_captions` with style "words", `wordsAtATime`, `color` and `highlight`. The spoken word lights up. Set `pop` for lively videos.
2. Long: `add_captions` with style "lines".
3. Correct words: on a caption track use `captions.setText`; for styled words change the text with `graphics.setText`.
4. Style a caption track with `captions.setStyle`: `size`, `background`, `outline`, `anchor`, `margin`.
5. Break lines where the meaning breaks. Style "words" already gives all groups one size and leaves no word alone, but it doesn't know the meaning. Keep a name, a number with its unit, and "not" with its verb together.
6. Fix timing with `captions.setTimes`: start on the word or up to 2 frames earlier, and stay a little after it.
7. Add important sounds in long-form subtitles: [music], [laughs].

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Amount | Up to 2 lines of 42 letters | 2 to 4 words, 1 or 2 lines |
| Reading speed | Up to 17 letters per second | Up to 20 |
| Text height | 4 to 5% of the frame height | 3.5 to 6% |
| Place | Bottom, above 8% | 60 to 72% from the top |
| Shortest time | 1 s | 0.3 s for a word group |

## What separates good from poor

- White text with a dark outline or backing is readable on everything. Test the brightest shot.
- One highlight colour, taken from the brand when there is one.
- Captions don't jump up and down between shots. Keep one place, except to avoid other text.
- They never cover the mouth, a product or another banner.
- Don't clean up meaning. Remove "um", keep what the person said.

## Check

Read every caption while following the transcript. `look` at the brightest frame, the busiest frame and one with other graphics. `check_edit` reports missing captions and text under app buttons.

## Limits today

Word styles are limited to about 3,000 words. Speech recognition makes mistakes with names, accents and mixed languages, so reading them is not optional. A person exports the subtitle file.

## Done when

Text matches the speech, names are right, reading speed and place are inside the limits, and the brightest frame is readable.

## Related skills

- [F30 Kinetic typography](../f30-moving-text/SKILL.md)
- [F39 Backing pills, glass cards and shadows](../f39-text-backing/SKILL.md)
- [F43 Safe areas](../f43-safe-areas/SKILL.md)
- [F85 Dead air, fillers and breaths](../f85-dead-air/SKILL.md)
- [F91 Colour detail and bit depth](../f91-chroma-and-bit-depth/SKILL.md)
- [H04 Source time and edit time](../h04-time-mapping/SKILL.md)
- [Audiogram](../audiogram/SKILL.md)
- [Design themes](../themes/SKILL.md)
