"use client";

import Image from "next/image";
import { useState, type FormEvent } from "react";
import { get } from "@/lib/api";
import { useEditor } from "@/lib/editor";
import { TICKS } from "@/lib/types";
import { length } from "@/lib/values";
import { Action } from "./ui";

type Sort = "music" | "sound" | "image";

interface Work {
  id: string;
  title: string;
  by: string;
  page: string;
  url: string;
  licence: string;
  credit: boolean;
  seconds?: number | null;
  width?: number;
  height?: number;
  small?: string;
}

/** Searches Openverse for works that may be used in any video. Only a click on Add downloads one. */
export function FreeMedia() {
  const { act, tell, fail } = useEditor();
  const [kind, setKind] = useState<Sort>("music");
  const [words, setWords] = useState("");
  const [works, setWorks] = useState<Work[] | null>(null);
  const [busy, setBusy] = useState(false);

  const look = async (e: FormEvent) => {
    e.preventDefault();
    setBusy(true);
    try {
      setWorks((await get<{ works: Work[] }>(`/api/library?kind=${kind}&words=${encodeURIComponent(words)}`)).works);
    } catch (e) {
      fail(e);
    }
    setBusy(false);
  };
  const add = async (work: Work) => {
    if (await act("/api/library/add", { kind, id: work.id })) tell(work.credit ? "Added. This work needs its credit line in your video’s description: open it in Materials to copy it." : "Added to your materials");
  };

  return (
    <details className="free-media">
      <summary>Free music and pictures</summary>
      <form className="find-footage" role="search" aria-label="Free music and pictures" onSubmit={(e) => void look(e)}>
        <div className="row">
          <select
            aria-label="What to look for"
            value={kind}
            onChange={(e) => {
              setKind(e.target.value as Sort);
              setWorks(null);
            }}
          >
            <option value="music">Music</option>
            <option value="sound">Sounds</option>
            <option value="image">Pictures</option>
          </select>
          <input type="search" aria-label="Words to look for" placeholder="calm piano" value={words} onChange={(e) => setWords(e.target.value)} />
          <button disabled={busy || words.trim().length < 2}>{busy ? "Searching…" : "Search"}</button>
        </div>
      </form>
      <p className="hint">Your words go to Openverse, and playing or adding a work contacts the site it is on. All of these may be used in any video, ads too. Openverse allows only a few searches a day.</p>
      {works && !works.length && <p>Nothing found. Try one or two other words in English.</p>}
      <ul className="works">
        {works?.map((w) => (
          <li key={w.id}>
            {w.small && <Image src={w.small} alt="" width={64} height={48} unoptimized referrerPolicy="no-referrer" onError={(e) => (e.currentTarget.style.visibility = "hidden")} />}
            <div>
              <a href={w.page} target="_blank" rel="noreferrer">
                {w.title}
              </a>
              <small>
                {[w.by, w.licence, w.credit ? "needs a credit" : "", w.seconds ? length(w.seconds * TICKS) : "", w.width && w.height ? `${w.width} × ${w.height}` : ""].filter(Boolean).join(", ")}
              </small>
              {kind !== "image" && <audio controls preload="none" src={w.url} aria-label={`Listen to ${w.title}`} />}
            </div>
            <Action className="quiet" onPress={() => add(w)}>
              Add
            </Action>
          </li>
        ))}
      </ul>
    </details>
  );
}
