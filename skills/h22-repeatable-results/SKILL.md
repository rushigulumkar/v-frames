---
name: h22-repeatable-results
description: "Make sure a video can be exported again later and look the same. Use for series, templates, corrections after delivery and any project that must last."
---

# H22 · Same input, same output

## Goal

Changing one word next month changes one word, and nothing else.

## When to use it

- Series, client work, versions in several languages.
- For a quick throwaway clip, the first two steps are enough.

## Look first

What could change by itself? Files outside the project, fonts, graphics cards, program versions, AI voices that sound different each time.

## Steps

1. Use only material that was added to the project. No links to a memory stick or a download folder.
2. Keep generated things, such as an AI voice or picture, as files in the materials. Don't plan to make them again: the result may differ.
3. Note the export settings with `remember`: size, frame rate, format, data rate, CPU or GPU.
4. For files that must match closely, use the CPU for all of them. Different graphics cards can give slightly different pixels.
5. For effects with random movement (`camera_shake`, `wiggle`, `noise`), leave the clip and its values alone. Moving or cutting it can change the pattern.
6. Make other shapes from a copy of the approved video (F88), and check every reframed shot in the copy.
7. After an update of the app, export a short test and compare it with the old file before delivering.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Test after an update | 10 s with text, effects and music | 5 s |
| Settings to note | 6: size, rate, format, data rate, CPU or GPU, app version | Same |
| Fonts per video | Up to 2 | Up to 2 |

## What separates good from poor

- The person can find the source project of each delivered file, because names and dates match.
- Missing fonts are noticed: letters suddenly look different or lines break elsewhere.
- "Same" means the same to the viewer. Files needn't be equal in every byte.

## Check

After the second export, compare length, loudness and 5 moments with the first. In the edit, `look` at the same 5 seconds before and after.

## Limits today

v-frames has not measured how equal two exports are. It doesn't store the settings beside the file, so your note is the record.

## Done when

All materials are inside the project, settings are noted, and a repeated export shows no visible difference.

## Related skills

- [H08 One structured project](../h08-one-project/SKILL.md)
- [H21 Long jobs](../h21-long-jobs/SKILL.md)
- [F18 LUTs and reusable looks](../f18-luts-and-templates/SKILL.md)
- [F88 Resolution, ratio and frame rate](../f88-size-and-frame-rate/SKILL.md)
- [F90 Container, codec and bitrate](../f90-export-settings/SKILL.md)
- [F94 Track order, markers and names](../f94-track-order/SKILL.md)
