---
name: f71-clean-up
description: "Hide a wire, blemish, logo or tripod, or put a new picture on a filmed screen. Use for small distractions in steady shots, and to decide when a crop is the better answer."
---

# F71 · Clean plates, removal and screen replacement

## Goal

The distraction is gone and nobody sees where it was.

## When to use it

- A small thing in a still background: a cable, a socket, a sticker, dust.
- A screen with glare or private content.
- Not to remove facts that matter: safety signs, damage, warnings, labels, people in documentary footage. Ask the person when in doubt.

## Look first

1. `look` at 6 moments. Does the camera move? Does anyone walk in front of it? Does the light change?
2. Is there a moment, or a neighbouring area, that shows the clean background?
3. Try first in your mind: would a crop (F06), a graphic or a supporting shot solve it in one step?

## Steps

1. Easiest: enlarge and move the shot so the thing is outside the frame.
2. Something small that stands still: recipe `remove_thing` {clip, area, second}. `area` is a box around it with a little room, and `second` a moment when it is there. It fills the place and follows a moving camera. If a still shot shows the place empty at another moment, add `clean_second`: that is always truer.
3. `passes` names the seconds when someone walks in front. The patch would cover them, so cut it out there or end the shot earlier.
4. By hand, still camera, clean moment available: place the same clip above itself, freeze the clean frame with `clip.frameHold`, and mask only the small area with a soft edge.
5. Clean area beside it: place the clip above itself, shift it with `position` so that clean background covers the thing, and mask it.
6. Add light grain over the patch, so it doesn't look frozen.
7. Screen replacement: recipe `on_surface` (F26) puts the new picture on the screen and follows it. Then brightness lowered to a believable screen, slight blur, and the old reflections back on top with "Screen" at low strength.
8. Text on the new screen must be real and approved by the person.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Patch size | Up to 5% of the picture | Up to 8% |
| `feather` at 1080 | 8 to 25 px | 8 to 25 px |
| Longest patched shot | 10 s | 4 s |
| Screen brightness | 70 to 90% of white | 75 to 95% |

## What separates good from poor

- The patch has the same grain, light and sharpness as its surroundings.
- When someone passes in front, the patch must go behind them. If it can't, end the shot earlier.
- Lines, such as floorboards, continue through the patch.
- Tell the person about every removal, so they can judge honesty and rights.

## Check

`compare` at 4 moments. `look` at every moment where something passes near the patch. Ask the person to approve the clip in motion.

## Limits today

`remove_thing` doesn't work on things that move or change their shape, and `followsCamera` fails where the place has no detail. Filling needs a free model that only the person can download, and it invents what was behind: say so. The `clone` effect only repeats the picture in a grid; it isn't a retouching brush.

## Done when

No patch edge or frozen spot shows, nothing important was hidden, and the person approved it.

## Related skills

- [F06 Thirds, headroom and lead room](../f06-composition/SKILL.md)
- [F26 Motion and surface tracking](../f26-tracking/SKILL.md)
- [F29 Speed changes and ramps](../f29-speed-ramp/SKILL.md)
- [F62 Shot matching](../f62-shot-matching/SKILL.md)
- [F70 Mask feather and edge choke](../f70-mask-edges/SKILL.md)
- [H23 Safety and privacy](../h23-safety-and-privacy/SKILL.md)
