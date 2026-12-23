---
name: f20-keyframes
description: "Change a value over time: position, size, turn, opacity, blur or volume. Use for any custom move that no recipe covers, or to repair a move that starts, stops or lands wrongly."
---

# F20 · Keyframes

## Goal

Every change starts, travels and stops exactly when and how you planned.

## When to use it

- A move, fade or volume change that the recipes can't make.
- Correcting one point of a move a recipe made.
- Not when a recipe does it: `push_in`, `pop_in` and `speed_ramp` already write good keyframes.

## Look first

1. `get_project` for the clip's start, length and current values. The resting value is where the move must end.
2. Write the move in one sentence before touching anything: "The card slides up 200 px in 9 frames and stays".

## Steps

1. Turn times into ticks: seconds × 254016000000. Round to whole frames of the video.
2. Write each point with `effects.setParam`: `clip`, `effect`, `param`, `value`, `time`, `keyframe` true and `interp`. Example: `{"clip":12,"effect":"motion","param":"scale","value":108,"time":254016000000,"keyframe":true,"interp":"easeOut"}`.
3. Write the end value first, then the start value. If something fails, the picture still rests in the right place.
4. Put all points of one move in one `edit`, so one undo removes the move.
5. Text and shape layers inside a graphic use `graphics.set` with `layer`, `props`, `time` and `keyframe`.
6. To hold still between two moves, repeat the same value at the start and the end of the hold.
7. Remove a wrong point with `effects.deleteKeyframe`; it needs the time inside the source file as `mediaTime`. Moving a point is done with `effects.moveKeyframe`.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Entrance | 10 to 18 frames at 30 fps | 6 to 12 frames |
| Exit | 6 to 12 frames | 4 to 8 frames |
| Camera-style move | 20 to 45 frames | 10 to 25 frames |
| Points for one move | 2 to 4 | 2 to 4 |

At 60 fps, double the frames. The seconds stay the same.

## What separates good from poor

- As few points as possible. Ten points for a straight move make it shiver.
- Position and size of one object start and stop together, unless the offset is planned.
- `scale` 0 to 100 for an entrance looks cheap. Start from 60 to 90 with a fade.
- After a trim, the points stay at their place in the source. Check that the move is still visible.

## Check

`look` at the first point, the middle and the last point, and one frame after it. Read the values back. The clip must rest exactly at its final value.

## Limits today

Speed can't be keyframed in the render. Use recipe `speed_ramp` (F29). You see still frames, so judge smoothness from spacing between neighbouring moments.

## Done when

Start, end and rest values are exact, times fall on whole frames, and the move can be undone in one step.

## Related skills

- [F07 Slow zoom and push-in](../f07-slow-zoom/SKILL.md)
- [F21 Easing and speed graphs](../f21-easing/SKILL.md)
- [F22 Anticipation and overshoot](../f22-overshoot/SKILL.md)
- [F24 Pivot point](../f24-pivot-point/SKILL.md)
- [F29 Speed changes and ramps](../f29-speed-ramp/SKILL.md)
