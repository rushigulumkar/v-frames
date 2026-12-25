"use client";

import { createContext, use, useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { ApiError, get, isOffline, post } from "./api";
import type { Agents, Tool, ChatMessage, CheckReport, Clip, EditReport, Job, Limit, Material, Notes, ProjectState, SavedLook, Tokens } from "./types";
import { materials as listMaterials, snap } from "./values";

export interface Notice {
  id: number;
  text: string;
  problem: boolean;
}

type Event =
  | { type: "hello" | "reload" | "projects" }
  | { type: "changed"; version: string; dirty: boolean; jobs: Job[] }
  | { type: "note"; text: string }
  | { type: "notes"; notes: Notes }
  | { type: "edited"; edit: EditReport }
  | { type: "working"; what: string; done: number; canStop?: boolean }
  | { type: "seen" }
  | { type: "lock"; locked: boolean }
  | { type: "looks"; looks: SavedLook[] }
  | { type: "checked"; job: number; report: CheckReport }
  | { type: "chat"; working: boolean; typing?: string; message?: ChatMessage; used?: Tokens };

export interface EditCommand {
  id: string;
  params?: Record<string, unknown>;
}

/** Something the person points out by clicking in the picture. Places are across and down, from 0 to 1. */
export interface Pointing {
  say: string;
  /** The places so far, when several are wanted. Without it, the first click is the answer. */
  points?: [number, number][];
  /** Two clicks: opposite corners of an area. */
  area?: boolean;
  /** This many places, and it is done. */
  most?: number;
  done: (points: [number, number][]) => void;
}

/** An earlier version that is shown beside the video. */
export interface Compared {
  id: number;
  name: string;
}

const LAST_AI = "v-frames.ai";

function useEditorState() {
  const [state, setState] = useState<ProjectState | null>(null);
  const [status, setStatus] = useState<"starting" | "offline" | "ready">("starting");
  const [notes, setNotes] = useState<Notes | null>(null);
  const [reports, setReports] = useState<Record<string, CheckReport>>({});
  /** A long look at the footage, or a model on its way. */
  const [looking, setLooking] = useState<{ what: string; done: number; canStop?: boolean } | null>(null);
  /** Goes up when the picture changed although the project did not. */
  const [seen, setSeen] = useState(0);
  const [looks, setLooks] = useState<SavedLook[]>([]);
  const [pointing, setPointing] = useState<Pointing | null>(null);
  const [compared, setCompared] = useState<(Compared & { opened: string }) | null>(null);
  const [notices, setNotices] = useState<Notice[]>([]);
  const [selected, select] = useState<number[]>([]);
  const [playhead, setPlayhead] = useState(0);
  const [byAgent, setByAgent] = useState<number[]>([]);
  const [chat, setChat] = useState<ChatMessage[]>([]);
  const [typing, setTyping] = useState("");
  const [working, setWorking] = useState(false);
  const [tokens, setTokens] = useState<Tokens | null>(null);
  const [limits, setLimits] = useState<{ tool: Tool; limits: Limit[] | null } | null>(null);
  const [agents, setAgents] = useState<Agents | null>(null);
  const [picked, setPicked] = useState<Tool | null>(null);
  const [projects, setProjects] = useState<string[]>([]);
  /** The message being written, shared by both views. */
  const [draft, setDraft] = useState("");
  const version = useRef<string | null>(null);
  const path = useRef<string | null>(null);
  const reading = useRef<Promise<void> | null>(null);
  const noticeId = useRef(0);

  const tell = useCallback((text: string, problem = false) => {
    const id = ++noticeId.current;
    setNotices((all) => [...all.slice(-3), { id, text, problem }]);
    // a long message needs more time to read
    setTimeout(() => setNotices((all) => all.filter((n) => n.id !== id)), Math.max(problem ? 9000 : 4000, 1500 + text.length * 65));
  }, []);

  const fail = useCallback(
    (e: unknown) => {
      if (isOffline(e)) setStatus("offline");
      else tell(e instanceof Error ? e.message : String(e), !(e instanceof ApiError && e.code === "stopped"));
    },
    [tell],
  );

  const show = useCallback((next: ProjectState) => {
    version.current = next.version;
    path.current = next.project.path ?? null;
    setState(next);
    setStatus("ready");
    const alive = new Set([...(next.sequence?.video ?? []), ...(next.sequence?.audio ?? [])].flatMap((t) => t.items.map((c) => c.clip)));
    select((ids) => (ids.every((id) => alive.has(id)) ? ids : ids.filter((id) => alive.has(id))));
  }, []);

  /** Read the project again. Calls made while one is running share the next answer. */
  const refresh = useCallback(async () => {
    if (reading.current) await reading.current.catch(() => {});
    reading.current ??= get<ProjectState>("/api/state")
      .then(show)
      .finally(() => {
        reading.current = null;
      });
    await reading.current;
  }, [show]);

  const readAll = useCallback(async () => {
    try {
      await refresh();
      const [names, found, talk, checks, ais, kept] = await Promise.all([
        get<string[]>("/api/projects"),
        get<Notes>("/api/notes").catch(() => null),
        get<{ messages: ChatMessage[]; working: boolean; tool?: Tool | null; used?: Tokens }>("/api/chat").catch(() => ({ messages: [], working: false, tool: undefined, used: undefined })),
        get<Record<string, CheckReport>>("/api/exports").catch(() => ({})),
        get<Agents>("/api/agents"),
        get<SavedLook[]>("/api/looks").catch(() => []),
      ]);
      setLooks(kept);
      setProjects(names);
      setAgents(ais);
      setNotes(found);
      setChat(talk.messages);
      setWorking(talk.working);
      setTokens(talk.used ?? null);
      setPicked(talk.tool ?? (localStorage.getItem(LAST_AI) as Tool | null));
      setReports(checks);
    } catch (e) {
      fail(e);
    }
  }, [refresh, fail]);

  const onEvent = useCallback(
    (event: Event) => {
      switch (event.type) {
        case "working":
          setLooking(event.done < 1 ? event : null);
          break;
        case "seen":
          setSeen((n) => n + 1);
          break;
        case "lock":
          setState((s) => s && { ...s, pictureLocked: event.locked });
          break;
        case "looks":
          setLooks(event.looks);
          break;
        case "hello":
          setLooking(null);
          void readAll();
          break;
        case "reload":
        case "projects":
          void readAll();
          break;
        case "changed":
          if (event.version !== version.current) {
            // another window may have opened a different project, which has its own chat and notes
            const before = path.current;
            refresh().then(() => (path.current === before ? undefined : readAll()), fail);
          }
          else setState((s) => s && { ...s, dirty: event.dirty, jobs: event.jobs });
          break;
        case "note":
          tell(event.text, true);
          break;
        case "notes":
          setNotes(event.notes);
          break;
        case "edited":
          setByAgent((ids) => [...new Set([...ids, ...event.edit.added, ...event.edit.changed])]);
          break;
        case "checked":
          setReports((all) => ({ ...all, [event.job]: event.report }));
          break;
        case "chat":
          setWorking(event.working);
          if (event.used) setTokens(event.used);
          if (event.typing) setTyping((t) => t + event.typing);
          if (event.message) {
            const message = event.message;
            setTyping("");
            setChat((all) => [...all, message]);
          }
          if (!event.working) setTyping("");
      }
    },
    [readAll, refresh, fail, tell],
  );

  useEffect(() => {
    let source: EventSource | null = null;
    let retry: ReturnType<typeof setTimeout>;
    const connect = () => {
      source = new EventSource("/api/events");
      source.onmessage = (e: MessageEvent<string>) => onEvent(JSON.parse(e.data) as Event);
      source.onerror = () => {
        source?.close();
        setStatus("offline");
        retry = setTimeout(connect, 2500);
      };
    };
    connect();
    return () => {
      clearTimeout(retry);
      source?.close();
    };
  }, [onEvent]);

  /** Run something that changes the project, then read it again. Returns null if it was refused. */
  const act = useCallback(
    async <T,>(path: string, body?: unknown): Promise<T | null> => {
      try {
        const result = await post<T>(path, body);
        await refresh();
        return result;
      } catch (e) {
        if (e instanceof ApiError && e.code === "stale") {
          await refresh().catch(fail);
          tell("The project had just changed, so that edit was not made. Try it again.", true);
        } else fail(e);
        return null;
      }
    },
    [refresh, fail, tell],
  );

  const edit = useCallback(
    (label: string, ...edits: EditCommand[]) => act<EditReport & { results: unknown[] }>("/api/edit", { version: version.current, label, edits }),
    [act],
  );

  const recipe = useCallback((name: string, inputs: object = {}) => act<EditReport>("/api/recipe", { version: version.current, recipe: name, ...inputs }), [act]);
  const command = useCallback((id: string, params: object = {}) => act<{ result: unknown }>("/api/command", { id, params }), [act]);

  /** The AIs that can answer now: the person's own services first, then the programs. */
  const ready = useMemo(
    () => [
      ...(agents?.services ?? []).filter((s) => !s.missing).map((s) => ({ id: s.id as Tool, name: s.name, model: s.model })),
      ...(agents?.tools ?? []).filter((t) => t.installed && t.signedIn !== false).map((t) => ({ id: t.id as Tool, name: t.name, model: "" })),
    ],
    [agents],
  );
  const tool = ready.find((r) => r.id === picked)?.id ?? ready[0]?.id ?? null;
  const setTool = useCallback((next: Tool) => {
    localStorage.setItem(LAST_AI, next);
    setPicked(next);
  }, []);

  // what is left changes with every answer, and also when Claude is used somewhere else
  useEffect(() => {
    if (!tool) return;
    let current = true;
    const look = () =>
      get<{ limits: Limit[] | null }>(`/api/agents/${tool}/limit`).then(
        ({ limits }) => current && setLimits({ tool, limits }),
        () => {},
      );
    void look();
    window.addEventListener("focus", look);
    return () => {
      current = false;
      window.removeEventListener("focus", look);
    };
  }, [tool, working]);

  const lookForAgents = useCallback(() => get<Agents>("/api/agents").then(setAgents, fail), [fail]);

  /** Send a message to the chosen AI. */
  const ask = useCallback(
    async (text: string) => {
      try {
        await post("/api/chat", { text, tool });
        setWorking(true);
        return true;
      } catch (e) {
        fail(e);
        return false;
      }
    },
    [tool, fail],
  );

  const switchProject = useCallback(
    async (path: string, body: object) => {
      const next = await act<ProjectState>(path, body);
      if (!next) return false;
      select([]);
      setPointing(null);
      setPlayhead(0);
      setByAgent([]);
      await readAll();
      return true;
    },
    [act, readAll],
  );

  const seek = useCallback(
    (ticks: number) => setPlayhead(snap(Math.min(ticks, state?.sequence?.duration ?? 0), state?.frameTicks || 1)),
    [state?.sequence?.duration, state?.frameTicks],
  );

  const clips = useMemo(() => {
    const all = new Map<number, { clip: Clip; track: string }>();
    state?.sequence?.video.forEach((t, i) => t.items.forEach((clip) => all.set(clip.clip, { clip, track: `V${i + 1}` })));
    state?.sequence?.audio.forEach((t, i) => t.items.forEach((clip) => all.set(clip.clip, { clip, track: `A${i + 1}` })));
    return all;
  }, [state?.sequence]);

  const items = useMemo(() => new Map<number, Material>((state ? listMaterials(state) : []).map((m) => [m.item, m])), [state]);

  return {
    state, status, notes, reports, notices, looking, seen, selected, select, playhead, setPlayhead, seek, byAgent, setByAgent, chat, typing, working, tokens, limits, ask,
    agents, setAgents, lookForAgents, ready, tool, setTool,
    clips, items, tell, fail, refresh, readAll, act, edit, recipe, command, switchProject, projects, draft, setDraft,
    looks, setLooks, pointing, setPointing,
    /** Only while the project it belongs to is open. */
    compared: compared && compared.opened === state?.opened ? compared : null,
    compare: (version: Compared | null) => setCompared(version && state ? { ...version, opened: state.opened } : null),
  };
}

export type Editor = ReturnType<typeof useEditorState>;

const EditorContext = createContext<Editor | null>(null);

export function EditorProvider({ children }: { children: ReactNode }) {
  return <EditorContext value={useEditorState()}>{children}</EditorContext>;
}

export function useEditor(): Editor {
  const editor = use(EditorContext);
  if (!editor) throw new Error("useEditor needs an EditorProvider");
  return editor;
}
