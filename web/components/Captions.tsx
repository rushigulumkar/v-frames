"use client";

import { useEffect, useState } from "react";
import { get } from "@/lib/api";
import { useEditor } from "@/lib/editor";
import type { Word } from "@/lib/types";
import { Action, NumberField } from "./ui";

interface Model {
  id: string;
  name: string;
  size: number;
  installed: boolean;
}

export function Captions() {
  const { state, items, clips, act, command, tell, fail } = useEditor();
  const [words, setWords] = useState(0);
  const [models, setModels] = useState<Model[] | null>(null);
  const [language, setLanguage] = useState("auto");
  const tall = (state?.sequence?.settings.height ?? 0) > (state?.sequence?.settings.width ?? 0);
  const [style, setStyle] = useState<"words" | "lines">(tall ? "words" : "lines");
  const [color, setColor] = useState("#ffffff");
  const [highlight, setHighlight] = useState("#ffd400");
  const [atATime, setAtATime] = useState(3);
  const [pop, setPop] = useState(true);

  useEffect(() => {
    get<{ words: Word[] }>("/api/transcript").then((t) => setWords(t.words.length), fail);
  }, [state?.version, fail]);

  const loadModels = async () => {
    const found = await command("transcript.models");
    if (found) setModels((found.result as { models: Model[] }).models);
  };

  const speech = [...new Set([...clips.values()].filter(({ track }) => track[0] === "A").map(({ clip }) => clip.item))].filter((id) => {
    const kind = items.get(id)?.kind;
    return kind === "video" || kind === "voiceover";
  });
  const listen = async () => {
    if (await act("/api/transcript", { items: speech, language })) tell("Listening to the speech. This runs in the background.");
  };
  const ready = models?.filter((m) => m.installed) ?? [];

  return (
    <div className="stack">
      <h3>1. Speech to text</h3>
      <p>{words ? `${words} words are ready.` : speech.length ? "The speech on your timeline has no text yet." : "Put a video or voiceover with speech on the timeline first."}</p>
      <label className="field">
        <span>Spoken language</span>
        <select value={language} onChange={(e) => setLanguage(e.target.value)}>
          <option value="auto">Find out by itself</option>
          <option value="en">English</option>
          <option value="hi">Hindi</option>
          <option value="mr">Marathi</option>
          <option value="es">Spanish</option>
          <option value="fr">French</option>
          <option value="de">German</option>
        </select>
      </label>
      <Action onPress={listen} disabled={!speech.length}>
        {words ? "Listen again" : "Turn speech into text"}
      </Action>
      {models === null ? (
        <Action className="quiet" onPress={loadModels}>
          Show speech models
        </Action>
      ) : (
        <ul className="models">
          {models.map((m) => (
            <li key={m.id}>
              {m.name} <small>{Math.round(m.size / 1e6)} MB</small>
              {ready.includes(m) ? (
                <small>Ready</small>
              ) : (
                <Action className="quiet" onPress={async () => (await command("transcript.downloadModel", { model: m.id, wait: false })) && tell(`Downloading ${m.name}`)}>
                  Download
                </Action>
              )}
            </li>
          ))}
        </ul>
      )}
      <h3>2. Captions</h3>
      <fieldset className="choice">
        <legend className="hidden">Caption style</legend>
        <label>
          <input type="radio" name="style" checked={style === "words"} onChange={() => setStyle("words")} />
          Word by word, for short videos
        </label>
        <label>
          <input type="radio" name="style" checked={style === "lines"} onChange={() => setStyle("lines")} />
          Whole lines, for long videos and SRT files
        </label>
      </fieldset>
      <div className="row">
        <label className="field">
          <span>Text</span>
          <input type="color" value={color} onChange={(e) => setColor(e.target.value)} />
        </label>
        {style === "words" && (
          <>
            <label className="field">
              <span>Spoken word</span>
              <input type="color" value={highlight} onChange={(e) => setHighlight(e.target.value)} />
            </label>
            <NumberField label="Words at a time" value={atATime} min={1} max={6} onCommit={setAtATime} />
          </>
        )}
      </div>
      {style === "words" && (
        <label className="check">
          <input type="checkbox" checked={pop} onChange={(e) => setPop(e.target.checked)} />
          Each new group of words pops in
        </label>
      )}
      <Action className="primary" disabled={!words} onPress={() => act("/api/captions", { style, color, highlight, wordsAtATime: atATime, pop, version: state?.version })}>
        Add captions
      </Action>
    </div>
  );
}
