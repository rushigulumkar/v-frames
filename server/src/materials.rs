//! Raw material, kept apart by what it is for: each kind has its own folder and project bin.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use filmcraft_audio_dsp::remix;
use filmcraft_engine::project::ItemId;
use filmcraft_engine::render;
use filmcraft_engine::time::Tick;
use filmcraft_engine::{EngineError, MediaPool, Session};
use filmcraft_media::{FrameRequest, SharedSource};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::engine::{Engine, TICKS_PER_SECOND, change, jpeg, round};
use crate::notes::Source;
use crate::error::{AppError, Result};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Video,
    Image,
    Reference,
    Voiceover,
    Music,
    Sound,
}

impl Kind {
    pub const ALL: [Self; 6] = [Self::Video, Self::Image, Self::Reference, Self::Voiceover, Self::Music, Self::Sound];

    /// The project bin, and what the web app calls this kind.
    pub fn bin(self) -> &'static str {
        match self {
            Self::Video => "Videos",
            Self::Image => "Images",
            // pictures too, but older projects already have a bin with this name
            Self::Reference => "Reference videos",
            Self::Voiceover => "Voiceovers",
            Self::Music => "Music",
            Self::Sound => "Sound effects",
        }
    }

    pub fn folder(self) -> &'static str {
        match self {
            Self::Video => "videos",
            Self::Image => "images",
            Self::Reference => "references",
            Self::Voiceover => "voiceovers",
            Self::Music => "music",
            Self::Sound => "sounds",
        }
    }

    /// Whether the engine's type for a file fits this kind.
    fn fits(self, engine_type: &str) -> bool {
        match self {
            Self::Video => matches!(engine_type, "Movie" | "Image Sequence"),
            Self::Reference => matches!(engine_type, "Movie" | "Image Sequence" | "Still Image"),
            Self::Image => engine_type == "Still Image",
            Self::Voiceover | Self::Music | Self::Sound => engine_type == "Audio",
        }
    }

    fn wanted(self) -> &'static str {
        match self {
            Self::Video => "a video",
            Self::Reference => "a video or a picture",
            Self::Image => "an image",
            Self::Voiceover | Self::Music | Self::Sound => "a sound file",
        }
    }
}

/// Whether the pictures of this video can really be read. For one that can't be, the engine gives a
/// card of its own as if all were well, and only its list of unreadable files tells. The first
/// picture can be damaged when the rest is fine.
pub fn has_picture(media: &MediaPool, item: ItemId, video: &SharedSource) -> bool {
    let times = [0, video.info().duration.0 / 2];
    times.into_iter().any(|time| video.video_frame(FrameRequest { time: Tick(time), scale: 0.1 }).is_ok() && media.offline_status(item).is_none())
}

/// Add one file to the project as `kind`. A file of the wrong type, or one without a picture that
/// can be shown, is taken out again.
pub fn import(s: &mut Session, path: &Path, kind: Kind) -> Result<Value> {
    let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
    let found = s.edit_group(&format!("Add {name}"), |s| {
        let bin = match bin_id(s, kind.bin()) {
            Some(id) => id,
            None => s.execute("file.newBin", json!({"name": kind.bin()}))?["bin"].as_u64().unwrap_or_default(),
        };
        let done = s.execute("file.import", json!({"paths": [path.to_string_lossy()], "bin": bin}))?;
        let id = done["items"][0].as_u64().ok_or_else(|| {
            let why = done["errors"][0].as_str().unwrap_or("the file can't be read").to_string();
            EngineError::Other(format!("{name} was not added: {why}"))
        })?;
        let engine_type = s.project.item(ItemId(id)).map(|i| i.type_label()).unwrap_or_default();
        if !kind.fits(engine_type) {
            return Err(EngineError::Other(format!("{name} is not {}, so it was not added to {}", kind.wanted(), kind.bin())));
        }
        if engine_type == "Movie"
            && let Some(video) = s.source(ItemId(id))
            && !has_picture(&s.media, ItemId(id), &video)
        {
            return Err(EngineError::Other(format!(
                "{name} was not added: v-frames can't show this kind of video. Change it to an MP4 file with H.264 video, for example with the free app HandBrake, then add the new file."
            )));
        }
        Ok(id)
    })?;
    Ok(json!({"item": found, "name": name, "kind": kind}))
}

/// Take one material out of the project, and out of every video that uses it. One undo step brings
/// all of it back, so the file itself stays where it is.
pub fn delete(s: &mut Session, item: u64) -> Result<Value> {
    if !Kind::ALL.iter().any(|kind| items_of(s, *kind).contains(&item)) {
        return Err(AppError::not_found("This material is not in the project"));
    }
    let id = ItemId(item);
    let name = s.project.item(id).map(|i| i.name.clone()).unwrap_or_default();
    let label: String = format!("Delete {name}").chars().take(80).collect();
    change(s, None, &label, |s| {
        s.edit("Take the material out of every video", |project, _| {
            let videos: Vec<ItemId> = project.sequences().map(|v| v.id).collect();
            for video in videos {
                for track in project.sequence_mut(video).into_iter().flat_map(|v| v.all_tracks_mut()) {
                    track.items.retain(|clip| clip.item != id);
                }
            }
            Ok(())
        })?;
        s.execute("project.delete", json!({"items": [item]}))
    })
}

fn bin_id(s: &Session, name: &str) -> Option<u64> {
    let project = filmcraft_engine::commands::inspect_project(s);
    project["root"]["children"].as_array()?.iter().find(|c| c["children"].is_array() && c["name"] == name)?["id"].as_u64()
}

/// The items that were added as this kind.
pub fn items_of(s: &Session, kind: Kind) -> Vec<u64> {
    let project = filmcraft_engine::commands::inspect_project(s);
    let bins = project["root"]["children"].as_array().cloned().unwrap_or_default();
    let bin = bins.iter().find(|b| b["children"].is_array() && b["name"] == kind.bin());
    bin.and_then(|b| b["children"].as_array()).into_iter().flatten().filter_map(|i| i["item"].as_u64()).collect()
}

impl Engine {
    /// A new, unused file path for material of this kind.
    pub fn material_path(&self, kind: Kind, name: &str) -> Result<PathBuf> {
        let dir = self.folders.media.join(kind.folder());
        std::fs::create_dir_all(&dir)?;
        let name = crate::engine::clean_name(name).ok_or_else(|| AppError::bad("The file needs a name"))?;
        let path = Path::new(&name);
        let ext = path.extension().and_then(|e| e.to_str()).ok_or_else(|| AppError::bad("The file name needs an ending such as .mp4"))?;
        Ok(crate::engine::free_path(&dir, &path.file_stem().unwrap_or_default().to_string_lossy(), ext))
    }

    pub async fn add_material(self: &Arc<Self>, path: PathBuf, kind: Kind) -> Result<Value> {
        if !path.is_absolute() || !path.is_file() {
            return Err(AppError::not_found(format!("There is no file at {}", path.display())));
        }
        self.with(move |s| import(s, &path, kind)).await
    }

    /// Add a file that was just made for an edit, with where it comes from. The edit was asked for at
    /// `version`, which moves on with the new file. Nothing is kept when the project has changed since.
    pub async fn add_made(self: &Arc<Self>, path: PathBuf, kind: Kind, source: Source, version: &mut Option<String>) -> Result<u64> {
        let (file, asked) = (path.clone(), version.clone());
        let added = self
            .with(move |s| {
                let now = crate::engine::version(s);
                if asked.is_some_and(|v| v != now) {
                    return Err(AppError::stale(&now));
                }
                let item = import(s, &file, kind)?["item"].as_u64().ok_or_else(|| AppError::internal("The new file could not be added"))?;
                Ok((item, crate::engine::version(s)))
            })
            .await;
        let (item, now) = match added {
            Ok(added) => added,
            Err(e) => {
                let _ = std::fs::remove_file(path);
                return Err(e);
            }
        };
        self.change_notes(move |n| {
            n.sources.insert(item, source);
            Ok(())
        })
        .await?;
        if version.is_some() {
            *version = Some(now);
        }
        Ok(item)
    }

    pub async fn delete_material(self: &Arc<Self>, item: u64) -> Result<Value> {
        self.with(move |s| delete(s, item)).await
    }

    /// Where the beats of a piece of music fall, in seconds.
    pub async fn beats(self: &Arc<Self>, item: u64) -> Result<Value> {
        const RATE: u32 = 44_100;
        const LONGEST: f64 = 900.0;
        self.apart(move |engine| {
            let source = engine.source(item)?;
            if source.audio_info().is_none() {
                return Err(AppError::bad("This file has no sound"));
            }
            let seconds = (source.info().duration.0 as f64 / TICKS_PER_SECOND).min(LONGEST);
            let sound = source.audio(0, (seconds * f64::from(RATE)) as usize, RATE).map_err(EngineError::from)?;
            let channels: Vec<&[f32]> = sound.channels.iter().map(Vec::as_slice).collect();
            let found = remix::analyze(&channels, RATE).map_err(|e| AppError::bad(format!("No steady beat was found: {e}")))?;
            let beats: Vec<f64> = found.beats.iter().map(|b| (*b as f64 / f64::from(RATE) * 1000.0).round() / 1000.0).collect();
            Ok(json!({"item": item, "bpm": round(found.bpm), "beats": beats}))
        })
        .await
    }

    /// Where a video cuts from one shot to the next, for studying a reference or indexing footage.
    pub async fn shots(self: &Arc<Self>, item: u64) -> Result<Value> {
        const MOST_FRAMES: f64 = 1200.0;
        self.apart(move |engine| {
            let seconds = engine.source(item)?.info().duration.0 as f64 / TICKS_PER_SECOND;
            let step = (seconds / MOST_FRAMES).max(0.125);
            let (project, provider) = engine.snapshot();
            let (mut cuts, mut last, mut at) = (vec![0.0], None::<[f32; 48]>, 0.0);
            while at < seconds {
                let frame = render::render_item(&project, ItemId(item), Tick((at * TICKS_PER_SECOND) as i64), 0.05, &provider)
                    .ok_or_else(|| AppError::bad("This file has no picture"))?;
                let now = colours(&frame.over_black_rgba8());
                let apart = last.map_or(0.0, |before| difference(&before, &now));
                let long_enough = cuts.last().is_none_or(|cut| at - cut >= 0.25);
                if apart > 0.45 && long_enough {
                    cuts.push(at);
                }
                last = Some(now);
                at += step;
            }
            let shots: Vec<Value> = cuts
                .iter()
                .enumerate()
                .map(|(i, start)| {
                    let end = cuts.get(i + 1).copied().unwrap_or(seconds);
                    json!({"start": round(*start), "end": round(end), "seconds": round(end - start)})
                })
                .collect();
            Ok(json!({"item": item, "seconds": round(seconds), "accurateTo": round(step), "note": "Hard cuts only. Slow fades are not detected.", "shots": shots}))
        })
        .await
    }

    /// Go through one material once and keep what was measured with the project, so nobody has to
    /// search the same footage again.
    pub async fn study(self: &Arc<Self>, item: u64) -> Result<Value> {
        let known = self.notes().await?.studied.remove(&item);
        if let Some(known) = known.filter(|k| k.get("camera").is_some()) {
            return Ok(known);
        }
        let (still, mut found) = self
            .apart(move |engine| {
                let source = engine.source(item)?;
                let info = source.info();
                let video = info.video.as_ref().map(|v| json!({"width": v.width, "height": v.height, "fps": round(TICKS_PER_SECOND / v.frame_rate.tick_of(1).0.max(1) as f64)}));
                let still = info.kind == filmcraft_media::MediaKind::Still;
                Ok((still, json!({"seconds": round(info.duration.0 as f64 / TICKS_PER_SECOND), "picture": video, "hasSound": source.audio_info().is_some()})))
            })
            .await?;
        if !still && !found["picture"].is_null() {
            found["shots"] = self.shots(item).await?["shots"].take();
            if let Some(share) = self.repeats(item).await? {
                found["repeatedPictures"] = json!(share);
                if share >= crate::smooth::SEEN {
                    found["choppy"] = json!(crate::smooth::said(share));
                }
            }
        }
        if !still
            && !found["picture"].is_null()
            && let Some(said) = self.uneven(item).await?
        {
            found["frameRateChanges"] = json!(said);
        }
        found["camera"] = if found["picture"].is_null() { json!(false) } else { self.lens(item).await? };
        if found["hasSound"] == true {
            let peaks = self.waveform(item).await?;
            found["loudestParts"] = json!(loudest(&peaks));
            found["quietStretches"] = json!(quiet(&peaks));
            if found["picture"].is_null()
                && let Ok(music) = self.beats(item).await
            {
                found["bpm"] = music["bpm"].clone();
            }
        }
        let keep = found.clone();
        self.change_notes(move |n| Ok(drop(n.studied.insert(item, keep)))).await?;
        Ok(found)
    }

    /// Frames of one file, whether or not it is on the timeline.
    pub async fn look_at(self: &Arc<Self>, item: u64, seconds: f64) -> Result<Vec<u8>> {
        self.apart(move |engine| {
            let (project, provider) = engine.snapshot();
            let time = Tick((seconds.max(0.0) * TICKS_PER_SECOND) as i64);
            let image = render::render_item(&project, ItemId(item), time, 0.4, &provider).ok_or_else(|| AppError::bad("This file has no picture"))?;
            jpeg(&image)
        })
        .await
    }
}

/// Peaks come 20 a second.
const PEAKS: f64 = 20.0;

/// The three loudest seconds, in the order they come.
fn loudest(peaks: &[u8]) -> Vec<f64> {
    let mut seconds: Vec<(usize, u8)> = peaks.chunks(20).map(|c| c.iter().copied().max().unwrap_or(0)).enumerate().collect();
    seconds.sort_by_key(|(_, peak)| std::cmp::Reverse(*peak));
    let mut found: Vec<usize> = seconds.into_iter().take(3).map(|(second, _)| second).collect();
    found.sort_unstable();
    found.into_iter().map(|second| second as f64).collect()
}

/// Up to 40 pauses of half a second or more, as [start, end].
fn quiet(peaks: &[u8]) -> Vec<[f64; 2]> {
    let (mut found, mut from) = (Vec::new(), None);
    for (i, peak) in peaks.iter().copied().chain([255]).enumerate() {
        match (peak < 12, from) {
            (true, None) => from = Some(i),
            (false, Some(start)) => {
                if i - start >= 10 {
                    found.push([round(start as f64 / PEAKS), round(i as f64 / PEAKS)]);
                }
                from = None;
            }
            _ => {}
        }
    }
    found.truncate(40);
    found
}

/// How much of the picture falls in each of 16 brightness steps, for red, green and blue.
fn colours(rgba: &[u8]) -> [f32; 48] {
    let mut found = [0f32; 48];
    let pixels = (rgba.len() / 4).max(1) as f32;
    for pixel in rgba.chunks_exact(4) {
        for (channel, value) in pixel.iter().take(3).enumerate() {
            found[channel * 16 + usize::from(value / 16)] += 1.0 / pixels;
        }
    }
    found
}

/// 0 for the same colours, 1 for nothing in common.
fn difference(a: &[f32; 48], b: &[f32; 48]) -> f32 {
    a.iter().zip(b).map(|(x, y)| (x - y).abs()).sum::<f32>() / 6.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_shot_looks_different_and_the_same_shot_does_not() {
        let dark = colours(&[10, 10, 10, 255].repeat(50));
        let light = colours(&[240, 240, 240, 255].repeat(50));
        assert!(difference(&dark, &dark) < 0.001);
        assert!(difference(&dark, &light) > 0.99);
    }

    #[test]
    fn files_only_fit_their_own_kind() {
        assert!(Kind::Image.fits("Still Image"));
        assert!(!Kind::Image.fits("Movie"));
        assert!(!Kind::Music.fits("Movie"));
        assert!(Kind::Reference.fits("Movie") && Kind::Reference.fits("Still Image") && !Kind::Reference.fits("Audio"));
    }
}
