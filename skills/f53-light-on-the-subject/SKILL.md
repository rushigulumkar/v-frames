---
name: f53-light-on-the-subject
description: "Judge key, fill and rim light on a face or product and improve it within honest limits. Use when a face is flat, half dark or melts into the background, and when advising on filming."
---

# F53 · Light on the subject

## Goal

The face is clear, has shape, and stands apart from the background.

## When to use it

- Choosing between takes, repairing uneven light, preparing advice for the next shoot.
- Not to fake a completely different lighting situation.

## Look first

1. `look` at the face. Find the brighter side, the darker side and the light on hair and shoulders.
2. `measure_colour` at the same second for the whole frame's levels.
3. Are the eyes visible? Is there a small light reflection in them? Are two colours of light mixed?

## Steps

1. Choose the best-lit take before any repair.
2. Whole face too dark: raise `exposure` or `shadows` in `lumetri` for the clip (F54).
3. One side too dark: apply `lumetri` a second time, add a soft oval mask over that side with `masks.add`, and raise `exposure` a little (F55).
4. Flat light: darken the side away from the main light a little with a soft mask. Shape comes from difference.
5. Subject melts into the background: darken the background with an inverted mask, or cool it slightly. That works like a rim light without inventing one.
6. `lighting_effects` can add a soft pool of light for graphics and products. On faces it looks artificial.
7. Give one clear filming tip for next time: "Face the window, turn 45 degrees, and move 1.5 metres away from the wall."

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Bright side against dark side | 2 to 1, up to 4 to 1 for mood | 1.5 to 1, up to 2 to 1 |
| Face lift with a mask | 0.2 to 0.6 stops | 0.3 to 0.7 stops |
| Background darker by | 0.2 to 0.6 stops | 0.2 to 0.5 stops |
| Mask `feather` at 1080 | 120 to 250 px | 120 to 250 px |

## What separates good from poor

- The light still comes from one believable direction.
- Noise appears when dark skin or shadows are lifted. Lift less and clean gently (F72).
- All skin tones keep their real depth. Clear doesn't mean lighter.
- The same person has the same light through one scene.

## Check

`compare` at the start, middle and end, because heads move out of still masks. Look for a visible oval, grey shadows and changed skin colour.

## Limits today

Masks don't find faces. Real light direction, harsh shadows across a face and missing eye light can't be repaired. Say what must be filmed again.

## Done when

Eyes and expression are easy to read on a phone, the mask can't be seen, and limits were told honestly.

## Related skills

- [F03 Depth of field and background blur](../f03-background-blur/SKILL.md)
- [F54 Exposure and contrast](../f54-exposure-and-contrast/SKILL.md)
- [F55 Relighting with soft masks](../f55-relighting-masks/SKILL.md)
- [F61 White balance](../f61-white-balance/SKILL.md)
- [F72 Picture noise reduction](../f72-noise-reduction/SKILL.md)
