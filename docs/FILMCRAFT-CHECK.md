# FilmCraft checked against all 121 factors

Checked 2026-12-23 against the FilmCraft source at commit `323d345` (2026-12-22). Factor IDs match [VIDEO-EDITING-FACTORS.md](VIDEO-EDITING-FACTORS.md).

**Result:** FilmCraft is a strong editing base but not an agentic platform. The editing tools are mostly there. The harness is mostly missing, and that is the part v-frames has to build.

| Group | Yes | Partial | No | Agent | Total |
| --- | --- | --- | --- | --- | --- |
| Editing factors | 48 | 36 | 9 | 4 | 97 |
| Harness factors | 4 | 9 | 11 | 0 | 24 |
| **All** | 52 | 45 | 20 | 4 | 121 |

The factors marked phase 1, needed for the first version:

| Group | Yes | Partial | No | Agent | Total |
| --- | --- | --- | --- | --- | --- |
| Editing, phase 1 | 32 | 14 | 2 | 2 | 50 |
| Harness, phase 1 | 4 | 9 | 9 | 0 | 22 |

## What the verdicts mean

| Verdict | Meaning |
| --- | --- |
| **Yes** | A working tool for the main job was found in the code. Small limits are listed |
| Partial | Only part of it exists, or it must be built by hand from other tools |
| **No** | No code was found for it |
| Agent | A creative choice, not an editor feature. The harness has to make it |

**How this was checked:** by reading the source code, FilmCraft's own docs and some of its open issues. FilmCraft was **not built or run**, so "Yes" means the code is there, not that it works well on real footage. A "No" can miss something stored under an unexpected name.

## The gaps that matter most for reels

1. **Speed ramps do not work (F29).** The Time Remapping setting can be saved and keyframed, but the renderer never reads it. Constant speed changes do work.
2. **No spoken-word highlight in captions (F36, F30).** Captions have one style per track, and there is no animation by word.
3. **The agent cannot listen (H02).** It can request frames and scope readings, but no tool returns sound.
4. **Edits are not all-or-nothing (H10, H11).** A batch can stop halfway, and nothing warns the agent that you changed the project.
5. **Nothing checks the finished file (F97, H15).**
6. **No subject cutout (F27).** Text behind a person is not possible without a hand-made mask.
7. **Beat times are hidden (F81).** FilmCraft works them out for music retiming but does not pass them on.
8. **No room-tone filling (F12), dithering (F67) or licence records (F96).**

## Known risks from its open issues

| Risk | Issue |
| --- | --- |
| Windows crash after two exports are started back to back | [4903](https://github.com/storytold/filmcraft/issues/4903) |
| Heavy preview lag on 4K 48 fps HEVC footage | [2058](https://github.com/storytold/filmcraft/issues/2058) |
| An export came out far below the requested bitrate (reported on a Mac, version 0.4.0) | [371](https://github.com/storytold/filmcraft/issues/371) |
| Time remapping does not work properly | [510](https://github.com/storytold/filmcraft/issues/510) |

FilmCraft calls itself alpha and estimates it is about 56% ready for real work.

## Editing factors

### Camera Angles & Settings

| ID | Factor | Verdict | What it has | What is missing or limited | Phase |
| --- | --- | --- | --- | --- | --- |
| F01 | Shot Scale & Framing | Partial | Crop, scale and position tools | No labels for shot size or angle | 1 |
| F02 | Focal Length & Lens Compression | **No** | None found | No lens reading or lens-based advice | 3 |
| F03 | Depth of Field (DoF) & Bokeh | Partial | `camera_blur`, `bokeh_blur` and `focus_blur` effects | No focus score; no subject cutout, so background blur needs a hand-made mask | 3 |
| F04 | Rack Focus | Partial | Blur can be keyframed | No focus detection | 3 |
| F05 | 180° Shutter Rule & Motion Blur | Partial | Motion blur in the Transform effect (`shutter_angle`) | No check for choppy footage | 2 |
| F06 | Rule of Thirds, Headroom & Lead Room | Partial | `auto_reframe` follows the busiest part of the picture; 9:16 and 4:5 targets | No face or eye detection, so it can follow the wrong thing | 1 |
| F07 | Micro-Zoom / Ken Burns / Virtual Push-In | **Yes** | Scale and position keyframes; `grow` and `shrink` with easing | Nothing found | 1 |
| F08 | Handheld Micro-Jitter / Camera Shake | **Yes** | `camera_shake` and `wiggle`, with a fixed seed | Nothing found | 2 |
| F09 | Stabilization & Optical Flow | **Yes** | `warp_stabilizer`; optical-flow slow motion | Stabiliser is 2D only | 2 |
| F10 | Lens Distortion, Chromatic Aberration & Rolling Shutter Fix | Partial | `lens_distortion` | No fringe removal, lens profiles or rolling-shutter repair | 3 |

### Materials & Assets

| ID | Factor | Verdict | What it has | What is missing or limited | Phase |
| --- | --- | --- | --- | --- | --- |
| F11 | A-Roll & B-Roll | Partial | Tracks, bins and transcript search | No matching of B-roll to spoken words | 1 |
| F12 | Room Tone | Partial | Room sound can be placed by hand | Cannot find room tone or fill gaps with it | 1 |
| F13 | Adjustment Layers | **Yes** | `file.newAdjustmentLayer` | Nothing found | 2 |
| F14 | Compound Clips / Pre-Comps / Nested Sequences | **Yes** | `clip.nest` | Nothing found | 2 |
| F15 | Overlays | Partial | `noise`, `light_leaks`, blend modes | No real film grain or halation; paper and dust need your own files | 2 |
| F16 | Alpha-Channel & Matte Assets | **Yes** | Transparent video and PNG import; `track_matte` | Nothing found | 1 |
| F17 | Stock Assets, Music Stems & SFX Packs | Partial | Media library; music retiming (`clip.remix`); built-in voiceover | No stem splitting, sound library or licence record | 1 |
| F18 | LUTs (Look-Up Tables) & Presets/MOGRTs | **Yes** | LUT import and export; `.fcgt` templates; presets | Cannot use Premiere `.mogrt` templates | 2 |
| F19 | Proxies & Render Cache | **Yes** | `media.createProxies`; exports ignore proxies | Nothing found | 1 |

### Motions & Keyframes

| ID | Factor | Verdict | What it has | What is missing or limited | Phase |
| --- | --- | --- | --- | --- | --- |
| F20 | Keyframes | **Yes** | Add, move and delete keyframes on effect settings | Nothing found | 1 |
| F21 | Easing / Speed & Value Graphs | **Yes** | Linear, hold, Bezier, ease in and out, adjustable strength | Curves always ease to a stop; no free custom curve | 1 |
| F22 | Anticipation, Overshoot & Follow-Through | Partial | Can be built with extra keyframes | No spring or overshoot preset for layers | 1 |
| F23 | Directional / Shutter Motion Blur | Partial | `directional_blur`; blur in the Transform effect and some transitions | Not in the normal Motion settings or text layers; runs on the CPU | 2 |
| F24 | Anchor / Pivot Point | **Yes** | Anchor point on clips and graphic layers | Nothing found | 1 |
| F25 | Parenting & Null Objects | Partial | Nesting; a graphic layer can be pinned to another | No parent layers or empty controllers | 2 |
| F26 | Motion Tracking & Planar Tracking | Partial | `masks.track` follows position, scale and rotation; `corner_pin` by hand | Tracking moves masks only, not text or graphics; no flat-surface tracking | 3 |
| F27 | Rotoscoping / Object Masking | **No** | None found | No subject cutout; "Object Mask" is an open request | 2 |
| F28 | Parallax / 2.5D Z-Space Layering | Partial | `basic_3d` and `rotate_3d` | No virtual camera or depth layers | 3 |
| F29 | Speed Ramping / Time Remapping | Partial | Constant speed change, reverse, freeze, optical flow | **Speed ramps do not work:** the setting is saved but the renderer never reads it (issue 510) | 2 |

### Animations

| ID | Factor | Verdict | What it has | What is missing or limited | Phase |
| --- | --- | --- | --- | --- | --- |
| F30 | Kinetic Typography | Partial | Text layers with keyframes; style per letter | No animation by word or letter | 1 |
| F31 | Trim Paths / Stroke Reveal | Partial | Old `write_on` brush effect | No simple line, arrow or underline drawing | 2 |
| F32 | Shape Morphing / Vector Tweening | **No** | None found | Shape points cannot be animated | 3 |
| F33 | Stagger / Cascade Offset | Partial | Each layer can be timed by hand | No stagger command | 1 |
| F34 | Posterize Time | **Yes** | `posterize_time` | Nothing found | 3 |
| F35 | Animated Counters & Data Viz Builds | Partial | Text can change at keyframes | No counter, chart or map tool | 2 |

### Graphics & Components

| ID | Factor | Verdict | What it has | What is missing or limited | Phase |
| --- | --- | --- | --- | --- | --- |
| F36 | Dynamic Captions & Subtitles | Partial | Speech to text, line splitting, burn-in, SRT, VTT and more | **No spoken-word highlight** (issue 4982); one style per caption track | 1 |
| F37 | Lower Thirds | **Yes** | Text, shapes and reusable templates | Nothing found | 1 |
| F38 | Callouts, Bounding Boxes & Pointer Arrows | **Yes** | Rectangles, ellipses, polygons, `magnify`, masked blur | No ready-made arrow; cannot follow a moving object | 2 |
| F39 | Glassmorphism / Backing Pills / Drop Shadows | **Yes** | Text background with rounded corners, shadow, masked blur | Nothing found | 1 |
| F40 | Progress Bars & Chapter Indicators | Partial | Chapter markers; a bar can be built from a shape | No automatic progress bar or counter | 2 |
| F41 | Split-Screen / Picture-in-Picture (PiP) / Frame Grids | **Yes** | Position, scale, crop and `rounded_crop` | No ready-made layouts found | 1 |
| F42 | End Screens, Watermarks, CTA Cards & Badges | **Yes** | Image and text layers for logos and badges | Nothing found | 1 |
| F43 | Safe-Zone Overlay Guides | Partial | General safe margins and guides | No Reels, Shorts or TikTok button zones | 1 |

### Transitions

| ID | Factor | Verdict | What it has | What is missing or limited | Phase |
| --- | --- | --- | --- | --- | --- |
| F44 | Hard Cut | **Yes** | `timeline.razor`, trim, ripple, roll, slip and slide | Nothing found | 1 |
| F45 | J-Cut & L-Cut | **Yes** | Picture and sound trim separately | Nothing found | 1 |
| F46 | Punch-In / Jump-Cut Reframing | **Yes** | Scale change at a cut | Nothing found | 1 |
| F47 | Match Cut | Partial | The cut itself can be made | Cannot search for shots with matching shape or colour | 3 |
| F48 | Whip-Pan / Swish & Directional Blur Transition | **Yes** | `whip` and directional blur transitions | Nothing found | 2 |
| F49 | Mask Wipe / Invisible Object Pass-Through | Partial | Wipes and tracked masks | No mask that follows the passing object by itself | 3 |
| F50 | Morph Cut / Seamless Optical-Flow Cut | Partial | `morph_cut` using optical flow | No face tracking; edges can look soft | 3 |
| F51 | Cross Dissolve / Luma Fade / Dip to Black or White | **Yes** | Cross dissolve, luma fade, dip to black, white or colour | Nothing found | 1 |
| F52 | Smash Cut & Cross-Cutting | **Yes** | Normal cutting tools | Nothing found | 2 |

### Light Adjusting & Atmosphere

| ID | Factor | Verdict | What it has | What is missing or limited | Phase |
| --- | --- | --- | --- | --- | --- |
| F53 | 3-Point Lighting Balance | Partial | `lighting_effects` | No real relighting of a face | 3 |
| F54 | Exposure, Lift / Gamma / Gain & Contrast Pivot | **Yes** | Full colour panel, wheels, curves, levels | No contrast pivot control | 1 |
| F55 | Power Windows / Tracked Relighting Masks | **Yes** | Colour effects accept masks that can be tracked | The mask must be drawn first; no face detection | 2 |
| F56 | Vignette | **Yes** | Vignette in the colour panel and as an effect | Nothing found | 2 |
| F57 | Halation, Bloom & Mist Diffusion Simulation | Partial | `wonder_glow`, `edge_glow` and other glows | No halation | 2 |
| F58 | Volumetric Fog / Depth-Map Haze | **No** | None found | No depth map or haze | 3 |
| F59 | Deflicker / Flicker Removal | **No** | None found | Only an old interlace flicker effect | 3 |

### Color Correction & Grading

| ID | Factor | Verdict | What it has | What is missing or limited | Phase |
| --- | --- | --- | --- | --- | --- |
| F60 | Color Management & CST | **Yes** | S-Log3, V-Log, Canon, ARRI, Apple, DJI and Fujifilm log | No DJI D-Log M | 1 |
| F61 | White Balance | **Yes** | Temperature and tint | No automatic white balance | 1 |
| F62 | Shot Matching | **Yes** | `lumetri.applyMatch`, with skin-tone protection | Nothing found | 2 |
| F63 | Color Density (Subtractive) vs. Saturation | Partial | Can be imitated with colour curves | No film-style density control | 3 |
| F64 | Skin Tone Alignment & Qualifiers | **Yes** | Select by hue, saturation and brightness, and show the selection | Nothing found | 2 |
| F65 | Color Harmony & Split Toning | **Yes** | Separate wheels for shadows, midtones and highlights | Nothing found | 2 |
| F66 | Video Scopes | **Yes** | `scopes.read` gives the agent the readings as numbers | Nothing found | 1 |
| F67 | Debanding / Dithering | **No** | None found | No dithering found in the export code | 2 |

### Compositing & Invisible Polish

| ID | Factor | Verdict | What it has | What is missing or limited | Phase |
| --- | --- | --- | --- | --- | --- |
| F68 | Blend Modes | **Yes** | More than 20 blend modes, mixed in linear light | Nothing found | 1 |
| F69 | Light Wrap | **No** | None found | No light wrap | 3 |
| F70 | Mask Feathering & Edge Choke | **Yes** | Mask feather and expansion; key choke | Nothing found | 1 |
| F71 | Clean Plate, Object/Rig Removal & Screen Replacement | Partial | `clone` and `corner_pin` | No automatic object removal | 3 |
| F72 | Spatial & Temporal Denoising | Partial | `vr_denoise` (single frame) and `median` | No noise reduction across frames | 2 |
| F73 | Midtone Detail & Selective Sharpening | **Yes** | `sharpen`, `unsharp_mask`, masks | No midtone-detail control | 2 |

### Audio & Sound Design

| ID | Factor | Verdict | What it has | What is missing or limited | Phase |
| --- | --- | --- | --- | --- | --- |
| F74 | Micro Sound Effects | Partial | Sounds can be placed exactly | No sound library, tags or automatic placement | 1 |
| F75 | Ambience Beds & Foley | Partial | Same as F74 | No looping background tool or sound matching | 2 |
| F76 | Audio Ducking / Sidechain Compression | **Yes** | `essentialSound.generateDucking` | Nothing found | 1 |
| F77 | EQ | **Yes** | Several equalisers and voice presets | Nothing found | 1 |
| F78 | Compression & Limiting | **Yes** | Compressor, multiband compressor, limiter | Nothing found | 1 |
| F79 | De-Esser, De-Reverb & Voice Isolation | Partial | DeEsser, DeReverb, DeNoise, DeHum, Enhance Speech | Built from standard filters; no AI voice isolation | 1 |
| F80 | Micro-Fades & Crossfades | **Yes** | Constant-power crossfades; can be applied to many cuts at once | Not added automatically at every cut | 1 |
| F81 | Beat-Syncing & Reverb/Delay Tails | Partial | Beat analysis exists inside music retiming | **Beat times are not given to the agent;** no snap to beat | 1 |
| F82 | Loudness Normalization | **Yes** | LUFS and true peak meters; export at -14 LUFS, -1 dBTP | No mono safety check | 1 |

### Pacing, Structure & Retention

| ID | Factor | Verdict | What it has | What is missing or limited | Phase |
| --- | --- | --- | --- | --- | --- |
| F83 | Hook & Open Loops | Agent | None found | Needs an agent to choose the hook | 1 |
| F84 | Pattern Interrupts | Agent | None found | Needs an agent to judge pacing | 1 |
| F85 | Dead-Air Removal & Breath Trimming | **Yes** | `transcript.removeFillers`, `transcript.removePauses` | Does not find false starts or repeated takes | 1 |
| F86 | Eye Trace & Continuity | Agent | None found | Needs an agent to look at both sides of a cut | 2 |
| F87 | Seamless Loop Engineering | Agent | None found | Needs an agent to compare the last and first frames | 2 |

### Rendering, Delivery & QC

| ID | Factor | Verdict | What it has | What is missing or limited | Phase |
| --- | --- | --- | --- | --- | --- |
| F88 | Resolution, Aspect Ratio & Frame Rate | **Yes** | Custom width, height and frame rate; fit and fill commands | Vertical presets stop at 1080 × 1920; set 2160 × 3840 yourself | 1 |
| F89 | VFR → CFR (Constant Frame Rate) Fix | **Yes** | Keeps each frame's real time from the file | Its docs say more real phone files still need testing | 1 |
| F90 | Container, Codec & Bitrate | **Yes** | H.264, ProRes, DNxHR and more; CBR, VBR, CRF | H.265 needs a hardware encoder; a bitrate-miss report is open (issue 371) | 1 |
| F91 | Chroma Subsampling (4:2:0 / 4:2:2 / 4:4:4) & Bit Depth | **Yes** | 10-bit H.264; 4:2:2 and 4:4:4 through ProRes | Nothing found | 2 |
| F92 | Color Tags / Gamma Shift | **Yes** | Colour tags written in MP4 and MOV | Nothing found | 1 |
| F93 | Keyframe / GOP Interval & Audio Specs | **Yes** | Keyframe every 2 seconds by default; 48 kHz, AAC 320 kbps presets | Nothing found | 1 |

### Workflow & Compliance

| ID | Factor | Verdict | What it has | What is missing or limited | Phase |
| --- | --- | --- | --- | --- | --- |
| F94 | Track Hygiene, Markers & Naming Conventions | **Yes** | Track names, labels, coloured markers, marker search | Nothing found | 1 |
| F95 | Progressive Cut Stages & Multi-Cam Sync | Partial | Multicam sync by sound, timecode or marker | No locked stages or approval steps | 1 |
| F96 | Licensing, Credits, AI Labels & Metadata | **No** | None found | No licence record, rights check or AI label | 1 |
| F97 | Final End-to-End QC Pass | **No** | None found | No scan of the finished file | 1 |

## Harness factors

### Understanding the footage

| ID | Factor | Verdict | What it has | What is missing or limited | Phase |
| --- | --- | --- | --- | --- | --- |
| H01 | Footage index | Partial | Transcript with speaker labels; shot-change detection | No descriptions, faces, sounds or beats to search | 1 |
| H02 | Look and listen on demand | Partial | The agent can request any timeline frame and scope readings | **The agent cannot listen;** no sound is returned | 1 |
| H03 | Evidence memory | **No** | None found | No saved findings | 1 |
| H04 | Source-to-timeline mapping | **Yes** | Transcript words stay linked to source time through edits | Nothing found | 1 |

### Planning

| ID | Factor | Verdict | What it has | What is missing or limited | Phase |
| --- | --- | --- | --- | --- | --- |
| H05 | Brief | **No** | None found | No brief | 1 |
| H06 | Story and shot plan | Partial | A script panel with takes and coverage | No story or shot plan made by an agent | 1 |
| H07 | Whole-video shot assignment | **No** | None found | No whole-video shot choice | 2 |

### Editing safely

| ID | Factor | Verdict | What it has | What is missing or limited | Phase |
| --- | --- | --- | --- | --- | --- |
| H08 | Structured project | **Yes** | One project document for window, command line and agent | Nothing found | 1 |
| H09 | Rich edit commands | **Yes** | Over 650 commands by its own count, with a filter | Nothing found | 1 |
| H10 | All-or-nothing edits | **No** | None found | A batch can finish some steps and fail others; each edit is its own undo step | 1 |
| H11 | Outdated edits refused | **No** | None found | No check that the project changed since the agent looked | 1 |
| H12 | Shared undo and history | Partial | Agent and person share one undo history | Does not show who made a change | 1 |

### Checking and fixing

| ID | Factor | Verdict | What it has | What is missing or limited | Phase |
| --- | --- | --- | --- | --- | --- |
| H13 | Rule checker | Partial | Commands reject wrong inputs | No rule check of the whole edit | 1 |
| H14 | Useful error messages | Partial | Errors name the problem | No suggested fixes | 1 |
| H15 | Finished-file check | **No** | None found | No check after export | 1 |
| H16 | Before-and-after review | **No** | None found | No before-and-after comparison | 1 |
| H17 | Fix loop with limits | **No** | None found | No agent loop, retries or budget | 1 |

### Running and trusting it

| ID | Factor | Verdict | What it has | What is missing or limited | Phase |
| --- | --- | --- | --- | --- | --- |
| H18 | Approval gates | **No** | None found | Agent access is off by default, but there is no storyboard or export approval | 1 |
| H19 | Style memory | **No** | None found | No style memory | 2 |
| H20 | Review screen | Partial | Player, timeline and panels | No chat, version compare, comments or approval | 1 |
| H21 | Long jobs | Partial | Background jobs with progress and cancel; project crash recovery | A stopped export cannot resume | 1 |
| H22 | Same input, same output | **Yes** | Effects use fixed seeds; reference-image tests | I have not rendered twice to confirm it | 1 |
| H23 | Safety and privacy | Partial | Private access token; the agent cannot turn itself on | Agents are not limited to chosen folders yet (issue 4289) | 1 |
| H24 | Test set with human scores | **No** | None found | Code tests only; no human scoring of edits | 1 |

## Work list for the first version

These are the phase 1 factors that FilmCraft does not fully cover.

**Missing harness parts:** H03 Evidence memory · H05 Brief · H10 All-or-nothing edits · H11 Outdated edits refused · H15 Finished-file check · H16 Before-and-after review · H17 Fix loop with limits · H18 Approval gates · H24 Test set with human scores

**Harness parts to finish:** H01 Footage index · H02 Look and listen on demand · H06 Story and shot plan · H12 Shared undo and history · H13 Rule checker · H14 Useful error messages · H20 Review screen · H21 Long jobs · H23 Safety and privacy

**Missing editing parts:** F96 Licensing, Credits, AI Labels & Metadata · F97 Final End-to-End QC Pass

**Editing parts to finish:** F01 Shot Scale & Framing · F06 Rule of Thirds, Headroom & Lead Room · F11 A-Roll & B-Roll · F12 Room Tone · F17 Stock Assets, Music Stems & SFX Packs · F22 Anticipation, Overshoot & Follow-Through · F30 Kinetic Typography · F33 Stagger / Cascade Offset · F36 Dynamic Captions & Subtitles · F43 Safe-Zone Overlay Guides · F74 Micro Sound Effects · F79 De-Esser, De-Reverb & Voice Isolation · F81 Beat-Syncing & Reverb/Delay Tails · F95 Progressive Cut Stages & Multi-Cam Sync

**Creative choices the agent must make:** F83 Hook & Open Loops · F84 Pattern Interrupts

Two later items are worth moving forward for reels: speed ramps (F29) and subject cutout (F27).

## Where to look in the code

| Area | Path in `reference/filmcraft` |
| --- | --- |
| All commands | `crates/engine/src/commands.rs` |
| Effect list | `crates/project/src/effect.rs`, `crates/project/src/effect/vfx.rs` |
| Transition list | `crates/project/src/vtransition.rs` |
| Audio effects | `crates/audio-dsp/src/effects.rs` |
| Transcript editing | `crates/engine/src/transcript.rs` |
| Captions | `crates/project/src/caption.rs`, `docs/captions.md` |
| Mask tracking | `crates/render/src/track.rs` |
| Export presets | `crates/export/src/presets.rs` |
| Agent server | `crates/automation/src/server.rs`, `docs/agents.md` |
| Its own list of gaps | `docs/gaps.md` |
