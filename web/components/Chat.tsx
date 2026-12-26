"use client";

import { useState } from "react";
import { useEditor } from "@/lib/editor";
import { FORMATS } from "@/lib/values";
import { Composer, useFiles } from "./Composer";
import { Conversation } from "./Conversation";
import { Divider } from "./Divider";
import { Materials } from "./Materials";
import { ProjectsDialog } from "./Projects";
import { TasteDialog } from "./TasteDialog";
import { Tokens } from "./Tokens";
import { ThemeSwitch } from "./ThemeSwitch";
import { Notices, Tabs } from "./ui";
import { Viewer } from "./Viewer";
import { ViewSwitch, type View } from "./ViewSwitch";

const EXAMPLES = [
  "Cut my talking video into a 30-second reel with captions",
  "Make a photo reel that changes on the beat of my music",
  "Study my reference video and edit my clips the same way",
];

/** The main screen: say what you want, and the AI edits the video. */
export function Chat({ onView, onExport }: { onView: (view: View) => void; onExport: () => void }) {
  const { state, chat, working, clips, seek, switchProject, command, projects: videos, draft: text, setDraft: setText } = useEditor();
  const files = useFiles();
  const [asked, setAsked] = useState(false);
  const [tall, setTall] = useState(true);
  const [beside, setBeside] = useState(() => window.innerWidth > 1100);
  const [tab, setTab] = useState<"video" | "files">("video");
  /** Only matters on a narrow screen, where the list lies over the chat. */
  const [list, setList] = useState(false);
  const [over, setOver] = useState(false);
  const [taste, setTaste] = useState(false);
  const [manage, setManage] = useState(false);

  const project = state?.sequence ? state.project.name : null;
  const starting = asked || !project;

  const create = async (words: string) => {
    if (!starting) return true;
    const first = words.replace(/[^\p{L}\p{N} ]+/gu, " ").split(/\s+/).filter(Boolean).slice(0, 6).join(" ").slice(0, 50) || "New video";
    const taken = new Set(videos.map((v) => v.toLowerCase()));
    let name = first;
    for (let n = 2; taken.has(name.toLowerCase()); n++) name = `${first} ${n}`;
    const { width, height } = FORMATS.find((f) => f.id === (tall ? "short" : "long")) ?? FORMATS[0];
    const done = await switchProject("/api/projects", { name, width, height, fps: 30 });
    if (done) setAsked(false);
    return done;
  };
  const open = async (name: string) => {
    if (name === project || (await switchProject("/api/projects/open", { name }))) {
      setAsked(false);
      setList(false);
    }
  };

  return (
    <div className="chat-app" data-list={list || undefined} data-beside={(beside && !starting) || undefined}>
      <header className="topbar">
        <strong>v-frames</strong>
        <ViewSwitch view="chat" onView={onView} ready={!starting} />
        <button type="button" className="quiet narrow" aria-expanded={list} onClick={() => setList(true)}>
          Videos
        </button>
        {!starting && <h1>{project}</h1>}
        <span className="grow" />
        {!starting && (
          <>
            <button type="button" className="quiet" disabled={!state?.undo || working} title={state?.undo ? `Undo ${state.undo}` : undefined} onClick={() => void command("edit.undo")}>
              Undo
            </button>
            <button type="button" className="quiet" aria-pressed={beside} onClick={() => setBeside(!beside)}>
              Preview
            </button>
          </>
        )}
        <ThemeSwitch />
        {!starting && (
          <button type="button" className="primary" disabled={!state?.sequence?.duration} onClick={onExport}>
            Export
          </button>
        )}
      </header>
      <nav className="videos" aria-label="Your videos">
        <button
          type="button"
          disabled={working}
          onClick={() => {
            setAsked(true);
            setList(false);
          }}
        >
          New video
        </button>
        <ul>
          {videos.map((name) => (
            <li key={name}>
              <button type="button" className="quiet" aria-current={!starting && name === project ? "page" : undefined} disabled={working && name !== project} title={working && name !== project ? "Wait until the AI is done, or stop it" : name} onClick={() => void open(name)}>
                {name}
              </button>
            </li>
          ))}
        </ul>
        <button type="button" className="quiet" onClick={() => setManage(true)}>
          Manage videos
        </button>
        <button type="button" className="quiet" onClick={() => setTaste(true)}>
          Your taste
        </button>
        <Divider name="videos" label="Width of the list of videos" edge="right" rest=".talk" normal={230} keep={360} />
      </nav>
      {manage && <ProjectsDialog onClose={() => setManage(false)} />}
      {taste && <TasteDialog onClose={() => setTaste(false)} />}
      {list && <button type="button" className="shade" aria-label="Close the list" onClick={() => setList(false)} />}

      <main
        className="talk"
        data-start={starting || undefined}
        data-over={over || undefined}
        onDragOver={(e) => {
          if (!e.dataTransfer.types.includes("Files")) return;
          e.preventDefault();
          setOver(true);
        }}
        onDragLeave={(e) => !e.currentTarget.contains(e.relatedTarget as Node | null) && setOver(false)}
        onDrop={(e) => {
          setOver(false);
          if (!e.dataTransfer.files.length) return;
          e.preventDefault();
          files.add([...e.dataTransfer.files]);
        }}
      >
        {starting ? (
          <div className="start">
            <h2>What video do you want to make?</h2>
            <ul>
              {EXAMPLES.map((example) => (
                <li key={example}>
                  <button
                    type="button"
                    className="quiet"
                    onClick={() => {
                      setText(example);
                      document.getElementById("message")?.focus();
                    }}
                  >
                    {example}
                  </button>
                </li>
              ))}
            </ul>
          </div>
        ) : (
          <Conversation
            before={!chat.length && <p className="hint">Say what you want. Add your clips, photos, music, or a reference video or picture here too.</p>}
            onEdit={(edit) => {
              const times = [...edit.added, ...edit.changed].flatMap((id) => clips.get(id)?.clip.start ?? []);
              if (times.length) seek(Math.min(...times));
              setTab("video");
              setBeside(true);
            }}
          />
        )}
        <Composer files={files} text={text} setText={setText} prepare={create} placeholder={starting ? "Describe your video, and drop your files here" : "Ask for a change, or say what comes next"}>
          {starting && (
            <fieldset className="shape">
              <legend className="hidden">Shape</legend>
              {[true, false].map((t) => (
                <label key={String(t)}>
                  <input type="radio" name="shape" checked={tall === t} onChange={() => setTall(t)} />
                  <i data-tall={t || undefined} />
                  {t ? "9:16" : "16:9"}
                </label>
              ))}
            </fieldset>
          )}
        </Composer>
        {!starting && <Tokens />}
      </main>

      {beside && !starting && (
        <aside className="beside" aria-label="Preview and files">
          <Tabs
            label="Beside the chat"
            value={tab}
            onChange={setTab}
            tabs={[
              ["video", "Video"],
              ["files", "Files"],
            ]}
          />
          {tab === "video" && <Viewer onComment={() => window.innerWidth <= 760 && setBeside(false)} />}
          {tab === "files" && (
            <div className="panel">
              <Materials />
            </div>
          )}
          <button type="button" className="narrow" onClick={() => setBeside(false)}>
            Back to the chat
          </button>
          <Divider name="beside" label="Width of the preview" edge="left" rest=".talk" normal={420} keep={360} />
        </aside>
      )}
      <Notices />
    </div>
  );
}
