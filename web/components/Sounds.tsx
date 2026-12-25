"use client";

import { useEffect, useState } from "react";
import { get } from "@/lib/api";
import { useEditor } from "@/lib/editor";
import { Action, NumberField } from "./ui";

type Sort = "music" | "effect" | "ambience";

interface Maker {
  folder: string;
  kinds: { id: Sort; ready: boolean; least: number; most: number }[];
}

const SORTS: Record<Sort, { name: string; seconds: number; example: string; track: string }> = {
  music: { name: "Background music", seconds: 30, example: "Warm lo-fi jazz, soft electric piano, brushed drums, calm morning", track: "A3" },
  effect: { name: "Sound effect", seconds: 3, example: "Hot coffee being poured into a ceramic cup, close up", track: "A4" },
  ambience: { name: "Ambience", seconds: 20, example: "A quiet cafe in the morning, soft murmur, cups and spoons", track: "A4" },
};

export function Sounds() {
  const { act, fail, tell, playhead } = useEditor();
  const [maker, setMaker] = useState<Maker | null>(null);
  const [kind, setKind] = useState<Sort>("music");
  const [text, setText] = useState("");
  const [seconds, setSeconds] = useState(SORTS.music.seconds);
  const [place, setPlace] = useState(true);

  useEffect(() => {
    get<Maker>("/api/sounds").then(setMaker, fail);
  }, [fail]);

  const make = async () => {
    if (await act("/api/sounds/make", { kind, text, seconds, place: place ? playhead : null })) tell(place ? "The sound is on the timeline" : "The sound is in Materials");
  };

  if (!maker) return <p>Loading…</p>;
  const now = maker.kinds.find((k) => k.id === kind);
  return (
    <div className="stack">
      <h3>Music and sounds from words</h3>
      {!now?.ready && (
        <p className="problem">
          The sound maker isn’t installed for this kind of sound. The README says how to get it, under “Music and sounds from words”. It belongs in <code>{maker.folder}</code>
        </p>
      )}
      <label className="field">
        <span>What to make</span>
        <select
          value={kind}
          onChange={(e) => {
            const next = e.target.value as Sort;
            setKind(next);
            setSeconds(SORTS[next].seconds);
          }}
        >
          {maker.kinds.map((k) => (
            <option key={k.id} value={k.id}>
              {SORTS[k.id].name}
            </option>
          ))}
        </select>
      </label>
      <label className="field">
        <span>What it should sound like, in English</span>
        <textarea rows={4} maxLength={500} placeholder={SORTS[kind].example} value={text} onChange={(e) => setText(e.target.value)} />
      </label>
      <NumberField label="Length" unit="seconds" value={seconds} min={now?.least} max={now?.most} onCommit={setSeconds} />
      <label className="check">
        <input type="checkbox" checked={place} onChange={(e) => setPlace(e.target.checked)} />
        Put it on the timeline at the playhead
      </label>
      <Action className="primary" onPress={make} disabled={text.trim().length < 3 || !now?.ready}>
        Make sound
      </Action>
      <p className="hint">Made on this computer, in about a minute. It needs most of the graphics card, so it can’t run during an export. Each try sounds different. You may use the result in any video, ads too.</p>
    </div>
  );
}
