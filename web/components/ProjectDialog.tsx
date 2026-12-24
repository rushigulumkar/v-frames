"use client";

import { useState, type FormEvent } from "react";
import { useEditor } from "@/lib/editor";
import { FORMATS } from "@/lib/values";
import { Projects } from "./Projects";
import { Dialog } from "./ui";

export function ProjectDialog({ onClose }: { onClose?: () => void }) {
  const { switchProject } = useEditor();
  const [name, setName] = useState("");
  const [format, setFormat] = useState<string>("short");
  const [fps, setFps] = useState(30);
  const [busy, setBusy] = useState(false);

  const go = async (path: string, body: object) => {
    setBusy(true);
    const done = await switchProject(path, body);
    setBusy(false);
    if (done) onClose?.();
  };
  const create = (e: FormEvent) => {
    e.preventDefault();
    const { width, height } = FORMATS.find((f) => f.id === format) ?? FORMATS[0];
    void go("/api/projects", { name, width, height, fps });
  };

  return (
    <Dialog title={onClose ? "Projects" : "v-frames"} onClose={onClose}>
      <form onSubmit={create} className="stack">
        <h3>New video</h3>
        <label className="field">
          <span>Name</span>
          <input value={name} onChange={(e) => setName(e.target.value)} required maxLength={80} autoFocus />
        </label>
        <fieldset className="shapes">
          <legend>Shape</legend>
          {FORMATS.map((f) => (
            <label key={f.id}>
              <input type="radio" name="format" value={f.id} checked={format === f.id} onChange={() => setFormat(f.id)} />
              <i style={{ aspectRatio: `${f.width} / ${f.height}` }} data-tall={f.height > f.width || undefined} />
              <b>{f.name}</b>
              <small>{f.use}</small>
            </label>
          ))}
        </fieldset>
        <label className="field">
          <span>Frames a second</span>
          <select value={fps} onChange={(e) => setFps(Number(e.target.value))}>
            <option value={24}>24, film look</option>
            <option value={25}>25, European TV</option>
            <option value={30}>30, most online video</option>
            <option value={60}>60, extra smooth</option>
          </select>
        </label>
        <button className="primary" disabled={busy}>
          {busy ? "Creating…" : "Create video"}
        </button>
      </form>
      <Projects onOpened={onClose} />
    </Dialog>
  );
}
