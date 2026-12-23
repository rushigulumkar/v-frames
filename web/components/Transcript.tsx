"use client";

import { useEffect, useState } from "react";
import { get } from "@/lib/api";
import { useEditor } from "@/lib/editor";
import type { Word } from "@/lib/types";
import { Action } from "./ui";

const FILLERS = ["um", "uh", "erm", "hmm", "you know", "i mean"];

export function Transcript() {
  const { state, playhead, seek, edit, fail } = useEditor();
  const [words, setWords] = useState<Word[] | null>(null);
  const [range, setRange] = useState<[number, number] | null>(null);

  useEffect(() => {
    get<{ words: Word[] }>("/api/transcript").then((t) => {
      setWords(t.words);
      setRange(null);
    }, fail);
  }, [state?.version, fail]);

  if (!words) return <p className="empty">Loading the words…</p>;
  if (!words.length) return <p className="empty">No words yet. Put speech on the timeline, then use Captions to turn it into text. After that you can edit the video by deleting words here.</p>;
  const [from, to] = range ? [Math.min(...range), Math.max(...range)] : [-1, -1];
  return (
    <>
      <div className="timeline-tools">
        <Action className="quiet" disabled={!range} onPress={() => edit("Cut the selected words", { id: "transcript.extract", params: { from: words[from].i, to: words[to].i } })}>
          Cut selected words
        </Action>
        <Action className="quiet" onPress={() => edit("Remove long pauses", { id: "transcript.removePauses", params: { minSeconds: 0.7, keepSeconds: 0.2 } })}>
          Remove long pauses
        </Action>
        <Action className="quiet" onPress={() => edit("Remove filler words", { id: "transcript.removeFillers", params: { fillers: FILLERS } })}>
          Remove “um” and “uh”
        </Action>
        <span className="grow" />
        <small>Click a word to go there. Shift-click another to select up to it.</small>
      </div>
      <p className="words">
        {words.map((w, n) => (
          <button
            key={w.i}
            type="button"
            aria-pressed={n >= from && n <= to}
            data-now={(playhead >= w.start && playhead < w.end) || undefined}
            onClick={(e) => {
              setRange(e.shiftKey && range ? [range[0], n] : [n, n]);
              seek(w.start);
            }}
          >
            {w.text}
          </button>
        ))}
      </p>
    </>
  );
}
