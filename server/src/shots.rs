//! The plan and the material: does every planned shot have a moment of its own in the footage, and
//! is it in the video?

use filmcraft_engine::Session;
use filmcraft_engine::project::{ItemId, ItemKind, Project, Sequence};
use filmcraft_engine::time::Tick;
use serde_json::{Value, json};

use crate::engine::{TICKS_PER_SECOND, round};
use crate::error::{AppError, Result};
use crate::notes::{Notes, Plan, Shot};

/// Two shots may share this much of a file, in seconds: a cut on movement needs a little.
const SHARED: f64 = 0.3;
/// How far from its planned time a shot may be, in seconds, before it counts as moved.
const MOVED: f64 = 0.5;
/// Moments that are named as still free.
const MOST_FREE: usize = 12;

fn long(shot: &Shot) -> f64 {
    (shot.end - shot.start).max(0.0)
}

/// What is wrong with a plan before anything is edited, and which noted moments it leaves out.
pub fn check(s: &Session, plan: &Plan, notes: &Notes) -> Result<Value> {
    let mut problems = Vec::new();
    let mut add = |shot: usize, text: String| problems.push(json!({"shot": shot + 1, "text": text}));
    let still = |item: u64| s.source(ItemId(item)).is_some_and(|m| m.info().kind == filmcraft_media::MediaKind::Still);
    for (i, shot) in plan.shots.iter().enumerate() {
        if !shot.start.is_finite() || !shot.end.is_finite() || shot.end <= shot.start || shot.start < 0.0 {
            return Err(AppError::bad(format!("Shot {} must end after it starts", i + 1)));
        }
        if let Some(before) = i.checked_sub(1).map(|j| &plan.shots[j]) {
            match shot.start - before.end {
                d if d > 0.05 => add(i, format!("Nothing is planned from {} to {} seconds", round(before.end), round(shot.start))),
                d if d < -0.05 => add(i, format!("It starts {} seconds before shot {i} ends", round(-d))),
                _ => {}
            }
        } else if shot.start > 0.05 {
            add(i, format!("Nothing is planned for the first {} seconds", round(shot.start)));
        }
        let Some(item) = shot.item else {
            if shot.gap.trim().is_empty() {
                add(i, "It has no material. Name the item and the second it starts at, or say in `gap` what is missing and how you will solve it.".into());
            }
            continue;
        };
        let known = s.project.item(ItemId(item)).ok_or_else(|| AppError::bad(format!("Shot {} names item {item}, which is not in this project", i + 1)))?;
        if still(item) {
            continue;
        }
        let whole = known.duration().seconds();
        let from = shot.from.unwrap_or(0.0);
        if shot.from.is_none() {
            add(i, format!("Say at which second of {} it begins", known.name));
        } else if from < 0.0 || from >= whole {
            return Err(AppError::bad(format!("Shot {} begins at second {from} of {}, which is only {} seconds long", i + 1, known.name, round(whole))));
        } else if from + long(shot) > whole + 0.05 {
            add(i, format!("{} has only {} seconds left from there, and the shot needs {}", known.name, round(whole - from), round(long(shot))));
        }
    }
    let used = |shot: &Shot| shot.from.map(|from| (from, from + long(shot)));
    for (i, shot) in plan.shots.iter().enumerate() {
        for (j, other) in plan.shots.iter().enumerate().skip(i + 1).filter(|(_, o)| shot.item.is_some() && o.item == shot.item) {
            let twice = match (used(shot), used(other)) {
                _ if still(shot.item.unwrap_or_default()) => true,
                (Some(a), Some(b)) => a.1.min(b.1) - a.0.max(b.0) > SHARED,
                _ => false,
            };
            if twice {
                add(j, format!("It shows the same as shot {}. Use another moment, unless it should repeat.", i + 1));
            }
        }
    }
    let free = notes.findings.iter().filter(|f| {
        f.item.zip(f.second).is_some_and(|(item, second)| !plan.shots.iter().any(|shot| shot.item == Some(item) && used(shot).is_some_and(|(a, b)| second > a - 0.5 && second < b + 0.5)))
    });
    let free: Vec<Value> = free.take(MOST_FREE).map(|f| json!({"item": f.item, "second": f.second, "text": f.text})).collect();
    let gaps = plan.shots.iter().filter(|shot| shot.item.is_none()).count();
    Ok(json!({"problems": problems, "gaps": gaps, "notUsed": free}))
}

/// One piece of material in the video.
#[derive(Clone, Copy, Debug)]
struct Piece {
    /// The clip on the timeline. For what is in a group, the group.
    clip: u64,
    item: u64,
    start: f64,
    end: f64,
    /// The seconds of the material that are shown, the smaller one first.
    source: (f64, f64),
}

fn seconds(t: Tick) -> f64 {
    t.0 as f64 / TICKS_PER_SECOND
}

/// Every piece of a video, also those in groups, with the time at which they are seen.
fn pieces(project: &Project, sequence: &Sequence, depth: usize) -> Vec<Piece> {
    let mut all = Vec::new();
    for clip in sequence.video_tracks.iter().filter(|t| t.enabled).flat_map(|t| &t.items).filter(|c| c.enabled && !c.is_controller()) {
        let (a, b) = (seconds(clip.source_time_at(clip.start)), seconds(clip.source_time_at(clip.end())));
        let (from, to) = (a.min(b), a.max(b));
        match project.item(clip.item).map(|i| &i.kind) {
            Some(ItemKind::Sequence(inner)) if depth < 3 => {
                let speed = ((to - from) / clip.duration.seconds().max(1e-6)).max(1e-6);
                all.extend(pieces(project, inner, depth + 1).into_iter().filter(|p| p.end > from && p.start < to).map(|p| {
                    let (start, end) = (p.start.max(from), p.end.min(to));
                    let share = (p.source.1 - p.source.0) / (p.end - p.start).max(1e-6);
                    Piece {
                        clip: clip.id.0,
                        item: p.item,
                        start: seconds(clip.start) + (start - from) / speed,
                        end: seconds(clip.start) + (end - from) / speed,
                        source: (p.source.0 + (start - p.start) * share, p.source.1 - (p.end - end) * share),
                    }
                }));
            }
            _ => all.push(Piece { clip: clip.id.0, item: clip.item.0, start: seconds(clip.start), end: seconds(clip.end()), source: (from, to) }),
        }
    }
    all
}

/// Where each planned shot is in the open video.
pub fn compare(s: &Session, plan: &Plan) -> Result<Value> {
    let sequence = s.active_sequence().ok_or_else(|| AppError::bad("Open a project first"))?;
    let still = |item: u64| s.source(ItemId(item)).is_some_and(|m| m.info().kind == filmcraft_media::MediaKind::Still);
    let mut left = pieces(&s.project, sequence, 0);
    let known: Vec<u64> = plan.shots.iter().filter_map(|shot| shot.item).collect();
    let (mut there, mut shots) = (0, Vec::new());
    for (i, shot) in plan.shots.iter().enumerate() {
        let mut row = json!({"shot": i + 1, "planned": shot.start});
        let Some(item) = shot.item else {
            row["state"] = json!("open");
            shots.push(row);
            continue;
        };
        // how much of the planned part is shown; between equals, the nearest in time
        let same = |p: &Piece| match shot.from {
            Some(from) if !still(item) => (p.source.1.min(from + long(shot)) - p.source.0.max(from)) / long(shot).min(p.source.1 - p.source.0).max(0.05),
            _ => 1.0,
        };
        let best = left.iter().enumerate().filter(|(_, p)| p.item == item).max_by(|(_, a), (_, b)| {
            let rank = |p: &Piece| ((same(p).clamp(0.0, 1.0) * 4.0).round(), -(p.start - shot.start).abs());
            let (a, b) = (rank(a), rank(b));
            a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1))
        });
        let Some((at, p)) = best.map(|(at, p)| (at, *p)) else {
            row["state"] = json!("missing");
            shots.push(row);
            continue;
        };
        left.remove(at);
        there += 1;
        let state = if same(&p) < 0.25 {
            "other part"
        } else if (p.start - shot.start).abs() > MOVED {
            "moved"
        } else {
            "there"
        };
        row["state"] = json!(state);
        row["clip"] = json!(p.clip);
        row["at"] = json!(round(p.start));
        row["seconds"] = json!(round(p.end - p.start));
        if ((p.end - p.start) - long(shot)).abs() > MOVED {
            row["plannedSeconds"] = json!(round(long(shot)));
        }
        shots.push(row);
    }
    // shown, but in no shot of the plan
    let footage = |item: u64| s.project.item(ItemId(item)).is_some_and(|i| matches!(i.kind, ItemKind::Media(_)));
    let extra: Vec<Value> = left.iter().filter(|p| footage(p.item) && !known.is_empty()).map(|p| json!({"clip": p.clip, "item": p.item, "at": round(p.start), "seconds": round(p.end - p.start)})).collect();
    Ok(json!({"shots": shots, "inTheVideo": there, "planned": known.len(), "notPlanned": extra}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notes::Finding;
    use crate::recipes::{Recipe, run};

    /// A project with a picture and two "videos": groups of a known length would not do, so the
    /// files are pictures with a length of their own.
    fn footage() -> (Session, Vec<u64>) {
        let mut s = Session::default();
        s.execute("file.newSequence", json!({"name": "Test", "width": 640, "height": 360, "fps": 25})).unwrap();
        let items = ["#ff0000", "#00ff00", "#0000ff"].map(|c| s.execute("file.newColorMatte", json!({"color": c, "seconds": 10.0})).unwrap()["item"].as_u64().unwrap());
        (s, items.to_vec())
    }

    fn shot(start: f64, end: f64, item: Option<u64>, from: Option<f64>) -> Shot {
        Shot { start, end, picture: "Something".into(), item, from, ..Default::default() }
    }

    fn plan(shots: Vec<Shot>) -> Plan {
        Plan { summary: "Test".into(), shots, ..Default::default() }
    }

    fn texts(found: &Value) -> Vec<(u64, String)> {
        found["problems"].as_array().unwrap().iter().map(|p| (p["shot"].as_u64().unwrap(), p["text"].as_str().unwrap().to_string())).collect()
    }

    #[test]
    fn a_plan_with_a_moment_for_every_shot_is_fine() {
        let (s, i) = footage();
        let mut notes = Notes::default();
        for (item, second, text) in [(i[0], 3.0, "used"), (i[1], 8.0, "free")] {
            notes.remember(Finding { item: Some(item), second: Some(second), text: text.into(), ..Default::default() }).unwrap();
        }
        let found = check(&s, &plan(vec![shot(0.0, 2.0, Some(i[0]), Some(2.0)), shot(2.0, 4.0, Some(i[1]), Some(0.0)), shot(4.0, 5.0, Some(i[0]), Some(3.8))]), &notes).unwrap();
        assert_eq!(texts(&found), []);
        assert_eq!(found["notUsed"], json!([{"item": i[1], "second": 8.0, "text": "free"}]));
    }

    #[test]
    fn repeats_holes_and_short_files_are_named() {
        let (s, i) = footage();
        let mut gap = shot(8.0, 9.0, None, None);
        gap.gap = "No picture of the oven. Use a title.".into();
        let bad = plan(vec![shot(0.0, 2.0, Some(i[0]), Some(1.0)), shot(3.0, 6.0, Some(i[1]), Some(9.0)), shot(6.0, 8.0, Some(i[0]), Some(2.0)), gap, shot(9.0, 10.0, None, None), shot(10.0, 11.0, Some(i[2]), None)]);
        let found = check(&s, &bad, &Notes::default()).unwrap();
        let said = texts(&found);
        let about = |shot: u64, part: &str| said.iter().any(|(n, t)| *n == shot && t.contains(part));
        assert!(about(2, "Nothing is planned from 2 to 3") && about(2, "only 1 seconds left") && about(3, "same as shot 1") && about(5, "no material") && about(6, "at which second"), "{said:?}");
        assert_eq!((said.len(), found["gaps"].as_u64()), (5, Some(2)));
        for wrong in [shot(2.0, 2.0, None, None), shot(0.0, 1.0, Some(999_999), None), shot(0.0, 1.0, Some(i[0]), Some(10.0))] {
            assert!(check(&s, &plan(vec![wrong]), &Notes::default()).is_err());
        }
    }

    #[test]
    fn each_shot_is_found_in_the_video_also_in_a_group() {
        let (mut s, i) = footage();
        let mut place = |item: u64, start: f64, from: f64, long: f64| {
            let t = |x: f64| (x * TICKS_PER_SECOND) as i64;
            let id = s.execute("timeline.place", json!({"item": item, "track": "V1", "time": t(start), "duration": t(long)})).unwrap()["clips"][0].as_u64().unwrap();
            s.edit("Slip", |p, state| {
                let q = p.sequence_mut(state.active_sequence.unwrap()).unwrap();
                q.video_tracks.iter_mut().flat_map(|t| &mut t.items).find(|c| c.id.0 == id).unwrap().source_in = Tick(t(from));
                Ok(())
            })
            .unwrap();
            id
        };
        let a = place(i[0], 0.0, 2.0, 2.0);
        let b = place(i[0], 2.0, 6.0, 2.0);
        let c = place(i[1], 4.0, 0.0, 1.0);
        let extra = place(i[2], 5.0, 0.0, 1.0);
        let wanted = plan(vec![
            shot(0.0, 2.0, Some(i[0]), Some(6.0)),
            shot(2.0, 4.0, Some(i[0]), Some(2.0)),
            shot(4.0, 7.0, Some(i[1]), Some(5.0)),
            shot(7.0, 8.0, Some(i[1]), Some(0.0)),
            shot(8.0, 9.0, None, None),
        ]);
        let found = compare(&s, &wanted).unwrap();
        let states: Vec<_> = found["shots"].as_array().unwrap().iter().map(|r| (r["state"].as_str().unwrap(), r["clip"].as_u64(), r["at"].as_f64())).collect();
        assert_eq!(states, [("moved", Some(b), Some(2.0)), ("moved", Some(a), Some(0.0)), ("other part", Some(c), Some(4.0)), ("missing", None, None), ("open", None, None)]);
        assert_eq!(found["shots"][2]["plannedSeconds"], 3.0);
        assert_eq!((found["inTheVideo"].as_u64(), found["notPlanned"][0]["clip"].as_u64()), (Some(3), Some(extra)));
        // in a group, the group stands for them, at the same times
        let done = run(&mut s, None, Recipe::Group { clips: vec![a, b, c], name: "All".into() }).unwrap();
        let group = done["added"][0].as_u64().unwrap();
        let inside = compare(&s, &wanted).unwrap();
        assert_eq!((inside["shots"][0]["clip"].as_u64(), inside["shots"][0]["at"].as_f64(), inside["shots"][0]["state"].as_str()), (Some(group), Some(2.0), Some("moved")));
        assert_eq!(inside["inTheVideo"], 3);
    }
}
