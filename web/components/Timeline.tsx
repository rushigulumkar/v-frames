"use client";

import { memo, useEffect, useRef, useState, type DragEvent, type PointerEvent } from "react";
import { useEditor } from "@/lib/editor";
import { TICKS, type Clip, type Track } from "@/lib/types";
import { clipName, clock, snap, textEffect } from "@/lib/values";
import { placeMaterial } from "./place";

const HEAD = 84;

interface Drag {
  clip: Clip;
  mode: "move" | "in" | "out";
  from: number;
  by: number;
  track: string;
}

/** Text and numbers beside the timeline are kept when their field loses the focus. That has to come
 * before another clip is chosen: its fields take their place, and what was typed would be lost. */
const finishWriting = () => {
  const field = document.activeElement;
  if (field instanceof HTMLInputElement || field instanceof HTMLTextAreaElement) field.blur();
};

export function Timeline({ onWrite }: { onWrite: () => void }) {
  const editor = useEditor();
  const { state, items, playhead, seek, selected, select, edit, byAgent, setByAgent } = editor;
  const [zoom, setZoom] = useState(60);
  const [drag, setDrag] = useState<Drag | null>(null);
  const area = useRef<HTMLDivElement>(null);
  const sequence = state?.sequence;
  const frame = state?.frameTicks || 1;

  // keep the playhead in view while playing
  useEffect(() => {
    const box = area.current;
    if (!box) return;
    const x = HEAD + (playhead / TICKS) * zoom;
    if (x > box.scrollLeft + box.clientWidth - 24 || x < box.scrollLeft + HEAD) box.scrollLeft = Math.max(0, x - HEAD - 60);
  }, [playhead, zoom]);

  if (!sequence) return null;
  const px = (ticks: number) => (ticks / TICKS) * zoom;
  const ticksAt = (clientX: number) => {
    const box = area.current;
    if (!box) return 0;
    return Math.max(0, ((clientX - box.getBoundingClientRect().left + box.scrollLeft - HEAD) / zoom) * TICKS);
  };
  const locked = editor.state?.pictureLocked ?? false;
  const seconds = sequence.duration / TICKS + 20;
  const every = [1, 2, 5, 10, 30, 60, 300].find((s) => s * zoom >= 70) ?? 600;
  const rows: [string, Track][] = [
    ...sequence.video.map((t, i) => [`V${i + 1}`, t] as [string, Track]).reverse(),
    ...sequence.audio.map((t, i) => [`A${i + 1}`, t] as [string, Track]),
  ];

  /** Pull an edge onto a nearby cut or the playhead. */
  const magnet = (time: number, not: number) => {
    const near = [0, playhead, ...rows.flatMap(([, t]) => t.items.filter((c) => c.clip !== not).flatMap((c) => [c.start, c.end]))];
    const best = near.reduce((a, b) => (Math.abs(b - time) < Math.abs(a - time) ? b : a));
    return Math.abs(best - time) < (8 / zoom) * TICKS ? best : snap(time, frame);
  };

  const begin = (e: PointerEvent, clip: Clip, track: string, mode: Drag["mode"]) => {
    if (e.button !== 0) return;
    e.stopPropagation();
    e.currentTarget.setPointerCapture(e.pointerId);
    if (e.shiftKey || e.ctrlKey || e.metaKey) {
      select(selected.includes(clip.clip) ? selected.filter((id) => id !== clip.clip) : [...selected, clip.clip]);
      return;
    }
    if (!selected.includes(clip.clip)) select([clip.clip]);
    setDrag({ clip, mode, from: e.clientX, by: 0, track });
  };
  const move = (e: PointerEvent) => {
    if (!drag) return;
    const raw = ((e.clientX - drag.from) / zoom) * TICKS;
    const edge = drag.mode === "out" ? drag.clip.end : drag.clip.start;
    let by = magnet(edge + raw, drag.clip.clip) - edge;
    if (drag.mode === "in") by = Math.min(by, drag.clip.duration - frame);
    if (drag.mode === "out") by = Math.max(by, frame - drag.clip.duration);
    const under = document.elementsFromPoint(e.clientX, e.clientY).find((el): el is HTMLElement => el instanceof HTMLElement && !!el.dataset.track);
    const track = drag.mode === "move" && under?.dataset.track?.[0] === drag.track[0] ? under.dataset.track : drag.track;
    setDrag({ ...drag, by: Math.abs(e.clientX - drag.from) < 3 && track === drag.track ? 0 : by, track });
  };
  const drop = async () => {
    if (!drag) return;
    const { clip, mode, by, track } = drag;
    const home = editor.clips.get(clip.clip)?.track;
    if (by === 0 && track === home) return setDrag(null);
    if (mode === "move") await edit("Move clip", { id: "timeline.move", params: { moves: [{ clip: clip.clip, track, time: Math.max(0, clip.start + by) }], linked: true } });
    else await edit("Trim clip", { id: "timeline.trim", params: { clip: clip.clip, edge: mode, mode: "regular", delta: by, linked: true } });
    setDrag(null);
  };
  const addText = async () => {
    const r = await edit("Add text", { id: "graphics.newText", params: { text: "New text", time: snap(playhead, frame), seconds: 3, newClip: true } });
    if (r?.added.length) select(r.added);
  };
  const dropMaterial = (e: DragEvent, track: string) => {
    const m = items.get(Number(e.dataTransfer.getData("application/x-vframes-item")));
    if (!m) return;
    e.preventDefault();
    void placeMaterial(editor, m, { track, time: magnet(ticksAt(e.clientX), -1) });
  };

  return (
    <>
      <div className="timeline-tools">
        <button type="button" className="quiet" onClick={() => void edit("Split", { id: "timeline.razor", params: { time: snap(playhead, frame) } })}>
          Split
        </button>
        <button type="button" className="quiet" disabled={!selected.length} onClick={() => void edit("Delete", { id: "timeline.delete", params: { clips: selected, ripple: false } })}>
          Delete
        </button>
        <button type="button" className="quiet" disabled={!selected.length} onClick={() => void edit("Delete and close the gap", { id: "timeline.delete", params: { clips: selected, ripple: true } })}>
          Delete and close gap
        </button>
        <button type="button" className="quiet" onClick={() => void addText()}>
          Add text
        </button>
        <button
          type="button"
          className="quiet"
          aria-pressed={locked}
          title={locked ? "Footage can’t be cut, moved, added or removed. Titles, colour and sound can still change." : "Keep the cut as it is while you work on titles, colour and sound"}
          onClick={() => void editor.act("/api/lock", { locked: !locked })}
        >
          {locked ? "Unlock picture" : "Lock picture"}
        </button>
        <span className="grow" />
        {byAgent.length > 0 && (
          <button type="button" className="quiet by-agent-note" onClick={() => setByAgent([])}>
            {byAgent.length} {byAgent.length === 1 ? "clip" : "clips"} changed by the assistant. Mark as seen
          </button>
        )}
        <label className="zoom">
          <span>Zoom</span>
          <input type="range" min={0} max={100} value={Math.round((Math.log(zoom / 4) / Math.log(100)) * 100)} onChange={(e) => setZoom(4 * 100 ** (Number(e.target.value) / 100))} />
        </label>
      </div>
      <div className="timeline" ref={area} onPointerDownCapture={finishWriting} onPointerMove={move} onPointerUp={() => void drop()} onPointerCancel={() => setDrag(null)}>
        <div className="tracks" style={{ width: HEAD + seconds * zoom }}>
          <div
            className="ruler"
            onPointerDown={(e) => {
              e.currentTarget.setPointerCapture(e.pointerId);
              seek(ticksAt(e.clientX));
            }}
            onPointerMove={(e) => e.buttons === 1 && seek(ticksAt(e.clientX))}
          >
            {Array.from({ length: Math.ceil(seconds / every) }, (_, i) => (
              <span key={i} style={{ left: HEAD + i * every * zoom }}>
                {clock(i * every * TICKS, frame).slice(0, -3)}
              </span>
            ))}
            {sequence.markers.map((m) => (
              <i key={m.id} style={{ left: HEAD + px(m.start) }} title={m.name || "Marker"} />
            ))}
          </div>
          {rows.map(([name, track]) => (
            <div key={name} className="track" data-track={name} data-kind={name[0]} onDragOver={(e) => e.dataTransfer.types.includes("application/x-vframes-item") && e.preventDefault()} onDrop={(e) => dropMaterial(e, name)} onPointerDown={() => select([])}>
              <div className="track-head" onPointerDown={(e) => e.stopPropagation()}>
                <b>{name}</b>
                <TrackButton track={name} on={track.locked} name="Lock" setting="locked" />
                {name[0] === "A" ? <TrackButton track={name} on={track.muted} name="Mute" setting="muted" /> : <TrackButton track={name} on={!track.enabled} name="Hide" setting="enabled" flip />}
              </div>
              {track.items.map((clip) => {
                const held = drag?.clip.clip === clip.clip ? drag : null;
                const start = clip.start + (held && held.mode !== "out" ? held.by : 0);
                const end = clip.end + (held && held.mode !== "in" ? held.by : 0);
                const kind = items.get(clip.item)?.kind ?? "text";
                const words = name[0] === "V" && textEffect(clip) >= 0;
                return (
                  <div
                    key={clip.clip}
                    className="clip"
                    role="button"
                    tabIndex={0}
                    aria-pressed={selected.includes(clip.clip)}
                    aria-label={`${clipName(clip)}, track ${name}, starts at ${clock(clip.start, frame)}`}
                    title={words ? "Double-click to change the text" : undefined}
                    data-kind={kind}
                    data-off={!clip.enabled || undefined}
                    data-by-agent={byAgent.includes(clip.clip) || undefined}
                    style={{ left: HEAD + px(start), width: Math.max(3, px(end - start)), transform: held && held.track !== name ? `translateY(${(rows.findIndex(([n]) => n === held.track) - rows.findIndex(([n]) => n === name)) * 100}%)` : undefined }}
                    onPointerDown={(e) => begin(e, clip, name, "move")}
                    onDoubleClick={(e) => {
                      if (!words || e.shiftKey || e.ctrlKey || e.metaKey) return;
                      select([clip.clip]);
                      onWrite();
                    }}
                    onKeyDown={(e) => e.key === "Enter" && select([clip.clip])}
                  >
                    {name[0] === "A" && <Wave clip={clip} zoom={zoom} opened={editor.state?.opened} />}
                    <span>{clipName(clip)}</span>
                    {clip.speed !== 1 && <small>{Math.round(clip.speed * 100)}%</small>}
                    <i className="edge in" onPointerDown={(e) => begin(e, clip, name, "in")} />
                    <i className="edge out" onPointerDown={(e) => begin(e, clip, name, "out")} />
                  </div>
                );
              })}
            </div>
          ))}
          <div className="playhead" style={{ left: HEAD + px(playhead) }} />
        </div>
      </div>
    </>
  );
}

function TrackButton({ track, on, name, setting, flip }: { track: string; on: boolean; name: string; setting: string; flip?: boolean }) {
  const { edit } = useEditor();
  return (
    <button type="button" aria-pressed={on} title={`${name} ${track}`} onClick={() => void edit(`${on ? "Undo" : "Set"} ${name.toLowerCase()} on ${track}`, { id: "timeline.setTrack", params: { track, [setting]: flip ? on : !on } })}>
      {name}
    </button>
  );
}

const waves = new Map<string, Promise<Uint8Array>>();
const PEAKS_PER_SECOND = 20;

const Wave = memo(function Wave({ clip, zoom, opened }: { clip: Clip; zoom: number; opened?: string }) {
  const ref = useRef<HTMLCanvasElement>(null);
  const { item, sourceIn, duration, speed } = clip;
  useEffect(() => {
    let live = true;
    const key = `${opened} ${item}`;
    let wave = waves.get(key);
    if (!wave) {
      wave = fetch(`/api/items/${item}/waveform`).then(async (r) => (r.ok ? new Uint8Array(await r.arrayBuffer()) : new Uint8Array()));
      waves.set(key, wave);
    }
    void wave
      .then((peaks) => {
        const canvas = ref.current;
        const paint = canvas?.getContext("2d");
        if (!live || !canvas || !paint) return;
        const width = Math.min(8000, Math.max(1, Math.round((duration / TICKS) * zoom)));
        canvas.width = width;
        canvas.height = 40;
        paint.fillStyle = "rgb(21 21 21 / 45%)";
        for (let x = 0; x < width; x++) {
          const second = sourceIn / TICKS + (x / width) * (duration / TICKS) * speed;
          const height = ((peaks[Math.floor(second * PEAKS_PER_SECOND)] ?? 0) / 255) * 38;
          paint.fillRect(x, 40 - height, 1, height);
        }
      })
      .catch(() => waves.delete(key));
    return () => {
      live = false;
    };
  }, [item, opened, sourceIn, duration, speed, zoom]);
  return <canvas ref={ref} aria-hidden="true" />;
});
