"use client";

import { useEffect, useMemo, useState } from "react";
import { useEditor } from "@/lib/editor";
import { TICKS, type EffectInfo } from "@/lib/types";
import { get, post, sendFile } from "@/lib/api";
import { Cuts } from "./Cuts";
import { People } from "./People";
import { Action, NumberField } from "./ui";

/** The engine's effect list never changes while it runs, so it is read once. */
let known: EffectInfo[] | null = null;

/** Plain names for effects that the engine calls by another program's names. */
const NAMES: Record<string, string> = { warp_stabilizer: "Stabilizer", ultra_key: "Green Screen Key", morph_cut: "Smooth Cut" };

/** They tie clips to a controller, which the button under Layers does. */
const INSIDE = ["controller", "follows_controller"];

export function useEffects() {
  const { command } = useEditor();
  const [effects, setEffects] = useState(known ?? []);
  useEffect(() => {
    if (known) return;
    void command("effects.list", { detail: true }).then((r) => {
      if (r) setEffects((known = (r.result as EffectInfo[]).filter((e) => !INSIDE.includes(e.id)).map((e) => ({ ...e, name: NAMES[e.id] ?? e.name }))));
    });
  }, [command]);
  return effects;
}

/** Made by v-frames itself, so they are free to use anywhere. */
const SOUNDS = { whoosh: "Whoosh, for a movement", pop: "Pop, for something small", click: "Click, for a button", hit: "Hit, for the big moment", riser: "Riser, 2 seconds up to the moment", ding: "Ding, for a result" };

export function Techniques() {
  const { selected, select, clips, items, recipe, edit, tell, playhead } = useEditor();
  const effects = useEffects();
  const [search, setSearch] = useState("");
  const [zoom, setZoom] = useState(15);
  const [push, setPush] = useState(5);
  const [from, setFrom] = useState(300);
  const [to, setTo] = useState(60);
  const [perCut, setPerCut] = useState(2);
  const [sound, setSound] = useState("whoosh");

  const pictures = selected.filter((id) => clips.get(id)?.track[0] === "V");
  const music = [...items.values()].filter((m) => m.kind === "music");
  const footage = [...items.values()].filter((m) => m.kind === "video" || m.kind === "image");
  const [song, setSong] = useState<number | null>(null);
  const need = pictures.length ? "" : "Select a clip on the timeline first";

  const found = useMemo(() => {
    const words = search.toLowerCase().split(/\s+/).filter(Boolean);
    return effects.filter((e) => words.every((w) => `${e.name} ${e.folder ?? ""}`.toLowerCase().includes(w)));
  }, [effects, search]);

  const apply = async (effect: EffectInfo) => {
    if (await edit(`Add ${effect.name}`, { id: "effects.apply", params: { clips: selected, effect: effect.id } })) tell(`${effect.name} added. Change it under Clip.`);
  };

  const has = (id: number, effect: string) => clips.get(id)?.clip.effects.some((e) => e.effect === effect);
  const tied = pictures.some((id) => has(id, "follows_controller") || has(id, "controller"));
  const control = async () => {
    const r = await recipe("controller", { clips: pictures });
    if (!r) return;
    select(r.added);
    tell("Change position, size or rotation of the controller under Clip, and all of them go along");
  };

  return (
    <div className="stack">
      <h3>Motion</h3>
      <div className="technique">
        <NumberField label="Punch-ins on every second V1 clip" unit="% closer" value={zoom} min={2} max={50} onCommit={setZoom} />
        <Action onPress={() => recipe("punch_ins", { track: 0, percent: zoom })}>Add</Action>
      </div>
      <div className="technique">
        <NumberField label="Slow push-in" unit="% closer" value={push} min={-30} max={50} onCommit={setPush} />
        <Action disabled={!!need} onPress={() => recipe("push_in", { clips: pictures, percent: push })}>
          Add
        </Action>
      </div>
      <div className="technique">
        <NumberField label="Speed ramp from" unit="%" value={from} min={10} max={1000} onCommit={setFrom} />
        <NumberField label="to" unit="%" value={to} min={10} max={1000} onCommit={setTo} />
        <Action disabled={pictures.length !== 1} onPress={() => recipe("speed_ramp", { clip: pictures[0], from, to })}>
          Add
        </Action>
      </div>
      <div className="technique">
        <span>Pop in, one after another</span>
        <Action disabled={!!need} onPress={() => recipe("pop_in", { clips: pictures, stagger_frames: 3 })}>
          Add
        </Action>
      </div>
      {need && <p className="hint">{need} for push-ins, ramps and pop-ins.</p>}

      <Cuts />

      <People />

      <h3>Layers</h3>
      <div className="technique">
        <span>Adjustment layer: one effect for the whole video</span>
        <Action onPress={() => recipe("adjustment_layer")}>Add</Action>
      </div>
      <div className="technique">
        <span>Group the selected clips into one</span>
        <Action disabled={selected.length < 2} onPress={() => recipe("group", { clips: selected, name: "Group" })}>
          Group
        </Action>
      </div>
      <div className="technique">
        <span>One controller that moves the selected clips together</span>
        <Action disabled={!pictures.length} onPress={control}>
          Add
        </Action>
      </div>
      <div className="technique">
        <span>Let the selected clips move on their own again</span>
        <Action disabled={!tied} onPress={async () => (await recipe("release_controller", { clips: pictures })) && tell("These clips move on their own again")}>
          Release
        </Action>
      </div>

      <h3>Sound</h3>
      <div className="technique">
        <label className="field">
          <span>Sound effect that lands on the playhead</span>
          <select value={sound} onChange={(e) => setSound(e.target.value)}>
            {Object.entries(SOUNDS).map(([id, about]) => (
              <option key={id} value={id}>
                {about}
              </option>
            ))}
          </select>
        </label>
        <Action onPress={() => recipe("sound_effect", { sound, at: [playhead / TICKS] })}>Add</Action>
      </div>
      <div className="technique">
        <span>Lower the music under speech</span>
        <Action onPress={() => recipe("duck_music")}>Add</Action>
      </div>
      <div className="technique">
        <span>Tiny fades on every sound cut</span>
        <Action onPress={() => recipe("smooth_sound_cuts")}>Add</Action>
      </div>

      <div className="technique">
        <span>Fill gaps in speech with the sound of the room</span>
        <Action onPress={() => recipe("room_tone")}>Add</Action>
      </div>

      <h3>Finish</h3>
      <Luts clips={pictures} />
      <Looks clips={pictures} />
      <div className="technique">
        <span>Light grain, so skies and dark areas stay smooth</span>
        <Action onPress={() => recipe("smooth_gradients")}>Add</Action>
      </div>
      <div className="technique">
        <span>Remove flicker from the selected clip</span>
        <Action disabled={pictures.length !== 1} onPress={() => recipe("deflicker", { clip: pictures[0] })}>
          Repair
        </Action>
      </div>

      <h3>Cut to the beat</h3>
      {music.length && footage.length ? (
        <div className="technique">
          <label className="field">
            <span>Music</span>
            <select value={song ?? music[0].item} onChange={(e) => setSong(Number(e.target.value))}>
              {music.map((m) => (
                <option key={m.item} value={m.item}>
                  {m.name}
                </option>
              ))}
            </select>
          </label>
          <NumberField label="Beats for each picture" value={perCut} min={1} max={16} onCommit={setPerCut} />
          <Action onPress={() => recipe("cut_to_beat", { items: footage.map((m) => m.item), music: song ?? music[0].item, beats_per_cut: perCut })}>Use all footage</Action>
        </div>
      ) : (
        <p className="hint">Add music, and some videos or images, to Materials first.</p>
      )}

      <h3>All effects and transitions</h3>
      <input type="search" aria-label="Search effects" placeholder="Search blur, glow, wipe, colour, noise" value={search} onChange={(e) => setSearch(e.target.value)} />
      <ul className="effects">
        {found.map((e) => (
          <li key={e.id}>
            <button type="button" disabled={!selected.length} onClick={() => void apply(e)} title={selected.length ? undefined : "Select a clip first"}>
              {e.name}
              <small>{{ Video: e.folder ?? "Picture", Audio: "Sound", VideoTransition: "Transition", AudioTransition: "Sound transition" }[e.kind]}</small>
            </button>
          </li>
        ))}
      </ul>
    </div>
  );
}

/** Looks and titles that were kept under a name. They stay on this computer for every project. */
function Looks({ clips }: { clips: number[] }) {
  const { looks, setLooks, recipe, tell, fail, playhead } = useEditor();
  if (!looks.length) return <p className="hint">Keep a look or a title you like: select it, then use Keep under Clip.</p>;
  const forget = async (name: string) => {
    if (!window.confirm(`Delete the saved look “${name}”? Clips that already have it stay as they are.`)) return;
    try {
      setLooks(await post("/api/looks/delete", { name }));
      tell("Deleted");
    } catch (e) {
      fail(e);
    }
  };
  return (
    <ul className="models" aria-label="Saved looks and titles">
      {looks.map((l) => (
        <li key={l.name}>
          <span>
            {l.name} <small>{l.kind === "look" ? (l.effects ?? []).join(", ") : `Title, ${l.seconds} s, for ${l.width} × ${l.height}`}</small>
          </span>
          {l.kind === "look" ? (
            <Action disabled={!clips.length} onPress={() => recipe("look", { clips, name: l.name })}>
              Apply
            </Action>
          ) : (
            <Action onPress={() => recipe("saved_title", { name: l.name, start: playhead / TICKS })}>Add</Action>
          )}
          <button type="button" className="quiet" aria-label={`Delete ${l.name}`} onClick={() => void forget(l.name)}>
            Delete
          </button>
        </li>
      ))}
    </ul>
  );
}

/** Colour looks from .cube files. They stay on this computer for every project. */
function Luts({ clips }: { clips: number[] }) {
  const { recipe, tell, fail } = useEditor();
  const [names, setNames] = useState<string[]>([]);
  const [name, setName] = useState("");
  useEffect(() => {
    get<string[]>("/api/luts").then(setNames, fail);
  }, [fail]);
  const add = async (file: File) => {
    try {
      setNames(await sendFile<string[]>(`/api/luts?name=${encodeURIComponent(file.name)}`, file));
      tell("LUT added");
    } catch (e) {
      fail(e);
    }
  };
  const chosen = name || names[0];
  return (
    <div className="technique">
      <label className="field">
        <span>Colour look (LUT) for the selected clips</span>
        <select value={chosen ?? ""} disabled={!names.length} onChange={(e) => setName(e.target.value)}>
          {names.length ? names.map((n) => <option key={n}>{n}</option>) : <option value="">Add a .cube file first</option>}
        </select>
      </label>
      <label className="button quiet">
        Add file
        <input
          type="file"
          accept=".cube"
          aria-label="Add a .cube file"
          onChange={(e) => {
            const file = e.target.files?.[0];
            e.target.value = "";
            if (file) void add(file);
          }}
        />
      </label>
      <Action disabled={!chosen || !clips.length} onPress={() => recipe("lut", { clips, name: chosen })}>
        Apply
      </Action>
    </div>
  );
}
