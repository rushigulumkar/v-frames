// Checks the skills in skills/ and writes their index, skills/README.md.
//
//   node scripts/skills.mjs           check everything, change nothing
//   node scripts/skills.mjs --write   write the index first
//
// Command, effect and tool names inside the skills are checked by `cargo test`, against the engine itself.
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const root = join(import.meta.dirname, "..");
const folder = join(root, "skills");
const factors = readFileSync(join(root, "docs", "VIDEO-EDITING-FACTORS.md"), "utf8");
const SECTIONS = ["Goal", "When to use it", "Look first", "Steps", "What separates good from poor", "Check", "Limits today", "Done when", "Related skills"];
/** The editing categories, in the order of the factors. A skill without a factor belongs to one of them. */
const CATEGORIES = [...factors.split("## Part 2: Editing factors")[1].matchAll(/^### (.+) \(F\d\d to F\d\d\)$/gm)].map((m) => m[1]);
const problems = [];

const skills = readdirSync(folder, { withFileTypes: true })
  .filter((entry) => entry.isDirectory())
  .map(({ name }) => {
    const text = readFileSync(join(folder, name, "SKILL.md"), "utf8").replaceAll("\r\n", "\n");
    const bad = (what) => problems.push(`${name}: ${what}`);
    const head = text.match(/^---\nname: (.+)\ndescription: (".+")\n---\n\n# (?:([FH]\d\d) · )?(.+)\n/);
    if (!head) return bad("the top of the file has the wrong form");
    const [, id, quoted, factor, title] = head;
    const about = JSON.parse(quoted);
    if (id !== name) bad("the name differs from the folder");
    if (about.length < 60 || about.length > 400 || !/\bUse\b|\bRead\b/.test(about)) bad("the description must say what it does and when to use it, in 60 to 400 letters");
    if (factor && !name.startsWith(`${factor.toLowerCase()}-`)) bad("the folder doesn't start with its factor");
    const category = text.match(/^Category: (.+)$/m)?.[1];
    if (category && (factor || !CATEGORIES.includes(category))) bad(`"${category}" is not a category for it`);
    if (factor || category) {
      const found = [...text.matchAll(/^## (.+)$/gm)].map((m) => m[1]);
      for (const wanted of SECTIONS) if (!found.includes(wanted)) bad(`"${wanted}" is missing`);
      if (!found.some((s) => s.startsWith("Starting values"))) bad(`"Starting values" is missing`);
      if (found.length !== new Set(found).size) bad("a section appears twice");
    }
    for (const [, link] of text.matchAll(/\]\((\.\.[^)]+)\)/g)) if (!existsSync(join(folder, name, link))) bad(`the link ${link} goes nowhere`);
    for (const [, code] of text.matchAll(/\b([FH]\d\d)\b/g)) if (!factors.includes(`| ${code} |`)) bad(`${code} is not a factor`);
    for (const table of text.match(/(?:^\|.*\|\n)+/gm) ?? []) {
      const cells = table.trim().split("\n").map((row) => row.split("|").length);
      if (new Set(cells).size > 1) bad("a table has rows of different lengths");
    }
    const words = text.split(/\s+/).length;
    const most = name === "god" ? 3000 : 1200;
    if (words < 250 || words > most) bad(`${words} words; keep it between 250 and ${most}`);
    return { name, about, factor, category, title, words };
  })
  .filter(Boolean);

const wanted = [...factors.matchAll(/^\| ([FH]\d\d) \|/gm)].map((m) => m[1]);
for (const code of new Set(wanted)) {
  const count = skills.filter((s) => s.factor === code).length;
  if (count !== 1) problems.push(`${code} has ${count} skills instead of 1`);
}

const list = (letter) => skills.filter((s) => s.factor?.startsWith(letter)).map((s) => `| ${s.factor} | [${s.title}](${s.name}/SKILL.md) | ${s.about} |`).join("\n");
const motion = CATEGORIES.flatMap((category) => skills.filter((s) => s.category === category).map((s) => `| ${category} | [${s.title}](${s.name}/SKILL.md) | ${s.about} |`)).join("\n");
const index = `# Skills

One skill for each factor in [VIDEO-EDITING-FACTORS.md](../docs/VIDEO-EDITING-FACTORS.md), one with the shared basics, one operator that leads them all, one that learns the person's taste, one for design themes, one for free media, and one for references. More skills, sorted into the same categories, cover whole kinds of video and animated scenes. Each of these skills says when to use a technique, what to look at first, which steps to take, sensible starting values for long and short videos, what separates good work from poor work, how to check it, and what v-frames can't do yet.

**[God, the operator](god/SKILL.md)** is the one the person talks to. It sorts the request, chooses the skills the job needs, runs the stages and checks the quality. Every AI in the chat starts with it, with Pioneer and with the [working basics](basics/SKILL.md), and reads the others when God calls for them.

**[Pioneer, the keeper of taste](pioneer/SKILL.md)** learns from every session what the person likes and dislikes and which settings they mostly use, and gives it to God for the next video. The skill holds the method. What it learned about you is never written here: it stays on your computer, in \`data/taste.json\`.

**[Free media](free-media/SKILL.md)** says how to find free videos, pictures, music and sounds that need no paid licence and no credit, and have no watermark. **[References](references/SKILL.md)** says how to learn a style from reference pictures and videos without copying them.

The AI tools in the chat find them with \`find_skills\` and read them with \`read_skill\`. People can read them here.

Starting values are places to begin, not laws. Command names are checked against the engine whenever the code is tested. The advice itself is editing experience written down, not measured results: change it when your own videos teach you better.

This page is written by \`node scripts/skills.mjs --write\`. Change the skills, not this page.

## Editing factors

| Factor | Skill | What it does and when to use it |
|---|---|---|
${list("F")}

## Kinds of video and animated scenes

| Category | Skill | What it does and when to use it |
|---|---|---|
${motion}

The ideas for these come from [motion-skills](https://github.com/iart-ai/motion-skills) by iart.ai (MIT licence, © 2026 iart.ai). They were chosen, tested and written anew for the commands v-frames has.

## Harness factors

| Factor | Skill | What it does and when to use it |
|---|---|---|
${list("H")}
`;
const page = join(folder, "README.md");
if (process.argv.includes("--write")) writeFileSync(page, index);
else if (!existsSync(page) || readFileSync(page, "utf8").replaceAll("\r\n", "\n") !== index) problems.push("skills/README.md is out of date: run node scripts/skills.mjs --write");

for (const problem of problems) console.error(problem);
const words = skills.map((s) => s.words);
console.log(`${skills.length} skills, ${words.reduce((a, b) => a + b, 0)} words, ${Math.min(...words)} to ${Math.max(...words)} each, ${problems.length} problems`);
process.exitCode = problems.length ? 1 : 0;
