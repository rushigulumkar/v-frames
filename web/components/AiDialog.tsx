"use client";

import { useEffect, useState, type FormEvent } from "react";
import { get, post } from "@/lib/api";
import { useEditor } from "@/lib/editor";
import type { Agents, App, Service, ServiceId, Tool } from "@/lib/types";
import { Action, Dialog } from "./ui";

const INSTALL: Record<App, string> = {
  claude: "Install Claude Code from claude.com/claude-code.",
  codex: "Install the Codex command-line tool from OpenAI. The Codex app alone is not enough.",
  antigravity: "Install Antigravity’s command-line tool, agy. The Antigravity app alone is not enough.",
};

const ABOUT: Record<ServiceId, string> = {
  claudeapi: "Paid through your Claude Console account, not your claude.ai plan. Anthropic keeps messages to its newest models for 30 days. If the model declines a message, another Claude model may answer.",
  openai: "Paid through your OpenAI account.",
  gemini: "Paid through your Google AI account.",
  openrouter: "One key for models from many companies.",
  ollama: "Free. The model runs on this computer, so start Ollama first. It needs a model that can use tools and see pictures.",
  custom: "Any service that works like OpenAI’s chat completions.",
};

const NEEDS = { key: "Needs a key", address: "Needs an address", model: "Choose a model" };

/** Choose which AI does the editing, and connect new ones. */
export function AiDialog({ onClose }: { onClose: () => void }) {
  const { agents, lookForAgents, tool, setTool } = useEditor();
  const pick = (id: Tool) =>
    tool === id ? (
      <small>In use</small>
    ) : (
      <button
        type="button"
        onClick={() => {
          setTool(id);
          onClose();
        }}
      >
        Use
      </button>
    );
  return (
    <Dialog title="AI settings" onClose={onClose}>
      <p className="hint">The AI you choose gets your messages, the words spoken in your footage and small pictures from your video. Your files stay on this computer.</p>
      <section className="stack">
        <h3>With your own key</h3>
        <ul className="ais">
          {agents?.services.map((s) => (
            <li key={s.id}>
              <details>
                <summary>
                  <b>{s.name}</b>
                  <small>{s.missing ? NEEDS[s.missing] : s.model}</small>
                </summary>
                <ServiceForm service={s} />
              </details>
              {!s.missing && pick(s.id)}
            </li>
          ))}
        </ul>
      </section>
      <section className="stack">
        <h3>With a program on this computer</h3>
        <ul className="ais">
          {agents?.tools.map((t) => (
            <li key={t.id}>
              <details>
                <summary>
                  <b>{t.name}</b>
                  <small>{!t.installed ? "Not installed" : t.signedIn === false ? "Not signed in" : t.signedIn ? "Ready" : "Installed"}</small>
                </summary>
                <div className="stack">
                  <p>{t.installed ? "It uses your own account. To sign in, run this once in a terminal. v-frames never sees your login." : INSTALL[t.id]}</p>
                  {t.installed && <code>{t.signIn}</code>}
                </div>
              </details>
              {t.installed && t.signedIn !== false && pick(t.id)}
            </li>
          ))}
        </ul>
        <div className="row">
          <Action onPress={lookForAgents}>Check again</Action>
        </div>
      </section>
      <section className="stack">
        <h3>Your style</h3>
        <Style />
      </section>
      <section>
        <details>
          <summary>Use another AI tool</summary>
          <div className="stack">
            <p>Any tool that supports MCP can edit this project. Add this address to it. It gets the same editing tools and safety checks.</p>
            <code>{agents?.address ?? "…"}</code>
          </div>
        </details>
      </section>
    </Dialog>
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
      <span>The AI follows this in every video</span>
      <textarea key={saved} rows={3} defaultValue={saved} placeholder={"- Yellow captions\n- No fast zooms"} onBlur={(e) => void save(e.target.value)} />
    </label>
  );
}

function ServiceForm({ service: s }: { service: Service }) {
  const { setAgents, fail, tell } = useEditor();
  const [key, setKey] = useState("");
  const [address, setAddress] = useState(s.address ?? "");
  const [models, setModels] = useState<{ id: string; name: string }[] | null>(null);
  const [busy, setBusy] = useState(false);

  const change = async (body: object) => {
    const next = await post<Agents>(`/api/agents/${s.id}`, body);
    setAgents(next);
    return next.services.find((n) => n.id === s.id);
  };
  /** Reading the list of models costs nothing, and shows that the key works. */
  const listModels = async () => setModels((await get<{ models: { id: string; name: string }[] }>(`/api/agents/${s.id}/models`)).models);
  const run = async (work: () => Promise<unknown>) => {
    setBusy(true);
    await work().catch(fail);
    setBusy(false);
  };
  const connect = (e: FormEvent) => {
    e.preventDefault();
    void run(async () => {
      const now = await change({ ...(key && { key }), ...(s.id === "custom" && { address }) });
      setKey("");
      await listModels();
      tell(now?.missing === "model" ? "Connected. Now choose a model." : `${s.name} is connected`);
    });
  };

  return (
    <div className="stack">
      <p className="hint">{ABOUT[s.id]}</p>
      {s.id !== "ollama" && (
        <form className="stack" onSubmit={connect}>
          {s.id === "custom" && (
            <label className="field">
              <span>Address</span>
              <input type="url" required value={address} onChange={(e) => setAddress(e.target.value)} placeholder="https://api.example.com/v1" />
            </label>
          )}
          <label className="field">
            <span>
              Key
              {s.keyPage && (
                <>
                  .{" "}
                  <a href={s.keyPage} target="_blank" rel="noreferrer">
                    Get a key
                  </a>
                </>
              )}
            </span>
            <input type="password" autoComplete="off" spellCheck={false} value={key} onChange={(e) => setKey(e.target.value)} placeholder={s.keySaved ? "Saved on this computer. Enter a new one to replace it." : ""} />
          </label>
          <div className="row">
            <button className="primary" disabled={busy || (s.id !== "custom" && !key)}>
              {busy ? "Connecting…" : "Connect"}
            </button>
            {s.keySaved && (
              <button type="button" className="quiet danger" disabled={busy} onClick={() => void run(() => change({ key: "" }))}>
                Remove key
              </button>
            )}
          </div>
        </form>
      )}
      {(s.missing === null || s.missing === "model") &&
        (models ? (
          <label className="field">
            <span>Model</span>
            <select value={s.model} disabled={busy} onChange={(e) => void run(() => change({ model: e.target.value }))}>
              {!models.some((m) => m.id === s.model) && <option value={s.model}>{s.model || "Choose a model"}</option>}
              {models.map((m) => (
                <option key={m.id} value={m.id}>
                  {m.name}
                </option>
              ))}
            </select>
          </label>
        ) : (
          <div className="row">
            <button type="button" disabled={busy} onClick={() => void run(listModels)}>
              {s.model ? "Change the model" : "Choose a model"}
            </button>
          </div>
        ))}
    </div>
  );
}
