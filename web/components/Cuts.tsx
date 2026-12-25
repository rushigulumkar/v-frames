"use client";

import Image from "next/image";
import { useState } from "react";
import { get } from "@/lib/api";
import { useEditor } from "@/lib/editor";
import { TICKS } from "@/lib/types";
import { Action, NumberField } from "./ui";

interface Match {
  item: number;
  name: string;
  second: number;
  alike: number;
  zoom: number;
  shift: [number, number];
}

interface Told {
  results: { warning?: string; note?: string };
}

/** Ways to hide the cut at the end of the selected clip. */
export function Cuts() {
  const { state, selected, clips, recipe, tell, fail, looking, seek } = useEditor();
  const [frames, setFrames] = useState(8);
  const [seconds, setSeconds] = useState(3);
  const [found, setFound] = useState<{ clip: number; matches: Match[]; note: string } | null>(null);

  const pictures = selected.filter((id) => clips.get(id)?.track[0] === "V");
  const clip = pictures.length === 1 ? pictures[0] : null;
  const no = clip === null || !!looking;

  const hide = async (name: string, more: object, done: string) => {
    const r = await recipe(name, { clip, ...more });
    if (!r) return;
    const { warning, note } = (r as unknown as Told).results;
    tell(warning ?? note ?? done);
  };
  const look = async () => {
    if (clip === null) return;
    try {
      setFound({ clip, ...(await get<{ matches: Match[]; note: string }>(`/api/matches/${clip}`)) });
    } catch (e) {
      fail(e);
    }
  };
  const put = async (m: Match) => {
    const end = clips.get(found?.clip ?? -1)?.clip;
    if (!found || !(await recipe("match_cut", { clip: found.clip, item: m.item, second: m.second, zoom: m.zoom, shift: m.shift, seconds }))) return;
    setFound(null);
    if (end) seek(end.start + end.duration);
  };

  return (
    <>
      <h3>Hide a cut</h3>
      <p className="hint">Select the clip before the cut.</p>
      <div className="technique">
        <span>Something that passes the camera pulls the next shot in</span>
        <Action disabled={no} onPress={() => hide("object_wipe", {}, "The next shot comes in behind what passes")}>
          Wipe
        </Action>
      </div>
      <div className="technique">
        <NumberField label="Smooth a jump in a face" unit="frames" value={frames} min={2} max={30} onCommit={setFrames} />
        <Action disabled={no} onPress={() => hide("smooth_cut", { frames }, "The cut is smooth now, at the best moment near it")}>
          Smooth
        </Action>
      </div>
      <div className="technique">
        <NumberField label="Match cut: a shot that looks alike" unit="seconds" value={seconds} min={0.5} max={60} step={0.5} onCommit={setSeconds} />
        <Action disabled={no} onPress={look}>
          Find
        </Action>
      </div>
      {found && (
        <>
          <ul className="matches" aria-label="Shots that look alike">
            {found.matches.map((m) => (
              <li key={`${m.item} ${m.second}`}>
                <button type="button" disabled={!!looking} onClick={() => void put(m)} title={`${m.name}, from ${m.second} s`}>
                  <Image src={`/api/items/${m.item}/thumb?t=${Math.round(m.second * TICKS)}&v=${state?.opened}`} alt="" width={120} height={68} />
                  <span>{m.name}</span>
                  <small>
                    {m.second} s, {m.alike} % alike
                  </small>
                </button>
              </li>
            ))}
          </ul>
          <p className="hint">{found.matches.some((m) => m.alike >= 55) ? "Click a shot to put it right after the clip." : "Nothing here matches well. A cut on a movement may work better."}</p>
        </>
      )}
    </>
  );
}
