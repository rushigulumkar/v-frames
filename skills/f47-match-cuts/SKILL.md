---
name: f47-match-cuts
description: "Join two different shots through a shared shape, movement, colour or sound. Use for a memorable link between hook and explanation, past and present, or two places."
---

# F47 · Match cuts

## Goal

The viewer feels a connection first and understands it a moment later.

## When to use it

- Two shots really share something, and the link means something for the story.
- Once or twice per video. It is a spice.
- Not when the shots only half match. A plain cut is better than a failed trick.

## Look first

1. Read your saved notes from `get_project` for shots with round objects, doors, turning heads, falling things, strong single colours.
2. `look` at the candidates and write down for each: place and size of the shape (0 to 1), direction, colour, brightness.
3. `find_matches` {clip} looks through every video for moments like the end of this clip, by shape, colour and movement. `alike` goes to 100; under 55 is a weak match. `shares` says whether one thing matches, such as a ball in front of another background, or the whole picture.
4. For a sound match, find two sounds with the same rhythm or tone: a knock and a drum hit.

## Steps

1. Choose what is shared: shape, movement, colour or sound. One strong match is enough.
2. Shape or thing found with `find_matches`: recipe `match_cut` with its `item`, `second`, `zoom` and `shift` puts it right after the clip, at the same place and size. By hand: bring both to the same place and size with `scale` and `position`. Correct tilt with `rotation`.
3. Movement: leave the first shot in the middle of a movement and enter the second at the same stage of its movement. Use `timeline.slip` on the second clip to find the frame.
4. Colour: compare with `measure_colour` and bring the first frames closer, then return to the normal grade over about a second.
5. Sound: let one sound run over the cut, or put the hit exactly on it.
6. Use a hard cut. A dissolve of 4 to 8 frames can help shapes, never movement.
7. Offer the person two versions if you are unsure. This is taste.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Shape seen before the cut | 0.8 s or more | 0.4 s or more |
| Shape seen after the cut | 0.8 s or more | 0.4 s or more |
| Difference in place | Under 5% of the frame | Under 7% |
| Difference in size | Under 10% | Under 15% |

## What separates good from poor

- The shared thing is the main thing in both pictures.
- The background may differ completely. That is the surprise.
- The idea is respectful: matching a tragedy with a product isn't clever.

## Check

`look` at the last and first frame together and lay them over each other in your mind. Then ask the person, without explaining it: "What did you notice at 14 seconds?"

## Limits today

`find_matches` compares pictures, not meaning. A car and a phone can match, and it doesn't know if the link fits the story. It looks at two moments a second, doesn't correct tilt, and finds nothing in still pictures. Sounds are not compared.

## Done when

Place, size or direction line up within the values, and the person sees the link without help.

## Related skills

- [F32 Shape morphing](../f32-shape-change/SKILL.md)
- [F44 Hard cuts](../f44-hard-cuts/SKILL.md)
- [F81 Cutting to the beat and musical endings](../f81-beat-sync/SKILL.md)
- [F86 Eye trace and continuity](../f86-eye-trace/SKILL.md)
- [F87 Seamless loops](../f87-loops/SKILL.md)
- [H01 Footage index](../h01-footage-index/SKILL.md)
