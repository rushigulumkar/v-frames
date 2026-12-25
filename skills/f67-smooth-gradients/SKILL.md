---
name: f67-smooth-gradients
description: "Stop skies, walls and dark gradients from breaking into visible steps after upload. Use on smooth backgrounds, vignettes, title cards with gradients and night scenes."
---

# F67 · Banding and dithering

## Goal

Smooth areas stay smooth, even after an app has compressed the video again.

## When to use it

- Dark or single-colour gradients, blue skies, soft shadows, glows.
- Not on footage that already has natural noise, and not on screen recordings with flat colours.

## Look first

`look` at the smoothest and darkest parts. Steps are easiest to see there. Is the source already banded? Then grain can only hide it a little. On a background without detail, `gaussian_blur` on the clip, with the grain recipe above it, removes most of the steps.

## Steps

1. Avoid the cause: large corrections on 8-bit footage pull the steps apart. Make smaller changes, or use the better source.
2. In graphics, prefer gradients between clearly different values. A very long, very dark gradient has too few steps to be smooth.
3. Recipe `smooth_gradients` lays very light grain over the whole video.
4. If only one shot needs it, trim that layer to the shot, or put `noise` on the clip with `amount` 3 and `color` false. Coloured grain is weaker, and the export removes it.
5. Keep captions above the grain layer.
6. Export with a high data rate (F90). Low rates remove the grain first and bring the bands back.
7. Upload a short private test when a dark gradient is important, and look on a phone.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| `noise` `amount` | 3 | 3 to 4 |
| Data rate for dark gradients | Upper end of the range in F90 | Upper end |
| Background black in graphics | Slightly above pure black, about #0c0c0c | #101010 |

## What separates good from poor

- The grain can't be seen at normal distance.
- Moving grain, not a fixed pattern.
- Grain under 2.5 is no help: the export smooths it away, and the steps stay.
- One grain layer only. Texture overlays (F15) already do this job.
- More grain needs more data. Too much makes everything worse after upload.

## Check

`compare` a smooth area before and after. After export, look at the same second of the finished file for steps. Ask the person to look at the uploaded version on their phone.

## Limits today

No tool here measures banding. `look` pictures are small and compressed themselves, so they may show steps that aren't in the video, or hide them.

## Done when

Smooth areas in the exported file show no steps on a phone, and the grain isn't noticed.

## Related skills

- [F13 Adjustment layers](../f13-adjustment-layer/SKILL.md)
- [F15 Texture overlays](../f15-texture-overlays/SKILL.md)
- [F56 Vignette](../f56-vignette/SKILL.md)
- [F90 Container, codec and bitrate](../f90-export-settings/SKILL.md)
- [F91 Colour detail and bit depth](../f91-chroma-and-bit-depth/SKILL.md)
