---
name: f14-grouped-clips
description: "Turn several clips, text layers and sounds into one clip that moves and takes effects as a whole. Use for title cards, repeated segments, stacked graphics, or when effects must be applied in a set order."
---

# F14 · Grouped clips (nested sequences)

## Goal

A finished piece behaves like one clip, stays tidy and can still be opened and changed.

## When to use it

- A card made of picture, text and icon should scale, shake or fade together (F25).
- An effect must act on the result of others, such as a speed change after stabilising.
- Not for parts still being cut: grouping hides the inside and slows changes down.

## Look first

`get_project` and list the exact clip ids that belong together, including linked sound. Check their tracks and times, and that nothing else sits between them that must stay outside.

## Steps

1. Finish the timing inside the piece first.
2. Use recipe `group` with the `clips` and a clear `name`, such as "Intro card".
3. `get_project` again. The ids changed: the group is a new clip.
4. Animate or treat the group as one clip: recipe `pop_in`, recipe `push_in`, or `effects.setParam` on `motion` and `opacity`.
5. For a repeated segment, copy the group with `timeline.move` and `copy` true. A change inside the original shows in each copy, because they share one source.
6. To change the inside, ask the person to choose the group in the list of videos at the top of the window. Then it is the open video: read the project, edit it, and ask them to switch back.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Good use | Intro, chapter card, full segment | Caption and card setup, sticker group |
| Levels deep | 1, at most 2 | 1 |
| Spare time at the ends | 10 to 15 frames for dissolves | 0 to 5 frames |

## What separates good from poor

- Names say what it is. "Nested sequence 07" helps nobody next month.
- The size inside matches the main video. Otherwise edges get cropped or the text turns soft.
- Keep speech outside groups, so captions and word timing stay simple.
- Keep a little spare material inside, so the group can still be trimmed or dissolved.

## Check

`compare` directly after grouping: the picture must be identical. `listen` over the same seconds: the level must be unchanged. Compare its length with the first start and the last end of the parts.

## Limits today

There is no recipe to take a group apart again. Use `undo_my_last_edit` straight away if it was wrong.

## Done when

Before and after look and sound the same, the group has a clear name, and only finished parts are inside.

## Related skills

- [F13 Adjustment layers](../f13-adjustment-layer/SKILL.md)
- [F25 Moving things together](../f25-linked-movement/SKILL.md)
- [F29 Speed changes and ramps](../f29-speed-ramp/SKILL.md)
- [F94 Track order, markers and names](../f94-track-order/SKILL.md)
- [H12 Undo and history](../h12-undo-and-history/SKILL.md)
