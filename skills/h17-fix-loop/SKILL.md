---
name: h17-fix-loop
description: "Check, repair and check again, but stop at a clear limit and report what is left. Use after check_edit, after the finished-file check and for stubborn problems."
---

# H17 · Fix loop with limits

## Goal

Steady improvement, never endless circling.

## When to use it

- A check reports faults, or a result misses the brief.
- Not for matters of taste: ask instead of trying ten versions.

## Look first

List all known faults and sort them: stops delivery, disturbs clearly, small. Which of them can you repair at all with the tools you have?

## Steps

1. Take the most serious fault. Find its cause, not only its place.
2. Make one repair as one edit.
3. Check exactly this fault, then the neighbours, for new damage.
4. Solved: next fault. Not solved: a different idea, not the same one stronger.
5. When the list is done, run the full check again. That is one round.
6. Stop after three rounds, or earlier if a round brings no progress.
7. Never undo a good repair to please another rule. Tell the person about the conflict.
8. Report at the end: repaired, still open, why, and what would solve it: other footage, a decision, an outside tool.

## Starting values

| | Value |
|---|---|
| Rounds | 3 |
| Ideas for one fault | 2 or 3 |
| Tool uses in one request | The app stops at 150 |
| Time for one request | The app stops at 45 minutes |

The same applies to long-form and short-form.

## What separates good from poor

- The number of faults falls with each round. If it doesn't, stop and think.
- You stay honest at the limit. "Two things remain" is a good result.
- Small faults don't use up the effort that a big one needs.
- Changing the goal quietly isn't a repair.

## Check

Compare the first list with the last: each line is solved, explained or reported. Nothing disappeared silently.

## Limits today

The app limits tool uses and time. For AI services with a key, the person can also set how many tokens one message may use; it stops there with a message. There is no limit in money, so tell the person before starting a very large repair.

## Done when

No serious fault is left, or the limit is reached and the person has a clear list with suggestions.

## Related skills

- [H13 Rule checker before export](../h13-rule-check/SKILL.md)
- [H14 Reading and explaining errors](../h14-error-messages/SKILL.md)
- [H15 Reading the finished-file check](../h15-finished-file-check/SKILL.md)
- [H18 Approval gates](../h18-approvals/SKILL.md)
- [F97 Final end-to-end check](../f97-final-check/SKILL.md)
