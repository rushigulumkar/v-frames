---
name: h08-one-project
description: "Treat the timeline as the single truth for the person, the agent and the export. Use whenever you describe, change or hand over the state of a video."
---

# H08 · One structured project

## Goal

What you say, what the person sees and what gets exported are the same thing.

## When to use it

- Always. Especially after a pause, after the person edited, and before you report results.

## Look first

Call `get_project`. Not your memory, not the plan, not the last message. Look at the version number, the clips, their tracks and their effects.

## Steps

1. Read first, then act, then read again. Your picture of the project is out of date after each change.
2. Use the numbers that the project gives for clips, tracks and materials. Never guess an id, and don't reuse one from an earlier session.
3. Make the change on the timeline itself, through `edit`, `recipe` or `add_captions`. A description in the chat changes nothing.
4. If the plan and the timeline differ, the timeline shows what is. The plan shows what was wanted. Name the difference.
5. When the person has changed something by hand, accept it. Ask before undoing it.
6. Make a version in another shape as a copy: recipe `format` with `copy` true. Don't keep two half-finished versions in one timeline.
7. For a handover, summarise from the project: length, shape, tracks, open markers, known problems.

## Starting values

| Moment | Read the project again |
|---|---|
| Start of any request | Always |
| After your own edit | Always, at least the version and changed clips |
| Refused edit | Always |
| Before saying "ready" | Always, with `check_edit` |

The same applies to long-form and short-form.

## What separates good from poor

- You report states, not hopes: "Captions are on 14 of 14 sentences", because you counted.
- Small, named steps make the project readable for others (F94).
- Notes and markers are in the project, not only in the chat.

## Check

Choose one statement you made about the video and prove it from `get_project`. Then `look` at that place. Both agree.

## Limits today

The brief and notes are kept beside the timeline, not inside it, and the person's taste is kept for all projects together. If somebody copies only the project file, they may be missing.

## Done when

Your description matches the project, no id or time comes from memory, and variants are separate copies.

## Related skills

- [H04 Source time and edit time](../h04-time-mapping/SKILL.md)
- [H09 Finding and using edit commands](../h09-edit-commands/SKILL.md)
- [H10 All-or-nothing edits](../h10-safe-edits/SKILL.md)
- [H11 Outdated edits](../h11-version-check/SKILL.md)
- [F94 Track order, markers and names](../f94-track-order/SKILL.md)
