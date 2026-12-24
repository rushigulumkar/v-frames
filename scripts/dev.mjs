// `npm run dev`: starts the Rust server and the web app together. Ctrl+C stops both.
import { spawn, spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { connect } from "node:net";
import { homedir } from "node:os";
import { join } from "node:path";

const root = join(import.meta.dirname, "..");
const next = join(root, "web", "node_modules", "next", "dist", "bin", "next");
const say = (text) => console.log(`\n[v-frames] ${text}\n`);

const inUse = (port) =>
  new Promise((done) => {
    const socket = connect({ port, host: "127.0.0.1" });
    socket.once("connect", () => (socket.destroy(), done(true)));
    socket.once("error", () => done(false));
  });

/** Cargo from PATH, or from where rustup puts it: a terminal opened before the install misses it. */
function findCargo() {
  const installed = join(homedir(), ".cargo", "bin", process.platform === "win32" ? "cargo.exe" : "cargo");
  return ["cargo", installed].find((cargo) => spawnSync(cargo, ["--version"], { stdio: "ignore" }).status === 0);
}

if (!existsSync(next)) {
  say("Run `npm install` first.");
  process.exit(1);
}
if (await inUse(3012)) {
  say("Port 3012 is already in use. If v-frames is running, open http://localhost:3012. If not, close the other program.");
  process.exit(1);
}

// In Linux inside Windows, the graphics card is only reached through this OpenGL driver, which has to be asked for.
const insideWindows = process.platform === "linux" && existsSync("/dev/dxg");
const graphics = insideWindows ? { GALLIUM_DRIVER: "d3d12", MESA_D3D12_DEFAULT_ADAPTER_NAME: "NVIDIA" } : {};

let server;
const cargo = findCargo();
if (await inUse(3013)) {
  say("Using the server that is already running on port 3013.");
} else if (cargo) {
  say("Starting the server. The first start downloads and builds it, which takes a while.");
  server = spawn(cargo, ["run", "--release"], { cwd: join(root, "server"), stdio: "inherit", env: { ...graphics, ...process.env } });
  server.once("exit", (code) => code && say("The server stopped. The reason is above. Fix it, then run `npm run dev` again."));
} else {
  say("Rust isn't installed, so the server can't start. Get it from https://rustup.rs. The page shows the steps.");
}

const web = spawn(process.execPath, [next, "dev", "-H", "127.0.0.1", "-p", "3012"], { cwd: join(root, "web"), stdio: "inherit" });
let stopping = false;
web.once("exit", (code) => {
  // after Ctrl+C the server stops by itself, once the project is saved
  if (!stopping) server?.kill();
  process.exitCode = code ?? 0;
});
// Ctrl+C reaches both by itself, so there is nothing to pass on.
process.on("SIGINT", () => (stopping = true));
process.on("SIGTERM", () => web.kill());
