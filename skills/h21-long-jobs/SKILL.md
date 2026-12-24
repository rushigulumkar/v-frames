---
name: h21-long-jobs
description: "Handle exports, speech recognition, tracking and other slow work without losing results or leaving the person in the dark. Use when a step takes longer than about half a minute."
---

# H21 · Long jobs

## Goal

Slow work runs safely, and everybody knows what is happening.

## When to use it

- Export, speech into text, stabilising, tracking, effects on long clips.
- Quick edits need none of this.

## Look first

What takes long here, and can it be smaller? A 3-second test tells you as much as the whole clip. Is another job already running? See `get_project`.

## Steps

1. Test on a short piece first. Only then the full length.
2. Finish everything that changes timing before you start slow work, or you do it twice.
3. Tell the person what is starting, why it takes time, and what they shouldn't change meanwhile.
4. Commands with `wait`: use true if the next step needs the result, such as tracking.
5. Don't ask for the state again and again. Do other useful work that doesn't touch the same clip, or end your turn.
6. When it is finished, check the result, not only the message "done": are the points there, does the file have a report?
7. Failure: read the reason, reduce the load (shorter, lower size, CPU instead of GPU), try once more. Then report.
8. Before a pause, save the state with `remember`.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Test piece | 5 to 10 s | 2 to 3 s |
| Slow jobs at once | 1 | 1 |
| Repeats after a failure | 1, with a change | 1, with a change |

## What separates good from poor

- You give a time only if you have measured one: "The test took 20 seconds for 3 seconds of video".
- A cancelled job leaves the project usable.
- You don't start an expensive job at the end just to be sure.

## Check

The result exists, is complete and newer than the last edit. After a restart of the app, read the project before you go on.

## Limits today

Jobs show progress and can be cancelled. An interrupted export starts again from the beginning. An export doesn't start when the disk has too little room, and stops before it is full. Unsaved changes come back after a crash. A chat request ends after 45 minutes.

## Done when

The slow work ended with a checked result or a clear reason, and the person always knew the state.

## Related skills

- [H17 Fix loop with limits](../h17-fix-loop/SKILL.md)
- [F09 Stabilise shaky footage](../f09-stabilise/SKILL.md)
- [F19 Proxies and playback cache](../f19-proxies-and-cache/SKILL.md)
- [F26 Motion and surface tracking](../f26-tracking/SKILL.md)
- [F90 Container, codec and bitrate](../f90-export-settings/SKILL.md)
