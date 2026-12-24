# The v-frames vision

v-frames is a video editor where an AI agent does the editing work and a person stays in charge. The agent studies the footage, plans the story, edits a real timeline, checks its own result and fixes what is wrong. The person approves the plan, can change anything, and decides when the video is finished.

Five rules guide everything we build.

## 1. Open to everyone

All of our code is public under the MIT licence. Anyone can study it, change it and build something new with it. We say clearly whose work we build on, and we respect their licences.

## 2. Rust at the core, any browser on top

The heavy work runs in a fast Rust program on your own computer: decoding, effects, rendering and export. The editor opens in the browser you already have. Download the code, run `npm run dev`, and go to `localhost:3012`. We want it to work equally well on Windows, macOS and Linux.

## 3. Easy for editors to pick up

If you have edited video before, you should feel at home: a player, a timeline, tracks, trimming, keyframes and the usual keyboard shortcuts. If you haven't, you describe what you want in a simple chat and let the agent begin. You never need to know which skill or tool a job needs: that is the operator's work.

## 4. Your footage stays yours

Your videos, projects and exports live on your computer, and editing and rendering happen there. There is no v-frames account and no upload to us.

The AI is your choice. If you connect one that runs online, such as Claude or OpenAI, the frames and words it looks at are sent to that company. The app must always make this clear, and editing by hand must always work without any AI.

## 5. Made for agents from the start

Everything an agent needs is a proper tool, not a trick on top of the screen. Agents connect through MCP, scripts through a JSON API, and people who like the terminal through a command line. They all follow the same safety rules:

- An edit happens completely or not at all, and can be undone.
- An agent can't overwrite work it hasn't seen.
- A plan waits for a person's approval, and only a person can export.
- Every finished video is checked before it is called done.

## Where we are now

| Rule | Today | Still to do |
| --- | --- | --- |
| 1. Open to everyone | Public, MIT, with credits | Include every licence notice in packaged versions |
| 2. Rust and browser | Server and web app work together; tested on Linux and in Linux inside Windows; one start command | Test on real computers with Windows, macOS and Linux |
| 3. Easy to pick up | A simple chat as the first screen; player, timeline, trimming, colour graphs and basic shortcuts | More shortcuts and a keyframe list |
| 4. Footage stays yours | Files stay local, only this computer can connect, AI settings say what is sent, and Ollama can run the AI locally | Prove a local AI on real edits |
| 5. Made for agents | MCP, JSON API, chat, 121 factor skills and God, the operator that chooses from them; tested with stand-ins for the AI | Prove them with real AIs on real footage, then add the command line |

The details are in [docs/VFRAMES-CHECK.md](docs/VFRAMES-CHECK.md).
