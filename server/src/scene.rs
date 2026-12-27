//! Techniques that need to know what is in the picture or in the recording: who, where, how far
//! away, and which part of a sound is a voice. The looking comes first and takes a while; the edit
//! after it is one undo step like any other.

use std::sync::Arc;

use filmcraft_engine::project::{ItemId, Project, Sequence, TrackItem};
use filmcraft_engine::render::{self, RenderOptions, Vec2, maps::Kind};
use filmcraft_engine::time::Tick;
use filmcraft_engine::{EngineError, Session};
use serde_json::{Value, json};

use crate::clean_voice::{Cleaner, RATE};
use crate::design::{set, ticks};
use crate::engine::{Engine, TICKS_PER_SECOND, WavFile, round};
use crate::error::{AppError, Result};
use crate::follow;
use crate::materials::Kind as Material;
use crate::models::VOICE;
use crate::notes::Source;
use crate::recipes::{Clip, Recipe, Step, chosen, clips, refuse};
use crate::seeing::{self, Face};

/// How often a face is looked for while it is followed, in seconds, and how often at most.
const STEP: f64 = 0.5;
const MOST_LOOKS: f64 = 240.0;
/// Where a face looks best: in the middle, with the eyes about a third from the top.
const FACE_AT: [f64; 2] = [0.5, 0.38];
/// The longest recording that is cleaned in one go.
const LONGEST_VOICE: f64 = 2.0 * 3600.0;

/// A clip on the timeline and the video it is in.
pub fn find(project: &Project, id: u64) -> Option<(&Sequence, &TrackItem)> {
    seeing::videos(project).find_map(|q| q.video_tracks.iter().flat_map(|t| &t.items).find(|c| c.id.0 == id).map(|c| (q, c)))
}

/// The sound clips among these, each with its material. A picture clip stands for its own sound.
pub fn sound_clips(project: &Project, ids: &[u64]) -> Vec<(u64, u64)> {
    let links: Vec<u64> = ids.iter().filter_map(|id| find(project, *id)?.1.link).collect();
    seeing::videos(project)
        .flat_map(|q| &q.audio_tracks)
        .flat_map(|t| &t.items)
        .filter(|c| ids.contains(&c.id.0) || c.link.is_some_and(|l| links.contains(&l)))
        .map(|c| (c.id.0, c.item.0))
        .collect()
}

pub fn on_a_picture_track() -> AppError {
    AppError::bad("Choose a clip that is on a video track")
}

/// Look at whatever this recipe needs to know. Nothing is edited here.
pub async fn prepare(engine: &Arc<Engine>, recipe: &mut Recipe, version: &mut Option<String>) -> Result<()> {
    match recipe {
        Recipe::RemoveBackground { clip, .. } | Recipe::BehindPerson { clip } | Recipe::BlurBackground { clip, .. } => engine.study_clip(*clip, Kind::People).await,
        Recipe::Parallax { clip, .. } => engine.study_clip(*clip, Kind::Depth).await,
        Recipe::Haze { clip, near, .. } => {
            let clip = *clip;
            engine.study_clip(clip, Kind::Depth).await?;
            // without a face, the haze begins halfway
            *near = engine.apart(move |e| Ok(e.distance(clip, None, None).unwrap_or(50.0))).await?;
            Ok(())
        }
        Recipe::Focus { clip, at, then, start, near, .. } => {
            let (clip, at, then, start) = (*clip, *at, *then, *start);
            if [at, then].iter().flatten().flatten().any(|v| !(0.0..=1.0).contains(v)) {
                return Err(AppError::bad("A place in the picture is two numbers from 0 to 1: across and down"));
            }
            engine.study_clip(clip, Kind::Depth).await?;
            *near = engine
                .apart(move |e| {
                    let first = e.distance(clip, start, at)?;
                    Ok([first, then.map_or(Ok(first), |then| e.distance(clip, start, Some(then)))?])
                })
                .await?;
            Ok(())
        }
        Recipe::FollowFace { clip, found, .. } | Recipe::LightFace { clip, found, .. } => {
            let clip = *clip;
            *found = engine.apart(move |e| e.follow(clip)).await?;
            Ok(())
        }
        Recipe::FollowObject { clip, at, size, found } => {
            *found = engine.follow_spot(*clip, *at, *size).await?;
            Ok(())
        }
        Recipe::OnSurface { clip, corners, second, found, .. } => {
            *found = engine.follow_surface(*clip, *corners, *second).await?;
            Ok(())
        }
        Recipe::SavedTitle { name, title, .. } => {
            *title = Some(Box::new(engine.title(name)?));
            Ok(())
        }
        Recipe::RemoveThing { clip, area, second, clean_second, patch } => {
            *patch = engine.make_patch(*clip, *area, *second, *clean_second, version).await?;
            Ok(())
        }
        Recipe::SketchPhoto(wanted) => {
            wanted.made = engine.draw_photo(wanted, version).await?;
            Ok(())
        }
        Recipe::ObjectWipe { clip, pass } => {
            *pass = engine.find_pass(*clip).await?;
            Ok(())
        }
        Recipe::SmoothCut { clip, frames, join } => {
            *join = engine.find_join(*clip, *frames).await?;
            Ok(())
        }
        Recipe::SplitMusic { clips, split } => {
            *split = engine.split_music(clips.clone(), version).await?;
            Ok(())
        }
        Recipe::CleanVoice { clips, percent, cleaned } => {
            *cleaned = engine.clean_voices(clips.clone(), *percent, version).await?;
            Ok(())
        }
        _ => Ok(()),
    }
}

impl Engine {
    async fn study_clip(self: &Arc<Self>, id: u64, kind: Kind) -> Result<()> {
        let project = self.snapshot().0;
        let part = seeing::shown(find(&project, id).ok_or_else(on_a_picture_track)?.1);
        self.study_picture(part, kind).await
    }

    /// How near something in a clip is, 0 to 100: the thing at this place in the video, or the
    /// main face.
    fn distance(&self, id: u64, second: Option<f64>, at: Option<[f64; 2]>) -> Result<f64> {
        let project = self.snapshot().0;
        let (sequence, clip) = find(&project, id).ok_or_else(on_a_picture_track)?;
        let time = second.map_or(clip.start, |s| Tick((s * TICKS_PER_SECOND) as i64)).max(clip.start).min(clip.end() - Tick(1));
        let seconds = clip.source_time_at(time).seconds();
        let place = match at {
            Some([x, y]) => {
                let (w, h) = project.source_size(clip.item).ok_or_else(on_a_picture_track)?;
                let onto = render::motion_matrix(sequence, clip, (w, h), project.source_par(clip.item), clip.effect_time_at(time));
                let from = onto.inverse().ok_or_else(|| AppError::bad("This clip is too small to see"))?;
                let p = from.apply(Vec2::new(x * f64::from(sequence.settings.width), y * f64::from(sequence.settings.height)));
                [p.x / f64::from(w), p.y / f64::from(h)]
            }
            None => {
                let faces = self.faces_in(clip.item.0, &[seconds])?;
                let face = faces.first().and_then(|f| f.first()).ok_or_else(|| AppError::bad("There is no face in this clip, so say where to focus: across and down, from 0 to 1"))?;
                [face.x, face.y]
            }
        };
        self.nearness_at(clip.item.0, seconds, place)
    }

    /// Where the main face of a clip is, over time: ticks on the timeline and the face in the footage.
    fn follow(&self, id: u64) -> Result<Vec<(i64, Face)>> {
        let project = self.snapshot().0;
        let (_, clip) = find(&project, id).ok_or_else(on_a_picture_track)?;
        let step = STEP.max(clip.duration.seconds() / MOST_LOOKS);
        let looks = (clip.duration.seconds() / step).ceil().max(1.0) as usize;
        let mut last: Option<Face> = None;
        let mut found = Vec::new();
        let working = self.working("Following the face", false);
        for i in 0..looks {
            let time = clip.start + Tick((i as f64 * step * TICKS_PER_SECOND) as i64);
            let faces = self.faces_in(clip.item.0, &[clip.source_time_at(time).seconds()])?.remove(0);
            // stay with the same person while others come and go
            let apart = |f: &Face| last.map_or(-f.width * f.height, |l| (f.x - l.x).hypot(f.y - l.y));
            if let Some(face) = faces.into_iter().min_by(|a, b| apart(a).total_cmp(&apart(b))) {
                last = Some(face);
                found.push((time.0, face));
            }
            if i % 4 == 0 {
                working.at(i as f64 / looks as f64);
            }
        }
        if found.len() * 3 < looks {
            return Err(AppError::bad("A face shows in too little of this clip to follow it. Move the picture by hand instead."));
        }
        Ok(found)
    }

    /// Clean copies of the recordings behind these clips: each sound clip and its new material.
    async fn clean_voices(self: &Arc<Self>, ids: Vec<u64>, percent: f64, version: &mut Option<String>) -> Result<Vec<(u64, u64)>> {
        if !(1.0..=100.0).contains(&percent) {
            return Err(AppError::bad("The strength must be from 1 to 100 percent"));
        }
        let packed = self.model_files(VOICE)?.remove(0);
        let project = self.snapshot().0;
        let sounds = sound_clips(&project, &ids);
        if sounds.is_empty() {
            return Err(AppError::bad("Choose clips with speech, on an audio track or with their own sound"));
        }
        let mut items: Vec<u64> = sounds.iter().map(|(_, item)| *item).collect();
        items.sort_unstable();
        items.dedup();
        let mut new = Vec::new();
        for item in items {
            let name = project.item(ItemId(item)).map(|i| i.name.clone()).unwrap_or_default();
            let stem = name.rsplit_once('.').map_or(name.as_str(), |(stem, _)| stem);
            let path = self.material_path(Material::Voiceover, &format!("{stem}, clean voice.wav"))?;
            let (engine, packed, to) = (self.clone(), packed.clone(), path.clone());
            let _turn = seeing::turn().await;
            let done = tokio::task::spawn_blocking(move || engine.clean_file(item, percent / 100.0, &packed, &to)).await.map_err(AppError::internal)?;
            if let Err(e) = done {
                let _ = std::fs::remove_file(&path);
                return Err(e);
            }
            let was = self.notes().await?.sources.remove(&item).unwrap_or_default();
            let origin = if was.origin.is_empty() { String::from("Your own recording") } else { was.origin };
            let source = Source { origin: format!("{origin}, cleaned with DeepFilterNet3"), licence: was.licence, made_with_ai: was.made_with_ai };
            let added = self.add_made(path, Material::Voiceover, source, version).await?;
            new.push((item, added));
        }
        Ok(sounds.into_iter().filter_map(|(clip, item)| Some((clip, new.iter().find(|(old, _)| *old == item)?.1))).collect())
    }

    fn clean_file(&self, item: u64, strength: f64, packed: &std::path::Path, to: &std::path::Path) -> Result<()> {
        let source = self.source(item)?;
        let seconds = source.info().duration.0 as f64 / TICKS_PER_SECOND;
        if source.audio_info().is_none() {
            return Err(AppError::bad("This file has no sound"));
        }
        if seconds > LONGEST_VOICE {
            return Err(AppError::bad("Recordings longer than 2 hours can't be cleaned in one go"));
        }
        let total = (seconds * f64::from(RATE)).round() as i64;
        self.room_for(total as u64 * 4, "the clean recording")?;
        let cleaner = Cleaner::open(&std::fs::read(packed)?)?;
        let mut out = WavFile::create(to, RATE)?;
        let mut done = 0;
        let working = self.working("Cleaning the voice", true);
        let read = |from: i64, samples: usize| {
            let sound = source.audio(from, samples, RATE).map_err(EngineError::from)?;
            let count = sound.channels.len().max(1) as f32;
            // a voice is in the middle: both sides together are clearer than each alone
            Ok((0..samples).map(|i| sound.channels.iter().map(|c| c.get(i).copied().unwrap_or(0.0)).sum::<f32>() / count).collect())
        };
        let write = |clean: &[f32]| {
            if seeing::stopped() {
                return Err(AppError::stopped());
            }
            out.add(&[clean.to_vec()])?;
            done += clean.len();
            working.at(done as f64 / total.max(1) as f64);
            Ok(())
        };
        cleaner.clean_all(total, strength as f32, read, write)?;
        out.finish()
    }

    /// Faces that are cut off, or sit badly in the frame. One look at the middle of every clip.
    pub async fn check_framing(self: &Arc<Self>) -> Result<Vec<Value>> {
        const MOST_CLIPS: usize = 40;
        let active = self.with(|s| Ok(s.state.active_sequence)).await?;
        self.apart(move |engine| {
            let (project, provider) = engine.snapshot();
            let Some((id, sequence)) = active.and_then(|id| Some((id, project.sequence(id)?))) else { return Ok(Vec::new()) };
            let scale = 640.0 / sequence.settings.width.max(sequence.settings.height).max(1) as f32;
            let filmed = |c: &&TrackItem| c.enabled && project.item(c.item).is_some_and(|i| matches!(i.kind, filmcraft_engine::project::ItemKind::Media(_)));
            let mut found = Vec::new();
            for clip in sequence.video_tracks.iter().take(1).flat_map(|t| &t.items).filter(filmed).take(MOST_CLIPS) {
                let time = sequence.settings.frame_rate.snap(clip.start + Tick(clip.duration.0 / 2));
                let image = render::render_sequence(&project, id, time, RenderOptions { scale: scale.min(1.0), ..Default::default() }, &provider);
                if let Some(text) = seeing::faces(&image)?.first().and_then(framing) {
                    found.push(json!({"level": "look", "about": "Framing", "text": text, "second": round(time.seconds())}));
                }
            }
            Ok(found)
        })
        .await
    }
}

/// What a careful editor would say about where this face is.
fn framing(face: &Face) -> Option<&'static str> {
    // a face far away is not what the shot is about
    if face.height < 0.07 {
        return None;
    }
    let (top, side) = (face.y - face.height / 2.0, face.width / 2.0);
    if top < -0.02 || face.x - side < -0.02 || face.x + side > 1.02 {
        return Some("A face is cut off by the edge of the picture. Move the clip, or use the recipe follow_face.");
    }
    if face.height < 0.4 && top - face.height * 0.2 < 0.0 {
        return Some("The top of a head touches the edge of the picture. Leave a little room above it.");
    }
    (face.height < 0.3 && face.y > 0.62).then_some("A face sits low, with much empty space above it. Eyes look best about a third from the top.")
}

/// A percentage of the picture's height, as pixels of the footage.
fn pixels(s: &Session, clip: &Clip, percent: f64) -> f64 {
    let high = s.project.source_size(ItemId(clip.item)).map_or(1080, |(w, h)| w.min(h));
    percent / 100.0 * 0.05 * f64::from(high)
}

fn add_effect(s: &mut Session, clip: u64, effect: &str, values: &[(&str, Value)]) -> Step<()> {
    s.execute("effects.apply", json!({"clips": [clip], "effect": effect}))?;
    set(s, clip, effect, values)
}

/// The edit itself, after [`prepare`].
pub fn run(s: &mut Session, recipe: &Recipe) -> Step<Value> {
    match recipe {
        Recipe::RemoveBackground { clip, behind, color } => remove_background(s, *clip, *behind, color.as_deref()),
        Recipe::BehindPerson { clip } => {
            let clip = chosen(s, &[*clip])?.remove(0);
            let copied = s.execute("timeline.move", json!({"moves": [{"clip": clip.id, "track": "new", "time": clip.start}], "copy": true, "linked": false}))?;
            let copy = copied["copied"][0].as_u64().ok_or_else(|| refuse("The clip could not be copied"))?;
            add_effect(s, copy, "person_cutout", &[])?;
            Ok(json!({"clip": copy, "next": "Everything between the two copies is now behind the person"}))
        }
        Recipe::BlurBackground { clip, percent } => {
            let clip = chosen(s, &[*clip])?.remove(0);
            let amount = pixels(s, &clip, *percent);
            add_effect(s, clip.id, "portrait_blur", &[("amount", json!(amount))])?;
            Ok(json!({"clip": clip.id}))
        }
        Recipe::Focus { clip, start, seconds, percent, near, .. } => {
            let clip = chosen(s, &[*clip])?.remove(0);
            let amount = pixels(s, &clip, *percent);
            add_effect(s, clip.id, "depth_focus", &[("focus", json!(near[0])), ("amount", json!(amount))])?;
            if near[0] != near[1] {
                let from = start.map_or(clip.start, ticks).max(clip.start);
                let to = (from + ticks(seconds.unwrap_or(1.0).clamp(0.1, 60.0))).min(clip.start + clip.length);
                for (time, value) in [(from, near[0]), (to, near[1])] {
                    s.execute("effects.setParam", json!({"clip": clip.id, "effect": "depth_focus", "param": "focus", "value": value, "time": time, "keyframe": true, "interp": "autoBezier"}))?;
                }
            }
            Ok(json!({"clip": clip.id, "focusFrom": round(near[0]), "focusTo": round(near[1])}))
        }
        Recipe::Haze { clip, percent, near } => {
            // what is as near as the person stays clear
            let start = (105.0 - near).clamp(0.0, 90.0);
            add_effect(s, *clip, "depth_haze", &[("density", json!(percent)), ("start", json!(start))])?;
            Ok(json!({"clip": clip}))
        }
        Recipe::Parallax { clip, percent, circle } => {
            add_effect(s, *clip, "depth_parallax", &[("amount", json!(percent)), ("movement", json!(u8::from(*circle)))])?;
            Ok(json!({"clip": clip}))
        }
        Recipe::FollowFace { clip, percent, found } => follow_face(s, *clip, *percent, &found.iter().map(|(t, f)| (*t, [f.x, f.y])).collect::<Vec<_>>()),
        Recipe::LightFace { clip, percent, found } => follow::light_face(s, *clip, *percent, found),
        Recipe::FollowObject { clip, found, .. } => follow::follow_object(s, *clip, found),
        Recipe::CleanVoice { cleaned, .. } => {
            for (clip, item) in cleaned {
                s.execute("clip.replaceFromBin", json!({"clips": [clip], "item": item, "keepSourceIn": true}))?;
            }
            Ok(json!({"clips": cleaned.iter().map(|(clip, _)| clip).collect::<Vec<_>>(), "items": cleaned.iter().map(|(_, item)| item).collect::<Vec<_>>()}))
        }
        _ => Err(refuse("This recipe needs no look at the picture")),
    }
}

fn remove_background(s: &mut Session, id: u64, behind: Option<u64>, color: Option<&str>) -> Step<Value> {
    let clip = chosen(s, &[id])?.remove(0);
    let item = match (behind, color) {
        (None, None) => {
            add_effect(s, id, "person_cutout", &[])?;
            return Ok(json!({"clip": id, "next": "The background shows whatever is on the tracks below"}));
        }
        (Some(item), _) => {
            let item_length = s.project.item(ItemId(item)).ok_or_else(|| refuse("There is no such material for the background"))?.duration().0;
            let still = s.source(ItemId(item)).is_some_and(|m| m.info().kind == filmcraft_media::MediaKind::Still);
            if !still && item_length < clip.length {
                return Err(refuse("The background video is shorter than the clip. Use a longer one, or a picture."));
            }
            json!(item)
        }
        (None, Some(color)) => s.execute("file.newColorMatte", json!({"color": color, "seconds": clip.length as f64 / TICKS_PER_SECOND}))?["item"].clone(),
    };
    // the person moves one track up, and the new background takes the old place
    let tracks = s.active_sequence().ok_or(EngineError::NoSequence)?.video_tracks.len();
    let end = clip.start + clip.length;
    let free = clip.track + 1 < tracks && !clips(s, "video")?.iter().any(|c| c.track == clip.track + 1 && c.start < end && c.start + c.length > clip.start);
    let above = if free { format!("V{}", clip.track + 2) } else { "new".into() };
    s.execute("timeline.move", json!({"moves": [{"clip": id, "track": above, "time": clip.start}], "linked": false}))?;
    let placed = s.execute("timeline.place", json!({"item": item, "track": format!("V{}", clip.track + 1), "time": clip.start, "duration": clip.length, "audio": false}))?;
    let scene = placed["clips"][0].as_u64().ok_or_else(|| refuse("The background could not be placed"))?;
    s.execute("clip.fillFrame", json!({"clips": [scene]}))?;
    add_effect(s, id, "person_cutout", &[])?;
    let width = pixels(s, &clip, 33.0);
    add_effect(s, id, "light_wrap", &[("background", json!(clip.track + 1)), ("width", json!(width)), ("amount", json!(40.0))])?;
    Ok(json!({"clip": id, "background": scene}))
}

fn follow_face(s: &mut Session, id: u64, percent: f64, found: &[(i64, [f64; 2])]) -> Step<Value> {
    if !(0.0..=100.0).contains(&percent) {
        return Err(refuse("The zoom must be from 0 to 100 percent"));
    }
    s.execute("clip.fillFrame", json!({"clips": [id]}))?;
    let clip = chosen(s, &[id])?.remove(0);
    let scale = clip.scale * (1.0 + percent / 100.0);
    let (w, h) = s.project.source_size(ItemId(clip.item)).ok_or_else(|| refuse("This clip has no picture"))?;
    let settings = &s.active_sequence().ok_or(EngineError::NoSequence)?.settings;
    let frame = [f64::from(settings.width), f64::from(settings.height)];
    let size = [f64::from(w) * scale / 100.0, f64::from(h) * scale / 100.0];
    let way = way(found, size, frame);
    let most = |i: usize| way.iter().map(|(_, p)| p[i]).fold(f64::MIN, f64::max) - way.iter().map(|(_, p)| p[i]).fold(f64::MAX, f64::min);
    set(s, id, "motion", &[("scale", json!(scale))])?;
    // a small sway is not worth a moving camera
    if most(0) < frame[0] * 0.05 && most(1) < frame[1] * 0.05 {
        let middle = |i: usize| way.iter().map(|(_, p)| p[i]).sum::<f64>() / way.len() as f64;
        let place = [middle(0), middle(1)];
        set(s, id, "motion", &[("position", json!(place))])?;
        return Ok(json!({"clip": id, "moves": false, "room": size[0] > frame[0] + 1.0 || size[1] > frame[1] + 1.0}));
    }
    for (time, place) in &way {
        s.execute("effects.setParam", json!({"clip": id, "effect": "motion", "param": "position", "value": place, "time": time, "keyframe": true, "interp": "autoBezier"}))?;
    }
    Ok(json!({"clip": id, "moves": true, "keyframes": way.len()}))
}

/// Where the clip has to be so that the face is where it looks best. Calm while the person is, quick
/// when they move, and never so far that an edge of the footage shows.
fn way(found: &[(i64, [f64; 2])], size: [f64; 2], frame: [f64; 2]) -> Vec<(i64, [f64; 2])> {
    // about two seconds on each side
    const CALM: usize = 4;
    // the face may be this much of the frame away from its place
    const AWAY: f64 = 0.08;
    let middle = |of: &[(i64, [f64; 2])], side: usize| {
        let mut all: Vec<f64> = of.iter().map(|(_, p)| p[side]).collect();
        all.sort_unstable_by(f64::total_cmp);
        all[all.len() / 2]
    };
    let around = |n: usize, i: usize, reach: usize| i.saturating_sub(reach)..(i + reach + 1).min(n);
    // one wrong face doesn't pull the picture away
    let sure: Vec<(i64, [f64; 2])> = (0..found.len()).map(|i| { let part = &found[around(found.len(), i, 1)]; (found[i].0, [middle(part, 0), middle(part, 1)]) }).collect();
    let mean = |of: &[(i64, [f64; 2])], side: usize| of.iter().map(|(_, p)| p[side]).sum::<f64>() / of.len() as f64;
    let near: Vec<(i64, [f64; 2])> = (0..sure.len())
        .map(|i| {
            let calm = |side: usize| {
                let over = |reach: usize| mean(&sure[around(sure.len(), i, reach)], side);
                (1..=CALM).rev().map(over).find(|face| (face - sure[i].1[side]).abs() * size[side] < frame[side] * AWAY).unwrap_or_else(|| over(1))
            };
            (sure[i].0, [calm(0), calm(1)])
        })
        .collect();
    (0..near.len())
        .map(|i| {
            let part = &near[around(near.len(), i, 1)];
            let place = [0, 1].map(|side| {
                let face = mean(part, side);
                let room = ((size[side] - frame[side]) / 2.0).max(0.0);
                let wanted = frame[side] * FACE_AT[side] - (face - 0.5) * size[side];
                wanted.clamp(frame[side] / 2.0 - room, frame[side] / 2.0 + room)
            });
            (sure[i].0, place)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_face_is_brought_to_its_place_and_no_edge_shows() {
        // a wide picture in a tall frame: only sideways there is room
        let (size, frame) = ([3413.0, 1920.0], [1080.0, 1920.0]);
        let looks: Vec<(i64, [f64; 2])> = (0..20).map(|i| (i, [0.3, 0.4])).collect();
        let still = way(&looks, size, frame);
        assert!(still.iter().all(|(_, p)| (p[0] - (540.0 + 0.2 * 3413.0)).abs() < 0.01 && p[1] == 960.0), "{still:?}");
        let edge = way(&[(0, [0.0, 0.5])], size, frame);
        assert_eq!(edge[0].1[0], 540.0 + (3413.0 - 1080.0) / 2.0);
        // one look at somebody else changes nothing
        let mut wrong = looks.clone();
        wrong[10].1 = [0.9, 0.9];
        assert_eq!(way(&wrong, size, frame), still);
        // somebody sits up within two seconds: the picture keeps up, and rests before and after
        let looks: Vec<(i64, [f64; 2])> = (0..20).map(|i| (i, [0.65 - 0.17 * ((i as f64 - 7.0) / 4.0).clamp(0.0, 1.0), 0.4])).collect();
        let moved = way(&looks, size, frame);
        for ((_, face), (_, place)) in looks.iter().zip(&moved) {
            let at = place[0] + (face[0] - 0.5) * size[0];
            assert!((at - 540.0).abs() < 1080.0 * 0.15, "{at} {moved:?}");
        }
        assert!(moved[..3].iter().all(|(_, p)| (p[0] - moved[0].1[0]).abs() < 0.01), "{moved:?}");
        assert!(moved.windows(2).all(|m| m[1].1[0] >= m[0].1[0] - 0.01), "no swinging back: {moved:?}");
    }

    #[test]
    fn framing_is_judged_like_an_editor_would() {
        let face = |x: f64, y: f64, height: f64| framing(&Face { x, y, width: height * 0.5, height, sure: 0.9 });
        assert_eq!(face(0.5, 0.35, 0.2), None);
        assert_eq!(face(0.5, 0.4, 0.7), None, "a close-up may fill the frame");
        assert!(face(0.02, 0.4, 0.2).unwrap().contains("cut off"));
        assert!(face(0.5, 0.11, 0.2).unwrap().contains("top of a head"));
        assert!(face(0.5, 0.8, 0.2).unwrap().contains("sits low"));
        assert_eq!(face(0.5, 0.9, 0.03), None, "somebody far away");
    }

    #[test]
    fn a_new_background_goes_under_the_person() {
        let mut s = Session::default();
        s.execute("file.newSequence", json!({"name": "Test", "width": 1280, "height": 720, "fps": 30})).unwrap();
        let item = s.execute("file.newColorMatte", json!({"color": "#808080", "seconds": 4.0})).unwrap()["item"].clone();
        let id = s.execute("timeline.place", json!({"item": item, "track": "V1", "time": 0})).unwrap()["clips"][0].as_u64().unwrap();
        remove_background(&mut s, id, None, Some("#204080")).unwrap();
        let all = clips(&mut s, "video").unwrap();
        let person = all.iter().find(|c| c.id == id).unwrap();
        let scene = all.iter().find(|c| c.id != id).unwrap();
        assert_eq!((person.track, scene.track, scene.start, scene.length), (1, 0, person.start, person.length));
        let effects: Vec<String> = find(&s.project, id).unwrap().1.effects.iter().map(|e| e.effect.clone()).collect();
        assert!(effects.contains(&"person_cutout".into()) && effects.contains(&"light_wrap".into()), "{effects:?}");
        // text goes between the clip and its copy
        let copy = run(&mut s, &Recipe::BehindPerson { clip: id }).unwrap()["clip"].as_u64().unwrap();
        let all = clips(&mut s, "video").unwrap();
        let track = |id: u64| all.iter().find(|c| c.id == id).unwrap().track;
        assert!(all.iter().all(|c| c.id == copy || c.track < track(copy)), "the copy is not on top: {all:?}");
    }

    #[test]
    fn a_part_that_is_shown_backwards_or_fast_is_still_a_part() {
        let mut s = Session::default();
        s.execute("file.newSequence", json!({"name": "Test", "width": 1280, "height": 720, "fps": 30})).unwrap();
        let item = s.execute("file.newColorMatte", json!({"color": "#808080", "seconds": 4.0})).unwrap()["item"].clone();
        let id = s.execute("timeline.place", json!({"item": item, "track": "V1", "time": 0})).unwrap()["clips"][0].as_u64().unwrap();
        let seeing::Stretch { from, to, .. } = seeing::shown(find(&s.project, id).unwrap().1);
        assert!(from == 0.0 && (to - 4.0).abs() < 0.05);
    }
}
