// Checks the licence of every library v-frames uses, and writes THIRD-PARTY-NOTICES.txt.
//
//   node scripts/licences.mjs           check everything, change nothing
//   node scripts/licences.mjs --write   write the file first (needs `npm install` to have run)
//
// Needs Rust, because `cargo` knows which libraries the server is built from.
import { spawnSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

const root = join(import.meta.dirname, "..");
const file = join(root, "THIRD-PARTY-NOTICES.txt");

/** Licences that allow use, change and sale, beside code under MIT. The first ones are chosen first. */
const FREE = [
  "MIT", "Apache-2.0", "Apache-2.0 WITH LLVM-exception", "ISC", "BSD-2-Clause", "BSD-3-Clause", "Zlib", "0BSD", "MIT-0", "Unlicense", "CC0-1.0",
  "BSL-1.0", "Unicode-3.0", "IJG", "NCSA", "BlueOak-1.0.0", "CDLA-Permissive-2.0", "CC-BY-4.0", "OFL-1.1",
  // its own files stay under it, unchanged, with a link to their source: see the list in the file
  "MPL-2.0",
];
/**
 * Libraries with other terms, and why each one is fine here. Next.js can use sharp to shrink pictures.
 * v-frames has that turned off. npm gets it from its makers as a separate file; it isn't in this repository.
 */
const APART = { "@img/sharp": "a separate picture library that Next.js can load; not used by v-frames and not part of it" };

const problems = [];

/** `(MIT OR Apache-2.0) AND ISC` becomes the licences we follow, or null if there is one we can't. */
function follow(expression) {
  const words = expression.replaceAll("/", " OR ").replaceAll(/[()]/g, " $& ").trim().split(/\s+/);
  let at = 0;
  const one = () => {
    if (words[at] === "(") {
      at++;
      const inside = either();
      at++;
      return inside;
    }
    let id = words[at++];
    if (words[at] === "WITH") id += ` WITH ${words[(at += 2) - 1]}`;
    return FREE.includes(id) ? [id] : null;
  };
  const both = () => {
    let all = one();
    while (words[at] === "AND") {
      at++;
      const next = one();
      all = all && next && [...new Set([...all, ...next])];
    }
    return all;
  };
  const cost = (ids) => ids.reduce((sum, id) => sum + 1 + FREE.indexOf(id), 0);
  const either = () => {
    let best = both();
    while (words[at] === "OR") {
      at++;
      const next = both();
      if (next && (!best || cost(next) < cost(best))) best = next;
    }
    return best;
  };
  return either();
}

/** Every library the server is built from, on any system. Those that only its tests use are left out. */
function rust() {
  const run = spawnSync("cargo", ["metadata", "--locked", "--format-version", "1"], { cwd: join(root, "server"), encoding: "utf8", maxBuffer: 1 << 28 });
  if (run.status !== 0) throw new Error(`cargo metadata failed: ${run.error?.message ?? run.stderr}`);
  const { packages, resolve } = JSON.parse(run.stdout);
  const nodes = new Map(resolve.nodes.map((n) => [n.id, n]));
  const seen = new Set([resolve.root]);
  for (const id of seen) {
    for (const dep of nodes.get(id).deps) if (dep.dep_kinds.some((k) => k.kind !== "dev")) seen.add(dep.pkg);
  }
  return packages
    .filter((p) => seen.has(p.id) && !p.name.startsWith("vframes-"))
    .map((p) => ({
      name: p.name,
      version: p.version,
      licence: p.license ?? "",
      authors: p.authors.map((a) => a.split("<")[0].trim()).join(", "),
      link: p.source?.startsWith("registry") ? `https://crates.io/crates/${p.name}/${p.version}` : (p.repository ?? ""),
      folder: dirname(p.manifest_path),
      git: !p.source?.startsWith("registry"),
    }));
}

function web() {
  const { packages } = JSON.parse(readFileSync(join(root, "web", "package-lock.json"), "utf8"));
  return Object.entries(packages)
    .filter(([path]) => path)
    .map(([path, p]) => {
      const name = path.slice(path.lastIndexOf("node_modules/") + 13);
      return { name, version: p.version, licence: p.license ?? "", authors: "", link: `https://www.npmjs.com/package/${name}/v/${p.version}`, folder: join(root, "web", path), buildOnly: Boolean(p.dev) };
    });
}

const key = (p) => `${p.name} ${p.version}`;

function check(list) {
  for (const p of list) {
    const reason = Object.entries(APART).find(([start]) => p.name.startsWith(start));
    p.follows = follow(p.licence);
    if (p.follows) continue;
    if (reason) p.apart = reason[1];
    else problems.push(`${key(p)} has the licence "${p.licence || "none given"}". Use another library, or have its terms checked and add it to scripts/licences.mjs.`);
  }
  return list.filter((p) => p.follows || p.apart);
}

const read = (path) => readFileSync(path, "utf8").replaceAll("\r\n", "\n").trim();

function texts(folder) {
  if (!existsSync(folder)) return [];
  return readdirSync(folder)
    .filter((name) => /^(licen[sc]e|copying|copyright|notice|unlicense)/i.test(name) && statSync(join(folder, name)).isFile())
    .map((name) => ({ name, text: read(join(folder, name)) }))
    .filter((f) => f.text);
}

const isApache = (text) => /Apache License/.test(text) && /TERMS AND CONDITIONS FOR USE/.test(text);
const isMit = (text) => /Permission is hereby granted, free of charge/.test(text);
const plain = (text) => text.replaceAll(/\s+/g, " ").toLowerCase();

const MIT = `Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.`;

function write(list) {
  const groups = new Map();
  const add = (text, p) => {
    const id = plain(text);
    if (!groups.has(id)) groups.set(id, { text, names: new Set() });
    groups.get(id).names.add(typeof p === "string" ? p : key(p));
  };
  let apache = "";
  const bare = [];
  for (const p of list) {
    if (p.apart) continue;
    let found = texts(p.folder);
    // a library in a bigger project often keeps its licence at the top of that project
    for (let up = dirname(p.folder), n = 0; p.git && n < 3; up = dirname(up), n++) {
      const above = texts(up);
      if (!found.some((f) => !/^notice/i.test(f.name))) found = [...found, ...above];
      else if (above.length) found = [...found, ...above.filter((f) => /^notice/i.test(f.name))];
      if (existsSync(join(up, ".git"))) break;
    }
    const notices = found.filter((f) => /^notice/i.test(f.name));
    const licences = found.filter((f) => !/^notice/i.test(f.name));
    for (const f of notices) add(f.text, p);
    apache ||= licences.find((f) => isApache(f.text) && !isMit(f.text))?.text ?? "";
    const useful = licences.filter((f) => (p.follows.length === 1 && p.follows[0] === "MIT" ? isMit(f.text) : !(isApache(f.text) && !isMit(f.text))));
    for (const f of useful) add(f.text, p);
    p.shared = p.follows.some((id) => id.startsWith("Apache"));
    if (!useful.length && !p.shared) bare.push(p);
  }
  for (const p of bare) {
    if (/Apache-2\.0/.test(p.licence) && follow(p.licence.replaceAll("MIT", "none"))?.[0] === "Apache-2.0") {
      p.follows = ["Apache-2.0"];
      p.shared = true;
      continue;
    }
    // the same licence, word for word, came with another library
    const twin = list.find((o) => o !== p && !bare.includes(o) && o.follows?.[0] === p.follows[0] && (o.name.split("-")[0] === p.name.split("-")[0] || p.follows[0] === "MPL-2.0"));
    const text = twin && texts(twin.folder).find((f) => !/^notice/i.test(f.name) && !isApache(f.text))?.text;
    if (text) add(text, p);
    else if (p.follows[0] === "MIT") add(`Copyright (c) ${p.authors || `the authors of ${p.name}`}\n\n${MIT}`, p);
    else problems.push(`${key(p)}: no text of its licence (${p.licence}) was found`);
  }
  // the engine puts these fonts into the server
  const fonts = list.find((p) => p.name === "filmcraft-text");
  for (let up = fonts?.folder ?? root; up !== dirname(up); up = dirname(up)) {
    const folder = join(up, "assets", "fonts");
    if (!existsSync(folder)) continue;
    for (const name of readdirSync(folder)) {
      if (name.startsWith("OFL-")) add(read(join(folder, name)), `the font ${name.slice(4, -4)}`);
    }
    break;
  }
  // the design materials in server/assets
  const materials = join(root, "server", "assets");
  for (const name of readdirSync(join(materials, "licences"))) add(read(join(materials, "licences", name)), `the design material ${name.slice(0, -4)}`);
  for (const name of readdirSync(join(materials, "fonts"))) {
    if (name.endsWith(".txt")) add(read(join(materials, "fonts", name)), `the font ${name.replace(/-(OFL|LICENSE)\.txt$/, "")}`);
  }
  const line = "=".repeat(80);
  const row = (p) => `${key(p)}\n    ${p.apart ? `${p.licence}: ${p.apart}` : p.licence}\n    ${p.link}`;
  const order = (a, b) => (key(a) < key(b) ? -1 : 1);
  const sorted = [...groups.values()].map((g) => ({ ...g, names: [...g.names].sort() })).sort((a, b) => (a.names[0] < b.names[0] ? -1 : 1));
  const out = `THIRD-PARTY NOTICES

v-frames is under the MIT licence: see LICENSE. It is built with the libraries below. Each one
belongs to its authors and stays under its own licence. Where a library offers a choice, v-frames
uses it under MIT if that is offered, and otherwise under Apache-2.0.

If you give v-frames to others as a finished program, include this file.

Libraries under MPL-2.0 are used unchanged. Their source code is at the link beside each one.

This file is written by \`node scripts/licences.mjs --write\`. Don't change it by hand.

${line}
LIBRARIES IN THE SERVER
${line}

${list.filter((p) => !p.web).sort(order).map(row).join("\n")}

The Rust standard library
    MIT OR Apache-2.0
    https://github.com/rust-lang/rust

${line}
LIBRARIES IN THE WEB APP
${line}

${list.filter((p) => p.web).sort(order).map(row).join("\n")}

${line}
LICENCES AND NOTICES
${line}

${sorted.map((g) => `${g.names.join(", ")}\n${"-".repeat(80)}\n\n${g.text}\n`).join(`\n${line}\n`)}
${line}
Apache License 2.0, for: ${list.filter((p) => p.shared).map(key).sort().join(", ")}
${"-".repeat(80)}

${apache}
`;
  if (!apache) problems.push("The text of the Apache licence was not found");
  writeFileSync(file, out.replaceAll(/[ \t]+$/gm, ""));
}

const server = check(rust());
const app = check(web()).filter((p) => !p.buildOnly).map((p) => ({ ...p, web: true }));
const list = [...server, ...app];
if (process.argv.includes("--write")) write(list);
const written = existsSync(file) ? new Set(readFileSync(file, "utf8").split("\n")) : new Set();
const missing = list.filter((p) => !written.has(key(p)));
if (missing.length) problems.push(`THIRD-PARTY-NOTICES.txt lacks ${missing.slice(0, 8).map(key).join(", ")}${missing.length > 8 ? ` and ${missing.length - 8} more` : ""}. Run: node scripts/licences.mjs --write`);

if (problems.length) {
  // not `process.exit`, which can end before the text is out
  process.exitCode = 1;
  console.error(problems.join("\n"));
} else {
  console.log(`${server.length} libraries in the server and ${app.length} in the web app: every licence allows this use, and each one is in THIRD-PARTY-NOTICES.txt`);
}
