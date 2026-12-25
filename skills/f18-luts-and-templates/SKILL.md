---
name: f18-luts-and-templates
description: "Apply a colour look file with the right strength, and keep repeatable designs consistent. Use when the person has a .cube file, when footage is in a log format, or when a series must look the same every time."
---

# F18 · LUTs and reusable looks

## Goal

The same look and the same design on every video, adapted to each shot instead of poured over it.

## When to use it

- A camera maker's conversion file for flat log footage.
- A creative look the person already owns.
- A series: same titles, colours and positions each time.
- Not to rescue wrong exposure or white balance. Fix those first, or the look makes them worse.

## Look first

Find out which kind of LUT it is. A conversion LUT expects flat log footage. A creative LUT expects normal footage. Using the wrong one gives crushed or neon pictures. `measure_colour` before you begin.

## Steps

1. Ask the person to add the .cube file in the Effects tab. Then use recipe `lut` with the clips and its exact `name`.
2. Conversion LUT: apply it once, to the log clips only, before other colour work (F60).
3. Creative look: correct the clip first (F54, F61), apply the look, then soften it. Put it on an adjustment layer (F13) and lower the layer's `opacity` when you want one strength for all.
4. Look at skin after applying. If faces turn orange or grey, reduce the strength before touching anything else.
5. For repeated designs, finish one, let the person approve it, and keep it with `save_look` {clip, name}. On footage it keeps colour and effects; on a title it keeps the whole design with its movement. It never replaces an earlier one, so choose a clear name.
6. In the next video, `savedLooks` in `get_project` lists them. Use recipe `look` {clips, name}, or `saved_title` {name, start, texts} with the new words in order.
7. Rules that aren't in the design, such as when a title comes, belong in `learn_taste`.
8. Built-in looks exist too: `lumetri.setLook` with a "builtin:" id, and `look_intensity` for strength.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Creative strength | 30 to 60% | 40 to 75% |
| Conversion LUT | 100% | 100% |
| Looks in one video | 1, a second only for flashbacks | 1 |

## What separates good from poor

- One look over well-matched shots. Two LUTs on one clip is almost always a mistake.
- Night, daylight and screen recordings need different strengths. Screen recordings usually need none.
- A template has rules: which parts may change (words, picture) and which may not (logo, colours, order).
- Fill every template field. "Your name here" in a finished video is unforgivable.

## Check

`compare` on a face, a dark shot and a bright shot. `measure_colour`: no new clipping. Read every word in every template on screen.

## Limits today

A saved title fits only videos of the same width and height. Effects that follow a face or a person in their own footage aren't kept. Template files from other programs can't be opened. Only the person can delete a saved look, in the Effects tab. The recipe `lut` sets the input conversion slot at full strength.

## Done when

The right kind of LUT is used once per clip, skin still looks like skin, and series rules are saved.

## Related skills

- [F13 Adjustment layers](../f13-adjustment-layer/SKILL.md)
- [F37 Lower thirds](../f37-name-banners/SKILL.md)
- [F54 Exposure and contrast](../f54-exposure-and-contrast/SKILL.md)
- [F60 Colour spaces and log footage](../f60-colour-conversion/SKILL.md)
- [F64 Skin tones and selected colours](../f64-skin-and-selected-colours/SKILL.md)
- [F65 Colour harmony and split toning](../f65-colour-harmony/SKILL.md)
- [H19 Style memory](../h19-style-memory/SKILL.md)
