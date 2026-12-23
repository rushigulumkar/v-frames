---
name: f19-proxies-and-cache
description: "Keep editing smooth with small copies of heavy files, while exporting from the originals. Use when 4K, high frame rate or effect-heavy footage stutters in the player."
---

# F19 · Proxies and playback cache

## Goal

Smooth editing now, full quality in the finished file.

## When to use it

- The player stutters, or `look` becomes slow with 4K footage.
- Many layers or heavy effects, such as noise reduction and stabilising.
- Not for short 1080p clips. The copies cost time and disk space for no gain.

## Look first

`study_material` shows the size and frames per second of each file. Find out if the footage or the effects are the cause: if the raw clip plays well and the edited one doesn't, proxies won't help.

## Steps

1. Heavy footage: ask the person to press "Lighter playback" beside that material. It makes a small copy in the background.
2. Go on planning while it is made. Don't judge sharpness, grain or focus from small copies.
3. Heavy effects: turn them off while cutting with `effects.toggleEnabled`, and turn them on again before the colour pass. Write a note with `remember`, so none stays off.
4. Do the expensive things last: noise reduction, stabilising and glow come after the cuts are final (F95).
5. Prepare a slow section for playback with `sequence.renderInToOut` only if the person needs to watch it smoothly.
6. Before export, check that each original file is still in place. `check_edit` names missing files.

## Starting values

| Footage | Small copy needed? |
|---|---|
| 1080p, 30 fps | No |
| 1080p, 60 fps, several layers | Sometimes |
| 4K, 30 fps | Often |
| 4K, 60 fps or 10-bit | Yes |

This is the same for long-form and short-form. Long 4K projects gain the most.

## What separates good from poor

- Final checks for focus, noise and text edges use the finished file, not the player.
- Names, sizes and positions stay the same with or without the copy. If a clip jumps, stop and report it.
- Free disk space matters: original, copy, cache and export all need room.

## Check

After export, the finished-file check compares size and frame rate with the timeline. Also `look` at one detailed frame. If it is soft while the source is sharp, report it.

## Limits today

You can't start the copies yourself: a person presses the button. Whether playback is smooth on a given computer can only be judged by the person.

## Done when

The person can play the edit, all effects are back on, originals are present, and the export has the full size.

## Related skills

- [F09 Stabilise shaky footage](../f09-stabilise/SKILL.md)
- [F72 Picture noise reduction](../f72-noise-reduction/SKILL.md)
- [F88 Resolution, ratio and frame rate](../f88-size-and-frame-rate/SKILL.md)
- [F95 Cut stages and multicam sync](../f95-cut-stages/SKILL.md)
- [H21 Long jobs](../h21-long-jobs/SKILL.md)
