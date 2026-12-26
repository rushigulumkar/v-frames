---
name: f95-cut-stages
description: "Work from rough to fine in fixed stages, and line up several cameras or recorders. Use to plan the order of work and whenever more than one device filmed the same event."
---

# F95 · Cut stages and multicam sync

## Goal

No effort is spent on something that is cut out later, and all cameras run in step.

## When to use it

- Stages: every project, short ones in a shorter form.
- Sync: two or more cameras, or a separate sound recorder.

## Look first

1. Which stage are we in? Read the plan and the notes in `get_project`.
2. For sync: do the recordings overlap, and do they share a clear sound? Is there usable timecode?

## Steps

1. Assembly: all good parts in story order. Length doesn't matter yet.
2. Rough cut: structure and length are right. Show it before polishing.
3. Fine cut: exact cuts, J- and L-cuts, supporting shots.
4. Picture lock: when the person says that timing is final, ask them to press **Lock picture** above the timeline. From then on every cut, move, trim or new footage is refused, for them and for you. Ask them to keep a version too: **Manage videos**, then "Keep how it is now".
5. Only then: colour, graphics, sound mix, captions check, export. All of these still work while `pictureLocked` in `get_project` is true.
6. An edit was refused because of the lock? Don't look for a way around it. Say what you wanted to change and why; only the person can unlock it, with **Unlock picture**. Then tell them which steps must be repeated (captions, ducking, progress bar, fades).
7. Sync: place the cameras on V1, V2 and so on, and run `clip.synchronize` with `method` "audio", the `clips` and a `reference`. Use "timecode" only if the devices were linked.
8. The sound is lined up exactly, so the picture can still be one frame off. `look` at closed lips in both cameras and move the second one by a frame if needed. Then check a sharp sound near the start and near the end. Two devices drift apart in long recordings.
9. Choose the best sound for all cameras and mute the others. To delete a sound but keep its picture, unlink them first with `clip.link`. Then cut between cameras by removing the parts on the upper tracks you don't want, so the camera below shows through.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Approvals | Plan, rough cut, lock, final | Plan, final |
| Rough cut length | 110 to 130% of the target | 110 to 120% |
| Sync error | Under 1 frame | Under 1 frame |
| Time on one camera | 4 to 15 s | 1 to 4 s |

## What separates good from poor

- Rough cuts are shown rough. A beautiful title hides a weak structure.
- Camera changes follow the thought or the reaction, not a clock.
- The camera on the listener is as important as the one on the speaker.

## Check

At each stage, compare the length with the brief. For sync, `look` at the same clap in all cameras. Before colour work, `pictureLocked` is true.

## Limits today

The lock covers footage on the picture and its length, not titles or sound. The person can keep a named version and go back to it, but you can't. There is no live switching between camera angles, so cameras are cut on their tracks.

## Done when

Each stage was accepted before the next began, cameras agree at the start and end, and later changes were followed by their repeats.

## Related skills

- [F44 Hard cuts](../f44-hard-cuts/SKILL.md)
- [F62 Shot matching](../f62-shot-matching/SKILL.md)
- [F89 Variable to constant frame rate](../f89-constant-frame-rate/SKILL.md)
- [F94 Track order, markers and names](../f94-track-order/SKILL.md)
- [H06 Story and shot plan](../h06-story-plan/SKILL.md)
- [H18 Approval gates](../h18-approvals/SKILL.md)
