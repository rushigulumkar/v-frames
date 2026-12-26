//! The whole-edit check: looks at the timeline before anything is rendered and names what a
//! careful editor would fix first. It never changes the project.

use filmcraft_engine::Session;
use filmcraft_engine::project::effect::CONTROLLER;
use filmcraft_engine::project::graphic::LayerContent;
use filmcraft_engine::project::{ItemId, ItemKind};
use filmcraft_render::graphic_clip::{item_layer_specs, layer_quad};
use serde_json::{Value, json};

use crate::engine::{TICKS_PER_SECOND, round};
use crate::error::Result;
use crate::notes::Notes;
use crate::shots;

/// A vertical video that shows the same picture for longer than this loses people.
const LONGEST_STILL: f64 = 6.0;
/// People decide whether to stay within the first seconds.
const HOOK: f64 = 2.0;

struct Shown {
    item: u64,
    track: usize,
    start: f64,
    end: f64,
    text: bool,
    moves: bool,
}

/// A clip with words on it.
struct Words {
    track: usize,
    start: f64,
    end: f64,
    text: String,
    /// Left, top, right and bottom, early, halfway and late in the clip. The frame goes from 0 to 1.
    boxes: [[f64; 4]; 3],
}

impl Words {
    /// Too short to read. Captions word by word and lines that build up are quick on purpose.
    fn hasty(&self, all: &[Self]) -> bool {
        let long = 0.5 + 0.15 * self.text.split_whitespace().count().min(20) as f64;
        let next_to = |o: &Self| o.track == self.track && ((o.end - self.start).abs() < 0.1 || (o.start - self.end).abs() < 0.1);
        let builds_up = |o: &Self| o.start < self.start && (o.end - self.end).abs() < 0.1;
        self.end - self.start < long - 1e-6 && !all.iter().any(|o| next_to(o) || builds_up(o))
    }

    /// Part of it is outside the picture, and it isn't on its way through.
    fn cut_off(&self) -> bool {
        let [early, _, late] = &self.boxes;
        let still = early.iter().zip(late).all(|(a, b)| (a - b).abs() < 0.02);
        still && self.boxes.iter().all(|b| b[0] < -0.01 || b[1] < -0.01 || b[2] > 1.01 || b[3] > 1.01)
    }

    fn short(&self) -> String {
        let line = self.text.split_whitespace().collect::<Vec<_>>().join(" ");
        if line.chars().count() > 40 { format!("{}…", line.chars().take(40).collect::<String>().trim_end()) } else { line }
    }
}

pub fn run(s: &mut Session, notes: &Notes) -> Result<Value> {
    let sequence = s.execute("sequence.inspect", json!({}))?;
    let size = |side: &str| sequence["settings"][side].as_f64().unwrap_or(1.0).max(1.0);
    let vertical = size("height") > size("width");
    let shown = shown(&sequence);
    let texts = texts(s);
    let end = shown.iter().map(|c| c.end).fold(0.0, f64::max);
    let mut found = Vec::new();
    let mut add = |level: &str, about: &str, text: String, second: Option<f64>| found.push(json!({"level": level, "about": about, "text": text, "second": second.map(round)}));
    if shown.is_empty() {
        add("fail", "Picture", "There is no picture on the timeline yet".into(), None);
        return Ok(json!({"result": "fail", "findings": found}));
    }

    let frame = s.sequence_rate().tick_of(1).0 as f64 / TICKS_PER_SECOND;
    for (from, to) in gaps(&shown, sequence["duration"].as_f64().unwrap_or(0.0) / TICKS_PER_SECOND).into_iter().filter(|(a, b)| b - a > frame / 2.0) {
        add("fail", "Black gap", format!("Nothing is shown from {} to {} seconds", round(from), round(to)), Some(from));
    }

    // a progress bar or a title can hide that there is no picture under it
    let main: Vec<(f64, f64)> = shown.iter().filter(|c| c.track == 0 && !c.text).map(|c| (c.start, c.end)).collect();
    if !main.is_empty() {
        for (from, to) in empty(main, end).into_iter().filter(|(from, to)| to - from > 0.5 && shown.iter().any(|c| c.start < *to && c.end > *from)) {
            add("look", "Empty main track", format!("V1 is empty from {} to {} seconds. Make sure what is above it fills the picture, or people see black.", round(from), round(to)), Some(from));
        }
    }

    let mut base: Vec<&Shown> = shown.iter().filter(|c| c.track == 0).collect();
    base.sort_by(|a, b| a.start.total_cmp(&b.start));
    for (i, clip) in base.iter().enumerate() {
        // pieces of a speed ramp are short on purpose and all come from one file
        let same = |other: Option<&&Shown>| other.is_some_and(|o| o.item == clip.item);
        let alone = !same(i.checked_sub(1).and_then(|j| base.get(j))) && !same(base.get(i + 1));
        if clip.end - clip.start < 0.12 && alone && !clip.text {
            add("look", "Flash", format!("A clip is only {} seconds long and will look like a flash", round(clip.end - clip.start)), Some(clip.start));
        }
    }

    let words = s.execute("transcript.inspect", json!({})).ok().and_then(|t| t["words"].as_array().map(Vec::len)).unwrap_or(0);
    let caption_track = s.active_sequence().is_some_and(|q| q.caption_tracks.iter().any(|t| !t.captions.is_empty()));
    if words > 5 && !caption_track && shown.iter().filter(|c| c.text).count() < words / 6 {
        add("look", "Captions", "People speak, but there are no captions. Many people watch without sound.".into(), None);
    }
    for t in &texts {
        if t.hasty(&texts) {
            add("look", "Reading time", format!("\"{}\" is on screen for only {} seconds, too short to read", t.short(), round(t.end - t.start)), Some(t.start));
        }
        if t.cut_off() {
            add("look", "Text cut off", format!("Part of \"{}\" is outside the picture", t.short()), Some(t.start));
        }
    }
    if vertical {
        if end > HOOK && !shown.iter().any(|c| c.start < HOOK && (c.text || c.track > 0 || c.moves)) {
            add("look", "Opening", "The first 2 seconds have only plain footage. A headline or a quick move gives people a reason to stay.".into(), Some(0.0));
        }
        let mut changes: Vec<f64> = shown.iter().flat_map(|c| [c.start, c.end]).chain([0.0, end]).collect();
        changes.sort_by(f64::total_cmp);
        for pair in changes.windows(2).filter(|p| p[1] - p[0] > LONGEST_STILL) {
            if !shown.iter().any(|c| c.moves && c.start <= pair[0] && c.end >= pair[1]) {
                add("look", "Pace", format!("Nothing changes for {} seconds. Add a cut, a closer view or a graphic.", round(pair[1] - pair[0])), Some(pair[0]));
            }
        }
        for clip in texts.iter().filter(|t| !(0.08..=0.8).contains(&f64::midpoint(t.boxes[1][1], t.boxes[1][3]))) {
            add("look", "Safe area", "Text sits where the apps draw their buttons and description".into(), Some(clip.start));
        }
    }

    if let Some(plan) = notes.plan.as_ref().filter(|p| p.shots.iter().any(|shot| shot.item.is_some())) {
        let found = shots::compare(s, plan)?;
        for shot in found["shots"].as_array().into_iter().flatten() {
            let what = match shot["state"].as_str() {
                Some("missing") => "is not in the video",
                Some("other part") => "shows another part of the material than planned",
                _ => continue,
            };
            add("look", "Plan", format!("Shot {} of the plan {what}", shot["shot"]), shot["at"].as_f64().or(shot["planned"].as_f64()));
        }
    }

    let mut used: Vec<u64> = ["video", "audio"].iter().flat_map(|kind| items(&sequence[*kind])).collect();
    used.sort_unstable();
    used.dedup();
    let project = filmcraft_engine::commands::inspect_project(s);
    let mut credits = std::collections::BTreeSet::new();
    for item in used {
        let Some((name, file)) = material(&project["root"], item) else { continue };
        if !file {
            continue;
        }
        if s.source(ItemId(item)).is_none() {
            add("fail", "Missing file", format!("{name} can't be opened"), None);
        }
        match notes.sources.get(&item) {
            Some(source) if !source.licence.trim().is_empty() || !source.origin.trim().is_empty() => {
                if source.made_with_ai {
                    add("look", "AI label", format!("{name} was made with AI. Turn on the app's AI label when you post."), None);
                }
                let note = format!("{}. {}", source.origin, source.licence);
                if let Some(why) = crate::voice::left_out(&note) {
                    add("look", "Licence", format!("Make {name} again with another voice: {why}"), None);
                }
                credits.extend(crate::voice::credit(&note));
            }
            _ => add("look", "Licence", format!("Nobody noted where {name} comes from, or that you may use it"), None),
        }
    }
    for credit in &credits {
        add("look", "Credit", format!("Write this in the description of the post: {credit}"), None);
    }
    let found = json!(found);
    Ok(json!({"result": worst(&found), "findings": found, "credits": credits}))
}

/// The level of the most serious finding.
pub fn worst(found: &Value) -> &'static str {
    ["fail", "look"].into_iter().find(|level| found.as_array().into_iter().flatten().any(|f| f["level"] == *level)).unwrap_or("pass")
}

/// The words that are partly outside the picture, with their left, top, right and bottom in pixels.
pub fn text_outside(s: &Session) -> Vec<Value> {
    let Some((w, h)) = s.active_sequence().map(|q| (f64::from(q.settings.width), f64::from(q.settings.height))) else { return Vec::new() };
    let place = |b: &[f64; 4]| [b[0] * w, b[1] * h, b[2] * w, b[3] * h].map(f64::round);
    texts(s).iter().filter(|t| t.cut_off()).map(|t| json!({"text": t.short(), "second": round(t.start), "box": place(&t.boxes[1])})).collect()
}

/// The clips with words on them, and where the words really are in the picture.
fn texts(s: &Session) -> Vec<Words> {
    let Some(seq) = s.active_sequence() else { return Vec::new() };
    let frame = (seq.settings.width, seq.settings.height);
    let mut all = Vec::new();
    for (track, t) in seq.video_tracks.iter().enumerate().filter(|(_, t)| t.enabled) {
        for clip in t.items.iter().filter(|c| c.enabled) {
            let canvas = match s.project.item(clip.item).map(|i| &i.kind) {
                Some(ItemKind::Graphic { width, height, .. }) => (*width, *height),
                _ => frame,
            };
            let mut text = String::new();
            let boxes = [0.25, 0.5, 0.75].map(|part| {
                let mut at = clip.start;
                at.0 += (clip.duration.0 as f64 * part) as i64;
                let at = clip.effect_time_at(at);
                let place = filmcraft_render::motion_matrix(seq, clip, canvas, None, at);
                let mut found = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
                text.clear();
                for (_, layer) in item_layer_specs(clip, at, canvas).iter().filter(|(_, l)| l.enabled) {
                    let LayerContent::Text(words) = &layer.content else { continue };
                    if words.text.trim().is_empty() {
                        continue;
                    }
                    text = format!("{text} {}", words.text);
                    for corner in layer_quad(layer).map(|p| place.apply(p)) {
                        let (x, y) = (corner.x / f64::from(frame.0.max(1)), corner.y / f64::from(frame.1.max(1)));
                        found = [found[0].min(x), found[1].min(y), found[2].max(x), found[3].max(y)];
                    }
                }
                found
            });
            if !text.is_empty() {
                let second = |t: i64| t as f64 / TICKS_PER_SECOND;
                all.push(Words { track, start: second(clip.start.0), end: second(clip.end().0), text, boxes });
            }
        }
    }
    all
}

fn shown(sequence: &Value) -> Vec<Shown> {
    let seconds = |v: &Value| v.as_f64().unwrap_or(0.0) / TICKS_PER_SECOND;
    let mut all = Vec::new();
    for (track, t) in sequence["video"].as_array().into_iter().flatten().enumerate() {
        for c in t["items"].as_array().into_iter().flatten().filter(|c| c["enabled"] != false) {
            let effects = || c["effects"].as_array().into_iter().flatten();
            // it moves other clips and shows nothing
            if effects().any(|e| e["effect"] == CONTROLLER) {
                continue;
            }
            all.push(Shown {
                item: c["item"].as_u64().unwrap_or_default(),
                track,
                start: seconds(&c["start"]),
                end: seconds(&c["end"]),
                text: effects().any(|e| e["effect"] == "graphic_text"),
                moves: effects().any(|e| e["params"].as_object().is_some_and(|p| p.values().any(|v| v["keyframes"].as_u64().unwrap_or(0) > 1))),
            });
        }
    }
    all
}

/// The stretches before `end` where no clip is shown.
fn gaps(shown: &[Shown], end: f64) -> Vec<(f64, f64)> {
    empty(shown.iter().map(|c| (c.start, c.end)).collect(), end)
}

/// The stretches before `end` that none of the parts covers.
fn empty(mut parts: Vec<(f64, f64)>, end: f64) -> Vec<(f64, f64)> {
    parts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (mut found, mut at) = (Vec::new(), 0.0f64);
    for (from, to) in parts {
        if from > at {
            found.push((at, from));
        }
        at = at.max(to);
    }
    if end > at {
        found.push((at, end));
    }
    found
}

fn items(tracks: &Value) -> Vec<u64> {
    tracks.as_array().into_iter().flatten().flat_map(|t| t["items"].as_array().into_iter().flatten()).filter_map(|c| c["item"].as_u64()).collect()
}

/// A material's name, and whether it is a file of its own rather than something made here.
fn material(bin: &Value, item: u64) -> Option<(String, bool)> {
    let folders: Vec<&str> = crate::materials::Kind::ALL.iter().map(|k| k.bin()).collect();
    for child in bin["children"].as_array().into_iter().flatten() {
        if child["item"] == item {
            return Some((child["name"].as_str().unwrap_or("A file").to_string(), folders.iter().any(|f| bin["name"] == *f)));
        }
        if let Some(found) = material(child, item) {
            return Some(found);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn about(report: &Value) -> Vec<&str> {
        report["findings"].as_array().unwrap().iter().map(|f| f["about"].as_str().unwrap()).collect()
    }

    #[test]
    fn an_empty_timeline_fails() {
        let mut s = Session::default();
        s.execute("file.newSequence", json!({"name": "Test", "width": 1080, "height": 1920, "fps": 30})).unwrap();
        assert_eq!(run(&mut s, &Notes::default()).unwrap()["result"], "fail");
    }

    #[test]
    fn gaps_low_text_and_a_slow_pace_are_found() {
        let mut s = Session::default();
        s.execute("file.newSequence", json!({"name": "Test", "width": 1080, "height": 1920, "fps": 30})).unwrap();
        let matte = s.execute("file.newColorMatte", json!({"color": "#808080", "seconds": 10.0})).unwrap()["item"].clone();
        s.execute("timeline.place", json!({"item": matte, "track": "V1", "time": 0})).unwrap();
        let plain = run(&mut s, &Notes::default()).unwrap();
        assert_eq!(about(&plain), ["Opening", "Pace"]);
        s.execute("graphics.newText", json!({"text": "Low", "position": [540, 1800], "newClip": true, "frame": 330, "seconds": 1.0})).unwrap();
        let more = run(&mut s, &Notes::default()).unwrap();
        assert!(!about(&plain).contains(&"Empty main track") && about(&more).contains(&"Empty main track"), "text over black was not named: {more}");
        assert!(about(&more).contains(&"Black gap") && about(&more).contains(&"Safe area"), "{more}");
        assert_eq!(more["result"], "fail");
    }

    #[test]
    fn text_that_is_cut_off_or_too_quick_is_found() {
        let mut s = Session::default();
        s.execute("file.newSequence", json!({"name": "Test", "width": 1280, "height": 720, "fps": 30})).unwrap();
        let mut text = |words: &str, at: [i64; 2], frame: i64, seconds: f64| {
            let made = json!({"text": words, "position": at, "size": 80, "newClip": true, "frame": frame, "seconds": seconds});
            s.execute("graphics.newText", made).unwrap()["clip"].as_u64().unwrap()
        };
        text("Fine", [200, 300], 0, 2.0);
        text("Too quick to read", [200, 300], 90, 0.4);
        let moved = text("Runs out of the picture", [700, 300], 150, 3.0);
        // words that follow each other are captions
        for (i, word) in ["one", "two", "three"].into_iter().enumerate() {
            text(word, [200, 300], 300 + 9 * i as i64, 0.3);
        }
        let named = |s: &mut Session| {
            let report = run(s, &Notes::default()).unwrap();
            let all = report["findings"].as_array().unwrap().clone();
            all.into_iter().filter(|f| ["Reading time", "Text cut off"].contains(&f["about"].as_str().unwrap())).collect::<Vec<_>>()
        };
        let found = named(&mut s);
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(found[0]["about"] == "Reading time" && found[0]["text"].as_str().unwrap().contains("Too quick"), "{found:?}");
        assert!(found[1]["about"] == "Text cut off" && found[1]["second"] == 5.0, "{found:?}");
        assert_eq!(text_outside(&s)[0]["text"], "Runs out of the picture");
        // the place of the whole clip counts too
        s.execute("effects.setParam", json!({"clip": moved, "effect": "motion", "param": "position", "value": [40, 360]})).unwrap();
        assert_eq!(named(&mut s).len(), 1);
        assert!(text_outside(&s).is_empty());
    }
}
