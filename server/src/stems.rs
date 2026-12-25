//! Taking a song apart into drums, bass, voice and everything else, with HTDemucs on this computer.
//!
//! The model (Rouard and others, MIT) hears 7.8 seconds at a time, both as a wave and as a
//! spectrum, and answers in both. The two answers are added up.

use std::f32::consts::PI;
use std::path::PathBuf;
use std::sync::Arc;

use filmcraft_engine::project::{ClipId, ItemId};
use filmcraft_engine::{EngineError, Session};
use realfft::num_complex::Complex32;
use realfft::{ComplexToReal, RealFftPlanner, RealToComplex};
use rten_tensor::prelude::*;
use rten_tensor::{NdTensor, Tensor};
use serde_json::{Value, json};

use crate::engine::{Engine, TICKS_PER_SECOND, WavFile};
use crate::error::{AppError, Result};
use crate::materials::Kind;
use crate::models::{MUSIC, Runner};
use crate::notes::Source;
use crate::recipes::{Step, clips, refuse};
use crate::seeing::{self, STOPPED};

const RATE: u32 = 44_100;
/// What the model hears in one go, and how far on the next piece begins.
const PIECE: usize = 343_980;
const STRIDE: usize = PIECE / 4 * 3;
const WINDOW: usize = 4096;
const HOP: usize = 1024;
const BINS: usize = WINDOW / 2;
const STEPS: usize = 336;
/// The sound is mirrored this far beyond both ends, so the first window is full.
const BEFORE: usize = HOP / 2 * 3;
const PADDED: usize = STEPS * HOP + 2 * BEFORE;
/// The longest song, in seconds.
const LONGEST: f64 = 1200.0;
/// A part that never gets louder than this isn't in the song: -46 dB.
const SILENT: f32 = 0.005;

/// In the order of the model's answer.
pub const PARTS: [&str; 4] = ["drums", "bass", "melody", "vocals"];

type Stereo = [Vec<f32>; 2];

pub struct Splitter {
    model: Runner,
    window: Vec<f32>,
    forward: Arc<dyn RealToComplex<f32>>,
    back: Arc<dyn ComplexToReal<f32>>,
}

impl Splitter {
    pub fn open(model: Vec<u8>) -> Result<Self> {
        let mut planner = RealFftPlanner::new();
        Ok(Self {
            model: Runner::open(model)?,
            window: (0..WINDOW).map(|i| 0.5 - 0.5 * (2.0 * PI * i as f32 / WINDOW as f32).cos()).collect(),
            forward: planner.plan_fft_forward(WINDOW),
            back: planner.plan_fft_inverse(WINDOW),
        })
    }

    /// A whole song, piece by piece: `read(from, samples)` gives it, with silence beyond its ends,
    /// and `write` gets the four parts back in order.
    pub fn split(&self, total: usize, read: impl Fn(i64, usize) -> Result<Stereo>, mut write: impl FnMut(&[Stereo; 4]) -> Result<()>) -> Result<()> {
        // the model wants every song at the same level
        let (mut sum, mut squares) = (0f64, 0f64);
        for at in (0..total).step_by(PIECE) {
            let [left, right] = read(at as i64, PIECE.min(total - at))?;
            for (l, r) in left.iter().zip(&right) {
                let v = f64::from(l + r) / 2.0;
                sum += v;
                squares += v * v;
            }
        }
        let mean = sum / total.max(1) as f64;
        let level = (squares / total.max(1) as f64 - mean * mean).max(0.0).sqrt() as f32;
        if level < 1e-5 {
            return Err(AppError::bad("This sound is silent"));
        }
        let mean = mean as f32;
        // pieces overlap, and count most in their middle
        let weight = |i: usize| (i.min(PIECE - 1 - i) + 1) as f32 / (PIECE / 2) as f32;
        let mut parts: [Stereo; 4] = std::array::from_fn(|_| [vec![0.0; PIECE], vec![0.0; PIECE]]);
        let mut weights = vec![0.0; PIECE];
        let mut at = 0;
        loop {
            let count = PIECE.min(total - at);
            // a short piece sits in the middle, with what came before it in front
            let side = (PIECE - count) / 2;
            let mut sound = read(at as i64 - side as i64, PIECE)?;
            sound.iter_mut().flatten().for_each(|v| *v = (*v - mean) / level);
            let found = self.piece(&sound)?;
            for i in 0..count {
                let k = weight(i);
                weights[i] += k;
                for (part, found) in parts.iter_mut().zip(&found) {
                    for (out, v) in part.iter_mut().zip(found) {
                        out[i] += v[side + i] * k * level;
                    }
                }
            }
            let last = at + count == total;
            let ready = if last { count } else { STRIDE };
            let done: [Stereo; 4] = std::array::from_fn(|p| std::array::from_fn(|c| parts[p][c][..ready].iter().zip(&weights).map(|(v, k)| v / k).collect()));
            write(&done)?;
            if last {
                return Ok(());
            }
            for all in parts.iter_mut().flatten().chain([&mut weights]) {
                all.copy_within(ready.., 0);
                all[PIECE - ready..].fill(0.0);
            }
            at += ready;
        }
    }

    /// The four parts of one piece.
    fn piece(&self, sound: &Stereo) -> Result<[Stereo; 4]> {
        let spectrum: Vec<f32> = sound.iter().map(|side| self.spectrum(side)).collect::<Result<Vec<_>>>()?.concat();
        let wave: Tensor<f32> = NdTensor::from_data([1, 2, PIECE], sound.concat()).into_dyn();
        let spectrum: Tensor<f32> = NdTensor::from_data([1, 4, BINS, STEPS], spectrum).into_dyn();
        let mut found = self.model.run(&[("mix", &wave), ("mag", &spectrum)], &["freq", "time"], None)?;
        let (waves, spectra) = (found.pop().map(|t| t.to_vec()).unwrap_or_default(), found.pop().map(|t| t.to_vec()).unwrap_or_default());
        const SIDE: usize = 2 * BINS * STEPS;
        if waves.len() != 8 * PIECE || spectra.len() != 8 * SIDE {
            return Err(AppError::internal("The music model gave an answer of the wrong size"));
        }
        let mut parts: [Stereo; 4] = Default::default();
        for (i, out) in parts.iter_mut().flatten().enumerate() {
            *out = self.wave(&spectra[i * SIDE..(i + 1) * SIDE])?;
            for (a, b) in out.iter_mut().zip(&waves[i * PIECE..]) {
                *a += b;
            }
        }
        Ok(parts)
    }

    /// One side as a spectrum: all real parts, then all imaginary ones, each bin by bin.
    fn spectrum(&self, sound: &[f32]) -> Result<Vec<f32>> {
        let n = sound.len() as i64;
        let mirrored = |i: i64| {
            let i = i - BEFORE as i64;
            sound[(if i < 0 { -i } else if i >= n { 2 * (n - 1) - i } else { i }) as usize]
        };
        let padded: Vec<f32> = (0..PADDED as i64).map(mirrored).collect();
        let (mut out, mut scratch) = (vec![0.0; 2 * BINS * STEPS], self.forward.make_scratch_vec());
        let mut bins = self.forward.make_output_vec();
        for step in 0..STEPS {
            let mut part: Vec<f32> = padded[step * HOP..][..WINDOW].iter().zip(&self.window).map(|(s, w)| s * w).collect();
            self.forward.process_with_scratch(&mut part, &mut bins, &mut scratch).map_err(AppError::internal)?;
            for (bin, c) in bins[..BINS].iter().enumerate() {
                out[bin * STEPS + step] = c.re / (WINDOW as f32).sqrt();
                out[(BINS + bin) * STEPS + step] = c.im / (WINDOW as f32).sqrt();
            }
        }
        Ok(out)
    }

    /// The way back.
    fn wave(&self, spectrum: &[f32]) -> Result<Vec<f32>> {
        // four windows cover every sample, and the squares of their weights add up to this
        const COVER: f32 = 1.5;
        let mut out = vec![0.0; PADDED];
        let (mut part, mut scratch) = (vec![0.0; WINDOW], self.back.make_scratch_vec());
        for step in 0..STEPS {
            let mut bins: Vec<Complex32> = (0..BINS).map(|bin| Complex32::new(spectrum[bin * STEPS + step], spectrum[(BINS + bin) * STEPS + step])).collect();
            bins.push(Complex32::ZERO);
            bins[0].im = 0.0;
            self.back.process_with_scratch(&mut bins, &mut part, &mut scratch).map_err(AppError::internal)?;
            for ((o, v), w) in out[step * HOP..].iter_mut().zip(&part).zip(&self.window) {
                *o += v * w / ((WINDOW as f32).sqrt() * COVER);
            }
        }
        out.truncate(BEFORE + PIECE);
        out.drain(..BEFORE);
        Ok(out)
    }
}

/// The parts of one song.
#[derive(Clone, Debug, Default)]
pub struct Split {
    /// The sound clips that play it.
    clips: Vec<u64>,
    /// Each part and its new material.
    parts: Vec<(&'static str, u64)>,
    silent: Vec<&'static str>,
}

impl Engine {
    /// Take the song behind these clips apart.
    pub async fn split_music(self: &Arc<Self>, ids: Vec<u64>, version: &mut Option<String>) -> Result<Split> {
        let model = self.model_files(MUSIC)?.remove(0);
        let project = self.snapshot().0;
        let sounds = crate::scene::sound_clips(&project, &ids);
        let item = sounds.first().ok_or_else(|| AppError::bad("Choose a clip with music on an audio track"))?.1;
        if sounds.iter().any(|(_, i)| *i != item) {
            return Err(AppError::bad("Choose clips of one song at a time"));
        }
        let name = project.item(ItemId(item)).map(|i| i.name.clone()).unwrap_or_default();
        let stem = name.rsplit_once('.').map_or(name.as_str(), |(stem, _)| stem);
        let mut files = Vec::new();
        for part in PARTS {
            let path = self.material_path(Kind::Music, &format!("{stem}, {part}.wav"))?;
            // so that the next name is free as well
            std::fs::File::create(&path)?;
            files.push(path);
        }
        let _turn = seeing::turn().await;
        let (engine, to) = (self.clone(), files.clone());
        let done = tokio::task::spawn_blocking(move || engine.split_file(item, &model, &to)).await.map_err(AppError::internal)?;
        let loud = match done {
            Ok(loud) => loud,
            Err(e) => {
                files.iter().for_each(|f| drop(std::fs::remove_file(f)));
                return Err(e);
            }
        };
        let was = self.notes().await?.sources.remove(&item).unwrap_or_default();
        let mut split = Split { clips: sounds.into_iter().map(|(clip, _)| clip).collect(), ..Split::default() };
        let mut failed = None;
        for ((part, path), peak) in PARTS.into_iter().zip(files).zip(loud) {
            if peak < SILENT {
                let _ = std::fs::remove_file(path);
                split.silent.push(part);
                continue;
            }
            let origin = if was.origin.is_empty() { name.clone() } else { was.origin.clone() };
            let source = Source { origin: format!("{origin}, only the {part}, taken apart with HTDemucs"), licence: was.licence.clone(), made_with_ai: was.made_with_ai };
            if failed.is_some() {
                let _ = std::fs::remove_file(path);
                continue;
            }
            match self.add_made(path, Kind::Music, source, version).await {
                Ok(added) => split.parts.push((part, added)),
                Err(e) => failed = Some(e),
            }
        }
        failed.map_or(Ok(split), Err)
    }

    /// Write the four parts, and say how loud each one gets.
    fn split_file(&self, item: u64, model: &PathBuf, to: &[PathBuf]) -> Result<Vec<f32>> {
        let source = self.source(item)?;
        if source.audio_info().is_none() {
            return Err(AppError::bad("This file has no sound"));
        }
        let seconds = source.info().duration.0 as f64 / TICKS_PER_SECOND;
        if seconds > LONGEST {
            return Err(AppError::bad(format!("Songs longer than {} minutes can't be taken apart in one go", LONGEST as u32 / 60)));
        }
        let total = (seconds * f64::from(RATE)).round() as usize;
        self.room_for(total as u64 * 16, "the four parts of the song")?;
        let splitter = Splitter::open(std::fs::read(model)?)?;
        let mut out = to.iter().map(|path| WavFile::create(path, RATE)).collect::<Result<Vec<_>>>()?;
        let mut loud = vec![0f32; PARTS.len()];
        let mut done = 0;
        let working = self.working("Taking the music apart", true);
        let read = |from: i64, count: usize| -> Result<Stereo> {
            let (first, last) = (from.max(0), (from + count as i64).min(total as i64));
            let sound = source.audio(first, (last - first).max(0) as usize, RATE).map_err(EngineError::from)?;
            Ok(std::array::from_fn(|side| {
                let from_file = sound.channels.get(side).or_else(|| sound.channels.first());
                let mut all = vec![0.0; (first - from) as usize];
                all.extend(from_file.into_iter().flatten().copied().take((last - first).max(0) as usize));
                all.resize(count, 0.0);
                all
            }))
        };
        splitter.split(total, read, |parts| {
            if seeing::stopped() {
                return Err(AppError::bad(STOPPED));
            }
            for ((file, part), loud) in out.iter_mut().zip(parts).zip(&mut loud) {
                *loud = part.iter().flatten().fold(*loud, |most, v| most.max(v.abs()));
                file.add(part)?;
            }
            done += parts[0][0].len();
            working.at(done as f64 / total.max(1) as f64);
            Ok(())
        })?;
        out.into_iter().try_for_each(WavFile::finish)?;
        Ok(loud)
    }
}

/// Each part takes a track of its own, exactly where the song was. The song itself is switched off.
pub fn lay_out(s: &mut Session, split: &Split) -> Step<Value> {
    let mut made = Vec::new();
    for (part, item) in &split.parts {
        let mut track = String::from("new");
        let mut copies = Vec::new();
        for clip in &split.clips {
            let start = clips(s, "audio")?.into_iter().find(|c| c.id == *clip).ok_or_else(|| refuse("The song is no longer on the timeline"))?.start;
            let copied = s.execute("timeline.move", json!({"moves": [{"clip": clip, "track": track, "time": start}], "copy": true, "linked": false}))?;
            let copy = copied["copied"][0].as_u64().ok_or_else(|| refuse("The song could not be copied"))?;
            let on = clips(s, "audio")?.into_iter().find(|c| c.id == copy).ok_or_else(|| refuse("The song could not be copied"))?.track;
            track = format!("A{}", on + 1);
            copies.push(copy);
        }
        s.execute("clip.replaceFromBin", json!({"clips": copies, "item": item, "keepSourceIn": true}))?;
        made.push(json!({"part": part, "track": track, "clips": copies, "item": item}));
    }
    s.edit("Switch the whole song off", |project, state| {
        let sequence = state.active_sequence.and_then(|q| project.sequence_mut(q)).ok_or(EngineError::NoSequence)?;
        for clip in sequence.audio_tracks.iter_mut().flat_map(|t| &mut t.items).filter(|c| split.clips.iter().any(|id| c.id == ClipId(*id))) {
            clip.enabled = false;
        }
        Ok(())
    })?;
    Ok(json!({"parts": made, "silent": split.silent, "next": "The whole song is switched off. Change the volume of each part on its own track."}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_part_gets_a_track_and_the_song_is_switched_off() {
        let dir = std::env::temp_dir().join(format!("vframes-stems-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut s = Session::default();
        s.execute("file.newSequence", json!({"name": "Test", "width": 640, "height": 360, "fps": 25})).unwrap();
        let mut sound = |name: &str| {
            let path = dir.join(format!("{name}.wav"));
            let mut file = WavFile::create(&path, RATE).unwrap();
            file.add(&[vec![0.1; 88_200], vec![0.1; 88_200]]).unwrap();
            file.finish().unwrap();
            crate::materials::import(&mut s, &path, Kind::Music).unwrap()["item"].as_u64().unwrap()
        };
        let (song, drums, voice) = (sound("song"), sound("drums"), sound("voice"));
        let second = TICKS_PER_SECOND as i64;
        // the song was cut in two, with a gap
        let own: Vec<u64> = [(0, 0), (2 * second, second)]
            .iter()
            .map(|(at, from)| s.execute("timeline.place", json!({"item": song, "track": "A1", "time": at, "sourceIn": from, "duration": second})).unwrap()["clips"][0].as_u64().unwrap())
            .collect();
        let done = lay_out(&mut s, &Split { clips: own.clone(), parts: vec![("drums", drums), ("voice", voice)], silent: vec!["bass"] }).unwrap();
        assert_eq!((done["parts"].as_array().unwrap().len(), done["silent"][0].as_str()), (2, Some("bass")));
        let q = s.active_sequence().unwrap();
        assert!(q.audio_tracks.iter().flat_map(|t| &t.items).filter(|c| own.contains(&c.id.0)).all(|c| !c.enabled));
        for item in [drums, voice] {
            let track = q.audio_tracks.iter().find(|t| t.items.iter().any(|c| c.item.0 == item)).unwrap();
            assert!(track.items.iter().all(|c| c.item.0 == item && c.enabled));
            assert_eq!(track.items.iter().map(|c| (c.start.0, c.source_in.0)).collect::<Vec<_>>(), [(0, 0), (2 * second, second)]);
        }
    }
}
