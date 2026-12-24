"use client";

export type View = "chat" | "editor";

/** Changes between the two main screens. It sits in the same place on both. */
export function ViewSwitch({ view, onView, ready = true }: { view: View; onView: (view: View) => void; ready?: boolean }) {
  return (
    <div className="view-switch" role="group" aria-label="Screen">
      <button type="button" aria-pressed={view === "chat"} onClick={() => onView("chat")}>
        Chat
      </button>
      <button type="button" aria-pressed={view === "editor"} disabled={!ready} title={ready ? undefined : "Start or open a video first"} onClick={() => onView("editor")}>
        Editor
      </button>
    </div>
  );
}
