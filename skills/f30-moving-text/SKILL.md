---
name: f30-moving-text
description: "Animate words in time with speech or music so the text carries the message. Use for hooks, key quotes, definitions, punchlines and videos watched without sound."
---

# F30 · Kinetic typography

## Goal

The important words arrive exactly when they are said, and anyone can read them without sound.

## When to use it

- The first 2 seconds of a reel, a key sentence, a number, a chapter title.
- Not for every sentence in a long video. Constant moving text tires the reader. Normal captions (F36) do that job.

## Look first

`get_transcript` for the exact start of each word. Read the sentence aloud in your head and mark the one word that matters. `look` at the shot for free space.

## Steps

1. Shorten first. Text on screen is a headline, not a copy of the speech: 2 to 6 words at a time.
2. Break lines by meaning, never between "not" and its verb, or a name and a surname.
3. Make the text with `graphics.newText`: `text`, `position`, `size`, `time`, `seconds` and `newClip` true. Keep each phrase as its own clip, so it can be timed.
4. Start each phrase 1 to 3 frames before its word. The eye is slower than the ear.
5. Choose one entrance for the whole video: recipe `pop_in`, a slide from below, or a reveal behind a mask. Key words may get a second treatment: colour or size.
6. Change colour or size of part of a line with `graphics.setCharStyle`.
7. Word-by-word text for the whole speech: `add_captions` with style "words" and `pop`.
8. Leave the finished phrase still long enough to read.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Words at once | 3 to 8 | 1 to 5 |
| Text height | 5 to 9% of the frame height | 4 to 8% |
| Entrance | 8 to 14 frames at 30 fps | 4 to 8 frames |
| Reading time | 0.3 s per word + 0.5 s | 0.25 s per word + 0.3 s |
| Styles in one video | 2 | 2 |

## What separates good from poor

- The movement fits the meaning: "drop" falls, "grow" grows. Once per video is charming, ten times is a joke.
- One strong word per phrase. Three highlighted words highlight nothing.
- Text never covers the mouth or the thing it speaks about.
- Contrast is safe on the lightest frame behind it (F39).

## Check

Compare each clip's start with the word time in the transcript. `look` at the first readable frame and the last. `check_edit` for text under app buttons. Read all spelling twice.

## Limits today

There is no letter-by-letter animation built from one text. Split the text into clips when single letters must move. For a typing effect, the skill `typed-code` changes the text itself with keyframes.

## Done when

Each phrase appears with its word, can be read at phone size, is spelled correctly, and rests before it leaves.

## Related skills

- [F21 Easing and speed graphs](../f21-easing/SKILL.md)
- [F22 Anticipation and overshoot](../f22-overshoot/SKILL.md)
- [F33 Staggered entrances](../f33-stagger/SKILL.md)
- [F36 Captions and subtitles](../f36-captions/SKILL.md)
- [F39 Backing pills, glass cards and shadows](../f39-text-backing/SKILL.md)
- [F43 Safe areas](../f43-safe-areas/SKILL.md)
- [Typed code and terminal scenes](../typed-code/SKILL.md)
- [Chat message story](../chat-messages/SKILL.md)
- [Design themes](../themes/SKILL.md)
