---
name: chat-messages
description: "Tell a story as a phone conversation: bubbles that appear one by one, typing dots, and a thread that moves up. Use for story videos, customer questions and dialogues without a camera."
---

# Chat message story

Category: Graphics & Components

## Goal

The viewer reads along as if looking at a phone, and waits for the next message.

## When to use it

- Short dialogues with a turn or a joke.
- Never as proof. An invented chat with a real person or company deceives. Show it only as clearly made-up, and use real chats only with permission and without private data (H23).
- People say: WhatsApp chat, text message story, fake conversation, DM.

## Look first

Write the script as a list: who, text, second. Cut each message to about 12 words. The strongest line comes last and gets the longest wait before it.

## Steps

For a short chat in the style of a design theme, recipe `theme_graphic` with `kind` "chat" is enough. Build it yourself, as below, when the thread moves up or needs typing dots.

1. Background over the whole frame, then a header with an invented name on a higher track.
2. Put all messages into one graphic clip. The first `graphics.newText` uses `newClip`, the others that `clip`. One clip for each message would fill the tracks.
3. Bubble: with `graphics.set`, turn on `background` and set `background_color`, `background_opacity` 100, `background_size` and `background_radius`. It fits itself to the text. Received messages have `align` "left" at the left edge, sent ones "right" at the right edge.
4. Appear: keyframe the layer's `opacity` from 0 to 100 in one frame and `scale` from 92 to 100 in 6 frames.
5. Typing dots "● ● ●" in a received bubble appear before each answer and go when it comes. One's own messages have no dots.
6. Moving up: keyframe the clip's `motion` → `position` up by one row in 8 to 10 frames as each message lands, so the newest one stays at the same height.
7. Sound: recipe `sound_effect` with "pop" for each message, the received ones a little quieter.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Text height | 4 to 5% of the frame height | 2.6 to 3.2% |
| Reading time | 0.3 s per word + 0.5 s | 0.25 s per word + 0.4 s |
| Typing dots | 0.8 to 1.5 s | 0.5 to 1 s |
| Dots before the big line | 2 to 3 s | 1.5 to 2.5 s |
| Newest message at | 60 to 65% from the top | 55 to 65% |

## What separates good from poor

- The rhythm of real people: quick, quick, long wait.
- Gaps are small inside one person's turn and larger between two people.
- Emotions and short words, not explanations.
- One design from start to end.

## Check

`look` at each message right after it lands: right side, no line cut off, not under the app buttons. Read the whole thread from the first to the last frame.

## Limits today

Bubbles have no small tail, and long messages need line breaks that you set yourself. The look of a real app isn't built in; a neutral design avoids trouble with its brand anyway.

## Done when

It can be read easily on a phone, no message comes early, and nobody could take it for a real chat of a real person.

## Related skills

- [F25 Moving things together](../f25-linked-movement/SKILL.md)
- [F33 Staggered entrances](../f33-stagger/SKILL.md)
- [F39 Backing pills, glass cards and shadows](../f39-text-backing/SKILL.md)
- [F43 Safe areas](../f43-safe-areas/SKILL.md)
- [F74 Small sound effects](../f74-sound-effects/SKILL.md)
- [H23 Safety and privacy](../h23-safety-and-privacy/SKILL.md)
- [Design themes](../themes/SKILL.md)
- [F30 Kinetic typography](../f30-moving-text/SKILL.md)
