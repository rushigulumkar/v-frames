//! Small sound effects, worked out from scratch: nobody else's recording is in them, so anyone may
//! use them anywhere. The same sound is the same file on every computer.

use std::f32::consts::TAU;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use filmcraft_engine::Session;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::engine::{Engine, TICKS_PER_SECOND, wav};
use crate::error::Result;
use crate::materials::{self, Kind};
use crate::notes::Source;
use crate::recipes::{Step, clips, refuse};

const RATE: u32 = 48_000;
/// Every effect is this loud at its loudest, which is -6 dB.
const PEAK: f32 = 0.5;
const MOST: usize = 60;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Sound {
    /// Air moving past, for a movement or a transition.
    Whoosh,
    /// A small round sound, for something small that appears.
    Pop,
    /// Short and dry, for a button or a list.
    Click,
    /// Low and heavy, for the one big moment.
    Hit,
    /// Two seconds of growing tension that end on the moment.
    Riser,
    /// A small bell, for a result or a correct answer.
    Ding,
}

impl Sound {
    #[cfg(test)]
    const ALL: [Self; 6] = [Self::Whoosh, Self::Pop, Self::Click, Self::Hit, Self::Riser, Self::Ding];

    fn name(self) -> &'static str {
        match self {
            Self::Whoosh => "Whoosh",
            Self::Pop => "Pop",
            Self::Click => "Click",
            Self::Hit => "Hit",
            Self::Riser => "Riser",
            Self::Ding => "Ding",
        }
    }

    /// The samples, and the second in them that belongs on the moment.
    fn make(self) -> (Vec<f32>, f64) {
        let mut noise = Noise(0x9E37_79B9);
        let mut band = Band::default();
        let seconds = match self {
            Self::Whoosh => 0.8,
            Self::Pop => 0.16,
            Self::Click => 0.06,
            Self::Hit => 1.4,
            Self::Riser => 2.0,
            Self::Ding => 1.6,
        };
        let mut turn = [0.0f32; 5];
        let mut tone = |i: usize, hertz: f32| {
            turn[i] = (turn[i] + hertz / RATE as f32).fract();
            (turn[i] * TAU).sin()
        };
        let mut samples: Vec<f32> = (0..(seconds * RATE as f32) as usize)
            .map(|i| {
                let t = i as f32 / RATE as f32;
                let part = t / seconds;
                match self {
                    Self::Whoosh => {
                        let near = (-((part - 0.55) / 0.17).powi(2)).exp();
                        band.pass(noise.next(), 350.0 + 2600.0 * near, 0.55) * near
                    }
                    Self::Pop => tone(0, 340.0 + 900.0 * (-t * 60.0).exp()) * (-t * 38.0).exp() * (t * 900.0).min(1.0),
                    Self::Click => (band.pass(noise.next(), 3200.0, 0.4) * 1.6 + tone(0, 1900.0) * 0.5) * (-t * 170.0).exp(),
                    Self::Hit => {
                        let low = tone(0, 44.0 + 95.0 * (-t * 22.0).exp()) * (-t * 3.4).exp();
                        // phones can't play the low part, so there is a middle too
                        let middle = tone(1, 170.0 + 120.0 * (-t * 30.0).exp()) * (-t * 9.0).exp() * 0.45;
                        (low + middle + band.pass(noise.next(), 1500.0, 0.8) * (-t * 26.0).exp() * 0.8) * (t * 700.0).min(1.0)
                    }
                    Self::Riser => {
                        let grown = part * part;
                        (band.pass(noise.next(), 300.0 + 5200.0 * grown, 0.35) + tone(0, 180.0 + 540.0 * grown) * 0.22) * (0.04 + 0.96 * grown * part)
                    }
                    Self::Ding => {
                        // the overtones of a small bell bar
                        let parts = [(1.0, 1.0, 3.2), (2.76, 0.45, 5.5), (5.4, 0.22, 9.0), (8.93, 0.08, 14.0)];
                        parts.iter().enumerate().map(|(n, (over, loud, fade))| tone(n, 1174.7 * over) * loud * (-t * fade).exp()).sum::<f32>() * (t * 1500.0).min(1.0)
                    }
                }
            })
            .collect();
        // the last few milliseconds fade out, so that no end clicks
        let fade = RATE as usize / 200;
        let count = samples.len();
        for (left, sample) in samples[count - fade..].iter_mut().rev().enumerate() {
            *sample *= left as f32 / fade as f32;
        }
        let loudest = samples.iter().fold(0.0f32, |most, s| most.max(s.abs())).max(f32::MIN_POSITIVE);
        samples.iter_mut().for_each(|s| *s *= PEAK / loudest);
        let moment = match self {
            Self::Whoosh => f64::from(seconds) * 0.55,
            Self::Riser => f64::from(seconds) - 0.01,
            _ => 0.0,
        };
        (samples, moment)
    }
}

/// The same noise every time.
struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
}

/// Lets only the pitches around one through.
#[derive(Default)]
struct Band {
    low: f32,
    middle: f32,
}

impl Band {
    fn pass(&mut self, sample: f32, hertz: f32, width: f32) -> f32 {
        let step = 2.0 * (std::f32::consts::PI * hertz / RATE as f32).sin();
        self.low += step * self.middle;
        let high = sample - self.low - width * self.middle;
        self.middle += step * high;
        self.middle
    }
}

/// One effect at several moments of the video.
#[derive(Clone, Debug, Deserialize)]
pub struct Effects {
    pub sound: Sound,
    /// The seconds in the video where something happens. The sound is moved so that it lands there.
    pub at: Vec<f64>,
    /// In dB, on top of the sound's own level.
    #[serde(default = "quiet")]
    pub level: f64,
    /// Made by the server.
    #[serde(skip)]
    pub file: Option<PathBuf>,
}

fn quiet() -> f64 {
    -8.0
}

/// The first audio track from A4 down that is free from `start` on. It is added if there is none.
pub fn free_track(s: &mut Session, start: i64, length: i64) -> Step<String> {
    let busy: Vec<usize> = clips(s, "audio")?.iter().filter(|c| c.start < start + length && start < c.start + c.length).map(|c| c.track).collect();
    let track = (3..).find(|t| !busy.contains(t)).unwrap_or(3);
    let there = s.active_sequence().map_or(0, |q| q.audio_tracks.len());
    if track >= there {
        s.execute("sequence.addTracks", json!({"video": 0, "audio": track + 1 - there}))?;
    }
    Ok(format!("A{}", track + 1))
}

impl Effects {
    /// Put the sounds on the first audio track from A4 down that is free there.
    pub fn add(&self, s: &mut Session) -> Step<Value> {
        let file = self.file.as_deref().ok_or_else(|| refuse("The sound could not be made"))?;
        if self.at.is_empty() || self.at.len() > MOST || self.at.iter().any(|t| !t.is_finite() || *t < 0.0) {
            return Err(refuse("Give 1 to 60 moments in seconds"));
        }
        if !(-40.0..=6.0).contains(&self.level) {
            return Err(refuse("The level must be from -40 to 6 dB"));
        }
        let item = self.item(s, file)?;
        let (samples, moment) = self.sound.make();
        let length = (samples.len() as f64 / f64::from(RATE) * TICKS_PER_SECOND) as i64;
        let mut placed = Vec::new();
        for second in &self.at {
            let start = (((second - moment) * TICKS_PER_SECOND) as i64).max(0);
            let start = s.sequence_rate().snap_nearest(filmcraft_engine::time::Tick(start)).0;
            let track = free_track(s, start, length)?;
            let done = s.execute("timeline.place", json!({"item": item, "track": track, "time": start}))?;
            placed.extend(done["clips"].as_array().cloned().unwrap_or_default());
        }
        s.execute("clip.audioGain", json!({"clips": placed, "mode": "set", "db": self.level}))?;
        Ok(json!({"clips": placed, "item": item}))
    }

    /// The material, which is added the first time a project uses this sound.
    fn item(&self, s: &mut Session, file: &Path) -> Step<u64> {
        let name = file.file_name().unwrap_or_default().to_string_lossy().to_string();
        let known = materials::items_of(s, Kind::Sound).into_iter().find(|id| s.project.item(filmcraft_engine::project::ItemId(*id)).is_some_and(|i| i.name == name));
        if let Some(known) = known {
            return Ok(known);
        }
        let added = materials::import(s, file, Kind::Sound).map_err(|e| refuse(&e.message))?;
        added["item"].as_u64().ok_or_else(|| refuse("The sound could not be added"))
    }
}

impl Engine {
    /// The file of one effect. It is written once and shared by all projects.
    pub fn sound_file(&self, sound: Sound) -> Result<PathBuf> {
        let folder = self.folders.media.join(Kind::Sound.folder());
        std::fs::create_dir_all(&folder)?;
        let file = folder.join(format!("v-frames {}.wav", sound.name()));
        let bytes = wav(RATE, &[sound.make().0]);
        if std::fs::metadata(&file).map_or(true, |m| m.len() != bytes.len() as u64) {
            crate::files::replace(&file, &bytes)?;
        }
        Ok(file)
    }

    /// Note where the sound came from, so that the check before an export doesn't ask.
    pub async fn note_sound(self: &Arc<Self>, item: u64) -> Result<()> {
        let source = Source { origin: "Made by v-frames".into(), licence: "Free to use anywhere".into(), made_with_ai: false };
        let noted = self.change_notes(move |n| {
            n.sources.entry(item).or_insert(source);
            Ok(())
        });
        noted.await.map(drop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_is_clean() {
        for sound in Sound::ALL {
            let (samples, moment) = sound.make();
            let loudest = samples.iter().enumerate().max_by(|a, b| a.1.abs().total_cmp(&b.1.abs())).unwrap();
            assert!(samples.iter().all(|s| s.is_finite()) && (loudest.1.abs() - PEAK).abs() < 1e-3, "{sound:?}");
            assert!(samples[0].abs() < 0.2 && samples.last().unwrap().abs() < 1e-3, "{sound:?} clicks");
            let peak = loudest.0 as f64 / f64::from(RATE);
            assert!((peak - moment).abs() < 0.12, "{sound:?} is loudest at {peak}, not at {moment}");
            assert_eq!(samples, sound.make().0);
        }
    }

    #[test]
    fn sounds_land_on_their_moments() {
        let mut s = Session::default();
        s.execute("file.newSequence", json!({"name": "Test", "width": 1080, "height": 1920, "fps": 30})).unwrap();
        s.execute("graphics.newText", json!({"text": "Hi", "seconds": 9, "newClip": true})).unwrap();
        let file = std::env::temp_dir().join(format!("vframes-sound-{}.wav", std::process::id()));
        std::fs::write(&file, wav(RATE, &[Sound::Whoosh.make().0])).unwrap();
        let effects = |at: &[f64]| Effects { sound: Sound::Whoosh, at: at.to_vec(), level: -8.0, file: Some(file.clone()) };
        let done = crate::recipes::run(&mut s, None, crate::recipes::Recipe::SoundEffect(effects(&[2.0, 2.3, 5.0]))).unwrap();
        assert_eq!(done["added"].as_array().unwrap().len(), 3);
        let placed = clips(&mut s, "audio").unwrap();
        // the second one overlaps the first, so it has a track of its own
        let mut tracks: Vec<usize> = placed.iter().map(|c| c.track).collect();
        tracks.sort_unstable();
        assert_eq!(tracks, [3, 3, 4]);
        let mut starts: Vec<f64> = placed.iter().map(|c| (c.start as f64 / TICKS_PER_SECOND * 100.0).round() / 100.0).collect();
        starts.sort_by(f64::total_cmp);
        assert_eq!(starts, [1.57, 1.87, 4.57]);
        crate::recipes::run(&mut s, None, crate::recipes::Recipe::SoundEffect(effects(&[7.0]))).unwrap();
        assert_eq!(materials::items_of(&s, Kind::Sound).len(), 1, "the sound is added once");
        // an own sound also stays on its moment, on a track that is free there
        let item = materials::items_of(&s, Kind::Sound)[0];
        let place = crate::recipes::Recipe::Place { item, onto: None, time: Some((5.0 * TICKS_PER_SECOND) as i64), exact: false };
        let done = crate::recipes::run(&mut s, None, place).unwrap();
        assert_eq!((done["results"]["track"].as_str(), done["results"]["time"].as_f64()), (Some("A5"), Some(5.0 * TICKS_PER_SECOND)), "{done}");
        assert!(effects(&[]).add(&mut s).is_err() && effects(&[-1.0]).add(&mut s).is_err());
        std::fs::remove_file(file).unwrap();
    }

    #[test]
    fn a_repeated_sound_keeps_its_level_and_blends() {
        use crate::recipes::{Recipe, run};
        let mut s = Session::default();
        s.execute("file.newSequence", json!({"name": "Test", "width": 1080, "height": 1920, "fps": 30})).unwrap();
        s.execute("graphics.newText", json!({"text": "Hi", "seconds": 9, "newClip": true})).unwrap();
        let file = std::env::temp_dir().join(format!("vframes-repeat-{}.wav", std::process::id()));
        std::fs::write(&file, wav(RATE, &[vec![0.1; RATE as usize * 4]])).unwrap();
        let item = s.execute("file.import", json!({"paths": [file.to_string_lossy()]})).unwrap()["items"][0].as_u64().unwrap();
        s.execute("timeline.place", json!({"item": item, "track": "A1", "time": 0})).unwrap();
        let first = clips(&mut s, "audio").unwrap()[0].id;
        s.execute("clip.audioGain", json!({"clips": [first], "mode": "set", "db": -20})).unwrap();
        run(&mut s, None, Recipe::LoopSound { clip: first }).unwrap();
        let all = s.execute("sequence.inspect", json!({})).unwrap();
        let mut placed: Vec<(f64, f64, f64)> = Vec::new();
        for clip in all["audio"].as_array().unwrap().iter().flat_map(|t| t["items"].as_array().unwrap()) {
            let seconds = |key: &str| clip[key].as_f64().unwrap() / TICKS_PER_SECOND;
            placed.push((seconds("start"), seconds("end"), clip["gainDb"].as_f64().unwrap()));
        }
        placed.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert_eq!(placed, [(0.0, 4.0, -20.0), (3.5, 7.5, -20.0), (7.0, 9.0, -20.0)]);
        let fades = all["audio"].as_array().unwrap().iter().map(|t| t["transitions"].as_array().map_or(0, Vec::len)).sum::<usize>();
        assert_eq!(fades, 6, "each end of each piece fades");
        assert!(run(&mut s, None, Recipe::LoopSound { clip: first }).is_err(), "it is not repeated on top of its own copies");
        std::fs::remove_file(file).unwrap();
    }

    #[test]
    fn touching_pieces_get_the_shortest_fade() {
        use crate::recipes::{Recipe, run};
        let mut s = Session::default();
        s.execute("file.newSequence", json!({"name": "Test", "width": 1080, "height": 1920, "fps": 30})).unwrap();
        let file = std::env::temp_dir().join(format!("vframes-cuts-{}.wav", std::process::id()));
        std::fs::write(&file, wav(RATE, &[vec![0.1; RATE as usize * 9]])).unwrap();
        let item = s.execute("file.import", json!({"paths": [file.to_string_lossy()]})).unwrap()["items"][0].as_u64().unwrap();
        let second = TICKS_PER_SECOND as i64;
        for (at, from) in [(0, 1), (2, 5)] {
            s.execute("timeline.place", json!({"item": item, "track": "A1", "time": at * second, "sourceIn": from * second, "duration": 2 * second})).unwrap();
        }
        run(&mut s, None, Recipe::SmoothSoundCuts).unwrap();
        let all = s.execute("sequence.inspect", json!({})).unwrap();
        let frames: Vec<i64> = all["audio"][0]["transitions"].as_array().unwrap().iter().map(|t| t["duration"].as_i64().unwrap() * 30 / second).collect();
        assert_eq!(frames, [3, 1, 3]);
        std::fs::remove_file(file).unwrap();
    }
}
