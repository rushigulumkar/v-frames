import type { Editor } from "@/lib/editor";
import type { Material } from "@/lib/types";

/** Put a material on the timeline: where it was dropped, or at the next free spot on its usual track. */
export async function placeMaterial(editor: Editor, m: Material, dropped?: { track: string; time: number }) {
  const sound = m.kind === "voiceover" || m.kind === "sound";
  const where = dropped ? { onto: dropped.track, time: dropped.time, exact: true } : sound ? { time: editor.playhead } : {};
  const done = await editor.recipe("place", { item: m.item, ...where });
  if (done && m.kind === "video" && dropped && dropped.track[0] === "V" && dropped.track !== "V1") editor.tell("Added without its sound, because V1 carries the main sound");
  return done;
}
