# Video editing factors for an agentic platform

The single reference for everything the platform has to handle: **24 harness factors** (what makes it agentic) and **97 editing factors** (what makes the video good).

Written 2026-12-23. The numbers for cuts, bitrates and loudness are typical starting points, not fixed rules.

## Contents

- [How to use this file](#how-to-use-this-file)
- [Rules for every factor](#rules-for-every-factor)
- [Part 1: Harness factors](#part-1-harness-factors)
- [Part 2: Editing factors](#part-2-editing-factors)
  - [Camera Angles & Settings (F01 to F10)](#camera-angles--settings-f01-to-f10)
  - [Materials & Assets (F11 to F19)](#materials--assets-f11-to-f19)
  - [Motions & Keyframes (F20 to F29)](#motions--keyframes-f20-to-f29)
  - [Animations (F30 to F35)](#animations-f30-to-f35)
  - [Graphics & Components (F36 to F43)](#graphics--components-f36-to-f43)
  - [Transitions (F44 to F52)](#transitions-f44-to-f52)
  - [Light Adjusting & Atmosphere (F53 to F59)](#light-adjusting--atmosphere-f53-to-f59)
  - [Color Correction & Grading (F60 to F67)](#color-correction--grading-f60-to-f67)
  - [Compositing & Invisible Polish (F68 to F73)](#compositing--invisible-polish-f68-to-f73)
  - [Audio & Sound Design (F74 to F82)](#audio--sound-design-f74-to-f82)
  - [Pacing, Structure & Retention (F83 to F87)](#pacing-structure--retention-f83-to-f87)
  - [Rendering, Delivery & QC (F88 to F93)](#rendering-delivery--qc-f88-to-f93)
  - [Workflow & Compliance (F94 to F97)](#workflow--compliance-f94-to-f97)
- [Build list by phase](#build-list-by-phase)
- [Definition of done for one factor](#definition-of-done-for-one-factor)
- [Sources](#sources)

## How to use this file

Every factor has a fixed ID, such as `F36` or `H05`. Use the ID in plans, code, tests and bug reports.

Each editing category has two tables:

1. **What good looks like:** what the factor does, with long-form and short-form targets.
2. **What the platform needs:** the tool or data the agent needs, and how the result is checked.

**Type** shows where the work happens:

| Type | Meaning |
| --- | --- |
| Detect | The agent must find or measure it in the footage |
| Edit | The agent needs a tool to change it on the timeline |
| Taste | It is a creative choice, so a person has the final say |
| Shoot | It is mostly decided while filming; software can only detect it or partly imitate it |

**Phase** is a suggested build order for a first version that turns talking-head footage into vertical reels:

| Phase | Meaning |
| --- | --- |
| 1 | Core: needed for the first useful version |
| 2 | Next: adds polish and range |
| 3 | Later: difficult, rare or specialist |

The factor names, descriptions and targets in the first tables are your original wording. The needs, checks, types and phases are recommendations and have not been tested yet.

## Rules for every factor

1. **No tool, no edit.** The agent can only do what the timeline and renderer support.
2. **Measure first, then look.** Use a machine check where one exists. Use the agent's eyes and ears for the rest, and a person for taste.
3. **Check the finished file, not only the preview.** Many faults appear only after export.
4. **Look at motion as motion.** One still frame cannot prove that easing, blur, shake or tracking is right.
5. **Everything stays editable.** The agent changes a real timeline; it does not hand over only a flat video.
6. **Restraint counts.** Having a tool is not a reason to use it. Each effect needs a purpose.
7. **Never invent facts or branding.** Names, numbers, logos and claims come from the brief or the source material.

## Part 1: Harness factors

These turn an editor into an agentic platform. **Basis** shows where each one comes from; the codes are explained in [Sources](#sources).

### Understanding the footage

| ID | Factor | What the platform needs | Done when | Phase | Basis |
| --- | --- | --- | --- | --- | --- |
| H01 | Footage index | Shots, words, speakers, faces, sounds and beats, each with exact source times | The agent can find any moment by searching | 1 | VIVID, Kinewright |
| H02 | Look and listen on demand | Tools to open any frame, short range or sound from the source or the edit | The agent checks the real footage before it cuts | 1 | VIVID |
| H03 | Evidence memory | Saved findings tied to a file and a time range | It does not study the same clip again from zero | 1 | VIVID |
| H04 | Source-to-timeline mapping | Convert source time to edit time after every trim, move or speed change | Words, captions and markers still line up after edits | 1 | Cassette |

### Planning

| ID | Factor | What the platform needs | Done when | Phase | Basis |
| --- | --- | --- | --- | --- | --- |
| H05 | Brief | Goal, audience, platform, length, brand rules and must-keep moments | Missing key facts are asked for once, not guessed | 1 | Recommendation |
| H06 | Story and shot plan | Script or selects first, then a shot for each part, with the reason | Every shot has a job in the story | 1 | Video Harness |
| H07 | Whole-video shot assignment | Choose shots for all parts together, and report the gaps | No repeats or missing shots caused by early choices | 2 | Video Harness |

### Editing safely

| ID | Factor | What the platform needs | Done when | Phase | Basis |
| --- | --- | --- | --- | --- | --- |
| H08 | Structured project | One typed timeline document used by the agent, the screen and the renderer | All three always show the same edit | 1 | Cassette, Kinewright |
| H09 | Rich edit commands | Commands that cover the 97 factors, found by search so the tool list stays small | The agent is not blocked by a missing command | 1 | Cassette, Kinewright |
| H10 | All-or-nothing edits | Check a group of edits on a copy, then apply all of them or none | A failed step never leaves a half-made edit | 1 | Cassette, Kinewright |
| H11 | Outdated edits refused | Every edit names the project version it was planned on | The agent cannot overwrite your newer change | 1 | Cassette, Kinewright |
| H12 | Shared undo and history | One history for the person and the agent, showing who did what | Any agent change can be undone in one step | 1 | Cassette, Kinewright |

### Checking and fixing

| ID | Factor | What the platform needs | Done when | Phase | Basis |
| --- | --- | --- | --- | --- | --- |
| H13 | Rule checker | Rules for overlaps, gaps, missing files, safe areas and brand limits | Bad edits are stopped before rendering | 1 | Cassette |
| H14 | Useful error messages | The exact place, the reason and possible fixes | The agent can repair it without guessing | 1 | Cassette |
| H15 | Finished-file check | Scan the export for black, frozen or flash frames, clicks, missing words and bad sync | The delivered file itself has passed | 1 | VIVID, Kinewright |
| H16 | Before-and-after review | Compare two versions of the same moment, with sound | The agent keeps the better one and says why | 1 | Kinewright |
| H17 | Fix loop with limits | Retry limits, a budget and a clear stop point | It never loops forever; it reports what is unsolved | 1 | Recommendation |

### Running and trusting it

| ID | Factor | What the platform needs | Done when | Phase | Basis |
| --- | --- | --- | --- | --- | --- |
| H18 | Approval gates | Your approval for the storyboard and for the final export | Nothing is delivered without a yes | 1 | Your pipeline |
| H19 | Style memory | Saved likes, dislikes, brand rules and past corrections | The same correction is not needed twice | 2 | Recommendation |
| H20 | Review screen | Chat, player, timeline, versions, comments and approve button | You can review and correct without touching code | 1 | Recommendation |
| H21 | Long jobs | Queue, progress, cancel, and resume after a crash | Closing the app does not lose work | 1 | Recommendation |
| H22 | Same input, same output | Fixed seeds, pinned versions and saved settings | Rendering again gives the same video | 1 | Your vframes rules |
| H23 | Safety and privacy | Folder limits, protected keys, original files never changed, clear rules on what leaves the PC | Text inside a video or file is never treated as an order | 1 | Recommendation |
| H24 | Test set with human scores | 10 to 20 real jobs, scored by a person after every major change | You can prove a new version is better | 1 | Kinewright |

### Why these matter

- **Looking, remembering and reviewing:** VIVID scored 58.6 with everything on. It lost 16.0 points without on-demand looking, 10.8 without memory and 14.6 without output review.
- **The harness as a whole:** Cassette-Editor passed 89% of trials, against 47% with basic tools and the same model. That test used 31 requests, and no single part was proven on its own.
- **Whole-video shot planning:** Video Harness completed 100% of its prompts, against 57.5% when shots were picked one at a time.
- **Human scoring:** one Kinewright video passed all 32 machine checks, but a person scored it 2.25 out of 5.
- **Limit:** human experts scored 88.5 on the test where VIVID scored 58.6. Keep a person in charge of the final result.

## Part 2: Editing factors

> **Your reel default is different from the general targets.** Your saved preset exports reels at **2160 × 3840, 60 fps, H.264 MP4, High Quality**. The tables below list 1080 × 1920 as the general short-form size. For your reels, use your saved preset unless you choose otherwise.

### Camera Angles & Settings (F01 to F10)

**What good looks like**

| ID | Factor | What it does | Long-form (16:9) | Short-form (9:16) |
| --- | --- | --- | --- | --- |
| F01 | **Shot Scale & Framing** (Wide, MCU, CU, Insert, OTS, Low/High, Dutch) | Signals context, power, or detail; alternates scale to keep visual interest and spatial clarity. | Uses full range including establishing wide shots to orient scenes and B-roll inserts. | Favors tighter Medium Close-Ups and Close-Ups so faces and details read cleanly on phones. |
| F02 | **Focal Length & Lens Compression** (24mm vs. 50mm vs. 85mm) | Wide lenses exaggerate depth and environment; telephoto lenses flatten backgrounds and flatter faces. | Switches freely between cinematic wide scenes and compressed close-ups or interviews. | Typically uses ~28–50mm framing to avoid warped edges inside tight vertical crops. |
| F03 | **Depth of Field (DoF) & Bokeh** | Separates the sharp subject from a blurred background to direct viewer focus naturally. | Heavily used for cinematic talking-head, product, and narrative polish. | Useful for clean foreground pop, though too shallow a focus risks softness on handheld shoots. |
| F04 | **Rack Focus** | Shifts sharp focus smoothly from one subject/object to another within the same shot. | Classic reveal or tension device connecting foreground and background elements. | Rarely held long; if used, executed quickly (~0.3–0.8 s) to keep momentum. |
| F05 | **180° Shutter Rule & Motion Blur** | Sets shutter speed around double the frame rate (e.g., 1/60 s at 30 fps) for natural motion cadence instead of choppy footage. | Essential for filmic dialogue and movement; helps B-roll feel organic. | Especially helpful for handheld pans and whip transitions so motion doesn't stutter. |
| F06 | **Rule of Thirds, Headroom & Lead Room** | Balances empty space above heads and in the direction a speaker looks or moves. | Often offsets talking heads to one third to leave room for graphics, charts, or B-roll. | Usually center-framed horizontally, with eyes placed in the upper-middle safe area. |
| F07 | **Micro-Zoom / Ken Burns / Virtual Push-In** | Adds a slow, continuous ~1–5% push-in or pull-out on static shots/screenshots so the frame feels alive. | Keeps long explanations, slides, and talking-head segments subtly moving without fatigue. | Aggressive quick zooms or slow constant creeps create immediate urgency. |
| F08 | **Handheld Micro-Jitter / Camera Shake** | Adds faint organic camera drift to sterile tripod/3D renders or sharp punchy shakes on impacts. | Subtle drift adds documentary warmth; heavy shake is saved for impact moments. | Frequently layered subtly on text/B-roll hits to heighten kinetic energy. |
| F09 | **Stabilization & Optical Flow** | Smooths accidental shaky footage by tracking frames and slightly cropping edges. | Used gently on B-roll and gimbal shots; avoids over-warping wide-angle corners. | Critical for walk-and-talk hooks so unstable motion doesn't trigger instant scroll-away. |
| F10 | **Lens Distortion, Chromatic Aberration & Rolling Shutter Fix** | Straightens curved wide-angle walls, removes purple/green edge fringes, and fixes "jello" tilt during pans. | Important for architecture, product shots, screen/UI mockups, and fast tripod whips. | Important when panning past buildings, doorframes, or text overlays vertically. |

**What the platform needs**

| ID | Factor | Type | Tool or data the agent needs | How it is checked | Phase |
| --- | --- | --- | --- | --- | --- |
| F01 | Shot Scale & Framing | Shoot, Detect, Edit | Label every shot by size and angle in the footage index; crop and reframe tool | Agent looks: no long run of same-size shots; faces large enough on a phone | 1 |
| F02 | Focal Length & Lens Compression | Shoot, Detect | Read lens data from the file when present; note visible wide-angle warping | Agent looks: faces not warped at crop edges | 3 |
| F03 | Depth of Field (DoF) & Bokeh | Shoot, Detect, Edit | Focus score per shot; optional background blur using a subject mask | Machine: subject sharpness. Agent looks: clean blur edges | 3 |
| F04 | Rack Focus | Shoot, Detect, Edit | Detect focus changes; keyframed blur to imitate one | Agent looks: focus lands on the right subject | 3 |
| F05 | 180° Shutter Rule & Motion Blur | Shoot, Detect, Edit | Detect choppy or smeared footage; motion blur for added moves | Agent looks at frames in motion, not one still | 2 |
| F06 | Rule of Thirds, Headroom & Lead Room | Detect, Edit | Face and eye position per shot; position and scale tool that never stretches | Machine: eyes and headroom inside set limits | 1 |
| F07 | Micro-Zoom / Ken Burns / Virtual Push-In | Edit | Scale and position keyframes with easing | Machine: zoom amount, no empty edges. Agent looks: smooth | 1 |
| F08 | Handheld Micro-Jitter / Camera Shake | Edit | Repeatable shake with strength, speed and fade-out (fixed seed) | Machine: no empty edges, same result every render | 2 |
| F09 | Stabilization & Optical Flow | Detect, Edit | Shake score per shot; stabiliser with a crop limit | Machine: shake before and after, crop used. Agent looks: no warping | 2 |
| F10 | Lens Distortion, Chromatic Aberration & Rolling Shutter Fix | Detect, Edit | Lens profile, fringe removal, rolling-shutter repair | Agent looks: straight lines stay straight | 3 |

### Materials & Assets (F11 to F19)

**What good looks like**

| ID | Factor | What it does | Long-form (16:9) | Short-form (9:16) |
| --- | --- | --- | --- | --- |
| F11 | **A-Roll & B-Roll** | A-roll carries the main spoken narrative; B-roll visually illustrates, hides edits, and breaks up monotony. | Balances steady A-roll anchoring chapters with rich contextual B-roll sequences. | Heavy B-roll density—often changing visuals frequently behind rapid voiceover. |
| F12 | **Room Tone** | Quiet ambient sound recorded in the filming space; fills gaps between cuts so "silence" doesn't sound like a dead vacuum. | Essential under trimmed dialogue, awkward pauses, and L-cuts so audio stays seamless. | Still helpful under tight spoken-word edits, though music beds often mask tiny gaps. |
| F13 | **Adjustment Layers** | Invisible master layer applying color grades, LUTs, sharpen, or shake across every clip underneath at once. | Keeps multi-clip edits unified and lets you tweak the entire grade from one place. | Fast way to unify mixed phone/stock clips or animate global flashes/zooms on beats. |
| F14 | **Compound Clips / Pre-Comps / Nested Sequences** | Groups stacked videos, text, masks, and SFX into one clean clip so edits stay tidy and apply effects together. | Core for organizing modular segments, intros, and complex graphics pipelines. | Lets you scale/shake a full multi-layer caption + card setup as one single object. |
| F15 | **Overlays (Film Grain, Dust, Paper, Light Leaks, Halation)** | Adds physical texture and organic imperfection over overly clean digital video or flat graphics. | Subtle grain and texture keep documentary/educational graphics from feeling sterile. | Light leaks and paper/grid textures are widely used to build distinct creator aesthetics. |
| F16 | **Alpha-Channel & Matte Assets** | Transparent video/PNGs (icons, smoke, stickers, ProRes 4444/WebM) plus black-and-white luma/alpha mattes controlling reveals. | Drives branded lower thirds, animated diagrams, UI walkthroughs, and wipe transitions. | Enables floating icons, emoji/sticker pops, and layered cutout backgrounds cleanly. |
| F17 | **Stock Assets, Music Stems & SFX Packs** | Licensed music broken into separate layers (drums, bass, melody), UI clicks, whooshes, and stock footage/icons. | Stems let editors mute drums or vocals under dense speech without losing mood. | High-impact risers, pops, and trending licensed hooks fuel rapid rhythm. |
| F18 | **LUTs (Look-Up Tables) & Presets/MOGRTs** | Pre-built mathematical color transforms and reusable animated graphic templates for speed and consistency. | Speeds repeatable channel branding (chapter titles, charts, callouts, color bases). | Crucial for shipping consistent branded Reels quickly without rebuilding styles daily. |
| F19 | **Proxies & Render Cache** | Lightweight temporary copies of heavy 4K/RAW/effect-heavy files that keep editing smooth before full-res export. | Essential when cutting long 4K multi-cam or complex VFX/color timelines. | Helpful when layering heavy noise reduction, tracking, or 3D overlays. |

**What the platform needs**

| ID | Factor | Type | Tool or data the agent needs | How it is checked | Phase |
| --- | --- | --- | --- | --- | --- |
| F11 | A-Roll & B-Roll | Detect, Edit | Tag clips as main speech or supporting; match B-roll to spoken words | Agent looks: B-roll fits the words. Machine: no accidental repeats | 1 |
| F12 | Room Tone | Detect, Edit | Find clean room sound in the footage; fill gaps with it | Machine: no digital silence inside speech sections | 1 |
| F13 | Adjustment Layers | Edit | Effect layer that applies to everything below it for a time range | Machine: covers the intended clips only | 2 |
| F14 | Compound Clips / Pre-Comps / Nested Sequences | Edit | Group clips into one nested clip; open and edit it later | Machine: nested length and sound match the original | 2 |
| F15 | Overlays | Edit | Texture layers with blend mode and strength; grain built in | Agent looks: subtle, text still readable | 2 |
| F16 | Alpha-Channel & Matte Assets | Edit | Import transparent video and PNG; use one layer as a matte for another | Machine: transparency kept. Agent looks: no dark or white fringe | 1 |
| F17 | Stock Assets, Music Stems & SFX Packs | Detect, Edit | Searchable library with licence per file; stem splitting | Machine: every asset has a source and licence | 1 |
| F18 | LUTs (Look-Up Tables) & Presets/MOGRTs | Edit | Load LUTs with strength control; saved, versioned templates | Machine: template fields all filled. Agent looks: no harsh colour | 2 |
| F19 | Proxies & Render Cache | Edit | Automatic low-size copies and cache; always export from originals | Machine: export never uses a proxy | 1 |

### Motions & Keyframes (F20 to F29)

**What good looks like**

| ID | Factor | What it does | Long-form (16:9) | Short-form (9:16) |
| --- | --- | --- | --- | --- |
| F20 | **Keyframes** | Start and end markers defining how position, scale, rotation, opacity, blur, or volume change over time. | Drives precise camera pans, chart reveals, screen-recording zooms, and music dips. | Powers punch-ins, bouncing captions, flying callouts, and rapid object swaps. |
| F21 | **Easing / Speed & Value Graphs** | Replaces robotic constant-speed motion with smooth acceleration and deceleration (ease-in/out, exponential snap, bounce). | Separates pro explainer graphics and titles from amateur PowerPoint-style movement. | Snappy ease-out entrances (~6–12 frames) make overlays feel crisp and tactile. |
| F22 | **Anticipation, Overshoot & Follow-Through** | Elements pull back slightly before moving, or scale past ~105% and settle to ~100% for physical weight. | Subtle overshoot gives diagrams, badges, and UI cards polished responsiveness. | Strong springy pops help tiny elements catch attention quickly on mobile screens. |
| F23 | **Directional / Shutter Motion Blur (in Post)** | Smears fast-moving animated graphics and text subtly so rapid motion feels natural rather than stroby. | Standard finishing switch on sliding titles, map pans, and camera moves. | Huge polish factor on fast whip transitions, flying cards, and word-by-word pops. |
| F24 | **Anchor / Pivot Point** | Exact coordinate a layer rotates, scales, or swings from (e.g., scaling a chart bar up from its base, not its center). | Required for hinged icons, growing bar graphs, callout lines, and clean rotations. | Essential so corner badges and popping stickers expand from their natural base. |
| F25 | **Parenting & Null Objects** | Attaches multiple layers to an invisible controller so they pan, zoom, or shake together while keeping local motion. | Makes multi-element diagram camera moves (zooming into one node of a flowchart) effortless. | Lets you group captions + background pill + icon into a single unified bounce. |
| F26 | **Motion Tracking & Planar Tracking (Corner-Pin)** | Locks floating text, arrows, blur, or fake screens onto real moving surfaces (phones, laptops, walls, speakers). | Great for crisp screen replacements, floating callouts in tech/travel vlogs, or face blurs. | Creates eye-catching floating captions/labels anchored to physical objects in space. |
| F27 | **Rotoscoping / Object Masking** | Cuts a person or object cleanly out of the background so text, glows, or new backgrounds sit *behind* them. | Used selectively for thumbnails, hero intros, and high-effort explainer scenes. | Very popular in hooks (giant headline behind speaker) to build instant depth. |
| F28 | **Parallax / 2.5D Z-Space Layering** | Separates foreground, midground, and background at different virtual depths so camera pans create 3D illusion. | Elevates static photos, historical archives, and flat product/diagram scenes dramatically. | Turns simple screenshots or cutouts into dynamic mini-scenes within seconds. |
| F29 | **Speed Ramping / Time Remapping** | Smoothly shifts clip speed from fast (e.g., 400%) down into slow-motion (e.g., 40%) using frame interpolation/optical flow. | Showcases transitions, B-roll montages, reveals, and action highlights cinematically. | Classic hook trick to zip through boring motion and freeze attention on the key moment. |

**What the platform needs**

| ID | Factor | Type | Tool or data the agent needs | How it is checked | Phase |
| --- | --- | --- | --- | --- | --- |
| F20 | Keyframes | Edit | Keyframes on every visual and sound setting; add, move, delete | Machine: values and times are valid | 1 |
| F21 | Easing / Speed & Value Graphs | Edit | Named easings plus custom curves; speed graph | Machine: no accidental linear moves. Agent looks at motion | 1 |
| F22 | Anticipation, Overshoot & Follow-Through | Edit | Spring and overshoot presets with a settle time | Machine: settles at the final value inside the clip | 1 |
| F23 | Directional / Shutter Motion Blur | Edit | Shutter-style blur per layer or whole project | Agent looks: fast moves smear, still text stays sharp | 2 |
| F24 | Anchor / Pivot Point | Edit | Set pivot point per layer without the layer jumping | Machine: layer does not move when the pivot changes | 1 |
| F25 | Parenting & Null Objects | Edit | Parent a layer to another layer or an empty controller | Machine: no loops; children follow the parent | 2 |
| F26 | Motion Tracking & Planar Tracking | Detect, Edit | Point, face and flat-surface tracking saved as reusable data | Machine: tracking confidence and lost frames. Agent looks: no slipping | 3 |
| F27 | Rotoscoping / Object Masking | Detect, Edit | Subject cutout across time, with manual correction | Machine: mask flicker. Agent looks: hair and hands | 2 |
| F28 | Parallax / 2.5D Z-Space Layering | Detect, Edit | Depth layers and a virtual camera; fill behind cutouts | Agent looks: no holes or stretched edges | 3 |
| F29 | Speed Ramping / Time Remapping | Edit | Speed curve over time; frame blending or generated frames; sound handling | Machine: sound and later clips stay in sync. Agent looks: no warped frames | 2 |

### Animations (F30 to F35)

**What good looks like**

| ID | Factor | What it does | Long-form (16:9) | Short-form (9:16) |
| --- | --- | --- | --- | --- |
| F30 | **Kinetic Typography** | Animates words/phrases rhythmically in sync with spoken emphasis (slide, mask reveal, scale pop, color highlight). | Used selectively for key quotes, definitions, chapter titles, and punchlines. | Core storytelling layer—carries comprehension for silent auto-play mobile viewers. |
| F31 | **Trim Paths / Stroke Reveal** | Draws vector lines, underlines, arrows, circles, and borders smoothly across the screen over time. | Backbone of explainer videos, step diagrams, architecture maps, and document highlights. | Draws eyes instantly toward numbers, proof points, or UI regions in fast tutorials. |
| F32 | **Shape Morphing / Vector Tweening** | Smoothly transforms one geometric shape, icon, or container into another instead of hard-swapping them. | Connects concepts visually in sleek motion-graphic essays and SaaS demos. | Creates seamless "how did they do that?" visual continuity across fast points. |
| F33 | **Stagger / Cascade Offset** | Delays grouped items (list bullets, cards, icons) by ~2–5 frames each so they glide in sequentially instead of slamming in at once. | Keeps dense info slides, tables, and frameworks readable and calming to follow. | Prevents cluttered visual overwhelm when showing 3 quick takeaways at once. |
| F34 | **Posterize Time (Frame-Rate Stylization)** | Drops animation smoothness down to ~12–15 fps on a 24/30 fps timeline for a hand-crafted stop-motion feel. | Adds editorial charm to collage explainers, paper cutouts, and documentary graphics. | Distinct aesthetic alternative to ultra-smooth corporate motion templates. |
| F35 | **Animated Counters & Data Viz Builds** | Ticks numbers upward dynamically, animates line/bar charts, or highlights map routes progressively. | High-retention way to make metrics, revenue breakdowns, and case studies compelling. | Powerful visual proof inside quick hooks (e.g., rolling price/growth numbers). |

**What the platform needs**

| ID | Factor | Type | Tool or data the agent needs | How it is checked | Phase |
| --- | --- | --- | --- | --- | --- |
| F30 | Kinetic Typography | Detect, Edit | Word timings; animate by word, line or letter | Machine: word appears with its speech, fits the safe area | 1 |
| F31 | Trim Paths / Stroke Reveal | Edit | Draw lines, arrows and shapes on over time | Agent looks: line ends on its target | 2 |
| F32 | Shape Morphing / Vector Tweening | Edit | Blend between two vector shapes | Agent looks: no twisting halfway | 3 |
| F33 | Stagger / Cascade Offset | Edit | Delay each item in a group by a set number of frames | Machine: order and spacing are even; all fully visible in time | 1 |
| F34 | Posterize Time | Edit | Lower frame rate on chosen layers only | Machine: only chosen layers affected | 3 |
| F35 | Animated Counters & Data Viz Builds | Detect, Edit | Number, chart and map builds driven by real data | Machine: final numbers equal the source data | 2 |

### Graphics & Components (F36 to F43)

**What good looks like**

| ID | Factor | What it does | Long-form (16:9) | Short-form (9:16) |
| --- | --- | --- | --- | --- |
| F36 | **Dynamic Captions & Subtitles (Burned-In vs. CC/SRT)** | Transcribed spoken text; open captions are baked into pixels, closed captions (SRT/VTT/SDH) are toggleable + accessible. | Upload clean SRT/CC files for accessibility/SEO; burn in text only for selective emphasis. | Burned-in, high-contrast styled captions (short chunks, keyword color highlights) are standard. |
| F37 | **Lower Thirds** | Compact horizontal banner in the lower frame identifying a speaker's name, role, source, or link. | Establishes authority cleanly during interviews, guest clips, and citations. | Kept brief and elevated well above the bottom platform UI caption zone. |
| F38 | **Callouts, Bounding Boxes & Pointer Arrows** | Highlights exact areas of a screenshot, document, video, or real-world scene using circles, blur spotlights, or zooms. | Essential in tutorials, code walkthroughs, UI demos, and visual breakdowns. | Keeps tiny on-screen details instantly readable without making viewers squint. |
| F39 | **Glassmorphism / Backing Pills / Drop Shadows** | Subtle translucent blur boxes, dark gradients, or soft ambient shadows separating floating text/cards from busy footage. | Ensures crisp legibility on bright/noisy backgrounds while looking modern and clean. | Prevents fast captions and UI callouts from bleeding into moving video behind them. |
| F40 | **Progress Bars & Chapter Indicators** | Visual line, numbered pill, or step tracker showing viewers where they are in the video or list. | Chapter headers and minimal step labels reduce confusion across long multi-part videos. | Subtle bottom/top bar or "2/5" counter encourages viewers to watch until the final item. |
| F41 | **Split-Screen / Picture-in-Picture (PiP) / Frame Grids** | Places speaker beside slides, before/after comparisons, or stacked vertical clips on screen simultaneously. | Lets viewers track both presenter emotion and complex slides/demos concurrently. | Popular stacked layout (demo/reaction top, speaker bottom) fills 9:16 screen efficiently. |
| F42 | **End Screens, Watermarks, CTA Cards & Badges** | Branded subscribe prompts, next-video link boxes, corner bugs, and source credit badges. | Reserves clean blank space during the last ~5–20 s for clickable YouTube end-screen cards. | Avoids clumsy clickable boxes; relies on quick visual/verbal CTA or pinned comment cue. |
| F43 | **Safe-Zone Overlay Guides** | Temporary hidden guides showing where player controls, logos, buttons, or descriptions overlap the image. | Protects lower thirds, captions, and corner logos from desktop/TV player scrubbers. | Critical (~120–400 px buffers depending on platform UI) so captions stay unobstructed. |

**What the platform needs**

| ID | Factor | Type | Tool or data the agent needs | How it is checked | Phase |
| --- | --- | --- | --- | --- | --- |
| F36 | Dynamic Captions & Subtitles | Detect, Edit | Transcribe, correct names, split into short lines, style, burn in, export SRT/VTT | Machine: captions match speech, reading speed, safe area, contrast | 1 |
| F37 | Lower Thirds | Edit | Name and role template with in and out animation | Machine: spelling matches the brief; inside the safe area | 1 |
| F38 | Callouts, Bounding Boxes & Pointer Arrows | Detect, Edit | Find the target area; box, arrow, spotlight and zoom | Agent looks: points at the right thing, readable on a phone | 2 |
| F39 | Glassmorphism / Backing Pills / Drop Shadows | Edit | Backing pill, shadow, gradient, background blur | Machine: text contrast measured on the real frames behind it | 1 |
| F40 | Progress Bars & Chapter Indicators | Edit | Bar or counter tied to timeline length and chapters | Machine: full at the last frame; count matches the items | 2 |
| F41 | Split-Screen / Picture-in-Picture (PiP) / Frame Grids | Edit | Layout presets for split, stacked and grid views | Machine: nothing stretched, no gaps, right person speaking | 1 |
| F42 | End Screens, Watermarks, CTA Cards & Badges | Edit | Logo, badge and call-to-action layers; reserved end-screen area | Machine: approved logo file used. Never invent branding | 1 |
| F43 | Safe-Zone Overlay Guides | Edit, Detect | Guides per platform, stored as data that can be updated | Machine: no text or face behind platform buttons | 1 |

### Transitions (F44 to F52)

**What good looks like**

| ID | Factor | What it does | Long-form (16:9) | Short-form (9:16) |
| --- | --- | --- | --- | --- |
| F44 | **Hard Cut (Straight Cut)** | Instant switch from one frame to the next; the workhorse invisible cut of almost all professional video. | Accounts for the vast majority of cuts—keeps flow invisible when action/audio match. | Still the fastest, cleanest default when paired with crisp pacing and punch-ins. |
| F45 | **J-Cut & L-Cut (Split Edits)** | Next scene's audio starts *before* the video cut (J-cut), or current audio lingers *after* the video cut (L-cut). | #1 secret for natural storytelling, fluid B-roll transitions, and smooth interviews. | Hides rapid edits and eliminates clunky robotic starts/stops between sentences. |
| F46 | **Punch-In / Jump-Cut Reframing** | Scales the exact same shot ~10–20% closer (or wider) on a cut to conceal trimmed pauses while resetting attention. | Widely used in YouTube talking-head edits to remove filler smoothly without B-roll. | Essential rhythm builder—keeps tight vertical monologue feeling dynamic. |
| F47 | **Match Cut (Shape, Action, Color, Sound)** | Links two completely different shots using matching geometry, movement direction, object color, or sound cue. | Creates memorable thematic transitions between chapters, eras, or locations. | Huge watch-again / polish payoff when jumping straight from hook to explanation. |
| F48 | **Whip-Pan / Swish & Directional Blur Transition** | Fast lateral/vertical camera blur hiding the cut seam between two clips or locations. | Occasional energetic bridge between distinct topics or travel montages. | Popular snappy glue between B-roll beats, outfit/setup swaps, or list items. |
| F49 | **Mask Wipe / Invisible Object Pass-Through** | Animated mask follows a pole, wall, door, or person crossing the frame to wipe smoothly into the next shot. | Sleek cinematic trick for travel vlogs, walkthroughs, and high-production essays. | Generates strong visual continuity and seamless loop-backs between start and end. |
| F50 | **Morph Cut / Seamless Optical-Flow Cut** | AI generates intermediate blended frames between two slightly different takes of a speaker to erase a cut. | Useful rarely for tiny word trims on tripod shots (can look eerie if mouths jump far). | Rarely needed because punch-ins and B-roll usually feel crisper and more energetic. |
| F51 | **Cross Dissolve / Luma Fade / Dip to Black or White** | Gradual opacity blend, brightness-threshold reveal, or brief blank pause signaling elapsed time or major act shifts. | Signals passage of time, section breaks, calm reflection, or soft montage links. | Used sparingly (e.g., quick white flash or dark dip) because slow dissolves drag pace. |
| F52 | **Smash Cut & Cross-Cutting (Parallel Edit)** | Abrupt contrast cut in volume/energy (smash cut) or alternating two simultaneous scenes to build tension. | Builds storytelling contrast, comedy beats, or high-stakes narrative payoffs. | Smash cuts work brilliantly for shocking pattern-interrupt hooks or punchlines. |

**What the platform needs**

| ID | Factor | Type | Tool or data the agent needs | How it is checked | Phase |
| --- | --- | --- | --- | --- | --- |
| F44 | Hard Cut | Edit | Split, trim, ripple and roll by exact frame | Machine: no gaps, flash frames or clipped words | 1 |
| F45 | J-Cut & L-Cut | Edit | Unlink picture and sound; move each edge separately | Machine: lip-sync kept. Agent listens across the cut | 1 |
| F46 | Punch-In / Jump-Cut Reframing | Edit | Scale change at a cut, centred on the face | Machine: size change big enough to look deliberate | 1 |
| F47 | Match Cut | Detect, Edit, Taste | Search shots by shape, movement, colour or sound | Agent looks at both sides of the cut. Human decides | 3 |
| F48 | Whip-Pan / Swish & Directional Blur Transition | Edit | Directional blur and move across a cut, with sound | Agent looks: both sides move the same way | 2 |
| F49 | Mask Wipe / Invisible Object Pass-Through | Detect, Edit | Track the passing object; mask follows its edge | Agent looks: seam hidden on every frame | 3 |
| F50 | Morph Cut / Seamless Optical-Flow Cut | Detect, Edit | Generated frames between two similar takes | Agent looks: mouth and eyes natural; otherwise use another cut | 3 |
| F51 | Cross Dissolve / Luma Fade / Dip to Black or White | Edit | Dissolve, fade and dip with set lengths; needs spare footage | Machine: enough spare frames on both sides | 1 |
| F52 | Smash Cut & Cross-Cutting | Edit, Taste | Hard change in picture and sound; alternate two scenes | Machine: peak level safe. Human judges impact | 2 |

### Light Adjusting & Atmosphere (F53 to F59)

**What good looks like**

| ID | Factor | What it does | Long-form (16:9) | Short-form (9:16) |
| --- | --- | --- | --- | --- |
| F53 | **3-Point Lighting Balance (Key, Fill, Rim/Hair)** | Key lights the face, Fill softens harsh shadow ratios, Rim/Hair separates the subject's outline from dark walls. | Defines depth, flattering facial modeling, and high-production studio polish. | Prevents flat, muddy mobile shots and stops subjects from melting into backgrounds. |
| F54 | **Exposure, Lift / Gamma / Gain & Contrast Pivot** | Sets overall brightness, independently shapes Shadows (Lift), Midtones (Gamma), and Highlights (Gain), plus contrast curve fulcrum. | Expands dynamic range cleanly across bright windows and dark studio scenes. | Ensures footage stays clearly legible even on dim phones outdoors in daylight. |
| F55 | **Power Windows / Tracked Relighting Masks** | Invisible soft oval/gradient masks gently brightening a speaker's face (+0.2–0.5 stops) while subtly darkening distracting corners. | Classic secret separating filmic interviews from flat straight-out-of-camera footage. | Pulls immediate focal attention directly onto eyes/face/product on tiny screens. |
| F56 | **Vignette** | Subtle, feather-soft darkening around frame edges to funnel the viewer's gaze inward toward the subject. | Quietly anchors composition when barely noticeable (never obvious dark rings). | Helps center focus and slightly boosts edge text contrast if kept gentle. |
| F57 | **Halation, Bloom & Mist Diffusion Simulation** | Adds subtle soft glow around bright highlights (Mist/Bloom) or red-orange film edge glow (Halation) to soften harsh digital sharpness. | Gives studio practical lamps, daylight windows, and night scenes rich cinematic softness. | Adds stylish mood/aesthetic warmth without washing out critical captions. |
| F58 | **Volumetric Fog / Depth-Map Haze (Z-Depth)** | Simulates faint atmospheric mist separating foreground subjects from distant backgrounds for rich 3D depth. | Elevates architectural renders, moody B-roll, and dramatic storytelling scenes. | Creates crisp visual separation quickly without cluttering the background. |
| F59 | **Deflicker / Flicker Removal** | Eliminates distracting horizontal rolling bands caused by LED lights or camera shutter vs. power-grid mismatches. | Critical rescue tool for indoor tech/monitor shoots and high-speed slow motion. | Fixes blinking overhead room LEDs or flickering phone/laptop screens in tutorials. |

**What the platform needs**

| ID | Factor | Type | Tool or data the agent needs | How it is checked | Phase |
| --- | --- | --- | --- | --- | --- |
| F53 | 3-Point Lighting Balance | Shoot, Detect, Edit | Judge light on the face; limited relighting with masks | Agent looks: face is clear. Cannot fully replace good lighting | 3 |
| F54 | Exposure, Lift / Gamma / Gain & Contrast Pivot | Detect, Edit | Exposure, lift, gamma, gain, contrast and pivot | Machine: clipped blacks and whites from scopes | 1 |
| F55 | Power Windows / Tracked Relighting Masks | Detect, Edit | Soft masks that follow a face | Machine: tracking holds. Agent looks: mask not visible | 2 |
| F56 | Vignette | Edit | Amount, size, roundness and feather | Agent looks: barely noticeable | 2 |
| F57 | Halation, Bloom & Mist Diffusion Simulation | Edit | Glow from bright areas only; red-orange edge option | Agent looks: captions not washed out | 2 |
| F58 | Volumetric Fog / Depth-Map Haze | Detect, Edit | Depth map per shot; haze by distance | Agent looks: no flicker or halo around people | 3 |
| F59 | Deflicker / Flicker Removal | Detect, Edit | Measure brightness flicker; smooth it | Machine: flicker before and after | 3 |

### Color Correction & Grading (F60 to F67)

**What good looks like**

| ID | Factor | What it does | Long-form (16:9) | Short-form (9:16) |
| --- | --- | --- | --- | --- |
| F60 | **Color Management & CST (Log → Rec.709)** | Translates flat grey Log/RAW footage accurately into display-ready standard color space before grading begins. | Essential foundation for consistent cinema/mirrorless footage across mixed cameras. | Prevents overly washed-out or broken clipped colors when converting HDR/Log phone clips. |
| F61 | **White Balance (Temp & Tint)** | Neutralizes unnatural orange/blue warmth (Temperature) or green/magenta LED shifts (Tint) so whites stay true white. | Fixes mixed sunlight/room bulbs and keeps every cut across a room visually consistent. | Corrects harsh fluorescent gym/office casts so skin tones look healthy immediately. |
| F62 | **Shot Matching** | Aligns brightness, contrast, and color cast from clip A to clip B so angle switches feel like one unified moment. | Mandatory in long-form edits—unmatched angles break viewer immersion immediately. | Keeps multi-angle shoots, re-takes, or stock B-roll feeling like one cohesive video. |
| F63 | **Color Density (Subtractive) vs. Saturation** | Deepens rich film-like pigments (darker saturated blues/reds) rather than cheaply pushing bright neon saturation. | Creates high-end cinematic color without clipping highlights or garish tones. | Helps visuals stand out richly against loud, over-saturated social feeds. |
| F64 | **Skin Tone Alignment & Qualifiers (Secondaries)** | Uses targeted hue/sat/luma masks to fix skin complexions (vectorscope line) or shift just skies, foliage, or brand accents. | Protects believable human skin tones even inside heavily stylized creative grades. | Keeps talking-head faces natural when pushing moody teal/amber or monochrome looks. |
| F65 | **Color Harmony & Split Toning** | Coordinates complementary palettes (e.g., cool shadows + warm highlights) so footage and graphics feel designed together. | Establishes distinct recognizable show/channel identity across thumbnails and scenes. | Instant scroll-stopping cohesion when brand graphics match graded footage hues. |
| F66 | **Video Scopes (Waveform, RGB Parade, Vectorscope, Histogram)** | Objective measurement graphs checking exposure clipping, neutral RGB balance, skin angle, and over-saturation without trusting eyes. | Crucial because eyes adapt to biased lighting within minutes during long sessions. | Guards against crushed blacks or blown highlights across varied OLED/LCD phone screens. |
| F67 | **Debanding / Dithering** | Adds micro-noise inside smooth skies or dark gradient backgrounds to stop blocky "stair-step" compression lines. | Lifesaver for dark/matte backgrounds and moody gradients after YouTube compression. | Heavily recommended on vertical gradients because social apps compress aggressively. |

**What the platform needs**

| ID | Factor | Type | Tool or data the agent needs | How it is checked | Phase |
| --- | --- | --- | --- | --- | --- |
| F60 | Color Management & CST | Detect, Edit | Read each clip's colour space; convert once, in the right order | Machine: every clip has a known colour space; no double conversion | 1 |
| F61 | White Balance | Detect, Edit | Temperature and tint; auto suggestion from neutral areas | Machine: neutral areas are neutral. Agent looks: skin natural | 1 |
| F62 | Shot Matching | Detect, Edit | Compare neighbouring shots; match to a chosen reference shot | Machine: brightness and colour difference across cuts | 2 |
| F63 | Color Density (Subtractive) vs. Saturation | Edit | Density control separate from saturation | Machine: no clipped colour channels | 3 |
| F64 | Skin Tone Alignment & Qualifiers | Detect, Edit | Select by hue, saturation and brightness; show the selection | Machine: skin near the skin line. Agent looks: works for all skin tones | 2 |
| F65 | Color Harmony & Split Toning | Edit, Taste | Separate tint for shadows and highlights; brand palette | Human judges style. Machine: brand colours unchanged | 2 |
| F66 | Video Scopes | Detect | Give the agent scope readings as numbers, not only pictures | Machine: this is itself a measuring tool | 1 |
| F67 | Debanding / Dithering | Detect, Edit | Dither on 8-bit export; light grain on gradients | Machine: banding score on the exported file | 2 |

### Compositing & Invisible Polish (F68 to F73)

**What good looks like**

| ID | Factor | What it does | Long-form (16:9) | Short-form (9:16) |
| --- | --- | --- | --- | --- |
| F68 | **Blend Modes (Screen, Add, Multiply, Overlay)** | Controls how top layers mix mathematically: Screen/Add drops black (flares), Multiply drops white (paper/shadows), Overlay blends texture. | Seamless integration of dust, leaks, textures, UI glows, and composite overlays. | Quickest way to lay subtle grain, grunge, light streaks, and animated masks over clips. |
| F69 | **Light Wrap** | Subtly bleeds background light colors around the edges of a cut-out subject so they sit inside the scene instead of looking pasted. | Key VFX secret for convincing green-screen, product comps, and dramatic graphic composites. | Upgrades rotoscoped hooks and talking-head cutouts from "sticker look" to seamless polish. |
| F70 | **Mask Feathering & Edge Choke** | Softens harsh pixelated cutout borders (feather) or pulls edges ~1–3 px inward (choke) to remove green/white fringe halos. | Keeps rotoscoping, sky replacements, and power windows completely undetectable. | Essential on fast hair/hand cutouts where sharp edges flash noticeably. |
| F71 | **Clean Plate, Object/Rig Removal & Screen Replacement** | Erases stray wires, mic stands, blemishes, or tripod legs using patched still frames and tracked overlays. | Standard finishing polish in commercials, desk setups, and studio tutorials. | Cleans up messy backgrounds, cables, or dead glare on phone/monitor recordings. |
| F72 | **Spatial & Temporal Denoising** | Cleans gritty low-light grain by analyzing neighboring pixels (spatial) and adjacent frames (temporal) without smearing detail. | Keeps night/indoor high-ISO footage clean while avoiding waxy plastic faces. | Prevents noisy dark shadows from turning into blocky artifacts during app compression. |
| F73 | **Midtone Detail & Selective Sharpening** | Gently boosts crisp edge separation around eyes, hair, or product textures without creating bright halos around silhouettes. | Adds optical clarity to soft lenses, zoomed B-roll, or scaled 1080p footage in 4K. | Keeps small text/subjects punchy after aggressive mobile re-encoding. |

**What the platform needs**

| ID | Factor | Type | Tool or data the agent needs | How it is checked | Phase |
| --- | --- | --- | --- | --- | --- |
| F68 | Blend Modes | Edit | Standard blend modes with one defined colour maths | Machine: preview and export match | 1 |
| F69 | Light Wrap | Edit | Background light bleeds over cutout edges | Agent looks: no pasted look, no glow ring | 3 |
| F70 | Mask Feathering & Edge Choke | Edit | Feather, grow and shrink on every mask | Agent looks: no fringe on light or dark backgrounds | 1 |
| F71 | Clean Plate, Object/Rig Removal & Screen Replacement | Detect, Edit | Patch, tracked cover and fill; screen replacement | Agent looks: patch steady. Human approves; do not hide facts | 3 |
| F72 | Spatial & Temporal Denoising | Detect, Edit | Noise score; reduction by area and over time | Machine: noise before and after. Agent looks: skin not waxy | 2 |
| F73 | Midtone Detail & Selective Sharpening | Edit | Midtone detail and sharpening with a mask | Agent looks: no bright halos | 2 |

### Audio & Sound Design (F74 to F82)

**What good looks like**

| ID | Factor | What it does | Long-form (16:9) | Short-form (9:16) |
| --- | --- | --- | --- | --- |
| F74 | **Micro Sound Effects (Whooshes, Risers, Hits, Pops, Clicks)** | Tactile audio cues synced to graphics/cuts: whoosh for motion, riser for tension, hit/sub-drop for reveals, pop/click for UI/text. | Used proportionally to punctuate major reveals, diagram steps, and chapter shifts. | Heavy lifting layer—gives rapid graphics and text pops physical satisfying weight. |
| F75 | **Ambience Beds & Foley** | Quiet environmental layers (city hum, soft wind, paper rustle, typing) making sterile footage/3D scenes feel real and lived-in. | Grounds narrative B-roll, walkthroughs, and animated explainer worlds subtly. | Fills tiny gaps between hyper-edited sentences and adds immersive realism. |
| F76 | **Audio Ducking / Sidechain Compression** | Automatically lowers music/ambience volume (typically ~6–12 dB) whenever dialogue starts, then smoothly raises it in pauses. | Keeps long explanations relaxing while letting music breathe effortlessly in B-roll. | Ensures crisp speech intelligibility over energetic trending beats on phone speakers. |
| F77 | **EQ (High-Pass, Mud Cut, Presence Boost)** | Cuts invisible low mic rumble (~60–100 Hz), trims boxy mud (~250–400 Hz), and gently lifts vocal clarity (~2–5 kHz). | Makes affordable mics sound warm, broadcast-ready, and easy to listen to for 20 minutes. | Cuts booming bass distortion so voices slice cleanly through tiny phone speakers. |
| F78 | **Compression & Limiting** | Reduces the volume gap between soft whispers and loud laughs (compression) and blocks sudden clipping peaks (limiting). | Delivers consistent, comfortable listening volume across long conversations. | Vital for loud mobile feeds where unlevel voices force viewers to touch volume buttons. |
| F79 | **De-Esser, De-Reverb & Voice Isolation** | Tames piercing "S/SH" sibilance, shrinks hollow bedroom echo, and isolates human speech from fans/AC/traffic. | Eliminates listener ear fatigue on long videos recorded outside treated studios. | Saves untreated room recordings and outdoor street hooks instantly. |
| F80 | **Micro-Fades & Crossfades** | Tiny ~2–4 frame audio fades placed on every dialogue cut to eliminate abrupt digital "clicks" and "pops." | Standard invisible hygiene across hundreds of trimmed speech slices. | Prevents choppy harsh clicking between fast sentence splices. |
| F81 | **Beat-Syncing & Reverb/Delay Tails** | Aligns key cuts/reveals to drum hits or musical swells; adds brief tail fade so ending music rings out smoothly instead of cutting dead. | Sharpens montages, intros, and graceful section-to-section transitions. | Creates hypnotic rhythmic lock that encourages full watch-throughs and replays. |
| F82 | **Loudness Normalization (LUFS, True Peak, Mono Check)** | Masters overall perceived loudness so platforms don't crush dynamics; mono check ensures stereo phases don't cancel out on phones. | Typical baseline: **~-14 LUFS**, **-1 dBTP** ceiling (stereo AAC-LC, 48 kHz). | Typical baseline: **~-14 to -16 LUFS**, **-1 dBTP** ceiling; always test on phone speaker. |

**What the platform needs**

| ID | Factor | Type | Tool or data the agent needs | How it is checked | Phase |
| --- | --- | --- | --- | --- | --- |
| F74 | Micro Sound Effects | Detect, Edit | Tagged effect library; place by event time and set level | Machine: hit lines up with the event; never covers speech | 1 |
| F75 | Ambience Beds & Foley | Detect, Edit | Looping background sound; match sound to visible action | Machine: no audible loop point. Agent listens | 2 |
| F76 | Audio Ducking / Sidechain Compression | Detect, Edit | Find speech; lower music with attack, release and amount | Machine: speech-to-music gap; no pumping | 1 |
| F77 | EQ | Detect, Edit | High-pass, cut and boost bands; voice presets | Machine: rumble and mud levels. Agent listens | 1 |
| F78 | Compression & Limiting | Edit | Compressor and true-peak limiter with visible reduction | Machine: steady speech level, peak under the ceiling | 1 |
| F79 | De-Esser, De-Reverb & Voice Isolation | Detect, Edit | De-ess, echo reduction and voice isolation with strength | Agent listens to before and after: no robotic voice | 1 |
| F80 | Micro-Fades & Crossfades | Edit | Short automatic fade on every sound cut | Machine: click detector on the exported file | 1 |
| F81 | Beat-Syncing & Reverb/Delay Tails | Detect, Edit | Beat, bar and drop times; snap cuts; music ending fade | Machine: cut-to-beat distance. Speech is never cut for a beat | 1 |
| F82 | Loudness Normalization | Detect, Edit | Measure and set loudness, true peak and mono safety | Machine: LUFS, dBTP and mono check on the exported file | 1 |

### Pacing, Structure & Retention (F83 to F87)

**What good looks like**

| ID | Factor | What it does | Long-form (16:9) | Short-form (9:16) |
| --- | --- | --- | --- | --- |
| F83 | **Hook & Open Loops** | First line/visual earns attention immediately; open loops tease an answer/payoff revealed later to hold watch time. | Hook frames the premise in the first ~5–30 s; loops bridge sections across the runtime. | First ~1–3 s carry the entire decision to stay or swipe; immediate visual + audio payoff. |
| F84 | **Pattern Interrupts** | Deliberate change in shot angle, B-roll, zoom, graphic, or SFX resetting viewer attention before monotony kicks in. | Spaced naturally (~20–60 s or by idea shift) so pacing feels thoughtful, not exhausting. | Much denser (often ~2–5 s) to continuously re-anchor mobile scroll attention. |
| F85 | **Dead-Air Removal & Breath Trimming** | Trims "ums," false starts, and limp gaps while intentionally preserving tiny natural pauses for emphasis or humor. | Balances crisp momentum with breathing room so complex ideas sink in clearly. | Aggressively trimmed so zero wasted frames stall early momentum. |
| F86 | **Eye Trace & Continuity (180° / 30° / Match Action)** | Keeps viewer gaze near the next focal point across cuts; preserves screen direction; cuts mid-movement to hide angle shifts. | Critical in narrative/interview/demo sequences so viewers never lose spatial bearings. | Keeps fast-cutting tutorials and B-roll effortlessly readable without dizzying eye jumps. |
| F87 | **Seamless Loop Engineering** | Writes/edits the final phrase and visual motion so the video flows seamlessly right back into Frame 1 on replay. | Rare (mostly reserved for clever intros or comedic callbacks). | Strong short-form tactic—smooth loops boost replay rate and average view duration. |

**What the platform needs**

| ID | Factor | Type | Tool or data the agent needs | How it is checked | Phase |
| --- | --- | --- | --- | --- | --- |
| F83 | Hook & Open Loops | Detect, Taste | Rank strong opening lines; offer several hooks | Agent checks the promise is paid off. Human chooses | 1 |
| F84 | Pattern Interrupts | Detect, Taste | Measure time since the last visual or sound change | Machine: longest gap without change. Human judges if tiring | 1 |
| F85 | Dead-Air Removal & Breath Trimming | Detect, Edit | Find ums, false starts, repeats and pauses; keep chosen pauses | Machine: leftover fillers, clipped words. Human listens | 1 |
| F86 | Eye Trace & Continuity | Detect, Taste | Focus point at each side of a cut; screen direction | Machine: jump distance. Agent looks at the cut | 2 |
| F87 | Seamless Loop Engineering | Detect, Edit, Taste | Match last and first frames, words and sound | Machine: first-to-last difference. Agent plays the loop | 2 |

### Rendering, Delivery & QC (F88 to F93)

**What good looks like**

| ID | Factor | What it does | Long-form (16:9) | Short-form (9:16) |
| --- | --- | --- | --- | --- |
| F88 | **Resolution, Aspect Ratio & Frame Rate** | Output canvas pixel grid and frame cadence (e.g., 24 fps filmic, 30 fps standard digital, 60 fps fast gaming/action). | **16:9**: 1920×1080 or 3840×2160 (4K); commonly 24, 30, or 60 fps. | **9:16**: 1080×1920; commonly 30 or 60 fps (match camera frame rate to avoid judder). |
| F89 | **VFR → CFR (Constant Frame Rate) Fix** | Converts Variable Frame Rate phone/screen recordings to locked Constant Frame Rate so audio stays locked to video. | Essential before editing long tutorials, gameplay, or smartphone clips to avoid drift. | Prevents late-video lip-sync slip even inside short clipped screen demos. |
| F90 | **Container, Codec & Bitrate (CBR / VBR / CRF)** | Wraps pixels/audio (MP4/MOV) using compression (H.264/H.265/ProRes) at high enough data rate to avoid blocky artifacts. | H.264 MP4; typically ~8–12 Mbps (1080p30) or ~35–45 Mbps (4K30), 2-pass VBR where offered. | H.264 MP4; typically ~15–20 Mbps for crisp 1080×1920 (higher masters help resist re-encoding). |
| F91 | **Chroma Subsampling (4:2:0 / 4:2:2 / 4:4:4) & Bit Depth** | Controls color resolution vs. brightness detail (4:2:0 halves color, blurring fine red text slightly) and tonal smoothness (8- vs 10-bit). | Grade/composite in 10-bit 4:2:2/4:4:4 intermediates when available; deliver 8-bit/10-bit 4:2:0. | Fine for 8-bit 4:2:0 delivery; avoid razor-thin neon red/blue text over pure black. |
| F92 | **Color Tags / Gamma Shift (`Rec.709` vs `Rec.709-A`)** | Embedded metadata telling browsers and players exact brightness curve so exported videos don't look washed out or darker. | Crucial check—compare exported file directly in Chrome/Safari/QuickTime against timeline. | Verify exported contrast directly on your phone screen before publishing. |
| F93 | **Keyframe / GOP Interval & Audio Specs** | Controls how often full reference frames occur for smooth seeking/streaming; pairs with clean stereo **AAC-LC, 48 kHz, ~320 kbps**. | Keyframe every ~1–2 s (matching fps); export 48 kHz audio to avoid resampling drift. | Same 48 kHz stereo AAC-LC baseline ensures crisp audio after platform transcoding. |

**What the platform needs**

| ID | Factor | Type | Tool or data the agent needs | How it is checked | Phase |
| --- | --- | --- | --- | --- | --- |
| F88 | Resolution, Aspect Ratio & Frame Rate | Edit | Any size and frame rate per project; fit or fill, never stretch | Machine: exported size, ratio and frame rate match the preset | 1 |
| F89 | VFR → CFR (Constant Frame Rate) Fix | Detect, Edit | Detect variable frame rate on import; convert by real timestamps | Machine: sync at the start, middle and end | 1 |
| F90 | Container, Codec & Bitrate | Edit | Export presets for codec, container, quality and bitrate | Machine: read the finished file and compare with the preset | 1 |
| F91 | Chroma Subsampling (4:2:0 / 4:2:2 / 4:4:4) & Bit Depth | Edit | High-precision processing inside; 8 and 10-bit output options | Machine: pixel format of the file. Agent looks at thin coloured text | 2 |
| F92 | Color Tags / Gamma Shift | Edit | Write correct colour tags | Machine: tags in the file; preview and export frames match | 1 |
| F93 | Keyframe / GOP Interval & Audio Specs | Edit | Keyframe spacing and sound settings in the preset | Machine: spacing, sample rate, channels and bitrate | 1 |

### Workflow & Compliance (F94 to F97)

**What good looks like**

| ID | Factor | What it does | Long-form (16:9) | Short-form (9:16) |
| --- | --- | --- | --- | --- |
| F94 | **Track Hygiene, Markers & Naming Conventions** | Structured lanes (e.g., V1 A-roll, V2 B-roll, V3 Overlays, V4 Text, V5 Adjust; A1 Dialogue, A2 SFX, A3 Ambience, A4 Music) + timeline markers. | Lifesaver for multi-day projects, client revision rounds, and revisiting old templates. | Cuts turn-around time drastically when batch-editing multiple Reels in one project. |
| F95 | **Progressive Cut Stages & Multi-Cam Sync** | Moving in sequence: Assembly → Rough Cut → Fine Cut → Picture Lock → Color/VFX/Audio Mix; syncing cameras via timecode/waveforms. | Prevents wasting hours color-grading or animating scenes that later get cut entirely. | Condensed pipeline, though locking story/audio rhythm *before* polish still saves time. |
| F96 | **Licensing, Credits, AI Labels & Metadata** | Clearing font/music/stock rights, thumbnail design, chapters, SEO tags, and platform disclosure toggles (e.g., synthetic/AI media). | Custom thumbnail + title synergy often determines click-through before playback even starts. | Music sync safety (business vs. personal account rules), cover frame selection, and captions. |
| F97 | **Final End-to-End QC Pass** | Watching the *actual exported file* start to finish on both headphones and phone speakers before uploading. | Catches flash frames, typos, offline media, muted tracks, safe-zone clipping, and color shifts. | Quick full loop check verifying captions aren't hidden, audio doesn't peak, and loop feels clean. |

**What the platform needs**

| ID | Factor | Type | Tool or data the agent needs | How it is checked | Phase |
| --- | --- | --- | --- | --- | --- |
| F94 | Track Hygiene, Markers & Naming Conventions | Edit | Track roles, names, markers and colours; agent follows them | Machine: every clip is on the right track and named | 1 |
| F95 | Progressive Cut Stages & Multi-Cam Sync | Detect, Edit | Stage gates and locked versions; sync cameras by sound or timecode | Machine: sync offset. Human approves each gate | 1 |
| F96 | Licensing, Credits, AI Labels & Metadata | Detect, Edit | Licence record per asset; credits, chapters, cover and AI label fields | Machine: block export when a licence is missing. Human confirms rights | 1 |
| F97 | Final End-to-End QC Pass | Detect, Taste | Scan the finished file, then play all of it | Machine: black, frozen or flash frames, missing sound, wrong captions. Human watches and listens | 1 |

## Build list by phase

Harness factors come first in each phase, because the editing tools depend on them. See [FILMCRAFT-CHECK.md](FILMCRAFT-CHECK.md) for what FilmCraft already covers.

### Phase 1: Core

**Harness (22):** H01 Footage index · H02 Look and listen on demand · H03 Evidence memory · H04 Source-to-timeline mapping · H05 Brief · H06 Story and shot plan · H08 Structured project · H09 Rich edit commands · H10 All-or-nothing edits · H11 Outdated edits refused · H12 Shared undo and history · H13 Rule checker · H14 Useful error messages · H15 Finished-file check · H16 Before-and-after review · H17 Fix loop with limits · H18 Approval gates · H20 Review screen · H21 Long jobs · H22 Same input, same output · H23 Safety and privacy · H24 Test set with human scores

**Editing (50):** F01 Shot Scale & Framing · F06 Rule of Thirds, Headroom & Lead Room · F07 Micro-Zoom / Ken Burns / Virtual Push-In · F11 A-Roll & B-Roll · F12 Room Tone · F16 Alpha-Channel & Matte Assets · F17 Stock Assets, Music Stems & SFX Packs · F19 Proxies & Render Cache · F20 Keyframes · F21 Easing / Speed & Value Graphs · F22 Anticipation, Overshoot & Follow-Through · F24 Anchor / Pivot Point · F30 Kinetic Typography · F33 Stagger / Cascade Offset · F36 Dynamic Captions & Subtitles · F37 Lower Thirds · F39 Glassmorphism / Backing Pills / Drop Shadows · F41 Split-Screen / Picture-in-Picture (PiP) / Frame Grids · F42 End Screens, Watermarks, CTA Cards & Badges · F43 Safe-Zone Overlay Guides · F44 Hard Cut · F45 J-Cut & L-Cut · F46 Punch-In / Jump-Cut Reframing · F51 Cross Dissolve / Luma Fade / Dip to Black or White · F54 Exposure, Lift / Gamma / Gain & Contrast Pivot · F60 Color Management & CST · F61 White Balance · F66 Video Scopes · F68 Blend Modes · F70 Mask Feathering & Edge Choke · F74 Micro Sound Effects · F76 Audio Ducking / Sidechain Compression · F77 EQ · F78 Compression & Limiting · F79 De-Esser, De-Reverb & Voice Isolation · F80 Micro-Fades & Crossfades · F81 Beat-Syncing & Reverb/Delay Tails · F82 Loudness Normalization · F83 Hook & Open Loops · F84 Pattern Interrupts · F85 Dead-Air Removal & Breath Trimming · F88 Resolution, Aspect Ratio & Frame Rate · F89 VFR → CFR (Constant Frame Rate) Fix · F90 Container, Codec & Bitrate · F92 Color Tags / Gamma Shift · F93 Keyframe / GOP Interval & Audio Specs · F94 Track Hygiene, Markers & Naming Conventions · F95 Progressive Cut Stages & Multi-Cam Sync · F96 Licensing, Credits, AI Labels & Metadata · F97 Final End-to-End QC Pass

### Phase 2: Next

**Harness (2):** H07 Whole-video shot assignment · H19 Style memory

**Editing (30):** F05 180° Shutter Rule & Motion Blur · F08 Handheld Micro-Jitter / Camera Shake · F09 Stabilization & Optical Flow · F13 Adjustment Layers · F14 Compound Clips / Pre-Comps / Nested Sequences · F15 Overlays · F18 LUTs (Look-Up Tables) & Presets/MOGRTs · F23 Directional / Shutter Motion Blur · F25 Parenting & Null Objects · F27 Rotoscoping / Object Masking · F29 Speed Ramping / Time Remapping · F31 Trim Paths / Stroke Reveal · F35 Animated Counters & Data Viz Builds · F38 Callouts, Bounding Boxes & Pointer Arrows · F40 Progress Bars & Chapter Indicators · F48 Whip-Pan / Swish & Directional Blur Transition · F52 Smash Cut & Cross-Cutting · F55 Power Windows / Tracked Relighting Masks · F56 Vignette · F57 Halation, Bloom & Mist Diffusion Simulation · F62 Shot Matching · F64 Skin Tone Alignment & Qualifiers · F65 Color Harmony & Split Toning · F67 Debanding / Dithering · F72 Spatial & Temporal Denoising · F73 Midtone Detail & Selective Sharpening · F75 Ambience Beds & Foley · F86 Eye Trace & Continuity · F87 Seamless Loop Engineering · F91 Chroma Subsampling (4:2:0 / 4:2:2 / 4:4:4) & Bit Depth

### Phase 3: Later

**Editing (17):** F02 Focal Length & Lens Compression · F03 Depth of Field (DoF) & Bokeh · F04 Rack Focus · F10 Lens Distortion, Chromatic Aberration & Rolling Shutter Fix · F26 Motion Tracking & Planar Tracking · F28 Parallax / 2.5D Z-Space Layering · F32 Shape Morphing / Vector Tweening · F34 Posterize Time · F47 Match Cut · F49 Mask Wipe / Invisible Object Pass-Through · F50 Morph Cut / Seamless Optical-Flow Cut · F53 3-Point Lighting Balance · F58 Volumetric Fog / Depth-Map Haze · F59 Deflicker / Flicker Removal · F63 Color Density (Subtractive) vs. Saturation · F69 Light Wrap · F71 Clean Plate, Object/Rig Removal & Screen Replacement

## Definition of done for one factor

A factor counts as supported only when every point that applies to it is true:

- [ ] The agent can find or measure it in the footage.
- [ ] The agent has a command for it, with limits and clear errors.
- [ ] It can be edited by hand and undone.
- [ ] The preview and the exported file match.
- [ ] The check in this file runs and has a pass mark.
- [ ] It works in 9:16 and 16:9.
- [ ] A person has judged it on at least one real video.
- [ ] Any code, model or asset it uses has a recorded licence.

## Sources

| Code | Source | Used for |
| --- | --- | --- |
| Your table | The 97-factor master reference you supplied | All of Part 2's descriptions and targets |
| Cassette | *Cassette-Editor: An Agent Harness for Editing Video the Way You Do*, [arXiv:2610.37690](https://arxiv.org/abs/2610.37690) | Safe edits, rule checks, error messages, shared history |
| VIVID | *VIVID: A Visual Harness for Agentic Video Editing*, [arXiv:2611.20688](https://arxiv.org/abs/2611.20688) | Looking on demand, memory, output review |
| Video Harness | *Video Harness: Evidence-Constrained Video Editing with Agentic Search*, [arXiv:2611.39366](https://arxiv.org/abs/2611.39366) | Story-first planning, whole-video shot choice |
| VE-Coder | *VE-Coder: Harnessing Coding Agents for Video Editing*, [arXiv:2612.36125](https://arxiv.org/abs/2612.36125) | Background reading; no factor relies on it alone |
| Kinewright | [Kinewright source code and docs](https://github.com/CanadaApollo6/Kinewright), GPL-3.0 | Editing methods, export checks, human scoring. Ideas only; copying its code brings in the GPL |
| Your pipeline, your vframes rules | `pipeline/README.md` and `CLAUDE.md` in the separate VW-Frames project | Approval gates, repeatable renders, reel export default |

The four papers are recent preprints, and their authors tested their own systems. Treat their numbers as good evidence, not as proof.
