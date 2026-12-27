---
name: testimonial-video
description: "Show a real review or quote with its key phrase, its stars and the name of the person, so that it is believed. Use for customer opinions, press quotes and references."
---

# Customer quote video

Category: Pacing, Structure & Retention

## Goal

The viewer trusts the words, because they see who said them.

## When to use it

- A written quote that is really theirs, with permission to use it.
- With filmed customers, cut the interview instead (F85, F11).
- People say: customer reviews with stars, what our clients say, feedback, rating.

## Look first

1. The exact text, name, role, company, stars and source. Ask for what is missing, and never fill it in.
2. May name and picture be shown? (F96)
3. Choose the one phrase that carries the quote. It must be theirs.

## Steps

1. With a design theme, recipe `theme_graphic` with `kind` "quote" makes the page, and you add stars and name. Without one, a calm background: a brand colour, a blurred place, or `moving-backgrounds`.
2. Large quotation mark first, then the text line by line in reading order (F33).
3. When the line with the key phrase stands, change its colour with `graphics.setCharStyle` on a second layer that fades in, or draw a line under it (F31).
4. Stars after the text: five pale "★" as text, the same in gold above it, with `crop` whose `right` is keyframed up to the true value. 4.5 stays 4.5.
5. Name, role and company last. They stand still to the end. A true photo or none.
6. If the quote is long, choose one or two whole sentences. A cut inside is shown with "…", and the sense stays the same.
7. Quiet music. No hits on praise.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Length | 8 to 15 s | 6 to 10 s |
| Words | 12 to 35 | 8 to 22 |
| Delay between lines | 8 to 12 frames, or reading time | 6 to 10 frames |
| Text height | 5 to 7% of the frame height | 3 to 4.5% |
| Name stands | 2.5 s or more | 2 s or more |

## What separates good from poor

- Quiet looks true. Much movement looks like an advert.
- One emphasised phrase.
- A concrete result beats praise: "saves us ten hours a week".
- Small imperfections of the speaker's words stay.

## Check

Compare the text with the source, letter by letter. The stars' edge stands at the right part. Read it aloud at normal speed while it is visible.

## Limits today

Text in one layer can't fade word by word, so the key phrase needs its own layer or line. v-frames can't check whether a review is real.

## Done when

Quote, stars and person are exact and allowed, and everything can be read once without hurry.

## Related skills

- [F30 Kinetic typography](../f30-moving-text/SKILL.md)
- [F33 Staggered entrances](../f33-stagger/SKILL.md)
- [F37 Lower thirds](../f37-name-banners/SKILL.md)
- [F39 Backing pills, glass cards and shadows](../f39-text-backing/SKILL.md)
- [F96 Licences, credits, AI labels and video details](../f96-rights-and-details/SKILL.md)
- [Moving backgrounds](../moving-backgrounds/SKILL.md)
- [Ad versions for testing](../ad-versions/SKILL.md)
- [Design themes](../themes/SKILL.md)
- [Photo to pencil sketch](../photo-to-sketch/SKILL.md)
