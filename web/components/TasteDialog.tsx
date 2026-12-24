"use client";

import { useEffect, useState, type FormEvent } from "react";
import { get, post } from "@/lib/api";
import { useEditor } from "@/lib/editor";
import type { Lesson, Taste } from "@/lib/types";
import { Action, Dialog } from "./ui";

export const GROUPS: { name: string; kinds: Lesson["kind"][] }[] = [
  { name: "Always", kinds: ["rule", "setting"] },
  { name: "You like", kinds: ["like"] },
  { name: "You don’t like", kinds: ["dislike"] },
  { name: "How you think about a video", kinds: ["thinking"] },
];

const times = (n: number) => (n === 1 ? "once" : n === 2 ? "twice" : `${n} times`);

/** What Pioneer learned about the person. They have the last word on every line. */
export function TasteDialog({ onClose }: { onClose: () => void }) {
  const { fail } = useEditor();
  const [taste, setTaste] = useState<Taste | null>(null);
  const [text, setText] = useState("");
  useEffect(() => {
    get<Taste>("/api/taste").then(setTaste, fail);
  }, [fail]);

  const change = async (what: { add: string } | { confirm: number } | { remove: number }) => {
    try {
      setTaste(await post<Taste>("/api/taste", what));
      return true;
    } catch (e) {
      fail(e);
      return false;
    }
  };
  const add = async (e: FormEvent) => {
    e.preventDefault();
    if (text.trim() && (await change({ add: text }))) setText("");
  };

  return (
    <Dialog title="Your taste" onClose={onClose}>
      <p className="hint">v-frames learns this from what you say and do, and uses it in every video. It is kept on this computer. The AI you choose reads it while it works.</p>
      <form className="taste-add" onSubmit={(e) => void add(e)}>
        <input aria-label="Something to follow in every video" value={text} maxLength={300} onChange={(e) => setText(e.target.value)} placeholder="Add something yourself: no fast zooms" />
        <button disabled={!text.trim()}>Add</button>
      </form>
      {taste && !taste.lessons.length && <p>Nothing yet. Say in the chat what you like or don’t like, and it appears here.</p>}
      {taste &&
        GROUPS.map(({ name, kinds }) => {
          const lessons = taste.lessons.filter((l) => kinds.includes(l.kind));
          if (!lessons.length) return null;
          return (
            <section key={name}>
              <h3>{name}</h3>
              <ul className="taste">
                {lessons.map((l) => (
                  <li key={l.id}>
                    <div>
                      <p>{l.text}</p>
                      {l.videos !== "every" && <small>Only for {l.videos} videos. </small>}
                      {!l.sure && <small>Not sure yet. </small>}
                      {l.proof.length > 0 && (
                        <details>
                          <summary>
                            <small>{l.proof.every((p) => p.real) ? `You showed this ${times(l.proof.length)}` : "Why it thinks so"}</small>
                          </summary>
                          {l.proof.map((p, i) => (
                            <small key={i}>
                              {p.said ? `“${p.said}”` : "The AI gave no reason"} from the video “{p.project}”
                              {!p.real && ". Not found in your own words"}
                            </small>
                          ))}
                        </details>
                      )}
                    </div>
                    {!l.sure && <Action onPress={() => change({ confirm: l.id })}>That’s right</Action>}
                    <Action className="quiet" onPress={() => change({ remove: l.id })}>
                      Remove<span className="hidden">: {l.text}</span>
                    </Action>
                  </li>
                ))}
              </ul>
            </section>
          );
        })}
      {taste && taste.mostUsed.length > 0 && (
        <section>
          <h3>What your videos mostly have</h3>
          <dl className="most-used">
            {taste.mostUsed.map((u, i) => (
              <div key={i}>
                <dt>{taste.mostUsed[i - 1]?.setting === u.setting ? "" : u.setting}</dt>
                <dd>{u.value}</dd>
                <dd>
                  {u.videos} of {u.of}
                </dd>
              </div>
            ))}
          </dl>
        </section>
      )}
      {taste && taste.waiting > 0 && (
        <p className="hint">
          {taste.waiting} {taste.waiting === 1 ? "thing" : "things"} you said or did will be learned from with your next message.
        </p>
      )}
    </Dialog>
  );
}
