"use client";

import Image from "next/image";
import { useEffect, useRef, useState, type FormEvent } from "react";
import { get, post } from "@/lib/api";
import { useEditor } from "@/lib/editor";
import { TICKS } from "@/lib/types";
import { length } from "@/lib/values";
import { Action, Dialog, Tabs } from "./ui";

type Sort = "video" | "image" | "music" | "sound";
type Place = "pexels" | "pixabay" | "openverse";

interface Work {
  id: string;
  kind: Sort;
  place: Place;
  title: string;
  by: string;
  page: string;
  url: string;
  licence: string;
  credit: boolean;
  seconds?: number | null;
  width?: number | null;
  height?: number | null;
  small?: string | null;
}

interface Found {
  works: Work[];
  /** The library to ask when these don't fit. */
  next: Place | null;
  problems: string[];
}

const SORTS: [Sort, string][] = [
  ["video", "Videos"],
  ["image", "Pictures"],
  ["music", "Music"],
  ["sound", "Sounds"],
];
const PLACES: Record<Place, { name: string; page: string }> = {
  pexels: { name: "Pexels", page: "https://www.pexels.com" },
  pixabay: { name: "Pixabay", page: "https://pixabay.com" },
  openverse: { name: "Openverse", page: "https://openverse.org" },
};
/** How many of each kind are shown while all kinds are listed together. */
const FEW = 8;
const nameOf = (w: Work) => `${w.place} ${w.kind} ${w.id}`;
const about = (w: Work) => [w.by, w.seconds ? length(w.seconds * TICKS) : "", w.width && w.height ? `${w.width} × ${w.height}` : "", w.credit ? "needs a credit" : ""].filter(Boolean).join(", ");

/** One search for free videos, pictures, music and sounds. What it finds opens in a large window. */
export function FreeMedia() {
  const [words, setWords] = useState("");
  const [asked, setAsked] = useState<string | null>(null);

  return (
    <>
      <form
        className="find-footage"
        role="search"
        aria-label="Free videos, pictures and music"
        onSubmit={(e) => {
          e.preventDefault();
          setAsked(words.trim());
        }}
      >
        <div className="row">
          <input type="search" aria-label="Search free videos, pictures and music" placeholder="Search free videos, pictures, music" value={words} onChange={(e) => setWords(e.target.value)} />
          <button disabled={words.trim().length < 2}>Search</button>
        </div>
      </form>
      {asked !== null && <Finder first={asked} onWords={setWords} onClose={() => setAsked(null)} />}
    </>
  );
}

/** The large window. Only a click on Add downloads a work. */
function Finder({ first, onWords, onClose }: { first: string; onWords: (words: string) => void; onClose: () => void }) {
  const { act, tell, fail } = useEditor();
  const [words, setWords] = useState(first);
  const [searched, setSearched] = useState(first);
  const [tab, setTab] = useState<Sort | "all">("all");
  const [found, setFound] = useState<Partial<Record<Sort, Found>>>({});
  const [waiting, setWaiting] = useState<Sort[]>([]);
  const [open, setOpen] = useState<Work | null>(null);
  const [added, setAdded] = useState<string[]>([]);
  const [keys, setKeys] = useState(false);
  const [credit, setCredit] = useState(false);
  /** Answers to an earlier search are thrown away. */
  const turn = useRef(0);

  const ask = async (sort: Sort, text: string, only?: Place, withCredit = credit) => {
    const mine = turn.current;
    setWaiting((all) => [...all, sort]);
    let answer: Found;
    try {
      answer = await get<Found>(`/api/library?kind=${sort}&words=${encodeURIComponent(text)}${only ? `&only=${only}` : ""}${withCredit ? "&credit=true" : ""}`);
    } catch (e) {
      answer = { works: [], next: null, problems: [e instanceof Error ? e.message : "The search failed"] };
    }
    if (mine !== turn.current) return;
    setFound((all) => {
      const before = (only && all[sort]?.works) || [];
      const known = new Set(before.map(nameOf));
      return { ...all, [sort]: { ...answer, works: [...before, ...answer.works.filter((w) => !known.has(nameOf(w)))] } };
    });
    setWaiting((all) => all.filter((s) => s !== sort));
  };
  /** Only the kinds that are looked at are searched, because the libraries count every search. */
  const search = (text: string, where: Sort | "all", withCredit = credit) => {
    turn.current++;
    setSearched(text);
    setFound({});
    setWaiting([]);
    setOpen(null);
    for (const [sort] of SORTS) if (where === "all" || where === sort) void ask(sort, text, undefined, withCredit);
  };
  const started = useRef(false);
  useEffect(() => {
    if (started.current) return;
    started.current = true;
    search(first, "all");
  });

  const choose = (next: Sort | "all") => {
    setTab(next);
    setOpen(null);
    for (const [sort] of SORTS) if ((next === "all" || next === sort) && !found[sort] && !waiting.includes(sort)) void ask(sort, searched);
  };
  const submit = (e: FormEvent) => {
    e.preventDefault();
    const text = words.trim();
    if (text.length < 2) return;
    onWords(text);
    search(text, tab);
  };
  const add = async (w: Work) => {
    if (!(await act("/api/library/add", { kind: w.kind, place: w.place, id: w.id }))) return;
    setAdded((all) => [...all, nameOf(w)]);
    tell(w.credit ? "Added. This work needs its credit line in your video’s description: open it in Materials to copy it." : "Added to your materials");
  };
  const button = (w: Work) =>
    added.includes(nameOf(w)) ? (
      <span className="added">Added</span>
    ) : (
      <Action className="primary" onPress={() => add(w)}>
        Add
      </Action>
    );

  return (
    <Dialog title="Free videos, pictures and music" className="finder" onClose={onClose}>
      <form className="row" role="search" onSubmit={submit}>
        <input type="search" aria-label="Words to look for" placeholder="city at night" value={words} onChange={(e) => setWords(e.target.value)} />
        <button className="primary" disabled={words.trim().length < 2}>
          Search
        </button>
        <button type="button" className="quiet" aria-expanded={keys} onClick={() => setKeys(!keys)}>
          Keys
        </button>
      </form>
      {keys && <Keys fail={fail} onSaved={() => search(searched, tab)} />}
      <Tabs label="What to look for" value={tab} onChange={choose} tabs={[["all", "All"], ...SORTS]} />
      <label className="check">
        <input
          type="checkbox"
          checked={credit}
          onChange={(e) => {
            setCredit(e.target.checked);
            search(searched, tab, e.target.checked);
          }}
        />
        Also show works that need a credit line (more music)
      </label>
      {open ? (
        <div className="closer">
          <button type="button" className="quiet" autoFocus onClick={() => setOpen(null)}>
            ← Back to the results
          </button>
          {open.kind === "video" ? (
            <video key={open.url} src={open.url} poster={open.small ?? undefined} controls autoPlay loop muted playsInline aria-label={open.title} />
          ) : (
            // eslint-disable-next-line @next/next/no-img-element -- its size isn't known before it loads
            <img src={open.url} alt={open.title} referrerPolicy="no-referrer" />
          )}
          <div className="row">
            <About work={open} />
            <span className="grow" />
            {button(open)}
          </div>
        </div>
      ) : (
        <div className="results">
          {SORTS.filter(([sort]) => tab === "all" || tab === sort).map(([sort, name]) => {
            const { works = [], next, problems = [] } = found[sort] ?? {};
            const busy = waiting.includes(sort);
            const shown = tab === "all" ? works.slice(0, FEW) : works;
            return (
              <section key={sort} aria-label={name} aria-busy={busy}>
                <header className="row">
                  <h3>{name}</h3>
                  <span className="grow" />
                  {tab === "all" && works.length > FEW && (
                    <button type="button" className="quiet" onClick={() => choose(sort)}>
                      See all {works.length}
                    </button>
                  )}
                </header>
                {problems.map((p) => (
                  <p key={p} className="hint">
                    {p}
                  </p>
                ))}
                {!busy && found[sort] && !works.length && !problems.length && <p className="hint">Nothing found. Try one or two other words in English.</p>}
                <ul className={sort === "video" || sort === "image" ? "cards" : "sounds"}>
                  {shown.map((w) => (
                    <li key={nameOf(w)}>
                      {sort === "video" || sort === "image" ? (
                        <button type="button" className="quiet look" aria-label={`See ${w.title} larger`} onClick={() => setOpen(w)}>
                          {w.kind === "video" ? <Moving work={w} /> : <Image src={w.small ?? w.url} alt="" width={320} height={200} unoptimized referrerPolicy="no-referrer" />}
                        </button>
                      ) : (
                        <audio controls preload="none" src={w.url} aria-label={`Listen to ${w.title}`} />
                      )}
                      <div className="row">
                        <About work={w} />
                        <span className="grow" />
                        {button(w)}
                      </div>
                    </li>
                  ))}
                </ul>
                {busy && <p role="status">Searching…</p>}
                {!busy && next && (tab !== "all" || works.length <= FEW) && (
                  <button type="button" onClick={() => void ask(sort, searched, next)}>
                    Search {PLACES[next].name} too
                  </button>
                )}
              </section>
            );
          })}
        </div>
      )}
      <p className="hint">
        Videos and pictures provided by <Site place="pexels" />, <Site place="pixabay" /> and <Site place="openverse" />, music and sounds by <Site place="openverse" />. Your words go to them, and previews load from their sites. They are free to use, ads too, and need no credit unless it says so. Look for watermarks, logos and brands before you add one.
      </p>
    </Dialog>
  );
}

function Site({ place }: { place: Place }) {
  return (
    <a href={PLACES[place].page} target="_blank" rel="noreferrer">
      {PLACES[place].name}
    </a>
  );
}

function About({ work }: { work: Work }) {
  return (
    <div className="about">
      <a href={work.page} target="_blank" rel="noreferrer" title={work.title}>
        {work.title}
      </a>
      <small>{about(work)}</small>
      <small>
        {work.licence}, from {PLACES[work.place].name}
      </small>
    </div>
  );
}

/** A still that plays while the pointer is on it. */
function Moving({ work }: { work: Work }) {
  return (
    <video
      src={work.url}
      poster={work.small ?? undefined}
      preload="none"
      muted
      loop
      playsInline
      onPointerEnter={(e) => void e.currentTarget.play().catch(() => {})}
      onPointerLeave={(e) => e.currentTarget.pause()}
    />
  );
}

/** Pexels and Pixabay need a free key. The saved ones never come back to the browser. */
function Keys({ fail, onSaved }: { fail: (e: unknown) => void; onSaved: () => void }) {
  const [saved, setSaved] = useState<Record<string, boolean>>({});
  useEffect(() => {
    get<Record<string, boolean>>("/api/library/keys").then(setSaved, fail);
  }, [fail]);

  const save = async (place: Place, key: string) => {
    try {
      setSaved(await post<Record<string, boolean>>("/api/library/keys", { place, key }));
      onSaved();
      return true;
    } catch (e) {
      fail(e);
      return false;
    }
  };
  return (
    <div className="keys">
      <p className="hint">Videos need a free key from Pexels or Pixabay. Make an account there, copy the key and paste it here. It is kept only on this computer.</p>
      <KeyField place="pexels" page="https://www.pexels.com/api/" saved={!!saved.pexels} save={save} />
      <KeyField place="pixabay" page="https://pixabay.com/api/docs/" saved={!!saved.pixabay} save={save} />
    </div>
  );
}

function KeyField({ place, page, saved, save }: { place: Place; page: string; saved: boolean; save: (place: Place, key: string) => Promise<boolean> }) {
  const [key, setKey] = useState("");
  const { name } = PLACES[place];
  const keep = async () => {
    if (await save(place, key.trim())) setKey("");
  };
  return (
    <div className="row">
      <label>
        <span>
          {name} key,{" "}
          <a href={page} target="_blank" rel="noreferrer">
            get one
          </a>
        </span>
        <input type="password" autoComplete="off" spellCheck={false} value={key} onChange={(e) => setKey(e.target.value)} placeholder={saved ? "Saved. Enter a new one to replace it." : ""} />
      </label>
      <Action disabled={!key.trim()} onPress={keep}>
        Save
      </Action>
      {saved && (
        <Action className="quiet danger" onPress={() => save(place, "")}>
          Remove
        </Action>
      )}
    </div>
  );
}
