# How v-frames makes a video, stage by stage

What happens between your first message and the finished file: which code does it, what goes in, what comes out, and at which address.

## The whole way in one picture

```
you, in the browser (localhost:3012)
  │  messages, files, clicks
  ▼
web app (Next.js) ──/api──► Rust server (127.0.0.1:3013) ◄──/mcp── the AI
                               │
      0 project ─► 1 materials ─► 2 study ─► 3 brief and plan ─► you approve
                                                                      │
      8 export ◄─ 7 check ◄─ 6 look and listen ◄─ 5 sound, words, graphics, colour ◄─ 4 rough edit
          │                         │
          ▼                         └──► found a fault: back to 4 or 5
      9 the finished file is checked ─► 10 your score and taste, used for the next video
```

**One project, two ways in.** You and the AI change the same project through the same engine. The AI has 29 tools and nothing else: no files, no terminal, and of the web only a search in the free libraries Pexels, Pixabay and Openverse.

**Rules that hold in every stage**

| Rule | What it means |
| --- | --- |
| All or nothing | Up to 200 changes go in one list. If one fails, none happen |
| One undo step | Each list, recipe or caption run is taken back with one undo |
| Version check | Every edit names the version it was made for. If the project changed since, the answer is `409 stale` and nothing is touched |
| Time | One second is 254,016,000,000 ticks, so every frame rate lands exactly on a frame. Fields called `seconds` or `start` are in seconds |
| Only this computer | The server listens on 127.0.0.1 and refuses requests from any other website |

**Errors** always look like `{"error": "what happened, in words", "code": "…"}`:

| Code | HTTP | Meaning |
| --- | --- | --- |
| `bad_request` | 400 | The input is wrong |
| `forbidden` | 403 | The request came from another website |
| `not_found` | 404 | No such project, file or item |
| `busy` | 409 | Something of this kind is already running |
| `stale` | 409 | The project changed. Read it again |
| `refused` | 422 | The engine can't do this edit |
| `full` | 507 | The disk has too little room |
| `internal` | 500 | A fault in v-frames or a program it uses |

## 0. Project

**How it works.** A project is a file in `data/projects`. The server keeps it open in memory, saves it two seconds after the last change, and keeps recovery copies in `data/recovery`. It opens the last project again when it starts, with the changes that a crash left unsaved. It also keeps versions to go back to; those you name are never cleared away. A deleted project goes to `data/deleted` and can come back.

| Address | In | Out |
| --- | --- | --- |
| `GET /api/projects` | – | Names, newest first |
| `POST /api/projects` | `{name, width, height, fps}`; sides are even numbers from 240 to 4096 | The project's state |
| `POST /api/projects/open` | `{name}` | The project's state |
| `POST /api/projects/save` | – | The project's state |
| `POST /api/projects/rename` | `{name, to}` | The names |
| `POST /api/projects/delete` | `{name}` | Moves the project to `data/deleted` |
| `GET /api/projects/deleted`; `POST …/{id}/restore`, `…/{id}/remove` | – | Deleted projects; brings one back; deletes one for good |
| `GET /api/projects/versions?name=` | – | Earlier versions, newest first |
| `POST /api/projects/versions` | A version | Goes back to it. How it was is kept as a version too |
| `POST /api/projects/versions/keep` | `{name}` | Keeps how the open project is now, under this name |
| `GET /api/projects/versions/{id}/differences` | – | Compares it with the open project: `{seconds, added, removed, moved, changed, captionsChanged, places, more}` |
| `GET /api/state` | – | `{version, dirty, project, sequence, videos, frameTicks, undo, redo, jobs}` |
| `POST /api/video` | `{item}` | Switches to another video in the project, such as a vertical copy |
| `GET /api/events` | – | A live stream: `changed`, `chat`, `notes`, `note`, `checked`, `learned`, `projects`, `reload` |
| `GET /api/health` | – | `{ok, version}` |

AI tool: `get_project`. Code: `server/src/engine.rs`.

## 1. Materials

**How it works.** Each kind has its own folder in `data/media` and its own bin in the project, so a reference, a video or a picture, can never be mistaken for footage. The file is opened when it is added. One that can't be read, or is of the wrong kind, is refused and removed again.

**Which video files work.** The kind of video inside a file matters more than the ending of its name:

| File | Video inside that works |
| --- | --- |
| `.mp4`, `.mov` | H.264, H.265, AV1, VP9, ProRes, DNxHD and DNxHR, Motion JPEG, MPEG-1, MPEG-2, MPEG-4 part 2 (DivX, Xvid) |
| `.mkv`, `.webm` | H.264, H.265, AV1, VP8, VP9, ProRes, Motion JPEG, MPEG-1, MPEG-2 |
| `.avi` | H.264, H.265, Motion JPEG, MPEG-1, MPEG-2, MPEG-4 part 2 (DivX, Xvid), and video that isn't compressed |

A video whose picture can't be shown is refused, and the message says what to change it to: an MP4 file with H.264 video. Old AVI files with DivX 3, Cinepak, DV or Windows Media video are among these. Code: `old_video.rs`.

| Address | In | Out |
| --- | --- | --- |
| `POST /api/materials/{kind}?name=clip.mp4` | The file itself as the body. Kinds: `video`, `image`, `reference`, `voiceover`, `music`, `sound` | `{item, name, kind}` |
| `POST /api/materials/{kind}/from-path` | `{path}` of a file on this computer. It is used where it is, not copied | `{item, name, kind}` |
| `POST /api/items/{item}/delete` | – | The change, which undo takes back |
| `POST /api/items/{item}/proxy` | – | A job that makes a light copy for smooth playback |
| `GET /api/items/{item}/thumb?t=` | Time in ticks | JPEG |
| `GET /api/items/{item}/waveform` | – | One byte for each 1/20 second, 0 to 255 |
| `POST /api/notes/source` | `{item, source: {origin, licence, madeWithAi}}` | The notes. The check in stage 7 asks for this |

**Voice** is made here too: English and a few European languages by Pocket TTS, and Hindi, Marathi and Hinglish by Maya 2 Native, or by Mithi v2 where there is no strong graphics card. They are separate programs on this computer. Maya 2 fills 5 GB of the card, so it follows the same rules as the sound maker below: one at a time, never during an export, and it is stopped after two quiet minutes:

| Address | In | Out |
| --- | --- | --- |
| `GET /api/voices` | – | `{ready, indian, tool, voices: [{id, name, language, credit, ready}]}`; `indian` is `{ready, model, best, gb, better}` for the Hindi, Marathi and Hinglish voices: what is here, and what a download would bring. All of them may be used for business; `credit` is the line to give, or null |
| `POST /api/voices/speak` | `{text, voice, place?}`; up to 5000 characters | `{item, name, kind}`: a new WAV among the voiceovers |
| `POST /api/voices/indian` | – | Downloads the Indian voices, then the same list as above |
| `GET /api/items/{item}/voiceover` | – | The WAV file of a voiceover made or added here |

**Music and sounds from words** are made by audio.cpp, another separate program, with one model for music and one for effects and ambience. v-frames takes the silence off the ends, brings the sound to a normal level and notes the model and its licence. The models fill most of a graphics card, so one sound is made at a time and an export and a sound never run together: the second one is refused with `busy`. The program is stopped before an export and after two quiet minutes.

| Address | In | Out |
| --- | --- | --- |
| `GET /api/sounds` | – | `{folder, kinds: [{id, ready, least, most}]}`: what is installed, and the shortest and longest sound in seconds |
| `POST /api/sounds/make` | `{kind, text, seconds, bpm?, place?}`. Kinds: `music`, `effect`, `ambience` | `{item, name, kind}`: a new WAV among the music or the sound effects |

**Free videos, pictures, music and sounds** come from three libraries behind one search. Videos: Pexels, then Pixabay. Pictures: Pexels, Pixabay, then Openverse. Music and sounds: Openverse. The next library is asked when the one before finds fewer than six works or can't answer, and the person can ask for it. The same search is kept for a day. Pexels (200 searches an hour) and Pixabay (100 a minute) need a free key, kept in `data/library-keys.json`. From Openverse, only works under CC0 or in the public domain are listed, and CC BY on request. Left out: pictures and videos with a short side under 720 pixels, and works whose title, tags or author name a watermark or a paid library. A CC BY work needs its credit line in the video's description, and v-frames keeps that line with the file. Openverse allows a limited number of searches a day from one place.

| Address | In | Out |
| --- | --- | --- |
| `GET /api/library` | `kind`: `video`, `image`, `music` or `sound`; `words`; `only?`: `pexels`, `pixabay` or `openverse`; `credit?`: also works that need a credit line | `{works: [{id, kind, place, title, by, page, url, small, licence, credit, seconds, width, height}], asked, next, problems}`. The words are sent to the libraries |
| `GET, POST /api/library/keys` | `{place, key}`; an empty key removes it | `{pexels, pixabay}`: whether a key is saved. A new key is tried first |
| `POST /api/library/add` | `{kind, place, id}` | `{item, name, kind}`. The licence is asked for again before the file is downloaded |

**Ideas from Pinterest** (`Ideas.tsx`, `themeIdeas.ts`) has searches for each of the 215 themes. They open Pinterest in a window of its own. Public boards and pins are shown with Pinterest's own display, in a frame that can't reach the project, and their addresses stay in the browser. Pictures the person pastes or drops become references, which the AI can look at.

AI tools: `make_voiceover`, `make_sound`, and `find_free_media`, which only searches. The AI can't add files; only you can. Code: `materials.rs`, `voice.rs`, `maker.rs`, `library.rs`.

## 2. Study

**How it works.** The server measures instead of guessing. Shots are found by comparing the colours of small frames, beats by analysing the music, loud and quiet parts by reading the sound. The result is kept with the project, so the same footage is never searched twice.

| Address or AI tool | In | Out |
| --- | --- | --- |
| `GET /api/items/{item}/shots`, `find_shots` | Item | `{seconds, accurateTo, shots: [{start, end, seconds}]}`. Hard cuts only |
| `GET /api/items/{item}/beats`, `find_beats` | Item | `{bpm, beats: [seconds]}`. Speech gives numbers too, but they mean nothing |
| `study_material` | Item | Size, frame rate, length, shots, loudest and quiet parts, tempo |
| `look` | Up to 8 seconds, and an item | The frames as pictures, which the AI looks at |
| `remember` | `{item, second, text, size?}` | A finding kept with the project; `size` is the shot size |
| `GET /api/footage?name=`, `find_footage` | Words | `{moments: [{item, kind, name, second, text, in}], notLookedAtYet}`, from the notes, the spoken words and the file names |

Code: `materials.rs`, `notes.rs`.

## 3. Brief, plan and your approval

**How it works.** You write in the chat. The AI starts with three skills: `god` runs the job, `pioneer` knows your taste, `basics` explains editing here. It finds the other skills it needs by itself among one for each of the 121 factors, and reads them. It writes down the brief and, for a new video, proposes a plan and stops. **While a plan waits for you, every editing tool refuses.** A small change to a finished edit needs no plan, so there the AI's rules, not the server, make it ask first.

| Address or AI tool | In | Out |
| --- | --- | --- |
| `POST /api/chat` | `{text, tool?}`; tools: `claude`, `codex`, `antigravity`, `claudeapi` and the other services | `{working: true}`. The answer arrives through `/api/events` |
| `GET /api/chat` | – | `{messages, tool, working, used}`; `used` counts this project's tokens |
| `GET /api/dictate` | – | `{ready, model: {id, name, size}, most_seconds}` |
| `POST /api/dictate` | Sound as 16-bit samples, 16,000 a second, one channel | `{text, language}`. The words go to the message box; the sound is not kept |
| `POST /api/chat/stop`, `/api/chat/new` | – | Stops the answer; starts an empty chat |
| `GET /api/agents` | – | Which AIs are ready. It says whether a key is saved, never the key |
| `POST /api/agents/{service}` | `{key?, model?, address?}` | The same list |
| `GET /api/agents/{service}/models`, `/limit` | – | Models to choose from; what is left on your plan |
| `find_skills`, `read_skill` | A job in words; skill names | The skills that fit; their text |
| `save_brief` | `{goal, audience, platform, length, style}` | The brief |
| `propose_plan` | `{summary, shots: [{start, end, picture, sound, item, from, gap}]}`; `item` and `from` are the material and the second it begins, `gap` says what is missing | The plan, waiting for you, and `{problems, gaps, notUsed}` for the AI: moments used twice, holes, files that are too short, good moments left out |
| `GET /api/notes/plan/shots`, `check_plan` | – | Where each planned shot is in the video now: there, moved, another part of the file, or missing |
| `POST /api/notes/plan` | `{approved}` | The notes |
| `GET /api/notes` | – | `{brief, plan, findings, studied, sources}` |

One message may use at most 150 tool calls and 45 minutes, and for a service with a key also no more tokens than you set in AI settings. Code: `agent/`, `mcp.rs`, `skills.rs`, `notes.rs`, `shots.rs`.

## 4. Rough edit

**How it works.** There are two ways to edit. **Commands** are the engine's own small steps, such as placing or trimming. **Recipes** are finished techniques made of many steps. Tracks have fixed jobs: V1 footage with its sound on A1, A2 voice, A3 music, A4 effects.

| Address or AI tool | In | Out |
| --- | --- | --- |
| `POST /api/edit`, `edit` | `{version, label, edits: [{id, params}]}`. A later edit can use an earlier result: `"$1/clips/0"` | `{label, version, added, changed, removed, results}` |
| `POST /api/recipe`, `recipe` | `{version, recipe, …}` | The same |
| `GET /api/commands`, `find_commands` | Search words, for the AI | Commands with their inputs |
| `POST /api/command` | `{id, params}`, only `edit.undo`, `edit.redo`, `effects.list`, `jobs.cancel`, `playhead.set` and the speech models | `{result, version}` |
| `undo_my_last_edit` | – | Takes back the AI's own last edit, and nothing of yours |

Recipes for this stage: `place`, `format` (a 9:16 copy of a 16:9 video, or the other way round), `cut_to_beat`, `split_screen`, `group`, `speed_ramp`.

A command that opens, writes or downloads a file is not on the list, for you or for the AI. References are refused on the timeline. Code: `recipes.rs`, `policy.rs`.

## 5. Fine edit: sound, words, graphics and colour

| Part | Recipes and tools | How it works |
| --- | --- | --- |
| Movement | `punch_ins`, `push_in`, `pop_in`, `follow_object`, `on_surface`, `controller`, `release_controller` | Keyframes on size and position. A title can follow a place you click on in the picture, and a picture can lie on a flat surface whose four corners you mark. A controller is an invisible clip that others follow |
| Sound | `duck_music`, `split_music`, `smooth_sound_cuts`, `loop_sound`, `room_tone`, `sound_effect` | Music drops while someone speaks; short fades on every cut; six built-in effects whose peak lands on the moment |
| Hidden cuts | `object_wipe`, `smooth_cut`, `match_cut`; `find_matches`, `GET /api/matches/{clip}` | The footage is looked at first: what crosses the picture, where two faces fit, which shots look alike. It refuses when it can't work |
| Clean-up | `remove_thing` | A small picture over the thing, that follows the camera. Filled by a model on this computer, or taken from another moment |
| Graphics | `lower_third`, `callout`, `draw_line`, `sketch`, `sketch_photo`, `morph`, `glass_card`, `progress_bar`, `counter`, `bar_chart`, `end_card`, `watermark` | Places are parts of the picture from 0 to 1, so one request fits both shapes |
| Colour | `light_face`, `lut`, `smooth_gradients`, `deflicker`, `adjustment_layer`; `POST /api/luts?name=` takes a .cube file | Measured with `measure_colour`, not judged by eye alone |
| Again | `save_look`, `look`, `saved_title`; `GET` and `POST /api/looks {clip, name}`, `POST /api/looks/delete {name}` | A clip's effects or a whole title, kept under a name for every project |

**Picture lock.** `POST /api/lock {locked}` is only for you. While it is on, an edit that would change the cut or the length of footage is refused and nothing happens, whoever sends it. Titles, colour, effects, captions and sound can still change.

**Speech to text and captions**

| Address or AI tool | In | Out |
| --- | --- | --- |
| `POST /api/transcript`, `speech_to_text` | `{items, language?, model?}` | A job. The model runs on this computer, and you download it once in Captions |
| `GET /api/transcript`, `get_transcript` | – | Every word on the timeline with its start and end |
| `POST /api/captions`, `add_captions` | `{version, style: "words" or "lines", color, highlight, wordsAtATime, pop}` | Text clips that begin and end exactly on frames, above the apps' buttons on vertical videos |

Code: `captions.rs`, `design.rs`, `recipes.rs`, `joins.rs`, `matches.rs`, `clean.rs`, `stems.rs`, `follow.rs`, `surface.rs`, `controller.rs`.

## 6. Look and listen

**How it works.** Frames are drawn from a copy of the project, so watching never holds up an edit. The player asks for sound in two-second pieces, and the sound card's clock moves the picture.

| Address or AI tool | In | Out |
| --- | --- | --- |
| `GET /api/frame?t=&w=&version=` | Ticks and width; a kept version, if not the video as it is now | JPEG |
| `GET /api/audio?start=&seconds=` | Seconds, 10 at most | WAV, 48 kHz stereo |
| `GET /api/scopes?t=`, `measure_colour` | A moment | Brightness, red, green, blue and saturation |
| `look`, `compare` | Moments; `versions_ago` for an earlier version | Pictures; before and after the AI's last edit, or then and now with every difference |
| `listen` | `{start, seconds, every}` | Loudness and peaks for each half second, or finer with `every` |

## 7. Check before the export

**How it works.** `GET /api/review`, or `check_edit` for the AI, reads the timeline without changing it. Out comes `{result: "pass" | "look" | "fail", findings: [{level, about, text, second}]}`. It looks for black gaps, an empty main track, clips too short to see, missing captions, choppy files, a slow opening or pace, text under the apps' buttons, missing files, and materials without a source or an AI label. `credits` holds the lines that the post has to give for its voices.

It can't tell whether a video is *good*. You decide that. Code: `review.rs`.

## 8. Export

**How it works.** The server draws every frame, encodes it and mixes the sound to −14 LUFS if you want. With a graphics card, the card draws the picture and makes the file. A frame with something the card can't draw is drawn on the CPU. If the card fails, the export starts again on the CPU and tells you why. It doesn't start when the disk has too little room, and it stops before the disk is full. One export runs at a time. Only you can start one; the AI can't.

| Address | In | Out |
| --- | --- | --- |
| `GET /api/render-devices` | – | `{default, cpu, gpu: {name, draws, encodes, encodesH265}, gpuUsable}` |
| `POST /api/exports` | `{name, width, height, fps, level_sound, srt, format: "h264" / "h265" / "prores", megabits?, device?: "cpu" / "gpu"}` | `{job, path, device, note, warnings}` |
| `GET /api/state`, field `jobs` | – | `{id, progress, etaSeconds, finished, result}` |
| `POST /api/command` | `{"id": "jobs.cancel", "params": {"job": 3}}` | Stops it |
| `GET /api/exports/{job}/file` | – | The video |
| `GET /api/exports/files` | – | `{folder, files, cutOff, free}`: every finished video, also from earlier days, with its check and whether it opens; bytes left on the disk |
| `POST /api/exports/files/{name}/delete` | – | Deletes that file for good |
| `GET /api/exports/files/{name}` | – | The video |

Code: `engine.rs`, `hardware.rs`, `server/engine/`.

## 9. The finished file is checked

**How it works.** This starts by itself. The server opens the *file*, not the timeline, and compares it with what was asked for: size, frame rate, length, black or frozen picture, loudness, peaks, silence, and sound that disappears on a phone's single speaker. `GET /api/exports` gives the reports by job. Each also arrives as a `checked` event and stays in `data/export-checks.json`.

Code: `check.rs`.

## 10. Score and taste

**How it works.** You give 1 to 5 stars. Pioneer turns what you say and do into lessons with their proof, and every later video starts with them.

| Address or AI tool | In | Out |
| --- | --- | --- |
| `GET`, `POST /api/scores` | `{project, request, stars, why}` | Scores and your average |
| `GET`, `POST /api/taste` | `{remove: id}` or `{add: …}` | Lessons and your most used settings |
| `learn_taste` | `{lessons}` | What was kept |

Code: `taste.rs`, `scores.rs`.

## What is kept, and what happens after a crash

Everything is in `data/`, on your computer, and Git ignores it.

| Folder or file | Holds |
| --- | --- |
| `projects/` | Projects, and their notes: brief, plan, findings, sources |
| `media/`, `proxies/`, `luts/` | Your files |
| `agent/` | Chats |
| `exports/`, `export-checks.json` | Finished videos and their checks |
| `titles.json`, `Effect Presets/` | Looks and titles you kept |
| `taste.json`, `scores.json` | What v-frames learned, and your scores |
| `ai-services.json` | Keys for AI services. Only your user can read it on Linux and Mac |
| `recovery/` | Recovery copies of projects |
| `versions/` | Earlier versions of each project |
| `deleted/` | Deleted projects, until you delete them for good |

- `npm run dev` starts a crashed server again, up to five times. The last project opens with everything up to the last recovery copy.
- An export that was cut off can't be played, so its half file is removed and the Export window says so.
- An answer that was cut off is marked in the chat.
- Small files are replaced in one step. A damaged one is kept as `….broken-…`, never overwritten.

## Connect another AI

Any program that speaks MCP over HTTP can use the 29 tools at `http://127.0.0.1:3013/mcp` while v-frames is running. It gets the same rules, and it too is refused while a plan waits for your approval.
