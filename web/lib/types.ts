/** The shapes the Rust server sends. All times are ticks unless a name says seconds. */

export const TICKS = 254_016_000_000;

export type Kind = "video" | "image" | "reference" | "voiceover" | "music" | "sound";

export interface Param {
  value: string;
  keyframes: number;
}

export interface ClipEffect {
  effect: string;
  enabled: boolean;
  params: Record<string, Param>;
}

export interface Clip {
  clip: number;
  item: number;
  name: string;
  start: number;
  end: number;
  duration: number;
  sourceIn: number;
  speed: number;
  gainDb: number;
  enabled: boolean;
  link: number | null;
  effects: ClipEffect[];
}

export interface Track {
  id: number;
  name: string;
  locked: boolean;
  enabled: boolean;
  muted: boolean;
  solo: boolean;
  items: Clip[];
}

export interface Marker {
  id: number;
  start: number;
  name: string;
}

export interface Sequence {
  id: number;
  name: string;
  settings: { width: number; height: number };
  duration: number;
  markers: Marker[];
  video: Track[];
  audio: Track[];
}

export interface BinItem {
  item: number;
  name: string;
  type: string;
  duration: number;
}

export interface Bin {
  id: number;
  name: string;
  children: (BinItem | Bin)[];
}

export interface Job {
  id: number;
  label: string;
  kind: string;
  progress: number;
  etaSeconds: number | null;
  status: string;
  finished: boolean;
  result: { path?: string; error?: string; encoder?: string; warnings?: string[] } | null;
}

/** What is in the exports folder, also from earlier days. */
export interface ExportedFiles {
  folder: string;
  files: { name: string; bytes: number; made: number; report: CheckReport | null; opens: boolean }[];
  /** The export v-frames was writing when it stopped. Its half file is gone. */
  cutOff: string | null;
  /** Bytes left on the disk. */
  free: number | null;
}

export type Device = "cpu" | "gpu";

export interface RenderDevices {
  /** Used unless the person chooses. */
  default: "cpu" | "gpu";
  cpu: { threads: number };
  gpu: { name: string | null; draws: boolean; encodes: boolean; encodesH265: boolean };
  gpuUsable: boolean;
}

export interface ProjectState {
  version: string;
  /** Another one each time a project is opened: numbers of files and versions start again with it. */
  opened: string;
  dirty: boolean;
  project: { name: string; path: string | null; root: Bin };
  sequence: Sequence | null;
  /** The cut is agreed: footage can't be cut, moved, added or removed. */
  pictureLocked: boolean;
  /** Every video in the project: the first one, copies in other shapes, and groups. */
  videos: { item: number; name: string; open: boolean }[];
  frameTicks: number;
  undo: string | null;
  redo: string | null;
  jobs: Job[];
}

/** A look or a title that is kept under a name, for every project. */
export interface SavedLook {
  name: string;
  kind: "look" | "title";
  effects?: string[];
  seconds?: number;
  width?: number;
  height?: number;
}

export interface Brief {
  goal: string;
  audience: string;
  platform: string;
  length: string;
  style: string;
}

export interface Shot {
  start: number;
  end: number;
  picture: string;
  sound: string;
  /** The material it comes from, and the second at which it begins there. */
  item?: number;
  from?: number;
  /** What is missing for it. */
  gap?: string;
}

/** Where the shots of the plan are in the video. */
export interface PlannedShots {
  shots: { shot: number; state: "there" | "moved" | "other part" | "missing" | "open"; clip?: number; at?: number }[];
}

export interface Notes {
  brief: Brief;
  plan: { summary: string; shots: Shot[]; approval: "waiting" | "approved" } | null;
  findings: { item: number | null; second: number | null; text: string }[];
  sources: Record<string, { origin: string; licence: string; madeWithAi: boolean }>;
}

export interface Finding {
  level: "pass" | "look" | "fail";
  about: string;
  text: string;
  second: number | null;
}

export interface EditReport {
  label: string;
  version: string;
  added: number[];
  changed: number[];
  removed: number[];
}

export interface CheckReport {
  result: "pass" | "look" | "fail";
  findings: Finding[];
  /** Lines the description of the post has to give. */
  credits?: string[];
}

export interface ChatMessage {
  from: "you" | "assistant" | "tool" | "note" | "problem" | "edit" | "learned";
  text?: string | null;
  tool?: string;
  by?: Tool;
  edit?: EditReport;
  /** What the AI learned about the person's taste. */
  lessons?: Pick<Lesson, "id" | "kind" | "text">[];
}

export interface Used {
  input: number;
  /** The part of `input` that the AI had read before. */
  cached: number;
  output: number;
}

/** The tokens of the whole project and of the last message. */
export interface Tokens {
  project: Used;
  last: Used;
}

/** One limit of the person's plan. It is about their whole account. */
export interface Limit {
  kind: string;
  group: string;
  /** The model it is for, if it isn't for all of them. */
  only: string | null;
  /** In percent. */
  left: number;
  resets: string | null;
}

/** Three programs with their own sign-in, and the services that v-frames talks to directly. */
export type App = "claude" | "codex" | "antigravity";
export type ServiceId = "claudeapi" | "openai" | "gemini" | "openrouter" | "ollama" | "custom";
export type Tool = App | ServiceId;

export interface AgentTool {
  id: App;
  name: string;
  installed: boolean;
  /** Null when the tool has no way to tell. */
  signedIn: boolean | null;
  /** What to type in a terminal to sign in. */
  signIn: string;
}

export interface Service {
  id: ServiceId;
  name: string;
  model: string;
  /** What it still needs before it can answer. */
  missing: "key" | "address" | "model" | null;
  keySaved: boolean;
  /** Only for an address the person typed in. */
  address: string | null;
  keyPage: string | null;
  /** The most tokens one message may use. 0 means no limit. */
  limit: number;
}

export interface Agents {
  /** Where any other tool can reach the editing tools. */
  address: string;
  tools: AgentTool[];
  services: Service[];
}

export interface Lesson {
  id: number;
  kind: "rule" | "setting" | "like" | "dislike" | "thinking";
  topic: string;
  text: string;
  videos: "every" | "vertical" | "wide";
  /** Otherwise it is a guess that the person may correct. */
  sure: boolean;
  proof: { said: string; project: string; real: boolean }[];
}

export interface Taste {
  lessons: Lesson[];
  mostUsed: { setting: string; value: string; videos: number; of: number }[];
  /** How many things the person said or did that nothing was learned from yet. */
  waiting: number;
}

export interface Scores {
  scores: { project: string; request: string; stars: number; why: string }[];
  average: number | null;
  enoughToJudge: boolean;
}

export interface Word {
  i: number;
  text: string;
  start: number;
  end: number;
}

export interface EffectInfo {
  id: string;
  name: string;
  kind: "Video" | "Audio" | "VideoTransition" | "AudioTransition";
  folder: string | null;
  paramInfo: ParamInfo[];
}

export interface ParamInfo {
  id: string;
  label: string;
  type?: string;
  min?: number;
  max?: number;
  unit?: string;
  options?: string[];
}

export interface CommandInfo {
  id: string;
  label: string;
  params: string;
}

export interface Material {
  item: number;
  name: string;
  kind: Kind;
  duration: number;
}
