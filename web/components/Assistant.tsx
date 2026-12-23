"use client";

import { useEffect, useRef, useState, type FormEvent } from "react";
import { get, post } from "@/lib/api";
import { useEditor } from "@/lib/editor";
import type { AgentTool, Brief, ChatMessage } from "@/lib/types";
import { Action } from "./ui";

const TOOL_WORDS: Record<string, string> = {
  get_project: "Read the project",
  get_transcript: "Read the spoken words",
  find_commands: "Looked up editing commands",
  edit: "Edited the timeline",
  recipe: "Used a technique",
  add_captions: "Added captions",
  look: "Looked at the picture",
  measure_colour: "Measured the colours",
  listen: "Checked the sound",
  find_beats: "Found the beats",
  find_shots: "Studied the shots",
  propose_plan: "Wrote a plan",
  remember: "Saved a note",
  undo_my_last_edit: "Took back its last edit",
};

export function Assistant() {
  const { chat, typing, working, notes, fail, readAll } = useEditor();
  const [agents, setAgents] = useState<{ address: string; tools: AgentTool[] } | null>(null);
  const [text, setText] = useState("");
  const end = useRef<HTMLDivElement>(null);

  const look = () => get<{ address: string; tools: AgentTool[] }>("/api/agents").then(setAgents, fail);
  useEffect(() => {
    get<{ address: string; tools: AgentTool[] }>("/api/agents").then(setAgents, fail);
  }, [fail]);
  useEffect(() => {
    if (chat.length || typing || notes?.plan) end.current?.scrollIntoView({ block: "end" });
  }, [chat.length, typing, notes?.plan]);

  const claude = agents?.tools.find((t) => t.id === "claude");
  const ready = !!claude?.installed && !!claude.signedIn;
  const send = async (message: string) => {
    try {
      await post("/api/chat", { text: message });
      return true;
    } catch (e) {
      fail(e);
      return false;
    }
  };
  const submit = async (e: FormEvent) => {
    e.preventDefault();
    if (text.trim() && (await send(text))) setText("");
  };
  const decide = async (approved: boolean) => {
    try {
      await post("/api/notes/plan", { approved });
      if (ready) await send(approved ? "I approve the plan. Go ahead." : "I don't want this plan. Ask me what to change.");
    } catch (e) {
      fail(e);
    }
  };
  const plan = notes?.plan;

  return (
    <div className="assistant">
      <div className="messages">
        <BriefForm />
        {chat.map((m, i) => (
          <Message key={i} message={m} />
        ))}
        {typing && <p className="message claude">{typing}</p>}
        {plan && (
          <section className="plan" aria-label="Plan">
            <h3>{plan.approval === "approved" ? "Approved plan" : "Plan to approve"}</h3>
            <p>{plan.summary}</p>
            <ol>
              {plan.shots.map((s, i) => (
                <li key={i}>
                  <small>
                    {s.start} to {s.end} s
                  </small>
                  {s.picture}
                  {s.sound && <em>{s.sound}</em>}
                </li>
              ))}
            </ol>
            {plan.approval === "waiting" && (
              <div className="row">
                <Action className="primary" onPress={() => decide(true)}>
                  Approve plan
                </Action>
                <Action onPress={() => decide(false)}>Reject</Action>
              </div>
            )}
          </section>
        )}
        {agents && !ready && (
          <section className="setup">
            <h3>{claude?.installed ? "Sign in to Claude Code" : "Claude Code isn’t installed"}</h3>
            <p>{claude?.installed ? "Run this in a terminal. v-frames never sees your login." : "Install it from claude.com/claude-code, then sign in."}</p>
            {claude?.installed && <code>claude auth login</code>}
            <Action onPress={look}>Check again</Action>
          </section>
        )}
        <details className="setup">
          <summary>Use Codex, Antigravity or another AI tool</summary>
          <p>Open the tool yourself and add v-frames as an MCP server at this address. It gets the same editing tools and safety checks.</p>
          <code>{agents?.address ?? "…"}</code>
        </details>
        <div ref={end} />
      </div>
      <form className="composer" onSubmit={(e) => void submit(e)}>
        <textarea
          rows={3}
          aria-label="Message to the assistant"
          placeholder="Make a 30-second short from the best parts"
          value={text}
          onChange={(e) => setText(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter" && !e.shiftKey && !e.nativeEvent.isComposing) {
              e.preventDefault();
              e.currentTarget.form?.requestSubmit();
            }
          }}
        />
        <div className="row">
          <button type="button" className="quiet" disabled={working || !chat.length} onClick={() => post("/api/chat/new").then(readAll, fail)}>
            New chat
          </button>
          <span className="grow" />
          {working ? (
            <button type="button" onClick={() => post("/api/chat/stop").catch(fail)}>
              Stop
            </button>
          ) : (
            <button className="primary" disabled={!ready || !text.trim()}>
              Send
            </button>
          )}
        </div>
      </form>
    </div>
  );
}

function Message({ message: m }: { message: ChatMessage }) {
  const { select, clips, seek } = useEditor();
  if (m.from === "edit" && m.edit) {
    const touched = [...m.edit.added, ...m.edit.changed].filter((id) => clips.has(id));
    const count = [m.edit.added.length && `${m.edit.added.length} added`, m.edit.changed.length && `${m.edit.changed.length} changed`, m.edit.removed.length && `${m.edit.removed.length} removed`].filter(Boolean).join(", ");
    return (
      <button
        type="button"
        className="edit-card"
        disabled={!touched.length}
        onClick={() => {
          select(touched);
          seek(Math.min(...touched.map((id) => clips.get(id)?.clip.start ?? 0)));
        }}
      >
        <b>{m.edit.label}</b>
        <small>{count || "Nothing on the timeline changed"}</small>
      </button>
    );
  }
  if (m.from === "tool") return m.tool === "edit" ? null : <p className="tool">{TOOL_WORDS[m.tool ?? ""] ?? m.tool}</p>;
  return <p className={`message ${m.from}`}>{m.text}</p>;
}

const QUESTIONS: [keyof Brief, string, string][] = [
  ["goal", "What should the video achieve?", "Get people to book a visit"],
  ["audience", "Who is it for?", "Home owners aged 30 to 50"],
  ["platform", "Where will it be posted?", "Instagram Reels"],
  ["length", "How long?", "30 seconds"],
  ["style", "What should it feel like?", "Calm, premium, slow music"],
];

function BriefForm() {
  const { notes, fail } = useEditor();
  const brief = notes?.brief;
  if (!brief) return null;
  const filled = QUESTIONS.filter(([key]) => brief[key]).length;
  return (
    <details className="brief" open={filled === 0}>
      <summary>
        Brief <small>{filled ? `${filled} of ${QUESTIONS.length} answered` : "Tell the assistant what you want"}</small>
      </summary>
      {QUESTIONS.map(([key, question, example]) => (
        <label className="field" key={key}>
          <span>{question}</span>
          <input key={brief[key]} defaultValue={brief[key]} placeholder={example} onBlur={(e) => e.target.value !== brief[key] && post("/api/notes/brief", { ...brief, [key]: e.target.value }).catch(fail)} />
        </label>
      ))}
    </details>
  );
}
