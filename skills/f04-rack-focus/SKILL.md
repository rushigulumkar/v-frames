---
name: f04-rack-focus
description: "Use or imitate a shift of sharpness from one thing to another inside a shot. Use when footage contains a focus pull, when a reveal should move attention from foreground to background, or when a take has an accidental focus hunt."
---

# F04 · Rack focus

## Goal

Attention travels from the first subject to the second at the moment the story needs it.

## When to use it

- The footage has a real focus pull worth keeping.
- A graphic or screenshot scene needs the eye moved from one layer to another.
- Not in fast vertical edits where a cut does the same in one frame.

## Look first

1. `look` at 6 to 8 moments across the shot to find when sharpness leaves the first subject and lands on the second.
2. Tell a planned pull from a camera hunting for focus. Hunting swings past the target and comes back. Cut that part out.

## Steps

1. Pull focus after filming: recipe `focus` with `clip`, `at` for the first place, `then` for the second, `start` and `seconds`. Places are across and down, from 0 to 1. Without `at` it starts on the main face. The first look at a clip takes about ten times its length, so trim first.
2. With a real pull, cut so that the first subject is readable before the move, and the second stays sharp afterwards. Trim with `timeline.trim`.
3. Line up the landing with a word, a beat or a look. Slide the content without moving the cut using `timeline.slip`.
4. To imitate one with layers, keep the two things on separate tracks, apply `gaussian_blur` to both clips, and keyframe `blurriness` in opposite directions with `effects.setParam` (`keyframe` true, `interp` easeOut for the first key and easeIn for the last).
5. Let the two moves overlap, so there is a moment when neither is fully sharp. That is how a lens behaves.
6. To rescue a hunt, cover it with B-roll (F11) or cut around it.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Move | 0.6 to 1.5 s | 0.3 to 0.8 s |
| Hold before | 1 s or more | 0.4 s or more |
| Hold after | 1.5 s or more | 0.8 s or more |
| Added blur at 1080 px | `blurriness` 0 to 25 | 0 to 20 |
| `percent` of recipe `focus` | 30 to 60 | 30 to 60 |

## What separates good from poor

- One pull per scene. Two in a row feel like a broken camera.
- The new subject is worth looking at. A focus pull is a promise.
- Text is never the soft layer while the viewer still needs to read it.
- Set `repeat_edge` to true so blur doesn't pull dark edges into the picture.

## Check

`look` at the start, the middle and the end of the move. At the end, the right subject must be the sharpest thing in the frame.

## Limits today

Added focus needs two things that are clearly at different distances; `focusFrom` and `focusTo` in the answer show how near each is. If they are less than about 15 apart, the pull will hardly show. Edges between near and far are estimated. Footage that is already blurred can't be made sharp.

## Done when

The focus lands on the right thing at the right moment and stays there long enough to be seen.

## Related skills

- [F03 Depth of field and background blur](../f03-background-blur/SKILL.md)
- [F20 Keyframes](../f20-keyframes/SKILL.md)
- [F21 Easing and speed graphs](../f21-easing/SKILL.md)
- [F28 Parallax and depth layers](../f28-depth-layers/SKILL.md)
