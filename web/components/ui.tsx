"use client";

import { useEffect, useRef, useState, type KeyboardEvent, type ReactNode } from "react";
import { post } from "@/lib/api";
import { useEditor } from "@/lib/editor";

/** Short messages. An open dialog covers the page, so it shows them too. */
export function Notices() {
  const { notices } = useEditor();
  return (
    <div className="notices">
      <Looking />
      <div role="status">
        {notices.map((n) => (
          <p key={n.id} data-problem={n.problem || undefined}>
            {n.text}
          </p>
        ))}
      </div>
    </div>
  );
}

function Looking() {
  const { looking } = useEditor();
  return looking && <Progress {...looking} />;
}

/** How far the look at the footage is. It stops after the pictures it is working on, which takes a few seconds. */
function Progress({ what, done, canStop }: { what: string; done: number; canStop?: boolean }) {
  const { fail } = useEditor();
  const [stopping, setStopping] = useState(false);
  const stop = () => {
    setStopping(true);
    post("/api/looking/stop", {}).catch((e) => {
      setStopping(false);
      fail(e);
    });
  };
  return (
    <div className="looking">
      <label>
        {what}
        <progress value={done} />
      </label>
      {canStop && (
        <button type="button" className="quiet" disabled={stopping} onClick={stop}>
          {stopping ? "Stopping…" : "Stop"}
        </button>
      )}
    </div>
  );
}

export function Tabs<T extends string>({ label, value, onChange, tabs }: { label: string; value: T; onChange: (id: T) => void; tabs: (readonly [T, string])[] }) {
  const move = (e: KeyboardEvent) => {
    const step = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : 0;
    if (!step) return;
    e.preventDefault();
    const next = (tabs.findIndex(([id]) => id === value) + step + tabs.length) % tabs.length;
    onChange(tabs[next][0]);
    (e.currentTarget.children[next] as HTMLElement).focus();
  };
  return (
    <div className="tabs" role="tablist" aria-label={label} onKeyDown={move}>
      {tabs.map(([id, name]) => (
        <button key={id} type="button" role="tab" aria-selected={id === value} tabIndex={id === value ? 0 : -1} onClick={() => onChange(id)}>
          {name}
        </button>
      ))}
    </div>
  );
}

export function Dialog({ title, onClose, wide, className, children }: { title: string; onClose?: () => void; wide?: boolean; className?: string; children: ReactNode }) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const dialog = ref.current;
    dialog?.showModal();
    return () => dialog?.close();
  }, []);
  return (
    <dialog
      ref={ref}
      className={["dialog", wide && "wide", className].filter(Boolean).join(" ")}
      aria-label={title}
      onCancel={(e) => {
        e.preventDefault();
        onClose?.();
      }}
    >
      <header>
        <h2>{title}</h2>
        {onClose && (
          <button type="button" className="quiet" onClick={onClose}>
            Close
          </button>
        )}
      </header>
      {children}
      <Notices />
    </dialog>
  );
}

/** A number that is sent when the person finishes changing it, not on every key press. */
export function NumberField({ label, value, unit, min, max, step = 1, onCommit }: { label: string; value: number; unit?: string; min?: number; max?: number; step?: number; onCommit: (v: number) => void }) {
  const [draft, setDraft] = useState<string | null>(null);
  const shown = String(Math.round(value * 100) / 100);
  const commit = () => {
    const next = Number(draft);
    if (draft !== null && draft.trim() !== "" && Number.isFinite(next) && next !== Number(shown)) onCommit(Math.min(max ?? Infinity, Math.max(min ?? -Infinity, next)));
    setDraft(null);
  };
  return (
    <label className="field number">
      <span>{label}</span>
      <input
        type="number"
        value={draft ?? shown}
        min={min}
        max={max}
        step={step}
        onChange={(e) => setDraft(e.target.value)}
        onBlur={commit}
        onKeyDown={(e) => e.key === "Enter" && commit()}
      />
      {unit && <small>{unit}</small>}
    </label>
  );
}

/** A button that shows it is working and can't be pressed twice. */
export function Action({ onPress, children, className, disabled }: { onPress: () => Promise<unknown>; children: ReactNode; className?: string; disabled?: boolean }) {
  const [busy, setBusy] = useState(false);
  return (
    <button
      type="button"
      className={className}
      disabled={disabled || busy}
      aria-busy={busy}
      onClick={() => {
        setBusy(true);
        void onPress().finally(() => setBusy(false));
      }}
    >
      {busy ? "Working…" : children}
    </button>
  );
}
