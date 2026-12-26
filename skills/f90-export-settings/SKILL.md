---
name: f90-export-settings
description: "Choose the file type and data rate for delivery so the picture survives upload. Use when the edit is approved and ready to export."
---

# F90 · Container, codec and bitrate

## Goal

The file plays everywhere, looks clean, and gives the platform enough quality to work with.

## When to use it

- After the edit has passed `check_edit` and the person approved it.
- You can't export. You prepare the settings and explain them. The person presses the button.

## Look first

1. Brief and the person's taste: is there a fixed delivery preset? It beats these values.
2. What kind of picture is it? Grain, water, confetti and fast cuts need more data than a calm speaker.
3. Where does it go: upload, archive, or another editor?

## Steps

1. Upload: MP4 with H.264. It works everywhere.
2. H.265: smaller at the same quality, but the export screen only offers it when the graphics card can write it, and it isn't accepted everywhere.
3. ProRes: for archive or further editing. Very large. Not for upload from a phone.
4. Data rate: leave it empty for constant quality, or give a number in megabits a second when a platform or client asks for one.
5. CPU or GPU: a graphics card that works is chosen by itself, because it is faster. The CPU always works, and takes over if the card fails.
6. Estimate the size for the person: megabits × seconds ÷ 8 = megabytes.
7. After export, read the finished-file check together, and only then deliver.

## Starting values for H.264

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| 1080p, 30 fps | 8 to 12 Mbps | 15 to 20 Mbps |
| 1080p, 60 fps | 12 to 18 Mbps | 20 to 30 Mbps |
| 4K, 30 fps | 35 to 45 Mbps | 40 to 60 Mbps |
| 4K, 60 fps | 53 to 68 Mbps | 60 to 90 Mbps |

## What separates good from poor

- Export once from the project, in the project's size. Never re-export an exported file.
- More data than the platform keeps only costs upload time. Too little can't be repaired.
- Dark gradients and grain show a low rate first (F67).
- File names say what it is: video, format, version, date.

## Check

The finished-file check opens the real file and compares size, frame rate and length. `look` can't open exports, so the person watches fast and dark parts.

## Limits today

There is no two-pass encoding. The finished-file check names the format and the average data rate under Picture data. H.265 is only written by a graphics card: NVIDIA, or AMD and Intel in Windows, or a Mac. In Linux an AMD or Intel card draws the picture and the CPU makes the file.

## Done when

The file has the agreed format, passed the check, and the person watched it on the target device.

## Related skills

- [F67 Banding and dithering](../f67-smooth-gradients/SKILL.md)
- [F88 Resolution, ratio and frame rate](../f88-size-and-frame-rate/SKILL.md)
- [F91 Colour detail and bit depth](../f91-chroma-and-bit-depth/SKILL.md)
- [F92 Colour tags and brightness shift](../f92-colour-tags/SKILL.md)
- [F93 Keyframe spacing and sound format](../f93-seek-and-sound-specs/SKILL.md)
- [F97 Final end-to-end check](../f97-final-check/SKILL.md)
