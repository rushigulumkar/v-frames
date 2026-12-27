# v-frames checked against all 121 factors

Checked 2026-12-25. Factor IDs match [VIDEO-EDITING-FACTORS.md](VIDEO-EDITING-FACTORS.md).

**How far to trust this:** a "Yes" means the feature is written and connected from the screen to the engine.

- **Tested by machine:** the server compiles and passes its own tests on Linux, Windows and macOS. On each of them a test also starts v-frames as a new user would, makes a project, adds a title and plays it in Chromium, Firefox and WebKit. On Linux a test also runs the whole way through the real server: chat, plan, approval, edits, refused edits, and three finished exports with their checks. It uses a drawn picture and made-up music, and stand-ins for the three AI tools and for two kinds of AI service: Claude's own format, and the one most other services share.
- **Tested by hand:** exports on one NVIDIA card, in Linux inside Windows; real chats with Claude Code and Antigravity; a made-up voice, turned into text and then into captions; the same voice through a pretend microphone into the chat box, in Chrome; a server that crashed during an export, and started again.
- **Tested on real footage:** the person, depth and voice techniques and following a face, on six seconds of a NASA interview at 720p, by looking at single frames; the voice cleaner against its maker's own program (nearly identical). Titles that follow something, on that interview and on people walking past a security camera; the light on a face; the check for choppy files, on files with and without the fault; lens details, on five photos from five cameras, against another reader. Splitting a song, against another build of the same model (nearly identical). Wipes behind people who walk past, smooth cuts between two takes of that interview, taking out a tripod and a table, and matching shots, on that footage and on sample videos of cars and people, by looking at single frames. Putting a picture on a flat surface was measured on 14 phone videos with corners marked by hand, for their first 3 seconds at 1280 pixels wide: usually 2 to 5 pixels off, and lost in one with fast, blurred movement. The film and repair effects ran only on drawn pictures with a known fault, where they had to remove most of it.
- **Not tested:** other filmed footage, a real chat with Codex or with any service that needs a key, speech to text on a recorded voice, OpenAI's Responses format, a graphics card in Windows, and most single effects. A person has not scored a finished video yet.
- The screens were checked in a browser against a small stand-in for the server.

| Group | Yes | Partial | No | AI’s job | Total |
| --- | --- | --- | --- | --- | --- |
| Editing factors | 91 | 2 | 0 | 4 | 97 |
| Harness factors | 20 | 4 | 0 | 0 | 24 |
| **All** | 111 | 6 | 0 | 4 | 121 |
| First version only: editing | 48 | 0 | 0 | 2 | 50 |
| First version only: harness | 18 | 4 | 0 | 0 | 22 |

| Word | Meaning |
| --- | --- |
| **Yes** | Written, and reachable from the web app or by the AI tool. Small limits are listed |
| Partial | Only part of it is there, or it takes several steps by hand |
| **No** | Not there. How to build it is given |
| AI’s job | A creative choice. v-frames gives the AI the information to make it |

"All commands" is the window at the top right of the editor. It lists every editing command that undo can take back. The AI tool can use the same ones.

## Left for the first version

- **Not there yet, editing:** none
- **Not there yet, harness:** none
- **To finish, editing:** none
- **To finish, harness:** H02 Look and listen on demand; H21 Long jobs; H22 Same input, same output; H24 Test set with human scores

## The connections between the web app and the server

The web app is on `localhost:3012` and passes `/api` calls to the Rust server on port 3013. Uploads go straight to the server, because Next.js cuts large ones off.

| What | Address | Screen |
| --- | --- | --- |
| Raw videos, images, reference videos and pictures, voiceovers, music, sound effects | `POST /api/materials/{video, image, reference, voiceover, music, sound}` | Materials |
| Use a file already on this PC | `POST /api/materials/{kind}/from-path` | Materials: Path |
| Delete a material, also from every video that uses it. Undo brings it back | `POST /api/items/{id}/delete` | Materials, Files |
| Picture, sound shape, beats and shots of a file | `GET /api/items/{id}/thumb`, `waveform`, `beats`, `shots` | Materials |
| What the camera wrote about its lens | `GET /api/items/{id}/lens` | Materials |
| Text to speech | `GET /api/voices`, `POST /api/voices/speak` | Voice |
| Free videos, pictures, music and sounds from Pexels, Pixabay and Openverse | `GET /api/library?kind=&words=`, `GET, POST /api/library/keys`, `POST /api/library/add` | Materials |
| Shots that look like the end of a clip | `GET /api/matches/{clip}` | Effects |
| Music, effects and ambience from words | `GET /api/sounds`, `POST /api/sounds/make` | Sounds |
| Speech to text | `GET` and `POST /api/transcript` | Captions, Words |
| Captions | `POST /api/captions` | Captions |
| Switch between the videos of a project, or open a group | `POST /api/video` | Top of the window |
| Edits, all-or-nothing | `POST /api/edit`, `/api/recipe` | Timeline, Clip, Graphics, Effects, All commands |
| Looks and titles kept under a name | `GET` and `POST /api/looks`, `/api/looks/delete` | Clip, Effects |
| Lock and unlock the picture | `POST /api/lock` | Timeline |
| Rename, delete and bring back projects; versions to go back to | `/api/projects/…` | Manage videos |
| Find a moment in the footage | `GET /api/footage?name=` | Materials: Find |
| New videos and shapes (9:16 and 16:9) | `POST /api/projects`; recipe `format` | Projects; shape menu |
| Picture and sound of the video | `GET /api/frame`, `/api/audio` | Player |
| Render on CPU or GPU | `GET /api/render-devices`, `POST /api/exports` | Export |
| The finished file and its check | `GET /api/exports`, `/api/exports/{job}/file`, `/api/exports/files`, `/api/exports/files/{name}` | Export |
| Brief, plan and approval, file sources | `/api/notes` | Chat, Assistant, Materials |
| Chat with an AI service or an AI tool | `/api/chat` | Chat, Assistant |
| Speak instead of type | `GET` and `POST /api/dictate` | Chat: the microphone button |
| Which AIs are ready, and keys, models and addresses for the services | `/api/agents`, `/api/agents/{service}`, `/api/agents/{service}/models` | AI settings |
| What v-frames learned about your taste | `/api/taste` | Chat: Your taste |
| Check of the whole edit | `GET /api/review` | Export |
| Your score for a finished video | `/api/scores` | Export |
| Colour graphs | `GET /api/scopes` | Player |
| Colour looks from .cube files | `/api/luts`; recipe `lut` | Effects |
| A light copy for smooth playback | `POST /api/items/{id}/proxy` | Materials |
| Any other AI tool | `http://127.0.0.1:3013/mcp` | The tool itself |

## CPU and GPU rendering

- **A graphics card that works is used by itself.** Without one, the CPU does everything. The person can always choose in Export.
- **What the card does** depends on the computer:

| Computer | Draws the pictures | Makes the H.264 or H.265 file |
| --- | --- | --- |
| Windows, NVIDIA, AMD or Intel | Card | Card |
| Mac | Card | Card |
| Linux, NVIDIA | Card | Card |
| Linux, AMD or Intel | Card | CPU, H.264 only |

- Only NVIDIA in Linux inside Windows has been tested. The rest is written, but nobody has run it on such a computer yet.
- NVIDIA cards keep the quality constant. The others get a data rate that suits the size and frame rate.
- If the card can't be used, or fails partway, the export runs on the CPU and the reason is shown.
- **Measured** on an RTX 5050 laptop card, in Linux inside Windows, with a 30-second video of moving text and shapes at 2160 × 3840 and 60 frames a second: 32 to 36 seconds in ten exports in a row, down from about 8 minutes. The card was 38 to 49% busy with drawing on average, and its file-making part 62 to 71%. What holds it back now is the CPU work for text and shapes that change in every frame, and Linux inside Windows handing the card one job at a time.
- The card's pictures were compared with the CPU's on 122 frames of that video: the largest difference was 6 of 255 levels. `server/engine` lists what was changed in the engine for this.

## Editing factors

### Camera Angles & Settings

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| F01 | Shot Scale & Framing | **Yes** | Clip panel: size, position, turn, fill frame. The AI looks at the shots and saves the size of each with `remember` | The AI judges the size; nothing measures it | 1 |
| F02 | Focal Length & Lens Compression | **Yes** | Materials: open a video or photo to see its camera, lens and what that lens does. The AI gets the same from `study_material` | Only files straight from a camera or phone still hold it. The rest is decided while filming | 3 |
| F03 | Depth of Field (DoF) & Bokeh | **Yes** | Effects tab, Person, depth, sound and clean-up: blur everything but the person (`blur_background`), or blur by distance (`focus`) | Finds people, not objects. Things of the same colour that touch the person can stay sharp | 3 |
| F04 | Rack Focus | **Yes** | Recipe `focus`, with a second place to move the focus to; `depth_focus` with keyframes | Distance is estimated from the picture. Footage that is already blurred stays blurred | 3 |
| F05 | 180° Shutter Rule & Motion Blur | **Yes** | The check before the export names choppy files and clips with too few pictures a second; Effects tab: Motion Blur | It can't tell a fast shutter from a slow one | 2 |
| F06 | Rule of Thirds, Headroom & Lead Room | **Yes** | Effects tab: Keep the face well placed (`follow_face`); the check warns about cut-off faces, no headroom and faces that sit low; safe area lines in the player | Sees faces, not products or animals. Room in front of a look is done by hand | 1 |
| F07 | Micro-Zoom / Ken Burns / Virtual Push-In | **Yes** | Effects tab: Slow push-in (`push_in`); Animate box in the Clip panel | Nothing known | 1 |
| F08 | Handheld Micro-Jitter / Camera Shake | **Yes** | Effects tab: Camera Shake, Wiggle | Nothing known | 2 |
| F09 | Stabilization & Optical Flow | **Yes** | Effects tab: Stabilizer | 2D only | 2 |
| F10 | Lens Distortion, Chromatic Aberration & Rolling Shutter Fix | **Yes** | Effects tab: Lens Distortion, Color Fringe Repair, Rolling Shutter Repair | No lens profiles: values are found by eye. Wobble from vibration stays | 3 |

### Materials & Assets

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| F11 | A-Roll & B-Roll | **Yes** | Videos kept apart from voiceovers; free tracks for B-roll; `find_footage` and the search in Materials find a shot for a word | Finds only what was looked at and noted, was spoken, or is in the file name | 1 |
| F12 | Room Tone | **Yes** | Effects tab: Fill gaps in speech with the sound of the room (`room_tone`) | Uses the quietest second it finds, so a recording that is never quiet has none | 1 |
| F13 | Adjustment Layers | **Yes** | Effects tab: Adjustment layer (`adjustment_layer`) | Nothing known | 2 |
| F14 | Compound Clips / Pre-Comps / Nested Sequences | **Yes** | Effects tab: Group (`group`); open it from the list of videos at the top | Nothing known | 2 |
| F15 | Overlays | **Yes** | Effects tab: Film Grain, Noise, Light Leaks; your own files with a blend mode | The grain doesn't copy one certain film stock | 2 |
| F16 | Alpha-Channel & Matte Assets | **Yes** | Materials: PNG and video with transparency; Track Matte effect | Nothing known | 1 |
| F17 | Stock Assets, Music Stems & SFX Packs | **Yes** | Materials: free videos, pictures, music and sounds from Pexels, Pixabay and Openverse, each with its source (`find_free_media` for the AI); Effects tab: split a song into drums, bass, melody and vocals (`split_music`); six built-in effects; Voice tab; Sounds tab: instrumental music, effects and ambience from words | Openverse allows few searches a day and has no videos. Many pictures are 960 pixels wide. Songs up to 20 minutes can be split | 1 |
| F18 | LUTs (Look-Up Tables) & Presets/MOGRTs | **Yes** | Effects tab: add a .cube file and apply it to clips (`lut`). Clip tab: keep a clip's effects or a whole title under a name; Effects tab: use it in any project (`look`, `saved_title`) | A saved title fits only videos of the same size. Template files from other programs (MOGRT) can't be opened | 2 |
| F19 | Proxies & Render Cache | **Yes** | Materials: Make playback lighter, for each video | You press it yourself; it doesn't start by itself for 4K | 1 |

### Motions & Keyframes

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| F20 | Keyframes | **Yes** | Clip panel: Animate box; any effect setting through the AI tool | No keyframe list on screen yet | 1 |
| F21 | Easing / Speed & Value Graphs | **Yes** | Clip panel: choose the movement beside the Animate box; the AI tool too | No curve to draw by hand | 1 |
| F22 | Anticipation, Overshoot & Follow-Through | **Yes** | Effects tab: Pop in, which passes 100% and settles (`pop_in`) | One strength only | 1 |
| F23 | Directional / Shutter Motion Blur | **Yes** | Effects tab: Motion Blur follows the clip's own movement, also on titles; Directional Blur and Transform | Movement inside the footage isn't seen. Added clip by clip | 2 |
| F24 | Anchor / Pivot Point | **Yes** | All commands and the AI tool: `effects.setParam` on the anchor point | No field in the Clip panel yet | 1 |
| F25 | Parenting & Null Objects | **Yes** | Effects tab: "One controller that moves the selected clips together", and Release (`controller`, `release_controller`); Group moves several clips as one | An animated layer inside one graphic can't be followed, only a whole clip | 2 |
| F26 | Motion Tracking & Planar Tracking | **Yes** | Effects tab: put a picture or video on a flat surface by marking its four corners, followed with its perspective (`on_surface`); a title follows what you click on (`follow_object`); All commands: track a mask | Fast, blurred movement can lose the surface, and it says at which second. What passes in front is covered. Hands and things that change their shape are lost | 3 |
| F27 | Rotoscoping / Object Masking | **Yes** | Effects tab, Person, depth, sound and clean-up: a new background (`remove_background`), text behind the person (`behind_person`) | People only; anything else needs a green screen or a mask. The first look takes about ten times the clip's length | 2 |
| F28 | Parallax / 2.5D Z-Space Layering | **Yes** | Effects tab, Person, depth, sound and clean-up: depth in a still picture (`parallax`); Basic 3D, Rotate 3D; layers with keyframes | No virtual camera. Above about 4% the edges of near things smear | 3 |
| F29 | Speed Ramping / Time Remapping | **Yes** | Effects tab: Speed ramp (`speed_ramp`), made of up to 10 small steps | Only for clips without linked sound; not perfectly smooth | 2 |

### Animations

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| F30 | Kinetic Typography | **Yes** | Captions tab: spoken word in colour, and each new group of words pops in | One kind of movement | 1 |
| F31 | Trim Paths / Stroke Reveal | **Yes** | Graphics tab: a line or arrow through points you click in the picture (`draw_line`); boxes, circles, arrows and underlines that draw themselves (`callout`). AI tool: shapes with shading that look drawn by hand (`sketch`), and photos drawn again with a pencil (`sketch_photo`) | Points are joined with straight pieces | 2 |
| F32 | Shape Morphing / Vector Tweening | **Yes** | Graphics tab: a box, circle, triangle or star turns into another (`morph`) | Not for letters, logos and imported drawings | 3 |
| F33 | Stagger / Cascade Offset | **Yes** | Effects tab: Pop in, one after another | Three frames apart in the web app; the AI tool can choose | 1 |
| F34 | Posterize Time | **Yes** | Effects tab: Posterize Time | Nothing known | 3 |
| F35 | Animated Counters & Data Viz Builds | **Yes** | Graphics tab: Counting number and Bar chart (`counter`, `bar_chart`) | No line charts or map routes | 2 |

### Graphics & Components

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| F36 | Dynamic Captions & Subtitles | **Yes** | Captions tab, or the AI with `speech_to_text` and `add_captions`: from speech, whole lines or word by word, burned in; SRT with the export | Word captions are many small clips, so changing a word later means making them again | 1 |
| F37 | Lower Thirds | **Yes** | Graphics tab: Name banner (`lower_third`), kept above the app buttons on vertical videos | One design; colour can be chosen | 1 |
| F38 | Callouts, Bounding Boxes & Pointer Arrows | **Yes** | Graphics tab: box, circle, underline, arrow or darkened surroundings (`callout`) | Stays in place; it doesn't follow a moving object | 2 |
| F39 | Glassmorphism / Backing Pills / Drop Shadows | **Yes** | Graphics tab: Glass card (`glass_card`); captions have a dark box | Nothing known | 1 |
| F40 | Progress Bars & Chapter Indicators | **Yes** | Graphics tab: Progress bar (`progress_bar`); timeline markers | No chapter titles | 2 |
| F41 | Split-Screen / Picture-in-Picture (PiP) / Frame Grids | **Yes** | Graphics tab: Split screen: stacked, side by side, grid of four or a small picture (`split_screen`) | Nothing known | 1 |
| F42 | End Screens, Watermarks, CTA Cards & Badges | **Yes** | Graphics tab: Watermark or logo, and End card (`watermark`, `end_card`) | Nothing known | 1 |
| F43 | Safe-Zone Overlay Guides | **Yes** | Player: Safe area, different for 9:16 and 16:9 | Approximate, not measured for each app | 1 |

### Transitions

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| F44 | Hard Cut | **Yes** | Timeline: Split, trim, move, delete, close gap | Nothing known | 1 |
| F45 | J-Cut & L-Cut | **Yes** | All commands and the AI tool: trim without the linked sound | No button yet | 1 |
| F46 | Punch-In / Jump-Cut Reframing | **Yes** | Effects tab: Punch-ins (`punch_ins`) | Nothing known | 1 |
| F47 | Match Cut | **Yes** | Effects tab: find shots that look like the end of a clip, by shape, colour and movement, and put one in with the size and place matched (`find_matches`, `match_cut`) | It compares pictures, not meaning, and says when nothing matches well. Tilt isn't corrected | 3 |
| F48 | Whip-Pan / Swish & Directional Blur Transition | **Yes** | Effects tab: Whip transitions | Nothing known | 2 |
| F49 | Mask Wipe / Invisible Object Pass-Through | **Yes** | Effects tab: something that crosses the picture pulls in the next shot, with a mask that follows its edge (`object_wipe`); wipes; masks through All commands | Needs a still camera, and something at least half as high as the picture | 3 |
| F50 | Morph Cut / Seamless Optical-Flow Cut | **Yes** | Effects tab: the cut moves to the nearest moment where both faces fit, then blends (`smooth_cut`); Morph Cut | Hands or a background that moved can show double for some frames, and it says so. Refused when the head jumps too far | 3 |
| F51 | Cross Dissolve / Luma Fade / Dip to Black or White | **Yes** | Effects tab: dissolves and dips | Nothing known | 1 |
| F52 | Smash Cut & Cross-Cutting | **Yes** | Timeline tools | Nothing known | 2 |

### Light Adjusting & Atmosphere

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| F53 | 3-Point Lighting Balance | Partial | Effects tab: Lighting Effects | Decided while filming | 3 |
| F54 | Exposure, Lift / Gamma / Gain & Contrast Pivot | **Yes** | Effects tab: Color Grading | No contrast pivot | 1 |
| F55 | Power Windows / Tracked Relighting Masks | **Yes** | Effects tab: a soft light on the face that moves with it (`light_face`); All commands: masks on colour effects, with tracking | No mask drawing in the player | 2 |
| F56 | Vignette | **Yes** | Effects tab: Color Grading, Vignette | Nothing known | 2 |
| F57 | Halation, Bloom & Mist Diffusion Simulation | **Yes** | Effects tab: Halation, glows | None | 2 |
| F58 | Volumetric Fog / Depth-Map Haze | **Yes** | Effects tab, Person, depth, sound and clean-up: haze that grows with distance (`haze`) | Distance is estimated. Cables and branches get a soft edge | 3 |
| F59 | Deflicker / Flicker Removal | **Yes** | Effects tab: Remove flicker (`deflicker`) for whole frames; Flicker Band Repair for bands that travel | Bands need a camera that is nearly still | 3 |

### Color Correction & Grading

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| F60 | Color Management & CST | **Yes** | Color Grading, with the engine's camera log conversions | No choice of camera on upload | 1 |
| F61 | White Balance | **Yes** | Effects tab: Color Grading, temperature and tint; the AI makes a white or grey spot neutral (`white_balance`) | No button or colour picker for it yet | 1 |
| F62 | Shot Matching | **Yes** | All commands and the AI tool: Apply Match; the AI can measure colours | No button yet | 2 |
| F63 | Color Density (Subtractive) vs. Saturation | **Yes** | Effects tab: Film Density, which protects skin; Color Grading curves | None | 3 |
| F64 | Skin Tone Alignment & Qualifiers | **Yes** | Color Grading, HSL settings | No colour picker in the player | 2 |
| F65 | Color Harmony & Split Toning | **Yes** | Color Grading, colour wheels | Shown as numbers, not wheels | 2 |
| F66 | Video Scopes | **Yes** | Player: Colour graphs, with the red, green and blue levels and a histogram; the AI tool `measure_colour`, for the whole picture or one area | The colour circle is measured but not drawn | 1 |
| F67 | Debanding / Dithering | **Yes** | Effects tab: Light grain (`smooth_gradients`) | Nothing known | 2 |

### Compositing & Invisible Polish

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| F68 | Blend Modes | **Yes** | All commands and the AI tool: blend mode in the opacity setting | No field in the Clip panel yet | 1 |
| F69 | Light Wrap | **Yes** | Added with a new background (`remove_background`); Effects tab: Light Wrap | Makes no contact shadow | 3 |
| F70 | Mask Feathering & Edge Choke | **Yes** | All commands: mask feather and expansion; key effects | Nothing known | 1 |
| F71 | Clean Plate, Object/Rig Removal & Screen Replacement | Partial | Effects tab: take out something small that stands still, by filling its place or from a moment without it, also with a moving camera (`remove_thing`); Clone, Corner Pin | Not for things that move or change shape. People who walk in front are covered by the patch, and it names the seconds. A new picture on a screen is placed with `on_surface` (F26), without its light and reflections | 3 |
| F72 | Spatial & Temporal Denoising | **Yes** | Effects tab: Noise Reduction Across Frames, and single-frame noise reduction | Noise stays where things move fast | 2 |
| F73 | Midtone Detail & Selective Sharpening | **Yes** | Effects tab: Sharpen, Unsharp Mask | Nothing known | 2 |

### Audio & Sound Design

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| F74 | Micro Sound Effects | **Yes** | Six sounds made by v-frames, in Effects and as recipe `sound_effect`, which puts the peak on the moment; effects from words in Sounds; your own files in Materials | The built-in sounds are plain. Sounds from words need a graphics card with 8 GB and take about a minute each | 1 |
| F75 | Ambience Beds & Foley | **Yes** | Clip panel: Repeat until the video ends (`loop_sound`), at the same level and with blended joins; room tone; the ambience of a place from words in Sounds | Made ambience has one channel, so it isn't wide. There is no library | 2 |
| F76 | Audio Ducking / Sidechain Compression | **Yes** | Effects tab: Lower the music under speech (`duck_music`) | Nothing known | 1 |
| F77 | EQ | **Yes** | Effects tab: equalisers; the AI reads rumble, warmth, clarity and air with `listen` | The reading has six wide bands, so a single ringing note is not named | 1 |
| F78 | Compression & Limiting | **Yes** | Effects tab: compressor, limiter | Nothing known | 1 |
| F79 | De-Esser, De-Reverb & Voice Isolation | **Yes** | Effects tab, Person, depth, sound and clean-up: keep only the voice (`clean_voice`); Clip panel: Reduce noise; De-esser and De-reverb effects | Can't tell two speakers apart, and takes out music as well | 1 |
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
| F88 | Resolution, Aspect Ratio & Frame Rate | **Yes** | New video: 9:16 for short and 16:9 for long, Full HD or 4K, 24 to 60 frames; change shape, or make a copy and switch between the two | Other shapes, such as 1:1 and 4:5, only through the AI tool | 1 |
| F89 | VFR → CFR (Constant Frame Rate) Fix | **Yes** | The engine keeps each frame's real time | Nothing known | 1 |
| F90 | Container, Codec & Bitrate | **Yes** | Export: H.264, H.265 or ProRes; constant quality or a chosen bitrate. H.265 is only offered when the graphics card can write it | In Linux, H.265 needs an NVIDIA card. Build: write files on AMD and Intel cards there (VA-API) | 1 |
| F91 | Chroma Subsampling (4:2:0 / 4:2:2 / 4:4:4) & Bit Depth | **Yes** | Export: ProRes keeps 10 bits and 4:2:2; H.264 is 8-bit 4:2:0 | No 4:4:4 | 2 |
| F92 | Color Tags / Gamma Shift | **Yes** | The engine writes the colour tags | The file check doesn't read them back | 1 |
| F93 | Keyframe / GOP Interval & Audio Specs | **Yes** | The engine's defaults: a keyframe every 2 seconds, AAC 320 kbps | Nothing known | 1 |

### Workflow & Compliance

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| F94 | Track Hygiene, Markers & Naming Conventions | **Yes** | One track for each kind of sound; markers; a colour for each kind of clip | Nothing known | 1 |
| F95 | Progressive Cut Stages & Multi-Cam Sync | **Yes** | Timeline: Lock picture refuses every later cut, yours and the AI's, and still allows titles, colour and sound. All commands: synchronise clips by sound, marker or timecode. Versions with names, to go back to | No live switching between camera angles | 1 |
| F96 | Licensing, Credits, AI Labels & Metadata | **Yes** | Materials: source, licence and made-with-AI note; the check before export names files without one. Export: cover picture, chapters from markers, credits for built-in voices | Titles and search words come from the AI in the chat | 1 |
| F97 | Final End-to-End QC Pass | **Yes** | Every export is checked: size, frame rate, length, black, frozen, silence, loudness | A person must still watch it. Doesn't compare captions with speech | 1 |

## Harness factors

### Understanding the footage

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| H01 | Footage index | **Yes** | `study_material`: size, shots, tempo, loud and quiet parts of each file, kept with the project; `find_footage` and the search in Materials | What a shot shows is known only after the AI has looked at it and saved a note | 1 |
| H02 | Look and listen on demand | Partial | AI tools `look`, `measure_colour` and `listen` | `listen` gives loudness numbers. The AI can't hear the sound | 1 |
| H03 | Evidence memory | **Yes** | `remember`, saved beside the project | Nothing known | 1 |
| H04 | Source-to-timeline mapping | **Yes** | The engine keeps words linked to the source | Nothing known | 1 |

### Planning

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| H05 | Brief | **Yes** | Brief beside the chat; the AI fills it in with `save_brief` from what the person says | Nothing known | 1 |
| H06 | Story and shot plan | **Yes** | AI tool `propose_plan`, shown shot by shot | Nothing known | 1 |
| H07 | Whole-video shot assignment | **Yes** | Each planned shot names its material and the second it begins; the plan shows the picture. The server finds repeated moments, holes and files that are too short, and later shows for each shot whether it is in the video (`propose_plan`, `check_plan`) | The AI makes the choice; the server only checks it | 2 |

### Editing safely

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| H08 | Structured project | **Yes** | One project; people and AI tools use the same edit path | Nothing known | 1 |
| H09 | Rich edit commands | **Yes** | `/api/edit`, `/api/recipe`, All commands; a written skill for each factor, and `god`, the operator that every AI starts with and that chooses the skills | Nothing known | 1 |
| H10 | All-or-nothing edits | **Yes** | An edit list is one undo step; if one part fails, nothing changes | Nothing known | 1 |
| H11 | Outdated edits refused | **Yes** | Each edit needs the current version; old ones are refused | Nothing known | 1 |
| H12 | Shared undo and history | **Yes** | Shared undo; AI edits are shown in the chat and marked on the timeline | Nothing known | 1 |

### Checking and fixing

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| H13 | Rule checker | **Yes** | `check_edit`, also shown before export: black gaps, flashes, no captions, weak opening, slow pace, text under app buttons, missing files and licences | Rules of thumb, not taste | 1 |
| H14 | Useful error messages | **Yes** | Errors name the failing edit, say nothing changed, and give the next step or the inputs the command takes; the skill for H14 covers each kind | Some texts from the engine are technical | 1 |
| H15 | Finished-file check | **Yes** | Runs by itself after each export | The AI only sees it when it next reads the project | 1 |
| H16 | Before-and-after review | **Yes** | AI tool `compare`: the same moment before and after its last edit | Pictures only, not movement or sound | 1 |
| H17 | Fix loop with limits | **Yes** | The AI is told to check and fix at most three times; each request stops after 150 tool uses, 45 minutes, or the number of tokens you set; you can stop it | The token limit works for services with a key, not for Claude Code, Codex and Antigravity | 1 |

### Running and trusting it

| ID | Factor | In v-frames? | Where | Missing, and how to build it | Phase |
| --- | --- | --- | --- | --- | --- |
| H18 | Approval gates | **Yes** | Edits wait for the plan's approval; only a person can export | A new project has no plan, so small edits can start without one | 1 |
| H19 | Style memory | **Yes** | Chat: Your taste, for every video; AI tool `learn_taste`; the skill `pioneer`. Notes what the person says, takes back, approves and exports, and measures the settings of each video | One taste for all videos, not one for each brand. It can't measure pace or feeling | 2 |
| H20 | Review screen | **Yes** | Player, timeline, words, chat and plan approval; "Comment here" at the playhead; versions to go back to, and Compare shows one next to the video as it is now, with a list of the differences | Compares only within the open project, and only the picture, not the sound | 1 |
| H21 | Long jobs | Partial | Jobs with progress and cancel; a failed GPU export restarts on the CPU; unsaved changes come back after a crash; exports stop before the disk is full | A stopped export starts from the beginning | 1 |
| H22 | Same input, same output | Partial | Choose the CPU in Export: its files are the same on every computer | GPU files differ slightly: see CPU and GPU rendering | 1 |
| H23 | Safety and privacy | **Yes** | Only this computer can connect; the AI has no file, web or export tools; no logins are stored | An AI tool you open yourself keeps its own tools | 1 |
| H24 | Test set with human scores | Partial | Export: score each video from 1 to 5 with a reason; the average is kept | You still have to score 10 to 20 real videos | 1 |
