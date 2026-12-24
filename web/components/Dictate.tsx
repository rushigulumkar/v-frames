"use client";

import { useEffect, useRef, useState } from "react";
import { dictate, get } from "@/lib/api";
import { useEditor } from "@/lib/editor";
import { Action, Dialog } from "./ui";

interface Speech {
  ready: boolean;
  model: { id: string; name: string; size: number };
  most_seconds: number;
}

const RATE = 16_000;
const clock = (seconds: number) => `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;

/** Any recording as the speech model wants it: 16,000 samples a second, one channel. */
async function samples(recording: Blob) {
  const sound = await new OfflineAudioContext(1, 1, RATE).decodeAudioData(await recording.arrayBuffer());
  const channels = Array.from({ length: sound.numberOfChannels }, (_, i) => sound.getChannelData(i));
  return Int16Array.from(channels[0], (_, i) => Math.max(-1, Math.min(1, channels.reduce((sum, c) => sum + c[i], 0) / channels.length)) * 32767);
}

function why(e: unknown) {
  const name = e instanceof DOMException ? e.name : "";
  if (name === "NotAllowedError") return "The browser may not use the microphone. Allow it for this page, next to the address, then try again.";
  if (name === "NotFoundError") return "No microphone was found. Connect one, then try again.";
  if (name === "NotReadableError") return "The microphone can’t be used. Another program may be using it.";
  if (name === "EncodingError") return "The recording could not be read. Try again.";
}

/** Speak instead of type. The words go to the message box, where they can be changed before sending. */
export function Dictate({ onText }: { onText: (text: string) => void }) {
  const { tell, fail, command } = useEditor();
  const [step, setStep] = useState<"off" | "starting" | "recording" | "writing">("off");
  const [seconds, setSeconds] = useState(0);
  const [missing, setMissing] = useState<Speech["model"]>();
  const recorder = useRef<MediaRecorder>(null);
  const here = useRef(true);
  // the box may have been typed in while the speech was written down
  const latest = useRef(onText);
  useEffect(() => {
    latest.current = onText;
  });

  const problem = (e: unknown) => {
    const text = why(e);
    if (text) tell(text, true);
    else fail(e);
  };

  useEffect(() => {
    here.current = true;
    return () => {
      here.current = false;
      if (recorder.current?.state === "recording") recorder.current.stop();
    };
  }, []);

  useEffect(() => {
    if (step !== "recording") return;
    const cancel = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      e.preventDefault();
      setStep("off");
      recorder.current?.stop();
      recorder.current = null;
    };
    const timer = setInterval(() => setSeconds((s) => s + 1), 1000);
    addEventListener("keydown", cancel);
    return () => {
      clearInterval(timer);
      removeEventListener("keydown", cancel);
    };
  }, [step]);

  const start = async () => {
    if (!navigator.mediaDevices?.getUserMedia || typeof MediaRecorder === "undefined") return tell("This browser can’t record sound. Open v-frames in Chrome, Edge, Firefox or Safari at http://localhost:3012.", true);
    setStep("starting");
    try {
      const speech = await get<Speech>("/api/dictate");
      if (!speech.ready) {
        setMissing(speech.model);
        return setStep("off");
      }
      const stream = await navigator.mediaDevices.getUserMedia({ audio: { echoCancellation: true, noiseSuppression: true, autoGainControl: true } });
      const release = () => stream.getTracks().forEach((t) => t.stop());
      if (!here.current) return release();
      const parts: Blob[] = [];
      const r = new MediaRecorder(stream);
      r.ondataavailable = (e) => parts.push(e.data);
      r.onstop = async () => {
        clearTimeout(limit);
        release();
        if (recorder.current !== r || !here.current) return;
        setStep("writing");
        try {
          const { text } = await dictate(await samples(new Blob(parts, { type: r.mimeType })));
          if (!here.current) return;
          if (text) latest.current(text);
          else tell("No words were heard. Try again, closer to the microphone.", true);
          document.getElementById("message")?.focus();
        } catch (e) {
          if (here.current) problem(e);
        } finally {
          setStep("off");
        }
      };
      const limit = setTimeout(() => r.state === "recording" && r.stop(), (speech.most_seconds - 5) * 1000);
      recorder.current = r;
      r.start();
      setSeconds(0);
      setStep("recording");
    } catch (e) {
      setStep("off");
      problem(e);
    }
  };

  return (
    <>
      {step === "recording" ? (
        <button type="button" className="round recording" aria-label="Stop and write down" title="Stop and write down (Esc throws it away)" onClick={() => recorder.current?.stop()}>
          <svg viewBox="0 0 16 16" aria-hidden="true">
            <rect x="4" y="4" width="8" height="8" rx="1" fill="currentColor" />
          </svg>
          {clock(seconds)}
        </button>
      ) : (
        <button type="button" className="quiet round" disabled={step !== "off"} aria-label={step === "writing" ? "Writing down what you said" : "Dictate"} title={step === "writing" ? "Writing down what you said" : "Speak instead of type"} onClick={start}>
          {step === "writing" ? (
            "…"
          ) : (
            <svg viewBox="0 0 16 16" aria-hidden="true">
              <rect x="6" y="1.5" width="4" height="8" rx="2" />
              <path d="M3.5 7.5a4.5 4.5 0 0 0 9 0M8 12v2.5" />
            </svg>
          )}
        </button>
      )}
      {missing && (
        <Dialog title="Speak instead of type" onClose={() => setMissing(undefined)}>
          <p>
            v-frames writes down your voice on this computer. It needs the speech model {missing.name} for that: one download of {Math.round(missing.size / 1e6)} MB from huggingface.co.
          </p>
          <Action
            className="primary"
            onPress={async () => {
              if (!(await command("transcript.downloadModel", { model: missing.id, wait: false }))) return;
              tell(`Downloading ${missing.name}. Press the microphone again when it is done.`);
              setMissing(undefined);
            }}
          >
            Download
          </Action>
        </Dialog>
      )}
    </>
  );
}
