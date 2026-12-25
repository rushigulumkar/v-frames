//! An earlier version of the open project beside the one there is now: the same moment of both, and
//! what is different.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, PoisonError};

use filmcraft_engine::{MediaPool, Services, Session};
use filmcraft_engine::project::{ItemId, Project, TrackItem};
use filmcraft_engine::render::{self, RenderOptions};
use filmcraft_engine::time::Tick;
use serde_json::{Value, json};

use crate::engine::{Engine, TICKS_PER_SECOND, jpeg, name_of, project_path, round};
use crate::error::{AppError, Result};
use crate::files;

/// Differences that are named one by one.
const MOST: usize = 40;

/// An earlier version, open beside the project. Nothing can edit it.
pub struct Past {
    /// The file it was kept in.
    file: PathBuf,
    project: Arc<Project>,
    media: Arc<MediaPool>,
    services: Arc<dyn Services>,
}

impl Engine {
    /// Open a version of the open project, or give the one that is open already.
    fn past(&self, id: u64) -> Result<Arc<Past>> {
        let name = name_of(&project_path(&self.lock())?);
        let file = self.version_file(&name, id)?;
        let mut open = self.past.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(past) = open.as_ref().filter(|p| p.file == file) {
            return Ok(past.clone());
        }
        // projects name their media from where they are, so the copy lies as deep as they do
        let folder = self.folders.data.join("compare");
        std::fs::create_dir_all(&folder)?;
        let copy = folder.join("version.fcproj");
        files::replace(&copy, &std::fs::read(&file)?)?;
        let mut session = Session::default();
        let opened = session.execute("file.open", json!({"path": copy.to_string_lossy()}));
        let _ = std::fs::remove_file(&copy);
        opened.map_err(|e| AppError::bad(format!("This version can't be opened: {e}")))?;
        let past = Arc::new(Past { file, project: session.project.clone(), media: session.media.clone(), services: session.services.clone() });
        *open = Some(past.clone());
        Ok(past)
    }

    /// One frame of an earlier version as JPEG.
    pub async fn frame_of_version(self: &Arc<Self>, id: u64, time: Option<i64>, width: u32) -> Result<Vec<u8>> {
        self.apart(move |engine| {
            let (sequence, t) = {
                let s = engine.lock();
                (open_sequence(&s)?, s.sequence_rate().snap(time.map_or_else(|| s.playhead(), Tick).max(Tick::ZERO)))
            };
            let past = engine.past(id)?;
            let full = past.project.sequence(sequence).ok_or_else(not_yet)?.settings.width.max(1);
            let options = RenderOptions { scale: (width.clamp(64, 4096) as f32 / full as f32).min(1.0), captions: true, ..Default::default() };
            jpeg(&render::render_sequence(&past.project, sequence, t, options, &past.media.provider(past.project.clone(), past.services.clone())))
        })
        .await
    }

    /// What is different now from an earlier version.
    pub async fn differences(self: &Arc<Self>, id: u64) -> Result<Value> {
        self.apart(move |engine| {
            let past = engine.past(id)?;
            let (now, sequence) = {
                let s = engine.lock();
                (s.project.clone(), open_sequence(&s)?)
            };
            let mut found = differences(&past.project, &now, sequence)?;
            found["id"] = json!(id);
            Ok(found)
        })
        .await
    }
}

fn open_sequence(s: &Session) -> Result<ItemId> {
    s.state.active_sequence.ok_or_else(|| AppError::bad("Open a project first"))
}

fn not_yet() -> AppError {
    AppError::bad("This video did not exist in that version. Open the video you want to compare first.")
}

fn seconds(t: Tick) -> f64 {
    t.0 as f64 / TICKS_PER_SECOND
}

/// Every clip with its track, by its number.
fn clips(project: &Project, sequence: ItemId) -> Result<BTreeMap<u64, (String, TrackItem)>> {
    let sequence = project.sequence(sequence).ok_or_else(not_yet)?;
    let tracks = [("V", &sequence.video_tracks), ("A", &sequence.audio_tracks)];
    Ok(tracks.iter().flat_map(|(kind, all)| all.iter().enumerate().flat_map(move |(i, t)| t.items.iter().map(move |c| (c.id.0, (format!("{kind}{}", i + 1), c.clone()))))).collect())
}

fn differences(then: &Project, now: &Project, sequence: ItemId) -> Result<Value> {
    let (old, new) = (clips(then, sequence)?, clips(now, sequence)?);
    let mut places: Vec<(i64, String)> = Vec::new();
    let (mut added, mut removed, mut moved, mut changed) = (0, 0, 0, 0);
    for (id, (track, clip)) in &old {
        if !new.contains_key(id) {
            removed += 1;
            places.push((clip.start.0, format!("{} on {track} was there before", clip.name)));
        }
    }
    let mut order: Vec<_> = new.iter().collect();
    order.sort_by_key(|(id, (track, clip))| (clip.start, track.clone(), **id));
    // a cut near the start moves everything after it: that is one change, not one for every clip
    let mut shift = 0;
    for (id, (track, clip)) in order {
        let at = clip.start.0;
        let Some((before_track, before)) = old.get(id) else {
            added += 1;
            places.push((at, format!("{} on {track} is new", clip.name)));
            continue;
        };
        let mut said = Vec::new();
        let by = at - before.start.0;
        if by != 0 || track != before_track {
            moved += 1;
        }
        if track != before_track {
            said.push(format!("moved from {before_track} to {track}"));
        }
        if by != shift {
            let far = round((by - shift).abs() as f64 / TICKS_PER_SECOND);
            said.push(format!("starts {far} s {}", if by > shift { "later" } else { "earlier" }));
            shift = by;
        }
        if clip.duration != before.duration {
            said.push(format!("lasts {} s, before {} s", round(seconds(clip.duration)), round(seconds(before.duration))));
        }
        if (clip.source_in, clip.item, clip.speed.to_bits(), clip.reverse) != (before.source_in, before.item, before.speed.to_bits(), before.reverse) && clip.duration == before.duration {
            said.push("shows another part".into());
        }
        if clip.effects != before.effects || clip.enabled != before.enabled || clip.gain_db != before.gain_db {
            said.push("looks or sounds different".into());
        }
        if !said.is_empty() {
            changed += 1;
            places.push((at, format!("{} on {track}: {}", clip.name, said.join(", "))));
        }
    }
    places.sort();
    let more = places.len().saturating_sub(MOST);
    let length = |p: &Project| p.sequence(sequence).map(|q| round(seconds(q.duration())));
    let words = |p: &Project| p.sequence(sequence).map(|q| serde_json::to_value(&q.caption_tracks).unwrap_or_default());
    Ok(json!({
        "seconds": {"then": length(then), "now": length(now)},
        "added": added, "removed": removed, "moved": moved, "changed": changed,
        "captionsChanged": words(then) != words(now),
        "places": places.into_iter().take(MOST).map(|(at, text)| json!({"at": at, "second": round(at as f64 / TICKS_PER_SECOND), "text": text})).collect::<Vec<_>>(),
        "more": more,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::NewProject;

    /// The colour in the middle of a JPEG.
    fn middle(jpeg: &[u8]) -> [u8; 3] {
        let picture = image::load_from_memory(jpeg).unwrap().to_rgb8();
        picture.get_pixel(picture.width() / 2, picture.height() / 2).0
    }

    #[tokio::test]
    async fn an_earlier_version_is_seen_beside_the_one_now() {
        let data = std::env::temp_dir().join(format!("vframes-past-{}", std::process::id()));
        let engine = Engine::open(&data).unwrap();
        engine.new_project(NewProject { name: "Reel".into(), width: 640, height: 360, fps: 25.0 }).await.unwrap();
        // a real file, so that the version has to find its media again
        let picture = data.join("media/red.png");
        image::RgbImage::from_pixel(640, 360, image::Rgb([220, 20, 20])).save(&picture).unwrap();
        let t = |x: f64| (x * TICKS_PER_SECOND) as i64;
        let (red, green) = engine
            .with(move |s| {
                let red = crate::materials::import(s, &picture, crate::materials::Kind::Image)?["item"].as_u64().unwrap();
                let green = s.execute("file.newColorMatte", json!({"color": "#00c000", "seconds": 4.0}))?["item"].as_u64().unwrap();
                for (item, start) in [(red, 0.0), (green, 2.0), (red, 4.0)] {
                    s.execute("timeline.place", json!({"item": item, "track": "V1", "time": t(start), "duration": t(2.0)}))?;
                }
                Ok((red, green))
            })
            .await
            .unwrap();
        engine.keep_open_version("Make it green".into()).await.unwrap();
        let id = engine.versions("Reel").unwrap()[0].id;
        let same = engine.differences(id).await.unwrap();
        assert_eq!((same["places"].as_array().unwrap().len(), same["seconds"]["then"].as_f64(), &same["captionsChanged"]), (0, Some(6.0), &json!(false)));
        // take the first clip out, so the rest comes 2 seconds earlier, and add a new one at the end
        engine
            .with(move |s| {
                let first = clips(&s.project, s.state.active_sequence.unwrap())?.into_iter().find(|(_, (_, c))| c.start.0 == 0).unwrap().0;
                s.execute("timeline.delete", json!({"clips": [first], "ripple": true}))?;
                Ok(s.execute("timeline.place", json!({"item": green, "track": "V1", "time": t(4.0), "duration": t(1.0)}))?)
            })
            .await
            .unwrap();
        let found = engine.differences(id).await.unwrap();
        let said: Vec<_> = found["places"].as_array().unwrap().iter().map(|p| (p["second"].as_f64().unwrap(), p["text"].as_str().unwrap().to_string())).collect();
        assert_eq!((found["added"].as_u64(), found["removed"].as_u64(), found["moved"].as_u64()), (Some(1), Some(1), Some(2)), "{said:?}");
        assert!(said.len() == 3 && said.iter().any(|(at, text)| *at == 0.0 && text.contains("starts 2 s earlier")) && said.iter().any(|(at, text)| *at == 4.0 && text.contains("is new")), "{said:?}");
        assert_eq!((found["seconds"]["then"].as_f64(), found["seconds"]["now"].as_f64()), (Some(6.0), Some(5.0)));
        // the same moment of both
        let then = middle(&engine.frame_of_version(id, Some(t(1.0)), 320).await.unwrap());
        let now = middle(&engine.frame(Some(t(1.0)), 320).await.unwrap());
        assert!(then[0] > 200 && then[1] < 60 && now[1] > 170 && now[0] < 40, "{then:?} {now:?}");
        assert!(engine.frame_of_version(id + 1, None, 320).await.is_err());
        // looking changes nothing, and leaves nothing behind
        assert_eq!((engine.versions("Reel").unwrap().len(), engine.projects().unwrap().len(), red > 0), (1, 1, true));
        assert!(!data.join("compare/version.fcproj").exists());
        engine.close();
        std::fs::remove_dir_all(&data).unwrap();
    }
}
