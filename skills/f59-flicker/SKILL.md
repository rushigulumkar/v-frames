---
name: f59-flicker
description: "Reduce brightness that pulses from frame to frame because of lamps, screens or time-lapse. Use on indoor footage under LED light, slow motion and time-lapse shots."
---

# F59 · Flicker removal

## Goal

Steady light, without changing real changes in the scene.

## When to use it

- The whole picture pulses quickly.
- Not for real light changes: a party, a candle, a cloud, a flash.
- Rolling dark bands inside the picture need another answer, see step 4.

## Look first

1. `look` at 8 neighbouring moments. Is the whole frame brighter and darker, or do bands travel through it?
2. `measure_colour` at a few neighbouring frames. The average should jump up and down.
3. Is there another take without it? Use that one.

## Steps

1. Trim the clip to the part you need. The recipe works on 6 to 1,800 frames.
2. Recipe `deflicker` with `clip`. It measures every frame and corrects the exposure of each one.
3. The clip now has a `lumetri` effect with many keyframes. Do further colour work in a second effect or on an adjustment layer, so it isn't overwritten.
4. Bands inside the frame: `clip.setTimeInterpolation` with "frameBlending" or a very low `echo` can soften fast bands on still shots. Movement will smear, so look closely. Otherwise cover the shot.
5. A flickering screen in the shot: replace the screen picture (F71) or crop it out.
6. For the next shoot: shutter 1/50 or 1/100 where mains power is 50 Hz, 1/60 or 1/120 where it is 60 Hz.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Worth repairing from | About 2% jump in average brightness | About 3% |
| Clip length for one run | Up to 60 s at 30 fps | Up to 30 s at 60 fps |
| Tries before replacing the shot | 1 or 2 | 1 or 2 |

## What separates good from poor

- Slow, real changes of light stay as they were.
- The correction is small. If the recipe reports a strong correction, look for a different cause.
- Correct flicker before noise reduction, speed changes and grading.

## Check

`measure_colour` at the same neighbouring frames as before: the jumps are much smaller. `compare` two moments. Ask the person to play it, because flicker is only visible in motion.

## Limits today

The recipe evens out whole frames only. It doesn't remove bands that travel through the picture.

## Done when

Brightness no longer jumps in the readings, natural changes are intact, and the person has seen it playing.

## Related skills

- [F05 Shutter and natural motion blur](../f05-natural-motion-blur/SKILL.md)
- [F54 Exposure and contrast](../f54-exposure-and-contrast/SKILL.md)
- [F71 Clean plates, removal and screen replacement](../f71-clean-up/SKILL.md)
- [F72 Picture noise reduction](../f72-noise-reduction/SKILL.md)
