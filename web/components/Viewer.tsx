"use client";

import { useCallback, useEffect, useRef, useState } from "react";
import { get } from "@/lib/api";
import { useEditor, type Compared, type Pointing } from "@/lib/editor";
import { TICKS } from "@/lib/types";
import { clock } from "@/lib/values";
import { Scopes } from "./Scopes";
import { usePlayback } from "@/lib/usePlayback";

const typingIn = (e: KeyboardEvent) => e.target instanceof HTMLElement && (e.target.closest("input, textarea, select, dialog") !== null || e.target.isContentEditable);

/** Asks for one picture at a time: while one is on its way, only the newest wish is remembered. */
function usePicture(url: string) {
  const [picture, setPicture] = useState<string | null>(null);
  const [slow, setSlow] = useState(false);
  const loading = useRef(false);
  const wish = useRef("");
  const shown = useRef("");
  const load = useCallback(function loadLatest() {
    if (loading.current || !wish.current || wish.current === shown.current) return;
    const next = wish.current;
    loading.current = true;
    const image = new window.Image();
    const waiting = setTimeout(() => setSlow(true), 600);
    const done = (ok: boolean) => {
      clearTimeout(waiting);
      setSlow(false);
      loading.current = false;
      shown.current = next;
      if (ok) setPicture(next);
      loadLatest();
    };
    image.onload = () => done(true);
    image.onerror = () => done(false);
    image.src = next;
  }, []);
  useEffect(() => {
    wish.current = url;
    load();
  }, [url, load]);
  return { picture: url ? picture : null, slow };
}

/** The player. `onComment` brings the message box into view. */
export function Viewer({ onComment }: { onComment: () => void }) {
  const editor = useEditor();
  const { state, seen, playhead, setPlayhead, seek, fail, selected, edit, command, setDraft, pointing, setPointing, compared, compare } = editor;
  const [guides, setGuides] = useState(false);
  const [scopes, setScopes] = useState(false);
  const sequence = state?.sequence;
  const frame = state?.frameTicks || 1;
  const duration = sequence?.duration ?? 0;
  const { playing, play, stop } = usePlayback({ duration, playhead, onTime: setPlayhead, onProblem: fail });

  const at = Math.min(Math.round(playhead / frame) * frame, Math.max(0, duration - frame));
  const wide = playing ? 360 : 1080;
  const { picture, slow } = usePicture(`/api/frame?t=${at}&w=${wide}&v=${state?.opened}.${state?.version}.${seen}`);
  const then = usePicture(compared ? `/api/frame?t=${at}&w=${wide}&version=${compared.id}&v=${state?.opened}` : "");

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (typingIn(e) || document.querySelector("dialog[open]")) return;
      const key = e.key.toLowerCase();
      const mod = e.ctrlKey || e.metaKey;
      const step = (e.shiftKey ? 10 : 1) * frame;
      const actions: Record<string, () => void> = {
        " ": () => (playing ? stop() : play()),
        k: stop,
        l: play,
        j: () => seek(playhead - 5 * step),
        arrowleft: () => seek(playhead - step),
        arrowright: () => seek(playhead + step),
        home: () => seek(0),
        end: () => seek(duration),
        s: () => void edit("Split", { id: "timeline.razor", params: { time: at, ...(selected.length === 1 ? { clip: selected[0] } : {}) } }),
        delete: () => selected.length && void edit(e.shiftKey ? "Delete and close the gap" : "Delete", { id: "timeline.delete", params: { clips: selected, ripple: e.shiftKey } }),
        m: () => void edit("Add marker", { id: "markers.add", params: { target: "program", time: at } }),
      };
      actions.backspace = actions.delete;
      if (mod && key === "z") {
        e.preventDefault();
        void command(e.shiftKey ? "edit.redo" : "edit.undo");
      } else if (!mod && actions[key]) {
        // a focused button keeps its own space bar
        if (key === " " && e.target instanceof HTMLElement && e.target.closest("button")) return;
        e.preventDefault();
        actions[key]();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [playing, play, stop, seek, playhead, frame, duration, at, selected, edit, command]);

  /** Start a message about the picture that is shown now. */
  const comment = () => {
    stop();
    setDraft((text) => `${text.trimEnd()}${text.trim() ? "\n" : ""}At ${(at / TICKS).toFixed(1)} seconds: `);
    onComment();
    // the message box may only appear with this click
    setTimeout(() => document.getElementById("message")?.focus());
  };

  if (!sequence) return null;
  const { width, height } = sequence.settings;
  const tall = height > width;
  const shape = { aspectRatio: `${width} / ${height}`, "--ratio": width / height } as React.CSSProperties;
  return (
    <main className="viewer">
      {compared && <Differences version={compared} onClose={() => compare(null)} />}
      <div className="stage" data-two={compared ? (tall ? "tall" : "wide") : undefined}>
        {compared && (
          <div className="picture" style={shape}>
            {then.picture ? (
              // eslint-disable-next-line @next/next/no-img-element -- live frames from this computer; there is nothing to optimise
              <img src={then.picture} alt="The earlier version at the playhead" />
            ) : (
              <p>Loading the earlier version…</p>
            )}
            <span className="which">Before</span>
          </div>
        )}
        <div className="picture" style={shape}>
          {compared && <span className="which">Now</span>}
          {duration > 0 && picture ? (
            // eslint-disable-next-line @next/next/no-img-element -- live frames from this computer; there is nothing to optimise
            <img src={picture} alt="The video at the playhead" />
          ) : (
            <p>{duration ? "Loading the picture…" : "Add materials, or tell the assistant what you want to make."}</p>
          )}
          {guides && (
            <div className="guides" data-tall={tall || undefined} aria-hidden="true">
              <i />
              <span>{tall ? "Keep text inside. App buttons and descriptions cover the rest." : "Keep text inside. Player controls cover the rest."}</span>
            </div>
          )}
          {pointing && picture && <Point to={pointing} set={setPointing} />}
        </div>
      </div>
      {pointing && (
        <div className="pointing">
          <p role="status">{pointing.say}</p>
          {pointing.points && !pointing.area && !pointing.most && (
            <button
              type="button"
              disabled={pointing.points.length < 2}
              onClick={() => {
                pointing.done(pointing.points ?? []);
                setPointing(null);
              }}
            >
              Done
            </button>
          )}
          <button type="button" className="quiet" onClick={() => setPointing(null)}>
            Cancel
          </button>
        </div>
      )}
      {scopes && duration > 0 && !playing && <Scopes time={at} version={state?.version ?? ""} />}
      <div className="transport">
        <button type="button" className="play" onClick={playing ? stop : play} disabled={!duration}>
          {playing ? "Pause" : "Play"}
        </button>
        <output>
          {clock(playhead, frame)} <small>of {clock(duration, frame)}</small>
        </output>
        <input type="range" aria-label="Position" min={0} max={Math.max(1, duration)} step={frame} value={Math.min(playhead, duration)} onChange={(e) => seek(Number(e.target.value))} />
        {slow && <small>Rendering…</small>}
        <button type="button" className="quiet" disabled={!duration} title="Write to the assistant about this moment" onClick={comment}>
          Comment here
        </button>
        <label className="check">
          <input type="checkbox" checked={guides} onChange={(e) => setGuides(e.target.checked)} />
          Safe area
        </label>
        <label className="check">
          <input type="checkbox" checked={scopes} onChange={(e) => setScopes(e.target.checked)} />
          Colour graphs
        </label>
      </div>
    </main>
  );
}

interface Difference {
  seconds: { then: number; now: number };
  captionsChanged: boolean;
  places: { at: number; second: number; text: string }[];
  more: number;
}

/** What changed since an earlier version, each with a way to its place. */
function Differences({ version, onClose }: { version: Compared; onClose: () => void }) {
  const { state, seek, fail } = useEditor();
  const [found, setFound] = useState<Difference | null>(null);
  const now = state?.version;
  useEffect(() => {
    let current = true;
    get<Difference>(`/api/projects/versions/${version.id}/differences`).then(
      (d) => current && setFound(d),
      (e) => {
        if (!current) return;
        fail(e);
        onClose();
      },
    );
    return () => {
      current = false;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps -- onClose is a new function on every render
  }, [version.id, now, fail]);
  return (
    <section className="differences" aria-label="Compared with an earlier version">
      <p>
        Before: <b>{version.name}</b>
        {found && (found.seconds.then === found.seconds.now ? `. Both last ${found.seconds.now} s` : `. It was ${found.seconds.then} s, now ${found.seconds.now} s`)}
        {found?.captionsChanged && ". The captions changed"}
      </p>
      {found && found.places.length > 0 && (
        <details>
          <summary>
            {found.places.length + found.more} {found.places.length + found.more === 1 ? "difference" : "differences"}
          </summary>
          <ul>
            {found.places.map((p, i) => (
              <li key={i}>
                <button type="button" className="quiet" onClick={() => seek(p.at)}>
                  {p.second} s: {p.text}
                </button>
              </li>
            ))}
            {found.more > 0 && <li>and {found.more} more</li>}
          </ul>
        </details>
      )}
      {found && !found.places.length && !found.captionsChanged && <small>No clip is different</small>}
      <button type="button" onClick={onClose}>
        Close
      </button>
    </section>
  );
}

/** Covers the picture while the person shows where something is. */
function Point({ to, set }: { to: Pointing; set: (next: Pointing | null) => void }) {
  useEffect(() => {
    const stop = (e: KeyboardEvent) => e.key === "Escape" && set(null);
    window.addEventListener("keydown", stop);
    return () => window.removeEventListener("keydown", stop);
  }, [set]);
  const click = (e: React.MouseEvent<HTMLButtonElement>) => {
    const box = e.currentTarget.getBoundingClientRect();
    // the keyboard has no place of its own, so it means the middle
    const at: [number, number] = e.detail ? [(e.clientX - box.left) / box.width, (e.clientY - box.top) / box.height] : [0.5, 0.5];
    if (to.area && !e.detail) {
      set(null);
      return to.done([[0.4, 0.4], [0.6, 0.6]]);
    }
    const last = to.area ? 2 : to.most;
    if (to.points && to.points.length + 1 !== last) return set({ ...to, points: [...to.points, at] });
    set(null);
    to.done([...(to.points ?? []), at]);
  };
  const [over, setOver] = useState<[number, number] | null>(null);
  const from = to.area ? to.points?.[0] : undefined;
  return (
    <button
      type="button"
      className="point"
      aria-label={to.say}
      onClick={click}
      onMouseMove={(e) => {
        if (!from) return;
        const box = e.currentTarget.getBoundingClientRect();
        setOver([(e.clientX - box.left) / box.width, (e.clientY - box.top) / box.height]);
      }}
    >
      {from && over && (
        <b style={{ left: `${Math.min(from[0], over[0]) * 100}%`, top: `${Math.min(from[1], over[1]) * 100}%`, width: `${Math.abs(from[0] - over[0]) * 100}%`, height: `${Math.abs(from[1] - over[1]) * 100}%` }} />
      )}
      {to.points && (
        <svg viewBox="0 0 1 1" preserveAspectRatio="none" aria-hidden="true">
          <polyline points={to.points.map((p) => p.join(",")).join(" ")} />
        </svg>
      )}
      {to.points?.map(([x, y], i) => <i key={i} style={{ left: `${x * 100}%`, top: `${y * 100}%` }} />)}
    </button>
  );
}
