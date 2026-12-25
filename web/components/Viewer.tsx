"use client";

import { useCallback, useEffect, useRef, useState } from "react";
import { useEditor, type Pointing } from "@/lib/editor";
import { TICKS } from "@/lib/types";
import { clock } from "@/lib/values";
import { Scopes } from "./Scopes";
import { usePlayback } from "@/lib/usePlayback";

const typingIn = (e: KeyboardEvent) => e.target instanceof HTMLElement && (e.target.closest("input, textarea, select, dialog") !== null || e.target.isContentEditable);

/** The player. `onComment` brings the message box into view. */
export function Viewer({ onComment }: { onComment: () => void }) {
  const editor = useEditor();
  const { state, seen, playhead, setPlayhead, seek, fail, selected, edit, command, setDraft, pointing, setPointing } = editor;
  const [guides, setGuides] = useState(false);
  const [scopes, setScopes] = useState(false);
  const [picture, setPicture] = useState<string | null>(null);
  const [slow, setSlow] = useState(false);
  const sequence = state?.sequence;
  const frame = state?.frameTicks || 1;
  const duration = sequence?.duration ?? 0;
  const { playing, play, stop } = usePlayback({ duration, playhead, onTime: setPlayhead, onProblem: fail });

  // Ask for one picture at a time: while one is on its way, only the newest wish is remembered.
  const loading = useRef(false);
  const wish = useRef("");
  const shown = useRef("");
  const at = Math.min(Math.round(playhead / frame) * frame, Math.max(0, duration - frame));
  const url = `/api/frame?t=${at}&w=${playing ? 360 : 1080}&v=${state?.opened}.${state?.version}.${seen}`;
  const load = useCallback(function loadLatest() {
    if (loading.current || wish.current === shown.current) return;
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
  return (
    <main className="viewer">
      <div className="stage">
        <div className="picture" style={{ aspectRatio: `${width} / ${height}`, "--ratio": width / height } as React.CSSProperties}>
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
          {pointing.points && !pointing.area && (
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
    if (to.points && !(to.area && to.points.length)) return set({ ...to, points: [...to.points, at] });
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
