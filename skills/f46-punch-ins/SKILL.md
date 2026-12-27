---
name: f46-punch-ins
description: "Hide a cut inside one continuous talking shot by changing the size on the cut. Use after removing pauses or mistakes from a single-camera recording."
---

# F46 · Punch-ins on jump cuts

## Goal

A jump becomes a deliberate change of closeness.

## When to use it

- One camera, one speaker, several removals.
- To add weight to a key sentence.
- Not where a supporting shot covers the cut anyway, and not on a source too small to enlarge.
- People say: cut out my mistakes, remove the parts where I stumble.

## Look first

1. `get_project`: how many cuts are on V1, and how far apart?
2. `look` at the face place on both sides of each cut. The head moves between takes.
3. Source size against video size: a 4K source in a 1080p video has plenty of room.

## Steps

1. Finish all speech cuts first (F85).
2. Fast way: recipe `punch_ins` with `track` 0 and `percent`. Every second clip gets closer.
3. Then improve it by meaning. Close for the important or personal sentence, wide for a new subject. Change single clips with `effects.setParam` on `motion` → `scale`.
4. Re-centre each close clip so the eyes stay at the same height: adjust `position` after `scale`.
5. Very short clips: keep the same size as a neighbour. Changing size every half second makes people dizzy.
6. In long videos, mix with B-roll (F11), so the trick doesn't show.
7. A slow push-in (F07) on the long close clips adds life.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Size change | 10 to 18% | 12 to 25% |
| Shortest time in one size | 3 s | 1 s |
| Largest enlargement from 1080p | 120% | 120% |
| Largest from 4K in a 4K video | 125% | 125% |

Below 8% it looks like a mistake instead of a choice.

## What separates good from poor

- Eyes stay within about 3% of the frame height across the cut.
- Two or three fixed sizes for the whole video, not a new number each time.
- Moving from close to wide feels like an ending. Use it to finish a thought.
- Headroom shrinks in the close size. Check that hair is cut on purpose, not by accident.

## Check

`look` at both sides of every changed cut and compare eye height. Read all `scale` values: only the chosen sizes appear. `look` at fine detail, such as eyelashes, on the closest clip.

## Limits today

The recipe enlarges around the middle and alternates blindly. It doesn't know where the face is or what is being said.

## Done when

Each jump is hidden by a clear size change, eye height is steady, and the closest clips are still sharp.

## Related skills

- [F01 Shot size and framing](../f01-shot-size/SKILL.md)
- [F06 Thirds, headroom and lead room](../f06-composition/SKILL.md)
- [F07 Slow zoom and push-in](../f07-slow-zoom/SKILL.md)
- [F11 Main speech and B-roll](../f11-main-and-supporting-shots/SKILL.md)
- [F85 Dead air, fillers and breaths](../f85-dead-air/SKILL.md)
- [F50 Morph cuts](../f50-morph-cuts/SKILL.md)
