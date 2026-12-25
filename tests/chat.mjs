// Edits and exports real videos through the chat, from the first message to the finished file.
// Everything is real except the AI: tests/pretend-ai.mjs stands in for the three AI tools, and
// tests/pretend-service.mjs for the services that need a key.
// Linux and macOS: node tests/chat.mjs <server program> <folder for the results>
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { chmodSync, copyFileSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, join, resolve } from "node:path";
import { crc32, deflateSync } from "node:zlib";
import { pretendService } from "./pretend-service.mjs";

const [program, results] = process.argv.slice(2).map((p) => resolve(p));
const SERVER = "http://127.0.0.1:3013";
const pause = (ms) => new Promise((done) => setTimeout(done, ms));
const step = (text) => console.log(`${((Date.now() - began) / 1000).toFixed(1).padStart(6)} s  ${text}`);
const began = Date.now();
mkdirSync(results, { recursive: true });

// ---- the server, with stand-ins for the AI tools ----
const home = mkdtempSync(join(tmpdir(), "vframes-"));
const bin = join(home, "bin");
mkdirSync(bin);
for (const name of ["claude", "codex", "agy"]) {
  copyFileSync(join(import.meta.dirname, "pretend-ai.mjs"), join(bin, name));
  chmodSync(join(bin, name), 0o755);
}
writeFileSync(join(bin, "package.json"), '{"type":"module"}');
// the program that makes sounds, and empty files where its models would be
const soundMaker = join(home, "data", "sound-maker");
mkdirSync(join(soundMaker, "app"), { recursive: true });
mkdirSync(join(soundMaker, "models"));
copyFileSync(join(import.meta.dirname, "pretend-sounds.mjs"), join(soundMaker, "app", "audiocpp_server"));
chmodSync(join(soundMaker, "app", "audiocpp_server"), 0o755);
writeFileSync(join(soundMaker, "app", "package.json"), '{"type":"module"}');
for (const model of ["ace-step-1.5-turbo-q8_0.gguf", "moss-soundeffect-v2-q8_0.gguf"]) writeFileSync(join(soundMaker, "models", model), "");
const service = await pretendService();
let server;
let ended;
function startServer() {
  ended = false;
  server = spawn(program, { cwd: home, stdio: "inherit", env: { ...process.env, PATH: bin + delimiter + process.env.PATH, VFRAMES_DATA: join(home, "data"), ANTHROPIC_BASE_URL: service.address } });
  server.once("exit", () => (ended = true));
}
startServer();
const running = () => until("the server's start", 60, () => fetch(`${SERVER}/api/health`).then((r) => r.ok, () => false));
/** Ask for something that must not work. */
async function refuses(path, body, status) {
  const response = await fetch(SERVER + path, { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(body) });
  assert.equal(response.status, status, `${path} answered ${await response.text()}`);
}

async function call(path, body, type = "application/json") {
  const response = await fetch(SERVER + path, body === undefined ? {} : { method: "POST", headers: { "content-type": type }, body: type === "application/json" ? JSON.stringify(body) : body });
  const text = await response.text();
  assert.ok(response.ok, `${path} answered ${response.status}: ${text.slice(0, 500)}`);
  return JSON.parse(text);
}
async function until(what, seconds, look) {
  for (const end = Date.now() + seconds * 1000; Date.now() < end; await pause(200)) {
    assert.ok(!ended, "the server stopped");
    const found = await look();
    if (found) return found;
  }
  assert.fail(`${what} took longer than ${seconds} seconds`);
}

/** What each stand-in says it used, and whether it was added to the project's total. */
function checkTokens(tool, before, { project, last }) {
  const programs = { claude: [240, 200, 57], codex: [1000, 800, 50], antigravity: [1000, 700, 60] };
  // a service counts every round on its own
  const each = programs[tool] ?? [1240, 200, 57];
  const rounds = programs[tool] ? 1 : last.input / each[0];
  assert.ok(Number.isInteger(rounds) && rounds > 0, `${tool}: ${JSON.stringify(last)}`);
  assert.deepEqual([last.input, last.cached, last.output], each.map((n) => n * rounds), tool);
  for (const kind of ["input", "cached", "output"]) assert.equal(project[kind], before[kind] + last[kind], `${tool}: ${kind} of the whole project`);
}

/** Send a chat message that makes the tool do these calls, and read what each call answered. */
async function chat(tool, words, calls) {
  const before = (await call("/api/chat")).used;
  await call("/api/chat", { tool, text: `${words}\nCALL ${JSON.stringify(calls)}` });
  const { messages, used } = await until(`${tool}'s answer`, 120, async () => {
    const now = await call("/api/chat");
    return !now.working && now;
  });
  const last = messages.at(-1);
  assert.equal(last.from, "assistant", JSON.stringify(last));
  assert.equal(last.by, tool);
  checkTokens(tool, before.project, used);
  const answers = JSON.parse(last.text);
  answers.forEach((a) => step(`${tool}: ${a.tool} ${a.refused ? "refused" : a.isError ? `said no: ${a.text[0]}` : "worked"}`));
  return answers;
}
const works = (answers) => {
  for (const a of answers) assert.equal(a.isError, false, `${a.tool}: ${a.text}`);
  return answers.map((a) => a.text.map((t) => { try { return JSON.parse(t); } catch { return t; } })[0]);
};

async function exportVideo(name, more = {}) {
  const started = Date.now();
  const { job, device } = await call("/api/exports", { name, width: 1080, height: 1920, fps: 30, level_sound: true, srt: false, device: "cpu", ...more });
  const report = await until(`the export of ${name}`, 400, async () => {
    const failed = (await call("/api/state")).jobs.find((j) => j.id === job && j.finished && !j.result?.path);
    assert.ok(!failed, JSON.stringify(failed));
    return (await call("/api/exports"))[job];
  });
  assert.equal(device, more.device ?? "cpu");
  const { result } = (await call("/api/state")).jobs.find((j) => j.id === job);
  step(`${name}: ${((Date.now() - started) / 1000).toFixed(1)} s with its check. ${JSON.stringify(result)}`);
  const file = Buffer.from(await (await fetch(`${SERVER}/api/exports/${job}/file`)).arrayBuffer());
  writeFileSync(join(results, `${name}.${more.format === "prores" ? "mov" : "mp4"}`), file);
  step(`${name}: ${(file.length / 1e6).toFixed(1)} MB, check says ${report.result}: ${report.findings.map((f) => `${f.level} ${f.about}`).join(", ")}`);
  assert.notEqual(report.result, "fail", JSON.stringify(report.findings));
  const kept = (await call("/api/exports/files")).files.find((f) => f.bytes === file.length);
  assert.equal(kept?.report?.result, report.result, "the finished video is not among the earlier exports with its check");
  return file;
}
async function picture(name, seconds) {
  const response = await fetch(`${SERVER}/api/frame?t=${seconds * 254016000000}&w=540`);
  assert.equal(response.status, 200);
  writeFileSync(join(results, `${name}.jpg`), Buffer.from(await response.arrayBuffer()));
}

// ---- materials ----
/** A photo-like picture: a sky, a hill and a sun. */
function png(width, height) {
  const chunk = (type, data) => {
    const body = Buffer.concat([Buffer.from(type), data]);
    const out = Buffer.alloc(body.length + 8);
    out.writeUInt32BE(data.length);
    body.copy(out, 4);
    out.writeUInt32BE(crc32(body), body.length + 4);
    return out;
  };
  const rows = Buffer.alloc((width * 3 + 1) * height);
  for (let y = 0; y < height; y++)
    for (let x = 0; x < width; x++) {
      const at = y * (width * 3 + 1) + 1 + x * 3;
      const sun = Math.hypot(x - width * 0.7, y - height * 0.25) < width * 0.12;
      const hill = y > height * (0.7 + 0.08 * Math.sin((x / width) * 5));
      const [r, g, b] = sun ? [250, 215, 120] : hill ? [60, 110, 70 + (x % 7)] : [90 + (60 * y) / height, 130 + (50 * y) / height, 190];
      rows.set([r, g, b], at);
    }
  const head = Buffer.alloc(13);
  head.writeUInt32BE(width, 0);
  head.writeUInt32BE(height, 4);
  head.set([8, 2, 0, 0, 0], 8);
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", head), chunk("IDAT", deflateSync(rows)), chunk("IEND", Buffer.alloc(0))]);
}
/** Music with a beat twice a second. */
function wav(seconds) {
  const rate = 48000;
  const out = Buffer.alloc(44 + rate * seconds * 2);
  out.write("RIFF", 0), out.writeUInt32LE(out.length - 8, 4), out.write("WAVEfmt ", 8), out.writeUInt32LE(16, 16), out.writeUInt16LE(1, 20), out.writeUInt16LE(1, 22);
  out.writeUInt32LE(rate, 24), out.writeUInt32LE(rate * 2, 28), out.writeUInt16LE(2, 32), out.writeUInt16LE(16, 34), out.write("data", 36), out.writeUInt32LE(out.length - 44, 40);
  for (let i = 0; i < rate * seconds; i++) {
    const t = i / rate;
    const drum = Math.exp(-(t % 0.5) * 18) * Math.sin(2 * Math.PI * 70 * t);
    const tune = 0.25 * Math.sin(2 * Math.PI * (220 + 55 * (Math.floor(t) % 4)) * t);
    out.writeInt16LE(Math.round(14000 * (drum * 0.7 + tune)), 44 + i * 2);
  }
  return out;
}
const upload = async (kind, name, bytes) => (await call(`/api/materials/${kind}?name=${name}`, bytes, "application/octet-stream")).item;

try {
  await running();
  const { tools } = await call("/api/agents");
  assert.deepEqual(tools.map((t) => [t.id, t.installed, t.signedIn]), [["claude", true, true], ["codex", true, true], ["antigravity", true, true]]);

  // ---- Claude Code: a short from a photo and music ----
  await call("/api/projects", { name: "Chat test", width: 1080, height: 1920, fps: 30 });
  assert.equal((await call("/api/chat")).tool, null, "an empty chat has no AI yet");
  const photo = await upload("image", "photo.png", png(1080, 1920));
  const music = await upload("music", "beat.wav", wav(12));
  step("materials added");

  const place = (item) => ({ tool: "recipe", args: { version: "now", recipe: "place", item } });
  const [planned, tooEarly] = await chat("claude", "Make a short from my photo", [
    { tool: "propose_plan", args: { summary: "Photo with a name banner", shots: [{ start: 0, end: 5, picture: "The photo", sound: "The beat" }] } },
    place(photo),
  ]);
  assert.equal(planned.isError, false);
  assert.equal(tooEarly.isError, true, "an edit went through before the plan was approved");
  assert.equal((await call("/api/state")).sequence.duration, 0);

  await call("/api/notes/plan", { approved: true });
  const recipe = (name, args) => ({ tool: "recipe", args: { version: "now", recipe: name, ...args } });
  const studied = works(
    await chat("claude", "I approve the plan", [
      { tool: "study_material", args: { item: music } },
      place(photo),
      place(music),
    ]),
  );
  assert.ok(studied[0].bpm > 100 && studied[0].bpm < 140, `the tempo is 120, but ${studied[0].bpm} was found`);
  const timeline = JSON.parse((await chat("claude", "Look", [{ tool: "get_project" }]))[0].text[0]);
  const shot = timeline.video[0].clips[0];
  assert.equal(shot.item, photo);
  const sound = timeline.audio.flatMap((t) => t.clips)[0];
  assert.equal(sound.item, music);
  works(
    await chat("claude", "Add the graphics", [
      { tool: "edit", args: { version: "now", label: "End the music with the picture", edits: [{ id: "timeline.trim", params: { clip: sound.clip, edge: "out", delta: Math.round((shot.end - sound.end) * 254016000000) } }] } },
      recipe("lower_third", { title: "Asha Rao", subtitle: "Trail guide", start: 0.5, seconds: 3 }),
      recipe("counter", { from: 0, to: 1250, suffix: " m", start: 1, seconds: 3 }),
      recipe("progress_bar", {}),
    ]),
  );

  // Pioneer: what the person says is noted, becomes a lesson, and reaches the next project
  const taste = async (tool, text = "Look") => JSON.parse((await chat(tool, text, [{ tool: "get_project" }]))[0].text[0]).taste;
  const noticed = await taste("claude", "The banners are always yellow, please. And I don't like slow moves.");
  assert.ok(noticed.notStudied.some((h) => h.text.startsWith("The banners are always yellow")), JSON.stringify(noticed));
  // sent straight to the tools: in this test, a chat message would hold the invented words too
  const lessons = [
    { kind: "rule", topic: "graphics", text: "Name banners are yellow", said: ["the banners are always yellow"] },
    { kind: "dislike", topic: "motion", text: "Moves are quick, never slow", said: ["I don't like slow moves"] },
    { kind: "rule", topic: "colour", text: "Everything is pink", said: ["words nobody ever said"] },
  ];
  const { result: saved } = await call("/mcp", { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "learn_taste", arguments: { lessons } } });
  assert.equal(saved.isError, false, JSON.stringify(saved));
  const learned = JSON.parse(saved.content[0].text);
  assert.deepEqual(learned.lessons.map((l) => l.sure), [true, false, false], "only an always in the person's own words is sure at once");
  await until("the lessons in the chat", 5, async () => (await call("/api/chat")).messages.some((m) => m.from === "learned" && m.lessons.length === 3));
  assert.ok(!(await taste("claude")).notStudied.some((h) => h.text.includes("yellow")), "it is learned from only once");
  const pink = (await call("/api/taste")).lessons.find((l) => l.text.includes("pink"));
  await call("/api/taste", { remove: pink.id });
  const [refused] = await chat("claude", "Again", [{ tool: "learn_taste", args: { lessons: [{ kind: "rule", topic: "colour", text: "everything is pink!", said: [] }] } }]);
  assert.equal(refused.isError, true, "a removed lesson came back");
  step("pioneer learned from the person's words, and forgot what they removed");
  const [, compared] = await chat("claude", "Check your work", [{ tool: "check_edit" }, { tool: "compare", args: { second: 2 } }, { tool: "look", args: { seconds: [1, 2] } }, { tool: "listen", args: { start: 0, seconds: 4 } }]);
  assert.equal(compared.pictures, 2);
  await picture("claude-2s", 2);
  await picture("claude-4s", 3.4);

  // the written skills are there to read
  const [skills, skill] = works(await chat("claude", "Read how to do it", [{ tool: "find_skills", args: { job: "name banner" } }, { tool: "read_skill", args: { names: ["F37", "f43-safe-areas", "god"] } }]));
  assert.ok(skills.skills.some((s) => s.name === "f37-name-banners"), JSON.stringify(skills));
  assert.match(JSON.stringify(skill), /Lower thirds/);

  // the brief grows with what the person says
  works(await chat("claude", "It is for Instagram", [{ tool: "save_brief", args: { goal: "Book a walk" } }, { tool: "save_brief", args: { platform: "Instagram Reels" } }]));
  assert.deepEqual((await call("/api/notes")).brief, { goal: "Book a walk", audience: "", platform: "Instagram Reels", length: "", style: "" });

  // an old version is refused, and a group of edits that fails halfway changes nothing
  const before = (await call("/api/state")).version;
  const [old, half] = await chat("claude", "Break it", [
    { tool: "edit", args: { version: "0.0", label: "Old", edits: [{ id: "timeline.delete", params: { clips: [shot.clip] } }] } },
    { tool: "edit", args: { version: "now", label: "Half", edits: [{ id: "timeline.delete", params: { clips: [shot.clip] } }, { id: "timeline.trim", params: { clip: 999999, edge: "in", delta: 1 } }] } },
  ]);
  assert.ok(old.isError && half.isError);
  assert.equal((await call("/api/state")).sequence.video[0].items.length, 1, "half an edit stayed");
  step(`safe edits hold (version ${before})`);

  // an edit can't write or read a file of its own choice, and another website can't load our pictures
  const mine = join(home, "mine.png");
  writeFileSync(mine, "mine");
  const tries = await chat("claude", "Save it there", [
    { tool: "edit", args: { version: "now", label: "Write", edits: [{ id: "graphics.template.thumbnail", params: { template: "builtin:lower-third-slab", path: mine } }] } },
    { tool: "edit", args: { version: "now", label: "Read", edits: [{ id: "lumetri.setLook", params: { clip: shot.clip, path: mine } }] } },
  ]);
  assert.ok(tries.every((t) => t.isError), JSON.stringify(tries));
  assert.equal(readFileSync(mine, "utf8"), "mine");
  const elsewhere = await fetch(`${SERVER}/api/frame`, { headers: { "sec-fetch-site": "cross-site" } });
  assert.equal(elsewhere.status, 403);
  step("files outside the project and other websites are kept out");

  const scopes = await call(`/api/scopes?t=${254016000000}`);
  assert.equal(scopes.histogram.y.length, 256);
  assert.equal(Object.keys(scopes.parade.traces).length, 3);
  const short = await exportVideo("short");
  const mostly = Object.fromEntries((await call("/api/taste")).mostUsed.map((u) => [u.setting, u.value]));
  assert.equal(mostly.shape, "vertical 1080 x 1920", JSON.stringify(mostly));
  assert.equal(mostly.music, "with music");
  assert.match(mostly.export, /^H264, \d+ x \d+/);

  // ---- the services that need a key ----
  await call("/api/agents/custom", { address: `${service.address}/v1`, key: "not-a-real-key", model: "pretend-1" });
  await call("/api/agents/claudeapi", { key: "not-a-real-key" });
  assert.deepEqual((await call("/api/agents/custom/models")).models.map((m) => m.id), ["pretend-1"]);
  assert.ok(!JSON.stringify(await call("/api/agents")).includes("not-a-real-key"), "a key was sent to the browser");
  for (const tool of ["custom", "claudeapi"]) {
    const [, banner] = works(
      await chat(tool, "Add my name", [
        { tool: "read_skill", args: { names: ["F37", "F43"] } },
        recipe("lower_third", { title: tool, subtitle: "Trail guide", start: 3.6, seconds: 1 }),
        { tool: "look", args: { seconds: [4] } },
      ]),
    );
    assert.ok(banner.added.length > 0, JSON.stringify(banner));
    const [missing] = await chat(tool, "Look at something that isn't there", [{ tool: "study_material", args: { item: 987654 } }]);
    assert.equal(missing.isError, true);
    await call("/api/command", { id: "edit.undo", params: {} });
  }
  assert.deepEqual(service.problems, []);
  assert.ok((await taste("claude")).notStudied.some((h) => h.person === "did" && h.text.startsWith("took back your edit: ")), "an edit the person took back was not noticed");

  // ---- delete a material: it leaves the list and every video, and undo brings it back ----
  const spare = await upload("voiceover", "spare.wav", wav(2));
  works(await chat("claude", "Use it", [place(spare)]));
  const uses = async (item) => {
    const { sequence, project } = await call("/api/state");
    return [[...sequence.video, ...sequence.audio].flatMap((t) => t.items).filter((c) => c.item === item).length, JSON.stringify(project).includes("spare.wav")];
  };
  const [clips] = await uses(spare);
  assert.ok(clips > 0);
  await call(`/api/items/${spare}/delete`, {});
  assert.deepEqual(await uses(spare), [0, false]);
  await call("/api/command", { id: "edit.undo", params: {} });
  assert.deepEqual(await uses(spare), [clips, true]);
  await call(`/api/items/${spare}/delete`, {});
  const again = await fetch(`${SERVER}/api/items/${spare}/delete`, { method: "POST", headers: { "content-type": "application/json" }, body: "{}" });
  assert.equal(again.status, 404);
  const kept = (await call("/api/chat")).messages.filter((m) => m.from === "edit");
  assert.ok(kept.some((m) => m.edit.label === "End the music with the picture"), "the edits are saved with the chat");
  step("a material was deleted, brought back and deleted again");

  // ---- a new chat forgets the words, but the project keeps its token count ----
  const counted = (await call("/api/chat")).used.project;
  const fresh = await call("/api/chat/new", {});
  assert.deepEqual([fresh.messages, fresh.used], [[], { project: counted, last: { input: 0, cached: 0, output: 0 } }]);
  const left = { kind: "session", group: "session", only: null, left: 88, resets: "2030-01-01T10:20:00+00:00" };
  assert.deepEqual(await call("/api/agents/claude/limit"), { limits: [left] });
  assert.deepEqual(await call("/api/agents/codex/limit"), { limits: null });
  const week = { kind: "weekly", group: "weekly", only: null, left: 75, resets: "2030-01-05T10:20:00Z" };
  assert.deepEqual(await call("/api/agents/antigravity/limit"), { limits: [{ ...left, left: 50, resets: "2030-01-01T10:20:00Z" }, week] });
  step(`the project used ${counted.input} input and ${counted.output} output tokens`);

  // ---- Codex: a second project that uses the first video as footage ----
  // numbers start again in every project, so a browser may not mix up their pictures
  const { opened } = await call("/api/state");
  await call("/api/projects", { name: "Codex test", width: 1920, height: 1080, fps: 30 });
  assert.notEqual((await call("/api/state")).opened, opened);
  assert.equal((await call("/api/chat")).used.project.input, 0, "a new project starts at 0");
  const remembered = (await taste("codex")).lessons.map((l) => l.text);
  assert.deepEqual(remembered, ["Name banners are yellow", "Moves are quick, never slow"], "another AI in another project knows the taste");
  const footage = await upload("video", "short.mp4", short);
  const made = works(
    await chat("codex", "Make a landscape video", [
      { tool: "study_material", args: { item: footage } },
      place(footage),
      recipe("callout", { mark: "circle", area: { x: 0.4, y: 0.3, width: 0.2, height: 0.3 }, start: 1, seconds: 2 }),
      recipe("bar_chart", { bars: [{ label: "May", value: 12 }, { label: "June", value: 30 }], start: 1, seconds: 3 }),
      recipe("smooth_gradients", {}),
      { tool: "look", args: { seconds: [2] } },
    ]),
  );
  assert.equal(made[0].picture.height, 1920);
  assert.equal(made[0].hasSound, true);
  await picture("codex-3s", 3);

  // ---- Antigravity joins the same project ----
  await call("/api/chat", { tool: "antigravity", text: `Run it\nCALL ${JSON.stringify([{ tool: "run_command" }, recipe("end_card", { title: "Never", seconds: 2 })])}` });
  const stopped = await until("Antigravity to be stopped", 30, async () => {
    const now = await call("/api/chat");
    return !now.working && now.messages;
  });
  assert.equal(stopped.at(-1).from, "problem", JSON.stringify(stopped.at(-1)));
  assert.match(stopped.at(-1).text, /run_command.*v-frames stopped it/);
  step("antigravity: stopped when it started a tool of its own");
  const ours = await chat("antigravity", "Finish it", [
    recipe("end_card", { title: "Follow for more", subtitle: "New trail every week", seconds: 2 }),
    { tool: "check_edit" },
  ]);
  works(ours);
  await picture("antigravity-end", 6);
  await exportVideo("landscape", { width: 1920, height: 1080, megabits: 20 });
  await exportVideo("master", { width: 1280, height: 720, format: "prores", level_sound: false });
  // the same video on the graphics card, where there is one
  const devices = await call("/api/render-devices");
  step(`graphics card: ${JSON.stringify(devices.gpu)}`);
  if (devices.gpuUsable) await exportVideo("landscape-gpu", { width: 1920, height: 1080, megabits: 20, device: "gpu" });

  // a vertical copy, and back to the original
  works(await chat("codex", "Make a vertical copy", [recipe("format", { width: 1080, height: 1920, copy: true })]));
  const { videos } = await call("/api/state");
  const [first, copy] = [videos.find((v) => !v.open), videos.find((v) => v.open)];
  assert.ok(videos.length === 2 && first && copy, JSON.stringify(videos));
  assert.equal((await call("/api/state")).sequence.settings.height, 1920);
  await call("/api/video", { item: first.item });
  assert.equal((await call("/api/state")).sequence.settings.height, 1080, "the original did not come back");
  step("a vertical copy was made, and the original opened again");
  assert.equal((await call("/api/scores", { project: "Chat test", stars: 4, why: "" })).average, 4);

  // ---- find footage, built-in sounds and credits ----
  works(await chat("codex", "Note what you see", [{ tool: "remember", args: { item: footage, second: 1, text: "Sun above a green hill", size: "wide" } }]));
  const [there] = works(await chat("codex", "Find the sun", [{ tool: "find_footage", args: { search: "sun hill" } }]));
  assert.deepEqual([there.moments[0]?.item, there.moments[0]?.second], [footage, 1], JSON.stringify(there));
  assert.equal((await call("/api/footage?name=submarine")).moments.length, 0);
  const soundClips = async () => (await call("/api/state")).sequence.audio.flatMap((t) => t.items).length;
  const quiet = await soundClips();
  works(await chat("codex", "A sound when the circle comes", [recipe("sound_effect", { sound: "whoosh", at: [1, 4] })]));
  assert.equal(await soundClips(), quiet + 2);
  await call("/api/notes/source", { item: footage, source: { origin: "Pocket TTS, voice Alba", licence: "", madeWithAi: true } });
  assert.deepEqual((await call("/api/review")).credits, ["Voice by Alba MacKenna (CC BY 4.0)"]);
  const { voices } = await call("/api/voices");
  assert.ok(voices.length > 20 && !voices.some((v) => ["cosette", "jean", "juergen", "rafael"].includes(v.id)), "a voice without the right licence is offered");
  step("footage was found, sounds were placed, and the credit is named");

  // ---- music and sounds from words, and never two jobs on the graphics card ----
  assert.ok((await call("/api/sounds")).kinds.every((k) => k.ready), "the sound maker was not found");
  await refuses("/api/sounds/make", { kind: "effect", text: "a door", seconds: 60 }, 400);
  const tune = await call("/api/sounds/make", { kind: "music", text: "Warm lo-fi jazz", seconds: 10, bpm: 80 });
  assert.equal(tune.kind, "music", JSON.stringify(tune));
  const cafe = await call("/api/sounds/make", { kind: "ambience", text: "A quiet cafe", seconds: 5, place: 0 });
  const cup = await call("/api/sounds/make", { kind: "effect", text: "A cup on a table", seconds: 2, place: 254016000000 });
  assert.equal(cup.placed.results.time, 254016000000, "an effect did not stay on its moment");
  assert.notEqual(cup.placed.results.track, cafe.placed.results.track);
  const { sources } = await call("/api/notes");
  assert.ok(sources[tune.item].madeWithAi && sources[tune.item].origin.startsWith("ACE-Step") && sources[cup.item].licence.includes("Apache"), JSON.stringify(sources));
  const [byChat] = works(await chat("codex", "Make the sound of rain", [{ tool: "make_sound", args: { kind: "ambience", text: "Gentle rain", seconds: 5 } }]));
  assert.equal(byChat.kind, "sound", JSON.stringify(byChat));
  // while a sound is made, an export has to wait; an export frees the card first, and then a sound has to wait
  const waiting = call("/api/sounds/make", { kind: "effect", text: "slow thunder", seconds: 2 });
  await pause(700);
  const small = { name: "beside", width: 1080, height: 1920, fps: 30, level_sound: false, srt: false, device: "cpu" };
  await refuses("/api/exports", small, 409);
  await waiting;
  const { job: beside } = await call("/api/exports", small);
  await refuses("/api/sounds/make", { kind: "effect", text: "a door", seconds: 2 }, 409);
  await until("the export beside a sound", 200, async () => (await call("/api/state")).jobs.find((j) => j.id === beside && j.finished));
  await call("/api/sounds/make", { kind: "effect", text: "a door", seconds: 2 });
  for (const clip of [cafe, cup]) await call("/api/items/" + clip.item + "/delete", {});
  assert.equal(await soundClips(), quiet + 2);
  step("music and sounds were made from words, and took turns with an export");

  // ---- a limit on what one message may cost ----
  await call("/api/agents/custom", { limit: 1000 });
  service.newChat();
  await call("/api/chat", { tool: "custom", text: `Look\nCALL ${JSON.stringify([{ tool: "get_project" }])}` });
  const over = await until("the limit", 60, async () => {
    const now = await call("/api/chat");
    return !now.working && now.messages.at(-1);
  });
  assert.equal(over.from, "problem", JSON.stringify(over));
  assert.match(over.text, /Your limit is 1000/);
  await call("/api/agents/custom", { limit: 0 });
  step("a message stopped at the token limit");

  // ---- versions, names and deleted projects ----
  const versions = () => call(`/api/projects/versions?name=${encodeURIComponent("Codex test")}`);
  await call("/api/projects/versions/keep", { name: "Cut approved" });
  works(await chat("codex", "One more sound", [recipe("sound_effect", { sound: "ding", at: [2] })]));
  assert.equal(await soundClips(), quiet + 3);
  const approved = (await versions()).find((v) => v.why === "Cut approved");
  assert.equal(approved?.named, true, JSON.stringify(await versions()));
  await call("/api/projects/versions", { name: "Codex test", id: approved.id });
  assert.equal(await soundClips(), quiet + 2, "going back did not bring the earlier version");

  await call("/api/projects/rename", { name: "Codex test", to: "Trail film" });
  assert.equal((await call("/api/state")).project.name, "Trail film");
  assert.ok((await call("/api/chat")).messages.length > 5, "the chat did not move with the new name");
  await refuses("/api/projects/rename", { name: "Trail film", to: "Chat test" }, 400);
  await call("/api/projects/delete", { name: "Chat test" });
  assert.ok(!JSON.stringify(await call("/api/projects")).includes("Chat test"));
  const gone = JSON.stringify(await call("/api/projects/deleted"));
  assert.ok(gone.includes("Chat test"), gone);
  const { id: goneId } = JSON.parse(gone).find((p) => p.name === "Chat test");
  await call(`/api/projects/deleted/${goneId}/restore`, {});
  await call("/api/projects/open", { name: "Chat test" });
  assert.equal((await call("/api/state")).sequence.video[0].items.length, 1, "the project came back without its clips");
  step("a version, a new name, a delete and a restore all held");

  // ---- the power goes out ----
  await call("/api/projects/open", { name: "Trail film" });
  works(await chat("codex", "A last sound", [recipe("sound_effect", { sound: "pop", at: [3] })]));
  await pause(3500);
  server.kill("SIGKILL");
  while (!ended) await pause(50);
  startServer();
  await running();
  const back = await call("/api/state");
  assert.equal(back.project.name, "Trail film");
  assert.equal(await soundClips(), quiet + 3, "the last edit was lost in the crash");
  const { files } = await call("/api/exports/files");
  assert.ok(files.length >= 3 && files.every((f) => f.opens), JSON.stringify(files));
  await call(`/api/exports/files/${encodeURIComponent(files[0].name)}/delete`, {});
  assert.equal((await call("/api/exports/files")).files.length, files.length - 1);
  step("everything was there after a crash");
  step("all of it works");
} finally {
  service.close();
  server.kill("SIGINT");
  await pause(1500);
  if (!ended) server.kill("SIGKILL");
}
