"use client";

import { useEffect, useState } from "react";
import { get, post } from "@/lib/api";
import { useEditor } from "@/lib/editor";
import type { Brief } from "@/lib/types";
import { Composer, useFiles } from "./Composer";
import { Conversation } from "./Conversation";

/** The same chat, as a panel in the editor. */
export function Assistant() {
  const { clips, select, seek, chat, working, readAll, fail } = useEditor();
  const files = useFiles();
  const [text, setText] = useState("");
  return (
    <div className="assistant">
      <Conversation
        before={
          <details className="brief">
            <summary>Brief</summary>
            <BriefForm />
          </details>
        }
        onEdit={(edit) => {
          const touched = [...edit.added, ...edit.changed].filter((id) => clips.has(id));
          if (!touched.length) return;
          select(touched);
          seek(Math.min(...touched.map((id) => clips.get(id)?.clip.start ?? 0)));
        }}
      />
      <Composer files={files} text={text} setText={setText} placeholder="Make a 30-second short from the best parts">
        <button type="button" className="quiet" disabled={working || !chat.length} onClick={() => post("/api/chat/new").then(readAll, fail)}>
          New chat
        </button>
      </Composer>
    </div>
  );
}

const QUESTIONS: [keyof Brief, string, string][] = [
  ["goal", "What should the video achieve?", "Get people to book a visit"],
  ["audience", "Who is it for?", "Home owners aged 30 to 50"],
  ["platform", "Where will it be posted?", "Instagram Reels"],
  ["length", "How long?", "30 seconds"],
  ["style", "What should it feel like?", "Calm, premium, slow music"],
];

/** What the video is for. The AI fills this in from the chat; the person can change it. */
export function BriefForm() {
  const { notes, fail } = useEditor();
  const brief = notes?.brief;
  if (!brief) return null;
  return (
    <div className="stack">
      {QUESTIONS.map(([key, question, example]) => (
        <label className="field" key={key}>
          <span>{question}</span>
          <input key={brief[key]} defaultValue={brief[key]} placeholder={example} onBlur={(e) => e.target.value !== brief[key] && post("/api/notes/brief", { ...brief, [key]: e.target.value }).catch(fail)} />
        </label>
      ))}
      <Style />
    </div>
  );
}

/** Rules for every video. The assistant reads them first and adds to them when it is corrected. */
function Style() {
  const { fail, tell } = useEditor();
  const [saved, setSaved] = useState<string | null>(null);
  useEffect(() => {
    get<{ text: string }>("/api/style").then((r) => setSaved(r.text), fail);
  }, [fail]);
  if (saved === null) return null;
  const save = async (text: string) => {
    if (text === saved) return;
    try {
      setSaved((await post<{ text: string }>("/api/style", { text })).text);
      tell("Style saved for every video");
    } catch (e) {
      fail(e);
    }
  };
  return (
    <label className="field">
      <span>Your style, for every video</span>
      <textarea key={saved} rows={3} defaultValue={saved} placeholder={"- Yellow captions\n- No fast zooms"} onBlur={(e) => void save(e.target.value)} />
    </label>
  );
}
