---
name: f02-lens-look
description: "Recognise how a wide, normal or long lens shaped the footage and avoid making it worse. Use when faces look stretched near the edges, when shots from different lenses must sit together, or when advising what to film."
---

# F02 · Lens and distance look

## Goal

Faces and straight lines look natural, and shots from different lenses feel like one place.

## When to use it

- A phone's ultra-wide camera bends faces or walls.
- You choose between takes of the same scene, or write a list of shots still to film.
- Not as a fix-all: the space between subject and background was set by where the camera stood. Cropping doesn't change it.

## Look first

1. `study_material` gives `camera` when the file still holds it: the camera, the lens, its focal length and what that lens does to faces. The person sees the same under Materials.
2. `look` at the corners of wide shots and at faces close to the edge.
3. Without `camera`, judge by eye. Signs of a wide lens: big nose, small ears, curved door frames, a huge room. Signs of a long lens: flat, stacked background and natural faces.
4. Save the finding with `remember`, so the same shot isn't used for a close face later.

## Steps

1. Choose the take whose lens fits the job: wide for places and movement, normal for speech, long for portraits and products.
2. In a wide shot, keep the face near the middle. For 9:16, crop so the face stays there and the stretched edges fall away.
3. Straighten visible bending with `lens_distortion` → `curvature`, starting at −5 and moving in small steps until a wall edge looks straight. Lines that bulge outward, the usual wide-lens fault, need a negative value; it fills the frame by itself and cuts a little off the edges. Lines that bend inward need a positive one, which leaves empty corners: raise `motion` → `scale` just enough to hide them.
4. Between two shots with very different lenses, put an insert or a new location. A direct cut makes the room seem to change size.
5. If the person can still film, ask for a short, exact retake: "Stand 2 metres away and use the 2x camera."

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Places | 24 to 28 mm look | 24 to 28 mm look, subject central |
| Speech | 35 to 50 mm look | 28 to 50 mm look |
| Portrait or product | 70 to 100 mm look | 50 to 85 mm look |
| Straightening | `curvature` −5 to −15 | `curvature` −5 to −10 |

These are full-frame figures. On a phone, 1x is roughly 24 to 26 mm and 2x or 3x suits faces.

## What separates good from poor

- Straightening is felt, not seen. Too much makes the middle bulge the other way.
- The same person keeps the same face shape from shot to shot.
- Don't promise to turn wide footage into a portrait lens look. Extra blur (F03) isn't the same thing.

## Check

`look` at a frame with a straight edge near the side, before and after with `compare`. Look for black corners at the start, middle and end of the clip.

## Limits today

Lens details are only there in files straight from a camera or phone. Editing and chat apps usually remove them. Some files give a focal length without the full-frame figure, and then `says` is empty. v-frames can't undo stretched faces. Most of this factor is decided while filming.

## Done when

No face is visibly stretched, straight things look straight, and no empty corner shows.

## Related skills

- [F01 Shot size and framing](../f01-shot-size/SKILL.md)
- [F03 Depth of field and background blur](../f03-background-blur/SKILL.md)
- [F10 Lens and rolling-shutter faults](../f10-lens-faults/SKILL.md)
- [F62 Shot matching](../f62-shot-matching/SKILL.md)
