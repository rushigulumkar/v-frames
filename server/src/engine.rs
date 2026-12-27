//! The one open project, shared by the browser and the AI tool. Both go through the same checks.

use std::collections::{BTreeMap, HashMap};
use std::io::{Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use filmcraft_engine::autosave::AutosaveConfig;
use filmcraft_engine::media_pool::PoolProvider;
use filmcraft_engine::project::{ItemId, Project};
use filmcraft_engine::render::{self, RenderOptions};
use filmcraft_engine::time::Tick;
use filmcraft_engine::{EngineError, Session, export};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::{Semaphore, broadcast};

use crate::check;
use crate::error::{AppError, Result};
use crate::hardware::{self, Device};
use crate::maker::{self, Maker};
use crate::materials::{self, Kind};
use crate::notes::{Notes, Plan};
use crate::past::Past;
use crate::policy;
use crate::review;
use crate::shots;
use crate::taste::{self, Memory};

/// Ticks in one second (the engine's exact media time).
pub const TICKS_PER_SECOND: f64 = 254_016_000_000.0;
/// How many slow pictures are drawn at a time.
const RENDERS: usize = 2;
const MAX_EDITS: usize = 200;
/// Small notes in the data folder.
const LAST_PROJECT: &str = "last-project.json";
const EXPORTING: &str = "exporting.json";
const REPORTS: &str = "export-checks.json";
/// How long the project must be quiet before it is saved.
const SAVE_AFTER: Duration = Duration::from_secs(2);
/// An AI can edit without a pause, so this is the longest anything stays unsaved.
const SAVE_AT_LAST: Duration = Duration::from_secs(15);
/// How often an earlier version is kept while somebody works.
const LOOK_AT_DISK: Duration = Duration::from_secs(5);
const KEEP_EVERY: Duration = Duration::from_secs(5 * 60);

#[derive(Clone, Debug, Deserialize)]
pub struct Edit {
    pub id: String,
    #[serde(default)]
    pub params: Value,
}

impl Edit {
    pub fn new(id: &str, params: Value) -> Self {
        Self { id: id.into(), params }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct EditRequest {
    /// The version the caller last read. The edit is refused if the project changed since then.
    pub version: Option<String>,
    pub label: String,
    pub edits: Vec<Edit>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct NewProject {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    /// MP4 that plays everywhere.
    #[default]
    H264,
    /// Smaller MP4. Needs a graphics card that can write it.
    H265,
    /// 10-bit 4:2:2 MOV for more editing or colour work. Very large.
    ProRes,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ExportRequest {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    /// Bring the whole video to -14 LUFS, the level social apps aim for.
    #[serde(default)]
    pub level_sound: bool,
    /// Also write the caption track as an SRT file.
    #[serde(default)]
    pub srt: bool,
    #[serde(default)]
    pub format: Format,
    /// Megabits a second. Without it, the quality stays constant and the size varies.
    pub megabits: Option<f64>,
    /// Where to render. The graphics card if there is one, unless the person chose.
    #[serde(default)]
    pub device: Option<Device>,
}

/// The export that is being written, noted on disk: after a crash, its file is only half a video.
#[derive(Deserialize, Serialize)]
struct Writing {
    path: PathBuf,
}

/// What the finished-file check said, by file name.
type Reports = BTreeMap<String, Value>;

/// An export that is running, kept to check its file and to start it again if the GPU fails.
struct Running {
    request: ExportRequest,
    path: PathBuf,
    expected: check::Expected,
    project: String,
}

pub struct Folders {
    pub media: PathBuf,
    pub projects: PathBuf,
    pub exports: PathBuf,
    pub agent: PathBuf,
    pub luts: PathBuf,
    pub proxies: PathBuf,
    /// The folder all of these are in.
    pub data: PathBuf,
}

pub struct Engine {
    session: Mutex<Session>,
    pub folders: Folders,
    /// What the person likes, for every project.
    pub taste: Memory,
    /// Free videos, pictures and music, with the keys they need.
    pub library: crate::library::Library,
    events: broadcast::Sender<Value>,
    renders: Semaphore,
    waveforms: Mutex<HashMap<(u64, u64), Arc<Vec<u8>>>>,
    running: Mutex<HashMap<u64, Running>>,
    checked: Mutex<BTreeMap<u64, Value>>,
    /// The earlier version that is compared with the project now.
    pub past: Mutex<Option<Arc<Past>>>,
    /// Whether a finished video opens, by its name and size.
    opens: Mutex<HashMap<(String, u64), bool>>,
    /// The export v-frames was writing when it last stopped.
    cut_off: Option<String>,
    pub maker: Maker,
}

/// Something slow that the screen shows. Its end is told in every case: done, failed or stopped.
/// The buttons wait for it.
pub struct Working<'a> {
    engine: &'a Engine,
    what: String,
    can_stop: bool,
}

impl Working<'_> {
    pub fn at(&self, done: f64) {
        self.engine.announce(json!({"type": "working", "what": self.what, "done": done.clamp(0.0, 0.999), "canStop": self.can_stop}));
    }
}

impl Drop for Working<'_> {
    fn drop(&mut self) {
        self.engine.announce(json!({"type": "working", "what": self.what, "done": 1.0}));
    }
}

impl Engine {
    pub fn open(data: &Path) -> std::io::Result<Arc<Self>> {
        let folders = Folders {
            media: data.join("media"),
            projects: data.join("projects"),
            exports: data.join("exports"),
            agent: data.join("agent"),
            luts: data.join("luts"),
            proxies: data.join("proxies"),
            data: data.to_path_buf(),
        };
        for dir in [&folders.media, &folders.projects, &folders.exports, &folders.agent, &folders.luts, &folders.proxies] {
            std::fs::create_dir_all(dir)?;
        }
        let cut_off = clear_half_export(&folders);
        crate::old_video::register();
        crate::assets::fonts();
        filmcraft_engine::render::maps::keep_in(crate::seeing::folder(data));
        let mut session = Session::default();
        session.presets.set_dir(data);
        if let Err(e) = session.start_autosave(AutosaveConfig::new(data.join("recovery"))) {
            eprintln!("Recovery copies are off: {e}");
        }
        Ok(Arc::new(Self {
            session: Mutex::new(session),
            taste: Memory::open(data),
            library: crate::library::Library::open(data),
            folders,
            events: broadcast::channel(256).0,
            renders: Semaphore::new(RENDERS),
            waveforms: Mutex::default(),
            running: Mutex::default(),
            checked: Mutex::default(),
            past: Mutex::default(),
            opens: Mutex::default(),
            cut_off,
            maker: Maker::default(),
        }))
    }

    /// A command that panicked has already been rolled back by the engine, so the lock stays usable.
    pub fn lock(&self) -> MutexGuard<'_, Session> {
        self.session.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Run `f` on the project, away from the web server's own threads.
    pub async fn with<R, F>(self: &Arc<Self>, f: F) -> Result<R>
    where
        R: Send + 'static,
        F: FnOnce(&mut Session) -> Result<R> + Send + 'static,
    {
        let engine = self.clone();
        tokio::task::spawn_blocking(move || f(&mut engine.lock())).await.map_err(AppError::internal)?
    }

    /// Slow reading and rendering. Two run at a time, and none of them holds up an edit.
    pub async fn apart<R, F>(self: &Arc<Self>, f: F) -> Result<R>
    where
        R: Send + 'static,
        F: FnOnce(&Self) -> Result<R> + Send + 'static,
    {
        let _turn = self.renders.acquire().await.map_err(AppError::internal)?;
        let engine = self.clone();
        tokio::task::spawn_blocking(move || f(&engine)).await.map_err(AppError::internal)?
    }

    /// Whether nothing is being drawn, exported or worked out.
    pub async fn resting(self: &Arc<Self>) -> bool {
        self.renders.available_permits() == RENDERS
            && self.with(|s| Ok(s.execute("jobs.list", json!({}))?.as_array().is_none_or(|jobs| jobs.iter().all(|j| j["finished"] == true)))).await.unwrap_or(false)
    }

    /// The project as it is now, with its media, for rendering while edits go on.
    pub fn snapshot(&self) -> (Arc<Project>, PoolProvider) {
        let s = self.lock();
        (s.project.clone(), s.media.provider(s.project.clone(), s.services.clone()))
    }

    pub fn source(&self, item: u64) -> Result<filmcraft_media::SharedSource> {
        self.lock().source(ItemId(item)).ok_or_else(|| AppError::not_found("This media file is missing"))
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Value> {
        self.events.subscribe()
    }

    /// Tell every open browser. Nobody listening is fine.
    pub fn announce(&self, event: Value) {
        let _ = self.events.send(event);
    }

    /// Whether the pictures of this video can really be read. Some files open and still have none.
    pub fn can_see(&self, item: u64) -> bool {
        let media = self.lock().media.clone();
        self.source(item).is_ok_and(|video| crate::materials::has_picture(&media, ItemId(item), &video))
    }

    /// Show how far something slow is, until the result is dropped.
    pub fn working(&self, what: impl Into<String>, can_stop: bool) -> Working<'_> {
        Working { engine: self, what: what.into(), can_stop }
    }

    pub async fn state(self: &Arc<Self>) -> Result<Value> {
        self.with(|s| state(s)).await
    }

    pub async fn command(self: &Arc<Self>, edit: Edit) -> Result<Value> {
        if !policy::browser_may_run(&edit.id) {
            return Err(AppError::bad(format!("`{}` is not available here", edit.id)));
        }
        self.with(move |s| {
            // taking an edit back changes the video as much as making one
            let guard = matches!(edit.id.as_str(), "edit.undo" | "edit.redo").then(|| Guard::new(s)).transpose()?;
            let result = s.execute(&edit.id, object(edit.params))?;
            if guard.is_some_and(|g| g.broken(s)) {
                s.execute(if edit.id == "edit.undo" { "edit.redo" } else { "edit.undo" }, json!({}))?;
                return Err(AppError::bad(LOCKED));
            }
            Ok(json!({"result": result, "version": version(s)}))
        })
        .await
    }

    pub async fn edit(self: &Arc<Self>, request: EditRequest) -> Result<Value> {
        self.with(move |s| edit(s, request)).await
    }

    /// The whole-edit check, before anything is rendered.
    pub async fn review(self: &Arc<Self>) -> Result<Value> {
        let mut report = self
            .with(|s| {
                let notes = Notes::load(&project_path(s)?)?;
                review::run(s, &notes)
            })
            .await?;
        let mut more = self.check_framing().await?;
        more.append(&mut self.check_smoothness().await?);
        let engine = self.clone();
        if !tokio::task::spawn_blocking(move || engine.unseen()).await.map_err(AppError::internal)?.is_empty() {
            more.push(json!({"level": "fail", "about": "Not looked at", "text": "A cutout or depth effect does nothing yet, because v-frames has not looked at that part of the footage", "second": null}));
        }
        if let Some(found) = report["findings"].as_array_mut() {
            found.append(&mut more);
        }
        report["result"] = json!(review::worst(&report["findings"]));
        Ok(report)
    }

    /// The picture is final: no cut may move any more. Colour, titles and sound still can.
    pub async fn lock_picture(self: &Arc<Self>, locked: bool) -> Result<()> {
        let open = self.with(|s| s.state.active_sequence.map(|id| id.0).ok_or_else(|| AppError::bad("No video is open"))).await?;
        self.change_notes(move |n| {
            if locked { n.picture_locked.insert(open) } else { n.picture_locked.remove(&open) };
            Ok(())
        })
        .await?;
        self.announce(json!({"type": "lock", "locked": locked}));
        Ok(())
    }

    /// What the camera wrote into a file about its lens.
    pub async fn lens(self: &Arc<Self>, item: u64) -> Result<Value> {
        let path = self.file_of(item)?;
        Ok(json!(tokio::task::spawn_blocking(move || crate::lens::read(&path)).await.map_err(AppError::internal)?))
    }

    /// What to know about a recording whose frame rate changes, if this is one.
    pub async fn uneven(self: &Arc<Self>, item: u64) -> Result<Option<String>> {
        let path = self.file_of(item)?;
        tokio::task::spawn_blocking(move || crate::inside::read(&path)?.picture?.uneven()).await.map_err(AppError::internal)
    }

    /// Where a voiceover lies on the disk. Other materials are not handed out this way.
    pub fn voiceover_file(&self, item: u64) -> Result<PathBuf> {
        let path = self.file_of(item)?;
        let ours = self.folders.media.join(Kind::Voiceover.folder());
        if path.starts_with(ours) { Ok(path) } else { Err(AppError::not_found("This is not a voiceover made here")) }
    }

    fn file_of(&self, item: u64) -> Result<PathBuf> {
        use filmcraft_engine::project::{ItemKind, MediaRef};
        let project = self.snapshot().0;
        let path = project.item(ItemId(item)).and_then(|i| match &i.kind {
            ItemKind::Media(m) => match &m.media {
                MediaRef::File { path } => Some(PathBuf::from(path)),
                MediaRef::Generator(_) => None,
            },
            _ => None,
        });
        path.ok_or_else(|| AppError::not_found("There is no such file"))
    }

    // ---- brief, plan and findings ----

    pub async fn notes(self: &Arc<Self>) -> Result<Notes> {
        self.with(|s| Notes::load(&project_path(s)?)).await
    }

    pub async fn change_notes<F>(self: &Arc<Self>, f: F) -> Result<Notes>
    where
        F: FnOnce(&mut Notes) -> Result<()> + Send + 'static,
    {
        let notes = self
            .with(move |s| {
                let path = project_path(s)?;
                let mut notes = Notes::load(&path)?;
                f(&mut notes)?;
                notes.save(&path)?;
                Ok(notes)
            })
            .await?;
        self.announce(json!({"type": "notes", "notes": notes}));
        Ok(notes)
    }

    /// Keep the AI tool's plan and wait for the person. Gives back what is wrong with it.
    pub async fn propose(self: &Arc<Self>, plan: Plan) -> Result<Value> {
        let found = self
            .with({
                let plan = plan.clone();
                move |s| shots::check(s, &plan, &Notes::load(&project_path(s)?)?)
            })
            .await?;
        self.change_notes(move |n| Ok(n.plan = Some(plan))).await?;
        Ok(found)
    }

    /// Where each shot of the plan is in the open video.
    pub async fn planned_shots(self: &Arc<Self>) -> Result<Value> {
        self.with(|s| {
            let plan = Notes::load(&project_path(s)?)?.plan.ok_or_else(|| AppError::bad("There is no plan yet"))?;
            shots::compare(s, &plan)
        })
        .await
    }

    /// The open project's name.
    pub async fn project_name(self: &Arc<Self>) -> Result<String> {
        self.with(|s| Ok(name_of(&project_path(s)?))).await
    }

    /// Note which settings the open video has now, to know what the person mostly uses.
    pub async fn measure_video(self: &Arc<Self>) -> Result<()> {
        let engine = self.clone();
        self.with(move |s| {
            let path = project_path(s)?;
            let settings = taste::measure(s, &Notes::load(&path)?)?;
            engine.taste.video_has(&name_of(&path), settings);
            Ok(())
        })
        .await
    }

    // ---- projects ----

    pub async fn new_project(self: &Arc<Self>, p: NewProject) -> Result<Value> {
        let name = clean_name(&p.name).ok_or_else(|| AppError::bad("Give the project a name"))?;
        let path = self.project_file(&name);
        if self.projects()?.iter().any(|p| p.to_lowercase() == name.to_lowercase()) {
            return Err(AppError::bad(format!("There is already a project called {name}")));
        }
        check_format(p.width, p.height, p.fps)?;
        let title = name.clone();
        let engine = self.clone();
        self.with(move |s| {
            engine.keep_before_leaving(s)?;
            s.execute("file.newProject", json!({"path": path.to_string_lossy()}))?;
            s.execute("file.newSequence", json!({"name": name, "width": p.width, "height": p.height, "fps": p.fps, "video": 3, "audio": 4}))?;
            s.execute("file.save", json!({}))?;
            state(s)
        })
        .await
        .inspect(|_| self.remember_open(&title))
    }

    /// Open the project that was open when v-frames last ran.
    pub async fn open_last(self: &Arc<Self>) {
        let file = self.folders.data.join(LAST_PROJECT);
        let Some(name) = crate::files::read::<String>(&file) else { return };
        // forgotten until it is open, so a project that can't be opened can't stop every start
        let _ = std::fs::remove_file(&file);
        if let Err(e) = self.open_project(name).await {
            eprintln!("The last project was not opened: {}", e.message);
        }
    }

    /// Save the open project, and keep how it was left as a version.
    fn keep_before_leaving(&self, s: &mut Session) -> Result<()> {
        save_if_needed(s)?;
        if let Ok(path) = project_path(s)
            && let Err(e) = self.keep_version(&name_of(&path), "")
        {
            eprintln!("An earlier version could not be kept: {}", e.message);
        }
        Ok(())
    }

    pub fn forget_open(&self) {
        let _ = std::fs::remove_file(self.folders.data.join(LAST_PROJECT));
    }

    pub fn remember_open(&self, name: &str) {
        if let Err(e) = crate::files::save(&self.folders.data.join(LAST_PROJECT), &name) {
            eprintln!("The open project could not be noted: {}", e.message);
        }
    }

    pub async fn open_project(self: &Arc<Self>, name: String) -> Result<Value> {
        let name = clean_name(&name).ok_or_else(|| AppError::bad("Which project?"))?;
        if !self.project_file(&name).is_file() {
            return Err(AppError::not_found(format!("There is no project called {name}")));
        }
        let engine = self.clone();
        self.with(move |s| {
            engine.keep_before_leaving(s)?;
            engine.open_file(s, &name)?;
            engine.remember_open(&name);
            state(s)
        })
        .await
    }

    /// Project names, newest first.
    pub fn projects(&self) -> Result<Vec<String>> {
        let mut found: Vec<(std::time::SystemTime, String)> = std::fs::read_dir(&self.folders.projects)?
            .filter_map(|entry| {
                let path = entry.ok()?.path();
                let changed = path.metadata().ok()?.modified().ok()?;
                (path.extension()? == "fcproj").then(|| Some((changed, path.file_stem()?.to_str()?.to_string())))?
            })
            .collect();
        found.sort_by(|a, b| b.cmp(a));
        Ok(found.into_iter().map(|(_, name)| name).collect())
    }

    pub async fn save(self: &Arc<Self>) -> Result<Value> {
        self.with(|s| {
            s.execute("file.save", json!({}))?;
            state(s)
        })
        .await
    }

    // ---- pictures and sound ----

    /// One frame of the video as JPEG. Rendering works on a snapshot, so edits don't wait for it.
    pub async fn frame(self: &Arc<Self>, time: Option<i64>, width: u32) -> Result<Vec<u8>> {
        self.frame_of(None, time, width).await
    }

    /// The same, but of an earlier state of the project if one is given.
    pub async fn frame_of(self: &Arc<Self>, earlier: Option<Arc<Project>>, time: Option<i64>, width: u32) -> Result<Vec<u8>> {
        let _turn = self.renders.acquire().await.map_err(AppError::internal)?;
        let engine = self.clone();
        tokio::task::spawn_blocking(move || {
            let (project, provider, id, t, scale) = {
                let s = engine.lock();
                let id = s.state.active_sequence.ok_or(EngineError::NoSequence)?;
                let full = s.active_sequence().ok_or(EngineError::NoSequence)?.settings.width.max(1);
                let t = s.sequence_rate().snap(time.map_or_else(|| s.playhead(), Tick).max(Tick::ZERO));
                let scale = (width.clamp(64, 4096) as f32 / full as f32).min(1.0);
                let project = earlier.unwrap_or_else(|| s.project.clone());
                if project.sequence(id).is_none() {
                    return Err(AppError::bad("This video did not exist before the edit"));
                }
                (project.clone(), s.media.provider(project, s.services.clone()), id, t, scale)
            };
            let options = RenderOptions { scale, captions: true, ..Default::default() };
            jpeg(&render::render_sequence(&project, id, t, options, &provider))
        })
        .await
        .map_err(AppError::internal)?
    }

    /// The colour of one part of the picture, or of all of it, without captions.
    pub async fn spot(self: &Arc<Self>, time: i64, area: Option<crate::design::Area>) -> Result<Value> {
        let engine = self.clone();
        let _turn = self.renders.acquire().await.map_err(AppError::internal)?;
        tokio::task::spawn_blocking(move || {
            let (project, provider, id, t) = {
                let s = engine.lock();
                let id = s.state.active_sequence.ok_or(EngineError::NoSequence)?;
                (s.project.clone(), s.media.provider(s.project.clone(), s.services.clone()), id, s.sequence_rate().snap(Tick(time.max(0))))
            };
            Ok(crate::balance::read(&render::render_sequence(&project, id, t, RenderOptions { scale: 0.5, ..Default::default() }, &provider), area))
        })
        .await
        .map_err(AppError::internal)?
    }

    /// A small picture of one media file.
    pub async fn thumbnail(self: &Arc<Self>, item: u64, time: i64) -> Result<Vec<u8>> {
        self.apart(move |engine| {
            let (project, provider) = engine.snapshot();
            let image = render::render_item(&project, ItemId(item), Tick(time.max(0)), 0.1, &provider)
                .ok_or_else(|| AppError::not_found("This item has no picture"))?;
            jpeg(&image)
        })
        .await
    }

    /// The finished mix as WAV, exactly as an export would sound.
    pub async fn sound(self: &Arc<Self>, start: f64, seconds: f64) -> Result<Vec<u8>> {
        let engine = self.clone();
        tokio::task::spawn_blocking(move || {
            let (rate, channels) = engine.mix(start, seconds.clamp(0.1, 10.0))?;
            Ok(wav(rate, &channels))
        })
        .await
        .map_err(AppError::internal)?
    }

    fn mix(&self, start: f64, seconds: f64) -> Result<(u32, Vec<Vec<f32>>)> {
        let (project, provider, id) = {
            let s = self.lock();
            let id = s.state.active_sequence.ok_or(EngineError::NoSequence)?;
            (s.project.clone(), s.media.provider(s.project.clone(), s.services.clone()), id)
        };
        let sequence = project.sequence(id).ok_or(EngineError::NoSequence)?;
        let rate = sequence.settings.sample_rate.max(1);
        let first = (start.max(0.0) * f64::from(rate)).round() as i64;
        let frames = (seconds * f64::from(rate)).round() as usize;
        let mixed = render::audio::mix_sequence(&project, sequence, first, frames, &provider);
        Ok((mixed.sample_rate, mixed.channels))
    }

    /// Loudness over time, for an AI tool that can't listen: one reading every half second, or
    /// finer to find the edge of a word.
    pub async fn sound_levels(self: &Arc<Self>, start: f64, seconds: f64, every: Option<f64>) -> Result<Value> {
        let engine = self.clone();
        tokio::task::spawn_blocking(move || {
            const STEP: f64 = 0.5;
            const MOST: f64 = 240.0;
            let every = every.unwrap_or(STEP).clamp(0.01, STEP);
            let seconds = seconds.clamp(every, 120.0);
            // whole frames of sound, and never more readings than can be read
            let every = every.max((seconds / MOST * 100.0).ceil() / 100.0);
            let long = (10.0 / every + 1e-6).floor() * every;
            let mut readings = Vec::new();
            let mut tones = Vec::new();
            let mut at = 0.0;
            while at < seconds {
                let part = (seconds - at).min(long);
                let (rate, channels) = engine.mix(start + at, part)?;
                let window = (every * f64::from(rate)).round() as usize;
                let samples = channels.first().map_or(0, Vec::len);
                for from in (0..samples).step_by(window.max(1)) {
                    let to = (from + window).min(samples);
                    let (mut sum, mut peak, mut count) = (0f64, 0f32, 0usize);
                    for sample in channels.iter().flat_map(|c| &c[from..to]) {
                        sum += f64::from(*sample).powi(2);
                        peak = peak.max(sample.abs());
                        count += 1;
                    }
                    let time = start + at + from as f64 / f64::from(rate);
                    // the tone of a few hundredths of a second says nothing
                    if every >= STEP {
                        let parts: Vec<&[f32]> = channels.iter().map(|c| &c[from..to]).collect();
                        tones.push((decibels((sum / count.max(1) as f64).sqrt()), crate::tone::bands(&parts, rate)));
                    }
                    readings.push(json!({"second": round(time), "averageDb": decibels((sum / count.max(1) as f64).sqrt()), "peakDb": decibels(f64::from(peak))}));
                }
                at += part;
            }
            Ok(json!({"every": every, "silenceIsBelowDb": -45, "clippingIsAtDb": 0, "readings": readings, "tone": crate::tone::summary(&tones)}))
        })
        .await
        .map_err(AppError::internal)?
    }

    /// Twenty peaks a second (0 to 255) of one media file.
    pub async fn waveform(self: &Arc<Self>, item: u64) -> Result<Arc<Vec<u8>>> {
        let engine = self.clone();
        tokio::task::spawn_blocking(move || {
            const RATE: u32 = 48_000;
            const BUCKET: usize = RATE as usize / 20;
            let (key, source) = {
                let s = engine.lock();
                ((s.document_epoch, item), s.source(ItemId(item)))
            };
            let source = source.ok_or_else(|| AppError::not_found("This media file is missing"))?;
            let waveforms = || engine.waveforms.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(done) = waveforms().get(&key) {
                return Ok(done.clone());
            }
            if source.audio_info().is_none() {
                return Ok(Arc::new(Vec::new()));
            }
            let total = (source.info().duration.0 as f64 / TICKS_PER_SECOND * f64::from(RATE)).ceil() as i64;
            let mut peaks = Vec::new();
            let mut at = 0i64;
            while at < total {
                let frames = (total - at).min(i64::from(RATE) * 10) as usize;
                let sound = source.audio(at, frames, RATE).map_err(EngineError::from)?;
                for from in (0..frames).step_by(BUCKET) {
                    let peak = sound
                        .channels
                        .iter()
                        .flat_map(|c| c.iter().skip(from).take(BUCKET))
                        .fold(0f32, |peak, sample| peak.max(sample.abs()));
                    peaks.push((peak.min(1.0) * 255.0) as u8);
                }
                at += frames as i64;
            }
            let peaks = Arc::new(peaks);
            waveforms().insert(key, peaks.clone());
            Ok(peaks)
        })
        .await
        .map_err(AppError::internal)?
    }

    // ---- export ----

    /// Start an export on the CPU or the GPU. Only one runs at a time: the engine has an open crash
    /// report on Windows for exports started back to back.
    pub async fn export(self: &Arc<Self>, mut r: ExportRequest) -> Result<Value> {
        let name = clean_name(&r.name).ok_or_else(|| AppError::bad("Give the export a name"))?;
        check_format(r.width, r.height, r.fps)?;
        if r.megabits.is_some_and(|m| !(1.0..=200.0).contains(&m)) {
            return Err(AppError::bad("The bitrate must be from 1 to 200 megabits a second"));
        }
        if r.format == Format::H265 && !hardware::gpu().await.encodes_h265 {
            return Err(AppError::bad("H.265 needs a graphics card that can write it, and this computer has none ready. Use H.264 or ProRes."));
        }
        self.all_seen().await?;
        let gpu = hardware::gpu().await;
        let (device, why) = hardware::choose(r.device.unwrap_or_else(|| hardware::best(gpu)), gpu);
        r.device = Some(device);
        let path = free_path(&self.folders.exports, &name, if r.format == Format::ProRes { "mov" } else { "mp4" });
        // kept until the export is in the list of jobs, where the sound maker looks
        let card = self.maker.give_way().await?;
        let mut started = self.start_export(r.clone(), path).await?;
        drop(card);
        started["device"] = json!(device);
        started["note"] = json!(why);
        Ok(started)
    }

    async fn start_export(self: &Arc<Self>, r: ExportRequest, path: PathBuf) -> Result<Value> {
        let gpu = hardware::gpu().await;
        let device = r.device.unwrap_or_else(|| hardware::best(gpu));
        let card_writes = r.format == Format::H265 || (r.format == Format::H264 && device == Device::Gpu && gpu.encodes);
        let engine = self.clone();
        self.with(move |s| {
            if maker::exporting(s)? {
                return Err(AppError::busy("An export is already running"));
            }
            let length = s.active_sequence().ok_or(EngineError::NoSequence)?.duration().0;
            if length == 0 {
                return Err(AppError::bad("The timeline is empty. Put something on it first"));
            }
            engine.room_for(export_size(&r, length as f64 / TICKS_PER_SECOND), "this export")?;
            let (encoding, drawing) = hardware::settings(device);
            let mut settings = json!({
                "path": path.to_string_lossy(), "format": "h264", "audioCodec": "aac", "h264Profile": "high",
                "width": r.width, "height": r.height, "fps": r.fps, "bitrateMode": "crf", "crf": 18,
                "hardwareEncoding": encoding, "gpuRendering": drawing, "maxThreads": hardware::threads(r.width, r.height), "range": "entire", "wait": false,
            });
            if let Some(megabits) = r.megabits {
                settings["bitrateMode"] = json!("vbr1Pass");
                settings["bitrateKbps"] = json!((megabits * 1000.0) as u32);
            } else if card_writes {
                // graphics cards refuse the CPU encoder's constant quality; NVIDIA's have their own
                let format = if r.format == Format::H265 { export::Format::Hevc } else { export::Format::H264 };
                if export::cqp_available(format) {
                    settings["bitrateMode"] = json!("cqp");
                    settings["qp"] = json!(19);
                } else {
                    settings["bitrateMode"] = json!("vbr1Pass");
                    settings["bitrateKbps"] = json!(hardware::good_rate(format, r.width, r.height, r.fps));
                }
            }
            match r.format {
                Format::H264 => {}
                Format::H265 => {
                    settings["format"] = json!("hevc");
                    settings["hardwareEncoding"] = json!("auto");
                }
                Format::ProRes => {
                    for (key, value) in [("format", "prores"), ("proresProfile", "hq"), ("audioCodec", "pcm"), ("hardwareEncoding", "off")] {
                        settings[key] = json!(value);
                    }
                }
            }
            if r.level_sound {
                settings["loudnessLufs"] = json!(-14.0);
            }
            if r.srt {
                settings["captionSidecar"] = json!("srt");
            }
            let project = name_of(&project_path(s)?);
            let note = engine.folders.data.join(EXPORTING);
            // held until the job is listed, so that the end of an older export can't take this note away
            let mut running = engine.running.lock().unwrap_or_else(PoisonError::into_inner);
            crate::files::save(&note, &Writing { path: path.clone() })?;
            let started = s.execute("file.exportMedia", settings).inspect_err(|_| drop(std::fs::remove_file(note)))?;
            let expected = check::Expected { width: r.width, height: r.height, fps: r.fps, seconds: length as f64 / TICKS_PER_SECOND };
            if let Some(job) = started["job"].as_u64() {
                running.insert(job, Running { request: r, path, expected, project });
            }
            Ok(started)
        })
        .await
    }

    /// Check every export that has just finished, without being asked. One that failed on the GPU
    /// is started again on the CPU.
    fn finish_exports(self: &Arc<Self>, jobs: &Value) {
        for job in jobs.as_array().into_iter().flatten().filter(|j| j["finished"] == true) {
            let Some(id) = job["id"].as_u64() else { continue };
            let done = {
                let mut running = self.running.lock().unwrap_or_else(PoisonError::into_inner);
                let Some(done) = running.remove(&id) else { continue };
                if running.is_empty() {
                    let _ = std::fs::remove_file(self.folders.data.join(EXPORTING));
                }
                done
            };
            let engine = self.clone();
            if let Some(error) = job["result"]["error"].as_str() {
                // a video that was stopped halfway can't be played, and its name was new
                let _ = std::fs::remove_file(&done.path);
                if done.request.device != Some(Device::Cpu) && done.request.format != Format::H265 && error != "cancelled" {
                    let error = error.to_string();
                    tokio::spawn(async move {
                        engine.announce(json!({"type": "note", "text": format!("The GPU could not finish this export ({error}). It is starting again on the CPU.")}));
                        let again = ExportRequest { device: Some(Device::Cpu), ..done.request };
                        if let Err(e) = engine.start_export(again, done.path).await {
                            engine.announce(json!({"type": "note", "text": format!("The CPU export could not start: {}", e.message)}));
                        }
                    });
                }
                continue;
            }
            tokio::spawn(async move {
                let (project, r) = (done.project, done.request);
                let file = done.path.file_name().unwrap_or_default().to_string_lossy().to_string();
                let report = engine
                    .apart(move |_| check::run(&done.path, &done.expected))
                    .await
                    .unwrap_or_else(|e| json!({"result": "fail", "findings": [{"level": "fail", "about": "Check", "text": format!("The finished file could not be checked: {}", e.message)}]}));
                if report["result"] != "fail" {
                    engine.taste.exported(&project, format!("{:?}, {} x {}, {} fps", r.format, r.width, r.height, r.fps));
                    engine.taste.person_did(&project, "exported the finished video");
                }
                {
                    let mut checked = engine.checked.lock().unwrap_or_else(PoisonError::into_inner);
                    checked.insert(id, report.clone());
                    let mut kept = engine.kept_reports();
                    kept.insert(file, report.clone());
                    // one for each file that is still there
                    kept.retain(|name, _| engine.folders.exports.join(name).is_file());
                    if let Err(e) = crate::files::save(&engine.folders.data.join(REPORTS), &kept) {
                        eprintln!("The file check could not be saved: {}", e.message);
                    }
                }
                engine.announce(json!({"type": "checked", "job": id, "report": report}));
            });
        }
    }

    /// Results of the finished-file check, by export job.
    pub fn reports(&self) -> Value {
        json!(*self.checked.lock().unwrap_or_else(PoisonError::into_inner))
    }

    fn kept_reports(&self) -> Reports {
        crate::files::read(&self.folders.data.join(REPORTS)).unwrap_or_default()
    }

    /// The checks of the newest finished videos by file name, also from before a restart.
    pub fn newest_reports(&self) -> Value {
        const MOST: usize = 3;
        let made = |name: &str| self.folders.exports.join(name).metadata().and_then(|m| m.modified()).ok();
        let mut all: Vec<_> = self.kept_reports().into_iter().filter_map(|(name, report)| Some((made(&name)?, name, report))).collect();
        all.sort_by_key(|(made, ..)| std::cmp::Reverse(*made));
        all.into_iter().take(MOST).map(|(_, name, report)| json!({"file": name, "check": report})).collect()
    }

    /// Every finished video in the exports folder, newest first, also from earlier days.
    pub async fn exported_files(self: &Arc<Self>) -> Result<Value> {
        self.apart(|engine| engine.list_exports()).await
    }

    fn list_exports(&self) -> Result<Value> {
        let writing: Vec<PathBuf> = self.running.lock().unwrap_or_else(PoisonError::into_inner).values().map(|r| r.path.clone()).collect();
        let reports = self.kept_reports();
        let mut files: Vec<(u64, Value)> = std::fs::read_dir(&self.folders.exports)?
            .filter_map(|entry| {
                let path = entry.ok()?.path();
                let about = path.metadata().ok()?;
                let video = matches!(path.extension()?.to_str()?, "mp4" | "mov") && !writing.contains(&path);
                let made = about.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
                let name = path.file_name()?.to_str()?;
                video.then(|| (made, json!({"name": name, "bytes": about.len(), "made": made, "report": reports.get(name), "opens": reports.contains_key(name) || self.opens(&path, name, about.len())})))
            })
            .collect();
        files.sort_by_key(|(made, _)| std::cmp::Reverse(*made));
        Ok(json!({"folder": self.folders.exports, "files": files.into_iter().map(|(_, file)| file).collect::<Vec<_>>(), "cutOff": self.cut_off, "free": self.free_space()}))
    }

    /// Older versions of v-frames could leave half a video behind, which no player opens.
    fn opens(&self, path: &Path, name: &str, bytes: u64) -> bool {
        let known = || self.opens.lock().unwrap_or_else(PoisonError::into_inner);
        let key = (name.to_string(), bytes);
        if let Some(opens) = known().get(&key) {
            return *opens;
        }
        let opens = check::opens(path);
        known().insert(key, opens);
        opens
    }

    /// Delete one finished video for good.
    pub fn delete_export(&self, name: &str) -> Result<()> {
        let path = self.exported_file_named(name)?;
        if self.running.lock().unwrap_or_else(PoisonError::into_inner).values().any(|r| r.path == path) {
            return Err(AppError::busy("This video is still being written. Cancel the export first."));
        }
        Ok(std::fs::remove_file(path)?)
    }

    pub fn exported_file_named(&self, name: &str) -> Result<PathBuf> {
        let path = self.folders.exports.join(name);
        let here = path.parent() == Some(self.folders.exports.as_path()) && path.file_name().is_some_and(|file| file == name);
        if here && path.is_file() { Ok(path) } else { Err(AppError::not_found("There is no such export")) }
    }

    /// The file a finished export wrote.
    pub async fn exported_file(self: &Arc<Self>, job: u64) -> Result<PathBuf> {
        let jobs = self.with(|s| Ok(s.execute("jobs.list", json!({}))?)).await?;
        jobs.as_array()
            .into_iter()
            .flatten()
            .find(|j| j["id"] == job)
            .and_then(|j| j["result"]["path"].as_str())
            .map(PathBuf::from)
            .filter(|path| path.starts_with(&self.folders.exports) && path.is_file())
            .ok_or_else(|| AppError::not_found("This export isn't finished"))
    }

    // ---- background work ----

    /// Move background jobs along, save quiet changes and tell browsers what changed.
    pub async fn run(self: Arc<Self>) {
        let mut tick = tokio::time::interval(Duration::from_millis(400));
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        let (mut last, mut last_version, mut last_jobs, mut changed) = (String::new(), String::new(), Value::Null, Instant::now());
        let (mut looked, mut short) = (Instant::now(), false);
        let mut look_ahead = false;
        let (mut unsaved, mut kept) = (None::<Instant>, Instant::now());
        loop {
            tick.tick().await;
            let quiet = changed.elapsed() > SAVE_AFTER || (unsaved.is_some_and(|since| since.elapsed() > SAVE_AT_LAST) && changed <= Instant::now());
            let step = self
                .with(move |s| {
                    s.pump_jobs(Duration::from_millis(20));
                    s.poll_persistence();
                    let notes: Vec<String> = s.drain_events().into_iter().filter_map(error_note).collect();
                    let jobs = s.execute("jobs.list", json!({}))?;
                    let to_save = quiet && s.is_dirty() && s.path.is_some();
                    let saved = if to_save { save_if_needed(s) } else { Ok(()) };
                    let saved_now = (to_save && saved.is_ok()).then(|| project_path(s).map(|p| name_of(&p)).unwrap_or_default());
                    Ok((version(s), s.is_dirty(), jobs, notes, saved.err(), saved_now))
                })
                .await;
            let Ok((version, dirty, jobs, notes, save_error, saved_now)) = step else { continue };
            unsaved = if dirty { unsaved.or_else(|| Some(Instant::now())) } else { None };
            if let Some(name) = saved_now.filter(|_| kept.elapsed() > KEEP_EVERY) {
                kept = Instant::now();
                if let Err(e) = self.apart(move |engine| engine.keep_version(&name, "")).await {
                    eprintln!("An earlier version could not be kept: {}", e.message);
                }
            }
            self.finish_exports(&jobs);
            self.maker.rest().await;
            if looked.elapsed() > LOOK_AT_DISK {
                looked = Instant::now();
                self.watch_disk(&mut short).await;
            }
            if last_version != version {
                changed = Instant::now();
                last_version.clone_from(&version);
                look_ahead = true;
            }
            if look_ahead && quiet {
                look_ahead = false;
                self.look_ahead();
            }
            if let Some(e) = save_error {
                changed = Instant::now() + Duration::from_secs(30);
                self.announce(json!({"type": "note", "text": format!("The project could not be saved: {}", e.message)}));
            }
            for text in notes {
                self.announce(json!({"type": "note", "text": text}));
            }
            let key = format!("{version} {dirty}");
            if key != last || jobs != last_jobs {
                self.announce(json!({"type": "changed", "version": version, "dirty": dirty, "jobs": jobs}));
                (last, last_jobs) = (key, jobs);
            }
        }
    }

    pub fn close(&self) {
        self.maker.close();
        let mut s = self.lock();
        if let Err(e) = self.keep_before_leaving(&mut s) {
            eprintln!("The project could not be saved: {}", e.message);
        }
        s.shutdown();
    }
}

/// About how big a finished video gets, rather too big than too small.
fn export_size(r: &ExportRequest, seconds: f64) -> u64 {
    let pixels = f64::from(r.width) * f64::from(r.height) * r.fps;
    let megabits = match (r.format, r.megabits) {
        // Apple's own rate for ProRes 422 HQ at 1920 x 1080 and 30 pictures a second
        (Format::ProRes, _) => 220.0 * pixels / (1920.0 * 1080.0 * 30.0) + 3.0,
        (_, Some(megabits)) => megabits + 0.5,
        (Format::H265, None) => f64::from(hardware::good_rate(export::Format::Hevc, r.width, r.height, r.fps)) / 1000.0,
        (Format::H264, None) => f64::from(hardware::good_rate(export::Format::H264, r.width, r.height, r.fps)) / 1000.0,
    };
    (megabits * 1_000_000.0 / 8.0 * seconds) as u64
}

/// Take away the file an export was still writing when v-frames stopped. It can't be played, and
/// it looks like a finished video.
fn clear_half_export(folders: &Folders) -> Option<String> {
    let note = folders.data.join(EXPORTING);
    let half = crate::files::read::<Writing>(&note)?.path;
    let _ = std::fs::remove_file(note);
    if half.parent() != Some(folders.exports.as_path()) {
        return None;
    }
    let _ = std::fs::remove_file(&half);
    Some(half.file_name()?.to_string_lossy().into())
}

/// Identifies one state of one open project. Any edit, undo or redo gives a new one, and so does
/// opening another video in it.
pub fn version(s: &Session) -> String {
    format!("{}.{}.{}", s.document_epoch, s.revision, s.state.active_sequence.map_or(0, |id| id.0))
}

/// One key for each time a project is opened. The numbers of files, clips and versions start again
/// with every project and every start, so a browser needs it to tell the pictures apart.
fn opened(s: &Session) -> String {
    static STARTED: std::sync::LazyLock<u128> = std::sync::LazyLock::new(|| std::time::UNIX_EPOCH.elapsed().unwrap_or_default().as_millis());
    format!("{:x}-{}", *STARTED, s.document_epoch)
}

pub fn state(s: &mut Session) -> Result<Value> {
    let mut project = s.execute("project.inspect", json!({}))?;
    if let Ok(path) = project_path(s) {
        // the name of the file counts: the one inside it stays behind when a closed project is renamed
        project["name"] = json!(name_of(&path));
    }
    let sequence = if s.active_sequence().is_some() { s.execute("sequence.inspect", json!({}))? } else { Value::Null };
    let history = s.execute("history.list", json!({}))?;
    let last = |key: &str| history[key].as_array().and_then(|a| a.last()).cloned().unwrap_or_default();
    Ok(json!({
        "version": version(s),
        "opened": opened(s),
        "dirty": s.is_dirty(),
        "project": project,
        "sequence": sequence,
        "videos": videos(s),
        "frameTicks": s.sequence_rate().tick_of(1).0,
        "undo": last("undo"),
        "redo": last("redo"),
        "jobs": s.execute("jobs.list", json!({}))?,
        "pictureLocked": picture_locked(s),
    }))
}

/// Every video in the project: the first one, copies in other shapes, and groups.
fn videos(s: &Session) -> Vec<Value> {
    s.project.sequences().map(|v| json!({"item": v.id.0, "name": v.name, "open": s.state.active_sequence == Some(v.id)})).collect()
}

pub fn open_video(s: &mut Session, item: u64) -> Result<Value> {
    s.execute("sequence.open", json!({"item": item}))?;
    Ok(json!({"version": version(s)}))
}

/// Run a list of edits as one undo step. If one fails, none of them happened.
pub fn edit(s: &mut Session, request: EditRequest) -> Result<Value> {
    if request.edits.is_empty() || request.edits.len() > MAX_EDITS {
        return Err(AppError::bad(format!("Send 1 to {MAX_EDITS} edits at a time")));
    }
    if let Some(e) = request.edits.iter().find(|e| !policy::is_edit(&e.id)) {
        return Err(AppError::bad(format!("`{}` is not an edit, so nothing was changed", e.id)));
    }
    run_edits(s, request, |params| {
        if policy::names_a_file(params) {
            return Err("an edit can't name a file or folder. Add files in Materials, and use the `lut` recipe for a LUT".into());
        }
        Ok(())
    })
}

/// [`edit`] for lists this server wrote itself, which may be longer.
pub fn apply(s: &mut Session, request: EditRequest) -> Result<Value> {
    run_edits(s, request, |_| Ok(()))
}

fn run_edits(s: &mut Session, request: EditRequest, check: impl Fn(&Value) -> std::result::Result<(), String>) -> Result<Value> {
    change(s, request.version.as_deref(), &request.label, |s| {
        run_all(s, &request.edits, check)
    })
}

/// Runs the edits of one group, one after the other. Only for use inside [`change`].
fn run_all(s: &mut Session, edits: &[Edit], check: impl Fn(&Value) -> std::result::Result<(), String>) -> std::result::Result<Value, EngineError> {
    let before = s.history.undo.len();
    let mut results = Vec::with_capacity(edits.len());
    for (i, edit) in edits.iter().enumerate() {
        let result = with_results(&edit.params, &results)
            .and_then(|params| check(&params).map(|()| params))
            .and_then(|params| known_choice(&edit.id, &params).map(|()| params))
            .and_then(|params| {
                own_key(s, &edit.id, &params).map_err(|e| e.to_string())?;
                s.execute(&edit.id, object(params)).map_err(|e| e.to_string())
            })
            .map_err(|e| EngineError::Other(format!("Edit {} ({}) failed, so nothing was changed: {e}", i + 1, edit.id)))?;
        results.push(result);
        // Every step holds a copy of the project. The group needs only the one from before its first
        // edit, and captions make thousands of edits: with all the copies they filled the memory.
        s.history.undo.truncate(before + 1);
    }
    Ok(json!(results))
}

/// While a green screen key uses one of its presets, the engine passes over every other value, so
/// a finer edge that is asked for never shows. Setting one makes the key a custom one.
fn own_key(s: &mut Session, id: &str, params: &Value) -> std::result::Result<(), EngineError> {
    const KEY: &str = "ultra_key";
    let (Some(clip), Some(param)) = (params["clip"].as_u64(), params["param"].as_str()) else { return Ok(()) };
    let fine = filmcraft_engine::project::effect::ultra_key_setting(0).is_some_and(|all| all.iter().any(|(name, _)| *name == param));
    if id != "effects.setParam" || !fine || !params["mask"].is_null() {
        return Ok(());
    }
    let is_key = params["effect"].as_str() == Some(KEY)
        || params["effect"].as_u64().is_some_and(|at| {
            let items = s.active_sequence().into_iter().flat_map(|q| &q.video_tracks).flat_map(|t| &t.items);
            items.into_iter().find(|c| c.id.0 == clip).and_then(|c| c.effects.get(at as usize)).is_some_and(|e| e.effect == KEY)
        });
    if is_key {
        s.execute(id, json!({"clip": clip, "effect": params["effect"], "param": "setting", "value": "Custom"}))?;
    }
    Ok(())
}

/// The engine takes any number for a setting with fixed choices and then uses the last one, so a
/// hum filter asked for 50 (Hz) quietly works at 60.
fn known_choice(id: &str, params: &Value) -> std::result::Result<(), String> {
    use filmcraft_engine::project::{ParamKind, effect_defs};
    let (Some(effect), Some(param), Some(value)) = (params["effect"].as_str(), params["param"].as_str(), params["value"].as_u64()) else { return Ok(()) };
    if id != "effects.setParam" || !params["mask"].is_null() {
        return Ok(());
    }
    let setting = effect_defs().iter().find(|e| e.id == effect).and_then(|e| e.params.iter().find(|p| p.id == param));
    match setting.map(|p| &p.kind) {
        Some(ParamKind::Choice(names)) if value >= names.len() as u64 => Err(format!("`{param}` is a choice. Send one of these names: {}", names.join(", "))),
        _ => Ok(()),
    }
}

pub const LOCKED: &str = "The picture is locked, so no cut, clip or length of footage can change. Colour, effects, titles, captions and sound still can. Only the person can unlock it, with Unlock picture above the timeline.";

pub fn picture_locked(s: &Session) -> bool {
    let Some(open) = s.state.active_sequence else { return false };
    project_path(s).and_then(|p| Notes::load(&p)).is_ok_and(|n| n.picture_locked.contains(&open.0))
}

/// Take the last edit back, unless that would change a picture that is final.
pub fn undo(s: &mut Session) -> Result<Value> {
    let guard = Guard::new(s)?;
    let undone = s.undo();
    if guard.broken(s) {
        s.execute("edit.redo", json!({}))?;
        return Err(AppError::bad(LOCKED));
    }
    Ok(json!({"undone": undone, "version": version(s)}))
}

/// Remembers the cuts of a video whose picture is locked.
struct Guard(Option<(ItemId, Vec<String>)>);

impl Guard {
    fn new(s: &Session) -> Result<Self> {
        Ok(Self(s.state.active_sequence.filter(|_| picture_locked(s)).map(|id| (id, cuts(s, id)))))
    }

    fn broken(&self, s: &Session) -> bool {
        self.0.as_ref().is_some_and(|(id, before)| cuts(s, *id) != *before)
    }
}

/// Which part of which footage is shown when. A copy of a clip on another track is the same.
fn cuts(s: &Session, id: ItemId) -> Vec<String> {
    use filmcraft_engine::project::{ItemKind, MediaRef};
    let Some(sequence) = s.project.sequence(id) else { return Vec::new() };
    let shown = |item: ItemId| s.project.item(item).is_some_and(|i| match &i.kind {
        ItemKind::Media(m) => matches!(m.media, MediaRef::File { .. }),
        ItemKind::Sequence(_) | ItemKind::Subclip { .. } => true,
        _ => false,
    });
    let size = &sequence.settings;
    let mut cuts: Vec<String> = sequence
        .video_tracks
        .iter()
        .filter(|t| t.enabled)
        .flat_map(|t| &t.items)
        .filter(|c| c.enabled && shown(c.item))
        .map(|c| format!("{} {} {} {} {} {} {:?}", c.item.0, c.start.0, c.duration.0, c.source_in.0, c.speed, c.reverse, c.frame_hold))
        .collect();
    cuts.sort_unstable();
    cuts.dedup();
    cuts.push(format!("{} {} {:?}", size.width, size.height, size.frame_rate));
    cuts
}

const LONGEST_LABEL: usize = 80;

/// The one way the timeline changes: refuses outdated requests, makes one undo step, takes
/// everything back if any part fails, and reports which clips are different afterwards.
pub fn change<F>(s: &mut Session, expected: Option<&str>, label: &str, f: F) -> Result<Value>
where
    F: FnOnce(&mut Session) -> std::result::Result<Value, EngineError>,
{
    let now = version(s);
    if expected.is_some_and(|v| v != now) {
        return Err(AppError::stale(&now));
    }
    let label = label.trim();
    if label.is_empty() {
        return Err(AppError::bad("Describe the edit in a few words"));
    }
    // a long name is no reason to turn good work down: it is only cut short
    let short = label.char_indices().nth(LONGEST_LABEL).map(|(end, _)| format!("{}…", label[..end].trim_end()));
    let label = short.as_deref().unwrap_or(label);
    let before = clips(s);
    let guard = Guard::new(s)?;
    let results = s.edit_group(label, |s| {
        let results = f(s)?;
        if guard.broken(s) {
            return Err(EngineError::Other(LOCKED.into()));
        }
        let references = materials::items_of(s, Kind::Reference);
        if clips(s).values().any(|c| c[1]["item"].as_u64().is_some_and(|item| references.contains(&item))) {
            return Err(EngineError::Other("A reference is only for studying. It can't go in the video, so nothing was changed.".into()));
        }
        Ok(results)
    });
    // taking a failed edit back gives a new version too, although nothing is different
    let results = results.map_err(|e| AppError { now: Some(version(s)), ..e.into() })?;
    let after = clips(s);
    let added: Vec<u64> = after.keys().filter(|id| !before.contains_key(id)).copied().collect();
    let removed: Vec<u64> = before.keys().filter(|id| !after.contains_key(id)).copied().collect();
    let changed: Vec<u64> = after.iter().filter(|(id, clip)| before.get(id).is_some_and(|b| b != *clip)).map(|(id, _)| *id).collect();
    Ok(json!({"label": label, "version": version(s), "added": added, "changed": changed, "removed": removed, "results": results}))
}

/// Every clip on the timeline by id, to compare before and after an edit.
pub fn clips(s: &mut Session) -> BTreeMap<u64, Value> {
    let Ok(sequence) = s.execute("sequence.inspect", json!({})) else { return BTreeMap::new() };
    ["video", "audio"]
        .iter()
        .flat_map(|kind| sequence[*kind].as_array().cloned().unwrap_or_default())
        .flat_map(|track| {
            let id = track["id"].clone();
            let items = track["items"].as_array().cloned().unwrap_or_default();
            items.into_iter().map(move |clip| (clip["clip"].as_u64().unwrap_or_default(), json!([id.clone(), clip])))
        })
        .collect()
}

/// Lets an edit use what an earlier one in the same list returned: `"$1/clips/0"` is the first
/// clip that edit 1 made.
fn with_results(params: &Value, results: &[Value]) -> std::result::Result<Value, String> {
    Ok(match params {
        Value::String(text) => match text.strip_prefix('$').and_then(|t| t.split_once('/')) {
            Some((n, pointer)) if n.parse::<usize>().is_ok() => {
                let n: usize = n.parse().unwrap_or_default();
                n.checked_sub(1)
                    .and_then(|i| results.get(i))
                    .and_then(|r| r.pointer(&format!("/{pointer}")))
                    .cloned()
                    .ok_or_else(|| format!("`{text}` points to nothing: use an earlier edit in this list"))?
            }
            _ => params.clone(),
        },
        Value::Array(list) => Value::Array(list.iter().map(|v| with_results(v, results)).collect::<std::result::Result<_, _>>()?),
        Value::Object(map) => {
            Value::Object(map.iter().map(|(k, v)| Ok((k.clone(), with_results(v, results)?))).collect::<std::result::Result<_, String>>()?)
        }
        _ => params.clone(),
    })
}

/// Sizes and frame rates that video files and phones can use.
fn check_format(width: u32, height: u32, fps: f64) -> Result<()> {
    let size = |v: u32| (240..=4096).contains(&v) && v.is_multiple_of(2);
    if !size(width) || !size(height) {
        return Err(AppError::bad("The width and height must be even numbers from 240 to 4096"));
    }
    if !(10.0..=120.0).contains(&fps) {
        return Err(AppError::bad("The frame rate must be from 10 to 120"));
    }
    Ok(())
}

pub fn project_path(s: &Session) -> Result<PathBuf> {
    s.path.as_ref().map(PathBuf::from).ok_or_else(|| AppError::bad("Open a project first"))
}

pub fn name_of(project: &Path) -> String {
    project.file_stem().unwrap_or_default().to_string_lossy().to_string()
}

pub fn save_if_needed(s: &mut Session) -> Result<()> {
    if s.is_dirty() && s.path.is_some() {
        s.execute("file.save", json!({}))?;
    }
    Ok(())
}

fn error_note(event: filmcraft_engine::Event) -> Option<String> {
    match event {
        filmcraft_engine::Event::Toast { message, error: true } => Some(message),
        _ => None,
    }
}

fn object(params: Value) -> Value {
    if params.is_null() { json!({}) } else { params }
}

/// A name that is safe as a file name on Windows, macOS and Linux.
pub fn clean_name(name: &str) -> Option<String> {
    let kept: String = name.chars().filter(|c| !c.is_control() && !r#"\/:*?"<>|"#.contains(*c)).take(80).collect();
    let kept = kept.trim().trim_matches('.').trim();
    let stem = kept.split('.').next().unwrap_or_default().trim().to_ascii_uppercase();
    let numbered = |prefix: &str| stem.strip_prefix(prefix).is_some_and(|n| n.len() == 1 && n.chars().all(|c| c.is_ascii_digit()));
    let reserved = ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str()) || numbered("COM") || numbered("LPT");
    (!kept.is_empty() && !reserved).then(|| kept.to_string())
}

/// `name.ext`, or `name 2.ext` and so on when that file is there already.
pub fn free_path(dir: &Path, name: &str, ext: &str) -> PathBuf {
    let first = dir.join(format!("{name}.{ext}"));
    if !first.exists() {
        return first;
    }
    (2..).map(|n| dir.join(format!("{name} {n}.{ext}"))).find(|p| !p.exists()).unwrap_or(first)
}

pub fn round(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

pub fn decibels(level: f64) -> f64 {
    if level <= 0.000_01 { -100.0 } else { (200.0 * level.log10()).round() / 10.0 }
}

pub fn jpeg(image: &render::Image) -> Result<Vec<u8>> {
    let rgb: Vec<u8> = image.over_black_rgba8().chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 84)
        .encode(&rgb, image.w as u32, image.h as u32, image::ExtendedColorType::Rgb8)
        .map_err(AppError::internal)?;
    Ok(out)
}

/// A WAV that is written piece by piece.
pub struct WavFile {
    out: std::io::BufWriter<std::fs::File>,
    rate: u32,
    bytes: u32,
}

impl WavFile {
    const HEAD: usize = 44;

    pub fn create(path: &Path, rate: u32) -> Result<Self> {
        let mut out = std::io::BufWriter::new(std::fs::File::create(path)?);
        out.write_all(&[0; Self::HEAD])?;
        Ok(Self { out, rate, bytes: 0 })
    }

    pub fn add(&mut self, channels: &[Vec<f32>]) -> Result<()> {
        let part = wav(self.rate, channels);
        self.out.write_all(&part[Self::HEAD..])?;
        self.bytes += (part.len() - Self::HEAD) as u32;
        Ok(())
    }

    pub fn finish(mut self) -> Result<()> {
        self.out.seek(SeekFrom::Start(0))?;
        let mut head = wav(self.rate, &[]);
        head[4..8].copy_from_slice(&(36 + self.bytes).to_le_bytes());
        head[40..44].copy_from_slice(&self.bytes.to_le_bytes());
        self.out.write_all(&head)?;
        self.out.flush()?;
        Ok(())
    }
}

/// 16-bit stereo WAV.
pub fn wav(rate: u32, channels: &[Vec<f32>]) -> Vec<u8> {
    let frames = channels.first().map_or(0, Vec::len);
    let bytes = (frames * 4) as u32;
    let mut out = Vec::with_capacity(44 + bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + bytes).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * 4).to_le_bytes());
    out.extend_from_slice(&4u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&bytes.to_le_bytes());
    for i in 0..frames {
        for side in 0..2 {
            let sample = channels.get(side).or_else(|| channels.first()).and_then(|c| c.get(i)).copied().unwrap_or(0.0);
            out.extend_from_slice(&((sample.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reel() -> Session {
        let mut s = Session::default();
        s.execute("file.newSequence", json!({"name": "Test", "width": 1080, "height": 1920, "fps": 30})).unwrap();
        s
    }

    fn text(params: Value) -> Edit {
        Edit { id: "graphics.newText".into(), params }
    }

    #[test]
    fn a_finer_green_screen_edge_makes_the_key_a_custom_one() {
        let (mut s, ids, _) = crate::joins::tests::stills("key", &[2]);
        let id = ids[0];
        let setting = |s: &Session| {
            let e = s.active_sequence().unwrap().video_tracks[0].items[0].effects.iter().find(|e| e.effect == "ultra_key").unwrap().clone();
            format!("{:?}", e.params["setting"].value)
        };
        s.execute("effects.apply", json!({"clips": [id], "effect": "ultra_key"})).unwrap();
        let set = |s: &mut Session, effect: Value, param: &str, value: Value| {
            let edits = serde_json::from_value(json!({"label": "Key", "edits": [{"id": "effects.setParam", "params": {"clip": id, "effect": effect, "param": param, "value": value}}]})).unwrap();
            edit(s, edits).unwrap();
        };
        set(&mut s, json!("ultra_key"), "key_color", json!("#00ff00"));
        assert_eq!(setting(&s), "Choice(0)", "the colour works with every preset");
        set(&mut s, json!("ultra_key"), "choke", json!(30));
        assert_eq!(setting(&s), "Choice(3)");
        set(&mut s, json!("ultra_key"), "setting", json!("Aggressive"));
        let at = s.active_sequence().unwrap().video_tracks[0].items[0].effects.iter().position(|e| e.effect == "ultra_key").unwrap();
        set(&mut s, json!(at), "spill", json!(80));
        assert_eq!(setting(&s), "Choice(3)");
    }

    #[test]
    fn a_choice_that_does_not_exist_is_refused_with_its_names() {
        let set = |value: Value| known_choice("effects.setParam", &json!({"clip": 1, "effect": "dehummer", "param": "freq", "value": value}));
        assert!(set(json!(50)).unwrap_err().contains("50 Hz, 60 Hz"));
        assert!(set(json!(0)).is_ok() && set(json!("50 Hz")).is_ok());
        assert!(known_choice("effects.setParam", &json!({"effect": "dehummer", "param": "q", "value": 50})).is_ok());
    }

    #[test]
    fn an_edit_is_one_undo_step() {
        let mut s = reel();
        let steps = s.history.undo.len();
        let edits = vec![text(json!({"text": "One", "seconds": 2, "newClip": true})), text(json!({"text": "Two", "seconds": 2, "newClip": true}))];
        let now = version(&s);
        edit(&mut s, EditRequest { version: Some(now), label: "Add titles".into(), edits }).unwrap();
        assert_eq!(s.history.undo.len(), steps + 1);
        assert_eq!(s.undo().as_deref(), Some("Add titles"));
    }

    #[test]
    fn many_edits_keep_one_copy_of_the_project() {
        let mut s = reel();
        let steps = s.history.undo.len();
        let before = s.project.clone();
        let edits = || (0..20).map(|i| text(json!({"text": i.to_string(), "seconds": 1, "newClip": true}))).collect::<Vec<_>>();
        run_all(&mut s, &edits(), |_| Ok(())).unwrap();
        assert_eq!(s.history.undo.len(), steps + 1, "each edit kept a copy");
        s.undo();
        assert_eq!(*s.project, *before);

        // one that fails at the end takes the others back
        let mut failing = edits();
        failing.push(Edit::new("no.such.command", json!({})));
        assert!(apply(&mut s, EditRequest { version: None, label: "Fails".into(), edits: failing }).is_err());
        assert_eq!(s.history.undo.len(), steps);
        assert_eq!(*s.project, *before);
    }

    #[test]
    fn an_edit_cannot_name_a_file() {
        let folder = std::env::temp_dir().join(format!("vframes-edits-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let (kept, new, lut) = (folder.join("kept.png"), folder.join("new.png"), folder.join("a.cube"));
        std::fs::write(&kept, "mine").unwrap();
        std::fs::write(&lut, format!("LUT_3D_SIZE 2\n{}", "0 0 0\n".repeat(8))).unwrap();
        let mut s = reel();
        let made = edit(&mut s, EditRequest { version: None, label: "Title".into(), edits: vec![text(json!({"text": "$HOME/a.png"}))] }).unwrap();
        let clip = made["added"][0].clone();
        let slab = "builtin:lower-third-slab";
        let one = |id: &str, params: Value| Edit { id: id.into(), params };
        let tries = [
            vec![one("graphics.template.thumbnail", json!({"template": slab, "path": kept}))],
            vec![one("graphics.template.thumbnail", json!({"template": slab, "path": new}))],
            // the path comes out of an earlier edit of the list
            vec![one("markers.add", json!({"name": new})), one("graphics.template.thumbnail", json!({"template": slab, "path": "$1/path"}))],
            vec![one("clip.extractAudio", json!({"dir": folder}))],
            vec![one("lumetri.setInputLut", json!({"clip": clip, "path": lut}))],
            vec![one("lumetri.setLook", json!({"clip": clip, "path": lut}))],
            vec![one("graphics.template.apply", json!({"template": lut}))],
            vec![one("graphics.template.apply", json!({"template": "here.FCGT"}))],
        ];
        for edits in tries {
            let what = format!("{} {}", edits.last().unwrap().id, edits.last().unwrap().params);
            let error = edit(&mut s, EditRequest { version: None, label: "Try".into(), edits }).expect_err(&what);
            assert!(error.message.contains("file") || what.contains("$1"), "{what}: {}", error.message);
        }
        assert_eq!(std::fs::read_to_string(&kept).unwrap(), "mine");
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 2, "a file was written");
        // what edits need still works: templates by name, and the path of a mask or a shape
        let fine = vec![
            one("graphics.template.apply", json!({"template": slab})),
            one("masks.add", json!({"clip": clip, "effect": "opacity", "shape": "bezier", "path": [[0.1, 0.1], [0.9, 0.1], [0.5, 0.9]]})),
        ];
        edit(&mut s, EditRequest { version: None, label: "Fine".into(), edits: fine }).unwrap();
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[tokio::test]
    async fn after_a_crash_the_project_is_back_and_half_an_export_is_gone() {
        let data = std::env::temp_dir().join(format!("vframes-crash-{}", std::process::id()));
        let (half, whole) = (data.join("exports/Reel.mp4"), data.join("exports/Reel 2.mp4"));
        {
            let engine = Engine::open(&data).unwrap();
            assert_eq!(engine.exported_files().await.unwrap()["cutOff"], Value::Null);
            engine.new_project(NewProject { name: "Reel".into(), width: 1080, height: 1920, fps: 30.0 }).await.unwrap();
            for file in [&half, &whole] {
                std::fs::write(file, "a video").unwrap();
            }
            crate::files::save(&data.join(EXPORTING), &Writing { path: half.clone() }).unwrap();
        }
        let engine = Engine::open(&data).unwrap();
        engine.open_last().await;
        assert_eq!(engine.project_name().await.unwrap(), "Reel");
        let found = engine.exported_files().await.unwrap();
        assert_eq!((found["cutOff"].as_str(), found["files"].as_array().unwrap().len()), (Some("Reel.mp4"), 1));
        assert_eq!(found["files"][0]["opens"], false, "it is no video");
        assert!(!half.exists() && engine.exported_file_named("Reel 2.mp4").is_ok());
        for outside in ["../projects/Reel.fcproj", "..", "", "/etc/passwd"] {
            assert!(engine.exported_file_named(outside).is_err() && engine.delete_export(outside).is_err(), "{outside}");
        }
        engine.delete_export("Reel 2.mp4").unwrap();
        assert!(!whole.exists());
        // a project that can't be opened must not stop the next start
        crate::files::save(&data.join(LAST_PROJECT), &"Gone").unwrap();
        engine.open_last().await;
        assert!(!data.join(LAST_PROJECT).exists());
        engine.close();
        std::fs::remove_dir_all(&data).unwrap();
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_stopped_export_leaves_nothing_behind() {
        let data = std::env::temp_dir().join(format!("vframes-stop-{}", std::process::id()));
        let engine = Engine::open(&data).unwrap();
        engine.new_project(NewProject { name: "Reel".into(), width: 1080, height: 1920, fps: 60.0 }).await.unwrap();
        let wanted = || serde_json::from_value::<ExportRequest>(json!({"name": "Reel", "width": 2160, "height": 3840, "fps": 60, "device": "cpu"})).unwrap();
        assert!(engine.export(wanted()).await.unwrap_err().message.contains("empty"));
        engine.with(|s| Ok(s.execute("graphics.newText", json!({"text": "Long", "position": [540, 900], "newClip": true, "seconds": 60}))?)).await.unwrap();
        let job = engine.export(wanted()).await.unwrap()["job"].clone();
        assert!(data.join(EXPORTING).exists());
        engine.with(move |s| Ok(s.execute("jobs.cancel", json!({"job": job}))?)).await.unwrap();
        let jobs = loop {
            let jobs = engine.with(|s| Ok(s.execute("jobs.list", json!({}))?)).await.unwrap();
            if jobs[0]["finished"] == true {
                break jobs;
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        };
        engine.finish_exports(&jobs);
        assert_eq!(std::fs::read_dir(data.join("exports")).unwrap().count(), 0, "half a video was left");
        assert!(!data.join(EXPORTING).exists());
        engine.close();
        std::fs::remove_dir_all(&data).unwrap();
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn the_check_of_a_finished_file_says_how_it_is_stored() {
        let data = std::env::temp_dir().join(format!("vframes-stored-{}", std::process::id()));
        let engine = Engine::open(&data).unwrap();
        engine.new_project(NewProject { name: "Reel".into(), width: 320, height: 240, fps: 30.0 }).await.unwrap();
        let sound = data.join("tone.wav");
        let tone: Vec<f32> = (0..96_000).map(|i| (i as f32 * 0.05).sin() * 0.4).collect();
        std::fs::write(&sound, wav(48_000, &[tone])).unwrap();
        let item = engine.add_material(sound, crate::materials::Kind::Voiceover).await.unwrap()["item"].clone();
        engine
            .with(move |s| {
                s.execute("graphics.newText", json!({"text": "Hi", "position": [160, 120], "newClip": true, "seconds": 2}))?;
                Ok(s.execute("timeline.place", json!({"item": item, "track": "A1", "time": 0}))?)
            })
            .await
            .unwrap();
        let wanted = serde_json::from_value(json!({"name": "Reel", "width": 320, "height": 240, "fps": 30, "device": "cpu"})).unwrap();
        engine.export(wanted).await.unwrap();
        for _ in 0..600 {
            let jobs = engine.with(|s| Ok(s.execute("jobs.list", json!({}))?)).await.unwrap();
            engine.finish_exports(&jobs);
            if engine.newest_reports()[0].is_object() {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
        let newest = engine.newest_reports()[0].clone();
        assert!(newest["file"].as_str().is_some_and(|f| f.ends_with(".mp4")), "{newest}");
        let said = |about: &str| newest["check"]["findings"].as_array().unwrap().iter().find(|f| f["about"] == about).map(|f| (f["level"].clone(), f["text"].as_str().unwrap().to_string()));
        let picture = said("Picture data").unwrap();
        assert!(picture.1.starts_with("h264, "), "{newest}");
        assert_eq!(said("Colour marks").unwrap().0, "pass", "{newest}");
        assert_eq!(said("Full pictures").unwrap().0, "pass", "{newest}");
        assert!(said("Sound format").unwrap().1.starts_with("aac, 48 kHz, stereo"), "{newest}");
        assert_eq!(said("Even speed"), None);
        engine.close();
        std::fs::remove_dir_all(&data).unwrap();
    }

    #[test]
    fn one_bad_edit_changes_nothing() {
        let mut s = reel();
        let before = clips(&mut s);
        let edits = vec![
            text(json!({"text": "Keep?", "seconds": 2})),
            Edit { id: "timeline.trim".into(), params: json!({"clip": 999_999, "edge": "in", "deltaFrames": 5}) },
        ];
        let refused = edit(&mut s, EditRequest { version: None, label: "Bad".into(), edits }).unwrap_err();
        assert_eq!(clips(&mut s), before);
        assert_eq!(refused.now, Some(version(&s)), "the next try needs no new reading");
        // the last good edit is still the one that Undo takes back
        edit(&mut s, EditRequest { version: refused.now, label: "Good".into(), edits: vec![text(json!({"text": "A"}))] }).unwrap();
        let bad = vec![Edit { id: "timeline.trim".into(), params: json!({"clip": 999_999, "edge": "in", "deltaFrames": 5}) }];
        assert!(edit(&mut s, EditRequest { version: None, label: "Bad".into(), edits: bad }).is_err());
        undo(&mut s).unwrap();
        assert_eq!(clips(&mut s), before);
        let long = edit(&mut s, EditRequest { version: None, label: "ä".repeat(200), edits: vec![text(json!({"text": "B"}))] }).unwrap();
        assert_eq!(long["label"].as_str().unwrap().chars().count(), 81, "a long name is cut, not refused");
    }

    #[test]
    fn an_outdated_edit_is_refused() {
        let mut s = reel();
        let old = version(&s);
        edit(&mut s, EditRequest { version: None, label: "First".into(), edits: vec![text(json!({"text": "A"}))] }).unwrap();
        let late = edit(&mut s, EditRequest { version: Some(old), label: "Late".into(), edits: vec![text(json!({"text": "B"}))] });
        assert_eq!(late.unwrap_err().code, "stale");
    }

    #[test]
    fn edits_can_use_earlier_results() {
        let results = [json!({"clips": [7, 8]})];
        assert_eq!(with_results(&json!({"clip": "$1/clips/1"}), &results).unwrap(), json!({"clip": 8}));
        assert_eq!(with_results(&json!("$5 off"), &results).unwrap(), json!("$5 off"));
        assert!(with_results(&json!("$2/clips/0"), &results).is_err());
    }

    #[test]
    fn names_stay_inside_their_folder() {
        assert_eq!(clean_name("../../secret").as_deref(), Some("secret"));
        assert_eq!(clean_name("My reel 1").as_deref(), Some("My reel 1"));
        for bad in ["", "  ", "..", "NUL", "com1.txt"] {
            assert_eq!(clean_name(bad), None, "{bad}");
        }
    }

    #[tokio::test]
    async fn the_end_of_slow_work_is_always_told() {
        let folder = std::env::temp_dir().join(format!("vframes-working-{}", std::process::id()));
        let engine = Engine::open(&folder).unwrap();
        let mut events = engine.events.subscribe();
        let fails = || -> Result<()> {
            let working = engine.working("Looking", true);
            working.at(1.0);
            Err(AppError::bad("It went wrong"))
        };
        fails().unwrap_err();
        let told: Vec<Value> = std::iter::from_fn(|| events.try_recv().ok()).filter(|e| e["type"] == "working").collect();
        assert_eq!(told.len(), 2, "{told:?}");
        assert!(told[0]["done"].as_f64().unwrap() < 1.0 && told[1]["done"] == 1.0);
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn wav_header_matches_its_data() {
        let file = wav(48_000, &[vec![0.0, 1.0], vec![0.0, -1.0]]);
        assert_eq!(file.len(), 44 + 8);
        assert_eq!(&file[40..44], &8u32.to_le_bytes());
    }
}
