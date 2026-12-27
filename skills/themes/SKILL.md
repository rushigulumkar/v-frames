---
name: themes
description: "Make a video in a design style, such as glassmorphism, bento grid, neubrutalism, cyberpunk, VHS or art deco. Use when the person names or describes a style, or asks for modern graphics."
---

# Design themes

Category: Graphics & Components

## Goal

The whole video looks as if one designer made it: the same colours, fonts, cards, movement and transitions from the first second to the last.

## When to use it

- The person names a style, or says "modern", "retro", "luxury", "cute" and the like.
- A video is made of words and graphics, or footage needs titles that belong together.
- Not to cover weak footage, and not over a brand's own fixed design.
- People say: modern look, retro 80s style, neon titles, premium and clean design, make it pretty, choose a style.

## Look first

1. Read the brief: who watches, on what, and what they should feel.
2. `look` at the footage or the logo. Which colours are there already?
3. Is there a sure lesson about style in the person's taste? It wins over the table below.

## Which style for which video

Places to begin. The person's own words come first; search them with `find_themes`.

| Video | Calm choice | Bold choice |
|---|---|---|
| Explainer, presentation, lesson | Flat design, Swiss / International | Bento grid, Bold / exaggerated minimalism |
| App, software, product demo | Glassmorphism (Frosted Touch), Material design | Aurora, Bento grid |
| Launch, technology | Dark mode (OLED), Spatial / VisionOS | Cyberpunk, Holographic |
| Sale, offer, event | Vibrant block colour, Flat design | Neubrutalism, Pop art |
| Luxury, beauty, jewellery | Mono luxury, Editorial / magazine | Art Deco, Metal and chrome |
| Customer review, trust | Soft UI Evolution, Minimalism | Editorial / magazine, Bento grid |
| Wedding, family, memories | Watercolour, Vintage film | Collage (Type Collage), Boho-Chic |
| Children, playful | Naive design, Claymorphism | Kidcore, Kawaii |
| Lesson with drawings, sketches | Hand-drawn / Human Scribble, E-ink / paper | Chalkboard, Blueprint |
| Food, nature, wellness | Organic / biophilic, Japandi | Risograph, Paper cut |
| Podcast, music | Grainy blur, Gradient mesh | Synthwave / Outrun, Punk grunge / zine |
| Gaming | HUD / sci-fi, Pixel art | Retro video game, Glitch |
| Numbers, year in review | Data dashboard, Bento grid | Dopamine design, Kinetic typography |
| News, history, documentary | Broadcast news, Vintage film | Constructivism, Swiss Modernism 2.0 |

## Steps

1. Search with `find_themes`, using the person's own words. If they named one style, take it. If they only described a mood, name the two best and say which one you take and why.
2. Keep one theme for the whole video. Give the brand's own colours in `colors` when there are any.
3. For a scene without footage, add recipe `theme_background` first, then the graphics on it. Leave it out over footage. For colours that flow, give it a gradient from `find_graphics`, found with words such as "warm sunset"; its answer names the `letters` that can be read on it.
4. Use recipe `theme_graphic` for every title, card, list, quote, number, chat, name banner and end card. One idea for each scene, at most eight words in a title and four cards.
5. Special letters, only for titles, go in `fonts`: "League Script" for a wedding, always large because its lines are thin, "Knewave" for a sale, "Ostrich Sans" for tall capitals. For Hindi: "Kalam" by hand, "Khand" narrow and strong, "Tiro Devanagari Hindi" elegant, "Yatra One" for a festival. The first three have no ₹ sign.
6. Look for icons with `find_graphics`. Keep to the theme's own set, so they match. Recipe `theme_icon` adds one on its own.
7. Add recipe `theme_transitions` when the order of the shots is final.
8. Add recipe `theme_finish` last. Some themes are clean and have none.

## How the other skills use the theme

Choose the theme first. Then every other skill takes its colours and fonts from it instead of its own starting values.

| Skills | What they take from the theme |
|---|---|
| Whole videos: explainer, launch, demo, sale, quote, slideshow, presentation, review of the year | Titles, cards, numbers and end cards with `theme_graphic`, joins with `theme_transitions` |
| Drawings: `photo-to-sketch`, `whiteboard-drawing` | `color` of the pen is the colour of the letters: dark on a light background, light like chalk on a dark one. `fill` is the accent |
| Maps, diagrams, formulas, infographics, block scenes | Lines and boxes in the letters' colour, one accent for what matters now |
| `chat-messages`, `testimonial-video`, `audiogram` | `theme_graphic` with "chat" or "quote", and the background |
| `moving-backgrounds` | Leave it to `theme_background`, unless the theme has a plain one |
| `movement-style`, F21, F33 | The theme has its own way to arrive. Use it for added graphics too |
| Captions F36, name banners F37, end cards F42 | The text font, the letters' colour and the accent |
| `logo-reveal`, `channel-intro-and-outro` | Background and finish. The logo keeps its own colours |
| Colour of footage F65 | Move the look of the footage gently towards the theme, never the skin |

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| A title stays | 3 to 4 s | 2.5 to 3 s |
| Cards and lists stay | 5 to 7 s | 4 to 5 s |
| Words in a title | Up to 8 | Up to 6 |
| Cards at once | Up to 4 | Up to 3 |

## What separates good from poor

- The kind of graphic changes from scene to scene, the style never.
- Two themes in one video look like two videos.
- No shaking or glitching letters in a calm subject.
- A strong finish over small letters makes them hard to read. Lower `percent`, or end it before them.

## Check

`look` at the middle of each scene: every word can be read, nothing covers a face, nothing is cut off. Where a theme has `suitsAPicture`, it lives from such a picture. Ask the person for one or tell them it is missing. Don't pretend that shapes are the same.

## Limits today

A theme changes graphics, not footage. Hindi and Marathi get a fitting font by themselves. Other Indian scripts, Arabic or Chinese fall back to a plain font, so `look` at them. The drawings in recipes `sketch` and `sketch_photo` don't take a theme by themselves: give them its colours.

## Done when

Any two frames of the video clearly belong together, and the style suits the people who watch.

## Related skills

- [Movement style](../movement-style/SKILL.md)
- [Moving backgrounds](../moving-backgrounds/SKILL.md)
- [References](../references/SKILL.md)
