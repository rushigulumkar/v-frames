---
name: countdown-timer
description: "Show remaining time that reaches zero on the exact frame, for launches, breaks, challenges and offers. Use when time itself is the message, not the progress of the video."
---

# Countdown timer

Category: Graphics & Components

## Goal

The viewer sees how much time is left, and zero falls exactly on the event.

## When to use it

- "Starting soon", a quiz with time to think, an exercise, the last seconds before a reveal.
- Not for how far a video has come (F40), and never as false pressure to buy.
- People say: countdown to midnight, timer, 10 seconds left, starts soon.

## Look first

1. From how much to zero, and what happens at zero?
2. Do real numbers of a date matter? A video doesn't know today's date. "3 days left" becomes wrong tomorrow. Show the date itself.
3. How long is it? The clip must last exactly as long as the countdown.

## Steps

1. Make the number with `graphics.newText`, `align` "center", with `seconds` equal to the whole countdown plus the rest on zero.
2. Keyframe `text` with `graphics.set`: one keyframe on each full second. The number stands until the next one. Zero gets a keyframe exactly at start + length.
3. Write only what is needed: "9" below ten seconds, "4:30" below an hour.
4. A pulse on each second: `scale` 106 to 100 in 6 frames, only for the last 3 to 5 seconds.
5. A bar that empties: a rectangle whose `size` and `position` are keyframed, straight, from full to zero.
6. Long waits need a calm background that repeats (`moving-backgrounds`).
7. Sound: soft ticks at the end, one hit on zero (F74).
8. For more than 60 seconds, change the number every 5 or 10 seconds, or ask the person for a timer clip.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Number height | 25 to 40% of the frame height | 12 to 20% |
| Quiz time | 5 to 10 s | 3 to 5 s |
| Pulse | Last 5 s | Last 3 s |
| Rest on zero | 0.5 to 1 s | 0.3 to 0.5 s |

## What separates good from poor

- Digits don't jump sideways. Keep the number of digits the same ("09"), or use the font "JetBrains Mono", where all are equally wide.
- One place and one size.
- Something really happens at zero.
- An honest reason. A timer that starts again on every replay is a trick.

## Check

`look` one frame before and on three of the changes, and on zero. Work out: second shown = end − now. `listen` that the hit is on zero.

## Limits today

Rolling or folding digits aren't built in, and each second is its own keyframe. Clickable or live timers aren't possible in a video.

## Done when

Each looked-at second is right, and zero and the event share one frame.

## Related skills

- [F40 Progress bars and chapter marks](../f40-progress/SKILL.md)
- [F35 Counters and charts](../f35-counters-and-charts/SKILL.md)
- [F74 Small sound effects](../f74-sound-effects/SKILL.md)
- [F83 Hook and open loops](../f83-hook/SKILL.md)
- [Moving backgrounds](../moving-backgrounds/SKILL.md)
- [Sale and offer video](../sale-promo/SKILL.md)
- [Design themes](../themes/SKILL.md)
