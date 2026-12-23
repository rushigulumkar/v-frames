---
name: h10-safe-edits
description: "Group changes that belong together so either all of them happen or none. Use for every edit with more than one step."
---

# H10 · All-or-nothing edits

## Goal

The person never finds a half-finished change.

## When to use it

- Moving text with its background, cutting picture with its sound, replacing one shot by another.
- Not for unrelated changes. Those are separate edits with separate undo steps.

## Look first

Read the newest `version` with `get_project`. List all things that must change together. What would look broken if only half of it happened?

## Steps

1. Write the group in the right order: make room, place, adjust, add effects, clean up.
2. Send it as one `edit` with `version`, a clear `label` and the `edits`.
3. Refer to new clips with `"$1/clips/0"` and so on, never with a guessed id.
4. Apply an effect before you set its values.
5. Accepted: read the new version, then `look` at the riskiest place.
6. Refused: nothing changed. Read which step failed and why, repair only that, take the newest version and send the whole group again.
7. If a large group keeps failing, divide it into smaller groups that each leave a good state.
8. Wrong result although accepted: `undo_my_last_edit`, then think again. Don't pile corrections on top.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Commands per group | 2 to 20 | 2 to 20 |
| Groups per idea | 1 | 1 |
| Same refusal before a new approach | 2 | 2 |

## What separates good from poor

- The label tells the person what happened: "Cut the second story", not "Edit 14".
- A group can be explained in one sentence with no "and also".
- The state after each group is something you could show.

## Check

After an accepted group: number of clips, length and gaps are as planned. After a refusal: the version is the same as before.

## Limits today

The rule protects the timeline. It can't judge whether an accepted change looks good. That is what `look` and `compare` are for.

## Done when

Each idea is one labelled step, no half-finished state exists, and one undo removes one idea.

## Related skills

- [H08 One structured project](../h08-one-project/SKILL.md)
- [H09 Finding and using edit commands](../h09-edit-commands/SKILL.md)
- [H11 Outdated edits](../h11-version-check/SKILL.md)
- [H12 Undo and history](../h12-undo-and-history/SKILL.md)
- [H14 Reading and explaining errors](../h14-error-messages/SKILL.md)
