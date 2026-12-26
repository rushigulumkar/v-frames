---
name: themes
description: "Make a video in a design style, such as glassmorphism, bento grid, neubrutalism, cyberpunk, VHS or art deco. Use when the person names or describes a style, or asks for modern graphics."
---

# Design themes

## Goal

The whole video looks as if one designer made it: the same colours, fonts, cards, movement and transitions from the first second to the last.

## When to use it

- The person names a style, or says "modern", "retro", "luxury", "cute" and the like.
- A video is made of words and graphics, or footage needs titles that belong together.

## Do it

1. Search with `find_themes`, using the person's own words. If they named one style, take it. If they only described a mood, name the two best and say which one you take and why.
2. Keep one theme for the whole video. Give the brand's own colours in `colors` when there are any.
3. For a scene without footage, add recipe `theme_background` first, then the graphics on it. Leave it out over footage.
4. Use recipe `theme_graphic` for every title, card, list, quote, number, chat, name banner and end card. One idea for each scene, at most eight words in a title and four cards.
5. Look for icons with `find_graphics`. Keep to the theme's own set, so they match. Recipe `theme_icon` adds one on its own.
6. Add recipe `theme_transitions` when the order of the shots is final.
7. Add recipe `theme_finish` last. Some themes are clean and have none.

## Starting values

- A title stays 2.5 to 4 seconds, cards and lists 4 to 7. Give people time to read everything twice.
- Vary the kind of graphic from scene to scene, not the style.

## Check

- See each scene with `look` in its middle: every word can be read, nothing covers a face, nothing is cut off.
- Where a theme has `suitsAPicture`, it lives from such a picture. Ask the person for one or tell them it is missing. Don't pretend that shapes are the same.

## Common mistakes

- Two themes in one video.
- Shaking or glitching letters in a calm subject.
- A strong finish over small letters. Lower `percent`, or end it before them.
