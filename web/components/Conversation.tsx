"use client";

import { Fragment, useEffect, useRef, useState, type ReactNode } from "react";
import { post } from "@/lib/api";
import { useEditor } from "@/lib/editor";
import type { ChatMessage, EditReport, Tool } from "@/lib/types";
import { GROUPS, TasteDialog } from "./TasteDialog";
import { Action } from "./ui";

const TOOL_WORDS: Record<string, string> = {
  edit: "Edited",
  recipe: "Edited",
  save_look: "Kept a look",
  get_project: "Read the project",
  get_transcript: "Read the spoken words",
  find_commands: "Looked up editing commands",
  add_captions: "Added captions",
  look: "Looked at the picture",
  measure_colour: "Measured the colours",
  listen: "Checked the sound",
  find_beats: "Found the beats",
  find_shots: "Studied the shots",
  find_footage: "Searched the footage",
  study_material: "Studied a material",
  compare: "Compared before and after",
  check_edit: "Checked the whole edit",
  propose_plan: "Wrote a plan",
  remember: "Saved a note",
  learn_taste: "Thought about your taste",
  learn_style: "Learned a style rule",
  undo_my_last_edit: "Took back its last edit",
  find_skills: "Looked for the right skills",
  read_skill: "Used skills",
  save_brief: "Saved what the video is for",
  speech_to_text: "Turned speech into text",
  make_voiceover: "Made a voiceover",
  make_sound: "Made a sound",
};

const NAMES: Record<Tool, string> = {
  claude: "Claude Code", codex: "Codex", antigravity: "Antigravity", claudeapi: "Claude", openai: "OpenAI", gemini: "Gemini", openrouter: "OpenRouter", ollama: "Ollama", custom: "Your service",
};

type Block = { steps: ChatMessage[] } | { message: ChatMessage };

/** What the AI did between two answers belongs together. */
function blocks(chat: ChatMessage[]): Block[] {
  const all: Block[] = [];
  // chats from before edits were saved only have the calls
  const saved = chat.some((m) => m.from === "edit");
  for (const m of chat) {
    // an edit shows as its result, which has its own message
    if (saved && m.from === "tool" && (m.tool === "edit" || m.tool === "recipe")) continue;
    const last = all.at(-1);
    if (m.from !== "tool" && m.from !== "edit") all.push({ message: m });
    else if (last && "steps" in last) last.steps.push(m);
    else all.push({ steps: [m] });
  }
  return all;
}

/** The AI whose answer came before this one, so its name shows only when it changes. */
function lastBy(all: Block[], before: number): Tool | undefined {
  for (let i = before - 1; i >= 0; i--) {
    const block = all[i];
    if ("message" in block && block.message.by) return block.message.by;
  }
}

export function Conversation({ onEdit, before }: { onEdit: (edit: EditReport) => void; before?: ReactNode }) {
  const { chat, typing, working, notes } = useEditor();
  const box = useRef<HTMLDivElement>(null);
  /** Follow the newest message, unless the person scrolled up to read. */
  const follow = useRef(true);
  const [taste, setTaste] = useState(false);
  const plan = notes?.plan;
  useEffect(() => {
    if (follow.current && box.current) box.current.scrollTop = box.current.scrollHeight;
  }, [chat.length, typing, plan, working]);
  const all = blocks(chat);

  return (
    <div
      className="messages"
      ref={box}
      tabIndex={0}
      role="log"
      aria-label="Chat"
      onScroll={(e) => {
        const { scrollHeight, scrollTop, clientHeight } = e.currentTarget;
        follow.current = scrollHeight - scrollTop - clientHeight < 80;
      }}
    >
      {before}
      {all.map((block, i) => {
        if ("steps" in block) return <Steps key={i} steps={block.steps} live={working && i === all.length - 1} onEdit={onEdit} />;
        const { message: m } = block;
        if (m.from === "learned")
          return (
            <button key={i} type="button" className="quiet learned" title="See your taste" onClick={() => setTaste(true)}>
              <small>Learned about your taste</small>
              {m.lessons?.map((l) => (
                <span key={l.id}>
                  <b>{GROUPS.find((g) => g.kinds.includes(l.kind))?.name}:</b> {l.text}
                </span>
              ))}
            </button>
          );
        const changed = m.by !== lastBy(all, i);
        return (
          <div key={i} className={`message ${m.from}`}>
            {changed && m.by && <small>{NAMES[m.by]}</small>}
            {m.from === "assistant" ? <Words text={m.text ?? ""} /> : m.text}
          </div>
        );
      })}
      {typing && (
        <div className="message assistant">
          <Words text={typing} />
        </div>
      )}
      {plan && <PlanCard key={`${plan.summary} ${plan.approval}`} />}
      <p className="working" role="status">
        {working && !typing && "Working"}
      </p>
      {taste && <TasteDialog onClose={() => setTaste(false)} />}
    </div>
  );
}

function Steps({ steps, live, onEdit }: { steps: ChatMessage[]; live: boolean; onEdit: (edit: EditReport) => void }) {
  const list = (
    <ul>
      {steps.map((m, i) => (
        <li key={i}>
          {m.edit ? (
            <button type="button" className="quiet" onClick={() => m.edit && onEdit(m.edit)}>
              {m.edit.label}
            </button>
          ) : (
            <>
              {TOOL_WORDS[m.tool ?? ""] ?? m.tool}
              {m.text && `: ${m.text}`}
            </>
          )}
        </li>
      ))}
    </ul>
  );
  if (live) return <div className="steps">{list}</div>;
  const names = [...new Set(steps.map((m) => m.edit?.label ?? TOOL_WORDS[m.tool ?? ""] ?? m.tool ?? ""))];
  return (
    <details className="steps">
      <summary>
        {names.slice(0, 3).join(", ")}
        {names.length > 3 && ` and ${names.length - 3} more`}
      </summary>
      {list}
    </details>
  );
}

function PlanCard() {
  const { notes, ask, tool, fail } = useEditor();
  const plan = notes?.plan;
  if (!plan) return null;
  const decide = async (approved: boolean) => {
    try {
      await post("/api/notes/plan", { approved });
      if (tool) await ask(approved ? "I approve the plan. Go ahead." : "I don't want this plan. Ask me what to change.");
    } catch (e) {
      fail(e);
    }
  };
  const shots = (
    <ol>
      {plan.shots.map((s, i) => (
        <li key={i}>
          <small>
            {s.start} to {s.end} s
          </small>
          <span>
            {s.picture}
            {s.sound && <em>{s.sound}</em>}
          </span>
        </li>
      ))}
    </ol>
  );
  if (plan.approval === "approved")
    return (
      <details className="plan">
        <summary>Approved plan</summary>
        <p>{plan.summary}</p>
        {shots}
      </details>
    );
  return (
    <section className="plan" aria-label="Plan">
      <h3>Is this plan right?</h3>
      <p>{plan.summary}</p>
      {shots}
      <div className="row">
        <Action className="primary" onPress={() => decide(true)}>
          Approve plan
        </Action>
        <Action onPress={() => decide(false)}>Reject</Action>
      </div>
    </section>
  );
}

const LIST = /^\s*([-*•]|\d+[.)])\s+/;

/** The little formatting AIs write: paragraphs, headings, lists, bold, italics, code and links. */
export function Words({ text }: { text: string }) {
  const lines = text.split("\n");
  const found: ReactNode[] = [];
  for (let i = 0; i < lines.length; ) {
    const from = i;
    const many = (test: (line: string) => boolean) => {
      while (i < lines.length && test(lines[i])) i++;
      return lines.slice(from, i);
    };
    if (!lines[i].trim()) i++;
    else if (lines[i].startsWith("```")) {
      i++;
      while (i < lines.length && !lines[i].startsWith("```")) i++;
      found.push(<pre key={from}>{lines.slice(from + 1, i).join("\n")}</pre>);
      i++;
    } else if (/^#{1,6}\s/.test(lines[i])) {
      found.push(<h4 key={from}>{inline(lines[i].replace(/^#+\s+/, ""))}</h4>);
      i++;
    } else if (LIST.test(lines[i])) {
      const items = many((l) => LIST.test(l)).map((l, n) => <li key={n}>{inline(l.replace(LIST, ""))}</li>);
      found.push(/^\s*\d/.test(lines[from]) ? <ol key={from}>{items}</ol> : <ul key={from}>{items}</ul>);
    } else {
      const paragraph = many((l) => !!l.trim() && !LIST.test(l) && !/^(#{1,6}\s|```)/.test(l));
      found.push(<p key={from}>{inline(paragraph.join("\n"))}</p>);
    }
  }
  return <div className="prose">{found}</div>;
}

function inline(text: string): ReactNode {
  return text.split(/(\*\*[^*\n]+\*\*|\*[^*\s](?:[^*\n]*[^*\s])?\*|`[^`\n]+`|\[[^\]\n]+\]\(https?:\/\/[^\s)]+\))/).map((part, i) => {
    // every second part is one of the formats
    if (i % 2 === 0) return <Fragment key={i}>{part}</Fragment>;
    if (part.startsWith("**")) return <b key={i}>{part.slice(2, -2)}</b>;
    if (part.startsWith("*")) return <em key={i}>{part.slice(1, -1)}</em>;
    if (part.startsWith("`")) return <code key={i}>{part.slice(1, -1)}</code>;
    const [words, address] = part.slice(1, -1).split("](");
    return (
      <a key={i} href={address} title={address} target="_blank" rel="noreferrer">
        {words}
      </a>
    );
  });
}
