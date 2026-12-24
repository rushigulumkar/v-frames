---
name: h14-error-messages
description: "Turn a refused edit or failed step into a precise repair, and tell the person clearly what happened. Use whenever a tool returns an error."
---

# H14 · Reading and explaining errors

## Goal

One error, one cause, one repair. No guessing.

## When to use it

- Any refused edit, missing file, failed export or empty result.

## Look first

Read the whole message. It names the step that failed and whether something changed. For a refused `edit`, nothing changed.

## Steps

1. Sort the error:
   - Outdated version: read the project again (H11).
   - Unknown command, effect or setting: `find_commands`, correct the name (H09).
   - Wrong value: check the unit and the allowed range.
   - Unknown clip or track: read fresh ids.
   - Not allowed or needs approval: ask the person (H18).
   - Material problem, such as too short, no sound, no spare footage: change the plan, not the number.
2. Find the cause before trying again. The second try must differ from the first for a reason.
3. Change one thing and send it again.
4. After two failures with the same message, choose another way to the same result.
5. Tell the person only what they need: what didn't work, what it means for the video, what you did instead, and what you need from them.
6. Save a lasting discovery with `remember`: "PROBLEM: clip 7 has no spare footage at the end".

## Starting values

| | Value |
|---|---|
| Tries with the same approach | 2 |
| Different approaches | Up to 3 |
| Length of the message to the person | 1 to 3 sentences |

The same applies to long-form and short-form.

## What separates good from poor

- "The clip ends 4 frames too early for a dissolve, so I used a hard cut" is useful. "An error occurred" isn't.
- You don't blame the person or the tool.
- You never report a failed step as done, not even in passing.
- You don't try to get around a refusal that protects something.

## Check

After the repair, read the project and `look`: the wanted result is there. Nothing else changed.

## Limits today

Errors about a command say what to do next and list the command's inputs. Some still come from the engine in technical language. Translate them.

## Done when

The cause is known, the result was reached or an alternative was agreed, and the person heard the truth in plain words.

## Related skills

- [H09 Finding and using edit commands](../h09-edit-commands/SKILL.md)
- [H10 All-or-nothing edits](../h10-safe-edits/SKILL.md)
- [H11 Outdated edits](../h11-version-check/SKILL.md)
- [H17 Fix loop with limits](../h17-fix-loop/SKILL.md)
