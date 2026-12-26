//! The finished-file check: opens the exported file itself, not the timeline, and looks for faults.

use std::path::{Path, PathBuf};

use filmcraft_audio_dsp::loudness::LoudnessMeter;
use filmcraft_engine::project::ItemId;
use filmcraft_engine::render;
use filmcraft_engine::time::Tick;
use filmcraft_engine::{EngineError, Session};
use serde::Serialize;
use serde_json::{Value, json};

use crate::engine::{TICKS_PER_SECOND, decibels, round};
use crate::error::{AppError, Result};
use crate::inside::{self, Inside};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Level {
    Pass,
    Look,
    Fail,
}

pub struct Expected {
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub seconds: f64,
}

const RATE: u32 = 48_000;
const MOST_FRAMES: f64 = 400.0;

/// Whether a player could open this file at all.
pub fn opens(path: &Path) -> bool {
    let mut s = Session::default();
    let Ok(done) = s.execute("file.import", json!({"paths": [path.to_string_lossy()]})) else { return false };
    done["items"][0].as_u64().and_then(|item| s.source(ItemId(item))).is_some_and(|source| source.info().video.is_some())
}

pub fn run(path: &PathBuf, want: &Expected) -> Result<Value> {
    // A session of its own, so the open project is not touched.
    let mut s = Session::default();
    let done = s.execute("file.import", json!({"paths": [path.to_string_lossy()]}))?;
    let item = ItemId(done["items"][0].as_u64().ok_or_else(|| AppError::internal("The exported file can't be opened"))?);
    let source = s.source(item).ok_or_else(|| AppError::internal("The exported file can't be opened"))?;
    let info = source.info();
    let seconds = info.duration.0 as f64 / TICKS_PER_SECOND;
    let mut found = Vec::new();
    let mut add = |level: Level, about: &str, text: String, second: Option<f64>| found.push(json!({"level": level, "about": about, "text": text, "second": second}));

    match &info.video {
        Some(v) => {
            let same = v.width == want.width && v.height == want.height;
            add(if same { Level::Pass } else { Level::Fail }, "Size", format!("{} × {}", v.width, v.height), None);
            let fps = TICKS_PER_SECOND / v.frame_rate.tick_of(1).0.max(1) as f64;
            add(if (fps - want.fps).abs() < 0.05 { Level::Pass } else { Level::Fail }, "Frame rate", format!("{} frames a second", round(fps)), None);
        }
        None => add(Level::Fail, "Picture", "The file has no picture".into(), None),
    }
    let long = (seconds - want.seconds).abs() <= 0.25;
    add(if long { Level::Pass } else { Level::Fail }, "Length", format!("{} seconds, and the timeline is {}", round(seconds), round(want.seconds)), None);

    let provider = s.media.provider(s.project.clone(), s.services.clone());
    let step = (seconds / MOST_FRAMES).max(0.25);
    let (mut black, mut still) = (Runs::default(), Runs::default());
    let (mut last, mut at) = (Vec::new(), 0.0);
    while at < seconds {
        let time = Tick((at * TICKS_PER_SECOND) as i64);
        let frame = render::render_item(&s.project, item, time, 0.08, &provider).map(|f| f.over_black_rgba8()).unwrap_or_default();
        black.add(at, average(&frame) < 4.0);
        still.add(at, !last.is_empty() && change(&last, &frame) < 0.05);
        last = frame;
        at += step;
    }
    let black = black.longer_than(step.max(0.4), seconds);
    let still = still.longer_than(3.0, seconds);
    report(&mut add, "Black picture", "No black gaps", black, |a, b| format!("Black from {a} to {b} seconds"));
    report(&mut add, "Frozen picture", "Nothing stands still for long", still, |a, b| format!("Nothing moves from {a} to {b} seconds. Fine for a still image, a fault for video."));

    if source.audio_info().is_some() {
        let mut meter = LoudnessMeter::new(f64::from(RATE), 2);
        let mut phone = LoudnessMeter::new(f64::from(RATE), 2);
        let (mut peak, mut quiet, mut at) = (0f32, Runs::default(), 0i64);
        let total = (seconds * f64::from(RATE)) as i64;
        while at < total {
            let frames = (total - at).min(i64::from(RATE) / 2) as usize;
            let sound = source.audio(at, frames, RATE).map_err(EngineError::from)?;
            let left = sound.channels.first().map(Vec::as_slice).unwrap_or_default();
            let right = sound.channels.get(1).map_or(left, Vec::as_slice);
            meter.process(&[left, right]);
            let mixed: Vec<f32> = left.iter().zip(right).map(|(l, r)| (l + r) / 2.0).collect();
            phone.process(&[&mixed, &mixed]);
            let loudest = left.iter().chain(right).fold(0f32, |p, v| p.max(v.abs()));
            peak = peak.max(loudest);
            quiet.add(at as f64 / f64::from(RATE), loudest < 0.003);
            at += frames as i64;
        }
        let loudness = meter.integrated();
        let good = (-17.0..=-12.0).contains(&loudness);
        let text = if loudness.is_finite() { format!("{} LUFS. Social apps aim for about -14.", round(loudness)) } else { "The sound is silent".into() };
        add(if good { Level::Pass } else if loudness.is_finite() { Level::Look } else { Level::Fail }, "Loudness", text, None);
        let lost = loudness - phone.integrated();
        if loudness.is_finite() {
            // left and right that work against each other disappear on a phone's single speaker
            let text = if lost < 6.0 { "Left and right work together on one speaker".into() } else { "Much of the sound disappears on one speaker. Check the stereo clips.".to_string() };
            add(if lost < 6.0 { Level::Pass } else { Level::Look }, "Phone speaker", text, None);
        }
        let peak = decibels(f64::from(peak));
        add(if peak <= -0.5 { Level::Pass } else { Level::Look }, "Loudest moment", format!("{peak} dB. Close to 0 can crackle."), None);
        report(&mut add, "Missing sound", "No long silences", quiet.longer_than(2.0, seconds), |a, b| format!("Silent from {a} to {b} seconds"));
    } else {
        add(Level::Look, "Sound", "The file has no sound".into(), None);
    }

    if let Some(inside) = inside::read(path) {
        stored(&mut add, &inside);
    }

    let worst = if found.iter().any(|f| f["level"] == "fail") { Level::Fail } else if found.iter().any(|f| f["level"] == "look") { Level::Look } else { Level::Pass };
    Ok(json!({"result": worst, "pictureCheckedEvery": round(step), "findings": found}))
}

/// How the file is stored: what a delivery sheet asks for.
fn stored(add: &mut impl FnMut(Level, &str, String, Option<f64>), inside: &Inside) {
    if let Some(p) = &inside.picture {
        add(Level::Pass, "Picture data", format!("{}, {} megabits a second", p.codec, round(p.megabits)), None);
        let (level, text) = match p.tags {
            Some(([1, 1, 1], false)) => (Level::Pass, "BT.709 and limited range, right for the web".to_string()),
            Some((tags, full)) => (Level::Look, format!("Marked {}/{}/{}{}, not BT.709 (1/1/1) with limited range. Fine for HDR, otherwise players may show other colours.", tags[0], tags[1], tags[2], if full { " with full range" } else { "" })),
            None => (Level::Look, "The file doesn't name its colours, so players have to guess".to_string()),
        };
        add(level, "Colour marks", text, None);
        add(if p.full_every <= 5.05 { Level::Pass } else { Level::Look }, "Full pictures", format!("At least every {} seconds. Jumping in the video is quick up to about 5.", round(p.full_every)), None);
        if let Some(text) = p.uneven() {
            add(Level::Look, "Even speed", text, None);
        }
    }
    if let Some(s) = &inside.sound {
        let good = s.rate == f64::from(RATE) && s.channels == 2;
        add(if good { Level::Pass } else { Level::Look }, "Sound format", format!("{}, {} kHz, {}, {} kilobits a second", s.codec, round(s.rate / 1000.0), match s.channels { 1 => "mono".into(), 2 => "stereo".into(), n => format!("{n} channels") }, s.kilobits.round()), None);
    }
}

fn report(add: &mut impl FnMut(Level, &str, String, Option<f64>), about: &str, fine: &str, runs: Vec<(f64, f64)>, say: impl Fn(f64, f64) -> String) {
    if runs.is_empty() {
        add(Level::Pass, about, fine.into(), None);
    }
    for (from, to) in runs.into_iter().take(10) {
        add(Level::Look, about, say(round(from), round(to)), Some(round(from)));
    }
}

/// Stretches of time where something was true.
#[derive(Default)]
struct Runs {
    done: Vec<(f64, f64)>,
    open: Option<f64>,
}

impl Runs {
    fn add(&mut self, at: f64, is: bool) {
        match (is, self.open) {
            (true, None) => self.open = Some(at),
            (false, Some(from)) => {
                self.done.push((from, at));
                self.open = None;
            }
            _ => {}
        }
    }

    fn longer_than(mut self, shortest: f64, end: f64) -> Vec<(f64, f64)> {
        if let Some(from) = self.open {
            self.done.push((from, end));
        }
        self.done.retain(|(from, to)| to - from >= shortest);
        self.done
    }
}

fn average(rgba: &[u8]) -> f64 {
    let sum: u64 = rgba.chunks_exact(4).map(|p| u64::from(p[0]) + u64::from(p[1]) + u64::from(p[2])).sum();
    sum as f64 / (rgba.len() / 4 * 3).max(1) as f64
}

/// Average change per colour value between two pictures.
fn change(a: &[u8], b: &[u8]) -> f64 {
    if a.len() != b.len() {
        return f64::MAX;
    }
    a.iter().zip(b).map(|(x, y)| f64::from(x.abs_diff(*y))).sum::<f64>() / a.len().max(1) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_end_where_the_fault_ends() {
        let mut runs = Runs::default();
        for (i, is) in [false, true, true, false, true].into_iter().enumerate() {
            runs.add(i as f64, is);
        }
        assert_eq!(runs.longer_than(1.5, 5.0), [(1.0, 3.0)]);
    }

    #[test]
    fn a_fault_that_reaches_the_end_is_kept() {
        let mut runs = Runs::default();
        runs.add(2.0, true);
        assert_eq!(runs.longer_than(1.0, 6.0), [(2.0, 6.0)]);
    }
}
