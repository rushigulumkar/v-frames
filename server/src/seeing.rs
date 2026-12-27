//! Looking at footage with a model, on this computer: where people are, how near things are, and
//! where the faces are. The first two are kept as maps, which the engine's effects read.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::sync_channel;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use filmcraft_engine::project::{ItemId, Project, Sequence, TrackItem};
use filmcraft_engine::render::maps::{self, Kind};
use filmcraft_engine::render::{self, Image};
use filmcraft_engine::time::Tick;
use filmcraft_media::{MediaInfo, MediaKind, VideoStreamInfo};
use rten::ThreadPool;
use rten_tensor::prelude::*;
use serde::Serialize;
use serde_json::json;

use crate::engine::{Engine, TICKS_PER_SECOND};
use crate::error::{AppError, Result};
use crate::models::{About, DEPTH, PERSON, Runner};

/// The longest part of a clip that is looked at in one go.
const MOST_SECONDS: f64 = 300.0;
/// YuNet from OpenCV's model zoo (MIT licence, see models/face), small enough to come with v-frames.
const FACES: &[u8] = include_bytes!("../models/face/face_detection_yunet_2023mar.onnx");

/// One clip at a time: each one uses the whole processor.
static TURN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
static STOP: AtomicBool = AtomicBool::new(false);

/// Wait until no other clip is being looked at.
pub async fn turn() -> tokio::sync::MutexGuard<'static, ()> {
    let turn = TURN.lock().await;
    STOP.store(false, Ordering::Relaxed);
    turn
}

pub fn stopped() -> bool {
    STOP.load(Ordering::Relaxed)
}

pub fn stop() {
    STOP.store(true, Ordering::Relaxed);
}

/// A picture as three numbers a pixel, 0 to 255.
struct Picture {
    w: usize,
    h: usize,
    px: Vec<f32>,
}

impl Picture {
    fn of(image: &Image) -> Self {
        Self { w: image.w, h: image.h, px: image.over_black_rgba8().chunks_exact(4).flat_map(|p| [f32::from(p[0]), f32::from(p[1]), f32::from(p[2])]).collect() }
    }

    /// At another size, averaging what falls together. Channels come one after another, each value
    /// through `f(value, channel)`.
    fn fitted(&self, w: usize, h: usize, f: impl Fn(f32, usize) -> f32) -> Vec<f32> {
        let spans = |n: usize, of: usize| -> Vec<Vec<(usize, f32)>> {
            let step = of as f32 / n as f32;
            (0..n)
                .map(|i| {
                    let (middle, reach) = ((i as f32 + 0.5) * step, (step / 2.0).max(0.5) + 0.5);
                    let (from, to) = ((middle - reach).floor().max(0.0) as usize, ((middle + reach).ceil() as usize).min(of));
                    let parts: Vec<(usize, f32)> = (from..to).map(|p| (p, (reach - (p as f32 + 0.5 - middle).abs()).clamp(0.0, 1.0))).filter(|(_, k)| *k > 0.0).collect();
                    let all: f32 = parts.iter().map(|(_, k)| k).sum();
                    parts.into_iter().map(|(p, k)| (p, k / all)).collect()
                })
                .collect()
        };
        let (columns, rows) = (spans(w, self.w), spans(h, self.h));
        let mut narrow = vec![0.0; w * self.h * 3];
        for (y, out) in narrow.chunks_exact_mut(w * 3).enumerate() {
            let line = &self.px[y * self.w * 3..(y + 1) * self.w * 3];
            for (out, parts) in out.chunks_exact_mut(3).zip(&columns) {
                for (x, k) in parts {
                    for c in 0..3 {
                        out[c] += line[x * 3 + c] * k;
                    }
                }
            }
        }
        let mut out = vec![0.0; w * h * 3];
        for (y, parts) in rows.iter().enumerate() {
            for (from, k) in parts {
                let line = &narrow[from * w * 3..(from + 1) * w * 3];
                for x in 0..w {
                    for c in 0..3 {
                        out[c * w * h + y * w + x] += line[x * 3 + c] * k;
                    }
                }
            }
        }
        for (c, plane) in out.chunks_exact_mut(w * h).enumerate() {
            plane.iter_mut().for_each(|v| *v = f(*v, c));
        }
        out
    }
}

/// A size near this shape whose short side is `short` and whose sides divide by `by`.
fn shape(w: usize, h: usize, short: usize, by: usize) -> (usize, usize) {
    let (w, h) = (w.max(1) as f64, h.max(1) as f64);
    let k = short as f64 / w.min(h);
    let side = |v: f64| ((v * k / by as f64).round() as usize).clamp(1, 3 * short / by) * by;
    (side(w), side(h))
}

/// What one frame gave: the map, and for people also a coarse second opinion.
struct Seen {
    map: Vec<f32>,
    /// PP-HumanSeg's answer. It knows better what is a person, MODNet where the edge runs.
    sure: Vec<f32>,
}

const COARSE: usize = 192;

enum Eye {
    People { edges: Runner, sense: Runner },
    Depth(Runner),
}

impl Eye {
    fn open(engine: &Engine, kind: Kind) -> Result<Self> {
        let read = |path: &PathBuf| Runner::open(std::fs::read(path)?);
        Ok(match kind {
            Kind::People => {
                let files = engine.model_files(PERSON)?;
                Self::People { edges: read(&files[0])?, sense: read(&files[1])? }
            }
            Kind::Depth => Self::Depth(read(&engine.model_files(DEPTH)?[0])?),
        })
    }

    fn shape(&self, w: usize, h: usize) -> (usize, usize) {
        match self {
            Self::People { .. } => shape(w, h, 512, 32),
            Self::Depth(_) => shape(w, h, 392, 14),
        }
    }

    fn see(&self, picture: &Picture, pool: &Arc<ThreadPool>) -> Result<Seen> {
        let (w, h) = self.shape(picture.w, picture.h);
        let first = |mut found: Vec<rten_tensor::Tensor<f32>>| found.swap_remove(0).to_vec();
        match self {
            Self::People { edges, sense } => {
                let map = first(edges.see(picture.fitted(w, h, |v, _| v / 127.5 - 1.0), w, h, &["output"], Some(pool))?);
                let both = first(sense.see(picture.fitted(COARSE, COARSE, |v, _| v / 127.5 - 1.0), COARSE, COARSE, &["save_infer_model/scale_0.tmp_1"], Some(pool))?);
                Ok(Seen { map, sure: both[COARSE * COARSE..].to_vec() })
            }
            Self::Depth(model) => {
                const MEAN: [f32; 3] = [0.485, 0.456, 0.406];
                const SPREAD: [f32; 3] = [0.229, 0.224, 0.225];
                Ok(Seen { map: first(model.see(picture.fitted(w, h, |v, c| (v / 255.0 - MEAN[c]) / SPREAD[c]), w, h, &["predicted_depth"], Some(pool))?), sure: Vec::new() })
            }
        }
    }
}

/// Take away what isn't a person. A hand that one frame misses is found in the frames beside it.
fn agree(map: &[f32], w: usize, h: usize, around: &[&[f32]]) -> Vec<f32> {
    let mut sure: Vec<f32> = (0..COARSE * COARSE).map(|i| around.iter().map(|s| s[i]).fold(0.0, f32::max)).collect();
    // reach a little past it: it is coarse, and the finer map knows the edge
    const REACH: usize = 3;
    for turned in [false, true] {
        let at = |a: usize, b: usize| if turned { b * COARSE + a } else { a * COARSE + b };
        let from = sure.clone();
        for a in 0..COARSE {
            for b in 0..COARSE {
                sure[at(a, b)] = (b.saturating_sub(REACH)..(b + REACH + 1).min(COARSE)).map(|k| from[at(a, k)]).fold(0.0, f32::max);
            }
        }
    }
    let plane = maps::Plane { w: COARSE, h: COARSE, px: sure.iter().map(|v| (((v - 0.25) / 0.35).clamp(0.0, 1.0) * 255.0) as u8).collect() };
    map.iter().zip(plane.scaled(w, h)).map(|(m, s)| m * s).collect()
}

/// A spot that is there in one frame but in neither neighbour is a mistake, not a movement.
fn steady(before: &[f32], now: &mut [f32], after: &[f32]) {
    for (v, (b, a)) in now.iter_mut().zip(before.iter().zip(after)) {
        let middle = (a + b) / 2.0;
        if (a - b).abs() < 0.12 && (*v - middle).abs() > 0.12 {
            *v = middle;
        }
    }
}

/// Depth has no fixed scale, so nearest and farthest are followed calmly through the shot.
#[derive(Default)]
struct Scale {
    ends: Option<(f32, f32)>,
    last: Vec<f32>,
}

impl Scale {
    fn apply(&mut self, map: &[f32]) -> Vec<f32> {
        let mut sorted: Vec<f32> = map.iter().step_by(7).copied().collect();
        sorted.sort_unstable_by(f32::total_cmp);
        let at = |k: f32| sorted[((sorted.len() - 1) as f32 * k) as usize];
        let (low, high) = (at(0.01), at(0.99));
        let calm = |(l, h): (f32, f32)| (l * 0.92 + low * 0.08, h * 0.92 + high * 0.08);
        let scaled = |(l, h): (f32, f32)| map.iter().map(|v| ((v - l) / (h - l).max(1e-3)).clamp(0.0, 1.0)).collect::<Vec<f32>>();
        let ends = self.ends.map_or((low, high), calm);
        let mut out = scaled(ends);
        let apart = if self.last.len() == out.len() { out.iter().zip(&self.last).map(|(a, b)| (a - b).abs()).sum::<f32>() / out.len() as f32 } else { 1.0 };
        self.ends = Some(ends);
        if apart > 0.12 {
            // a new shot
            self.ends = Some((low, high));
            out = scaled((low, high));
        } else {
            for (v, last) in out.iter_mut().zip(&self.last) {
                // small differences are the model's own unrest
                let k = ((*v - last).abs() / 0.08).clamp(0.35, 1.0);
                *v = last + (*v - last) * k;
            }
        }
        self.last.clone_from(&out);
        out
    }
}

/// Puts frames that were worked out in any order back in line and packs them.
struct Line {
    kind: Kind,
    size: (usize, usize),
    waiting: BTreeMap<u64, Seen>,
    cleaned: BTreeMap<u64, Vec<f32>>,
    count: u64,
    scale: Scale,
    packed: Vec<Vec<u8>>,
    next_clean: u64,
}

impl Line {
    fn new(kind: Kind, size: (usize, usize), count: u64) -> Self {
        Self { kind, size, waiting: BTreeMap::new(), cleaned: BTreeMap::new(), count, scale: Scale::default(), packed: Vec::new(), next_clean: 0 }
    }

    fn add(&mut self, at: u64, seen: Seen) -> std::io::Result<()> {
        const BESIDE: u64 = 2;
        self.waiting.insert(at, seen);
        while self.next_clean < self.count {
            let at = self.next_clean;
            let needed = at..=(at + BESIDE).min(self.count - 1);
            if !needed.clone().all(|i| self.waiting.contains_key(&i)) {
                break;
            }
            let map = match self.kind {
                Kind::Depth => self.scale.apply(&self.waiting[&at].map),
                Kind::People => {
                    let around: Vec<&[f32]> = (at.saturating_sub(BESIDE)..=*needed.end()).filter_map(|i| self.waiting.get(&i)).map(|s| s.sure.as_slice()).collect();
                    agree(&self.waiting[&at].map, self.size.0, self.size.1, &around)
                }
            };
            self.cleaned.insert(at, map);
            self.waiting.retain(|i, _| *i + BESIDE > at);
            self.next_clean += 1;
            self.pack()?;
        }
        Ok(())
    }

    fn pack(&mut self) -> std::io::Result<()> {
        loop {
            let at = self.packed.len() as u64;
            let last = at + 1 >= self.count;
            if at >= self.count || !self.cleaned.contains_key(&at) || (!last && !self.cleaned.contains_key(&(at + 1))) {
                return Ok(());
            }
            let mut now = self.cleaned[&at].clone();
            if self.kind == Kind::People && at > 0 && !last {
                steady(&self.cleaned[&(at - 1)], &mut now, &self.cleaned[&(at + 1)]);
            }
            self.packed.push(maps::pack(&now.iter().map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8).collect::<Vec<u8>>())?);
            self.cleaned.retain(|i, _| *i >= at);
        }
    }
}

/// A part of a material, in seconds of the file.
#[derive(Clone, Copy, Debug)]
pub struct Stretch {
    pub item: u64,
    pub from: f64,
    pub to: f64,
}

/// Which frames of a map this part needs: how many a second, the first one and how many.
fn frames(info: &MediaInfo, video: &VideoStreamInfo, part: Stretch) -> (f64, u64, u64) {
    if info.kind == MediaKind::Still {
        return (0.0, 0, 1);
    }
    let mut rate = TICKS_PER_SECOND / video.frame_rate.tick_of(1).0.max(1) as f64;
    while rate > 31.0 {
        rate /= 2.0;
    }
    let end = info.duration.0 as f64 / TICKS_PER_SECOND;
    let first = maps::frame_at(part.from.min(end), rate);
    let last = maps::frame_at((part.to.min(end) - 0.5 / rate).max(0.0), rate).min(((end * rate).round() as u64).saturating_sub(1));
    (rate, first.min(last), last.saturating_sub(first) + 1)
}

/// What an effect needs to know about the footage it is on.
pub fn needs(effect: &str) -> Option<Kind> {
    match effect {
        "person_cutout" | "portrait_blur" => Some(Kind::People),
        "depth_focus" | "depth_haze" | "depth_parallax" => Some(Kind::Depth),
        _ => None,
    }
}

/// What the effects on this clip need to know about its footage.
fn kinds(clip: &TrackItem) -> Vec<Kind> {
    let mut found: Vec<Kind> = clip
        .effects
        .iter()
        .filter(|e| e.enabled)
        .filter_map(|e| needs(&e.effect))
        .collect();
    found.dedup();
    found
}

/// Every video of the project.
pub fn videos(project: &Project) -> impl Iterator<Item = &Sequence> {
    project.sequences().filter_map(|i| project.sequence(i.id))
}

/// The part of its footage that a clip shows.
pub fn shown(clip: &TrackItem) -> Stretch {
    let (a, b) = (clip.source_time_at(clip.start).seconds(), clip.source_time_at(clip.end()).seconds());
    Stretch { item: clip.item.0, from: a.min(b), to: a.max(b) }
}

impl Engine {
    /// The clips whose effects wait for a look at the footage.
    pub fn unseen(&self) -> Vec<(Stretch, Kind)> {
        let (project, _) = self.snapshot();
        let mut found = Vec::new();
        for clip in videos(&project).flat_map(|q| &q.video_tracks).flat_map(|t| &t.items) {
            for kind in kinds(clip) {
                let part = shown(clip);
                let Some(footage) = maps::footage(&project, clip.item) else { continue };
                let Ok(source) = self.source(part.item) else { continue };
                let Some(video) = source.info().video.as_ref() else { continue };
                let (rate, first, count) = frames(source.info(), video, part);
                if maps::missing(footage, kind, rate, first, count).is_some() {
                    found.push((part, kind));
                }
            }
        }
        found
    }

    /// Look at what a new effect or a longer clip needs, while the person goes on working. What
    /// failed is not tried again until the project changes.
    pub fn look_ahead(self: &Arc<Self>) {
        static BUSY: AtomicBool = AtomicBool::new(false);
        if BUSY.swap(true, Ordering::Relaxed) {
            return;
        }
        let engine = self.clone();
        tokio::spawn(async move {
            let e = engine.clone();
            let waiting = tokio::task::spawn_blocking(move || e.unseen()).await.unwrap_or_default();
            for (part, kind) in waiting {
                if let Err(e) = engine.model_files(model(kind)) {
                    // an effect that needs a model is on a clip, but the model isn't here: say so once
                    static TOLD: AtomicBool = AtomicBool::new(false);
                    if !TOLD.swap(true, Ordering::Relaxed) {
                        engine.announce(json!({"type": "note", "text": e.message}));
                    }
                    continue;
                }
                if let Err(e) = engine.study_picture(part, kind).await {
                    engine.announce(json!({"type": "note", "text": e.message}));
                    break;
                }
            }
            BUSY.store(false, Ordering::Relaxed);
        });
    }

    /// An export would show the picture without the effect, so it has to wait.
    pub async fn all_seen(self: &Arc<Self>) -> Result<()> {
        let engine = self.clone();
        let waiting = tokio::task::spawn_blocking(move || engine.unseen()).await.map_err(AppError::internal)?;
        let Some((_, kind)) = waiting.first() else { return Ok(()) };
        self.model_files(model(*kind))?;
        self.look_ahead();
        Err(AppError::bad("v-frames is still looking at the footage for a cutout or depth effect. Export when that is done, or take the effect off."))
    }

    /// Make sure the map of this part is there. Works it out if it isn't, which takes a while.
    pub async fn study_picture(self: &Arc<Self>, part: Stretch, kind: Kind) -> Result<()> {
        let _turn = turn().await;
        let engine = self.clone();
        tokio::task::spawn_blocking(move || engine.make_map(part, kind)).await.map_err(AppError::internal)?
    }

    fn make_map(&self, part: Stretch, kind: Kind) -> Result<()> {
        let (project, provider) = self.snapshot();
        let footage = maps::footage(&project, ItemId(part.item)).ok_or_else(|| AppError::bad("This works on videos and pictures, not on graphics or groups"))?.to_path_buf();
        let source = self.source(part.item)?;
        let info = source.info();
        let video = info.video.as_ref().ok_or_else(|| AppError::bad("This file has no picture"))?;
        let (rate, first, count) = frames(info, video, part);
        let Some((first, count)) = maps::missing(&footage, kind, rate, first, count) else { return Ok(()) };
        if count as f64 > MOST_SECONDS * rate.max(1.0) {
            return Err(AppError::bad(format!("This part is longer than {} minutes. Cut the clip, and use it on the pieces you need.", MOST_SECONDS as u32 / 60)));
        }
        let eye = Eye::open(self, kind)?;
        let target = maps::file(&footage, kind).ok_or_else(|| AppError::internal("This file can't be read"))?;
        let size = eye.shape(video.width as usize, video.height as usize);
        // a map is much smaller than this, but never larger
        self.room_for(count * (size.0 * size.1) as u64 / 2, "what the model sees")?;
        let scale = (size.0.min(size.1) as f32 * 1.4 / video.width.min(video.height).max(1) as f32).min(1.0);
        let draw = |at: u64| {
            let seconds = if rate == 0.0 { 0.0 } else { (at as f64 + 0.5) / rate };
            render::render_item(&project, ItemId(part.item), Tick((seconds * TICKS_PER_SECOND) as i64), scale, &provider).map(|i| Picture::of(&i)).ok_or_else(|| AppError::bad("This file has no picture"))
        };
        let packed = self.look_through(&eye, kind, size, first, count, draw)?;
        maps::save(&target, size, rate, first, &packed)?;
        self.announce(json!({"type": "seen"}));
        Ok(())
    }

    /// One thread reads the frames in order, several look at them.
    fn look_through(&self, eye: &Eye, kind: Kind, size: (usize, usize), first: u64, count: u64, draw: impl Fn(u64) -> Result<Picture> + Send) -> Result<Vec<Vec<u8>>> {
        let threads = std::thread::available_parallelism().map_or(4, usize::from);
        // one thread for reading, and one for the rest of the computer
        let lookers = ((threads.saturating_sub(2)) / 3).clamp(1, 6).min(count as usize);
        let each = (threads.saturating_sub(2) / lookers).max(1);
        let what = if kind == Kind::People { "Finding the person" } else { "Measuring depth" };
        std::thread::scope(|scope| {
            let (give, take) = sync_channel::<(u64, Picture)>(lookers);
            let (tell, hear) = sync_channel::<Result<(u64, Seen)>>(lookers * 2);
            let take = Arc::new(Mutex::new(take));
            for _ in 0..lookers {
                let (take, tell) = (take.clone(), tell.clone());
                scope.spawn(move || {
                    let pool = Arc::new(ThreadPool::with_num_threads(each));
                    loop {
                        let next = take.lock().unwrap_or_else(PoisonError::into_inner).recv();
                        let Ok((at, picture)) = next else { return };
                        if tell.send(eye.see(&picture, &pool).map(|seen| (at, seen))).is_err() {
                            return;
                        }
                    }
                });
            }
            drop(take);
            scope.spawn(move || {
                for at in 0..count {
                    match draw(first + at) {
                        Ok(picture) if !stopped() => {
                            if give.send((at, picture)).is_err() {
                                return;
                            }
                        }
                        Ok(_) => return,
                        Err(e) => {
                            let _ = tell.send(Err(e));
                            return;
                        }
                    }
                }
            });
            let mut line = Line::new(kind, size, count);
            let working = self.working(what, true);
            for (done, seen) in hear.into_iter().enumerate() {
                let (at, seen) = seen?;
                line.add(at, seen)?;
                if done % 5 == 0 {
                    working.at(done as f64 / count as f64);
                }
            }
            if (line.packed.len() as u64) < count {
                return Err(AppError::stopped());
            }
            Ok(line.packed)
        })
    }

    /// How near the thing at this place is, 0 to 100.
    pub fn nearness_at(&self, item: u64, seconds: f64, [x, y]: [f64; 2]) -> Result<f64> {
        let (project, _) = self.snapshot();
        let plane = maps::footage(&project, ItemId(item)).and_then(|f| maps::plane(f, Kind::Depth, seconds)).ok_or_else(|| AppError::internal("The depth of this moment is not known"))?;
        let (cx, cy) = ((x.clamp(0.0, 1.0) * (plane.w - 1) as f64) as usize, (y.clamp(0.0, 1.0) * (plane.h - 1) as f64) as usize);
        let mut near: Vec<u8> = (cy.saturating_sub(4)..(cy + 5).min(plane.h)).flat_map(|y| (cx.saturating_sub(4)..(cx + 5).min(plane.w)).map(move |x| (x, y))).map(|(x, y)| plane.px[y * plane.w + x]).collect();
        near.sort_unstable();
        Ok(f64::from(near[near.len() / 2]) / 2.55)
    }

    /// The faces in a material at several moments.
    /// How near each place of one picture is, from 0 to 1. None without the model.
    pub fn nearness_in(&self, image: &Image) -> Result<Option<(usize, usize, Vec<f32>)>> {
        if !self.has_model(DEPTH) {
            return Ok(None);
        }
        let eye = Eye::open(self, Kind::Depth)?;
        let picture = Picture::of(image);
        let (w, h) = eye.shape(picture.w, picture.h);
        let seen = eye.see(&picture, &Arc::new(ThreadPool::with_num_threads(4)))?;
        Ok(Some((w, h, Scale::default().apply(&seen.map))))
    }

    /// Who is in one picture: its width, its height and how much of each pixel is a person. None
    /// without the model, or when nobody is there. In a group each person is small, and the model
    /// sees heads without bodies: so it looks again at everyone from close by.
    pub fn person_in(&self, image: &Image, faces: &[Face]) -> Result<Option<(usize, usize, Vec<f32>)>> {
        if !self.has_model(PERSON) {
            return Ok(None);
        }
        let eye = Eye::open(self, Kind::People)?;
        let picture = Picture::of(image);
        let (w, h) = eye.shape(picture.w, picture.h);
        let pool = Arc::new(ThreadPool::with_num_threads(4));
        let seen = eye.see(&picture, &pool)?;
        let mut map = agree(&seen.map, w, h, &[&seen.sure]);
        for [left, top, wide, high] in faces.iter().take(12).filter_map(|f| around(f, image.w, image.h)) {
            let mut part = Image::new(wide, high);
            for (y, row) in part.px.chunks_exact_mut(wide * 4).enumerate() {
                let from = ((top + y) * image.w + left) * 4;
                row.copy_from_slice(&image.px[from..from + wide * 4]);
            }
            let picture = Picture::of(&part);
            let (pw, ph) = eye.shape(picture.w, picture.h);
            let seen = eye.see(&picture, &pool)?;
            let close = agree(&seen.map, pw, ph, &[&seen.sure]);
            for (i, v) in map.iter_mut().enumerate() {
                let (x, y) = (((i % w) as f64 + 0.5) / w as f64 * image.w as f64 - left as f64, ((i / w) as f64 + 0.5) / h as f64 * image.h as f64 - top as f64);
                if x >= 0.0 && y >= 0.0 && x < wide as f64 && y < high as f64 {
                    let (x, y) = ((x / wide as f64 * pw as f64) as usize, (y / high as f64 * ph as f64) as usize);
                    *v = v.max(close[y.min(ph - 1) * pw + x.min(pw - 1)]);
                }
            }
        }
        let much = map.iter().sum::<f32>() / map.len().max(1) as f32;
        Ok((much > 0.02).then_some((w, h, map)))
    }

    pub fn faces_in(&self, item: u64, moments: &[f64]) -> Result<Vec<Vec<Face>>> {
        let (project, provider) = self.snapshot();
        let long = project.source_size(ItemId(item)).map_or(1920, |(w, h)| w.max(h)).max(1);
        let scale = (FIELD as f32 * 1.2 / long as f32).min(1.0);
        moments
            .iter()
            .map(|at| {
                let image = render::render_item(&project, ItemId(item), Tick((at.max(0.0) * TICKS_PER_SECOND) as i64), scale, &provider).ok_or_else(|| AppError::bad("This file has no picture"))?;
                faces(&image)
            })
            .collect()
    }
}

/// A face, as parts of the picture: its middle and its size.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Face {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub sure: f64,
}

/// The picture side that the face model takes.
const FIELD: usize = 640;

/// Every face in a picture, the largest first.
pub fn faces(image: &Image) -> Result<Vec<Face>> {
    static MODEL: OnceLock<Option<Runner>> = OnceLock::new();
    let model = MODEL.get_or_init(|| Runner::open(FACES.to_vec()).ok()).as_ref().ok_or_else(|| AppError::internal("The face model could not be opened"))?;
    let picture = Picture::of(image);
    let k = FIELD as f64 / picture.w.max(picture.h).max(1) as f64;
    let (w, h) = (((picture.w as f64 * k) as usize).max(1), ((picture.h as f64 * k) as usize).max(1));
    let small = picture.fitted(w, h, |v, _| v);
    // top left in a square, blue first
    let mut square = vec![0.0; FIELD * FIELD * 3];
    for c in 0..3 {
        for y in 0..h {
            let from = (2 - c) * w * h + y * w;
            square[c * FIELD * FIELD + y * FIELD..][..w].copy_from_slice(&small[from..from + w]);
        }
    }
    let found = model.see(square, FIELD, FIELD, &["cls_8", "cls_16", "cls_32", "obj_8", "obj_16", "obj_32", "bbox_8", "bbox_16", "bbox_32"], None)?;
    let found: Vec<Vec<f32>> = found.iter().map(|t| t.to_vec()).collect();
    let mut all = Vec::new();
    for (level, step) in [8usize, 16, 32].into_iter().enumerate() {
        let across = FIELD / step;
        for i in 0..across * across {
            let sure = (found[level][i].clamp(0.0, 1.0) * found[level + 3][i].clamp(0.0, 1.0)).sqrt();
            if sure < 0.7 {
                continue;
            }
            let b = &found[level + 6][i * 4..i * 4 + 4];
            let side = step as f32;
            let (x, y) = (((i % across) as f32 + b[0]) * side, ((i / across) as f32 + b[1]) * side);
            all.push(Face {
                x: f64::from(x) / w as f64,
                y: f64::from(y) / h as f64,
                width: f64::from(b[2].exp() * side) / w as f64,
                height: f64::from(b[3].exp() * side) / h as f64,
                sure: f64::from(sure),
            });
        }
    }
    all.sort_by(|a, b| b.sure.total_cmp(&a.sure));
    let mut kept: Vec<Face> = Vec::new();
    for face in all {
        if kept.iter().all(|k| overlap(k, &face) < 0.3) {
            kept.push(face);
        }
    }
    kept.sort_by(|a, b| (b.width * b.height).total_cmp(&(a.width * a.height)));
    Ok(kept)
}

/// The part of a picture to look at for one person: the face with its hair, shoulders and chest, as
/// left, top, width and height in pixels. None when that is nearly the whole picture anyway.
fn around(face: &Face, w: usize, h: usize) -> Option<[usize; 4]> {
    let (across, down) = (face.width * w as f64, face.height * h as f64);
    let (x, y) = (face.x * w as f64, face.y * h as f64);
    let (left, right) = ((x - across * 1.7).max(0.0), (x + across * 1.7).min(w as f64));
    let (top, bottom) = ((y - down * 1.2).max(0.0), (y + down * 2.2).min(h as f64));
    let (wide, high) = ((right - left) as usize, (bottom - top) as usize);
    (wide >= 24 && high >= 24 && wide * high * 10 < w * h * 6).then_some([left as usize, top as usize, wide, high])
}

fn overlap(a: &Face, b: &Face) -> f64 {
    let along = |a: f64, aw: f64, b: f64, bw: f64| ((a + aw / 2.0).min(b + bw / 2.0) - (a - aw / 2.0).max(b - bw / 2.0)).max(0.0);
    let both = along(a.x, a.width, b.x, b.width) * along(a.y, a.height, b.y, b.height);
    both / (a.width * a.height + b.width * b.height - both).max(1e-9)
}

pub fn model(kind: Kind) -> &'static About {
    match kind {
        Kind::People => PERSON,
        Kind::Depth => DEPTH,
    }
}

/// Where the maps are kept.
pub fn folder(data: &Path) -> PathBuf {
    data.join("maps")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_looks_closely_at_small_people_only() {
        let face = |x: f64, y: f64, size: f64| Face { x, y, width: size, height: size, sure: 1.0 };
        assert_eq!(around(&face(0.5, 0.4, 0.1), 1000, 1000), Some([330, 280, 340, 340]));
        // at the edge of the picture, only what is there
        let [left, top, wide, high] = around(&face(0.02, 0.97, 0.1), 1000, 1000).unwrap();
        assert!(left == 0 && left + wide <= 1000 && top + high <= 1000);
        assert_eq!(around(&face(0.5, 0.5, 0.5), 1000, 1000), None, "a portrait is close enough");
    }

    #[test]
    fn sizes_suit_the_models() {
        assert_eq!(shape(1920, 1080, 512, 32), (896, 512));
        assert_eq!(shape(1080, 1920, 512, 32), (512, 896));
        assert_eq!(shape(1920, 1080, 392, 14), (700, 392));
        assert_eq!(shape(5000, 10, 512, 32), (1536, 512), "a strange shape stays small enough");
    }

    #[test]
    fn a_smaller_picture_keeps_its_colours() {
        let px: Vec<f32> = (0..40 * 30).flat_map(|i| if i % 40 < 20 { [200.0, 0.0, 10.0] } else { [0.0, 100.0, 10.0] }).collect();
        let small = Picture { w: 40, h: 30, px }.fitted(4, 3, |v, _| v);
        assert_eq!((small[0].round(), small[3].round()), (200.0, 0.0));
        assert_eq!((small[12].round(), small[15].round()), (0.0, 100.0));
        assert!(small[24..].iter().all(|v| (v - 10.0).abs() < 0.01));
    }

    #[test]
    fn only_what_both_models_call_a_person_stays() {
        let (w, h) = (COARSE, COARSE);
        let left = |edge: usize| (0..w * h).map(|i| f32::from(u8::from(i % w < edge))).collect::<Vec<f32>>();
        let (map, sure, none) = (left(150), left(100), vec![0.0; w * h]);
        let kept = agree(&map, w, h, &[&sure, &none]);
        assert_eq!((kept[50], kept[140]), (1.0, 0.0));
        assert!(agree(&map, w, h, &[&none]).iter().all(|v| *v == 0.0));
    }

    #[test]
    fn a_spot_in_one_frame_goes_but_a_movement_stays() {
        let mut now = [0.0, 1.0, 0.5];
        steady(&[0.0, 0.0, 0.0], &mut now, &[0.0, 0.0, 1.0]);
        assert_eq!(now, [0.0, 0.0, 0.5]);
    }

    #[test]
    fn frames_come_out_in_order_whatever_order_they_went_in() {
        let mut line = Line::new(Kind::Depth, (10, 1), 6);
        let ramp = |k: f32| Seen { map: (0..10).map(|i| i as f32 + k).collect(), sure: Vec::new() };
        for at in [3, 0, 1, 5, 4, 2] {
            line.add(at, ramp(at as f32 * 0.001)).unwrap();
        }
        assert_eq!(line.packed.len(), 6);
        assert!(line.waiting.len() <= 3 && line.cleaned.len() <= 2, "nothing piles up");
    }

    #[test]
    fn nothing_is_a_face_in_an_empty_picture() {
        assert!(faces(&Image::filled(320, 180, [0.2, 0.2, 0.2, 1.0])).unwrap().is_empty());
    }
}
