---
name: f91-chroma-and-bit-depth
description: "Avoid blurry coloured text and rough gradients caused by how video files store colour. Use when choosing text colours, planning strong grading, or picking a master format."
---

# F91 · Colour detail and bit depth

## Goal

Coloured edges stay clean and gradients stay smooth in the delivered file.

## When to use it

- Thin red, blue or pink text, small coloured icons, screen recordings.
- Heavy colour changes, green screen, archive masters.

## Look first

1. What will be delivered? H.264 for the web stores full detail for brightness, but only a quarter of the detail for colour (4:2:0, 8-bit).
2. `look` at coloured text on dark or coloured backgrounds. These suffer most.
3. Source: many phones and cameras record 8-bit 4:2:0. Strong grading shows its limits quickly.

## Steps

1. Make text differ in brightness, not only in colour. White or bright yellow on dark is safe. Red on black or blue on black isn't.
2. Give coloured text a white or black outline or a pill (F39). Then the edge is carried by brightness.
3. Use thicker letters and larger sizes for coloured words.
4. Grade gently on 8-bit sources, and add light grain on smooth areas (F67).
5. For a master or further work, recommend ProRes. It keeps more colour detail and more steps.
6. Deliver the web version from the project, not from a compressed copy.
7. Screen recordings: enlarge the area, so coloured code or links get more pixels.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Delivery | 8-bit 4:2:0 | 8-bit 4:2:0 |
| Master | ProRes, 10-bit 4:2:2 | Same, if wanted |
| Thinnest coloured line at 1080 | 4 px | 6 px |
| Smallest coloured text | 3.5% of the frame height | 4% |

## What separates good from poor

- Test the brand colour as text on the real background. If it blurs, use it for the pill and keep the letters white.
- A 10-bit export doesn't add steps that an 8-bit source never had.
- Strong red and blue next to each other flicker to the eye, apart from any file format.

## Check

After export, the person looks at one frame with coloured text at full size on a phone and a computer. In the edit, imagine the frame in black and white: is the text still readable?

## Limits today

`look` pictures are small and compressed, so they can't prove how clean an edge is. The finished-file check names the file format, not its colour detail: H.264 is 8-bit 4:2:0, ProRes 10-bit 4:2:2.

## Done when

All text can be read by brightness alone, coloured edges are clean in the exported file, and the master format fits its purpose.

## Related skills

- [F39 Backing pills, glass cards and shadows](../f39-text-backing/SKILL.md)
- [F60 Colour spaces and log footage](../f60-colour-conversion/SKILL.md)
- [F67 Banding and dithering](../f67-smooth-gradients/SKILL.md)
- [F90 Container, codec and bitrate](../f90-export-settings/SKILL.md)
