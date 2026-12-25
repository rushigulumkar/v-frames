"use client";

import { useState, type FormEvent } from "react";
import { post } from "@/lib/api";
import { useEditor } from "@/lib/editor";
import type { Clip, ParamInfo } from "@/lib/types";
import { clock, paramOf, readValue, toHex } from "@/lib/values";
import { useEffects } from "./Techniques";
import { Action, NumberField } from "./ui";

const BASICS = ["motion", "opacity", "volume", "channel_volume", "panner", "controller", "follows_controller"];

export function ClipPanel() {
  const { selected, clips, state } = useEditor();
  const chosen = selected.map((id) => clips.get(id)).filter((c) => c !== undefined);
  if (!chosen.length) return <p className="empty">Select a clip on the timeline to change its size, speed, sound, colour and effects.</p>;
  const first = chosen[0];
  return (
    <div className="panel stack">
      <h3>{chosen.length > 1 ? `${chosen.length} clips` : first.clip.name}</h3>
      <p className="hint">
        {first.track}, {clock(first.clip.start, state?.frameTicks || 1)} to {clock(first.clip.end, state?.frameTicks || 1)}
      </p>
      {first.track[0] === "V" ? <Picture clip={first.clip} ids={selected} /> : <Sound clip={first.clip} ids={selected} />}
      {chosen.length === 1 && <Effects clip={first.clip} />}
      {chosen.length === 1 && first.track[0] === "V" && <Keep key={first.clip.clip} clip={first.clip} />}
    </div>
  );
}

function Picture({ clip, ids }: { clip: Clip; ids: number[] }) {
  const { edit, playhead } = useEditor();
  const [animate, setAnimate] = useState(false);
  const [ease, setEase] = useState("easeOut");
  const at = Math.min(Math.max(playhead, clip.start), clip.end);
  const number = (param: string, fallback: number, effect = "motion") => {
    const value = paramOf(clip, effect, param);
    return typeof value === "number" && Number.isFinite(value) ? value : fallback;
  };
  const place = paramOf(clip, "motion", "position");
  const [x, y] = Array.isArray(place) && place.length === 2 ? place : [0, 0];
  const set = (label: string, param: string, value: unknown, effect = "motion") =>
    void edit(label, ...ids.map((id) => ({ id: "effects.setParam", params: { clip: id, effect, param, value, time: at, ...(animate ? { keyframe: true, interp: ease } : {}) } })));
  const text = clip.effects.findIndex((e) => typeof readValue(e.params.text?.value) === "string");

  return (
    <>
      {text >= 0 && (
        <label className="field">
          <span>Text</span>
          <textarea
            key={clip.effects[text].params.text.value}
            rows={2}
            defaultValue={String(readValue(clip.effects[text].params.text.value))}
            onBlur={(e) => e.target.value !== e.target.defaultValue && void edit("Change text", { id: "graphics.setText", params: { clip: clip.clip, layer: 0, text: e.target.value } })}
          />
        </label>
      )}
      <div className="grid">
        <NumberField label="Size" unit="%" value={number("scale", 100)} min={0} max={1000} onCommit={(v) => set("Change size", "scale", v)} />
        <NumberField label="Turn" unit="°" value={number("rotation", 0)} onCommit={(v) => set("Turn clip", "rotation", v)} />
        <NumberField label="Left to right" value={x} onCommit={(v) => set("Move picture", "position", [v, y])} />
        <NumberField label="Top to bottom" value={y} onCommit={(v) => set("Move picture", "position", [x, v])} />
        <NumberField label="Opacity" unit="%" value={number("opacity", 100, "opacity")} min={0} max={100} onCommit={(v) => set("Change opacity", "opacity", v, "opacity")} />
        <Speed clip={clip} ids={ids} />
      </div>
      <label className="check">
        <input type="checkbox" checked={animate} onChange={(e) => setAnimate(e.target.checked)} />
        Animate: each change becomes a keyframe at the playhead
      </label>
      {animate && (
        <label className="field">
          <span>How it moves from this keyframe</span>
          <select value={ease} onChange={(e) => setEase(e.target.value)}>
            <option value="easeOut">Starts slowly</option>
            <option value="easeIn">Arrives slowly</option>
            <option value="autoBezier">Smooth all the way</option>
            <option value="linear">Same speed</option>
            <option value="hold">Jumps, without moving</option>
          </select>
        </label>
      )}
      <div className="row">
        <Action onPress={() => edit("Fill the frame", { id: "clip.fillFrame", params: { clips: ids } })}>Fill frame</Action>
        <Action onPress={() => edit("Fit in the frame", { id: "clip.fitToFrame", params: { clips: ids } })}>Fit in frame</Action>
      </div>
    </>
  );
}

function Speed({ clip, ids }: { clip: Clip; ids: number[] }) {
  const { edit } = useEditor();
  return (
    <NumberField
      label="Speed"
      unit="%"
      value={clip.speed * 100}
      min={5}
      max={2000}
      onCommit={(v) => void edit("Change speed", { id: "clip.speedDuration", params: { clips: ids, speed: v, ripple: true, maintainPitch: true } })}
    />
  );
}

function Sound({ clip, ids }: { clip: Clip; ids: number[] }) {
  const { edit, recipe } = useEditor();
  const as = (type: string, label: string) => edit(`Mark as ${label}`, { id: "essentialSound.setType", params: { clips: ids, type } });
  const repair = (label: string, values: Record<string, unknown>) =>
    edit(label, { id: "essentialSound.setType", params: { clips: ids, type: "dialogue" } }, { id: "essentialSound.set", params: { clips: ids, values } });
  return (
    <>
      <div className="grid">
        <NumberField label="Volume" unit="dB" value={clip.gainDb} min={-60} max={30} step={0.5} onCommit={(v) => void edit("Change volume", { id: "clip.audioGain", params: { clips: ids, mode: "set", db: v } })} />
        <Speed clip={clip} ids={ids} />
      </div>
      <div className="row">
        <Action onPress={() => repair("Clean up speech", { "repair.noise.on": true, "repair.noise.amount": 5 })}>Reduce noise</Action>
        <Action onPress={() => edit("Match loudness", { id: "essentialSound.autoMatch", params: { clips: ids } })}>Match loudness</Action>
      </div>
      <h4>This sound is</h4>
      <div className="row">
        <Action onPress={() => as("dialogue", "speech")}>Speech</Action>
        <Action onPress={() => as("music", "music")}>Music</Action>
        <Action onPress={() => as("sfx", "a sound effect")}>Effect</Action>
        <Action onPress={() => as("ambience", "background sound")}>Background</Action>
      </div>
      {ids.length === 1 && <Action onPress={() => recipe("loop_sound", { clip: ids[0] })}>Repeat until the video ends</Action>}
    </>
  );
}

/** Keep a clip's effects, or a whole title, for the next video. */
function Keep({ clip }: { clip: Clip }) {
  const { setLooks, tell, fail } = useEditor();
  const [name, setName] = useState("");
  const [busy, setBusy] = useState(false);
  const title = clip.effects.some((e) => typeof readValue(e.params.text?.value) === "string");
  if (!title && !clip.effects.some((e) => !BASICS.includes(e.effect))) return null;
  const keep = async (e: FormEvent) => {
    e.preventDefault();
    setBusy(true);
    try {
      setLooks(await post("/api/looks", { clip: clip.clip, name }));
      setName("");
      tell("Kept. You find it under Effects, in Finish, in every project.");
    } catch (e) {
      fail(e);
    }
    setBusy(false);
  };
  return (
    <form className="technique" onSubmit={(e) => void keep(e)}>
      <label className="field">
        <span>{title ? "Keep this title for other videos, as" : "Keep these effects for other videos, as"}</span>
        <input value={name} maxLength={60} required onChange={(e) => setName(e.target.value)} />
      </label>
      <button disabled={busy}>Keep</button>
    </form>
  );
}

function Effects({ clip }: { clip: Clip }) {
  const { edit } = useEditor();
  const known = useEffects();
  const extra = clip.effects.map((e, index) => ({ ...e, index })).filter((e) => !BASICS.includes(e.effect));
  if (!extra.length) return <p className="hint">Add colour, blur, glow, noise and other effects from the Effects tab on the left.</p>;
  return extra.map((e) => {
    const info = known.find((k) => k.id === e.effect);
    return (
      <details key={`${e.index} ${e.effect}`} className="effect" open={extra.length === 1}>
        <summary>{info?.name ?? e.effect.replaceAll("_", " ")}</summary>
        {Object.entries(e.params).map(([id, p]) => (
          <EffectParam key={id} shown={p.value} info={info?.paramInfo.find((i) => i.id === id)} id={id} onSet={(value) => void edit(`Change ${info?.name ?? "effect"}`.slice(0, 80), { id: "effects.setParam", params: { clip: clip.clip, effect: e.index, param: id, value } })} />
        ))}
        <Action className="quiet" onPress={() => edit("Remove effect", { id: "effects.remove", params: { clip: clip.clip, index: e.index } })}>
          Remove
        </Action>
      </details>
    );
  });
}

/** Any setting of any effect, drawn from what the engine says about it. */
function EffectParam({ id, shown, info, onSet }: { id: string; shown: string; info?: ParamInfo; onSet: (value: unknown) => void }) {
  const label = info?.label ?? id.replaceAll("_", " ");
  const value = readValue(shown);
  if (typeof value === "boolean")
    return (
      <label className="check">
        <input type="checkbox" checked={value} onChange={(e) => onSet(e.target.checked)} />
        {label}
      </label>
    );
  if (shown.startsWith("Color(") && Array.isArray(value)) {
    const hex = toHex(value);
    return (
      <label className="field">
        <span>{label}</span>
        <input type="color" key={hex} defaultValue={hex} onBlur={(e) => e.target.value !== hex && onSet(e.target.value)} />
      </label>
    );
  }
  if (shown.startsWith("Choice(") && info?.options)
    return (
      <label className="field">
        <span>{label}</span>
        <select value={Number(value)} onChange={(e) => onSet(Number(e.target.value))}>
          {info.options.map((o, i) => (
            <option key={o} value={i}>
              {o}
            </option>
          ))}
        </select>
      </label>
    );
  if (typeof value === "number") return <NumberField label={label} value={value} min={info?.min} max={info?.max} unit={info?.unit} step={0.1} onCommit={onSet} />;
  return null;
}
