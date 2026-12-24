"use client";

import { useRef, useState, type ReactNode } from "react";
import { post, upload } from "@/lib/api";
import { useEditor } from "@/lib/editor";
import type { Kind, Tool } from "@/lib/types";
import { guessKind, KINDS } from "@/lib/values";
import { AiDialog } from "./AiDialog";
import { Dictate } from "./Dictate";

interface Attached {
  id: number;
  file: File;
  kind: Kind;
  /** From 0 to 1 while it is sent, then "added". */
  part: number | "added";
}

const SOUNDS: Kind[] = ["voiceover", "music", "sound"];
const kindName = (kind: Kind) => KINDS.find((k) => k.kind === kind)?.one ?? kind;

/** Files that wait in the message until it is sent. */
export function useFiles() {
  const { tell, fail, refresh } = useEditor();
  const [files, setFiles] = useState<Attached[]>([]);
  const lastId = useRef(0);
  const change = (id: number, what: Partial<Attached>) => setFiles((all) => all.map((f) => (f.id === id ? { ...f, ...what } : f)));

  return {
    files,
    change,
    add(list: File[]) {
      const known = list.flatMap((file) => {
        const kind = guessKind(file);
        if (!kind) tell(`${file.name} can’t be used. Add videos, images or sounds.`, true);
        return kind ? [{ id: ++lastId.current, file, kind, part: 0 }] : [];
      });
      setFiles((all) => [...all, ...known]);
    },
    remove: (id: number) => setFiles((all) => all.filter((f) => f.id !== id)),
    clear: () => setFiles([]),
    /** Add every file to the open project. False if one could not be added. */
    async send() {
      for (const { id, file, kind, part } of files) {
        if (part === "added") continue;
        try {
          await upload(`/api/materials/${kind}?name=${encodeURIComponent(file.name)}`, file, (part) => change(id, { part }));
          change(id, { part: "added" });
        } catch (e) {
          change(id, { part: 0 });
          fail(e);
          return false;
        }
      }
      if (files.length) await refresh().catch(fail);
      return true;
    },
  };
}

export type Files = ReturnType<typeof useFiles>;

/** Where the person writes. `prepare` runs first, for example to create the video. */
export function Composer({ files, text, setText, placeholder, prepare, children }: { files: Files; text: string; setText: (text: string) => void; placeholder: string; prepare?: (text: string) => Promise<boolean>; children?: ReactNode }) {
  const { working, tool, setTool, ready, agents, ask, fail } = useEditor();
  const [busy, setBusy] = useState(false);
  const [settings, setSettings] = useState(false);
  const empty = !text.trim() && !files.files.length;

  const send = async () => {
    if (empty || busy || working) return;
    if (!tool) return setSettings(true);
    setBusy(true);
    try {
      if (prepare && !(await prepare(text.trim() || files.files[0].file.name))) return;
      if (!(await files.send())) return;
      const added = files.files.length && `I added: ${files.files.map((f) => `${f.file.name} (${kindName(f.kind)})`).join(", ")}`;
      if (await ask([text.trim(), added].filter(Boolean).join("\n\n"))) {
        setText("");
        files.clear();
      }
    } finally {
      setBusy(false);
    }
  };

  return (
    <>
      <form
        className="composer"
        onSubmit={(e) => {
          e.preventDefault();
          void send();
        }}
      >
        {files.files.length > 0 && (
          <ul className="attached">
            {files.files.map(({ id, file, kind, part }) => (
              <li key={id}>
                <i className="swatch" data-kind={kind} />
                <span title={file.name}>{file.name}</span>
                {kind === "image" ? (
                  <small>Image</small>
                ) : (
                  <select aria-label={`What is ${file.name}?`} value={kind} disabled={busy || part === "added"} onChange={(e) => files.change(id, { kind: e.target.value as Kind })}>
                    {(SOUNDS.includes(kind) ? SOUNDS : (["video", "reference"] as Kind[])).map((k) => (
                      <option key={k} value={k}>
                        {kindName(k)}
                      </option>
                    ))}
                  </select>
                )}
                {busy ? (
                  <progress value={part === "added" ? 1 : part} aria-label={`Adding ${file.name}`} />
                ) : (
                  <button type="button" className="quiet" aria-label={`Leave out ${file.name}`} onClick={() => files.remove(id)}>
                    ✕
                  </button>
                )}
              </li>
            ))}
          </ul>
        )}
        <textarea
          id="message"
          rows={2}
          aria-label="Message"
          placeholder={placeholder}
          value={text}
          onChange={(e) => setText(e.target.value)}
          onPaste={(e) => e.clipboardData.files.length && files.add([...e.clipboardData.files])}
          onKeyDown={(e) => {
            if (e.key === "Enter" && !e.shiftKey && !e.nativeEvent.isComposing) {
              e.preventDefault();
              void send();
            }
          }}
        />
        <div className="row">
          <label className="button quiet round" title="Add videos, images, music or voiceovers">
            <svg viewBox="0 0 16 16" aria-hidden="true">
              <path d="M8 2.5v11M2.5 8h11" />
            </svg>
            <input
              type="file"
              multiple
              accept="video/*,image/*,audio/*,.mkv,.mov,.mxf,.mts"
              aria-label="Add files"
              onChange={(e) => {
                files.add([...(e.target.files ?? [])]);
                e.target.value = "";
              }}
            />
          </label>
          {children}
          <span className="grow" />
          {agents && !ready.length ? (
            <button type="button" onClick={() => setSettings(true)}>
              Connect an AI
            </button>
          ) : (
            <select
              className="quiet"
              aria-label="AI"
              value={tool ?? ""}
              disabled={working || busy}
              onChange={(e) => (e.target.value === "settings" ? setSettings(true) : setTool(e.target.value as Tool))}
            >
              {ready.map((r) => (
                <option key={r.id} value={r.id}>
                  {r.name}
                  {r.model && `, ${r.model}`}
                </option>
              ))}
              <option value="settings">AI settings…</option>
            </select>
          )}
          <Dictate onText={(said) => setText(text.trim() ? `${text.trimEnd()} ${said}` : said)} />
          {working ? (
            <button type="button" className="primary round" aria-label="Stop" title="Stop" onClick={() => post("/api/chat/stop").catch(fail)}>
              <svg viewBox="0 0 16 16" aria-hidden="true">
                <rect x="4" y="4" width="8" height="8" rx="1" fill="currentColor" />
              </svg>
            </button>
          ) : (
            <button className="primary round" disabled={empty || busy} aria-label={busy ? "Sending" : "Send"} title="Send">
              <svg viewBox="0 0 16 16" aria-hidden="true">
                <path d="M8 13.5v-11M3.5 7 8 2.5 12.5 7" />
              </svg>
            </button>
          )}
        </div>
      </form>
      {settings && <AiDialog onClose={() => setSettings(false)} />}
    </>
  );
}
