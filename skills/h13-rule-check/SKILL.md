---
name: h13-rule-check
description: "Run the automatic check on the edit, repair real faults and explain intended exceptions. Use after the fine cut, after big changes and right before export."
---

# H13 · Rule checker before export

## Goal

Simple mistakes never reach the export.

## When to use it

- When you think a stage is finished.
- Not after each small step. `look` is quicker there.

## Look first

Is the edit complete enough to check? A half-built timeline gives a long list of expected warnings.

## Steps

1. Call `check_edit`. Read every line, with its second.
2. Sort: "fail" must be repaired. "Look" must be examined and then repaired or explained.
3. Repair in this order: missing files, black gaps, flashes, captions, text position, opening, pace, sources and licences.
4. `look` at each place before you change it. Sometimes the rule is wrong and the picture is right.
5. Run the check again after the repairs. New faults often come from repairs.
6. Then check what the rules can't: names and numbers, faces under text, lips, taste, side safe areas, the length against the brief.
7. Report in two groups: "Repaired" and "Left on purpose, because ...".

## Starting values

| The check looks for | Limit |
|---|---|
| Flash | A clip shorter than 0.12 s |
| No change in vertical videos | More than 6 s |
| Weak opening in vertical videos | Only plain footage in the first 2 s |
| Text height in vertical videos | Outside 8 to 80% |
| Reading time | Shorter than 0.5 s and 0.15 s more for each word |
| Text cut off | Part of the words is outside the picture |
| Rounds of repair | Up to 3 |

Long-form and short-form both get the checks for gaps, flashes, files, captions and sources.

## What separates good from poor

- You never bend a good edit only to silence a warning.
- You never call a video good because the check is empty. It finds errors, not quality.
- Every exception has a reason that the person can understand.

## Check

The last run comes after the last edit. There is no "fail", and each "look" has an answer.

## Limits today

These are rules of thumb. They don't read brand rules, spelling, faces, contrast or lip sync, and they don't block the export button.

## Done when

No fails are left, all hints are answered, and your own checks for the blind spots are done.

## Related skills

- [H14 Reading and explaining errors](../h14-error-messages/SKILL.md)
- [H15 Reading the finished-file check](../h15-finished-file-check/SKILL.md)
- [H17 Fix loop with limits](../h17-fix-loop/SKILL.md)
- [F43 Safe areas](../f43-safe-areas/SKILL.md)
- [F84 Pattern interrupts](../f84-pattern-interrupts/SKILL.md)
- [F97 Final end-to-end check](../f97-final-check/SKILL.md)
