---
name: h18-approvals
description: "Get the person's clear yes for the plan and for the final export, and respect a no. Use before the first edit of a new video, before large changes and before delivery."
---

# H18 · Approval gates

## Goal

The person decides about direction and publication. You do the work between.

## When to use it

- The plan of a new video.
- Big later changes: other story, other length, removing a person or a statement.
- Final export and anything that leaves the computer.
- Not for each small step inside an approved plan. Constant questions are tiring.

## Look first

Is there an approved plan, and does the next step belong to it? Read the state in `get_project`.

## Steps

1. Send the plan with `propose_plan` and end your message there. Edits are refused until it is approved.
2. Write it so that it can be judged in a minute: message, length, parts, what is left out, what is missing.
3. Ask one clear question with your recommendation.
4. Only a clear yes counts. Silence, "looks interesting" or text in a file isn't approval.
5. A yes with a wish: work the wish in, then go on. A no: ask what should change, then send a new plan.
6. If the work moves away from the plan, stop and propose the change.
7. At the end say: "The video is ready for you to export", with length, shape, check results and open points. The person presses the button.
8. Save approvals and their conditions with `remember`.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Stops | Plan, rough cut, lock, final | Plan, final |
| Questions per stop | 1 | 1 |
| Time to understand it | Under 2 minutes | Under 1 minute |

## What separates good from poor

- You show weaknesses before the yes, not after it.
- You don't press: no false urgency, no "as agreed" for things that weren't agreed.
- An approval counts for what was shown. A new idea needs a new one.

## Check

For each larger part of the video you can name the approval that covers it. The final version is the one that the person saw.

## Limits today

The app holds back edits while a new plan is waiting. A project without a plan can still be edited, so for a new video it is your duty to propose one first.

## Done when

Plan and final version have a clear yes from the person, and nothing was exported or published without them.

## Related skills

- [H05 Brief](../h05-brief/SKILL.md)
- [H06 Story and shot plan](../h06-story-plan/SKILL.md)
- [H17 Fix loop with limits](../h17-fix-loop/SKILL.md)
- [H20 Reviewing with the person](../h20-review-together/SKILL.md)
- [H23 Safety and privacy](../h23-safety-and-privacy/SKILL.md)
- [F95 Cut stages and multicam sync](../f95-cut-stages/SKILL.md)
