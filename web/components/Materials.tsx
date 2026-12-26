"use client";

import Image from "next/image";
import { useEffect, useState, type DragEvent, type FormEvent } from "react";
import { get, post, upload } from "@/lib/api";
import { useEditor } from "@/lib/editor";
import { TICKS, type Kind, type Material } from "@/lib/types";
import { KINDS, length } from "@/lib/values";
import { FreeMedia } from "./FreeMedia";
import { Ideas } from "./Ideas";
import { placeMaterial } from "./place";
import { Action } from "./ui";

export function Materials() {
  const editor = useEditor();
  const { items, tell, fail, refresh } = editor;
  const [uploads, setUploads] = useState<Record<string, number>>({});
  const [open, setOpen] = useState<number | null>(null);
  const [over, setOver] = useState<Kind | null>(null);

  const add = async (kind: Kind, files: File[]) => {
    for (const file of files) {
      const key = `${kind} ${file.name}`;
      const progress = (part: number) => setUploads((u) => ({ ...u, [key]: part }));
      progress(0);
      try {
        await upload(`/api/materials/${kind}?name=${encodeURIComponent(file.name)}`, file, progress);
        await refresh();
      } catch (e) {
        fail(e);
      }
      setUploads((u) => Object.fromEntries(Object.entries(u).filter(([k]) => k !== key)));
    }
  };

  const fromPath = async (kind: Kind, one: string) => {
    const path = window.prompt(`Full path of the ${one} on this computer. Large files are used where they are, without a copy.`)?.trim().replace(/^"|"$/g, "");
    if (path && (await editor.act(`/api/materials/${kind}/from-path`, { path }))) tell("Added");
  };

  return (
    <>
      {items.size > 0 && <FindFootage onOpen={setOpen} />}
      <FreeMedia />
      <Ideas />
      {KINDS.map(({ kind, name: bin, shown: name = bin, one, accept }) => {
    const mine = [...items.values()].filter((m) => m.kind === kind);
    const busy = Object.entries(uploads).filter(([k]) => k.startsWith(`${kind} `));
    const drop = (e: DragEvent) => {
      setOver(null);
      if (!e.dataTransfer.files.length) return;
      e.preventDefault();
      void add(kind, [...e.dataTransfer.files]);
    };
    return (
      <section
        key={kind}
        className="kind"
        data-over={over === kind || undefined}
        onDragOver={(e) => {
          if (!e.dataTransfer.types.includes("Files")) return;
          e.preventDefault();
          setOver(kind);
        }}
        onDragLeave={() => setOver(null)}
        onDrop={drop}
      >
        <header>
          <i className="swatch" data-kind={kind} />
          <h3>{name}</h3>
          <button type="button" className="quiet" onClick={() => void fromPath(kind, one)} title="Use a file where it is, without copying it">
            Path
          </button>
          <label className="button quiet">
            Add
            <input
              type="file"
              multiple
              accept={accept}
              aria-label={`Add ${name.toLowerCase()}`}
              onChange={(e) => {
                const files = [...(e.target.files ?? [])];
                e.target.value = "";
                void add(kind, files);
              }}
            />
          </label>
        </header>
        {busy.map(([key, part]) => (
          <p key={key} className="uploading">
            {key.slice(kind.length + 1)}
            <progress value={part} />
          </p>
        ))}
        {mine.map((m) => (
          <Item key={m.item} material={m} open={open === m.item} onToggle={() => setOpen(open === m.item ? null : m.item)} />
        ))}
      </section>
    );
  })}
    </>
  );
}

interface Moment {
  item: number;
  kind: Kind;
  name: string;
  second: number | null;
  text: string | null;
}

/** Looks through the assistant's notes about each shot, the spoken words and the file names. */
function FindFootage({ onOpen }: { onOpen: (item: number) => void }) {
  const { state, fail } = useEditor();
  const [words, setWords] = useState("");
  const [found, setFound] = useState<{ moments: Moment[]; notLookedAtYet: string[] } | null>(null);
  const look = async (e: FormEvent) => {
    e.preventDefault();
    try {
      setFound(await get(`/api/footage?name=${encodeURIComponent(words)}`));
    } catch (e) {
      fail(e);
    }
  };
  return (
    <form className="find-footage" role="search" onSubmit={(e) => void look(e)}>
      <div className="row">
        <input
          type="search"
          aria-label="Search your footage"
          placeholder="Search your footage"
          value={words}
          onChange={(e) => {
            setWords(e.target.value);
            if (!e.target.value) setFound(null);
          }}
        />
        <button disabled={!words.trim()}>Search</button>
      </div>
      {found && !found.moments.length && <p>Nothing found.</p>}
      {found?.moments.map((m, i) => (
        <button key={i} type="button" className="material-row" onClick={() => onOpen(m.item)}>
          {m.kind === "video" || m.kind === "image" || m.kind === "reference" ? (
            <Image src={`/api/items/${m.item}/thumb?t=${Math.round((m.second ?? 0) * TICKS)}&v=${state?.opened}`} alt="" width={44} height={32} />
          ) : (
            <i className="swatch wide" data-kind={m.kind} />
          )}
          <span>
            {m.text ?? m.name}
            {m.text && <small>{m.name}</small>}
          </span>
          {m.second !== null && <small>{m.second.toFixed(1)} s</small>}
        </button>
      ))}
      {found && found.notLookedAtYet.length > 0 && <p className="hint">The assistant has not looked at {found.notLookedAtYet.length === 1 ? "one file" : `${found.notLookedAtYet.length} files`} yet. Ask it to look at your footage to find more.</p>}
    </form>
  );
}

interface LensFacts {
  camera: string;
  lens: string;
  focalLength: number | null;
  /** The focal length as it would be on a full-frame camera, which is what `says` goes by. */
  fullFrame: number | null;
  says: string;
}

/** What the camera wrote into the file. Most files that were edited or sent before have nothing. */
function Lens({ item }: { item: number }) {
  const [lens, setLens] = useState<LensFacts | null>(null);
  useEffect(() => {
    let current = true;
    get<LensFacts | null>(`/api/items/${item}/lens`).then(
      (found) => current && setLens(found),
      () => {},
    );
    return () => {
      current = false;
    };
  }, [item]);
  const like = lens?.fullFrame && lens.fullFrame !== lens.focalLength ? `like ${Math.round(lens.fullFrame)} mm on a full-frame camera` : "";
  return (
    lens && (
      <p>
        {[lens.camera, lens.lens || (lens.focalLength && `${lens.focalLength} mm`), like].filter(Boolean).join(", ")}. {lens.says && `${lens.says}.`}
      </p>
    )
  );
}

function Item({ material: m, open, onToggle }: { material: Material; open: boolean; onToggle: () => void }) {
  const editor = useEditor();
  const [found, setFound] = useState("");
  const [sure, setSure] = useState(false);
  const used = [...editor.clips.values()].filter(({ clip }) => clip.item === m.item).length;
  const source = editor.notes?.sources[m.item];
  const picture = m.kind === "video" || m.kind === "image" || m.kind === "reference";
  const speech = m.kind === "video" || m.kind === "voiceover";

  const study = async (what: "beats" | "shots") => {
    try {
      if (what === "beats") {
        const { bpm, beats } = await get<{ bpm: number; beats: number[] }>(`/api/items/${m.item}/beats`);
        setFound(`${Math.round(bpm)} beats a minute, ${beats.length} beats found`);
      } else {
        const { shots, seconds } = await get<{ seconds: number; shots: { seconds: number }[] }>(`/api/items/${m.item}/shots`);
        setFound(`${shots.length} ${shots.length === 1 ? "shot" : "shots"}, ${(seconds / shots.length).toFixed(1)} s each on average. ${shots.slice(0, 24).map((s) => `${s.seconds} s`).join(", ")}`);
      }
    } catch (e) {
      editor.fail(e);
    }
  };

  return (
    <div className="material" data-open={open || undefined}>
      <button
        type="button"
        className="material-row"
        aria-expanded={open}
        onClick={onToggle}
        draggable={m.kind !== "reference"}
        onDragStart={(e) => e.dataTransfer.setData("application/x-vframes-item", String(m.item))}
      >
        {picture ? <Image src={`/api/items/${m.item}/thumb?t=${Math.min(TICKS, Math.floor(m.duration / 2))}&v=${editor.state?.opened}`} alt="" width={44} height={32} /> : <i className="swatch wide" data-kind={m.kind} />}
        <span>{m.name}</span>
        {m.kind !== "image" && <small>{length(m.duration)}</small>}
      </button>
      {open && (
        <div className="material-more">
          {m.kind === "reference" ? <p>For studying only. It can’t go in your video.</p> : <Action onPress={() => placeMaterial(editor, m)}>Add to timeline</Action>}
          {m.kind === "music" && <Action onPress={() => study("beats")}>Find the beats</Action>}
          {(m.kind === "video" || (m.kind === "reference" && !/\.(png|jpe?g|webp|gif|bmp|tiff?|heic|avif)$/i.test(m.name))) && <Action onPress={() => study("shots")}>Find the shots</Action>}
          {speech && (
            <Action onPress={async () => (await editor.act("/api/transcript", { items: [m.item] })) && editor.tell("Listening to the speech. The words appear under Words.")}>Speech to text</Action>
          )}
          {m.kind === "video" && (
            <Action
              onPress={async () => {
                try {
                  await post(`/api/items/${m.item}/proxy`);
                  editor.tell("Making a light copy in the background. The player uses it; exports use the original.");
                } catch (e) {
                  editor.fail(e);
                }
              }}
            >
              Make playback lighter
            </Action>
          )}
          {found && <p>{found}</p>}
          {(m.kind === "video" || m.kind === "image") && <Lens item={m.item} />}
          <label className="field">
            <span>Where it came from, and its licence</span>
            <input
              key={source?.licence}
              defaultValue={source ? [source.origin, source.licence].filter(Boolean).join(". ") : ""}
              placeholder="Filmed by us"
              onBlur={(e) => {
                if (e.target.value === e.target.defaultValue) return;
                post("/api/notes/source", { item: m.item, source: { origin: "", licence: e.target.value, madeWithAi: source?.madeWithAi ?? false } }).catch(editor.fail);
              }}
            />
          </label>
          {source?.madeWithAi && <p>Made with AI. Some platforms ask you to label this.</p>}
          {sure ? (
            <div className="sure" role="group" aria-label={`Delete ${m.name}?`}>
              <p>
                {used ? "It is used in your video and will be taken out of it too. " : "It will be taken out of this project. "}
                Undo brings it back. The file stays on your computer.
              </p>
              <Action
                className="danger"
                onPress={async () => {
                  if (await editor.act(`/api/items/${m.item}/delete`)) editor.tell(`Deleted ${m.name}. Undo brings it back.`);
                }}
              >
                Delete
              </Action>
              <button type="button" autoFocus onClick={() => setSure(false)}>
                Keep
              </button>
            </div>
          ) : (
            <button type="button" className="quiet danger" onClick={() => setSure(true)}>
              Delete…
            </button>
          )}
        </div>
      )}
    </div>
  );
}
