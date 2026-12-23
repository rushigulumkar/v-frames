# v-frames checked against all 121 factors

Checked 2026-12-23. Factor IDs match [VIDEO-EDITING-FACTORS.md](VIDEO-EDITING-FACTORS.md). What the engine itself offers is in [FILMCRAFT-CHECK.md](FILMCRAFT-CHECK.md).

**How far to trust this:** the Rust server has been written but **never compiled or run**, because Rust isn't installed on this PC. A "Yes" means the code is written and connected from the screen to the engine. It doesn't mean it works on real footage. The web app was tested in a browser against a small stand-in for the server.

| Group | Yes | Partial | No | AI’s job | Total |
| --- | --- | --- | --- | --- | --- |
| Editing factors | 43 | 41 | 9 | 4 | 97 |
| Harness factors | 12 | 9 | 3 | 0 | 24 |
| **All** | 55 | 50 | 12 | 4 | 121 |
| First version only: editing | 30 | 17 | 1 | 2 | 50 |
| First version only: harness | 12 | 8 | 2 | 0 | 22 |

| Word | Meaning |
| --- | --- |
| **Yes** | Written, and reachable from the web app or by the AI tool. Small limits are listed |
| Partial | Only part of it is there, or it takes several steps by hand |
| **No** | Not there. How to build it is given |
| AI’s job | A creative choice. v-frames gives the AI the information to make it |

"All commands" is the window at the top right of the editor. It lists every FilmCraft editing command that undo can take back. The AI tool can use the same ones.

## Left for the first version

- **Not there yet, editing:** F12 Room Tone
- **Not there yet, harness:** H16 Before-and-after review; H24 Test set with human scores
- **To finish, editing:** F01 Shot Scale & Framing; F06 Rule of Thirds, Headroom & Lead Room; F11 A-Roll & B-Roll; F17 Stock Assets, Music Stems & SFX Packs; F19 Proxies & Render Cache; F21 Easing / Speed & Value Graphs; F30 Kinetic Typography; F37 Lower Thirds; F39 Glassmorphism / Backing Pills / Drop Shadows; F41 Split-Screen / Picture-in-Picture (PiP) / Frame Grids; F42 End Screens, Watermarks, CTA Cards & Badges; F66 Video Scopes; F74 Micro Sound Effects; F79 De-Esser, De-Reverb & Voice Isolation; F90 Container, Codec & Bitrate; F95 Progressive Cut Stages & Multi-Cam Sync; F96 Licensing, Credits, AI Labels & Metadata
- **To finish, harness:** H01 Footage index; H02 Look and listen on demand; H13 Rule checker; H14 Useful error messages; H17 Fix loop with limits; H20 Review screen; H21 Long jobs; H22 Same input, same output

## The connections between the web app and the server

The web app is on `localhost:3012` and passes `/api` calls to the Rust server on port 3013. Uploads go straight to the server, because Next.js cuts large ones off.

| What | Address | Screen |
| --- | --- | --- |
| Raw videos, images, reference videos, voiceovers, music, sound effects | `POST /api/materials/{video, image, reference, voiceover, music, sound}` | Materials |
| Use a file already on this PC | `POST /api/materials/{kind}/from-path` | Materials: Path |
| Picture, sound shape, beats and shots of a file | `GET /api/items/{id}/thumb`, `waveform`, `beats`, `shots` | Materials |
| Text to speech | `GET /api/voices`, `POST /api/voices/speak` | Voice |
| Speech to text | `GET` and `POST /api/transcript` | Captions, Words |
| Captions | `POST /api/captions` | Captions |
| Edits, all-or-nothing | `POST /api/edit`, `/api/recipe` | Timeline, Clip, Effects, All commands |
| New videos and shapes (9:16 and 16:9) | `POST /api/projects`; recipe `format` | Projects; shape menu |
| Picture and sound of the video | `GET /api/frame`, `/api/audio` | Player |
| Render on CPU or GPU | `GET /api/render-devices`, `POST /api/exports` | Export |
| The finished file and its check | `GET /api/exports`, `/api/exports/{job}/file` | Export |
| Brief, plan and approval, file sources | `/api/notes` | Assistant, Materials |
| Chat with Claude Code | `/api/chat`, `/api/agents` | Assistant |
| Any other AI tool | `http://127.0.0.1:3013/mcp` | The tool itself |

## CPU and GPU rendering

- **CPU** is always the default.
- **GPU** can be chosen only when the server finds a graphics card it can use. The card draws the pictures, and an NVIDIA card also makes the H.264 file. FilmCraft uses the CPU for anything the card can't do.
- If the GPU can't be used, or fails partway, the export runs on the CPU and the reason is shown.
- FilmCraft's docs report 2.4 to 3.2 times faster exports for videos with many effects, and no gain for a single plain clip. This has not been measured here.

## Editing factors

### Camera Angles & Settings

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| F01 | Shot Scale & Framing | Partial | Clip panel: size, position, turn, fill frame. The AI can look at frames | No shot-size label. Build: ask the AI tool to label each shot while indexing and save it with `remember` | 1 |
| F02 | Focal Length & Lens Compression | **No** | Not there yet | Decided while filming. Build: read the lens from the file's metadata and show it under Materials | 3 |
| F03 | Depth of Field (DoF) & Bokeh | Partial | Effects tab: camera, bokeh and focus blur; masks through All commands | Needs the person cutout (F27) for a real blurred background | 3 |
| F04 | Rack Focus | Partial | Blur settings can be animated through the AI tool or All commands | No focus detection. Build: a sharpness reading for each frame | 3 |
| F05 | 180° Shutter Rule & Motion Blur | Partial | Effects tab: Transform, with its shutter angle | No check for choppy footage | 2 |
| F06 | Rule of Thirds, Headroom & Lead Room | Partial | Effects tab: Auto Reframe; safe area lines in the player | No face detection. Build: a face model in Rust that gives Auto Reframe its target | 1 |
| F07 | Micro-Zoom / Ken Burns / Virtual Push-In | **Yes** | Effects tab: Slow push-in (`push_in`); Animate box in the Clip panel | Nothing known | 1 |
| F08 | Handheld Micro-Jitter / Camera Shake | **Yes** | Effects tab: Camera Shake, Wiggle | Nothing known | 2 |
| F09 | Stabilization & Optical Flow | **Yes** | Effects tab: Warp Stabilizer | 2D only | 2 |
| F10 | Lens Distortion, Chromatic Aberration & Rolling Shutter Fix | Partial | Effects tab: Lens Distortion | No fringe removal or rolling-shutter repair. Build: two new picture effects | 3 |

### Materials & Assets

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| F11 | A-Roll & B-Roll | Partial | Videos kept apart from voiceovers; free tracks for B-roll; the AI reads the words and looks at the footage | No automatic matching of B-roll to words. Build: the footage index (H01) | 1 |
| F12 | Room Tone | **No** | Not there yet | Build: find a quiet stretch in the clip and lay it under gaps on its own track | 1 |
| F13 | Adjustment Layers | **Yes** | Effects tab: Adjustment layer (`adjustment_layer`) | Nothing known | 2 |
| F14 | Compound Clips / Pre-Comps / Nested Sequences | **Yes** | Effects tab: Group (`group`) | A group can't yet be opened for editing in the web app | 2 |
| F15 | Overlays | Partial | Effects tab: Noise, Light Leaks; your own files with a blend mode | No real film grain | 2 |
| F16 | Alpha-Channel & Matte Assets | **Yes** | Materials: PNG and video with transparency; Track Matte effect | Nothing known | 1 |
| F17 | Stock Assets, Music Stems & SFX Packs | Partial | Materials: music and sound effects; Voice tab | No stem splitting or sound library. Build: a stem model as a separate program, like the voice tool | 1 |
| F18 | LUTs (Look-Up Tables) & Presets/MOGRTs | Partial | All commands: Set Input LUT, by file path | No LUT upload or saved presets. Build: a LUT material kind and a preset list | 2 |
| F19 | Proxies & Render Cache | Partial | Previews are drawn small, and only two at a time | FilmCraft's proxies are not connected. Build: call `media.createProxies` after an upload of 4K footage | 1 |

### Motions & Keyframes

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| F20 | Keyframes | **Yes** | Clip panel: Animate box; any effect setting through the AI tool | No keyframe list on screen yet | 1 |
| F21 | Easing / Speed & Value Graphs | Partial | The AI tool and All commands can choose linear, hold, ease in or ease out | The Clip panel always eases out. Build: an easing choice beside the Animate box | 1 |
| F22 | Anticipation, Overshoot & Follow-Through | **Yes** | Effects tab: Pop in, which passes 100% and settles (`pop_in`) | One strength only | 1 |
| F23 | Directional / Shutter Motion Blur | Partial | Effects tab: Directional Blur and Transform | Not automatic on fast text | 2 |
| F24 | Anchor / Pivot Point | **Yes** | All commands and the AI tool: `effects.setParam` on the anchor point | No field in the Clip panel yet | 1 |
| F25 | Parenting & Null Objects | Partial | Effects tab: Group moves several clips together | No invisible controller layer | 2 |
| F26 | Motion Tracking & Planar Tracking | Partial | All commands: track a mask; Corner Pin effect | Text can't follow an object. Build: copy the tracked mask's path to a text clip's position | 3 |
| F27 | Rotoscoping / Object Masking | **No** | Not there yet | Build: a person-cutout model such as BiRefNet, saved as a matte video and used with Track Matte | 2 |
| F28 | Parallax / 2.5D Z-Space Layering | Partial | Effects tab: Basic 3D, Rotate 3D | No camera or depth layers | 3 |
| F29 | Speed Ramping / Time Remapping | **Yes** | Effects tab: Speed ramp (`speed_ramp`), made of up to 10 small steps | Only for clips without linked sound; not perfectly smooth | 2 |

### Animations

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| F30 | Kinetic Typography | Partial | Captions tab: spoken word in colour; Pop in for text clips | No word-by-word movement. Build: add pop keyframes to each word's clip | 1 |
| F31 | Trim Paths / Stroke Reveal | Partial | Effects tab: Write-on | No simple line or arrow drawing. Build: a shape with an animated crop | 2 |
| F32 | Shape Morphing / Vector Tweening | **No** | Not there yet | Needs a new shape layer in the engine | 3 |
| F33 | Stagger / Cascade Offset | **Yes** | Effects tab: Pop in, one after another | Three frames apart in the web app; the AI tool can choose | 1 |
| F34 | Posterize Time | **Yes** | Effects tab: Posterize Time | Nothing known | 3 |
| F35 | Animated Counters & Data Viz Builds | **No** | Not there yet | Build: a recipe that makes one text clip for each step of a number, then charts | 2 |

### Graphics & Components

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| F36 | Dynamic Captions & Subtitles | **Yes** | Captions tab: from speech, whole lines or word by word, burned in; SRT with the export | Word captions are many small clips, so changing a word later means making them again | 1 |
| F37 | Lower Thirds | Partial | Timeline: Add text; All commands for shapes | No ready-made lower third. Build: a recipe with name, role and box | 1 |
| F38 | Callouts, Bounding Boxes & Pointer Arrows | Partial | All commands: rectangles, ellipses, masks; Magnify effect | No ready-made arrow or box | 2 |
| F39 | Glassmorphism / Backing Pills / Drop Shadows | Partial | Whole-line captions have a dark box; Drop Shadow effect | No one-click glass card | 1 |
| F40 | Progress Bars & Chapter Indicators | Partial | Timeline: markers with the M key | No progress bar. Build: a rectangle whose width is animated over the video | 2 |
| F41 | Split-Screen / Picture-in-Picture (PiP) / Frame Grids | Partial | Clip panel: size and position on several tracks | No ready-made layouts. Build: a split-screen recipe | 1 |
| F42 | End Screens, Watermarks, CTA Cards & Badges | Partial | Materials: a logo image; Timeline: Add text | No end-card recipe | 1 |
| F43 | Safe-Zone Overlay Guides | **Yes** | Player: Safe area, different for 9:16 and 16:9 | Approximate, not measured for each app | 1 |

### Transitions

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| F44 | Hard Cut | **Yes** | Timeline: Split, trim, move, delete, close gap | Nothing known | 1 |
| F45 | J-Cut & L-Cut | **Yes** | All commands and the AI tool: trim without the linked sound | No button yet | 1 |
| F46 | Punch-In / Jump-Cut Reframing | **Yes** | Effects tab: Punch-ins (`punch_ins`) | Nothing known | 1 |
| F47 | Match Cut | Partial | The AI can look at both shots and cut | No search for similar shapes | 3 |
| F48 | Whip-Pan / Swish & Directional Blur Transition | **Yes** | Effects tab: Whip transitions | Nothing known | 2 |
| F49 | Mask Wipe / Invisible Object Pass-Through | Partial | Effects tab: wipes; masks through All commands | The mask doesn't follow the object by itself | 3 |
| F50 | Morph Cut / Seamless Optical-Flow Cut | Partial | Effects tab: Morph Cut | No face tracking, so edges can look soft | 3 |
| F51 | Cross Dissolve / Luma Fade / Dip to Black or White | **Yes** | Effects tab: dissolves and dips | Nothing known | 1 |
| F52 | Smash Cut & Cross-Cutting | **Yes** | Timeline tools | Nothing known | 2 |

### Light Adjusting & Atmosphere

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| F53 | 3-Point Lighting Balance | Partial | Effects tab: Lighting Effects | Decided while filming | 3 |
| F54 | Exposure, Lift / Gamma / Gain & Contrast Pivot | **Yes** | Effects tab: Lumetri Color | No contrast pivot | 1 |
| F55 | Power Windows / Tracked Relighting Masks | Partial | All commands: masks on colour effects, with tracking | No face detection, and no mask drawing in the player | 2 |
| F56 | Vignette | **Yes** | Effects tab: Lumetri Color, Vignette | Nothing known | 2 |
| F57 | Halation, Bloom & Mist Diffusion Simulation | Partial | Effects tab: glows | No halation | 2 |
| F58 | Volumetric Fog / Depth-Map Haze | **No** | Not there yet | Build: a depth model, then a haze effect that uses it | 3 |
| F59 | Deflicker / Flicker Removal | **No** | Not there yet | Build: even out brightness across neighbouring frames before the edit | 3 |

### Color Correction & Grading

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| F60 | Color Management & CST | **Yes** | Lumetri Color, with FilmCraft's camera log conversions | No choice of camera on upload | 1 |
| F61 | White Balance | **Yes** | Effects tab: Lumetri Color, temperature and tint | No automatic white balance | 1 |
| F62 | Shot Matching | **Yes** | All commands and the AI tool: Apply Match; the AI can measure colours | No button yet | 2 |
| F63 | Color Density (Subtractive) vs. Saturation | Partial | Lumetri curves | No film-density control | 3 |
| F64 | Skin Tone Alignment & Qualifiers | **Yes** | Lumetri Color, HSL settings | No colour picker in the player | 2 |
| F65 | Color Harmony & Split Toning | **Yes** | Lumetri Color, colour wheels | Shown as numbers, not wheels | 2 |
| F66 | Video Scopes | Partial | The AI tool `measure_colour` gets exact readings | No scope graphs for a person. Build: a scopes route and a panel beside the player | 1 |
| F67 | Debanding / Dithering | **No** | Not there yet | Build: a tiny noise effect before the 8-bit file is made | 2 |

### Compositing & Invisible Polish

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| F68 | Blend Modes | **Yes** | All commands and the AI tool: blend mode in the opacity setting | No field in the Clip panel yet | 1 |
| F69 | Light Wrap | **No** | Not there yet | Needs the person cutout first, then a new effect | 3 |
| F70 | Mask Feathering & Edge Choke | **Yes** | All commands: mask feather and expansion; key effects | Nothing known | 1 |
| F71 | Clean Plate, Object/Rig Removal & Screen Replacement | Partial | Effects tab: Clone, Corner Pin | No automatic removal | 3 |
| F72 | Spatial & Temporal Denoising | Partial | Effects tab: single-frame noise reduction | No noise reduction across frames | 2 |
| F73 | Midtone Detail & Selective Sharpening | **Yes** | Effects tab: Sharpen, Unsharp Mask | Nothing known | 2 |

### Audio & Sound Design

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| F74 | Micro Sound Effects | Partial | Materials: Sound effects, added at the playhead | No library or automatic placement | 1 |
| F75 | Ambience Beds & Foley | Partial | Materials: Sound effects; Clip panel: Background | No looping | 2 |
| F76 | Audio Ducking / Sidechain Compression | **Yes** | Effects tab: Lower the music under speech (`duck_music`) | Nothing known | 1 |
| F77 | EQ | **Yes** | Effects tab: equalisers | Nothing known | 1 |
| F78 | Compression & Limiting | **Yes** | Effects tab: compressor, limiter | Nothing known | 1 |
| F79 | De-Esser, De-Reverb & Voice Isolation | Partial | Clip panel: Reduce noise; De-esser and De-reverb effects | No AI voice isolation | 1 |
| F80 | Micro-Fades & Crossfades | **Yes** | Effects tab: Tiny fades on every sound cut (`smooth_sound_cuts`) | Nothing known | 1 |
| F81 | Beat-Syncing & Reverb/Delay Tails | **Yes** | Materials: beat times; Effects tab: Cut to the beat (`cut_to_beat`) | No help with ending tails | 1 |
| F82 | Loudness Normalization | **Yes** | Export: -14 LUFS; the file check measures loudness, peaks and one-speaker sound | Its peak reading is the highest sample, not true peak | 1 |

### Pacing, Structure & Retention

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| F83 | Hook & Open Loops | AI’s job | Brief, plan and approval in the Assistant tab | Nothing known | 1 |
| F84 | Pattern Interrupts | AI’s job | The AI can read shot times and look at frames | Nothing known | 1 |
| F85 | Dead-Air Removal & Breath Trimming | **Yes** | Words tab: remove pauses and filler words, cut chosen words | No finder for repeated takes | 1 |
| F86 | Eye Trace & Continuity | AI’s job | The AI can look at both sides of a cut | Nothing known | 2 |
| F87 | Seamless Loop Engineering | AI’s job | The AI can compare the first and last frames | Nothing known | 2 |

### Rendering, Delivery & QC

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| F88 | Resolution, Aspect Ratio & Frame Rate | **Yes** | New video: 9:16 for short and 16:9 for long, Full HD or 4K, 24 to 60 frames; change shape or make a copy in the other shape | Other shapes, such as 1:1 and 4:5, only through the AI tool | 1 |
| F89 | VFR → CFR (Constant Frame Rate) Fix | **Yes** | FilmCraft keeps each frame's real time | Nothing known | 1 |
| F90 | Container, Codec & Bitrate | Partial | Export: H.264 MP4, constant quality, on the CPU or GPU | No choice of format or bitrate. Build: add ProRes and H.265 to the export route | 1 |
| F91 | Chroma Subsampling (4:2:0 / 4:2:2 / 4:4:4) & Bit Depth | Partial | 8-bit 4:2:0 export | 10-bit and ProRes exist in FilmCraft but are not connected | 2 |
| F92 | Color Tags / Gamma Shift | **Yes** | FilmCraft writes the colour tags | The file check doesn't read them back | 1 |
| F93 | Keyframe / GOP Interval & Audio Specs | **Yes** | FilmCraft's defaults: a keyframe every 2 seconds, AAC 320 kbps | Nothing known | 1 |

### Workflow & Compliance

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| F94 | Track Hygiene, Markers & Naming Conventions | **Yes** | One track for each kind of sound; markers; a colour for each kind of clip | Nothing known | 1 |
| F95 | Progressive Cut Stages & Multi-Cam Sync | Partial | All commands: synchronise clips by sound, marker or timecode | No locked stages | 1 |
| F96 | Licensing, Credits, AI Labels & Metadata | Partial | Materials: source, licence and made-with-AI note for each file | No warning before export when a licence is missing. Build: read these notes in the export check | 1 |
| F97 | Final End-to-End QC Pass | **Yes** | Every export is checked: size, frame rate, length, black, frozen, silence, loudness | A person must still watch it. Doesn't compare captions with speech | 1 |

## Harness factors

### Understanding the footage

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| H01 | Footage index | Partial | `shots`, transcript and beats for each file; saved findings | No searchable index. Build: run them all once after upload and save descriptions | 1 |
| H02 | Look and listen on demand | Partial | AI tools `look`, `measure_colour` and `listen` | `listen` gives loudness numbers. The AI can't hear the sound | 1 |
| H03 | Evidence memory | **Yes** | `remember`, saved beside the project | Nothing known | 1 |
| H04 | Source-to-timeline mapping | **Yes** | FilmCraft keeps words linked to the source | Nothing known | 1 |

### Planning

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| H05 | Brief | **Yes** | Assistant tab: Brief; `/api/notes/brief` | Nothing known | 1 |
| H06 | Story and shot plan | **Yes** | AI tool `propose_plan`, shown shot by shot | Nothing known | 1 |
| H07 | Whole-video shot assignment | Partial | The plan covers the whole video | Shots aren't linked to exact clips yet | 2 |

### Editing safely

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| H08 | Structured project | **Yes** | One project; people and AI tools use the same edit path | Nothing known | 1 |
| H09 | Rich edit commands | **Yes** | `/api/edit`, `/api/recipe`, All commands | Nothing known | 1 |
| H10 | All-or-nothing edits | **Yes** | An edit list is one undo step; if one part fails, nothing changes | Nothing known | 1 |
| H11 | Outdated edits refused | **Yes** | Each edit needs the current version; old ones are refused | Nothing known | 1 |
| H12 | Shared undo and history | **Yes** | Shared undo; AI edits are shown in the chat and marked on the timeline | Nothing known | 1 |

### Checking and fixing

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| H13 | Rule checker | Partial | Limits on inputs; reference videos can't be used | No rules for the whole edit, such as text outside the safe area | 1 |
| H14 | Useful error messages | Partial | Errors name the failing edit and say nothing changed | Few suggest a fix | 1 |
| H15 | Finished-file check | **Yes** | Runs by itself after each export | The AI only sees it when it next reads the project | 1 |
| H16 | Before-and-after review | **No** | Not there yet | Build: draw the same moment before and after an edit and show both | 1 |
| H17 | Fix loop with limits | Partial | The AI is told to check and fix its work; you can stop it | No limit on tries, time or cost. Build: count edits and turns for each request | 1 |

### Running and trusting it

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| H18 | Approval gates | **Yes** | Edits wait for the plan's approval; only a person can export | A new project has no plan, so small edits can start without one | 1 |
| H19 | Style memory | **No** | Not there yet | Build: a style file for each kind of video, read with the brief | 2 |
| H20 | Review screen | Partial | Player, timeline, words, chat and plan approval | No comments or version compare | 1 |
| H21 | Long jobs | Partial | Jobs with progress and cancel; a failed GPU export restarts on the CPU; recovery copies | A stopped export starts from the beginning | 1 |
| H22 | Same input, same output | Partial | The CPU is the default | GPU files can differ slightly. Not measured | 1 |
| H23 | Safety and privacy | **Yes** | Only this computer can connect; the AI has no file, web or export tools; no logins are stored | An AI tool you open yourself keeps its own tools | 1 |
| H24 | Test set with human scores | **No** | Not there yet | Build: 10 to 20 of your real requests, each scored by you | 1 |
