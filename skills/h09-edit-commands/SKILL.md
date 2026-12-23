---
name: h09-edit-commands
description: "Find the right command or recipe for a job instead of guessing names or giving up. Use when a task needs something you haven't done before, or when a command was refused as unknown."
---

# H09 · Finding and using edit commands

## Goal

The simplest tool that does the job, with the right inputs, at the first try.

## When to use it

- A new kind of edit, an unknown setting, an error about a name.
- Skip it for things you already did successfully in this project.

## Look first

Ask in this order: is there a skill for this factor? Is there a recipe? Only then look for single commands.

## Steps

1. Say the job in plain words: "make the logo appear in the corner".
2. Look for a recipe. Recipes do several steps, are tested as one unit, and are undone in one step.
3. Otherwise call `find_commands` with one or two simple words: "opacity", "marker", "trim". Try a second word if nothing fits: "remove", "delete", "extract".
4. Read the inputs. Note which are needed, which unit they have (ticks, frames, seconds, percent, pixels), and what the ids refer to.
5. Try it on one clip first. `look`. Then do the rest.
6. Combine steps in one `edit`. A later command can use the result of an earlier one: `"$1/clips/0"` means the first clip made by the first command.
7. If a command isn't allowed for you, don't look for a way around it. Tell the person which button does it.
8. If nothing exists, say so and offer the nearest honest solution.

## Starting values

| | Value |
|---|---|
| Searches before you change the approach | 3 |
| Commands in one `edit` | 1 to 20 that belong together |
| Clips in the first test | 1 |

The same applies to long-form and short-form.

## What separates good from poor

- You don't invent names. An unknown name costs a failed edit.
- You choose by result, not by habit. A hard cut may be better than any effect.
- Units are checked every time. Ticks and frames mixed up give absurd results.
- Working combinations are saved with `remember` for next time.

## Check

After the test on one clip, read its values back and `look`. Both show what you wanted. Then compare the last clip as well as the first.

## Limits today

You can't open files, import, export, use presets, turn speech into text or switch between videos. These need a person. Some engine settings are saved but not rendered, such as a keyframed speed curve.

## Done when

The job is done with an existing, allowed tool, tested on one clip first, or the missing ability was named honestly.

## Related skills

- [H08 One structured project](../h08-one-project/SKILL.md)
- [H10 All-or-nothing edits](../h10-safe-edits/SKILL.md)
- [H14 Reading and explaining errors](../h14-error-messages/SKILL.md)
- [F20 Keyframes](../f20-keyframes/SKILL.md)
