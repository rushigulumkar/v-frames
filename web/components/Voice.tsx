"use client";

import { useEffect, useState } from "react";
import { get, post } from "@/lib/api";
import { useEditor } from "@/lib/editor";
import { Action } from "./ui";

interface Voices {
  ready: boolean;
  /** Hindi, Marathi and Hinglish: what is here, and what a download would bring. */
  indian: { ready: boolean; model: string | null; best: string; gb: number; better: boolean };
  voices: { id: string; name: string; language: string; sounds?: string; credit: string | null; ready: boolean }[];
}

const INDIAN: Record<string, { example: string; hint: string }> = {
  hinglish: { example: "आपका brand सबसे अलग दिखेगा। आज ही शुरू कीजिए!", hint: "Write Hindi words in Hindi letters and English words in English letters." },
  hindi: { example: "हर घर में एक कहानी होती है।", hint: "Write it in Hindi letters." },
  marathi: { example: "तुमचा ब्रँड लोकांच्या मनात कायम राहील.", hint: "Write it in Marathi letters. English words may stay in English letters." },
};

const title = (word: string) => word.charAt(0).toUpperCase() + word.slice(1);

export function Voice() {
  const { act, fail, tell, playhead } = useEditor();
  const [list, setList] = useState<Voices | null>(null);
  const [language, setLanguage] = useState("english");
  const [chosen, setChosen] = useState("alba");
  const [text, setText] = useState("");
  const [place, setPlace] = useState(true);
  const [made, setMade] = useState<{ item: number; name: string } | null>(null);

  useEffect(() => {
    get<Voices>("/api/voices").then((found) => {
      setList(found);
      if (found.indian.ready) setLanguage("hinglish");
    }, fail);
  }, [fail]);

  if (!list) return <p>Loading voices…</p>;
  const voices = list.voices.filter((v) => v.language === language);
  const voice = voices.find((v) => v.id === chosen) ?? voices[0];
  const indian = INDIAN[language];

  const download = async () => {
    try {
      setList(await post<Voices>("/api/voices/indian"));
      tell("The Hindi, Marathi and Hinglish voices are ready");
    } catch (e) {
      fail(e);
    }
  };
  const speak = async () => {
    const done = await act<{ item: number; name: string }>("/api/voices/speak", { text, voice: voice.id, place: place ? playhead : null });
    if (!done) return;
    setMade(done);
    tell(place ? "The voiceover is on track A2" : "The voiceover is in Materials");
  };

  return (
    <div className="stack">
      <h3>Text to speech</h3>
      <label className="field">
        <span>Language</span>
        <select value={language} onChange={(e) => setLanguage(e.target.value)}>
          {[...new Set(list.voices.map((v) => v.language))].map((l) => (
            <option key={l} value={l}>
              {title(l)}
            </option>
          ))}
        </select>
      </label>
      {indian && (!list.indian.ready || list.indian.better) && (
        <>
          <p>
            {list.indian.ready ? "Better voices fit this computer" : "Ten voices for Hindi, Marathi and Hinglish"}: {list.indian.best}. They are free, run on this computer without the internet, and may be used in ads. They take about {list.indian.gb} GB on the disk, and the download can take an hour.
          </p>
          <Action className="primary" onPress={download}>
            Download the Indian voices
          </Action>
        </>
      )}
      {!indian && !list.ready && (
        <p className="problem">
          Pocket TTS isn’t installed. Install it with <code>{'pip install pocket-tts "tokenizers<1"'}</code>
        </p>
      )}
      <label className="field">
        <span>Voice</span>
        <select value={voice.id} onChange={(e) => setChosen(e.target.value)}>
          {voices.map((v) => (
            <option key={v.id} value={v.id}>
              {v.name}
              {v.sounds ? `, ${v.sounds}` : ""}
            </option>
          ))}
        </select>
      </label>
      <label className="field">
        <span>What to say</span>
        <textarea rows={7} maxLength={5000} placeholder={indian?.example} value={text} onChange={(e) => setText(e.target.value)} />
      </label>
      {indian && <p className="hint">{indian.hint}</p>}
      <label className="check">
        <input type="checkbox" checked={place} onChange={(e) => setPlace(e.target.checked)} />
        Put it on the timeline at the playhead
      </label>
      <Action className="primary" onPress={speak} disabled={!text.trim() || !voice.ready}>
        Make voiceover
      </Action>
      {made && (
        <a className="button" href={`/api/items/${made.item}/voiceover`} download={made.name}>
          Save the voiceover as a file
        </a>
      )}
      <p className="hint">
        Speech is made on this computer.{indian ? (list.indian.model === "Maya 2 Native" ? " The first voiceover takes half a minute longer, and none can be made during an export." : "") : " A voice you haven’t used before is downloaded first."} You may use it in any video, ads too
        {voice.credit ? <>, with this line in the description: “{voice.credit}”</> : ""}.
      </p>
    </div>
  );
}
