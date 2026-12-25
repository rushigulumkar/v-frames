"use client";

import { useEffect, useState, type FormEvent } from "react";
import { get, post } from "@/lib/api";
import { useEditor } from "@/lib/editor";
import type { CheckReport, Device, ExportedFiles, Finding, Job, RenderDevices, Scores } from "@/lib/types";
import { TICKS } from "@/lib/types";
import { Action, Dialog } from "./ui";

export function ExportDialog({ onClose }: { onClose: () => void }) {
  const { state, act, reports, seek, tell, fail, ask, working } = useEditor();
  const settings = state?.sequence?.settings;
  const ratio = settings ? settings.width / settings.height : 1;
  const short = Math.min(settings?.width ?? 0, settings?.height ?? 0);
  const [name, setName] = useState(state?.sequence?.name ?? "Video");
  const [quality, setQuality] = useState(short > 1080 ? 2160 : 1080);
  const [fps, setFps] = useState(Math.round(TICKS / (state?.frameTicks || 1)));
  const [levelSound, setLevelSound] = useState(true);
  const [srt, setSrt] = useState(false);
  const [device, setDevice] = useState<Device | null>(null);
  const [format, setFormat] = useState<"h264" | "h265" | "prores">("h264");
  const [megabits, setMegabits] = useState(0);
  const [review, setReview] = useState<CheckReport | null>(null);
  const [devices, setDevices] = useState<RenderDevices | null>(null);
  useEffect(() => {
    get<RenderDevices>("/api/render-devices").then(setDevices, fail);
  }, [fail]);
  useEffect(() => {
    get<CheckReport>("/api/review").then(setReview, fail);
  }, [state?.version, fail]);
  const [files, setFiles] = useState<ExportedFiles | null>(null);
  useEffect(() => {
    get<ExportedFiles>("/api/exports/files").then(setFiles, fail);
  }, [reports, fail]);
  const chosen = device ?? devices?.default;
  const goTo = (second: number) => {
    seek(second * TICKS);
    onClose();
  };
  const fix = async (report: CheckReport) => {
    const faults = report.findings.filter((f) => f.level !== "pass").map((f) => `- ${f.about}: ${f.text}`);
    if (await ask(`A check found these points. Fix the ones you can, check again, and tell me what is left for me:\n${faults.join("\n")}`)) onClose();
  };
  const jobs = (state?.jobs ?? []).filter((j) => j.kind === "export").reverse();
  const even = (n: number) => Math.round(n / 2) * 2;
  const size = ratio < 1 ? { width: quality, height: even(quality / ratio) } : { width: even(quality * ratio), height: quality };

  const start = async (e: FormEvent) => {
    e.preventDefault();
    const started = await act<{ note: string | null }>("/api/exports", { name, ...size, fps, level_sound: levelSound, srt, device, format, megabits: format === "prores" ? null : megabits || null });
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
          {size.width} × {size.height}. {FORMATS[format]}
        </p>
        <div className="row">
          <label className="field">
            <span>File type</span>
            <select value={format} onChange={(e) => setFormat(e.target.value as typeof format)}>
              <option value="h264">H.264, for posting</option>
              <option value="h265" disabled={!devices?.gpu.encodesH265}>
                H.265, smaller file
              </option>
              <option value="prores">ProRes, for more editing</option>
            </select>
          </label>
          {format !== "prores" && (
            <label className="field">
              <span>File size</span>
              <select value={megabits} onChange={(e) => setMegabits(Number(e.target.value))}>
                <option value={0}>Best quality, size varies</option>
                {[10, 20, 45, 80].map((m) => (
                  <option key={m} value={m}>
                    {m} Mbps
                  </option>
                ))}
              </select>
            </label>
          )}
        </div>
        <fieldset className="device">
          <legend>Render on</legend>
          <label>
            <input type="radio" name="device" checked={chosen === "cpu"} onChange={() => setDevice("cpu")} />
            <b>CPU</b>
            <small>Same result on every computer</small>
          </label>
          <label data-off={!devices?.gpuUsable || undefined}>
            <input type="radio" name="device" checked={chosen === "gpu"} disabled={!devices?.gpuUsable} onChange={() => setDevice("gpu")} />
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
        {review && review.result !== "pass" && (
          <section className="stack">
            <h3>Before you export</h3>
            <Findings list={review.findings} onSeek={goTo} />
            <button type="button" disabled={working} onClick={() => void fix(review)}>
              Ask the assistant to fix these
            </button>
          </section>
        )}
        <button className="primary" disabled={jobs.some((j) => !j.finished)}>
          Export video
        </button>
      </form>
      <ForThePost credits={review?.credits ?? []} />
      {jobs.map((job) => (
        <Exported key={job.id} job={job} report={reports[job.id]} onSeek={goTo} onFix={fix} />
      ))}
      {files?.cutOff && <p className="problem">v-frames stopped while it was writing “{files.cutOff}”, so that file was removed. Export the video again.</p>}
      {files && <Earlier files={files} setFiles={setFiles} shown={jobs.map((j) => j.result?.path ?? "")} />}
    </Dialog>
  );
}

/** What an upload page asks for beside the video. */
function ForThePost({ credits }: { credits: string[] }) {
  const { state, playhead, tell, fail } = useEditor();
  const video = state?.sequence;
  if (!video?.duration) return null;
  const chapters = [...video.markers].filter((m) => m.name.trim()).sort((a, b) => a.start - b.start);
  const copy = () => {
    const lines = chapters.map((m) => `${chapterTime(m.start / TICKS)} ${m.name.trim()}`);
    // the sites only read a list that begins at zero
    if (chapters[0].start >= TICKS) lines.unshift("0:00 Start");
    navigator.clipboard.writeText(lines.join("\n")).then(() => tell("Chapters copied. Paste them into the description."), fail);
  };
  return (
    <section className="stack">
      <h3>For the post</h3>
      <div className="row">
        <a className="button" href={`/api/frame?t=${playhead}&w=4096&v=${state?.opened}.${state?.version}`} download={`${state?.project.name ?? "Video"} cover.jpg`}>
          Save the picture at the playhead
        </a>
        {chapters.length > 0 && (
          <button type="button" onClick={copy}>
            Copy {chapters.length === 1 ? "1 chapter" : `${chapters.length} chapters`}
          </button>
        )}
        {credits.length > 0 && (
          <button type="button" onClick={() => void navigator.clipboard.writeText(credits.join("\n")).then(() => tell("Credits copied. Paste them into the description."), fail)}>
            Copy the credits
          </button>
        )}
      </div>
      {!chapters.length && <p className="hint">Named markers on the timeline become chapters here.</p>}
    </section>
  );
}

function chapterTime(seconds: number) {
  const whole = Math.floor(seconds);
  const [hours, minutes, rest] = [Math.floor(whole / 3600), Math.floor(whole / 60) % 60, String(whole % 60).padStart(2, "0")];
  return hours ? `${hours}:${String(minutes).padStart(2, "0")}:${rest}` : `${minutes}:${rest}`;
}

const FORMATS = { h264: "MP4 with AAC sound, plays everywhere", h265: "MP4 with AAC sound, made on the graphics card", prores: "10-bit MOV with uncompressed sound. Very large." };

function Findings({ list, onSeek }: { list: Finding[]; onSeek: (second: number) => void }) {
  return (
    <ul className="findings">
      {list.map((f, i) => (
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
  );
}

/** A person's own judgement. The checks can't tell whether a video is good. */
function Rating() {
  const { state, notes, fail, tell } = useEditor();
  const project = state?.project.name ?? "";
  const [scores, setScores] = useState<Scores | null>(null);
  const [why, setWhy] = useState("");
  useEffect(() => {
    get<Scores>("/api/scores").then(setScores, fail);
  }, [fail]);
  const mine = scores?.scores.find((s) => s.project === project);
  const give = async (stars: number) => {
    try {
      setScores(await post<Scores>("/api/scores", { project, request: notes?.brief.goal ?? "", stars, why: why || mine?.why || "" }));
      tell("Score saved");
    } catch (e) {
      fail(e);
    }
  };
  return (
    <div className="stack">
      <h4>How good is this video?</h4>
      <label className="field">
        <span>What should be better next time</span>
        <input value={why || mine?.why || ""} onChange={(e) => setWhy(e.target.value)} maxLength={300} />
      </label>
      <div className="row">
        {[1, 2, 3, 4, 5].map((n) => (
          <button key={n} type="button" aria-pressed={mine?.stars === n} onClick={() => void give(n)}>
            {n}
          </button>
        ))}
        <small className="hint">1 is unusable, 5 is ready to post</small>
      </div>
      {scores && scores.average !== null && (
        <p className="hint">
          Your average is {scores.average} from {scores.scores.length} {scores.scores.length === 1 ? "video" : "videos"}.{scores.enoughToJudge ? "" : " Score at least 10 to see whether the assistant is getting better."}
        </p>
      )}
    </div>
  );
}

/** Finished videos that are not in the list above, such as those from yesterday. */
function Earlier({ files, setFiles, shown }: { files: ExportedFiles; setFiles: (files: ExportedFiles) => void; shown: string[] }) {
  const { fail } = useEditor();
  const [sure, setSure] = useState<string | null>(null);
  const remove = async (name: string) => {
    try {
      setFiles(await post<ExportedFiles>(`/api/exports/files/${encodeURIComponent(name)}/delete`));
    } catch (e) {
      fail(e);
    }
  };
  const earlier = files.files.filter((f) => !shown.some((path) => path.endsWith(`/${f.name}`) || path.endsWith(`\\${f.name}`)));
  if (!earlier.length) return null;
  return (
    <section className="stack">
      <h3>Earlier exports</h3>
      <ul className="findings">
        {earlier.map((f) => (
          <li key={f.name} data-level={f.report?.result}>
            <a href={`/api/exports/files/${encodeURIComponent(f.name)}`} download={f.name}>
              {f.name}
            </a>{" "}
            {megabytes(f.bytes)}, {new Date(f.made * 1000).toLocaleString()}
            {!f.opens && <span className="problem"> This file is damaged and can’t be played.</span>}
            {sure === f.name ? (
              <Action className="quiet danger" onPress={() => remove(f.name)}>
                Yes, delete this file for good
              </Action>
            ) : (
              <button type="button" className="quiet" onClick={() => setSure(f.name)}>
                Delete<span className="hidden">: {f.name}</span>
              </button>
            )}
          </li>
        ))}
      </ul>
      <p className="hint">
        They are in {files.folder}.{files.free !== null && ` ${gigabytes(files.free)} free on this disk.`}
      </p>
    </section>
  );
}

const gigabytes = (bytes: number) => `${(bytes / 1e9).toFixed(bytes < 1e10 ? 1 : 0)} GB`;
const megabytes = (bytes: number) => `${(bytes / 1e6).toFixed(bytes < 1e7 ? 1 : 0)} MB`;

function gpuText(devices: RenderDevices | null): string {
  if (!devices) return "Looking for a graphics card…";
  const { name, draws, encodes } = devices.gpu;
  if (!devices.gpuUsable) return "No graphics card here can render video";
  const work = draws && encodes ? "draws the picture and makes the file" : draws ? "draws the picture; the CPU makes the file" : "makes the file; the CPU draws the picture";
  return `${name ?? "Your graphics card"} ${work}`;
}

function Exported({ job, report, onSeek, onFix }: { job: Job; report?: CheckReport; onSeek: (second: number) => void; onFix: (report: CheckReport) => Promise<void> }) {
  const { command, working } = useEditor();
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
      {report && <Findings list={report.findings} onSeek={onSeek} />}
      {report && report.result !== "pass" && (
        <button type="button" disabled={working} onClick={() => void onFix(report)}>
          Ask the assistant to fix these
        </button>
      )}
      <video controls preload="metadata" src={`/api/exports/${job.id}/file`} />
      {job.result.encoder && <p className="hint">{job.result.encoder === "software" ? "The file was made on the CPU." : `The file was made on the GPU with ${job.result.encoder}.`}</p>}
      {job.result.warnings?.map((w) => <p key={w} className="hint">{w}</p>)}
      <Rating />
      <p className="hint">Watch it to the end with sound before you post it. Saved at {job.result.path}</p>
    </section>
  );
}
