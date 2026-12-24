"use client";

import { useState } from "react";
import { post } from "@/lib/api";
import { useEditor } from "@/lib/editor";
import { Composer, useFiles } from "./Composer";
import { Conversation } from "./Conversation";
import { Tokens } from "./Tokens";

/** The same chat, as a panel in the editor. */
export function Assistant() {
  const { clips, select, seek, chat, working, readAll, fail } = useEditor();
  const files = useFiles();
  const [text, setText] = useState("");
  return (
    <div className="assistant">
      <Conversation
        before={!chat.length && <p className="hint">Say what you want to change. This is the same chat as on the Chat screen.</p>}
        onEdit={(edit) => {
          const touched = [...edit.added, ...edit.changed].filter((id) => clips.has(id));
          if (!touched.length) return;
          select(touched);
          seek(Math.min(...touched.map((id) => clips.get(id)?.clip.start ?? 0)));
        }}
      />
      <Composer files={files} text={text} setText={setText} placeholder="Make a 30-second short from the best parts">
        <button type="button" className="quiet" disabled={working || !chat.length} onClick={() => confirm("Start a new chat? This conversation is deleted. Your video and its token count stay as they are.") && post("/api/chat/new").then(readAll, fail)}>
          New chat
        </button>
      </Composer>
      <Tokens />
    </div>
  );
}
