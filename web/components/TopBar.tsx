"use client";

import { useEditor } from "@/lib/editor";
import { FORMATS } from "@/lib/values";

export function TopBar({ onProjects, onExport, onCommands }: { onProjects: () => void; onExport: () => void; onCommands: () => void }) {
  const { state, command, recipe, tell } = useEditor();
  const settings = state?.sequence?.settings;
  if (!state || !settings) return null;
  const now = FORMATS.find((f) => f.width === settings.width && f.height === settings.height);

  const change = async (value: string) => {
    const [mode, id] = value.split(":");
    const format = FORMATS.find((f) => f.id === id);
    if (!format) return;
    const done = await recipe("format", { width: format.width, height: format.height, copy: mode === "copy" });
    if (done && mode === "copy") tell(`This is a ${format.name} copy. Your original is still in the project.`);
  };

  return (
    <header className="topbar">
      <strong>v-frames</strong>
      <button type="button" className="quiet project-name" onClick={onProjects} title="Projects">
        {state.project.name}
      </button>
      <span className="saved">{state.dirty ? "Saving…" : "Saved"}</span>
      <label className="format">
        <span className="hidden">Video shape</span>
        <select value="" onChange={(e) => void change(e.target.value)}>
          <option value="" disabled>
            {now?.name ?? `${settings.width} × ${settings.height}`}
          </option>
          <optgroup label="Change this video to">
            {FORMATS.filter((f) => f !== now).map((f) => (
              <option key={f.id} value={`change:${f.id}`}>
                {f.name}
              </option>
            ))}
          </optgroup>
          <optgroup label="Make a copy as">
            {FORMATS.filter((f) => f !== now).map((f) => (
              <option key={f.id} value={`copy:${f.id}`}>
                {f.name}
              </option>
            ))}
          </optgroup>
        </select>
      </label>
      <span className="grow" />
      <button type="button" className="quiet" disabled={!state.undo} title={state.undo ? `Undo ${state.undo}` : undefined} onClick={() => void command("edit.undo")}>
        Undo
      </button>
      <button type="button" className="quiet" disabled={!state.redo} title={state.redo ? `Redo ${state.redo}` : undefined} onClick={() => void command("edit.redo")}>
        Redo
      </button>
      <button type="button" className="quiet all-commands" onClick={onCommands} title="Ctrl K">
        All commands
      </button>
      <button type="button" className="primary" onClick={onExport} disabled={!state.sequence?.duration}>
        Export
      </button>
    </header>
  );
}
