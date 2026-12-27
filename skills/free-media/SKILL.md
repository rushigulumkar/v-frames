---
name: free-media
description: "Find free videos, pictures, music and sounds on Pexels, Pixabay and Openverse that need no paid licence and no credit, carry no watermark and are large enough. Use when the person's own material leaves a gap or they ask for stock."
---

# Free videos, pictures, music and sounds

## Goal

The gap is filled with a clean, sharp work that anyone may use for free, also in an ad, and its source is written down.

- People say: find free music, stock footage, I have no videos, need pictures.

## Where the works come from

| Kind | Asked in this order |
|---|---|
| Video | Pexels, then Pixabay |
| Picture | Pexels, Pixabay, then Openverse |
| Music and sounds | Openverse |

v-frames keeps this order for you. It asks the next library when the one before finds fewer than six works, has no key or has no searches left.

## Steps

1. Use the person's own material first. Write each gap as one exact request: "3 s, hands typing, close, daylight".
2. Search once for each gap with `find_free_media` {kind, words}. Use two to four plain English words for what is visible: subject, place, time of day. "city night traffic", not "success". For music, name mood and instrument: "calm piano".
3. Read the titles, the sizes and the length. Nothing fits? First ask the library in `next` with `only`. Then try other words, twice at most, because every search counts.
4. Check each candidate with the list below, and drop any that fails.
5. Name the best two or three for each gap: title, author, library, page, and why it fits. The person looks at them in the large search window in Materials, where videos play and pictures open in full, and presses Add. You can't download, and you see only words and sizes, so never say how a work looks.
6. When it is added, `look` at it at the start, middle and end before you place it. This is the first time you see it.

## Is it free to use?

v-frames shows only these, and leaves out all others:

- Pexels and Pixabay: their own free licence. No payment, no credit, business use allowed, changes allowed.
- Openverse: CC0 and public domain. No payment, no credit, no conditions.

Works under CC BY are free too, but they need a credit line, so they stay hidden. If good music can't be found, tell the person this and ask. Only after their yes, search again with `credit` set to true, and put the line in the video's description.

Free doesn't mean free of every limit. Ask the person, or choose another work, when:

- a logo, brand, artwork or private building is easy to see, and the video sells something
- a recognisable person would seem to recommend a product, or be shown in a bad light
- the work would become part of a logo
- the clip would be published as it is, with nothing added

Never suggest files from Google Images, Pinterest, YouTube, Instagram, TikTok or a film, and never call them free. The licence belongs to someone else.

## No watermark, and good quality

v-frames already leaves out works whose title, tags or author name a watermark or a paid library such as Shutterstock or Getty, and everything with a short side under 720 pixels. It takes the clean file from the library, never the preview: the original picture where it is given, and the video size that fills the frame of this project.

It can't see a watermark inside the picture. So after the person adds a work:

- `look` closely at the corners, the middle and the bottom edge.
- A watermark, a stock library's name, a channel logo or burnt-in captions: don't use it. Tell the person, and offer another.
- Never crop, blur or cover a watermark. It means that the file isn't free.
- Soft, blocky or full of noise beside the person's footage: choose another.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Picture, long side | 1920 or more | 1920 or more |
| Video | 1920 × 1080 or more | Upright, or 4K that can be cropped |
| Share of stock | Under 25% | Under 30% |

Pictures from Pixabay are 1280 pixels long for most accounts: fine in a card or split screen, too small for a whole frame with a zoom.

## When a library can't be asked

`problems` says why. Tell the person in one sentence, and go on with the others.

- A key is missing: the person gets one for free at Pexels or Pixabay and saves it under Keys in the search window. Never ask for a key in the chat.
- The searches are used up: Pexels allows 200 an hour, Pixabay 100 a minute, and Openverse about 200 a day. The same search again on the same day costs nothing.

## Done when

Each gap has a work the person chose, you looked at it and found no watermark, `check_edit` names no file without a source, and its colour fits the neighbours (F62).

## Related skills

- [F17 Stock footage and music](../f17-music-and-stock/SKILL.md)
- [F62 Shot matching](../f62-shot-matching/SKILL.md)
- [F96 Licences, credits, AI labels and video details](../f96-rights-and-details/SKILL.md)
- [References: take the idea, make your own](../references/SKILL.md)
