"use client";

import { useEffect, useState } from "react";
import { EditorProvider, useEditor } from "@/lib/editor";
import { Assistant } from "./Assistant";
import { ClipPanel } from "./ClipPanel";
import { CommandDialog } from "./CommandDialog";
import { ExportDialog } from "./ExportDialog";
import { Library } from "./Library";
import { Offline } from "./Offline";
import { ProjectDialog } from "./ProjectDialog";
import { Timeline } from "./Timeline";
import { TopBar } from "./TopBar";
import { Transcript } from "./Transcript";
import { Notices, Tabs } from "./ui";
import { Viewer } from "./Viewer";

export function Studio() {
  return (
    <EditorProvider>
      <Workspace />
    </EditorProvider>
  );
}

type Dialog = "projects" | "export" | "commands" | null;

function Workspace() {
  const { state, status, selected } = useEditor();
  const [dialog, setDialog] = useState<Dialog>(null);
  const [side, setSide] = useState<"assistant" | "clip">("assistant");
  const [bottom, setBottom] = useState<"timeline" | "words">("timeline");
  /** On a phone only one panel fits under the picture. */
  const [phone, setPhone] = useState<"library" | "side" | "bottom">("side");

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setDialog("commands");
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  if (status === "offline") return <Offline />;
  if (!state) return <p className="waiting">Opening v-frames…</p>;
  if (!state.sequence) return <ProjectDialog />;

  return (
    <div className="studio" data-phone={phone}>
      <TopBar onProjects={() => setDialog("projects")} onExport={() => setDialog("export")} onCommands={() => setDialog("commands")} />
      <aside className="library" aria-label="Library">
        <Library />
      </aside>
      <Viewer />
      <aside className="side" aria-label="Assistant and clip settings">
        <Tabs
          label="Side panel"
          value={side}
          onChange={setSide}
          tabs={[
            ["assistant", "Assistant"],
            ["clip", selected.length > 1 ? `${selected.length} clips` : "Clip"],
          ]}
        />
        {side === "assistant" ? <Assistant /> : <ClipPanel />}
      </aside>
      <section className="bottom" aria-label="Timeline">
        <Tabs
          label="Timeline or words"
          value={bottom}
          onChange={setBottom}
          tabs={[
            ["timeline", "Timeline"],
            ["words", "Words"],
          ]}
        />
        {bottom === "timeline" ? <Timeline /> : <Transcript />}
      </section>
      <nav className="phone-nav" aria-label="Panels">
        {(
          [
            ["library", "Library"],
            ["side", "Assistant"],
            ["bottom", "Timeline"],
          ] as const
        ).map(([id, name]) => (
          <button key={id} type="button" aria-pressed={phone === id} onClick={() => setPhone(id)}>
            {name}
          </button>
        ))}
      </nav>
      {dialog === "projects" && <ProjectDialog onClose={() => setDialog(null)} />}
      {dialog === "export" && <ExportDialog onClose={() => setDialog(null)} />}
      {dialog === "commands" && <CommandDialog onClose={() => setDialog(null)} />}
      <Notices />
    </div>
  );
}
