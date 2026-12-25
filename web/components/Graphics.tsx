"use client";

import { useState, type FormEvent } from "react";
import { useEditor } from "@/lib/editor";
import { TICKS } from "@/lib/types";
import { NumberField } from "./ui";

const KINDS = [
  ["lower_third", "Name banner"],
  ["callout", "Point something out"],
  ["draw_line", "Line or arrow that draws itself"],
  ["morph", "Shape that turns into another"],
  ["glass_card", "Glass card"],
  ["counter", "Counting number"],
  ["bar_chart", "Bar chart"],
  ["progress_bar", "Progress bar"],
  ["watermark", "Watermark or logo"],
  ["end_card", "End card"],
  ["split_screen", "Split screen"],
] as const;
type Graphic = (typeof KINDS)[number][0];

const MARKS = [
  ["box", "Box"],
  ["circle", "Circle"],
  ["underline", "Underline"],
  ["arrow", "Arrow"],
  ["spotlight", "Darken the rest"],
] as const;

const SHAPES = [
  ["box", "Box"],
  ["circle", "Circle"],
  ["triangle", "Triangle"],
  ["star", "Star"],
] as const;

const LAYOUTS = [
  ["stacked", "One above the other"],
  ["side_by_side", "Side by side"],
  ["grid", "Grid of four"],
  ["picture_in_picture", "Small picture in the corner"],
] as const;

const CORNERS = [
  ["top_right", "Top right"],
  ["top_left", "Top left"],
  ["bottom_right", "Bottom right"],
  ["bottom_left", "Bottom left"],
] as const;

/** "May 12" on each line: the last number is the value, the rest is the label. */
export function readBars(text: string) {
  return text
    .split("\n")
    .map((line) => /^(.*\S)\s+(\d[\d,]*(?:\.\d+)?)$/.exec(line.trim()))
    .filter((found) => found !== null)
    .map(([, label, value]) => ({ label, value: Number(value.replaceAll(",", "")) }));
}

export function Graphics() {
  const { recipe, tell, playhead, selected, clips, items, setPointing } = useEditor();
  const [kind, setKind] = useState<Graphic>("lower_third");
  const [busy, setBusy] = useState(false);
  const [title, setTitle] = useState("");
  const [subtitle, setSubtitle] = useState("");
  const [color, setColor] = useState("#ffd400");
  const [seconds, setSeconds] = useState(4);
  const [mark, setMark] = useState("box");
  const [area, setArea] = useState({ x: 30, y: 35, width: 40, height: 20 });
  const [points, setPoints] = useState<[number, number][]>([]);
  const [arrow, setArrow] = useState(true);
  const [shape, setShape] = useState("box");
  const [toShape, setToShape] = useState("circle");
  const [change, setChange] = useState(1);
  const [count, setCount] = useState({ from: 0, to: 1000, prefix: "", suffix: "" });
  const [bars, setBars] = useState("");
  const [top, setTop] = useState(true);
  const [layout, setLayout] = useState("stacked");
  const [corner, setCorner] = useState("top_right");
  const [logo, setLogo] = useState("");

  const images = [...items.values()].filter((m) => m.kind === "image");
  const pictures = selected.filter((id) => clips.get(id)?.track[0] === "V");
  const timed = ["lower_third", "callout", "draw_line", "morph", "glass_card", "counter", "bar_chart"].includes(kind);
  const coloured = ["lower_third", "callout", "draw_line", "morph", "bar_chart", "progress_bar", "end_card"].includes(kind);
  const placed = kind === "callout" || kind === "glass_card" || kind === "morph";
  const need =
    kind === "split_screen" && pictures.length < 2
      ? "Select 2 to 4 clips that play at the same time on different video tracks. Hold Ctrl to select more than one."
      : kind === "draw_line" && points.length < 2
        ? "Show where the line goes first."
        : "";

  const add = async (e: FormEvent) => {
    e.preventDefault();
    const when = { start: playhead / TICKS, seconds };
    const fractions = { x: area.x / 100, y: area.y / 100, width: area.width / 100, height: area.height / 100 };
    const inputs: Record<Graphic, object> = {
      lower_third: { title, subtitle, color, ...when },
      callout: { mark, area: fractions, color, ...when },
      draw_line: { points, arrow, color, ...when },
      morph: { shape, to_shape: toShape, area: fractions, change, color, ...when },
      glass_card: { text: title, area: fractions, ...when },
      counter: { ...count, ...when },
      bar_chart: { bars: readBars(bars), color, ...when },
      progress_bar: { color, top },
      watermark: logo ? { item: Number(logo), corner } : { text: title, corner },
      end_card: { title, subtitle, color, seconds },
      split_screen: { clips: pictures, layout },
    };
    setBusy(true);
    if (await recipe(kind, inputs[kind])) tell(`${KINDS.find(([id]) => id === kind)?.[1]} added`);
    setBusy(false);
  };

  const titled = { lower_third: "Name", glass_card: "Text", end_card: "Title", watermark: "Text" }[kind as string];
  return (
    <form className="stack" onSubmit={(e) => void add(e)}>
      <Pick label="What to add" value={kind} options={KINDS} onChange={(v) => setKind(v as Graphic)} />
      {kind === "watermark" && images.length > 0 && <Pick label="Show" value={logo} options={[["", "Text"], ...images.map((m) => [String(m.item), m.name] as const)]} onChange={setLogo} />}
      {titled && !(kind === "watermark" && logo) && (
        <label className="field">
          <span>{titled}</span>
          <input value={title} onChange={(e) => setTitle(e.target.value)} required={kind !== "glass_card"} maxLength={120} />
        </label>
      )}
      {(kind === "lower_third" || kind === "end_card") && (
        <label className="field">
          <span>{kind === "end_card" ? "What people should do next" : "Role or place"}</span>
          <input value={subtitle} onChange={(e) => setSubtitle(e.target.value)} maxLength={120} />
        </label>
      )}
      {kind === "callout" && <Pick label="Mark" value={mark} options={MARKS} onChange={setMark} />}
      {kind === "draw_line" && (
        <>
          <button type="button" onClick={() => setPointing({ say: "Click along the way of the line in the picture, from its start to its end.", points: [], done: setPoints })}>
            {points.length ? `Show again (${points.length} points now)` : "Show where it goes in the picture"}
          </button>
          <label className="check">
            <input type="checkbox" checked={arrow} onChange={(e) => setArrow(e.target.checked)} />
            Arrow at the end
          </label>
        </>
      )}
      {kind === "morph" && (
        <div className="grid">
          <Pick label="From" value={shape} options={SHAPES} onChange={setShape} />
          <Pick label="To" value={toShape} options={SHAPES} onChange={setToShape} />
          <NumberField label="The change takes" unit="s" value={change} min={0.1} max={seconds} step={0.1} onCommit={setChange} />
        </div>
      )}
      {placed && (
        <div className="grid">
          <NumberField label="From the left" unit="%" value={area.x} min={0} max={95} onCommit={(x) => setArea({ ...area, x, width: Math.min(area.width, 100 - x) })} />
          <NumberField label="From the top" unit="%" value={area.y} min={0} max={95} onCommit={(y) => setArea({ ...area, y, height: Math.min(area.height, 100 - y) })} />
          <NumberField label="Width" unit="%" value={area.width} min={2} max={100 - area.x} onCommit={(width) => setArea({ ...area, width })} />
          <NumberField label="Height" unit="%" value={area.height} min={2} max={100 - area.y} onCommit={(height) => setArea({ ...area, height })} />
        </div>
      )}
      {kind === "counter" && (
        <div className="grid">
          <NumberField label="Count from" value={count.from} onCommit={(from) => setCount({ ...count, from })} />
          <NumberField label="Count to" value={count.to} onCommit={(to) => setCount({ ...count, to })} />
          <label className="field">
            <span>Before the number</span>
            <input value={count.prefix} placeholder="₹" maxLength={12} onChange={(e) => setCount({ ...count, prefix: e.target.value })} />
          </label>
          <label className="field">
            <span>After the number</span>
            <input value={count.suffix} placeholder="%" maxLength={12} onChange={(e) => setCount({ ...count, suffix: e.target.value })} />
          </label>
        </div>
      )}
      {kind === "bar_chart" && (
        <label className="field">
          <span>One bar on each line: name, then number</span>
          <textarea rows={4} value={bars} onChange={(e) => setBars(e.target.value)} placeholder={"May 12\nJune 30"} required />
        </label>
      )}
      {kind === "watermark" && <Pick label="Corner" value={corner} options={CORNERS} onChange={setCorner} />}
      {kind === "split_screen" && <Pick label="Layout" value={layout} options={LAYOUTS} onChange={setLayout} />}
      {kind === "progress_bar" && (
        <label className="check">
          <input type="checkbox" checked={top} onChange={(e) => setTop(e.target.checked)} />
          At the top, where the apps don’t cover it
        </label>
      )}
      <div className="grid">
        {coloured && (
          <label className="field">
            <span>Colour</span>
            <input type="color" value={color} onChange={(e) => setColor(e.target.value)} />
          </label>
        )}
        {(timed || kind === "end_card") && <NumberField label="Show for" unit="s" value={seconds} min={1} max={60} step={0.5} onCommit={setSeconds} />}
      </div>
      <button className="primary" disabled={busy || !!need} aria-busy={busy}>
        {busy ? "Working…" : timed ? "Add at the playhead" : "Add"}
      </button>
      {need && <p className="hint">{need}</p>}
    </form>
  );
}

function Pick({ label, value, options, onChange }: { label: string; value: string; options: readonly (readonly [string, string])[]; onChange: (v: string) => void }) {
  return (
    <label className="field">
      <span>{label}</span>
      <select value={value} onChange={(e) => onChange(e.target.value)}>
        {options.map(([id, name]) => (
          <option key={id} value={id}>
            {name}
          </option>
        ))}
      </select>
    </label>
  );
}
