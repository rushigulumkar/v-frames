---
name: f97-final-check
description: "Check the exported file itself, by machine and by watching it completely, before anybody publishes it. Use after every export."
---

# F97 · Final end-to-end check

## Goal

The delivered file, not the project, is proven to be right.

## When to use it

- After each export, even after a "tiny" correction.
- `check_edit` before the export is a separate step. It checks the plan, this checks the result.

## Look first

Read the finished-file report in `get_project` or ask the person for it. Note every "fail" and "look" with its second.

## Steps

1. Before export: `check_edit`, repair every fail, explain every "look".
2. Export is done by the person.
3. Report: size, frame rate, length, black, frozen picture, loudness, loudest moment, phone speaker, silence. Each fail is a reason to repair and export again.
4. Judge the "look" lines: a planned dip to black or a still photo is fine. Say so with the reason.
5. The person watches the whole file once without stopping, on a phone with its own speaker. Then once with headphones.
6. Ask for exact seconds and use this list: spelling, names, numbers, captions against speech, lips, clicks, music level, logos, private data, first frame, last frame.
7. Vertical: is anything hidden under the app's buttons? Does the loop work?
8. Repair, export again, and repeat the check on the changed part and the whole report.
9. After 3 rounds, stop and list what remains (H17).

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Full viewings | 1 complete, plus all risky parts | 2 complete |
| Devices | Computer and headphones, phone | Phone speaker, headphones |
| Loudness | −14 LUFS, ±1 | −14 to −16 LUFS |
| Fails accepted | 0 | 0 |

## What separates good from poor

- Fresh eyes find more. Someone who hasn't seen the edit is the best checker.
- Read all text on screen backwards, word by word. Spelling errors hide in reading flow.
- Watch the first 3 seconds and the last 3 seconds twice.
- Say "checked by machine" and "watched by a person" separately. They aren't the same.

## Check

The report belongs to the newest file: compare its time and length. All fails are gone, every "look" has a reason, and the person's list is empty.

## Limits today

The machine check doesn't compare captions with speech, and it doesn't detect clicks, lip-sync errors, spelling or colour shifts. A person must find those.

## Done when

The newest file has no fails, a person watched all of it, and remaining doubts are written down.

## Related skills

- [F36 Captions and subtitles](../f36-captions/SKILL.md)
- [F43 Safe areas](../f43-safe-areas/SKILL.md)
- [F82 Loudness, peaks and mono safety](../f82-loudness/SKILL.md)
- [F90 Container, codec and bitrate](../f90-export-settings/SKILL.md)
- [F92 Colour tags and brightness shift](../f92-colour-tags/SKILL.md)
- [H15 Reading the finished-file check](../h15-finished-file-check/SKILL.md)
- [H17 Fix loop with limits](../h17-fix-loop/SKILL.md)
- [H18 Approval gates](../h18-approvals/SKILL.md)
