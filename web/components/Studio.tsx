"use client";

import { useEffect, useState } from "react";
import { flushSync } from "react-dom";
import { EditorProvider, useEditor } from "@/lib/editor";
import { Assistant } from "./Assistant";
import { Chat } from "./Chat";
import { ClipPanel } from "./ClipPanel";
import { CommandDialog } from "./CommandDialog";
import { Divider } from "./Divider";
import { ExportDialog } from "./ExportDialog";
import { Library } from "./Library";
import { Offline } from "./Offline";
import { ProjectDialog } from "./ProjectDialog";
import { Timeline } from "./Timeline";
import { TopBar } from "./TopBar";
import { Transcript } from "./Transcript";
import { Notices, Tabs } from "./ui";
import { Viewer } from "./Viewer";
import type { View } from "./ViewSwitch";

export function Studio() {
  return (
    <EditorProvider>
      <Workspace />
    </EditorProvider>
  );
}

type Dialog = "projects" | "export" | "commands" | null;
const VIEW = "v-frames.view";

function Workspace() {
  const { state, status, selected } = useEditor();
  const [dialog, setDialog] = useState<Dialog>(null);
  const [view, setView] = useState<View>(() => (typeof window !== "undefined" && localStorage.getItem(VIEW) === "editor" ? "editor" : "chat"));
  const open = (next: View) => {
    localStorage.setItem(VIEW, next);
    setView(next);
  };
  const [side, setSide] = useState<"assistant" | "clip">("assistant");
  const [bottom, setBottom] = useState<"timeline" | "words">("timeline");
  /** On a phone only one panel fits under the picture. */
  const [phone, setPhone] = useState<"library" | "side" | "bottom">("side");

  /** Show the selected clip's text, ready to be changed. */
  const write = () => {
    flushSync(() => {
      setSide("clip");
      setPhone("side");
    });
    const box = document.querySelector<HTMLTextAreaElement>("[data-clip-text]");
    box?.focus();
    box?.setSelectionRange(box.value.length, box.value.length);
  };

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
  if (view === "chat" || !state.sequence)
    return (
      <>
        <Chat onView={open} onExport={() => setDialog("export")} />
        {dialog === "export" && <ExportDialog onClose={() => setDialog(null)} />}
      </>
    );

  return (
    <div className="studio" data-phone={phone}>
      <TopBar onView={open} onProjects={() => setDialog("projects")} onExport={() => setDialog("export")} onCommands={() => setDialog("commands")} />
      <aside className="library" aria-label="Library">
        <Library />
        <Divider name="library" label="Width of the library" edge="right" rest=".viewer" normal={300} />
      </aside>
      <Viewer
        onComment={() => {
          setSide("assistant");
          setPhone("side");
        }}
      />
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
        <Divider name="side" label="Width of the side panel" edge="left" rest=".viewer" normal={340} />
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
        {bottom === "timeline" ? <Timeline onWrite={write} /> : <Transcript />}
        <Divider name="bottom" label="Height of the timeline" edge="top" rest=".viewer" normal={300} keep={180} />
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
