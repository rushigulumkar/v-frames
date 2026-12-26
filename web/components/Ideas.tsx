"use client";

import Image from "next/image";
import { useState, type FormEvent } from "react";
import { upload } from "@/lib/api";
import { useEditor } from "@/lib/editor";
import { THEME_IDEAS, type ThemeIdeas } from "@/lib/themeIdeas";
import { guessKind } from "@/lib/values";
import { Dialog } from "./ui";

/** A public board or pin the person saved here. */
interface Saved {
  theme: string;
  kind: "board" | "pin";
  /** A board is `/person/board/`, a pin is its number. */
  id: string;
}

const STORE = "vframes-pinterest";
const PINTEREST = "https://www.pinterest.com";

const readSaved = (): Saved[] => {
  try {
    const list: unknown = JSON.parse(localStorage.getItem(STORE) ?? "[]");
    return Array.isArray(list) ? list : [];
  } catch {
    return [];
  }
};

/** What a Pinterest address leads to. Null for anything else, also for short `pin.it` links. */
function readLink(link: string): Pick<Saved, "kind" | "id"> | null {
  let url: URL;
  try {
    url = new URL(link.trim());
  } catch {
    return null;
  }
  if (url.protocol !== "https:" || !/^([a-z]{2,3}\.)?pinterest\.(com|[a-z]{2}|co\.[a-z]{2}|com\.[a-z]{2})$/.test(url.hostname)) return null;
  const pin = /^\/pin\/(?:[^/]*--)?(\d+)\/?$/.exec(url.pathname);
  if (pin) return { kind: "pin", id: pin[1] };
  const board = /^\/([^/]+)\/([^/]+)\/?$/.exec(url.pathname);
  return board && !["search", "ideas", "pin", "today", "business"].includes(board[1]) ? { kind: "board", id: `/${board[1]}/${board[2]}/` } : null;
}

/** Pinterest can't be shown inside another page, so a search opens in its own window beside v-frames. */
const openSearch = (words: string, what: "pins" | "boards") => window.open(`${PINTEREST}/search/${what}/?q=${encodeURIComponent(words)}`, "_blank", "popup,noopener,noreferrer,width=1100,height=900");

/**
 * Pinterest's own board display. The frame is shut off from v-frames: Pinterest's script runs in it
 * and can't reach the project.
 */
function Board({ id }: { id: string }) {
  const href = `${PINTEREST}${id}`.replace(/[&"'<>]/g, (c) => `&#${c.charCodeAt(0)};`);
  const page = `<!doctype html><meta charset="utf-8"><style>body{margin:0}</style><a data-pin-do="embedBoard" data-pin-board-width="1400" data-pin-scale-height="520" data-pin-scale-width="180" href="${href}"></a><script async src="https://assets.pinterest.com/js/pinit.js"></script>`;
  return <iframe className="board" title={`Pinterest board ${id}`} sandbox="allow-scripts allow-popups allow-popups-to-escape-sandbox" srcDoc={page} />;
}

const Pin = ({ id }: { id: string }) => <iframe title={`Pinterest pin ${id}`} loading="lazy" sandbox="allow-scripts allow-popups allow-popups-to-escape-sandbox" src={`https://assets.pinterest.com/ext/embed.html?id=${id}`} />;

export function Ideas() {
  const [open, setOpen] = useState(false);
  return (
    <>
      <button type="button" className="ideas-button" onClick={() => setOpen(true)}>
        Ideas from Pinterest
      </button>
      {open && <Window onClose={() => setOpen(false)} />}
    </>
  );
}

function Window({ onClose }: { onClose: () => void }) {
  const { items, state, tell, fail, refresh, draft, setDraft } = useEditor();
  const [words, setWords] = useState("");
  const [theme, setTheme] = useState<ThemeIdeas>(THEME_IDEAS[0]);
  const [saved, setSaved] = useState(readSaved);
  const [link, setLink] = useState("");
  const [busy, setBusy] = useState(false);
  const [over, setOver] = useState(false);

  const wanted = words.trim().toLowerCase();
  const listed = THEME_IDEAS.filter((t) => !wanted || `${t.name} ${t.group} ${t.searches[0]} ${t.searches[1]}`.toLowerCase().includes(wanted));
  const groups = [...new Set(listed.map((t) => t.group))];
  const mine = saved.filter((s) => s.theme === theme.name);
  const references = [...items.values()].filter((m) => m.kind === "reference");

  const keep = (next: Saved[]) => {
    setSaved(next);
    try {
      localStorage.setItem(STORE, JSON.stringify(next));
    } catch {
      tell("This link stays only until you close this window: the browser has no room to keep it.", true);
    }
  };
  const addLink = (e: FormEvent) => {
    e.preventDefault();
    const found = readLink(link);
    if (!found) return tell("Paste the full address of a Pinterest board or pin, such as https://www.pinterest.com/name/board/. Open a short pin.it link first, then copy the address.", true);
    if (!mine.some((s) => s.id === found.id)) keep([...saved, { theme: theme.name, ...found }]);
    setLink("");
  };
  const addFiles = async (files: File[]) => {
    const fit = files.filter((f) => ["image", "video", "reference"].includes(guessKind(f) ?? ""));
    if (!fit.length) return tell("Nothing here can be used. On Pinterest, right-click a picture, choose Copy image, then press Ctrl+V here.", true);
    setBusy(true);
    try {
      for (const file of fit) {
        // a copied picture is always called image.png
        const name = file.name === "image.png" ? `${theme.name.replace(/[^\p{L}\p{N} ]+/gu, " ").trim()} reference.png` : file.name;
        await upload(`/api/materials/reference?name=${encodeURIComponent(name)}`, file, () => {});
      }
      await refresh();
      tell("Added to your references. The AI can look at it, but it can’t go in the video.");
    } catch (e) {
      fail(e);
    }
    setBusy(false);
  };
  const make = () => {
    const wish = `Make my video in the ${theme.name} style. ${references.length ? "Look at my references first: take the colours, layout, letters and movement from them, but make your own design. Don’t copy them." : ""}`.trim();
    setDraft(draft.trim() ? `${draft.trimEnd()}\n\n${wish}` : wish);
    tell("Your request is in the chat box. Read it, then send it.");
    onClose();
  };

  return (
    <Dialog title="Ideas from Pinterest" className="finder ideas" onClose={onClose}>
      <div
        className="ideas-body"
        data-over={over || undefined}
        onPaste={(e) => {
          if (!e.clipboardData.files.length) return;
          e.preventDefault();
          void addFiles([...e.clipboardData.files]);
        }}
        onDragOver={(e) => {
          e.preventDefault();
          setOver(true);
        }}
        onDragLeave={(e) => !e.currentTarget.contains(e.relatedTarget as Node | null) && setOver(false)}
        onDrop={(e) => {
          e.preventDefault();
          setOver(false);
          void addFiles([...e.dataTransfer.files]);
        }}
      >
        <nav aria-label="Themes">
          <input type="search" aria-label="Find a theme" placeholder={`Find one of ${THEME_IDEAS.length} themes`} value={words} onChange={(e) => setWords(e.target.value)} />
          <div className="themes">
            {groups.map((group) => (
              <section key={group}>
                <h3>{group}</h3>
                {listed
                  .filter((t) => t.group === group)
                  .map((t) => (
                    <button key={t.name} type="button" className="quiet" aria-current={t === theme || undefined} onClick={() => setTheme(t)}>
                      {t.name}
                    </button>
                  ))}
              </section>
            ))}
            {!listed.length && <p className="hint">No theme has this word.</p>}
          </div>
        </nav>
        <div className="results">
          <header className="row">
            <h2>{theme.name}</h2>
            <span className="grow" />
            <button type="button" className="primary" onClick={make}>
              Use this style in the chat
            </button>
          </header>

          <section aria-label="Searches on Pinterest">
            <h3>1. Look for ideas</h3>
            <div className="chips">
              {theme.searches.map((s) => (
                <button key={s} type="button" onClick={() => openSearch(s, "pins")}>
                  {s}
                </button>
              ))}
              <button type="button" onClick={() => openSearch(theme.boards, "boards")}>
                Boards: {theme.boards}
              </button>
            </div>
            <p className="hint">Each search opens Pinterest in its own window beside v-frames.</p>
          </section>

          <section aria-label="Your references">
            <h3>2. Show the AI what you like</h3>
            <p className="hint">On Pinterest, right-click a picture and choose Copy image, then click here and press Ctrl+V. You can also drop pictures or videos here. The AI looks at them for ideas. They never go in your video.</p>
            <div className="paste" tabIndex={0} aria-label="Paste or drop references here">
              {busy ? "Adding…" : "Paste or drop references here"}
            </div>
            <ul className="references">
              {references.map((m) => (
                <li key={m.item}>
                  <Image src={`/api/items/${m.item}/thumb?t=0&v=${state?.opened}`} alt={m.name} width={220} height={140} unoptimized />
                  <small title={m.name}>{m.name}</small>
                </li>
              ))}
            </ul>
          </section>

          <section aria-label="Your boards and pins">
            <h3>3. Keep boards and pins for this theme</h3>
            <form className="row" onSubmit={addLink}>
              <input type="url" aria-label="Address of a Pinterest board or pin" placeholder="https://www.pinterest.com/name/board/" value={link} onChange={(e) => setLink(e.target.value)} />
              <button disabled={!link.trim()}>Show it here</button>
            </form>
            <p className="hint">Public boards and pins only. The AI can’t see these, only the references you add above.</p>
            <ul className="saved">
              {mine.map((s) => (
                <li key={s.id} data-kind={s.kind}>
                  {s.kind === "board" ? <Board id={s.id} /> : <Pin id={s.id} />}
                  <button type="button" className="quiet" onClick={() => keep(saved.filter((o) => o !== s))}>
                    Take this {s.kind} away
                  </button>
                </li>
              ))}
            </ul>
          </section>
        </div>
      </div>
    </Dialog>
  );
}
