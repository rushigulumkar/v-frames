//! A controller: an invisible clip that others follow. Moving, turning or resizing it, also with
//! keyframes, does the same to all of them, around one point and with one easing. Each clip keeps
//! its own place, animation and effects on top.
//!
//! How it is drawn: `filmcraft_render::motion_matrix`.

use filmcraft_engine::project::effect::{CONTROLLER, FOLLOWS, KEY};
use filmcraft_engine::project::{ParamValue, TrackItem, find_effect};
use filmcraft_engine::{EngineError, Session};
use serde_json::{Value, json};

use crate::design;
use crate::engine::TICKS_PER_SECOND;
use crate::recipes::{Step, chosen, refuse};

/// Change some picture clips of the open video.
fn each(s: &mut Session, label: &str, ids: &[u64], change: impl Fn(&mut TrackItem)) -> Step<()> {
    s.edit(label, |project, state| {
        let sequence = state.active_sequence.and_then(|q| project.sequence_mut(q)).ok_or(EngineError::NoSequence)?;
        sequence.video_tracks.iter_mut().flat_map(|t| &mut t.items).filter(|c| ids.contains(&c.id.0)).for_each(change);
        Ok(())
    })
}

fn tie(clip: &mut TrackItem, effect: &str, key: f64) {
    clip.effects.retain(|e| e.effect != effect);
    let Some(mut mark) = find_effect(effect).map(|d| d.instance()) else { return };
    if let Some(p) = mark.param_mut(KEY) {
        p.value = ParamValue::Float(key);
    }
    clip.effects.push(mark);
}

pub fn add(s: &mut Session, ids: &[u64]) -> Step<Value> {
    let clips = chosen(s, ids)?;
    let start = clips.iter().map(|c| c.start).min().unwrap_or(0);
    let end = clips.iter().map(|c| c.start + c.length).max().unwrap_or(0);
    let controller = design::adjustment(s, start, (end - start) as f64 / TICKS_PER_SECOND)?;
    let key = controller as f64;
    each(s, "Make a controller", &[controller], |c| {
        c.name = "Controller".into();
        tie(c, CONTROLLER, key);
    })?;
    each(s, "Follow the controller", ids, |c| tie(c, FOLLOWS, key))?;
    Ok(json!({"clip": controller, "follow": ids, "next": "Change position, scale, rotation or anchor of this clip's motion, with keyframes if it should move. The clips that follow do the same."}))
}

/// The controller a clip follows.
fn followed(clip: &TrackItem) -> Option<u64> {
    match clip.effect(FOLLOWS)?.param(KEY)?.value {
        ParamValue::Float(key) => Some(key as u64),
        _ => None,
    }
}

/// Let clips move on their own again. A controller among them lets go of all its clips.
pub fn release(s: &mut Session, ids: &[u64]) -> Step<Value> {
    chosen(s, ids)?;
    let sequence = s.active_sequence().ok_or(EngineError::NoSequence)?;
    let follow: Vec<u64> = sequence.video_tracks.iter().flat_map(|t| &t.items).filter(|c| followed(c).is_some_and(|controller| ids.contains(&c.id.0) || ids.contains(&controller))).map(|c| c.id.0).collect();
    if follow.is_empty() {
        return Err(refuse("These clips don't follow a controller"));
    }
    each(s, "Release from the controller", &follow, |c| c.effects.retain(|e| e.effect != FOLLOWS))?;
    Ok(json!({"clips": follow, "note": "They are back where they were without the controller"}))
}

#[cfg(test)]
mod tests {
    use filmcraft_engine::project::ClipId;
    use filmcraft_engine::render::{self, RenderOptions, Vec2};
    use filmcraft_engine::time::Tick;

    use super::*;
    use crate::design::ticks;
    use crate::recipes::{Recipe, run};

    /// Two small squares, one second apart, over a grey background.
    fn squares() -> (Session, [u64; 2]) {
        let mut s = Session::default();
        s.execute("file.newSequence", json!({"name": "Test", "width": 640, "height": 360, "fps": 25})).unwrap();
        let mut add = |color: &str, track: &str, start: f64, at: [f64; 2], scale: f64| {
            let item = s.execute("file.newColorMatte", json!({"color": color, "seconds": 4.0})).unwrap()["item"].clone();
            let clip = s.execute("timeline.place", json!({"item": item, "track": track, "time": ticks(start), "duration": ticks(4.0)})).unwrap()["clips"][0].as_u64().unwrap();
            design::set(&mut s, clip, "motion", &[("scale", json!(scale)), ("position", json!(at))]).unwrap();
            clip
        };
        add("#808080", "V1", 0.0, [320.0, 180.0], 100.0);
        let ids = [add("#ff0000", "V2", 0.0, [220.0, 180.0], 10.0), add("#0000ff", "V3", 1.0, [420.0, 180.0], 10.0)];
        (s, ids)
    }

    fn picture(s: &Session, second: f64) -> render::Image {
        render::render_sequence(&s.project, s.state.active_sequence.unwrap(), Tick(ticks(second)), RenderOptions::default(), &s.media.provider(s.project.clone(), s.services.clone()))
    }

    fn colour(img: &render::Image, x: usize, y: usize) -> &'static str {
        let p = &img.px[(y * img.w + x) * 4..];
        match (p[0] > p[2] + 0.3, p[2] > p[0] + 0.3) {
            (true, _) => "red",
            (_, true) => "blue",
            _ => "grey",
        }
    }

    fn controller(s: &mut Session, ids: &[u64]) -> u64 {
        run(s, None, Recipe::Controller { clips: ids.to_vec() }).unwrap()["results"]["clip"].as_u64().unwrap()
    }

    fn key(s: &mut Session, clip: u64, param: &str, second: f64, value: Value, interp: &str) {
        s.execute("effects.setParam", json!({"clip": clip, "effect": "motion", "param": param, "value": value, "time": ticks(second), "keyframe": true, "interp": interp})).unwrap();
    }

    #[test]
    fn a_new_controller_changes_nothing_and_then_moves_all_that_follow() {
        let (mut s, ids) = squares();
        let before = picture(&s, 2.0);
        let c = controller(&mut s, &ids);
        assert!(before.px == picture(&s, 2.0).px, "nothing moves until the controller does");
        // a quarter turn around the middle puts left at the top and right at the bottom
        design::set(&mut s, c, "motion", &[("rotation", json!(90.0))]).unwrap();
        let turned = picture(&s, 2.0);
        assert_eq!([colour(&turned, 320, 80), colour(&turned, 320, 280)], ["red", "blue"]);
        assert_eq!([colour(&turned, 220, 180), colour(&turned, 420, 180)], ["grey", "grey"]);
        // twice the size, twice the way from the middle
        design::set(&mut s, c, "motion", &[("rotation", json!(0.0)), ("scale", json!(200.0))]).unwrap();
        let grown = picture(&s, 2.0);
        assert_eq!([colour(&grown, 120, 180), colour(&grown, 60, 180), colour(&grown, 520, 180)], ["red", "red", "blue"]);
        assert!(run(&mut s, None, Recipe::ReleaseController { clips: ids.to_vec() }).is_ok());
        assert!(before.px == picture(&s, 2.0).px, "released clips are where they were");
        assert!(run(&mut s, None, Recipe::ReleaseController { clips: ids.to_vec() }).is_err());
        // the controller itself lets go of all of them
        let c = controller(&mut s, &ids);
        design::set(&mut s, c, "motion", &[("rotation", json!(90.0))]).unwrap();
        run(&mut s, None, Recipe::ReleaseController { clips: vec![c] }).unwrap();
        assert!(before.px == picture(&s, 2.0).px);
    }

    /// Where the middle of a clip is shown.
    fn shown(s: &Session, id: u64, second: f64) -> Vec2 {
        let q = s.active_sequence().unwrap();
        let clip = q.video_tracks.iter().flat_map(|t| &t.items).find(|c| c.id == ClipId(id)).unwrap();
        render::motion_matrix(q, clip, (640, 360), None, clip.effect_time_at(Tick(ticks(second)))).apply(Vec2::new(320.0, 180.0))
    }

    #[test]
    fn keyframes_of_the_controller_count_in_the_time_of_the_video() {
        let (mut s, ids) = squares();
        let c = controller(&mut s, &ids);
        key(&mut s, c, "position", 2.0, json!([320.0, 180.0]), "linear");
        key(&mut s, c, "position", 3.0, json!([320.0, 280.0]), "linear");
        for id in ids {
            let at = |second: f64| shown(&s, id, second).y;
            assert!((at(1.0) - 180.0).abs() < 0.01 && (at(2.5) - 230.0).abs() < 0.01 && (at(3.5) - 280.0).abs() < 0.01, "{} {} {}", at(1.0), at(2.5), at(3.5));
        }
        // a clip at another speed still moves together with the rest
        s.execute("clip.speedDuration", json!({"clips": [ids[1]], "speed": 300.0, "ripple": false})).unwrap();
        assert!((shown(&s, ids[1], 2.0).y - 180.0).abs() < 0.01);
        let y = shown(&s, ids[1], 2.2).y;
        assert!((y - 200.0).abs() < 0.01, "{y}");
    }

    #[test]
    fn a_jump_reaches_a_slowed_clip_on_its_exact_frame() {
        let (mut s, ids) = squares();
        s.execute("clip.speedDuration", json!({"clips": [ids[1]], "speed": 37.0, "ripple": false})).unwrap();
        let c = controller(&mut s, &ids);
        key(&mut s, c, "position", 1.0, json!([320.0, 180.0]), "hold");
        key(&mut s, c, "position", 2.0, json!([320.0, 300.0]), "hold");
        assert_eq!([1.96, 2.0, 2.04].map(|t| shown(&s, ids[1], t).y.round()), [180.0, 300.0, 300.0]);
    }

    #[test]
    fn controllers_can_follow_one_another_and_survive_a_cut() {
        let (mut s, ids) = squares();
        let small = controller(&mut s, &ids[..1]);
        let big = controller(&mut s, &[small, ids[1]]);
        design::set(&mut s, small, "motion", &[("position", json!([320.0, 80.0]))]).unwrap();
        design::set(&mut s, big, "motion", &[("position", json!([350.0, 180.0]))]).unwrap();
        assert_eq!([shown(&s, ids[0], 2.0), shown(&s, ids[1], 2.0)], [Vec2::new(250.0, 80.0), Vec2::new(450.0, 180.0)]);
        // the cut leaves two halves with one key
        let track = s.active_sequence().unwrap().video_tracks.iter().position(|t| t.items.iter().any(|c| c.id.0 == small)).unwrap() + 1;
        s.execute("timeline.razor", json!({"time": ticks(2.0), "track": format!("V{track}")})).unwrap();
        for second in [1.0, 3.0] {
            assert_eq!(shown(&s, ids[0], second), Vec2::new(250.0, 80.0));
        }
        // a loop, which only a damaged project could have, ends
        each(&mut s, "Loop", &[big], |c| tie(c, FOLLOWS, big as f64)).unwrap();
        assert!(shown(&s, ids[0], 2.0).x.is_finite());
    }

    #[test]
    fn a_controller_stays_neutral_in_another_format_and_after_saving() {
        let (mut s, ids) = squares();
        controller(&mut s, &ids);
        run(&mut s, None, Recipe::Format { width: 360, height: 640, copy: true }).unwrap();
        let clip = s.active_sequence().unwrap().video_tracks[1].items[0].id.0;
        let q = s.active_sequence().unwrap();
        let mut plain = q.video_tracks[1].items[0].clone();
        plain.effects.retain(|e| e.effect != FOLLOWS);
        let own = render::motion_matrix(q, &plain, (640, 360), None, plain.effect_time_at(Tick(ticks(2.0)))).apply(Vec2::new(320.0, 180.0));
        assert_eq!(shown(&s, clip, 2.0), own);
        let path = std::env::temp_dir().join(format!("vframes-controller-{}.fcproj", std::process::id()));
        s.execute("file.saveAs", json!({"path": path.to_string_lossy()})).unwrap();
        let mut again = Session::default();
        again.execute("file.open", json!({"path": path.to_string_lossy()})).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert!(again.active_sequence().unwrap().video_tracks.iter().flat_map(|t| &t.items).any(TrackItem::is_controller));
    }
}
