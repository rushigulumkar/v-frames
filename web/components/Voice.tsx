"use client";

import { useEffect, useState } from "react";
import { get } from "@/lib/api";
import { useEditor } from "@/lib/editor";
import { Action } from "./ui";

interface Voices {
  ready: boolean;
  voices: { id: string; name: string; language: string; credit: string | null }[];
}

export function Voice() {
  const { act, fail, tell, playhead } = useEditor();
  const [list, setList] = useState<Voices | null>(null);
  const [voice, setVoice] = useState("alba");
  const [text, setText] = useState("");
  const [place, setPlace] = useState(true);

  useEffect(() => {
    get<Voices>("/api/voices").then(setList, fail);
  }, [fail]);

  const speak = async () => {
    if (await act("/api/voices/speak", { text, voice, place: place ? playhead : null })) tell(place ? "The voiceover is on track A2" : "The voiceover is in Materials");
  };

  const credit = list?.voices.find((v) => v.id === voice)?.credit;
  if (!list) return <p>Loading voices…</p>;
  return (
    <div className="stack">
      <h3>Text to speech</h3>
      {!list.ready && (
        <p className="problem">
          Pocket TTS isn’t installed. Install it with <code>{'pip install pocket-tts "tokenizers<1"'}</code>
        </p>
      )}
      <label className="field">
        <span>Voice</span>
        <select value={voice} onChange={(e) => setVoice(e.target.value)}>
          {list.voices.map((v) => (
            <option key={v.id} value={v.id}>
              {v.name}
              {v.language !== "english" ? `, ${v.language}` : ""}
            </option>
          ))}
        </select>
      </label>
      <label className="field">
        <span>What to say</span>
        <textarea rows={7} maxLength={5000} value={text} onChange={(e) => setText(e.target.value)} />
      </label>
      <label className="check">
        <input type="checkbox" checked={place} onChange={(e) => setPlace(e.target.checked)} />
        Put it on the timeline at the playhead
      </label>
      <Action className="primary" onPress={speak} disabled={!text.trim() || !list.ready}>
        Make voiceover
      </Action>
      <p className="hint">Speech is made on this computer. A voice you haven’t used before is downloaded first. You may use it in any video, ads too{credit ? <>, with this line in the description: “{credit}”</> : ""}.</p>
    </div>
  );
}
