---
name: f29-speed-ramp
description: "Speed footage up, slow it down, or glide between speeds. Use to skip boring movement, stretch the key moment, fit a clip to a beat, or freeze a frame."
---

# F29 · Speed changes and ramps

## Goal

Dull time disappears, the important moment gets longer, and nothing else falls out of sync.

## When to use it

- Walking, pouring, building, driving: fast through the boring part, slow on the payoff.
- Not on speech, except tiny changes, and not on news-like proof where speed would mislead.
- People say: slow motion, speed it up, fast forward, time-lapse.

## Look first

1. `study_material` for the frames per second. 60 fps in a 30 fps video can run at 50% and stay smooth. 30 fps in a 30 fps video can't.
2. `look` for the exact key moment and write down its time.
3. Is sound linked to the clip? The ramp recipe needs a clip without sound.

## Steps

1. One speed: `clip.speedDuration` with `speed` in percent, `ripple` true if later clips should close up, and `maintainPitch` true if sound stays.
2. Ramp: place the footage without its sound (`timeline.place` with `audio` false), then recipe `speed_ramp` with `clip`, `from` and `to`. It cuts the clip into up to 10 pieces and closes the gap after them.
3. Fast, slow, fast: split at the key moment first, then use one ramp down and one ramp up.
4. Freeze: `clip.insertFrameHoldSegment` at the moment, with `seconds`.
5. After any speed change, check everything later on the timeline: captions, music hits and B-roll may have moved.
6. Add sound: a whoosh into the slow part, a quiet low tone in it, the hit at the end (F74).

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Fast part | 200 to 400% | 300 to 800% |
| Slow part from 60 fps | 50% | 40 to 50% |
| Slow part from 30 fps | 80% or more | 70% or more |
| Ramp length | 0.6 to 1.5 s | 0.3 to 0.8 s |
| Speech | 97 to 105% | 100 to 110% |

## What separates good from poor

- The slow part starts just before the key moment, not on it.
- Landing on a beat makes the change feel planned (F81).
- Made-up in-between frames bend hands, wheels and text. Use real high frame rate footage when it exists.
- A person's natural movement keeps its meaning. Don't make someone look foolish.

## Check

`look` at each piece near its joins and at the slowest part. `get_project`: no gap or overlap after the ramp. `listen` and read the captions after it.

## Limits today

The ramp is made of small steps, because the engine doesn't render a smooth speed curve yet. Very slow ramps can show the steps. The recipe refuses clips with linked sound and very short clips.

## Done when

The key moment is the slowest, no frame is visibly warped, and all later sounds and captions are still in place.

## Related skills

- [F05 Shutter and natural motion blur](../f05-natural-motion-blur/SKILL.md)
- [F14 Grouped clips (nested sequences)](../f14-grouped-clips/SKILL.md)
- [F74 Small sound effects](../f74-sound-effects/SKILL.md)
- [F81 Cutting to the beat and musical endings](../f81-beat-sync/SKILL.md)
- [H04 Source time and edit time](../h04-time-mapping/SKILL.md)
