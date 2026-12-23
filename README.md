# v-frames

A video editor that an AI tool and a person use together. The AI studies the footage, writes a plan, edits a real timeline and checks its own work. The person approves the plan, can change anything, and exports the video.

It runs on your own computer. The backend is Rust, built on [FilmCraft](https://github.com/storytold/filmcraft)'s engine. The editor is a Next.js web app that opens in any browser.

> **Status: early.** The server compiles on Linux and Windows. On Linux, an automatic test takes a video all the way: chat, plan, approval, edits, export and file check, with stand-ins for the three AI tools. Real footage, real AI chats and graphics cards are **not tested yet**.

The rules behind it are in [VISION.md](VISION.md).

## What it is made to do

- **Materials:** raw videos, images, reference videos, voiceovers, music and sound effects, each kept apart.
- **Shapes:** 9:16 for short videos and 16:9 for long ones, in Full HD or 4K.
- **Voice:** text to speech with Pocket TTS, and speech to text for captions.
- **Captions:** whole lines, or a few words at a time with the spoken word in colour.
- **Editing:** a timeline, editing by words, cuts on the beat, punch-ins, speed ramps, music that drops under speech, and FilmCraft's effects.
- **Graphics:** name banners, callouts, glass cards, counters, bar charts, progress bars, split screens, watermarks and end cards.
- **Export:** H.264, H.265 or ProRes, on the CPU, or on the GPU when the computer has one that works. Every finished file is checked for faults.
- **Chat:** tell Claude Code, Codex or Antigravity what you want, in the app. It studies the footage, shows you a plan, edits the timeline once you approve, compares its work and fixes faults. Any other tool can connect through MCP.
- **Skills:** [a written skill for each of the 121 factors](skills/README.md), which the AI reads before it does that kind of work.

[docs/VFRAMES-CHECK.md](docs/VFRAMES-CHECK.md) lists what is there and what is missing, factor by factor.

## Start it

You need [Rust](https://rustup.rs) 1.95 or newer, [Node.js](https://nodejs.org) 20.9 or newer and, on Windows, the Visual Studio Build Tools with C++.

```
git clone https://github.com/rushigulumkar/v-frames.git
cd v-frames
npm install
npm run dev
```

Then open <http://localhost:3012>. `npm run dev` starts the Rust server and the web app together, and Ctrl+C stops both. The first start downloads and builds FilmCraft's engine, which takes a while. Until it is ready, the page says that the server isn't running, then opens the editor by itself.

Optional: `pip install pocket-tts` for the voices.

For the chat, install at least one of these and sign in to it once in a terminal. The app shows which ones it found.

| Tool | Sign in with | What must be installed |
| --- | --- | --- |
| Claude Code | `claude auth login` | The `claude` command |
| Codex | `codex login` | The `codex` command, not only the Codex app |
| Antigravity | `agy` | The `agy` command, not only the Antigravity app |

**Windows with Smart App Control on:** Windows blocks programs that were built on your own computer and aren't signed, and that includes this server. The message is `os error 4551`. Windows has no exception for a single program: you either turn Smart App Control off in Windows Security, which lowers the protection of the whole computer, or run v-frames on another system. Microsoft's [questions and answers](https://support.microsoft.com/en-us/windows/security/threat-malware-protection/smart-app-control-frequently-asked-questions) say that recent Windows updates let you turn it on again without reinstalling.

Your videos, projects and exports stay in `data/`, which Git ignores.

## How it is built

| Folder | What it holds |
| --- | --- |
| `server/` | The Rust server on port 3013: projects, safe edits, materials, voice, captions, export, file check, and the tools for AI |
| `web/` | The Next.js and TypeScript editor on port 3012 |
| `skills/` | One skill for each factor: when, how, starting values, checks and limits |
| `scripts/` | `npm run dev`, and the check of the skills |
| `tests/` | Edits and exports real videos through the chat, with stand-ins for the three AI tools |
| `docs/` | The factor list and the checks against it |
| `research/`, `reference/` | Papers and other people's code, kept on the author's computer and left out of Git |

The rules the server keeps:

- An edit list is one undo step. If one part fails, nothing changes.
- An edit based on an old version of the project is refused.
- The AI's edits wait until a person approves its plan, and only a person can export.
- The AI gets no file, web or export tools from v-frames.
- Only this computer can connect.

## AI tools and logins

v-frames runs the official, unmodified Claude Code, Codex and Antigravity, and each person signs in to them themselves. In the chat they can use only v-frames' editing tools: no files, terminal or web. v-frames never asks for, stores or shares a login.

**Before selling or hosting v-frames:** OpenAI does not allow the normal Codex login in commercial or hosted products, so Codex would need its "Sign in with ChatGPT" service or an API key. Anthropic requires its Commercial Terms if Claude Code is supplied with a product. H.264 and H.265 may need patent licences.

## Credits

- **[FilmCraft](https://github.com/storytold/filmcraft)** by the ArtCraft team and contributors, MIT or Apache-2.0. v-frames uses its engine unchanged, at commit `323d345`. v-frames is a separate project and is not endorsed by the ArtCraft team. A packaged version of v-frames must include FilmCraft's licence and `NOTICE`, which also cover the fonts it carries.
- **[Kinewright](https://github.com/CanadaApollo6/Kinewright)**, GPL-3.0. Ideas only: the conversation beside the picture, edit cards, transcript editing and safe edits. None of its code is used here.
- **Research papers:** Cassette-Editor, VIVID, Video Harness and VE-Coder. Links are in [docs/VIDEO-EDITING-FACTORS.md](docs/VIDEO-EDITING-FACTORS.md#sources).
- **[Pocket TTS](https://github.com/kyutai-labs/pocket-tts)** by Kyutai, a separate program that v-frames runs if it is installed. Check each voice's licence before you use it in an advert.
- **[Next.js](https://nextjs.org)** and **[React](https://react.dev)**, MIT.
