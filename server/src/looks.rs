//! Looks and titles that are kept under a name, for every project: the effects of a clip, or a
//! whole title with its design and movement.

use std::path::PathBuf;
use std::sync::Arc;

use filmcraft_engine::project::{ItemKind, TrackItem, graphic};
use filmcraft_engine::{EngineError, Session};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::design::ticks;
use crate::engine::{Engine, TICKS_PER_SECOND, round};
use crate::error::{AppError, Result};
use crate::recipes::{Step, refuse};
use crate::scene::{find, on_a_picture_track};

const MOST: usize = 200;

/// A title as it was saved: the clip itself, and the size of the video it was made for.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Title {
    pub name: String,
    size: [u32; 2],
    clip: TrackItem,
}

fn texts(clip: &TrackItem) -> impl Iterator<Item = &filmcraft_engine::project::EffectInstance> {
    clip.effects.iter().filter(|e| graphic::is_layer(e) && e.param("text").is_some())
}

impl Engine {
    fn titles_file(&self) -> PathBuf {
        self.folders.data.join("titles.json")
    }

    fn titles(&self) -> Vec<Title> {
        crate::files::read(&self.titles_file()).unwrap_or_default()
    }

    pub fn title(&self, name: &str) -> Result<Title> {
        self.titles().into_iter().find(|t| t.name == name).ok_or_else(|| AppError::not_found("There is no saved title with that name"))
    }

    pub async fn looks(self: &Arc<Self>) -> Result<Value> {
        let looks = self.with(|s| Ok(s.presets.user.iter().map(|p| {
            let effects: Vec<&str> = p.effects.iter().map(|e| e.def().map_or(e.effect.as_str(), |d| d.name)).collect();
            json!({"name": p.name, "kind": "look", "effects": effects})
        }).collect::<Vec<_>>())).await?;
        let titles = self.titles().into_iter().map(|t| {
            json!({"name": t.name, "kind": "title", "seconds": round(t.clip.duration.0 as f64 / TICKS_PER_SECOND), "width": t.size[0], "height": t.size[1], "texts": texts(&t.clip).count()})
        });
        Ok(looks.into_iter().chain(titles).collect())
    }

    /// Keep a clip's effects, or a whole title, under a name.
    pub async fn save_look(self: &Arc<Self>, clip: u64, name: &str) -> Result<Value> {
        let name = name.trim().to_string();
        if name.is_empty() || name.chars().count() > 60 || name.chars().any(char::is_control) {
            return Err(AppError::bad("Give it a name of 1 to 60 characters"));
        }
        let known = self.looks().await?;
        let known = known.as_array().map_or(&[][..], Vec::as_slice);
        if known.iter().any(|l| l["name"].as_str().is_some_and(|n| n.eq_ignore_ascii_case(&name))) {
            return Err(AppError::bad(format!("There is already something saved as \u{201c}{name}\u{201d}. Choose another name.")));
        }
        if known.len() >= MOST {
            return Err(AppError::bad(format!("At most {MOST} looks can be kept. Delete one first.")));
        }
        let mut titles = self.titles();
        let file = self.titles_file();
        self.with(move |s| {
            let project = s.project.clone();
            let (sequence, item) = find(&project, clip).ok_or_else(on_a_picture_track)?;
            if project.item(item.item).is_some_and(|i| matches!(i.kind, ItemKind::Graphic { .. })) {
                titles.push(Title { name, size: [sequence.settings.width, sequence.settings.height], clip: item.clone() });
                return crate::files::save(&file, &titles);
            }
            if s.presets.find(&name).is_some() {
                return Err(AppError::bad("The engine has a look with this name. Choose another one."));
            }
            let extra = || item.effects.iter().enumerate().filter(|(_, e)| e.def().is_none_or(|d| !d.intrinsic));
            // what follows a face or a person in this footage would be in the wrong place in another
            let free: Vec<usize> = extra().filter(|(_, e)| crate::seeing::needs(&e.effect).is_none() && e.masks.iter().all(|m| m.path.keyframes.is_empty())).map(|(i, _)| i).collect();
            if free.is_empty() {
                return Err(AppError::bad(if extra().next().is_some() {
                    "What is on this clip follows its own footage, so it can't be kept for others. Use the same technique on the other clip."
                } else {
                    "This clip has no colour or effects to keep"
                }));
            }
            s.execute("presets.save", json!({"clip": clip, "name": name, "effects": free}))?;
            Ok(())
        })
        .await?;
        self.looks_now().await
    }

    pub async fn delete_look(self: &Arc<Self>, name: String) -> Result<Value> {
        let mut titles = self.titles();
        let before = titles.len();
        titles.retain(|t| t.name != name);
        if titles.len() < before {
            crate::files::save(&self.titles_file(), &titles)?;
        } else {
            self.with(move |s| Ok(s.execute("presets.delete", json!({"name": name}))?)).await?;
        }
        self.looks_now().await
    }

    /// The looks after a change, for every open window too.
    async fn looks_now(self: &Arc<Self>) -> Result<Value> {
        let looks = self.looks().await?;
        self.announce(json!({"type": "looks", "looks": looks}));
        Ok(looks)
    }
}

/// Give clips a saved look, on top of what they have.
pub fn apply(s: &mut Session, clips: &[u64], name: &str) -> Step<Value> {
    if !s.presets.user.iter().any(|p| p.name == name) {
        return Err(refuse("There is no saved look with that name"));
    }
    crate::recipes::chosen(s, clips)?;
    s.execute("presets.apply", json!({"preset": name, "clips": clips}))
}

/// A saved title again, with its design and movement and with other words.
pub fn place(s: &mut Session, title: &Title, start: f64, words: &[String]) -> Step<Value> {
    if !(0.0..=36_000.0).contains(&start) {
        return Err(refuse("Give a start of 0 or more"));
    }
    let count = texts(&title.clip).count();
    if words.len() > count {
        return Err(refuse(&format!("This title has {count} texts, so give at most that many")));
    }
    let shape = &s.active_sequence().ok_or(EngineError::NoSequence)?.settings;
    if [shape.width, shape.height] != title.size {
        return Err(refuse(&format!("This title was made for a video of {} × {}. Make one in this shape and save it too.", title.size[0], title.size[1])));
    }
    let made = s.execute("graphics.newText", json!({"text": "Title", "newClip": true, "time": ticks(start), "seconds": title.clip.duration.0 as f64 / TICKS_PER_SECOND}))?;
    let id = made["clip"].as_u64().ok_or_else(|| refuse("The title could not be added"))?;
    s.edit("Add a saved title", |project, state| {
        let sequence = state.active_sequence.and_then(|q| project.sequence_mut(q)).ok_or(EngineError::NoSequence)?;
        let clip = sequence.video_tracks.iter_mut().flat_map(|t| &mut t.items).find(|c| c.id.0 == id).ok_or_else(|| refuse("The title could not be added"))?;
        *clip = TrackItem { id: clip.id, item: clip.item, start: clip.start, duration: clip.duration, link: None, group: None, ..title.clip.clone() };
        Ok(())
    })?;
    let layers: Vec<usize> = title.clip.effects.iter().filter(|e| graphic::is_layer(e)).enumerate().filter(|(_, e)| e.param("text").is_some()).map(|(i, _)| i).collect();
    for (layer, words) in layers.into_iter().zip(words) {
        s.execute("graphics.setText", json!({"clip": id, "layer": layer, "text": words}))?;
    }
    Ok(json!({"clip": id}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::NewProject;
    use crate::materials::Kind;
    use crate::recipes::Recipe;
    use filmcraft_engine::render::Vec2;
    use filmcraft_engine::project::ParamValue;
    use filmcraft_engine::project::mask::{Mask, MaskPath};

    async fn recipe(engine: &Arc<Engine>, request: Value) -> Result<Value> {
        crate::mcp::run_recipe(engine, None, serde_json::from_value::<Recipe>(request).unwrap()).await
    }

    /// A picture with detail everywhere.
    fn photo() -> Vec<u8> {
        let mut image = filmcraft_engine::render::Image::new(640, 360);
        for (i, px) in image.px.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let (x, y) = ((i % 640) / 24, (i / 640) / 24);
            let v = ((x * 7 + y * 13 + x * y) % 11) as f32 / 11.0;
            *px = [v, 1.0 - v, 0.3, 1.0];
        }
        crate::engine::jpeg(&image).unwrap()
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn looks_and_titles_come_back_and_a_locked_picture_stays() {
        let data = std::env::temp_dir().join(format!("vframes-looks-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        let engine = Engine::open(&data).unwrap();
        engine.new_project(NewProject { name: "Reel".into(), width: 640, height: 360, fps: 30.0 }).await.unwrap();
        let file = data.join("Room.jpg");
        std::fs::write(&file, photo()).unwrap();
        let item = engine.add_material(file, Kind::Image).await.unwrap()["item"].as_u64().unwrap();
        let mut ids = Vec::new();
        for _ in 0..2 {
            ids.push(recipe(&engine, json!({"recipe": "place", "item": item})).await.unwrap()["added"][0].as_u64().unwrap());
        }
        let (one, two) = (ids[0], ids[1]);

        // a look
        assert!(engine.save_look(one, "Warm").await.unwrap_err().message.contains("no colour"));
        engine.with(move |s| Ok(s.execute("effects.apply", json!({"clips": [one], "effect": "film_grain"}))?)).await.unwrap();
        assert_eq!(engine.save_look(one, " Warm ").await.unwrap()[0]["name"], "Warm");
        assert!(engine.save_look(one, "warm").await.is_err(), "nothing is replaced by accident");
        recipe(&engine, json!({"recipe": "look", "clips": [two], "name": "Warm"})).await.unwrap();
        assert!(recipe(&engine, json!({"recipe": "look", "clips": [two], "name": "Cold"})).await.is_err());
        let effects = |id: u64| { let project = engine.snapshot().0; find(&project, id).unwrap().1.effects.iter().filter(|e| e.effect == "film_grain").count() };
        assert_eq!((effects(one), effects(two)), (1, 1));

        // a light that follows a face stays with its own footage
        engine
            .with(move |s| {
                s.execute("effects.apply", json!({"clips": [one], "effect": "lumetri"}))?;
                s.edit("Light", |project, state| {
                    let clip = state.active_sequence.and_then(|q| project.sequence_mut(q)).unwrap().video_tracks[0].items.iter_mut().find(|c| c.id.0 == one).unwrap();
                    let path = |x: f64| MaskPath::ellipse(Vec2::new(x, 90.0), Vec2::new(40.0, 50.0));
                    let mut mask = Mask::new("Face", path(100.0));
                    mask.path.put_keyframe(filmcraft_engine::time::Tick(0), ParamValue::Path(path(100.0)));
                    clip.effects.iter_mut().find(|e| e.effect == "lumetri").unwrap().masks.push(mask);
                    Ok(())
                })?;
                Ok(())
            })
            .await
            .unwrap();
        let kept = engine.save_look(one, "No light").await.unwrap();
        assert_eq!(kept.as_array().unwrap().iter().find(|l| l["name"] == "No light").unwrap()["effects"].as_array().unwrap().len(), 1);
        engine.delete_look("No light".into()).await.unwrap();

        // a title follows something in a picture that is moved
        for (time, x) in [(0i64, 320), (ticks(1.0), 420)] {
            engine.with(move |s| Ok(s.execute("effects.setParam", json!({"clip": one, "effect": "motion", "param": "position", "value": [x, 180], "time": time, "keyframe": true, "interp": "linear"}))?)).await.unwrap();
        }
        let banner = recipe(&engine, json!({"recipe": "lower_third", "title": "Asha", "subtitle": "Baker", "start": 0.0, "seconds": 1.5})).await.unwrap()["results"]["clip"].as_u64().unwrap();
        engine.save_look(banner, "Name").await.unwrap();
        recipe(&engine, json!({"recipe": "follow_object", "clip": banner, "at": [0.4, 0.4], "size": 0.3})).await.unwrap();
        let project = engine.snapshot().0;
        let clip = find(&project, banner).unwrap().1;
        let place = |second: f64| clip.effects.iter().find(|e| e.effect == "motion").unwrap().param("position").unwrap().value_at(clip.effect_time_at(filmcraft_engine::time::Tick(ticks(second)))).as_vec2().unwrap().x;
        assert!((place(0.5) - place(0.0) - 50.0).abs() < 1.5 && (place(1.3) - place(0.0) - 100.0).abs() < 1.5, "{} {} {}", place(0.0), place(0.5), place(1.3));

        // the title again, with other words, after a new start
        let later = json!({"recipe": "saved_title", "name": "Name", "start": 3.0, "texts": ["Ravi", "Miller"]});
        let again = recipe(&engine, later).await.unwrap()["results"]["clip"].as_u64().unwrap();
        let project = engine.snapshot().0;
        let (was, now) = (find(&project, banner).unwrap().1, find(&project, again).unwrap().1);
        assert_eq!((now.effects.len(), now.duration), (was.effects.len(), was.duration));
        let words: Vec<String> = texts(now).map(|e| format!("{:?}", e.param("text").unwrap().value)).collect();
        assert!(words[0].contains("Ravi") && words[1].contains("Miller"), "{words:?}");
        assert!(recipe(&engine, json!({"recipe": "saved_title", "name": "Name", "start": 3.0, "texts": ["1", "2", "3"]})).await.is_err());

        // the lock
        let edit = |id: &str, params: Value| engine.edit(serde_json::from_value(json!({"label": "Test", "edits": [{"id": id, "params": params}]})).unwrap());
        engine.lock_picture(true).await.unwrap();
        assert_eq!(engine.state().await.unwrap()["pictureLocked"], true);
        let shift = json!({"moves": [{"clip": two, "track": "V1", "time": ticks(8.0)}]});
        for (id, params) in [("timeline.move", shift.clone()), ("timeline.delete", json!({"clips": [one], "ripple": false})), ("timeline.razor", json!({"time": ticks(1.0)}))] {
            assert!(edit(id, params).await.unwrap_err().message.contains("locked"), "{id}");
        }
        assert!(recipe(&engine, json!({"recipe": "place", "item": item})).await.is_err());
        recipe(&engine, json!({"recipe": "saved_title", "name": "Name", "start": 6.0})).await.unwrap();
        edit("effects.apply", json!({"clips": [two], "effect": "gaussian_blur"})).await.unwrap();
        engine.lock_picture(false).await.unwrap();
        edit("timeline.move", shift).await.unwrap();
        engine.lock_picture(true).await.unwrap();
        let undo = || engine.command(serde_json::from_value(json!({"id": "edit.undo", "params": {}})).unwrap());
        assert!(undo().await.unwrap_err().message.contains("locked"));
        assert_eq!(find(&engine.snapshot().0, two).unwrap().1.start.0, ticks(8.0), "undo was taken back");

        // everything is there again in the next session
        engine.delete_look("Warm".into()).await.unwrap();
        drop(engine);
        let engine = Engine::open(&data).unwrap();
        engine.open_last().await;
        let looks = engine.looks().await.unwrap();
        assert_eq!((looks.as_array().unwrap().len(), looks[0]["name"].as_str(), looks[0]["texts"].as_u64()), (1, Some("Name"), Some(2)));
        assert_eq!(engine.state().await.unwrap()["pictureLocked"], true);
        std::fs::remove_dir_all(data).unwrap();
    }
}
