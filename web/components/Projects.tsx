"use client";

import { useCallback, useEffect, useState, type FormEvent } from "react";
import { get, post } from "@/lib/api";
import { useEditor, type Compared } from "@/lib/editor";
import { Action, Dialog } from "./ui";

interface Version {
  id: number;
  /** What was sent or done next, or the name the person gave it. */
  why: string;
  named: boolean;
}
interface Deleted {
  id: number;
  name: string;
  deleted: number;
}

const when = (seconds: number) => new Date(seconds * 1000).toLocaleString([], { dateStyle: "medium", timeStyle: "short" });

export function ProjectsDialog({ onClose }: { onClose: () => void }) {
  return (
    <Dialog title="Your videos" onClose={onClose}>
      <Projects onOpened={onClose} />
    </Dialog>
  );
}

/** Every project, with another name, earlier versions and the way out for each. */
export function Projects({ onOpened }: { onOpened?: () => void }) {
  const { projects, state, working, switchProject, compare, tell, fail } = useEditor();
  const [open, setOpen] = useState<{ name: string; what: "rename" | "versions" | "delete" } | null>(null);
  const [deleted, setDeleted] = useState<Deleted[]>([]);
  useEffect(() => {
    get<Deleted[]>("/api/projects/deleted").then(setDeleted, fail);
  }, [projects, fail]);
  const show = (name: string, what: "rename" | "versions" | "delete") => setOpen(open?.name === name && open.what === what ? null : { name, what });
  const now = state?.sequence ? state.project.name : null;

  const besides = (version: Compared) => {
    compare(version);
    onOpened?.();
  };
  const start = async (path: string, body: object) => {
    if (await switchProject(path, body)) onOpened?.();
  };
  const remove = async (name: string) => {
    try {
      setDeleted(await post<Deleted[]>("/api/projects/delete", { name }));
      setOpen(null);
      tell(`Deleted ${name}. You can still bring it back from this list.`);
    } catch (e) {
      fail(e);
    }
  };

  return (
    <>
      {projects.length > 0 && (
        <section className="stack">
          <h3>Open a project</h3>
          <ul className="projects">
            {projects.map((name) => (
              <li key={name}>
                <div className="project">
                  <button type="button" className="quiet name" disabled={working && name !== now} aria-current={name === now ? "page" : undefined} onClick={() => void (name === now ? onOpened?.() : start("/api/projects/open", { name }))}>
                    {name}
                    {name === now && <small>Open now</small>}
                  </button>
                  {(
                    [
                      ["rename", "Rename"],
                      ["versions", "Earlier versions"],
                      ["delete", "Delete"],
                    ] as const
                  ).map(([what, label]) => (
                    <button key={what} type="button" className="quiet" aria-expanded={open?.name === name && open.what === what} onClick={() => show(name, what)}>
                      {label}
                      <span className="hidden">: {name}</span>
                    </button>
                  ))}
                </div>
                {open?.name === name && open.what === "rename" && <Rename name={name} onDone={() => setOpen(null)} />}
                {open?.name === name && open.what === "versions" && <Versions name={name} open={name === now} onBack={(id) => start("/api/projects/versions", { name, id })} onCompare={besides} />}
                {open?.name === name && open.what === "delete" && (
                  <div className="row more">
                    <p>Delete this video, its chat and its plan? You can bring it back later. Your footage and finished exports stay.</p>
                    <Action onPress={() => remove(name)}>Delete video</Action>
                    <button type="button" className="quiet" onClick={() => setOpen(null)}>
                      Keep it
                    </button>
                  </div>
                )}
              </li>
            ))}
          </ul>
        </section>
      )}
      {deleted.length > 0 && <Gone deleted={deleted} setDeleted={setDeleted} />}
    </>
  );
}

function Rename({ name, onDone }: { name: string; onDone: () => void }) {
  const { fail } = useEditor();
  const [to, setTo] = useState(name);
  const save = async (e: FormEvent) => {
    e.preventDefault();
    try {
      await post("/api/projects/rename", { name, to });
      onDone();
    } catch (e) {
      fail(e);
    }
  };
  return (
    <form className="row more" onSubmit={(e) => void save(e)}>
      <input aria-label={`New name for ${name}`} value={to} maxLength={80} required autoFocus onChange={(e) => setTo(e.target.value)} />
      <button disabled={!to.trim() || to.trim() === name}>Save name</button>
    </form>
  );
}

function Versions({ name, open, onBack, onCompare }: { name: string; open: boolean; onBack: (id: number) => Promise<void>; onCompare: (version: Compared) => void }) {
  const { fail, working } = useEditor();
  const [versions, setVersions] = useState<Version[] | null>(null);
  const [label, setLabel] = useState("");
  useEffect(() => {
    get<Version[]>(`/api/projects/versions?name=${encodeURIComponent(name)}`).then(setVersions, fail);
  }, [name, fail]);
  if (!versions) return <p className="hint more">Looking for versions…</p>;
  const keep = async (e: FormEvent) => {
    e.preventDefault();
    try {
      setVersions(await post<Version[]>("/api/projects/versions/keep", { name: label }));
      setLabel("");
    } catch (e) {
      fail(e);
    }
  };
  return (
    <div className="more stack">
      {open && (
        <form className="row" onSubmit={(e) => void keep(e)}>
          <input aria-label="Name for how the video is now" value={label} maxLength={80} placeholder="Cut approved" onChange={(e) => setLabel(e.target.value)} />
          <button disabled={!label.trim()}>Keep how it is now</button>
        </form>
      )}
      <p className="hint">{versions.length ? "Going back keeps how the video is now, so you can return to it." : "None yet. v-frames keeps one before each message you send, and every few minutes while you edit."}</p>
      <ul className="versions">
        {versions.map((v) => (
          <li key={v.id}>
            <span>
              {when(v.id)}
              {v.why && <small>{v.named ? v.why : `Before: ${v.why}`}</small>}
            </span>
            {open && (
              <button type="button" className="quiet" onClick={() => onCompare({ id: v.id, name: v.named ? v.why : when(v.id) })}>
                Compare<span className="hidden"> with {when(v.id)}</span>
              </button>
            )}
            <Action disabled={working} onPress={() => onBack(v.id)}>
              Go back to this
            </Action>
          </li>
        ))}
      </ul>
    </div>
  );
}

function Gone({ deleted, setDeleted }: { deleted: Deleted[]; setDeleted: (all: Deleted[]) => void }) {
  const { tell, fail } = useEditor();
  const [sure, setSure] = useState<number | null>(null);
  const back = useCallback(
    async (id: number) => {
      try {
        const { name } = await post<{ name: string }>(`/api/projects/deleted/${id}/restore`);
        tell(`${name} is back in the list`);
      } catch (e) {
        fail(e);
      }
    },
    [tell, fail],
  );
  const forGood = async (id: number) => {
    try {
      setDeleted(await post<Deleted[]>(`/api/projects/deleted/${id}/remove`));
    } catch (e) {
      fail(e);
    }
  };
  return (
    <details>
      <summary>Deleted videos ({deleted.length})</summary>
      <ul className="versions">
        {deleted.map((d) => (
          <li key={d.id}>
            <span>
              {d.name}
              <small>Deleted {when(d.deleted)}</small>
            </span>
            <Action onPress={() => back(d.id)}>Bring back</Action>
            {sure === d.id ? (
              <Action className="quiet danger" onPress={() => forGood(d.id)}>
                Yes, delete for good
              </Action>
            ) : (
              <button type="button" className="quiet" onClick={() => setSure(d.id)}>
                Delete for good
              </button>
            )}
          </li>
        ))}
      </ul>
    </details>
  );
}
