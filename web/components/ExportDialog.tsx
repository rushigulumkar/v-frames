"use client";

import { useEffect, useState, type FormEvent } from "react";
import { get } from "@/lib/api";
import { useEditor } from "@/lib/editor";
import type { Device, Job, RenderDevices } from "@/lib/types";
import { TICKS } from "@/lib/types";
import { Action, Dialog } from "./ui";

export function ExportDialog({ onClose }: { onClose: () => void }) {
  const { state, act, reports, seek, tell, fail } = useEditor();
  const settings = state?.sequence?.settings;
  const ratio = settings ? settings.width / settings.height : 1;
  const short = Math.min(settings?.width ?? 0, settings?.height ?? 0);
  const [name, setName] = useState(state?.sequence?.name ?? "Video");
  const [quality, setQuality] = useState(short > 1080 ? 2160 : 1080);
  const [fps, setFps] = useState(Math.round(TICKS / (state?.frameTicks || 1)));
  const [levelSound, setLevelSound] = useState(true);
  const [srt, setSrt] = useState(false);
  const [device, setDevice] = useState<Device>("cpu");
  const [devices, setDevices] = useState<RenderDevices | null>(null);
  useEffect(() => {
    get<RenderDevices>("/api/render-devices").then(setDevices, fail);
  }, [fail]);
  const jobs = (state?.jobs ?? []).filter((j) => j.kind === "export").reverse();
  const even = (n: number) => Math.round(n / 2) * 2;
  const size = ratio < 1 ? { width: quality, height: even(quality / ratio) } : { width: even(quality * ratio), height: quality };

  const start = async (e: FormEvent) => {
    e.preventDefault();
    const started = await act<{ note: string | null }>("/api/exports", { name, ...size, fps, level_sound: levelSound, srt, device });
    if (started?.note) tell(started.note);
  };
  return (
    <Dialog title="Export" onClose={onClose}>
      <form className="stack" onSubmit={(e) => void start(e)}>
        <label className="field">
          <span>File name</span>
          <input value={name} onChange={(e) => setName(e.target.value)} required maxLength={80} />
        </label>
        <div className="row">
          <label className="field">
            <span>Quality</span>
            <select value={quality} onChange={(e) => setQuality(Number(e.target.value))}>
              <option value={1080}>Full HD</option>
              <option value={2160}>4K</option>
            </select>
          </label>
          <label className="field">
            <span>Frames a second</span>
            <select value={fps} onChange={(e) => setFps(Number(e.target.value))}>
              {[24, 25, 30, 60].map((f) => (
                <option key={f}>{f}</option>
              ))}
            </select>
          </label>
        </div>
        <p className="hint">
          {size.width} × {size.height}, H.264 MP4 with AAC sound
        </p>
        <fieldset className="device">
          <legend>Render on</legend>
          <label>
            <input type="radio" name="device" checked={device === "cpu"} onChange={() => setDevice("cpu")} />
            <b>CPU</b>
            <small>Same result on every computer</small>
          </label>
          <label data-off={!devices?.gpuUsable || undefined}>
            <input type="radio" name="device" checked={device === "gpu"} disabled={!devices?.gpuUsable} onChange={() => setDevice("gpu")} />
            <b>GPU</b>
            <small>{gpuText(devices)}</small>
          </label>
        </fieldset>
        <label className="check">
          <input type="checkbox" checked={levelSound} onChange={(e) => setLevelSound(e.target.checked)} />
          Set the loudness for social apps, −14 LUFS
        </label>
        <label className="check">
          <input type="checkbox" checked={srt} onChange={(e) => setSrt(e.target.checked)} />
          Also save captions as an SRT file
        </label>
        <button className="primary" disabled={jobs.some((j) => !j.finished)}>
          Export video
        </button>
      </form>
      {jobs.map((job) => (
        <Exported key={job.id} job={job} report={reports[job.id]} onSeek={(second) => { seek(second * TICKS); onClose(); }} />
      ))}
    </Dialog>
  );
}

function gpuText(devices: RenderDevices | null): string {
  if (!devices) return "Looking for a graphics card…";
  const { name, draws, encodes } = devices.gpu;
  if (!devices.gpuUsable) return "No graphics card here can render video";
  const work = draws && encodes ? "draws the picture and makes the file" : draws ? "draws the picture; the CPU makes the file" : "makes the file; the CPU draws the picture";
  return `${name ?? "Your graphics card"} ${work}`;
}

function Exported({ job, report, onSeek }: { job: Job; report?: ReturnType<typeof useEditor>["reports"][string]; onSeek: (second: number) => void }) {
  const { command } = useEditor();
  if (!job.finished)
    return (
      <section className="export stack">
        <h3>{job.label}</h3>
        <progress value={job.progress} />
        <Action onPress={() => command("jobs.cancel", { job: job.id })}>Cancel export</Action>
      </section>
    );
  if (!job.result?.path) return <p className="problem">{job.result?.error === "cancelled" ? "You cancelled an export" : `An export stopped: ${job.result?.error ?? "no reason was given"}`}</p>;
  const words = { pass: "The finished file passed its check", look: "Look at these before you post", fail: "The finished file has a fault" };
  return (
    <section className="export stack">
      <h3>{report ? words[report.result] : "Checking the finished file…"}</h3>
      {report && (
        <ul className="findings">
          {report.findings.map((f, i) => (
            <li key={i} data-level={f.level}>
              <b>{f.about}</b> {f.text}
              {f.second !== null && f.second !== undefined && (
                <button type="button" className="quiet" onClick={() => onSeek(f.second ?? 0)}>
                  Go there
                </button>
              )}
            </li>
          ))}
        </ul>
      )}
      <video controls preload="metadata" src={`/api/exports/${job.id}/file`} />
      {job.result.encoder && <p className="hint">{job.result.encoder === "software" ? "The file was made on the CPU." : `The file was made on the GPU with ${job.result.encoder}.`}</p>}
      {job.result.warnings?.map((w) => <p key={w} className="hint">{w}</p>)}
      <p className="hint">Watch it to the end with sound before you post it. Saved at {job.result.path}</p>
    </section>
  );
}
