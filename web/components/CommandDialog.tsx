"use client";

import { useEffect, useMemo, useState } from "react";
import { get } from "@/lib/api";
import { useEditor } from "@/lib/editor";
import type { CommandInfo } from "@/lib/types";
import { Action, Dialog } from "./ui";

/** Every editing command the engine has, for the ones without a button of their own. */
export function CommandDialog({ onClose }: { onClose: () => void }) {
  const { edit, fail, tell, selected } = useEditor();
  const [all, setAll] = useState<CommandInfo[]>([]);
  const [search, setSearch] = useState("");
  const [chosen, setChosen] = useState<CommandInfo | null>(null);
  const [inputs, setInputs] = useState("{}");
  const [problem, setProblem] = useState("");

  useEffect(() => {
    get<CommandInfo[]>("/api/commands").then(setAll, fail);
  }, [fail]);
  const found = useMemo(() => {
    const words = search.toLowerCase().split(/\s+/).filter(Boolean);
    return all.filter((c) => words.every((w) => `${c.id} ${c.label}`.toLowerCase().includes(w))).slice(0, 80);
  }, [all, search]);

  const choose = (c: CommandInfo) => {
    setChosen(c);
    setProblem("");
    const start: Record<string, unknown> = {};
    if (selected.length && c.params.includes('"clips"')) start.clips = selected;
    else if (selected.length && c.params.includes('"clip"')) start.clip = selected[0];
    setInputs(JSON.stringify(start, null, 2));
  };
  const run = async () => {
    if (!chosen) return;
    let params: Record<string, unknown>;
    try {
      params = JSON.parse(inputs) as Record<string, unknown>;
    } catch {
      setProblem("The inputs must be valid JSON");
      return;
    }
    if (await edit(chosen.label.replace("…", "").slice(0, 80), { id: chosen.id, params })) {
      tell(`${chosen.label.replace("…", "")} done`);
      onClose();
    } else setProblem("The command was refused, and nothing was changed. The reason is at the bottom of the screen.");
  };

  return (
    <Dialog title="All commands" onClose={onClose} wide>
      <div className="commands">
        <div className="stack">
          <input type="search" aria-label="Search commands" placeholder="Search mask, freeze, LUT, stabilise, multicam" value={search} onChange={(e) => setSearch(e.target.value)} autoFocus />
          <ul>
            {found.map((c) => (
              <li key={c.id}>
                <button type="button" aria-pressed={chosen?.id === c.id} onClick={() => choose(c)}>
                  {c.label}
                  <small>{c.id}</small>
                </button>
              </li>
            ))}
          </ul>
        </div>
        <div className="stack">
          {chosen ? (
            <>
              <h3>{chosen.label}</h3>
              <p className="hint">It accepts:</p>
              <code>{chosen.params}</code>
              <label className="field">
                <span>Inputs</span>
                <textarea rows={7} spellCheck={false} value={inputs} onChange={(e) => setInputs(e.target.value)} />
              </label>
              {problem && <p className="problem">{problem}</p>}
              <Action className="primary" onPress={run}>
                Run command
              </Action>
            </>
          ) : (
            <p className="hint">These are all the editing commands the engine has. The assistant uses the same ones. Each run is one undo step.</p>
          )}
        </div>
      </div>
    </Dialog>
  );
}
