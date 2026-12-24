"use client";

import { post } from "@/lib/api";
import { useEditor } from "@/lib/editor";
import { FORMATS } from "@/lib/values";
import { ThemeSwitch } from "./ThemeSwitch";
import { ViewSwitch, type View } from "./ViewSwitch";

export function TopBar({ onView, onProjects, onExport, onCommands }: { onView: (view: View) => void; onProjects: () => void; onExport: () => void; onCommands: () => void }) {
  const { state, command, recipe, tell, refresh, fail } = useEditor();
  const settings = state?.sequence?.settings;
  if (!state || !settings) return null;
  const now = FORMATS.find((f) => f.width === settings.width && f.height === settings.height);

  const change = async (value: string) => {
    const [mode, id] = value.split(":");
    const format = FORMATS.find((f) => f.id === id);
    if (!format) return;
    const done = await recipe("format", { width: format.width, height: format.height, copy: mode === "copy" });
    if (done && mode === "copy") tell(`This is a ${format.name} copy. Your original is in the list of videos at the top.`);
  };

  const open = async (item: number) => {
    try {
      await post("/api/video", { item });
      await refresh();
    } catch (e) {
      fail(e);
    }
  };

  return (
    <header className="topbar">
      <strong>v-frames</strong>
      <ViewSwitch view="editor" onView={onView} />
      <button type="button" className="quiet project-name" onClick={onProjects} title="Projects">
        {state.project.name}
      </button>
      {state.videos.length > 1 && (
        <label className="format">
          <span className="hidden">Video on the timeline</span>
          <select value={state.videos.find((v) => v.open)?.item} onChange={(e) => void open(Number(e.target.value))}>
            {state.videos.map((v) => (
              <option key={v.item} value={v.item}>
                {v.name}
              </option>
            ))}
          </select>
        </label>
      )}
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
      <ThemeSwitch />
      <button type="button" className="primary" onClick={onExport} disabled={!state.sequence?.duration}>
        Export
      </button>
    </header>
  );
}
