---
name: f92-colour-tags
description: "Make sure the exported video looks the same in browsers, phones and players as in the editor. Use when an export looks washed out, too dark or different between devices."
---

# F92 · Colour tags and brightness shift

## Goal

The colours the person approved are the colours the viewer sees.

## When to use it

- Before the first export of a series, and whenever somebody says "it looked different in the editor".
- Do it before changing the grade. Often the picture is right and the player is not.

## Look first

1. Read Colour marks in `finishedFileChecks` of `get_project`: it says what the finished file really tells players. Read the video's colour space there too. For the web it should be BT.709.
2. Were any HDR or log clips converted correctly (F60)? A wrong conversion looks the same as a wrong tag.
3. Ask exactly: which file, which app, which device, and what does it look like there?

## Steps

1. Set `workingSpace` "rec709" with `sequence.settings` for normal delivery.
2. Export a short, honest test: a face, a dark scene, a grey area.
3. Compare the same second in the editor, in a browser and on a phone. Turn off automatic screen modes such as True Tone, night colours and energy saving on both.
4. All players differ from the editor in the same way: the project or export is wrong. Check the conversion and the tags.
5. Only one player differs: that player reads the brightness curve differently. This is known from QuickTime on a Mac. Don't change the grade for it.
6. Never correct a player's fault inside the grade. It would be wrong everywhere else.
7. Save the finding with `remember`, or the final choice with `learn_taste`.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Colour space tag | BT.709 | BT.709 |
| Brightness range | Limited (TV range) | Limited |
| Reference to trust | Current browser, plus one phone | Phone app, plus browser |
| Test length | 10 s | 5 s |

## What separates good from poor

- Compare the same frame at the same screen brightness.
- Washed-out blacks everywhere usually mean a wrong brightness range, not a wrong grade.
- HDR uploads need a full HDR path. Mixed tags give glowing or grey pictures.

## Check

Name the three compared places and the result for each: same, lighter, darker. `measure_colour` at that second gives the value in the edit.

## Limits today

The finished-file check reads the colour marks of MP4 and MOV files, but doesn't compare colours. The comparison is done by a person's eyes.

## Done when

Editor, browser and phone show the same frame alike, or the one different player is known and explained.

## Related skills

- [F54 Exposure and contrast](../f54-exposure-and-contrast/SKILL.md)
- [F60 Colour spaces and log footage](../f60-colour-conversion/SKILL.md)
- [F66 Reading colour measurements](../f66-scopes/SKILL.md)
- [F90 Container, codec and bitrate](../f90-export-settings/SKILL.md)
- [F97 Final end-to-end check](../f97-final-check/SKILL.md)
