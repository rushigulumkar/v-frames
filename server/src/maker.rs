//! Making music, sound effects and ambience from words, with audio.cpp: a separate free program that
//! runs on this computer. Its models fill most of a graphics card, so one sound is made at a time,
//! never during an export, and the program is stopped when nobody has needed it for a while.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, LazyLock};
use std::time::{Duration, Instant};

use base64::Engine as _;
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::process::{Child, Command};
use tokio::sync::{Mutex, MutexGuard};

use crate::engine::{Engine, wav};
use crate::error::{AppError, Result};
use crate::materials::Kind;
use crate::notes::Source;
use crate::programs;

const PROGRAM: &str = "audiocpp_server";
const MOST_CHARS: usize = 500;
/// The models stay loaded this long, because the next sound is then ready much sooner.
const REST_AFTER: Duration = Duration::from_secs(120);
const START_LIMIT: Duration = Duration::from_secs(60);
const TIME_LIMIT: Duration = Duration::from_secs(600);
/// Quieter than this counts as silence: -50 dB.
const SILENCE: f32 = 0.003;

static LOCAL: LazyLock<reqwest::Client> = LazyLock::new(|| reqwest::Client::builder().no_proxy().build().expect("the local client starts with these settings"));

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Sort {
    Music,
    /// One short sound of something that happens.
    Effect,
    /// The sound of a place.
    Ambience,
}

impl Sort {
    const ALL: [Self; 3] = [Self::Music, Self::Effect, Self::Ambience];

    /// The shortest and longest sound its model makes well, in seconds.
    fn length(self) -> (f64, f64) {
        match self {
            Self::Music => (10.0, 120.0),
            Self::Effect => (1.0, 10.0),
            Self::Ambience => (5.0, 30.0),
        }
    }

    fn model(self) -> &'static Model {
        if self == Self::Music { &MUSIC } else { &SOUNDS }
    }

    pub fn kind(self) -> Kind {
        if self == Self::Music { Kind::Music } else { Kind::Sound }
    }
}

struct Model {
    family: &'static str,
    /// What the name of its file starts with.
    file: &'static str,
    name: &'static str,
    licence: &'static str,
}

const MUSIC: Model = Model { family: "ace_step", file: "ace-step", name: "ACE-Step 1.5", licence: "MIT" };
const SOUNDS: Model = Model { family: "moss_soundeffect", file: "moss-soundeffect", name: "MOSS-SoundEffect v2", licence: "Apache 2.0" };

impl Model {
    fn find(&self, folder: &Path) -> Option<PathBuf> {
        let mut files: Vec<PathBuf> = std::fs::read_dir(folder.join("models")).ok()?.filter_map(|f| Some(f.ok()?.path())).collect();
        files.sort_unstable();
        files.into_iter().find(|f| {
            let name = f.file_name().unwrap_or_default().to_string_lossy().to_ascii_lowercase();
            name.starts_with(self.file) && name.ends_with(".gguf")
        })
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Wanted {
    pub kind: Sort,
    /// What it should sound like.
    pub text: String,
    pub seconds: f64,
    /// Beats a minute, for music.
    pub bpm: Option<u32>,
}

impl Wanted {
    fn check(&self) -> Result<()> {
        let count = self.text.trim().chars().count();
        if !(3..=MOST_CHARS).contains(&count) {
            return Err(AppError::bad(format!("Describe the sound in 3 to {MOST_CHARS} characters")));
        }
        let (least, most) = self.kind.length();
        if !(least..=most).contains(&self.seconds) {
            return Err(AppError::bad(format!("This kind of sound can be {least} to {most} seconds long")));
        }
        if self.bpm.is_some_and(|b| !(40..=220).contains(&b)) {
            return Err(AppError::bad("The tempo must be from 40 to 220 beats a minute"));
        }
        Ok(())
    }

    fn request(&self, seed: u32) -> Value {
        let text = self.text.trim();
        let mut request = json!({"text": text, "seed": seed, "options": {"duration_sec": self.seconds}});
        if self.kind != Sort::Music {
            // its model looks for the seed here
            request["options"]["seed"] = json!(seed);
        } else {
            request["text"] = json!(format!("instrumental, {text}, no vocals"));
            request["lyrics"] = json!("[Instrumental]");
            if let Some(bpm) = self.bpm {
                request["options"]["bpm"] = json!(bpm);
            }
        }
        json!({"model": self.kind.model().family, "request": request})
    }

    fn source(&self) -> Source {
        let model = self.kind.model();
        Source {
            origin: format!("{}, from the words: {}", model.name, self.text.trim()),
            licence: format!("Free to use, also for business (made with a model under {})", model.licence),
            made_with_ai: true,
        }
    }
}

/// The program while it runs. Dropping it stops the program.
struct Running {
    child: Child,
    port: u16,
    used: Instant,
}

/// The programs that fill the graphics card. Only one of them is loaded at a time.
#[derive(Default)]
pub struct Card {
    sounds: Option<Running>,
    pub voice: Option<crate::indian::Speaker>,
}

impl Card {
    pub async fn stop(&mut self) {
        if let Some(mut r) = self.sounds.take() {
            // wait for its end: only then is the graphics memory free
            let _ = r.child.kill().await;
        }
        if let Some(speaker) = self.voice.take() {
            speaker.stop().await;
        }
    }
}

/// Whoever holds the lock has the graphics card.
#[derive(Default)]
pub struct Maker(Mutex<Card>);

impl Maker {
    /// Wait for the graphics card.
    pub async fn hold(&self) -> MutexGuard<'_, Card> {
        self.0.lock().await
    }

    /// Free the graphics card for an export, which has begun by the time the guard is dropped.
    pub async fn give_way(&self) -> Result<impl Drop + '_> {
        let mut card = self.0.try_lock().map_err(|_| AppError::busy("A sound or a voiceover is being made, and it needs the graphics card. Export when it is ready."))?;
        card.stop().await;
        Ok(card)
    }

    /// Stop the program when nobody has needed it for a while.
    pub async fn rest(&self) {
        if let Ok(mut card) = self.0.try_lock()
            && card.sounds.as_ref().map(|r| r.used).or(card.voice.as_ref().map(|s| s.used)).is_some_and(|used| used.elapsed() > REST_AFTER)
        {
            card.stop().await;
        }
    }

    /// v-frames is closing.
    pub fn close(&self) {
        if let Ok(mut card) = self.0.try_lock() {
            if let Some(r) = card.sounds.as_mut() {
                let _ = r.child.start_kill();
            }
            if let Some(speaker) = card.voice.as_mut() {
                speaker.end();
            }
        }
    }
}

fn folder(engine: &Engine) -> PathBuf {
    engine.folders.data.join("sound-maker")
}

fn program(folder: &Path) -> Option<PathBuf> {
    let file = if cfg!(windows) { format!("{PROGRAM}.exe") } else { PROGRAM.into() };
    let here = folder.join("app").join(file);
    if here.is_file() { Some(here) } else { programs::find(PROGRAM) }
}

pub fn describe(engine: &Engine) -> Value {
    let folder = folder(engine);
    let ready = program(&folder).is_some();
    let kinds: Vec<Value> = Sort::ALL
        .iter()
        .zip(["music", "effect", "ambience"])
        .map(|(sort, id)| {
            let (least, most) = sort.length();
            json!({"id": id, "ready": ready && sort.model().find(&folder).is_some(), "least": least, "most": most})
        })
        .collect();
    json!({"folder": folder, "kinds": kinds})
}

impl Engine {
    /// Make one sound and add it to the materials.
    pub async fn make_sound(self: &Arc<Self>, wanted: Wanted) -> Result<Value> {
        wanted.check()?;
        // a project has to be open before a minute of work is done for it
        self.notes().await?;
        let folder = folder(self);
        let missing = || AppError::bad("The sound maker isn't installed for this kind of sound. README.md says how to get it, under \"Music and sounds from words\".");
        let program = program(&folder).ok_or_else(missing)?;
        wanted.kind.model().find(&folder).ok_or_else(missing)?;
        self.room_for((wanted.seconds * 200_000.0) as u64, "this sound")?;

        let mut held = self.maker.0.lock().await;
        if self.with(exporting).await? {
            return Err(AppError::busy("An export is running, and it needs the graphics card. Make the sound when it is finished."));
        }
        // Taken out while it works: if the person stops waiting, this is dropped, and the work stops too.
        let still_there = held.sounds.take().and_then(|mut r| r.child.try_wait().is_ok_and(|end| end.is_none()).then_some(r));
        let mut running = match still_there {
            Some(running) => running,
            None => {
                held.stop().await;
                start(&program, &folder).await?
            }
        };
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.subsec_nanos() ^ d.as_secs() as u32) >> 1;
        let answer = ask(&mut running, &folder, &wanted.request(seed)).await?;
        running.used = Instant::now();
        held.sounds = Some(running);
        drop(held);

        let sort = wanted.kind;
        let bytes = tokio::task::spawn_blocking(move || {
            let sound = base64::engine::general_purpose::STANDARD.decode(answer["audio"].as_str().unwrap_or_default()).map_err(AppError::internal)?;
            let (rate, mut channels) = samples(&sound)?;
            finish(sort, rate, &mut channels)?;
            Ok::<_, AppError>(wav(rate, &channels))
        });
        let bytes = bytes.await.map_err(AppError::internal)??;
        let title: String = wanted.text.split_whitespace().take(5).collect::<Vec<_>>().join(" ");
        let title = title.trim_end_matches(|c: char| !c.is_alphanumeric());
        let path = self.material_path(sort.kind(), &format!("{title}.wav"))?;
        tokio::fs::write(&path, bytes).await?;
        let added = match self.add_material(path.clone(), sort.kind()).await {
            Ok(added) => added,
            Err(e) => {
                // this file was made just now
                let _ = tokio::fs::remove_file(&path).await;
                return Err(e);
            }
        };
        let item = added["item"].as_u64().unwrap_or_default();
        let source = wanted.source();
        let noted = self.change_notes(move |n| {
            n.sources.insert(item, source);
            Ok(())
        });
        noted.await?;
        Ok(added)
    }
}

pub fn exporting(s: &mut filmcraft_engine::Session) -> Result<bool> {
    Ok(s.execute("jobs.list", json!({}))?.as_array().into_iter().flatten().any(|j| j["kind"] == "export" && j["finished"] == false))
}

/// How to run the program. The libraries it came with are beside it, where Linux doesn't look.
fn command(program: &Path) -> Result<Command> {
    let mut command = Command::new(program);
    if cfg!(target_os = "linux") {
        let known = std::env::var_os("LD_LIBRARY_PATH").unwrap_or_default();
        let places = program.parent().map(Path::to_path_buf).into_iter().chain(std::env::split_paths(&known).filter(|p| !p.as_os_str().is_empty()));
        command.env("LD_LIBRARY_PATH", std::env::join_paths(places).map_err(AppError::internal)?);
    }
    command.stdin(Stdio::null()).kill_on_drop(true);
    Ok(command)
}

/// The first graphics card in the program's own list, which has lines such as `CUDA:0 "NVIDIA …" [GPU]`.
fn card(list: &str) -> Option<String> {
    let line = list.lines().find(|l| l.trim_end().ends_with("[GPU]"))?;
    Some(line.trim().split_once(':')?.0.to_ascii_lowercase())
}

fn cannot_start(e: std::io::Error) -> AppError {
    AppError::internal(format!("The sound maker could not start: {e}"))
}

async fn start(program: &Path, folder: &Path) -> Result<Running> {
    // the system picks a free port
    let port = std::net::TcpListener::bind(("127.0.0.1", 0))?.local_addr()?.port();
    let models: Vec<Value> = [&MUSIC, &SOUNDS]
        .into_iter()
        .filter_map(|m| {
            // hands graphics memory back between its steps, so that it fits a card with 8 GB
            let options = if m.family == MUSIC.family { json!({"ace_step.mem_saver": true}) } else { json!({}) };
            Some(json!({"id": m.family, "family": m.family, "path": m.find(folder)?, "task": "gen", "mode": "offline", "session_options": options}))
        })
        .collect();
    let listed = tokio::time::timeout(START_LIMIT, command(program)?.arg("--list-devices").output()).await;
    let listed = listed.map_err(|_| AppError::internal("The sound maker took too long to start"))?.map_err(cannot_start)?;
    // on the processor alone, one sound would take far too long
    let backend = card(&String::from_utf8_lossy(&listed.stdout)).or_else(|| card(&String::from_utf8_lossy(&listed.stderr)));
    let backend = backend.ok_or_else(|| {
        let said = String::from_utf8_lossy(&listed.stderr);
        let why = said.lines().rev().find(|l| !l.trim().is_empty()).filter(|_| !listed.status.success()).map(|l| format!(" It said: {}", l.trim())).unwrap_or_default();
        AppError::bad(format!("The sound maker found no graphics card it can use.{why}"))
    })?;
    let settings = json!({"host": "127.0.0.1", "port": port, "backend": backend, "lazy_load": true, "max_loaded_models": 1, "ui": false, "models": models});
    let config = folder.join("settings.json");
    crate::files::save(&config, &settings)?;
    let log = std::fs::File::create(log_file(folder))?;
    let child = command(program)?.arg("--config").arg(&config).current_dir(folder).stdout(log.try_clone()?).stderr(log).spawn().map_err(cannot_start)?;
    let mut running = Running { child, port, used: Instant::now() };
    let from = Instant::now();
    while from.elapsed() < START_LIMIT {
        if running.child.try_wait()?.is_some() {
            return Err(AppError::internal(format!("The sound maker stopped: {}", last_words(folder))));
        }
        if LOCAL.get(format!("http://127.0.0.1:{port}/health")).send().await.is_ok_and(|a| a.status().is_success()) {
            return Ok(running);
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    Err(AppError::internal("The sound maker took too long to start"))
}

async fn ask(running: &mut Running, folder: &Path, request: &Value) -> Result<Value> {
    let address = format!("http://127.0.0.1:{}/v1/tasks/run", running.port);
    let sent = LOCAL.post(address).header("content-type", "application/json").body(request.to_string()).timeout(TIME_LIMIT).send().await;
    let (good, text) = match sent {
        Ok(answer) => (answer.status().is_success(), answer.text().await),
        Err(e) if e.is_timeout() => return Err(AppError::internal("The sound took longer than 10 minutes, so it was stopped")),
        Err(e) => (false, Err(e)),
    };
    let Ok(text) = text else {
        return Err(AppError::internal(format!("The sound maker stopped: {}", last_words(folder))));
    };
    let answer: Value = serde_json::from_str(&text).unwrap_or_default();
    if good && answer["audio"].is_string() {
        return Ok(answer);
    }
    let why = answer["error"]["message"].as_str().or(answer["error"].as_str()).unwrap_or("no reason given").to_string();
    if why.to_ascii_lowercase().contains("memory") {
        return Err(AppError::internal("The graphics card has too little free memory for this. Close other programs that use it, or ask for a shorter sound."));
    }
    Err(AppError::internal(format!("The sound could not be made: {why}")))
}

fn log_file(folder: &Path) -> PathBuf {
    folder.join("last-run.log")
}

fn last_words(folder: &Path) -> String {
    let log = std::fs::read(log_file(folder)).unwrap_or_default();
    let log = String::from_utf8_lossy(&log);
    log.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("no reason given").trim().to_string()
}

/// Read a 16-bit WAV: its rate, and the samples of each channel.
fn samples(file: &[u8]) -> Result<(u32, Vec<Vec<f32>>)> {
    let bad = || AppError::internal("The sound maker sent a file that can't be read");
    if file.get(..4) != Some(b"RIFF") || file.get(8..12) != Some(b"WAVE") {
        return Err(bad());
    }
    let two = |at: usize| file.get(at..at + 2).map(|b| u16::from_le_bytes([b[0], b[1]]));
    let four = |at: usize| file.get(at..at + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let (mut at, mut format) = (12, None);
    while let (Some(name), Some(size)) = (file.get(at..at + 4), four(at + 4)) {
        let body = at + 8;
        match name {
            b"fmt " => format = Some((two(body + 2).ok_or_else(bad)?, four(body + 4).ok_or_else(bad)?, two(body + 14).ok_or_else(bad)?)),
            b"data" => {
                let Some((count @ 1..=2, rate @ 8000..=192_000, 16)) = format else { return Err(bad()) };
                let data = &file[body..file.len().min(body.saturating_add(size as usize))];
                let mut channels = vec![Vec::with_capacity(data.len() / 2 / usize::from(count)); usize::from(count)];
                for frame in data.chunks_exact(2 * usize::from(count)) {
                    for (channel, b) in channels.iter_mut().zip(frame.as_chunks::<2>().0) {
                        channel.push(f32::from(i16::from_le_bytes(*b)) / 32768.0);
                    }
                }
                return Ok((rate, channels));
            }
            _ => {}
        }
        at = body.saturating_add(size as usize).saturating_add(size as usize % 2);
    }
    Err(bad())
}

/// Take the silence off its ends, bring it to a normal level, and let no end click.
fn finish(sort: Sort, rate: u32, channels: &mut [Vec<f32>]) -> Result<()> {
    let count = channels.iter().map(Vec::len).min().unwrap_or(0);
    let loud = |i: usize| channels.iter().any(|c| c[i].abs() > SILENCE);
    let part = |seconds: f64| (seconds * f64::from(rate)) as usize;
    let (Some(first), Some(last)) = ((0..count).find(|i| loud(*i)), (0..count).rev().find(|i| loud(*i))) else {
        return Err(AppError::internal("The sound came out silent. Describe it in other words and try again."));
    };
    // The start of an effect is the moment it happens. Music often ends before the time is up.
    let from = first.saturating_sub(part(0.01));
    let to = (last + part(0.2)).min(count);
    for channel in channels.iter_mut() {
        channel.truncate(to);
        channel.drain(..from);
    }
    let all = || channels.iter().flatten();
    let peak = all().fold(0.0f32, |most, s| most.max(s.abs()));
    let power = (all().map(|s| f64::from(*s).powi(2)).sum::<f64>() / all().count().max(1) as f64).sqrt() as f32;
    let gain = match sort {
        // as loud as the built-in effects
        Sort::Effect => 0.5 / peak,
        // -18 dB and -26 dB on average, with no peak above -2 dB
        Sort::Music => (0.126 / power).min(0.794 / peak),
        Sort::Ambience => (0.05 / power).min(0.794 / peak),
    };
    let fade = if sort == Sort::Effect { part(0.003) } else { part(0.05) };
    for channel in channels.iter_mut() {
        let length = channel.len();
        for (i, sample) in channel.iter_mut().enumerate() {
            let edge = i.min(length - 1 - i);
            *sample *= gain * if edge < fade { edge as f32 / fade as f32 } else { 1.0 };
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(seconds: f64, loud: f32) -> Vec<f32> {
        (0..(seconds * 48_000.0) as usize).map(|i| (i as f32 * 0.05).sin() * loud).collect()
    }

    fn peak(samples: &[f32]) -> f32 {
        samples.iter().fold(0.0, |most, s| most.max(s.abs()))
    }

    #[test]
    fn an_effect_starts_at_once_and_has_the_usual_level() {
        let mut sound = vec![[vec![0.0; 48_000], tone(0.5, 0.1), vec![0.0; 48_000]].concat()];
        finish(Sort::Effect, 48_000, &mut sound).unwrap();
        let first = sound[0].iter().position(|s| s.abs() > 0.05).unwrap();
        assert!(first < 1000, "it starts after {first} samples");
        assert!((peak(&sound[0]) - 0.5).abs() < 0.01 && sound[0].len() < 40_000);
        assert_eq!((sound[0][0], *sound[0].last().unwrap()), (0.0, 0.0));
    }

    #[test]
    fn music_loses_its_empty_end_and_never_gets_too_loud() {
        let music = [tone(3.0, 1.0), vec![0.0; 96_000]].concat();
        let mut sound = vec![music.clone(), music];
        finish(Sort::Music, 48_000, &mut sound).unwrap();
        assert!((144_000..160_000).contains(&sound[0].len()) && sound[0].len() == sound[1].len());
        assert!(peak(&sound[0]) < 0.8);
        assert!(finish(Sort::Music, 48_000, &mut [vec![0.0; 48_000]]).is_err(), "silence is no music");
    }

    #[test]
    fn a_wav_is_read_back_and_anything_else_is_refused() {
        let (left, right) = (tone(0.1, 0.5), tone(0.1, 0.2));
        let (rate, back) = samples(&wav(44_100, &[left.clone(), right.clone()])).unwrap();
        assert_eq!((rate, back.len(), back[0].len()), (44_100, 2, left.len()));
        assert!(back[1].iter().zip(&right).all(|(a, b)| (a - b).abs() < 1e-3));
        let whole = wav(48_000, &[left]);
        assert!(samples(b"").is_err() && samples(&whole[..30]).is_err() && samples(&[0; 100]).is_err());
        // cut off in the middle, and sizes that lie
        assert!(samples(&whole[..1001]).is_ok());
        let mut lies = whole;
        lies[16..20].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(samples(&lies).is_err());
    }

    #[test]
    fn the_card_is_read_from_the_programs_list() {
        let list = "available_devices=2\nCUDA:0 \"NVIDIA GeForce RTX 5050 Laptop GPU\" [GPU]\nCPU:0 \"Intel(R) Core(TM) Ultra 7 255H\" [CPU]\n";
        assert_eq!(card(list).as_deref(), Some("cuda"));
        assert_eq!(card("available_devices=1\nCPU:0 \"Some CPU\" [CPU]"), None);
    }

    #[test]
    fn wishes_are_checked_and_music_has_no_singer() {
        let wanted = |kind, text: &str, seconds| Wanted { kind, text: text.into(), seconds, bpm: None };
        assert!(wanted(Sort::Effect, "a door closes", 2.0).check().is_ok());
        for bad in [wanted(Sort::Effect, " a ", 2.0), wanted(Sort::Effect, "a door", 60.0), wanted(Sort::Music, "jazz", f64::NAN), wanted(Sort::Music, &"a".repeat(501), 30.0)] {
            assert!(bad.check().is_err(), "{bad:?}");
        }
        assert!(Wanted { bpm: Some(5), ..wanted(Sort::Music, "jazz", 30.0) }.check().is_err());
        let music = Wanted { bpm: Some(90), ..wanted(Sort::Music, "soft jazz", 30.0) }.request(7);
        assert_eq!(music["request"]["lyrics"], "[Instrumental]");
        assert_eq!((music["request"]["options"]["bpm"].as_u64(), music["model"].as_str()), (Some(90), Some("ace_step")));
        assert!(wanted(Sort::Ambience, "rain", 20.0).request(7)["request"]["lyrics"].is_null());
    }
}
