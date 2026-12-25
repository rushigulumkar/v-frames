//! The whole-edit check: looks at the timeline before anything is rendered and names what a
//! careful editor would fix first. It never changes the project.

use filmcraft_engine::Session;
use filmcraft_engine::project::ItemId;
use filmcraft_engine::project::effect::CONTROLLER;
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
    /// Where text sits, from 0 at the top to 1 at the bottom.
    height: Option<f64>,
    moves: bool,
}

pub fn run(s: &mut Session, notes: &Notes) -> Result<Value> {
    let sequence = s.execute("sequence.inspect", json!({}))?;
    let size = |side: &str| sequence["settings"][side].as_f64().unwrap_or(1.0).max(1.0);
    let vertical = size("height") > size("width");
    let shown = shown(&sequence, size("height"));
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
    let texts = shown.iter().filter(|c| c.text).count();
    if words > 5 && !caption_track && texts < words / 6 {
        add("look", "Captions", "People speak, but there are no captions. Many people watch without sound.".into(), None);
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
        for clip in shown.iter().filter(|c| c.height.is_some_and(|h| !(0.08..=0.8).contains(&h))) {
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

fn shown(sequence: &Value, high: f64) -> Vec<Shown> {
    let seconds = |v: &Value| v.as_f64().unwrap_or(0.0) / TICKS_PER_SECOND;
    let mut all = Vec::new();
    for (track, t) in sequence["video"].as_array().into_iter().flatten().enumerate() {
        for c in t["items"].as_array().into_iter().flatten().filter(|c| c["enabled"] != false) {
            let effects = || c["effects"].as_array().into_iter().flatten();
            // it moves other clips and shows nothing
            if effects().any(|e| e["effect"] == CONTROLLER) {
                continue;
            }
            let text = effects().find(|e| e["effect"] == "graphic_text");
            all.push(Shown {
                item: c["item"].as_u64().unwrap_or_default(),
                track,
                start: seconds(&c["start"]),
                end: seconds(&c["end"]),
                text: text.is_some(),
                height: text.and_then(|t| down(t["params"]["position"]["value"].as_str()?)).map(|y| y / high),
                moves: effects().any(|e| e["params"].as_object().is_some_and(|p| p.values().any(|v| v["keyframes"].as_u64().unwrap_or(0) > 1))),
            });
        }
    }
    all
}

/// The engine shows a place as `Vec2(Vec2 { x: 1.0, y: 2.0 })`.
fn down(shown: &str) -> Option<f64> {
    shown.split("y: ").nth(1)?.split([' ', '}', ',', ')']).next()?.parse().ok().filter(|y: &f64| y.is_finite())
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
    fn places_are_read() {
        assert_eq!(down("Vec2(Vec2 { x: 540.0, y: 1800.5 })"), Some(1800.5));
        assert_eq!(down("Vec2(Vec2 { x: NaN, y: NaN })"), None);
    }
}
