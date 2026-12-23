---
name: h15-finished-file-check
description: "Use the automatic report on the exported file to decide between deliver, repair and ask. Use after every export."
---

# H15 · Reading the finished-file check

## Goal

The decision to deliver rests on the real file.

## When to use it

- After each export. The check runs by itself, and you read the result with `get_project`.
- Not as a replacement for watching it. F97 describes the complete final check.

## Look first

Does the report belong to the newest export? Compare its time and name. An old good report means nothing.

## Steps

1. Read all lines: size, frame rate, length, black, frozen picture, loudness, loudest moment, phone speaker, silence.
2. For each finding, take the second and look at the same place in the edit with `look` or `listen`.
3. Decide on the cause:
   - Fault also in the edit: repair the edit.
   - Only in the file: export problem. Suggest the CPU, or another format.
   - Intended, such as a planned dip or a still photo: explain.
4. Wrong size or rate: compare the export settings with the project and the brief.
5. Loudness wrong: use F82. Phone speaker wrong: find the stereo sound that cancels itself.
6. After a repair the person exports again, and the new file gets a new report.
7. Tell the person the result, and separately what the machine can't know.

## Starting values

| The report's limits | Value |
|---|---|
| Length | Within 0.25 s |
| Black picture | 0.4 s or longer |
| Frozen picture | 3 s or longer |
| Loudness | −17 to −12 LUFS |
| Loudest moment | −0.5 dB or lower |
| Loss on one speaker | Under 6 dB |
| Silence | Longer than 2 s |

They apply to long-form and short-form. The goals in F82 are tighter.

## What separates good from poor

- "Passed" is told with its meaning: technically clean, not necessarily good.
- A finding at the same second in two exports comes from the edit.
- You don't lower the standard to finish sooner.

## Check

No fail is open, each hint has a reason, and the report is newer than the last edit.

## Limits today

It doesn't find clicks, wrong captions, lip errors, spelling, colour shifts or very short flashes. A person must watch for them.

## Done when

The newest file has a clean or explained report, and the person knows what they still have to check.

## Related skills

- [H13 Rule checker before export](../h13-rule-check/SKILL.md)
- [H17 Fix loop with limits](../h17-fix-loop/SKILL.md)
- [H18 Approval gates](../h18-approvals/SKILL.md)
- [F82 Loudness, peaks and mono safety](../f82-loudness/SKILL.md)
- [F90 Container, codec and bitrate](../f90-export-settings/SKILL.md)
- [F97 Final end-to-end check](../f97-final-check/SKILL.md)
