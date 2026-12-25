//! Whether movement is smooth: pictures that repeat inside a file, and clips that have fewer
//! pictures a second than the video.

use std::collections::BTreeMap;
use std::sync::Arc;

use filmcraft_engine::project::{ItemId, ItemKind, Project, TimeInterpolation};
use filmcraft_engine::render;
use filmcraft_engine::time::Tick;
use filmcraft_media::MediaKind;
use serde_json::{Value, json};

use crate::engine::{Engine, TICKS_PER_SECOND, round};
use crate::error::Result;

/// From this share of repeated pictures, people see that something stutters.
pub const SEEN: f64 = 0.08;

impl Engine {
    /// The share of pictures that only repeat the one before, or None where too little moves to
    /// tell. Three short parts of the file are looked at once, and the answer is kept.
    pub async fn repeats(self: &Arc<Self>, item: u64) -> Result<Option<f64>> {
        if let Some(known) = self.notes().await?.repeats.get(&item) {
            return Ok(*known);
        }
        let found = self
            .apart(move |engine| {
                const PART: f64 = 2.0;
                let source = engine.source(item)?;
                let Some(video) = source.info().video.as_ref().filter(|_| source.info().kind != MediaKind::Still) else { return Ok(None) };
                let (rate, long) = (video.frame_rate.as_f64().clamp(1.0, 240.0), source.info().duration.seconds());
                let (project, provider) = engine.snapshot();
                let size = (160.0 / video.width.max(video.height).max(1) as f32).min(1.0);
                let mut parts = Vec::new();
                for middle in if long > PART * 3.0 { vec![0.2, 0.5, 0.8] } else { vec![0.5] } {
                    let from = (long * middle - PART / 2.0).max(0.0);
                    let count = ((long - from).min(PART) * rate) as usize;
                    let mut last: Option<Vec<u8>> = None;
                    let mut steps = Vec::new();
                    for i in 0..count {
                        // the middle of a picture's time, so that rounding never asks for the same one twice
                        let at = Tick(((from + (i as f64 + 0.5) / rate) * TICKS_PER_SECOND) as i64);
                        let Some(image) = render::render_item(&project, ItemId(item), at, size, &provider) else { continue };
                        let now = image.over_black_rgba8();
                        if let Some(last) = &last {
                            steps.push(moved(&now, last, image.w));
                        }
                        last = Some(now);
                    }
                    parts.extend(repeated(&steps));
                }
                Ok((!parts.is_empty()).then(|| round(parts.iter().sum::<f64>() / parts.len() as f64)))
            })
            .await?;
        self.change_notes(move |n| {
            n.repeats.insert(item, found);
            Ok(())
        }).await?;
        Ok(found)
    }

    /// Clips whose movement will not look smooth, for the check before the export.
    pub async fn check_smoothness(self: &Arc<Self>) -> Result<Vec<Value>> {
        const MOST_FILES: usize = 40;
        let active = self.with(|s| Ok(s.state.active_sequence)).await?;
        let engine = self.clone();
        let (mut found, files) = self
            .apart(move |_| {
                let project = engine.snapshot().0;
                Ok(active.map_or_else(Default::default, |id| uneven(&project, id, |item| {
                    let source = engine.source(item).ok()?;
                    let video = source.info().video.as_ref().filter(|_| source.info().kind != MediaKind::Still)?;
                    Some(video.frame_rate.as_f64())
                })))
            })
            .await?;
        for (item, second) in files.into_iter().take(MOST_FILES) {
            if self.repeats(item).await?.is_some_and(|share| share >= SEEN) {
                found.push(json!({"level": "look", "about": "Choppy footage", "text": said(self.repeats(item).await?.unwrap_or_default()), "second": round(second)}));
            }
        }
        Ok(found)
    }
}

pub fn said(share: f64) -> String {
    format!("About {:.0} of every 100 pictures in this file only repeat the one before, so movement stutters. It was filmed or converted that way. Use a calmer part, a shorter shot, or another take.", share * 100.0)
}

/// Findings about clips with too few pictures, and every filmed file with the second it is first shown.
fn uneven(project: &Project, id: ItemId, rate_of: impl Fn(u64) -> Option<f64>) -> (Vec<Value>, BTreeMap<u64, f64>) {
    let (mut found, mut files) = (Vec::new(), BTreeMap::new());
    let Some(sequence) = project.sequence(id) else { return (found, files) };
    let wanted = sequence.settings.frame_rate.as_f64();
    let mut told = Vec::new();
    for clip in sequence.video_tracks.iter().filter(|t| t.enabled).flat_map(|t| &t.items).filter(|c| c.enabled && c.frame_hold.is_none()) {
        let filmed = project.item(clip.item).is_some_and(|i| matches!(i.kind, ItemKind::Media(_) | ItemKind::Subclip { .. }));
        let Some(rate) = filmed.then(|| rate_of(clip.item.0)).flatten() else { continue };
        files.entry(clip.item.0).or_insert(clip.start.seconds());
        let shown = rate * clip.speed.abs();
        let key = (clip.item, (clip.speed * 100.0).round() as i64);
        if shown >= wanted * 0.9 || clip.time_interpolation != TimeInterpolation::FrameSampling || told.contains(&key) {
            continue;
        }
        told.push(key);
        let text = format!(
            "{} shows {} new pictures a second in a video of {}, so its movement jumps. Set clip.setTimeInterpolation to opticalFlow for simple movement or frameBlending for the rest{}.",
            clip.name, round(shown), round(wanted), if clip.speed.abs() < 0.99 { ", or slow it down less" } else { "" }
        );
        found.push(json!({"level": "look", "about": "Choppy movement", "text": text, "second": round(clip.start.seconds())}));
    }
    (found, files)
}

/// How much changed where most changed: a hand that moves is enough to see a stutter.
fn moved(now: &[u8], last: &[u8], w: usize) -> f64 {
    const BLOCK: usize = 8;
    let across = w.div_ceil(BLOCK);
    let mut blocks = vec![(0u64, 0u64); across * (now.len() / 4 / w.max(1)).div_ceil(BLOCK)];
    for (i, (a, b)) in now.as_chunks::<4>().0.iter().zip(last.as_chunks::<4>().0).enumerate() {
        let block = &mut blocks[i / w / BLOCK * across + i % w / BLOCK];
        block.0 += (0..3).map(|c| u64::from(a[c].abs_diff(b[c]))).sum::<u64>();
        block.1 += 3;
    }
    let mut means: Vec<f64> = blocks.iter().map(|(sum, count)| *sum as f64 / (*count).max(1) as f64).collect();
    means.sort_unstable_by(|a, b| b.total_cmp(a));
    let most = (means.len() / 20).max(1);
    means.iter().take(most).sum::<f64>() / most as f64
}

/// The share of steps in which nothing new was shown, between steps that move. A pause in the
/// movement is long; a repeated picture is a short stop, again and again.
fn repeated(steps: &[f64]) -> Option<f64> {
    const LONGEST_STOP: usize = 4;
    let mut sorted = steps.to_vec();
    sorted.sort_unstable_by(f64::total_cmp);
    let usual = *sorted.get(sorted.len() * 3 / 4)?;
    if steps.len() < 12 || usual < 1.5 {
        return None;
    }
    let stands = |v: &f64| *v < usual * 0.15;
    let (mut stops, mut share, mut i) = (0, 0, 0);
    while i < steps.len() {
        let long = steps[i..].iter().take_while(|v| stands(v)).count();
        if (1..=LONGEST_STOP).contains(&long) && i > 0 && i + long < steps.len() {
            stops += 1;
            share += long;
        }
        i += long.max(1);
    }
    Some(if stops >= 3 { share as f64 / steps.len() as f64 } else { 0.0 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use filmcraft_engine::Session;

    #[test]
    fn repeated_pictures_are_told_from_a_pause() {
        let at = |f: &dyn Fn(usize) -> f64| repeated(&(0..60).map(f).collect::<Vec<_>>());
        assert_eq!(at(&|i| 3.0 + (i % 7) as f64 * 0.3), Some(0.0), "even movement");
        // 24 pictures a second in a file of 30: every fifth stands still
        assert!((at(&|i| if i % 5 == 2 { 0.05 } else { 3.0 }).unwrap() - 0.2).abs() < 0.02);
        assert!((at(&|i| if i % 2 == 1 { 0.05 } else { 3.0 }).unwrap() - 0.5).abs() < 0.03);
        assert_eq!(at(&|i| if (20..34).contains(&i) { 0.05 } else { 3.0 }), Some(0.0), "a pause");
        assert_eq!(at(&|_| 0.2), None, "nothing moves");
    }

    #[test]
    fn a_clip_with_too_few_pictures_is_named_once() {
        let mut s = Session::default();
        s.execute("file.newSequence", json!({"name": "Test", "width": 640, "height": 360, "fps": 30})).unwrap();
        let item = s.execute("file.newColorMatte", json!({"color": "#808080", "seconds": 4.0})).unwrap()["item"].clone();
        let mut clips = Vec::new();
        for time in [0i64, 1_100_000_000, 2_200_000_000] {
            clips.push(s.execute("timeline.place", json!({"item": item, "track": "V1", "time": time})).unwrap()["clips"][0].clone());
        }
        let id = s.state.active_sequence.unwrap();
        assert!(uneven(&s.project, id, |_| Some(30.0)).0.is_empty());
        assert_eq!(uneven(&s.project, id, |_| Some(24.0)).0.len(), 1);
        s.execute("clip.setTimeInterpolation", json!({"clips": clips, "mode": "frameBlending"})).unwrap();
        assert!(uneven(&s.project, id, |_| Some(24.0)).0.is_empty());
    }
}
