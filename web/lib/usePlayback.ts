"use client";

import { useCallback, useEffect, useRef, useState } from "react";
import { TICKS } from "./types";

const CHUNK = 2;
/** A sound card whose clock stands still for this long isn't there. */
const PATIENCE = 1500;

/**
 * Plays the project: the server mixes the sound in two-second pieces, and the sound card's clock
 * moves the playhead, so picture and sound stay together even when pictures arrive late. Without a
 * sound card the picture plays by the computer's own clock.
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
    const audio = "AudioContext" in window ? new AudioContext() : null;
    let live = true;
    let frame = 0;
    let watch: ReturnType<typeof setTimeout>;
    /** Seconds played so far. */
    let played = () => 0;
    stopNow.current = () => {
      live = false;
      cancelAnimationFrame(frame);
      clearTimeout(watch);
      void audio?.close();
    };
    setPlaying(true);

    const show = () => {
      if (!live) return;
      const now = from + Math.max(0, played());
      latest.current.onTime(Math.min(now, end) * TICKS);
      if (now >= end) stop();
      else frame = requestAnimationFrame(show);
    };
    const playSilently = () => {
      const start = performance.now();
      played = () => (performance.now() - start) / 1000;
      latest.current.onProblem(new Error("There is no sound output, so the video plays without sound"));
      show();
    };
    if (!audio) return playSilently();

    const piece = async (at: number) => {
      const response = await fetch(`/api/audio?start=${at}&seconds=${Math.min(CHUNK, Math.max(0.1, end - at))}`);
      if (!response.ok) throw new Error("The sound could not be played");
      return audio.decodeAudioData(await response.arrayBuffer());
    };
    let silent = false;
    const feed = async () => {
      let startedAt = 0;
      for (let at = from; live && !silent && at < end; at += CHUNK) {
        const sound = await piece(at);
        if (!live || silent) return;
        if (at === from) {
          startedAt = audio.currentTime + 0.05;
          played = () => audio.currentTime - startedAt;
          watch = setTimeout(() => {
            if (played() > 0) return;
            silent = true;
            cancelAnimationFrame(frame);
            playSilently();
          }, PATIENCE);
          show();
        }
        const source = audio.createBufferSource();
        source.buffer = sound;
        source.connect(audio.destination);
        source.start(startedAt + at - from);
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
