# V-Frames: Open-Source AI Video Editor

**An AI video editor that understands your footage, plans your edits, and edits a real video timeline from natural language instructions.**

V-Frames is a local-first, open-source AI video editing application built with Rust, Next.js, and MCP. It connects AI agents to a real video editing engine, allowing them to analyze footage, find shots, create editing plans, edit timelines, add captions, generate sounds, and review the final video.

Unlike AI video generators, V-Frames works with your actual footage and creates editable video timelines. You stay in control by reviewing plans, approving edits, and making manual changes whenever you want.

**Key features**
- AI-powered video editing through natural language.
- AI agents with 121 editing skill areas.
- MCP tools for direct timeline editing.
- Footage analysis, shot search, and transcripts.
- Captions, effects, audio, and sound generation.
- Local-first projects and editing preferences.
- Human approval, undo, and export checks.

**Explore the project:** https://rushigulumkar.pages.dev/work/v-frames/
> **Status: early, and not finished.** Every change is built, started and played in Chromium, Firefox and WebKit on Linux, macOS and Windows. A test on Linux takes a video all the way: chat, plan, approval, edits, export and file check, with stand-ins for the AI tools. Claude Code and Antigravity have been used for real. **Not tested yet:** Codex and the services with a key, real filmed footage, and exports on any graphics card but one NVIDIA card in Linux inside Windows.

The rules behind it are in [VISION.md](VISION.md).

## What it is made to do

- **Materials:** raw videos, images, references, voiceovers, music and sound effects, each kept apart.
- **Shapes:** 9:16 for short videos and 16:9 for long ones, in Full HD or 4K.
- **Voice:** text to speech with voices you may use in ads too, speech to text for captions, and a microphone button in the chat to speak instead of type. All of it runs on your computer.
- **Captions:** whole lines, or a few words at a time with the spoken word in colour.
- **Editing:** a timeline, editing by words, cuts on the beat, punch-ins, speed ramps, music that drops under speech, and effects.
- **Things that follow:** a title follows what you click on, a picture or video stays on a screen, sign or wall, and one controller moves several clips together.
- **Graphics:** name banners, callouts, glass cards, counters, bar charts, progress bars, split screens, watermarks and end cards.
- **Projects:** rename, delete and bring back; keep versions with a name, see one next to the video as it is now, and go back to it; unsaved changes come back after a crash.
- **Finding footage:** search what was noted, said or named in your files.
- **Sound effects:** six built-in ones, placed on the moment, and your own files.
- **Music and sounds from words:** describe background music, a sound effect or the ambience of a place, and it is made on your computer. This is optional and needs a graphics card with 8 GB of memory: [how to get it](#music-and-sounds-from-words).
- **Export:** H.264, H.265 or ProRes, on the graphics card when the computer has one that works, or on the CPU. Every finished file is checked for faults.
- **Chat:** the first screen. Say what you want and drop your files in. Claude, OpenAI, Gemini, OpenRouter, Ollama or another service answers with your own key, or Claude Code, Codex or Antigravity with your own account. It shows you a plan, edits the timeline once you approve, compares its work and fixes faults. Any other tool can connect through MCP.
- **God, the operator:** you never choose a skill. [One skill](skills/god/SKILL.md) works out from your words what the job needs, picks from [a written skill for each of the 121 factors](skills/README.md) and 27 more for kinds of video and animated scenes, such as an explainer, a map or a logo reveal, runs the stages and checks the quality. You decide what you want; it manages the work.
- **Pioneer, the keeper of taste:** v-frames notes what you say, take back, approve and export. [Pioneer](skills/pioneer/SKILL.md) turns that into lessons about what you like, what you don't, and how you think about a video, and God follows them in every project, with every AI. It also counts the settings your videos mostly have. Each lesson shows in the chat, and under **Your taste** you can confirm, add or remove it. It is all in `data/taste.json` on your computer, and the AI you use reads it.
- **Editor:** one click from the chat, for changing anything by hand. Drag the borders between the sections to change their size; double-click a border for the normal size.

[docs/VFRAMES-CHECK.md](docs/VFRAMES-CHECK.md) lists what is there and what is missing, factor by factor. [docs/PIPELINE.md](docs/PIPELINE.md) explains how a video is made, stage by stage, with every address, what goes in and what comes out.

## Start it

v-frames runs on Windows, macOS and Linux, and you use it in any current browser: Chrome, Edge, Firefox or Safari. Install these once:

| System | What you need |
| --- | --- |
| All | [Node.js](https://nodejs.org) 20.11 or newer, and [Rust](https://rustup.rs) 1.95 or newer |
| Windows | Also the [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with "Desktop development with C++" |
| macOS | Also Apple's command line tools: `xcode-select --install` |
| Ubuntu, Debian | Also `sudo apt install build-essential` |
| Fedora | Also `sudo dnf install gcc gcc-c++ make` |

```
git clone https://github.com/rushigulumkar/v-frames.git
cd v-frames
npm run dev
```

Then open <http://localhost:3012>. `npm run dev` starts the Rust server and the web app together, and Ctrl+C stops both. If something is missing on your computer, it says what, and how to get it.

**The first start takes 10 to 30 minutes**, because it downloads and builds the editing engine. Until it is ready, the page says so, then opens the editor by itself. After that it starts in seconds.

Optional, for the voices: `pip install pocket-tts "tokenizers<1"`. If your system doesn't let pip install programs, as on macOS with Homebrew and on newer Linux, use [uv](https://docs.astral.sh/uv/): `uv tool install pocket-tts --with "tokenizers<1"`.

**Hindi, Marathi and Hinglish voices:** in the Editor, open **Voice**, choose the language and press **Download the Indian voices**. Ten voices, free, also for ads, without the internet. In Linux with an NVIDIA card of 6 GB or more you get Maya 2 Native, the better one: it takes 11 GB on the disk (22 GB while it is installed), 5 GB of the card, and about 8 GB of free memory for one minute of the installation. Every other computer gets Mithi v2, which needs no graphics card and 2 GB on the disk. All of it is in `data/voice-maker`. This was tried with an NVIDIA card with 8 GB, in Linux inside Windows. Write Hindi and Marathi words in their own letters, and English words in English letters: “आपका brand”.

### Music and sounds from words

Optional. It uses [audio.cpp](https://github.com/0xShug0/audio.cpp), a separate free program, and two free models. Together they take about 12 GB on the disk. This was only tried with an NVIDIA card with 8 GB of memory, in Linux inside Windows.

1. Make the folders `data/sound-maker/app` and `data/sound-maker/models`.
2. From [audio.cpp's releases](https://github.com/0xShug0/audio.cpp/releases), get the server for your system and graphics card. For NVIDIA cards also get the file with `cudart` in its name and the same CUDA version. Unpack them into `app`, so that `audiocpp_server` is directly inside it.
3. Put the models you want into `models`. Their names must start with `ace-step` (music) and `moss-soundeffect` (sound effects and ambience), and end with `.gguf`. v-frames was tried with ACE-Step 1.5 turbo and MOSS-SoundEffect v2, both in the size `q8_0`, from [audio.cpp's collection](https://huggingface.co/audio-cpp/audio.cpp-gguf).
4. In the Editor, open **Sounds**. The AI in the chat can use it too.

On Linux, version 0.9.9 for NVIDIA cards also asks for `libnccl.so.2`, which it doesn't bring. It is only used with several graphics cards. NVIDIA offers it in the package `nvidia-nccl-cu12` on PyPI; the file would go into `app` too, but this was not tried: the test used an empty stand-in for it.

One sound is made at a time, and never during an export, because both need the graphics card. Two minutes after the last sound, the program is stopped and the card is free again.

### Connect an AI

Open the AI list under the message box and choose **AI settings**. There are two ways:

**With your own key.** Enter a key for Claude, OpenAI, Gemini, OpenRouter or another service. It is saved in `data/ai-services.json` on your computer, is only sent to that service, and is never shown again. You pay the service for what you use. Ollama runs on your own computer and needs no key. For Claude, a sign-in with Anthropic's command line (`ant auth login`, [how to install it](https://platform.claude.com/docs/en/cli-sdks-libraries/cli/quickstart)) works too, without a key.

**With a program you already use.** Install one of these and sign in to it once in a terminal:

| Tool | Sign in with | What must be installed |
| --- | --- | --- |
| Claude Code | `claude auth login` | The `claude` command |
| Codex | `codex login` | The `codex` command, not only the Codex app |
| Antigravity | `agy login --no-browser` | The `agy` command, not only the Antigravity app |

**Linux inside Windows (WSL):** works, and is how v-frames is tested on a graphics card. Start it in Linux and open <http://localhost:3012> in your Windows browser.

**Windows with Smart App Control on:** Windows blocks programs that were built on your own computer and aren't signed, and that includes this server. The message is `os error 4551`. Windows has no exception for a single program: you either turn Smart App Control off in Windows Security, which lowers the protection of the whole computer, or run v-frames on another system. Microsoft's [questions and answers](https://support.microsoft.com/en-us/windows/security/threat-malware-protection/smart-app-control-frequently-asked-questions) say that recent Windows updates let you turn it on again without reinstalling.

Your videos, projects and exports stay in `data/`, which Git ignores.

## How it is built

| Folder | What it holds |
| --- | --- |
| `server/` | The Rust server on port 3013: projects, safe edits, materials, voice, captions, export, file check, and the tools for AI |
| `web/` | The Next.js and TypeScript editor on port 3012 |
| `skills/` | One skill for each factor, and more for kinds of video and animated scenes: when, how, starting values, checks and limits |
| `scripts/` | `npm run dev`, and the checks of the skills and of every library's licence |
| `tests/` | Edits and exports real videos through the chat, with stand-ins for the AI tools and services. `start.mjs` does what a new user does, in three browsers |
| `docs/` | The pipeline stage by stage, the factor list and the checks against it |
| `research/`, `reference/` | Papers and other people's code, kept on the author's computer and left out of Git |

The rules the server keeps:

- An edit list is one undo step. If one part fails, nothing changes.
- An edit based on an old version of the project is refused.
- The AI's edits wait until a person approves its plan, and only a person can export.
- The AI gets no export tools from v-frames, and opens no files. From the web it gets only a search in the free libraries Pexels, Pixabay and Openverse; only a person can add what it finds. The only files it can make are voices, sounds, and parts or clean copies of your own material.
- Only this computer can connect.

## AI tools, keys and logins

What you connect gets your messages, the words spoken in your footage and small pictures from your video. Your files stay on your computer. With a key for Claude, v-frames turns on Anthropic's fallback: if the model declines a request, another Claude model may answer.

v-frames runs the official, unmodified Claude Code, Codex and Antigravity, and each person signs in to them themselves. In the chat they can use only v-frames' editing tools: no files and no terminal, and of the web only the search in the free libraries Pexels, Pixabay and Openverse. v-frames never asks for, stores or shares a login.

**Before selling or hosting v-frames:** OpenAI does not allow the normal Codex login in commercial or hosted products, so Codex would need its "Sign in with ChatGPT" service or an API key. Anthropic requires its Commercial Terms if Claude Code is supplied with a product. H.264 and H.265 may need patent licences.

## Use it, change it, contribute

v-frames is open source under the [MIT licence](LICENSE). You may use it, also for paid work, change it, and build your own product with it, as long as you keep the licence text and the notices of the work it is built on.

Want to improve v-frames itself? Copy it to your account (fork), make your change on a branch, and open a pull request. Nobody pushes to `main` directly: every change is tested automatically on Windows, macOS and Linux, and then waits for the owner's yes. [CONTRIBUTING.md](CONTRIBUTING.md) explains each step.

## Credits

v-frames stands on other people's work. Thank you to all of them.

**Code that v-frames uses**

| Project | What for | Licence |
| --- | --- | --- |
| [FilmCraft](https://github.com/storytold/filmcraft) and its [craft-libs](https://github.com/storytold/craft-libs), by the ArtCraft team and contributors | The editing engine: timeline, effects, drawing, sound, reading and exporting video. Used at commit `323d3456cd12bc3e4134421c413b636dd5064d9b`. Its drawing and export code is changed here for faster exports, with effects added; [server/engine](server/engine/README.md) lists the changes | MIT or Apache-2.0 |
| [Tokio](https://tokio.rs), [axum](https://github.com/tokio-rs/axum), [tower-http](https://github.com/tower-rs/tower-http) | The server | MIT |
| [Rust](https://www.rust-lang.org), [Serde](https://serde.rs), [reqwest](https://github.com/seanmonstar/reqwest), [image](https://github.com/image-rs/image) | The server | MIT or Apache-2.0 |
| [wgpu](https://wgpu.rs) | Drawing on the graphics card | MIT or Apache-2.0 |
| [oxideav-mpeg4video](https://github.com/OxideAV/oxideav-mpeg4video) by Mark Karpelès | Reading old DivX and Xvid videos | MIT |
| [Anthropic's library for Rust](https://crates.io/crates/anthropic) | Talking to Claude | Apache-2.0 |
| [Next.js](https://nextjs.org), [React](https://react.dev) | The web app | MIT |
| [TypeScript](https://www.typescriptlang.org) | The web app's language | Apache-2.0 |

The icons, fonts, gradients, surfaces and paintings of the design themes, with where each comes from and its licence, are listed in [server/assets/SOURCES.md](server/assets/SOURCES.md).

The way the hand-drawn shapes are made comes from [rough](https://github.com/rough-stuff/rough) by Preet Shihn, MIT. v-frames uses its method, not its code.

These bring smaller libraries of their own. [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt) names every one with its version, link and licence text, and the fonts and data that FilmCraft carries. A check refuses a new library whose licence doesn't fit.

**Separate programs and models it can work with**

- [Pocket TTS](https://github.com/kyutai-labs/pocket-tts) by Kyutai, for voices. The program is under MIT, and the [speech model](https://huggingface.co/kyutai/pocket-tts) under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Its makers forbid imitating a real person without their consent, and passing speech off as a real recording.
- [Maya 2 Native](https://huggingface.co/maya-research/maya2-native) by Maya Research, for the Hindi, Marathi and Hinglish voices, with its [engine](https://github.com/MayaResearch/maya2-native), both under Apache 2.0. v-frames changes its weights to 8 bits on your computer. It uses [Mimi](https://huggingface.co/kyutai/mimi) by Kyutai (CC BY 4.0) and [ECAPA-TDNN](https://huggingface.co/speechbrain/spkrec-ecapa-voxceleb) by SpeechBrain (Apache 2.0).
- [Mithi v2](https://huggingface.co/Oomni/mithi-v2-flash) by Oomni, for the same voices on computers without a strong card, under Apache 2.0. Each is downloaded when you ask for it, with a Python of its own by [uv](https://github.com/astral-sh/uv) (MIT or Apache 2.0) and the libraries it needs. Two of Mithi's, espeak-ng and phonemizer, are under GPL 3: v-frames runs them as a separate program and doesn't contain them.
- The [recordings behind the voices](https://huggingface.co/kyutai/tts-voices): Alba MacKenna; the CSTR VCTK Corpus, University of Edinburgh; and the CML-TTS dataset, all CC BY 4.0. Others were given to everyone under CC0, by volunteers and by readers of LibriVox. v-frames leaves out four voices of Pocket TTS that may not be used for business or whose licence isn't stated.
- Models that look and listen, all run on your own computer. All but the last are downloaded only when you ask for them:
  - Finding people: [MODNet](https://github.com/ZHKKKe/MODNet) by Zhanghan Ke and others, and [PP-HumanSeg](https://github.com/opencv/opencv_zoo) by PaddlePaddle, both Apache-2.0.
  - Depth: [Depth Anything V2 Small](https://github.com/DepthAnything/Depth-Anything-V2), Apache-2.0. Its larger versions may not be used for business, so v-frames doesn't offer them.
  - Cleaning a voice: [DeepFilterNet3](https://github.com/Rikorose/DeepFilterNet) by Hendrik Schröter, MIT or Apache-2.0.
  - Taking music apart: [HTDemucs](https://github.com/facebookresearch/demucs) by Meta, MIT.
  - Filling a place in the picture: [LaMa](https://github.com/advimman/lama) by Samsung Research, Apache-2.0, in the [version by Carve](https://huggingface.co/Carve/LaMa-ONNX).
  - Finding faces: [YuNet](https://github.com/opencv/opencv_zoo) by Shiqi Yu and others, MIT. It comes with v-frames, in [server/models/face](server/models/face).
- [audio.cpp](https://github.com/0xShug0/audio.cpp), for making music and sounds: Apache-2.0. The models are [ACE-Step 1.5](https://huggingface.co/ACE-Step/Ace-Step1.5) for music, MIT, and [MOSS-SoundEffect v2](https://huggingface.co/OpenMOSS-Team/MOSS-SoundEffect-v2.0) by the OpenMOSS team for effects and ambience, Apache-2.0.
- The icons, fonts, surfaces and paintings of the [215 design themes](docs/THEMES.md): see [where each comes from](server/assets/SOURCES.md).
- [Pexels](https://www.pexels.com) and [Pixabay](https://pixabay.com), to search for free videos and pictures with your own free key, and [Openverse](https://openverse.org) by WordPress, for free music, sounds and more pictures. Your search words are sent there. Every work keeps its own licence and author.
- [Pinterest](https://www.pinterest.com), for ideas only. v-frames opens its searches in a window, and shows boards and pins you choose with Pinterest's own display. It downloads nothing from there.
- [Schibsted Grotesk](https://github.com/schibsted/schibsted-grotesk), the typeface of the web app, under the SIL Open Font License 1.1. Next.js fetches it from Google Fonts while building and serves it from your computer.
- [Whisper](https://github.com/openai/whisper) by OpenAI, for speech to text: MIT, and its models Apache-2.0 or MIT.
- Claude Code by Anthropic, Codex by OpenAI and Antigravity by Google, for the chat.

**Ideas, without any of their code**

- [Kinewright](https://github.com/CanadaApollo6/Kinewright), GPL-3.0: the conversation beside the picture, edit cards, transcript editing, safe edits, export checks and scoring by people.
- *Cassette-Editor: An Agent Harness for Editing Video the Way You Do*, [arXiv:2610.37690](https://arxiv.org/abs/2610.37690): safe edits, rule checks, error messages and shared history.
- *VIVID: A Visual Harness for Agentic Video Editing*, [arXiv:2611.20688](https://arxiv.org/abs/2611.20688): looking on demand, memory and output review.
- *Video Harness: Evidence-Constrained Video Editing with Agentic Search*, [arXiv:2611.39366](https://arxiv.org/abs/2611.39366): story first, and choosing shots for the whole video.
- *VE-Coder: Harnessing Coding Agents for Video Editing*, [arXiv:2612.36125](https://arxiv.org/abs/2612.36125): background reading.

v-frames is a separate project. None of the people or companies above endorse it. Product names belong to their owners and are used only to say what v-frames works with.

**If you give v-frames to others as a finished program**, include [LICENSE](LICENSE), [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt) and [server/engine/NOTICE](server/engine/NOTICE). Check patents too: in some countries H.264, H.265 and AAC are covered by patents, and selling programs or services that make such files can need a licence from the patent pools. No open-source licence covers that.
