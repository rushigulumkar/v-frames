// Does what a new user does: `npm run dev` in a fresh download, then opens v-frames in Chrome's,
// Firefox's and Safari's engine, makes a video and plays with both screens.
// Needs Playwright with its browsers. Any system: node tests/start.mjs <folder with Playwright> <folder for the pictures>
import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const [playwright, results] = process.argv.slice(2).map((p) => resolve(p));
const { chromium, firefox, webkit } = createRequire(join(playwright, "package.json"))("playwright");
const root = fileURLToPath(new URL("..", import.meta.url));
const windows = process.platform === "win32";
const pause = (ms) => new Promise((done) => setTimeout(done, ms));
const began = Date.now();
const step = (text) => console.log(`${((Date.now() - began) / 1000).toFixed(0).padStart(5)} s  ${text}`);
mkdirSync(results, { recursive: true });

const data = mkdtempSync(join(tmpdir(), "vframes-"));
const app = spawn("npm", ["run", "dev"], { cwd: root, stdio: "inherit", shell: windows, detached: !windows, env: { ...process.env, VFRAMES_DATA: data } });
let ended = false;
app.once("exit", () => (ended = true));
const stop = () => (windows ? spawnSync("taskkill", ["/PID", String(app.pid), "/T", "/F"]) : !ended && process.kill(-app.pid, "SIGINT"));

async function answers(address, minutes) {
  for (const end = Date.now() + minutes * 60_000; Date.now() < end; await pause(1000)) {
    assert.ok(!ended, "npm run dev stopped");
    if (await fetch(address).then((r) => r.ok, () => false)) return;
  }
  assert.fail(`${address} didn't answer in ${minutes} minutes`);
}

async function tryIn(engine, address) {
  const name = engine.name();
  const browser = await engine.launch();
  const page = await browser.newPage({ viewport: { width: 1360, height: 850 } });
  const problems = [];
  page.on("pageerror", (e) => problems.push(e.message));
  try {
    await page.goto(address);
    await page.getByRole("heading", { name: "What video do you want to make?" }).or(page.getByRole("button", { name: "New video" })).first().waitFor({ timeout: 120_000 });
    // the same requests the web app sends, then everything else by hand
    const project = `Test ${name} ${new URL(address).hostname.replaceAll(".", " ")}`;
    const made = await page.evaluate(async (project) => {
      const post = (path, body) => fetch(path, { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(body) }).then(async (r) => (r.ok ? r.json() : Promise.reject(new Error(await r.text()))));
      await post("/api/projects", { name: project, width: 1080, height: 1920, fps: 30 });
      const { version } = await (await fetch("/api/state")).json();
      return (await post("/api/recipe", { version, recipe: "lower_third", title: "Hello", start: 0, seconds: 2 })).added.length;
    }, project);
    assert.ok(made);
    await page.reload();
    await page.getByRole("heading", { name: project }).waitFor();
    await page.screenshot({ path: join(results, `${name}-chat.png`) });
    // these computers have no speech model, so dictation offers to get one. Some of the engines can't record.
    await page.getByRole("button", { name: "Dictate" }).click();
    const offer = page.getByRole("dialog", { name: "Speak instead of type" });
    await offer.or(page.getByText("This browser can’t record sound")).first().waitFor({ timeout: 15_000 });
    if (await offer.isVisible()) await page.keyboard.press("Escape");
    await offer.waitFor({ state: "hidden" });

    await page.getByRole("group", { name: "Screen" }).getByRole("button", { name: "Editor" }).click();
    await page.locator(".studio").waitFor();
    await page.waitForFunction(() => [...document.images].some((i) => i.src.includes("/api/frame") && i.naturalWidth > 0), undefined, { timeout: 30_000 });
    // a long panel scrolls by itself, the page around it never does
    for (const tab of ["Effects", "Materials"]) {
      await page.getByRole("tab", { name: tab, exact: true }).click();
      if (tab === "Effects") await page.getByRole("heading", { name: "Motion" }).waitFor();
      assert.equal(await page.evaluate(() => document.documentElement.scrollHeight - innerHeight), 0, `${tab} makes the page taller than the window`);
    }
    // a file goes straight from the browser to the server
    await page.getByLabel("Add images").setInputFiles({ name: "dot.png", mimeType: "image/png", buffer: Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==", "base64") });
    await page.waitForFunction(async () => JSON.stringify(await (await fetch("/api/state")).json()).includes("dot"), undefined, { timeout: 30_000 });
    const position = page.getByRole("slider", { name: "Position" });
    await page.getByRole("button", { name: "Play", exact: true }).click();
    // also without a sound card, which these computers often don't have
    await page.waitForFunction((slider) => Number(slider.value) > 0, await position.elementHandle(), { timeout: 15_000 });
    step(`${name}: plays`);
    await page.screenshot({ path: join(results, `${name}-editor.png`) });

    // the theme changes at once, and is still the same after a reload
    const ground = () => page.evaluate(() => getComputedStyle(document.body).backgroundColor);
    const change = page.getByRole("button", { name: "Change between light and dark" });
    const before = await ground();
    await change.click();
    const after = await ground();
    assert.deepEqual([before, after].sort(), ["rgb(21, 21, 21)", "rgb(244, 238, 219)"]);
    await page.reload();
    await change.waitFor();
    assert.equal(await ground(), after, "the theme was forgotten");
    await page.screenshot({ path: join(results, `${name}-theme.png`) });

    await page.getByRole("button", { name: "Export", exact: true }).first().click();
    await page.getByRole("button", { name: "Export video" }).waitFor();
    await page.locator('input[name="device"]:checked').waitFor({ state: "attached", timeout: 90_000 });
    await page.screenshot({ path: join(results, `${name}-export.png`) });
    assert.deepEqual(problems, [], `${name} reported errors`);
    step(`${name} ${browser.version()} at ${address}: works`);
  } catch (e) {
    await page.screenshot({ path: join(results, `${name}-problem.png`) }).catch(() => {});
    console.log(`${name}: ${problems.join("\n")}`);
    throw e;
  } finally {
    await browser.close();
  }
}

let code = 0;
try {
  await answers("http://127.0.0.1:3012", 5);
  step("the page answers");
  await answers("http://127.0.0.1:3013/api/health", 90);
  step("the server answers");
  console.log(JSON.stringify(await (await fetch("http://127.0.0.1:3013/api/render-devices")).json()));
  const failed = [];
  for (const [engine, address] of [[chromium, "http://localhost:3012"], [firefox, "http://localhost:3012"], [webkit, "http://localhost:3012"], [chromium, "http://127.0.0.1:3012"]]) {
    await tryIn(engine, address).catch((e) => (failed.push(engine.name()), console.error(e)));
  }
  assert.deepEqual(failed, [], "these browsers failed");
  step("all of it works");
} catch (e) {
  console.error(e);
  code = 1;
}
stop();
for (let i = 0; i < 20 && !ended; i++) await pause(500);
const left = await fetch("http://127.0.0.1:3013/api/health").then((r) => r.ok, () => false);
if (left) {
  console.error("the server still runs after npm run dev was stopped");
  code = 1;
}
process.exit(code);
