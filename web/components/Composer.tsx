"use client";

import { useRef, useState, type ReactNode } from "react";
import { post, upload } from "@/lib/api";
import { useEditor } from "@/lib/editor";
import type { Kind, Tool } from "@/lib/types";
import { asMessage, guessKind, isText, KINDS, MOST_TEXT, readText } from "@/lib/values";
import { AiDialog } from "./AiDialog";
import { Dictate } from "./Dictate";

interface Attached {
  id: number;
  file: File;
  /** "text" is read into the message instead of being added to the project. */
  kind: Kind | "text";
  /** From 0 to 1 while it is sent, then "added". */
  part: number | "added";
}

const SOUNDS: Kind[] = ["voiceover", "music", "sound"];
const kindName = (kind: Attached["kind"]) => KINDS.find((k) => k.kind === kind)?.one ?? kind;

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
        const kind: Attached["kind"] | null = isText(file) ? "text" : guessKind(file);
        if (!kind) tell(`${file.name} can’t be used. Add videos, images, sounds, or text as .txt, .md, .csv, .tsv, .srt or .vtt.`, true);
        return kind ? [{ id: ++lastId.current, file, kind, part: 0 }] : [];
      });
      setFiles((all) => [...all, ...known]);
    },
    remove: (id: number) => setFiles((all) => all.filter((f) => f.id !== id)),
    clear: () => setFiles([]),
    /** The message with the words of every text file in it. Null, with the reason shown, if that can't be sent. */
    async write(text: string) {
      const parts = [text.trim()];
      for (const { file, kind } of files) {
        if (kind !== "text") continue;
        // four bytes a letter is the most any of these files uses
        const words = file.size > MOST_TEXT * 4 ? null : await readText(file).catch(() => "");
        if (words === "") {
          tell(`${file.name} is empty or can’t be read.`, true);
          return null;
        }
        if (words === null) {
          tell(`${file.name} is too long. A message can have ${MOST_TEXT.toLocaleString("en")} characters.`, true);
          return null;
        }
        parts.push(asMessage(file.name, words));
      }
      const message = parts.filter(Boolean).join("\n\n");
      const long = [...message].length;
      if (long <= MOST_TEXT) return message;
      tell(`This message is too long: it has ${long.toLocaleString("en")} characters, and the most is ${MOST_TEXT.toLocaleString("en")}. Send it in parts.`, true);
      return null;
    },
    /** Add every video, image and sound to the open project. False if one could not be added. */
    async send() {
      for (const { id, file, kind, part } of files) {
        if (kind === "text" || part === "added") continue;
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
      // first, so that a message that can't be sent doesn't leave an empty video behind
      const message = await files.write(text);
      if (message === null) return;
      if (prepare && !(await prepare(text.trim() || files.files[0].file.name))) return;
      if (!(await files.send())) return;
      const media = files.files.filter((f) => f.kind !== "text");
      const added = media.length && `I added: ${media.map((f) => `${f.file.name} (${kindName(f.kind)})`).join(", ")}`;
      if (await ask([message, added].filter(Boolean).join("\n\n"))) {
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
                {kind === "text" ? (
                  <small>Text</small>
                ) : (
                  <select aria-label={`What is ${file.name}?`} value={kind} disabled={busy || part === "added"} onChange={(e) => files.change(id, { kind: e.target.value as Kind })}>
                    {(SOUNDS.includes(kind) ? SOUNDS : ([guessKind(file, false), "reference"] as Kind[])).map((k) => (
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
          <label className="button quiet round" title="Add videos, images, music or voiceovers, or a text or CSV file for the message">
            <svg viewBox="0 0 16 16" aria-hidden="true">
              <path d="M8 2.5v11M2.5 8h11" />
            </svg>
            <input
              type="file"
              multiple
              accept="video/*,image/*,audio/*,.mkv,.mov,.mxf,.mts,.txt,.md,.csv,.tsv,.srt,.vtt"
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
