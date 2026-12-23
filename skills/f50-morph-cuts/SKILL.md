---
name: f50-morph-cuts
description: "Blend two nearly identical moments of a still speaker to hide a tiny removal. Use rarely, on steady shots, when a punch-in or supporting shot isn't possible."
---

# F50 · Morph cuts

## Goal

A small removal in one sentence that nobody notices.

## When to use it

- Tripod shot, same light, same head place, mouth closed on both sides.
- The picture must stay on this face, for example in a serious statement.
- Not with moving hands, turning heads, changing backgrounds or glasses with reflections.
- Never to make a person appear to say something they didn't mean.

## Look first

1. `look` at both sides of the cut. Compare head place, tilt, eyes, mouth and shoulders.
2. If the head differs by more than about 2% of the frame, don't try it.
3. Check spare footage: half of the transition is needed on each side.

## Steps

1. Move the cut to a moment where the mouth is closed or in the same shape on both sides. Use `timeline.roll`, with the sound cut left in its own best place.
2. Level the two heads first: small `position` and `scale` changes on the second clip.
3. `sequence.applyVideoTransition` with `effect` "morph_cut" and `frames`.
4. `look` at every frame inside it.
5. If you see a double eye, a soft mouth or a waving background, shorten it by 2 frames and try once more.
6. If it still fails, remove it with `sequence.removeTransition` and use a punch-in (F46) or a supporting shot (F11).

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Length at 30 fps | 6 to 12 frames | 4 to 8 frames |
| Accepted head difference | Under 2% | Under 2% |
| How often | 0 to 3 in a video | 0 or 1 |
| Tries before giving up | 2 | 2 |

## What separates good from poor

- It is invisible or it isn't used. "Almost" looks eerie.
- The sound cut is perfect first. A click gives the trick away.
- Meaning is unchanged. Read the joined sentence and the original next to each other.

## Check

`look` at each frame in the transition, especially eyes, teeth, collar and hairline. Then ask the person to play it at normal speed, and tell them exactly where it is.

## Limits today

The engine blends pictures without following the face, so edges can turn soft. In most cases another solution is better, and you should say so.

## Done when

No looked-at frame has a double or soft feature and the person approves it, or it was replaced.

## Related skills

- [F11 Main speech and B-roll](../f11-main-and-supporting-shots/SKILL.md)
- [F46 Punch-ins on jump cuts](../f46-punch-ins/SKILL.md)
- [F51 Dissolves, fades and dips](../f51-dissolves-and-fades/SKILL.md)
- [F85 Dead air, fillers and breaths](../f85-dead-air/SKILL.md)
- [H23 Safety and privacy](../h23-safety-and-privacy/SKILL.md)
