"use client";

import { useCallback, useEffect, useRef, useState } from "react";
import { TICKS } from "./types";

const CHUNK = 2;

/**
 * Plays the project: the server mixes the sound in two-second pieces, and the sound card's clock
 * moves the playhead, so picture and sound stay together even when pictures arrive late.
 */
export function usePlayback(options: { duration: number; playhead: number; onTime: (ticks: number) => void; onProblem: (e: unknown) => void }) {
  const [playing, setPlaying] = useState(false);
  const latest = useRef(options);
  const stopNow = useRef<(() => void) | null>(null);

  useEffect(() => {
    latest.current = options;
  });

  const stop = useCallback(() => {
    stopNow.current?.();
    stopNow.current = null;
    setPlaying(false);
  }, []);

  const play = useCallback(() => {
    if (stopNow.current) return;
    const { duration, playhead } = latest.current;
    if (duration <= 0) return;
    const end = duration / TICKS;
    const from = playhead >= duration - 1 ? 0 : playhead / TICKS;
    const audio = new AudioContext();
    let live = true;
    let frame = 0;
    let startedAt: number | null = null;
    stopNow.current = () => {
      live = false;
      cancelAnimationFrame(frame);
      void audio.close();
    };
    setPlaying(true);

    const piece = async (at: number) => {
      const response = await fetch(`/api/audio?start=${at}&seconds=${Math.min(CHUNK, Math.max(0.1, end - at))}`);
      if (!response.ok) throw new Error("The sound could not be played");
      return audio.decodeAudioData(await response.arrayBuffer());
    };
    const show = () => {
      if (!live || startedAt === null) return;
      const now = from + Math.max(0, audio.currentTime - startedAt);
      latest.current.onTime(Math.min(now, end) * TICKS);
      if (now >= end) stop();
      else frame = requestAnimationFrame(show);
    };
    const feed = async () => {
      for (let at = from; live && at < end; at += CHUNK) {
        const sound = await piece(at);
        if (!live) return;
        startedAt ??= audio.currentTime + 0.05;
        const source = audio.createBufferSource();
        source.buffer = sound;
        source.connect(audio.destination);
        source.start(startedAt + at - from);
        if (at === from) show();
        // stay about two pieces ahead
        const spare = startedAt + at - from - audio.currentTime - CHUNK;
        if (spare > 0) await new Promise((done) => setTimeout(done, spare * 1000));
      }
    };
    feed().catch((e: unknown) => {
      if (!live) return;
      stop();
      latest.current.onProblem(e);
    });
  }, [stop]);

  useEffect(() => stop, [stop]);

  return { playing, play, stop };
}
