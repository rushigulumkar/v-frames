import { TICKS, type Bin, type BinItem, type Clip, type Kind, type Material, type ProjectState } from "./types";

/** Where the browser remembers the theme the person chose: "light" or "dark". */
export const THEME = "v-frames.theme";

/** `name` is the bin in the project, `shown` what the person reads if that differs. */
export const KINDS: { kind: Kind; name: string; shown?: string; one: string; accept: string }[] = [
  { kind: "video", name: "Videos", one: "video", accept: "video/*,.mkv,.mov,.mxf,.mts" },
  { kind: "image", name: "Images", one: "image", accept: "image/*" },
  { kind: "reference", name: "Reference videos", shown: "References", one: "reference", accept: "video/*,image/*,.mkv,.mov" },
  { kind: "voiceover", name: "Voiceovers", one: "voiceover", accept: "audio/*" },
  { kind: "music", name: "Music", one: "music track", accept: "audio/*" },
  { kind: "sound", name: "Sound effects", one: "sound effect", accept: "audio/*" },
];

/** What a file most likely is, from its type and name. Null for a file that can't be used. */
export function guessKind(file: File, byName = true): Kind | null {
  const name = file.name.toLowerCase();
  const is = (type: string, endings: RegExp) => file.type.startsWith(`${type}/`) || endings.test(name);
  const reference = byName && /(^|[^a-z])ref(erence)?s?([^a-z]|$)/.test(name) ? "reference" : null;
  if (is("image", /\.(png|jpe?g|webp|gif|bmp|tiff?|heic|avif)$/)) return reference ?? "image";
  if (is("video", /\.(mp4|mov|mkv|webm|avi|mxf|mts|m4v)$/)) return reference ?? "video";
  if (!is("audio", /\.(wav|mp3|m4a|aac|flac|ogg|opus|aiff?)$/)) return null;
  if (/voice|narrat|speech|(^|[^a-z])vo([^a-z]|$)/.test(name)) return "voiceover";
  return /sfx|effect|whoosh|click|(^|[^a-z])pop([^a-z]|$)/.test(name) ? "sound" : "music";
}

/** The longest message, with the text files in it. `server/src/agent/mod.rs` has the same number. */
export const MOST_TEXT = 100_000;

/** Files whose words go into the message, such as a prompt, a timeline or subtitles. */
export const isText = (file: File) => /\.(txt|md|csv|tsv|srt|vtt)$/i.test(file.name);

/** The words of a text file. Excel and Notepad don't always save as UTF-8. */
export async function readText(file: File) {
  const bytes = new Uint8Array(await file.arrayBuffer());
  const wide = bytes[0] === 0xff && bytes[1] === 0xfe ? "utf-16le" : bytes[0] === 0xfe && bytes[1] === 0xff ? "utf-16be" : null;
  if (wide) return new TextDecoder(wide).decode(bytes).trim();
  try {
    return new TextDecoder("utf-8", { fatal: true }).decode(bytes).trim();
  } catch {
    return new TextDecoder("windows-1252").decode(bytes).trim();
  }
}

/** A text file as it stands in a message. The chat shows it folded: see `Conversation.tsx`. */
export const asMessage = (name: string, words: string) => `[File: ${name}]\n${words}\n[End of file]`;

export const FORMATS = [
  { id: "short", name: "Short, 9:16", use: "Reels, Shorts and TikTok", width: 1080, height: 1920 },
  { id: "short4k", name: "Short 4K, 9:16", use: "Reels at the highest quality", width: 2160, height: 3840 },
  { id: "long", name: "Long, 16:9", use: "YouTube and websites", width: 1920, height: 1080 },
  { id: "long4k", name: "Long 4K, 16:9", use: "YouTube at the highest quality", width: 3840, height: 2160 },
] as const;

export const toTicks = (seconds: number) => Math.round(seconds * TICKS);
export const toSeconds = (ticks: number) => ticks / TICKS;
export const snap = (ticks: number, frame: number) => Math.max(0, Math.round(ticks / frame) * frame);

export function clock(ticks: number, frameTicks: number): string {
  const perSecond = Math.max(1, Math.round(TICKS / frameTicks));
  const frames = Math.round(ticks / frameTicks);
  const seconds = Math.floor(frames / perSecond);
  const two = (n: number) => String(n).padStart(2, "0");
  const hours = Math.floor(seconds / 3600);
  return `${hours ? `${hours}:` : ""}${two(Math.floor(seconds / 60) % 60)}:${two(seconds % 60)}:${two(frames % perSecond)}`;
}

export function length(ticks: number): string {
  const s = toSeconds(ticks);
  return s < 60 ? `${s.toFixed(1)} s` : `${Math.floor(s / 60)} min ${Math.round(s % 60)} s`;
}

const isBin = (c: Bin | BinItem): c is Bin => "children" in c;

export function materials(state: ProjectState): Material[] {
  return state.project.root.children.filter(isBin).flatMap((bin) => {
    const kind = KINDS.find((k) => k.name === bin.name)?.kind;
    if (!kind) return [];
    return bin.children.flatMap((c) => (isBin(c) ? [] : [{ item: c.item, name: c.name, kind, duration: c.duration }]));
  });
}

/**
 * The engine shows values as Rust debug text: `Float(100.0)`, `Bool(true)`, `Choice(2)`,
 * `Text("Hi")`, `Color([1.0, 1.0, 1.0, 1.0])`, `Vec2(Vec2 { x: 540.0, y: 960.0 })`.
 */
export function readValue(shown: string | undefined): number | boolean | string | number[] | null {
  const match = shown?.match(/^(\w+)\(([\s\S]*)\)$/);
  if (!match) return null;
  const [, type, inside] = match;
  const numbers = () => (inside.replace(/Vec2/g, "").match(/-?\d+(\.\d+)?(e-?\d+)?/g) ?? []).map(Number);
  switch (type) {
    case "Float":
    case "Choice":
      return Number(inside);
    case "Bool":
      return inside === "true";
    case "Text":
      try {
        return JSON.parse(inside) as string;
      } catch {
        return inside.slice(1, -1);
      }
    case "Color":
    case "Vec2":
      return numbers();
    default:
      return null;
  }
}

export const toHex = (color: number[]) =>
  `#${color.slice(0, 3).map((v) => Math.round(Math.min(1, Math.max(0, v)) * 255).toString(16).padStart(2, "0")).join("")}`;

export function paramOf(clip: Clip, effect: string, param: string) {
  return readValue(clip.effects.find((e) => e.effect === effect)?.params[param]?.value);
}

/** Which of a clip's effects holds its words, or -1 if it is not a text clip. */
export const textEffect = (clip: Clip) => clip.effects.findIndex((e) => typeof readValue(e.params.text?.value) === "string");

/** What to call a clip: a text clip by the words it shows now, not by those it was made with. */
export function clipName(clip: Clip) {
  const words = readValue(clip.effects[textEffect(clip)]?.params.text.value);
  return (typeof words === "string" && words.trim()) || clip.name;
}
