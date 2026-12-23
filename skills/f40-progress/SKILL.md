---
name: f40-progress
description: "Show how far the video or list has come. Use for lists, steps, tutorials, countdowns and long videos with chapters."
---

# F40 · Progress bars and chapter marks

## Goal

The viewer always knows where they are and that the end is worth reaching.

## When to use it

- "5 mistakes", step-by-step guides, long explainers.
- Not on emotional stories, where counting breaks the mood, and not on a very long video as a slow bar that seems to stand still.

## Look first

Get the final length and the real number of items from `get_project`. Do this last: any later cut makes the bar or the count wrong.

## Steps

1. Bar for the whole video: recipe `progress_bar` with `color` and `top`. It runs from the first to the last frame.
2. In vertical videos, prefer the top (`top` true). At the bottom, apps draw their own line.
3. Count for lists: a small "2/5" with `graphics.newText`, changed exactly on the cut to each item.
4. Chapters: a title card or a small label at the start of each part, plus a real chapter mark with `markers.addChapter` and its `name`.
5. Keep the counter in one place and one size, away from captions.
6. If the length changes, delete the old bar with `timeline.delete` and make a new one.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Bar | Usually none; chapter labels instead | 0.8 to 1.2% of the short side |
| Counter text | 3 to 4% of the frame height | 3 to 4.5% |
| Chapter label on screen | 2 to 4 s | 0.8 to 1.5 s |
| Shortest chapter | 10 s | None |

## What separates good from poor

- The promise is true. "5 tips" shows five, in the right order.
- The bar moves at constant speed. This is one place where linear is right.
- Quiet design: it informs and doesn't compete.
- The last item says so: "5/5" or "Last one" keeps people watching.
- Chapter names say what the viewer gets, not "Part 2".

## Check

`look` at the last frame: the bar is full. `look` at each item change: the number matches the item in the speech. The first chapter mark is at 0 seconds.

## Limits today

The bar isn't tied to the length. After a change it must be made again. Chapter times for the video description are written by hand from the marks.

## Done when

The bar is full at the last frame, all numbers match the items, and chapters start where their subject starts.

## Related skills

- [F33 Staggered entrances](../f33-stagger/SKILL.md)
- [F37 Lower thirds](../f37-name-banners/SKILL.md)
- [F43 Safe areas](../f43-safe-areas/SKILL.md)
- [F94 Track order, markers and names](../f94-track-order/SKILL.md)
- [F96 Licences, credits, AI labels and video details](../f96-rights-and-details/SKILL.md)
