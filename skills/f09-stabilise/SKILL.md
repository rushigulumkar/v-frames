---
name: f09-stabilise
description: "Smooth unwanted camera shake without warping the picture. Use for walking shots, handheld B-roll and any hook where shaking distracts from the face or product."
---

# F09 · Stabilise shaky footage

## Goal

The camera feels held by a steady hand, and the viewer never sees the correction.

## When to use it

- Shaking pulls attention from the subject.
- Not for deliberate handheld energy, and not when a steadier take exists. A better take always beats a repaired one.
- People say: shaky, wobbly, handheld, filmed while walking.

## Look first

1. `look` at 6 or more neighbouring moments and note how far a fixed point, such as a door frame, jumps.
2. Look for things that break stabilising: big smears, a subject filling the frame, waves or crowds, or flickering light.

## Steps

1. Trim the clip to the part you need. Less footage is faster and safer.
2. `effects.apply` with `warp_stabilizer`, then `effects.stabilize` with the clip id and `wait` true.
3. Set `method` to position, scale and rotation first. It bends less than the stronger methods.
4. Start with a low `smoothness`. Raise it only until the shake stops being annoying.
5. Compare how much the picture was enlarged. If the subject is now cropped badly, lower `smoothness` or reframe (F06).
6. If you see bending, change the method, shorten the clip, or drop the effect and hide the shot under B-roll.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| `smoothness` | 10 to 30 | 15 to 40 |
| Extra enlargement you accept | Up to 8% | Up to 12% |
| Locked-off look (`result` no motion) | Only for shots filmed standing still | Same |

## What separates good from poor

- Some movement stays. A walking shot that floats like a drone feels false.
- Watch the background corners and straight lines: wobbling jelly is worse than the shake.
- Motion smears remain after stabilising and look like sudden blur. Cut around them.
- Don't combine it with a speed change on the same clip. Group the clip first with recipe `group`, then change the speed of the group.

## Check

`compare` at three moments. Then `look` at 6 neighbouring moments and check that a fixed point moves smoothly and that lines stay straight. Ask the person to play the riskiest seconds.

## Limits today

There is no shake score. You judge from frames, and one frame can't show wobble in motion. The analysis can take a while on 4K.

## Done when

The shake no longer distracts, no line bends, the subject is still well framed, and the person has the seconds to check.

## Related skills

- [F05 Shutter and natural motion blur](../f05-natural-motion-blur/SKILL.md)
- [F06 Thirds, headroom and lead room](../f06-composition/SKILL.md)
- [F10 Lens and rolling-shutter faults](../f10-lens-faults/SKILL.md)
- [F14 Grouped clips (nested sequences)](../f14-grouped-clips/SKILL.md)
