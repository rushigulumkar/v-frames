"use client";

import { useEffect, useRef, useState, type FormEvent } from "react";
import { get, post } from "@/lib/api";
import { useEditor } from "@/lib/editor";
import type { AgentTool, Brief, ChatMessage, Tool } from "@/lib/types";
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
  study_material: "Studied a material",
  compare: "Compared before and after",
  check_edit: "Checked the whole edit",
  propose_plan: "Wrote a plan",
  remember: "Saved a note",
  learn_style: "Learned a style rule",
  undo_my_last_edit: "Took back its last edit",
  find_skills: "Looked for the right skill",
  read_skill: "Read a skill",
};

const NAMES: Record<Tool, string> = { claude: "Claude", codex: "Codex", antigravity: "Antigravity" };

const INSTALL: Record<Tool, string> = {
  claude: "Install Claude Code from claude.com/claude-code.",
  codex: "Install the Codex command-line tool from OpenAI. The Codex app alone is not enough.",
  antigravity: "Install Antigravity’s command-line tool, agy. The Antigravity app alone is not enough.",
};

export function Assistant() {
  const { chat, typing, working, notes, fail, readAll, tool, setTool, ask } = useEditor();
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

  const agent = agents?.tools.find((t) => t.id === tool);
  const ready = !!agent?.installed && agent.signedIn !== false;
  const submit = async (e: FormEvent) => {
    e.preventDefault();
    if (text.trim() && (await ask(text))) setText("");
  };
  const decide = async (approved: boolean) => {
    try {
      await post("/api/notes/plan", { approved });
      if (ready) await ask(approved ? "I approve the plan. Go ahead." : "I don't want this plan. Ask me what to change.");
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
        {typing && <p className="message">{typing}</p>}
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
        {agent && (!ready || (agent.signedIn === null && !chat.some((m) => m.by === tool))) && !working && (
          <section className="setup">
            <h3>{!agent.installed ? `${agent.name} isn’t installed` : agent.signedIn === null ? `First time with ${agent.name}?` : `Sign in to ${agent.name}`}</h3>
            <p>{agent.installed ? "Run this once in a terminal to sign in. v-frames never sees your login." : INSTALL[agent.id]}</p>
            {agent.installed && <code>{agent.signIn}</code>}
            <Action onPress={look}>Check again</Action>
          </section>
        )}
        <details className="setup">
          <summary>Use another AI tool</summary>
          <p>Any tool that supports MCP can edit this project. Add this address to it. It gets the same editing tools and safety checks.</p>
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
          <select aria-label="AI tool" value={tool} disabled={working} onChange={(e) => setTool(e.target.value as Tool)}>
            {(agents?.tools ?? []).map((t) => (
              <option key={t.id} value={t.id}>
                {t.name}
                {t.installed ? "" : " (not installed)"}
              </option>
            ))}
          </select>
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
  return (
    <div className={`message ${m.from}`}>
      {m.by && <small>{NAMES[m.by]}</small>}
      <p>{m.text}</p>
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
      <Style />
    </details>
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
