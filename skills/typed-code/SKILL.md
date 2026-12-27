---
name: typed-code
description: "Show code, commands and their answers as if they were typed live, or pictures made of letters. Use for software videos, developer tools, tutorials and a retro computer style."
---

# Typed code and terminal scenes

Category: Animations

## Goal

The viewer reads the command, sees the answer and believes it.

## When to use it

- The command or the code is the product, or the style is a computer screen.
- Not for long listings. Show the 3 to 8 lines that matter.
- People say: show code being typed, terminal, programming tutorial.

## Look first

1. Copy commands and code exactly from the person's material. Never make up an answer from a program; ask for the real one.
2. Remove keys, names and private paths (H23).
3. Count the letters of the longest line: it decides the size.

## Steps

1. Window: a "rectangle" from `graphics.newShape` with `corner_radius` that fills about 80% of the width, and a slightly lighter bar on top.
2. Text: `graphics.newText` with `font` "JetBrains Mono". Its letters are 0.6 of the `size` wide, so `size` = window width ÷ (0.65 × letters in the longest line).
3. Typing: keyframe `text` with `graphics.set`. Each keyframe holds 2 more letters and a block "▌" at the end. The text stays until the next keyframe, so it types by itself.
4. Pause 0.3 s before Enter. Then the block goes.
5. The answer comes line by line, in larger steps, not typed.
6. Point at the important part: colour it with `graphics.setCharStyle`, or fade the other lines back.
7. Soft key sounds, one for every 2 or 3 steps (F75), and none under speech.
8. Pictures made of letters: write the picture as lines of letters in one text with `leading` close, and bring it in line by line.

## Starting values

| | Long-form 16:9 | Short-form 9:16 |
|---|---|---|
| Typing | 15 to 20 letters a second | 20 to 30 |
| Lines at once | 4 to 10 | 3 to 6 |
| Text `size` | 40 to 72 at 1080p | 36 to 56 |
| Letters in a line | Up to 45 | Up to 28 |
| Rest on the answer | 1.5 s | 1 s |

## What separates good from poor

- Code fills the frame. A small box in the middle can't be read on a phone.
- Only the new part types. What is known stands still.
- One accent colour for the part that is spoken about.
- Straight lines, equal spaces. Code that is moved about looks wrong to those who know.

## Check

`look` at the finished lines and read every character against the source: brackets, quotes, dashes, spaces. Nothing sticks out of the window.

## Limits today

Code isn't coloured by itself, and footage can't be turned into letters. `mosaic` gives a related, coarse look. Every step is its own keyframe, so keep typed lines short.

## Done when

A person could type along and get the same result.

## Related skills

- [F30 Kinetic typography](../f30-moving-text/SKILL.md)
- [F38 Callouts and pointers](../f38-callouts/SKILL.md)
- [F75 Ambience and foley](../f75-ambience-and-foley/SKILL.md)
- [H23 Safety and privacy](../h23-safety-and-privacy/SKILL.md)
- [Launch and release video](../launch-video/SKILL.md)
- [Product demo from screenshots](../product-demo/SKILL.md)
- [Design themes](../themes/SKILL.md)
