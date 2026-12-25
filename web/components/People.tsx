"use client";

import { useEffect, useState } from "react";
import { get, post } from "@/lib/api";
import { useEditor } from "@/lib/editor";
import { TICKS } from "@/lib/types";
import { Action, NumberField } from "./ui";

interface Model {
  id: "person" | "depth" | "voice" | "music" | "fill";
  name: string;
  does: string;
  licence: string;
  bytes: number;
  installed: boolean;
}

/** Techniques that look at the footage with a free model on this computer. */
export function People() {
  const { selected, clips, items, recipe, tell, fail, looking, seek, playhead, setPointing } = useEditor();
  const [models, setModels] = useState<Model[]>([]);
  const [behind, setBehind] = useState("color");
  const [color, setColor] = useState("#e8dcc0");
  const [blur, setBlur] = useState(45);
  const [focus, setFocus] = useState(45);
  const [haze, setHaze] = useState(25);
  const [depth, setDepth] = useState(2.5);
  const [closer, setCloser] = useState(10);
  const [light, setLight] = useState(30);
  const [size, setSize] = useState(12);
  const [clean, setClean] = useState(100);
  const [free, setFree] = useState(false);
  const [without, setWithout] = useState(0);
  const [cover, setCover] = useState<number | null>(null);

  useEffect(() => {
    get<Model[]>("/api/models").then(setModels, fail);
  }, [fail]);

  const pictures = selected.filter((id) => clips.get(id)?.track[0] === "V");
  const clip = pictures.length === 1 ? pictures[0] : null;
  const has = (id: Model["id"]) => models.some((m) => m.id === id && m.installed);
  const scenes = [...items.values()].filter((m) => m.kind === "image" || m.kind === "video");
  // the clip's own footage is hardly ever what should go on it
  const own = clip === null ? undefined : clips.get(clip)?.clip.item;
  const onIt = cover ?? (scenes.find((m) => m.item !== own) ?? scenes[0])?.item;
  const person = clip === null || !has("person") || !!looking;
  const far = clip === null || !has("depth") || !!looking;

  const download = async (model: Model) => {
    try {
      setModels(await post<Model[]>(`/api/models/${model.id}`, {}));
      tell(`${model.name} is ready`);
    } catch (e) {
      fail(e);
    }
  };
  /** The place is where the thing is when the title begins, so the picture goes there first. */
  const follow = async () => {
    const title = clip === null ? undefined : clips.get(clip)?.clip;
    if (!title) return;
    if (items.get(title.item)?.kind === "video") return tell("Select the title that should follow, not the footage. The footage belongs on a track below it.", true);
    seek(title.start);
    setPointing({
      say: "Click on what the title should follow, in the picture.",
      done: ([at]) =>
        void recipe("follow_object", { clip, at, size: size / 100 }).then((r) => {
          if (!r) return;
          const { lostAt } = (r as unknown as { results: { lostAt?: number } }).results;
          tell(lostAt ? `It follows until ${lostAt} s, where it could no longer be seen` : "The title follows it now");
        }),
    });
  };
  /** The area is where the thing is at the playhead, so the playhead has to be on the clip. */
  const takeOut = async () => {
    const shot = clip === null ? undefined : clips.get(clip)?.clip;
    if (!shot) return;
    if (playhead < shot.start || playhead >= shot.start + shot.duration) seek(shot.start);
    const second = Math.min(Math.max(playhead, shot.start), shot.start + shot.duration - 1) / TICKS;
    setPointing({
      say: "Click two opposite corners around what should go, with a little room on each side.",
      points: [],
      area: true,
      done: ([a, b]) =>
        void recipe("remove_thing", {
          clip,
          area: { x: Math.min(a[0], b[0]), y: Math.min(a[1], b[1]), width: Math.abs(a[0] - b[0]), height: Math.abs(a[1] - b[1]) },
          second,
          ...(free ? { clean_second: without } : {}),
        }).then((r) => {
          if (!r) return;
          const { warning, passes } = (r as unknown as { results: { warning?: string; passes?: [number, number][] } }).results;
          tell(warning ?? (passes ? `The patch covers what passes in front at ${passes.map(([from, to]) => `${from} to ${to} s`).join(", ")}. Cut it out there.` : "It is gone. The patch lies on the track above."));
        }),
    });
  };
  /** The corners are where the surface is at the playhead. */
  const onSurface = async () => {
    const shot = clip === null ? undefined : clips.get(clip)?.clip;
    const item = onIt;
    if (!shot || !item) return;
    if (playhead < shot.start || playhead >= shot.start + shot.duration) seek(shot.start);
    const second = Math.min(Math.max(playhead, shot.start), shot.start + shot.duration - 1) / TICKS;
    setPointing({
      say: "Click the four corners of the screen, page or wall: top left, top right, bottom right, bottom left.",
      points: [],
      most: 4,
      done: (corners) =>
        void recipe("on_surface", { clip, item, corners, second }).then((r) => {
          if (!r) return;
          const { lostAt } = (r as unknown as { results: { lostAt?: number[] } }).results;
          tell(lostAt?.length ? `It follows the surface, but lost it at ${lostAt.join(" s and ")} s. Check there.` : "It lies on the surface now and moves with it");
        }),
    });
  };
  const remove = () => recipe("remove_background", { clip, ...(behind === "color" ? { color } : behind === "below" ? {} : { behind: Number(behind) }) });

  return (
    <>
      <h3>Person, depth, sound and clean-up</h3>
      <p className="hint">These look at the footage first, which takes about ten times as long as the clip. Everything stays on this computer.</p>
      {models.some((m) => !m.installed) && (
        <ul className="models">
          {models
            .filter((m) => !m.installed)
            .map((m) => (
              <li key={m.id}>
                <span>
                  {m.name}, {Math.round(m.bytes / 1e6)} MB <small>{m.does}. {m.licence}.</small>
                </span>
                <Action className="quiet" disabled={!!looking} onPress={() => download(m)}>
                  Download
                </Action>
              </li>
            ))}
        </ul>
      )}
      <div className="technique">
        <label className="field">
          <span>New background behind the person</span>
          <select value={behind} onChange={(e) => setBehind(e.target.value)}>
            <option value="color">One colour</option>
            <option value="below">What is on the tracks below</option>
            {scenes.map((m) => (
              <option key={m.item} value={m.item}>
                {m.name}
              </option>
            ))}
          </select>
        </label>
        {behind === "color" && <input type="color" aria-label="Background colour" value={color} onChange={(e) => setColor(e.target.value)} />}
        <Action disabled={person} onPress={remove}>
          Replace
        </Action>
      </div>
      <div className="technique">
        <span>Put text behind the person: a copy of only them on top</span>
        <Action disabled={person} onPress={async () => (await recipe("behind_person", { clip })) && tell("Now put the text on a track between the two copies")}>
          Add
        </Action>
      </div>
      <div className="technique">
        <NumberField label="Blur everything but the person" unit="%" value={blur} min={1} max={100} onCommit={setBlur} />
        <Action disabled={person} onPress={() => recipe("blur_background", { clip, percent: blur })}>
          Blur
        </Action>
      </div>
      <div className="technique">
        <NumberField label="Focus on the face, blur by distance" unit="%" value={focus} min={1} max={100} onCommit={setFocus} />
        <Action disabled={far} onPress={async () => (await recipe("focus", { clip, percent: focus })) && tell("Move the focus with keyframes on Focus, under Clip")}>
          Focus
        </Action>
      </div>
      <div className="technique">
        <NumberField label="Haze that grows with distance" unit="%" value={haze} min={1} max={100} onCommit={setHaze} />
        <Action disabled={far} onPress={() => recipe("haze", { clip, percent: haze })}>
          Add
        </Action>
      </div>
      <div className="technique">
        <NumberField label="Depth in a still picture or a locked shot" unit="%" value={depth} min={0.2} max={10} step={0.1} onCommit={setDepth} />
        <Action disabled={far} onPress={() => recipe("parallax", { clip, percent: depth })}>
          Add
        </Action>
      </div>
      <div className="technique">
        <NumberField label="Keep the face well placed" unit="% closer" value={closer} min={0} max={100} onCommit={setCloser} />
        <Action disabled={clip === null || !!looking} onPress={() => recipe("follow_face", { clip, percent: closer })}>
          Follow
        </Action>
      </div>
      <div className="technique">
        <NumberField label="Light on the face that moves with it" unit="%" value={light} min={1} max={200} onCommit={setLight} />
        <Action disabled={clip === null || !!looking} onPress={() => recipe("light_face", { clip, percent: light })}>
          Light
        </Action>
      </div>
      <div className="technique">
        <NumberField label="Selected title follows something this large" unit="% of the picture" value={size} min={2} max={50} onCommit={setSize} />
        <Action disabled={clip === null || !!looking} onPress={follow}>
          Show it
        </Action>
      </div>
      <div className="technique">
        <NumberField label="Keep only the voice in the selected clips" unit="%" value={clean} min={1} max={100} onCommit={setClean} />
        <Action disabled={!selected.length || !has("voice") || !!looking} onPress={() => recipe("clean_voice", { clips: selected, percent: clean })}>
          Clean
        </Action>
      </div>
      <div className="technique">
        <span>Split the selected music into drums, bass, melody and vocals</span>
        <Action
          disabled={!selected.length || !has("music") || !!looking}
          onPress={async () => (await recipe("split_music", { clips: selected })) && tell("Each part is on its own track. The song itself is switched off.")}
        >
          Split
        </Action>
      </div>
      <div className="technique">
        <label className="field">
          <span>Take out something small that stands still</span>
          <select value={free ? "moment" : "fill"} onChange={(e) => setFree(e.target.value === "moment")}>
            <option value="fill">Fill with what is around it</option>
            <option value="moment">Use a moment without it</option>
          </select>
        </label>
        {free && <NumberField label="It isn’t there at" unit="s" value={without} min={0} step={0.1} onCommit={setWithout} />}
        <Action disabled={clip === null || (!free && !has("fill")) || !!looking} onPress={takeOut}>
          Show it
        </Action>
      </div>
      <div className="technique">
        <label className="field">
          <span>Put on something flat in the clip, such as a screen, page or wall</span>
          <select value={onIt ?? ""} onChange={(e) => setCover(Number(e.target.value))}>
            {scenes.map((m) => (
              <option key={m.item} value={m.item}>
                {m.name}
              </option>
            ))}
          </select>
        </label>
        <Action disabled={clip === null || !scenes.length || !!looking} onPress={onSurface}>
          Mark it
        </Action>
      </div>
      {clip === null && <p className="hint">Select one clip on a video track first.</p>}
    </>
  );
}
