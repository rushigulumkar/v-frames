# v-frames

A video editor you talk to. You say what you want; the AI studies the footage, writes a plan, edits a real timeline and checks its own work. You approve the plan, can change anything, and export the video.

It runs on your own computer. The backend is Rust, built on [FilmCraft](https://github.com/storytold/filmcraft)'s engine. The editor is a Next.js web app that opens in any browser.

> **Status: early.** The server compiles on Linux and Windows. On Linux, an automatic test takes a video all the way: chat, plan, approval, edits, export and file check, with stand-ins for the AI tools and services. Real footage and real AI chats are **not tested yet**. The graphics card was only tested on one NVIDIA card, in Linux inside Windows.

The rules behind it are in [VISION.md](VISION.md).

## What it is made to do

- **Materials:** raw videos, images, reference videos, voiceovers, music and sound effects, each kept apart.
- **Shapes:** 9:16 for short videos and 16:9 for long ones, in Full HD or 4K.
- **Voice:** text to speech with Pocket TTS, and speech to text for captions.
- **Captions:** whole lines, or a few words at a time with the spoken word in colour.
- **Editing:** a timeline, editing by words, cuts on the beat, punch-ins, speed ramps, music that drops under speech, and FilmCraft's effects.
- **Graphics:** name banners, callouts, glass cards, counters, bar charts, progress bars, split screens, watermarks and end cards.
- **Export:** H.264, H.265 or ProRes, on the graphics card when the computer has one that works, or on the CPU. Every finished file is checked for faults.
- **Chat:** the first screen. Say what you want and drop your files in. Claude, OpenAI, Gemini, OpenRouter, Ollama or another service answers with your own key, or Claude Code, Codex or Antigravity with your own account. It shows you a plan, edits the timeline once you approve, compares its work and fixes faults. Any other tool can connect through MCP.
- **God, the operator:** you never choose a skill. [One skill](skills/god/SKILL.md) works out from your words what the job needs, picks from [a written skill for each of the 121 factors](skills/README.md), runs the stages and checks the quality. You decide what you want; it manages the work.
- **Pioneer, the keeper of taste:** v-frames notes what you say, take back, approve and export. [Pioneer](skills/pioneer/SKILL.md) turns that into lessons about what you like, what you don't, and how you think about a video, and God follows them in every project, with every AI. It also counts the settings your videos mostly have. Each lesson shows in the chat, and under **Your taste** you can confirm, add or remove it. It is all in `data/taste.json` on your computer, and the AI you use reads it.
- **Editor:** one click from the chat, for changing anything by hand. Drag the borders between the sections to change their size; double-click a border for the normal size.

[docs/VFRAMES-CHECK.md](docs/VFRAMES-CHECK.md) lists what is there and what is missing, factor by factor.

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

**The first start takes 10 to 30 minutes**, because it downloads and builds FilmCraft's engine. Until it is ready, the page says so, then opens the editor by itself. After that it starts in seconds.

Optional, for the voices: `pip install pocket-tts "tokenizers<1"`. If your system doesn't let pip install programs, as on macOS with Homebrew and on newer Linux, use [uv](https://docs.astral.sh/uv/): `uv tool install pocket-tts --with "tokenizers<1"`.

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
| `skills/` | One skill for each factor: when, how, starting values, checks and limits |
| `scripts/` | `npm run dev`, and the check of the skills |
| `tests/` | Edits and exports real videos through the chat, with stand-ins for the AI tools and services. `start.mjs` does what a new user does, in three browsers |
| `docs/` | The factor list and the checks against it |
| `research/`, `reference/` | Papers and other people's code, kept on the author's computer and left out of Git |

The rules the server keeps:

- An edit list is one undo step. If one part fails, nothing changes.
- An edit based on an old version of the project is refused.
- The AI's edits wait until a person approves its plan, and only a person can export.
- The AI gets no web or export tools from v-frames, and opens no files. A voiceover is the only file it can make.
- Only this computer can connect.

## AI tools, keys and logins

What you connect gets your messages, the words spoken in your footage and small pictures from your video. Your files stay on your computer. With a key for Claude, v-frames turns on Anthropic's fallback: if the model declines a request, another Claude model may answer.

v-frames runs the official, unmodified Claude Code, Codex and Antigravity, and each person signs in to them themselves. In the chat they can use only v-frames' editing tools: no files, terminal or web. v-frames never asks for, stores or shares a login.

**Before selling or hosting v-frames:** OpenAI does not allow the normal Codex login in commercial or hosted products, so Codex would need its "Sign in with ChatGPT" service or an API key. Anthropic requires its Commercial Terms if Claude Code is supplied with a product. H.264 and H.265 may need patent licences.

## Credits

- **[FilmCraft](https://github.com/storytold/filmcraft)** by the ArtCraft team and contributors, MIT or Apache-2.0. v-frames uses its engine at commit `323d345`, with changes to its drawing and export code for faster exports, listed in [server/engine](server/engine/README.md). v-frames is a separate project and is not endorsed by the ArtCraft team. A packaged version of v-frames must include FilmCraft's licence and `NOTICE`, which also cover the fonts it carries.
- **[Kinewright](https://github.com/CanadaApollo6/Kinewright)**, GPL-3.0. Ideas only: the conversation beside the picture, edit cards, transcript editing and safe edits. None of its code is used here.
- **Research papers:** Cassette-Editor, VIVID, Video Harness and VE-Coder. Links are in [docs/VIDEO-EDITING-FACTORS.md](docs/VIDEO-EDITING-FACTORS.md#sources).
- **[Pocket TTS](https://github.com/kyutai-labs/pocket-tts)** by Kyutai, a separate program that v-frames runs if it is installed. Check each voice's licence before you use it in an advert.
- **[Next.js](https://nextjs.org)** and **[React](https://react.dev)**, MIT.
