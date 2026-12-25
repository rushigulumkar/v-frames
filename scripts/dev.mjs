// `npm run dev`: starts the Rust server and the web app together. Ctrl+C stops both.
// The same on Windows, macOS and Linux.
import { spawn, spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { connect } from "node:net";
import { homedir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));
const serverFolder = join(root, "server");
const webFolder = join(root, "web");
const next = join(webFolder, "node_modules", "next", "dist", "bin", "next");
const { platform } = process;
const say = (text) => console.log(`\n[v-frames] ${text}\n`);
const stop = (text) => {
  say(text);
  process.exit(1);
};
const works = (program, ...args) => spawnSync(program, args, { stdio: "ignore" }).status === 0;

const inUse = (port) =>
  new Promise((done) => {
    const socket = connect({ port, host: "127.0.0.1" });
    socket.once("connect", () => (socket.destroy(), done(true)));
    socket.once("error", () => done(false));
    // Linux inside Windows can leave a free port without an answer for minutes
    socket.setTimeout(1000, () => (socket.destroy(), done(false)));
  });

/** Cargo from PATH, or from where rustup puts it: a terminal opened before the install misses it. */
function findCargo() {
  const installed = join(homedir(), ".cargo", "bin", platform === "win32" ? "cargo.exe" : "cargo");
  for (const cargo of ["cargo", installed]) {
    const { status, stdout } = spawnSync(cargo, ["--version"], { stdio: ["ignore", "pipe", "ignore"], encoding: "utf8" });
    const [, major, minor] = (status === 0 && /(\d+)\.(\d+)/.exec(stdout)) || [];
    if (major) return { cargo, version: `${major}.${minor}`, old: Number(major) === 1 && Number(minor) < 95 };
  }
  return null;
}

/** What still has to be installed before the server can be built, or null. */
function missing(rust) {
  const getRust = platform === "win32" ? "Get it from https://rustup.rs. The page shows the steps." : "Install it with:\n\n  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh";
  if (!rust && works("rustup", "--version")) return "rustup is installed, but no Rust yet. Get it with:\n\n  rustup default stable";
  if (!rust) return `Rust isn't installed, so the server can't start. ${getRust}`;
  if (rust.old) return `Rust ${rust.version} is too old: v-frames needs 1.95 or newer. If you have rustup, run \`rustup update stable\`. If not, remove this Rust first. ${getRust}`;
  if (platform === "darwin" && !works("xcode-select", "-p")) return "Apple's command line tools aren't installed, so the server can't be built. Install them with:\n\n  xcode-select --install";
  if (platform === "linux" && !works("cc", "--version")) {
    const install = [
      ["apt-get", "sudo apt install build-essential"],
      ["dnf", "sudo dnf install gcc gcc-c++ make"],
      ["pacman", "sudo pacman -S base-devel"],
      ["zypper", "sudo zypper install gcc gcc-c++ make"],
    ].find(([manager]) => works(manager, "--version"))?.[1];
    return `There is no C compiler, so the server can't be built. ${install ? `Install one with:\n\n  ${install}` : "Install gcc with your system's package manager."}`;
  }
  return null;
}

/** Windows refuses programs built on this computer while Smart App Control is on. */
function smartAppControl() {
  if (platform !== "win32") return false;
  const { stdout } = spawnSync("reg", ["query", "HKLM\\SYSTEM\\CurrentControlSet\\Control\\CI\\Policy", "/v", "VerifiedAndReputablePolicyState"], { encoding: "utf8" });
  return /0x1\s*$/.test(stdout?.trim() ?? "");
}

const whyItStopped =
  platform === "win32"
    ? "If it says that link.exe is missing, install the Visual Studio Build Tools with \"Desktop development with C++\" from https://visualstudio.microsoft.com/visual-cpp-build-tools/."
    : "";

const [nodeMajor, nodeMinor] = process.versions.node.split(".").map(Number);
if (nodeMajor < 20 || (nodeMajor === 20 && nodeMinor < 11)) stop(`Node.js ${process.versions.node} is too old: v-frames needs 20.11 or newer. Get it from https://nodejs.org.`);
if (await inUse(3012)) stop("Port 3012 is already in use. If v-frames is running, open http://localhost:3012. If not, close the other program.");
if (!existsSync(next)) {
  say("Getting the web app's parts. This happens once.");
  const npm = process.env.npm_execpath;
  const got = npm ? spawnSync(process.execPath, [npm, "install"], { cwd: webFolder, stdio: "inherit" }) : null;
  if (got?.status !== 0 || !existsSync(next)) stop("The web app's parts could not be installed. Run `npm install`, then `npm run dev` again.");
}

// In Linux inside Windows, the graphics card is only reached through this OpenGL driver, which has to be asked for.
const insideWindows = platform === "linux" && existsSync("/dev/dxg");
const graphics = insideWindows ? { GALLIUM_DRIVER: "d3d12", MESA_D3D12_DEFAULT_ADAPTER_NAME: "NVIDIA" } : {};

let server;
let stopping = false;
if (await inUse(3013)) {
  say("Using the server that is already running on port 3013.");
} else {
  const rust = findCargo();
  const problem = missing(rust);
  if (problem) stop(problem);
  if (smartAppControl()) say("Smart App Control is on in Windows. It blocks programs that were built on your own computer, so the server will probably not start. README.md says what you can do.");
  const built = existsSync(join(serverFolder, "target", "release", platform === "win32" ? "vframes-server.exe" : "vframes-server"));
  say(built ? "Starting the server." : "Building the server. This happens once and can take 10 to 30 minutes. You can open http://localhost:3012 now: the editor appears there when it is ready.");
  startServer(rust.cargo);
}

/** Builds and runs the server. One that worked and then crashed is started again, and opens the same project. */
function startServer(cargo, crashes = 0) {
  let worked = false;
  const look = setInterval(async () => (worked ||= await inUse(3013)) && clearInterval(look), 2000);
  server = spawn(cargo, ["run", "--release", "--locked"], { cwd: serverFolder, stdio: "inherit", env: { ...graphics, ...process.env } });
  server.once("exit", (code, signal) => {
    clearInterval(look);
    if (stopping || !(code || signal)) return;
    if (worked && crashes < 5) {
      say("The server stopped by surprise. Starting it again: your project opens as it was last saved.");
      return void setTimeout(() => stopping || startServer(cargo, crashes + 1), 1000);
    }
    say(`The server stopped. The reason is above. ${whyItStopped} Fix it, then run \`npm run dev\` again.`.replace("  ", " "));
  });
}

const web = spawn(process.execPath, [next, "dev", "-H", "127.0.0.1", "-p", "3012"], { cwd: webFolder, stdio: "inherit" });
web.once("exit", (code) => {
  // after Ctrl+C the server stops by itself, once the project is saved
  if (!stopping) server?.kill();
  process.exitCode = code ?? 0;
});
// Ctrl+C reaches both by itself, so there is nothing to pass on.
process.on("SIGINT", () => (stopping = true));
process.on("SIGTERM", () => web.kill());
