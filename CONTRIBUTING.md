# Contributing to v-frames

Thank you for helping. Fixes, new features, better skills, tests, translations and clear bug reports are all welcome.

## Using v-frames in your own work

You don't need to ask. The [MIT licence](LICENSE) lets you use, change, share and sell v-frames. Two things to keep:

- the text of `LICENSE`, and
- the licence files and `NOTICE` in `server/engine`, which belong to the editing engine, and
- `THIRD-PARTY-NOTICES.txt`, if you give others a finished program.

Please give your own version its own name, so people know who made it.

## How a change gets in

1. **Talk first about anything big.** Open an [issue](https://github.com/rushigulumkar/v-frames/issues) before you build a new feature or change how something works. Small fixes don't need one.
2. **Fork** the repository on GitHub, then get your copy:

   ```
   git clone https://github.com/<your name>/v-frames.git
   cd v-frames
   git switch -c short-name-of-your-change
   npm run dev
   ```

   The [README](README.md#start-it) says what to install first on Windows, macOS and Linux.
3. **Make one change.** Two unrelated changes are two pull requests.
4. **Check it** with the commands below.
5. **Open a pull request** to `main`. Say what changed, why, and how you tried it. Add a picture if something on the screen changed.
6. **Wait for the checks and the review.** GitHub tests every pull request on Windows, macOS and Linux. For a first contribution, the owner may have to start the tests.

## What protects `main`

- Nobody pushes to `main` directly. Every change comes through a pull request.
- All checks must pass.
- The owner, [@rushigulumkar](https://github.com/rushigulumkar), reads and approves each pull request, and decides whether it goes in.
- New commits after an approval need a new approval.
- Every comment in the review must be settled first.
- `main` can't be deleted, and its history can't be rewritten.

## Check your change

| You changed | Run |
| --- | --- |
| `web/` | In `web/`: `npm run typecheck`, `npm run lint` and `npm run build` |
| `server/` | In `server/`: `cargo test --locked` and `cargo clippy --locked --all-targets` |
| Chat, plans, edits or export | On Linux or macOS, in `server/`: `cargo build --locked`, then `node ../tests/chat.mjs target/debug/vframes-server ../results` |
| `skills/` | `node scripts/skills.mjs` |
| Libraries, in `Cargo.toml` or `package.json` | `node scripts/licences.mjs --write`, after `npm install`. It refuses a licence that doesn't fit |

A new feature needs a test. A fixed fault needs a test that would have found it, where that is possible.

## Rules for the code

- **Editing work happens in the Rust server.** The web app shows it and sends commands.
- **An edit happens completely or not at all**, is one undo step, and is refused if the project has changed in the meantime.
- **The AI never gets more power by accident.** Its edits wait for a person's approval, only a person can export, and it gets no files, terminal or web from v-frames.
- **It must work on Windows, macOS and Linux**, and in Chrome, Firefox and Safari.
- **It must work without a graphics card.** The card only makes it faster.
- **Say plainly what doesn't work yet.** Update [docs/VFRAMES-CHECK.md](docs/VFRAMES-CHECK.md) when a factor gets better or worse.
- Write text on the screen in simple English.

The ideas behind these rules are in [VISION.md](VISION.md).

## What not to send

- Keys, passwords, logins, or anything from your `data/` folder.
- Videos, music, fonts, pictures or logos you don't have the right to share.
- Code whose licence doesn't fit MIT, such as GPL code. If you bring in someone else's code or library, name it and its licence in the pull request, and add it to the credits at the end of the README.

Using AI to write code is fine. You must understand the change, have tried it yourself, and be able to answer questions about it.

## Reporting a fault

[Open an issue](https://github.com/rushigulumkar/v-frames/issues/new) with:

- your system and browser,
- what you did, what you expected and what happened,
- the last lines in the terminal where v-frames runs, without keys or private names.

**A security problem** should not be described in public. Open an issue that only says you found one, and the owner will arrange a private way to send the details.

## Licence of your contribution

By opening a pull request you confirm that you may share the work, and you offer it under the [MIT licence](LICENSE). Changes inside `server/engine` are offered under MIT or Apache-2.0, like the rest of that folder.

Be kind and stick to the subject. The owner may close issues and pull requests that are not.
