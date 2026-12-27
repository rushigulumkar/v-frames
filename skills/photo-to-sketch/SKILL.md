---
name: photo-to-sketch
description: "Turn a real photo of a face, animal, building or thing into a pencil portrait that draws itself, see-through on any background. Use when someone wants a realistic sketch, a drawn person or a hand-drawn version of a picture."
---

# Photo to pencil sketch

Category: Animations

## Goal

The viewer watches the drawing grow and knows at once who or what it is.

## When to use it

- A real person, pet, building or product that should look drawn, true to life.
- Not for boxes, arrows and charts. Those are recipe `sketch`.
- Not without a photo. A name or a description isn't enough for a true face; v-frames makes no pictures from words.
- People say: draw my photo, pencil sketch, make a drawing of this person, coloured pencil portrait, hand-drawn picture of my dog.

## Look first

1. `look` at the photo with its item id. Is the face or thing large, sharp and well lit? Eyes and mouth need detail.
2. No photo yet: ask for one, or search with `find_free_media` and let the person add the one they like.
3. For a person who is not the user, ask whether they agreed. Never use it to mock someone.
4. `look` at the video where the drawing will be. Is it light, dark or busy there?

## Steps

1. Recipe `sketch_photo` with the `item`, an `area`, `start` and `seconds`. For a moment of a video, add `second`.
2. Choose for the background:
   - light and calm: leave `color` out, so the pencil is dark.
   - dark and calm: a light `color` such as #f4f1e8, which draws like chalk.
   - busy or moving: `paper` in a light colour. It lies only behind the drawing itself.
3. `style` "pencil" for faces, animals and anything soft. "ink" draws lines only: quick, light, good for buildings and things. "color" adds coloured pencils in the photo's own colours: warm and friendly, best for animals, children's books and food.
4. `draw` is the time of the pencil. Begin it as the voice names the person, and let the drawing rest afterwards.
5. The person is cut out by itself, and so is a thing in front of a plain wall or sky. `background` in the answer says what happened. For a whole place, set `keep_background` true.
6. Several drawings: start each at the `drawnAt` of the one before.
7. A quiet pencil sound helps (F75).

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| `draw` for a face | 4 to 6 s | 2.5 to 4 s |
| `draw` for a thing | 2 to 4 s | 1.5 to 3 s |
| Rest afterwards | 2 s or more | 1 s or more |
| Height of the drawing | 60 to 95% | 40 to 60% |
| Drawings at once | 1 or 2 | 1 |

## What separates good from poor

- The face fills the drawing. Head and shoulders are better than the whole body.
- The eyes are dark and clear. If they aren't, use a sharper photo.
- The same `color` and `style` for all drawings in one video.
- Nothing else moves while the pencil draws.

## Check

`look` at the beginning, the middle and the end. At the beginning nothing may be there. At the end compare it with the photo: is it the same person, and can it be seen well on this background? Look at the edges for a cut-off hand or a piece of wall.

## Limits today

No hand holds the pencil, and coloured pencils only use the colours the photo has. Small, dark or blurred photos give a poor likeness. Cutting out a person needs a free model that only the person can download; without it, only a plain background is left out. What people hold stays with them. Where an animal or a thing can't be cut out cleanly, its background stays, with soft edges. In a group or a whole figure, small faces get lines that are a little too thick. A video becomes one still drawing, not a moving one.

## Done when

Someone who knows the person or place recognises it, and the video shows clearly around it.

## Related skills

- [Whiteboard drawing](../whiteboard-drawing/SKILL.md)
- [F31 Lines that draw themselves](../f31-drawn-lines/SKILL.md)
- [F16 Transparent assets and mattes](../f16-transparent-assets/SKILL.md)
- [F75 Ambience and foley](../f75-ambience-and-foley/SKILL.md)
- [F96 Licences, credits, AI labels and video details](../f96-rights-and-details/SKILL.md)
- [Free media](../free-media/SKILL.md)
- [Design themes](../themes/SKILL.md)
- [Photo slideshow](../photo-slideshow/SKILL.md)
- [Explainer video](../explainer-video/SKILL.md)
- [Customer quote video](../testimonial-video/SKILL.md)
- [Moving illustration and collage](../moving-illustration/SKILL.md)
- [F27 Cutting out a person or object](../f27-person-cutout/SKILL.md)
