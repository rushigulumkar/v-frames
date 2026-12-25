//! The colour of one spot in the picture, and white balance from something that should be white or grey.

use filmcraft_engine::project::ItemId;
use filmcraft_engine::time::Tick;
use filmcraft_engine::{EngineError, Session};
use render::RenderOptions;
use serde_json::{Value, json};

use crate::design::Area;
use crate::engine::TICKS_PER_SECOND;
use crate::recipes::{Step, chosen, refuse};
use filmcraft_render as render;

/// How far a temperature or tint of 100 moves a colour, as Color Grading applies it to light.
const TEMPERATURE: f64 = 0.35;
const TINT: f64 = 0.3;

fn light(level: f64) -> f64 {
    if level < 0.081 { level / 4.5 } else { ((level + 0.099) / 1.099).powf(1.0 / 0.45) }
}

fn level(light: f64) -> f64 {
    if light < 0.018 { light * 4.5 } else { 1.099 * light.powf(0.45) - 0.099 }
}

fn percent(share: f64) -> f64 {
    (share * 1000.0).round() / 10.0
}

/// The pixels of one area, or of the whole picture, from 0 to 1.
fn pixels(image: &render::Image, area: Option<Area>) -> Vec<[f64; 3]> {
    let (w, h) = (image.w, image.h);
    let a = area.unwrap_or(Area { x: 0.0, y: 0.0, width: 1.0, height: 1.0 });
    let edge = |at: f64, most: usize| (at.clamp(0.0, 1.0) * most as f64).round() as usize;
    let (left, top) = (edge(a.x, w).min(w.saturating_sub(1)), edge(a.y, h).min(h.saturating_sub(1)));
    let (right, bottom) = (edge(a.x + a.width, w).max(left + 1), edge(a.y + a.height, h).max(top + 1));
    let bytes = image.over_black_rgba8();
    let of = |v: u8| f64::from(v) / 255.0;
    (top..bottom).flat_map(|y| (left..right).map(move |x| (y * w + x) * 4)).filter_map(|i| bytes.get(i..i + 3)).map(|p| [of(p[0]), of(p[1]), of(p[2])]).collect()
}

/// The average colour in numbers, and how much is burnt out or black.
pub fn read(image: &render::Image, area: Option<Area>) -> Value {
    let all = pixels(image, area);
    let count = all.len().max(1) as f64;
    let mean: [f64; 3] = std::array::from_fn(|c| all.iter().map(|p| p[c]).sum::<f64>() / count);
    let share = |fits: &dyn Fn(&[f64; 3]) -> bool| percent(all.iter().filter(|p| fits(p)).count() as f64 / count);
    let (most, least) = (mean.iter().copied().fold(0.0, f64::max), mean.iter().copied().fold(1.0, f64::min));
    let strength = most - least;
    let hue = if strength < 0.004 {
        Value::Null
    } else {
        let [r, g, b] = mean;
        let sixth = if most == r { (g - b) / strength } else if most == g { (b - r) / strength + 2.0 } else { (r - g) / strength + 4.0 };
        json!((sixth * 60.0).rem_euclid(360.0).round())
    };
    json!({
        "redPercent": percent(mean[0]), "greenPercent": percent(mean[1]), "bluePercent": percent(mean[2]),
        "brightnessPercent": percent(0.2126 * mean[0] + 0.7152 * mean[1] + 0.0722 * mean[2]),
        "hueDegrees": hue, "colourPercent": percent(strength),
        "burntOutPercentOfArea": share(&|p| p.iter().all(|v| *v > 0.985)), "blackPercentOfArea": share(&|p| p.iter().all(|v| *v < 0.012)),
    })
}

fn picture(s: &Session, time: i64) -> Step<render::Image> {
    let id: ItemId = s.state.active_sequence.ok_or(EngineError::NoSequence)?;
    let options = RenderOptions { scale: 0.5, ..Default::default() };
    Ok(render::render_sequence(&s.project, id, Tick(time), options, &s.media.provider(s.project.clone(), s.services.clone())))
}

/// The light of a spot, without the pixels that are burnt out or black: those lost their colour.
fn spot(s: &Session, time: i64, area: Area) -> Step<[f64; 3]> {
    let all = pixels(&picture(s, time)?, Some(area));
    let good: Vec<[f64; 3]> = all.iter().copied().filter(|p| p.iter().all(|v| (0.04..0.97).contains(v))).collect();
    if good.is_empty() || good.len() * 3 < all.len() {
        return Err(refuse("Most of this spot is burnt out or black, so its colour is lost. Choose something white or grey that is not"));
    }
    Ok(std::array::from_fn(|c| good.iter().map(|p| light(p[c])).sum::<f64>() / good.len() as f64))
}

/// Temperature, tint and exposure for these gains of red, green and blue.
fn settings(gains: [f64; 3]) -> [f64; 3] {
    let ratio = gains[0] / gains[2];
    let temperature = ((ratio - 1.0) / (TEMPERATURE * (ratio + 1.0))).clamp(-1.0, 1.0);
    let exposure = (gains[0] * gains[2] / ((1.0 + TEMPERATURE * temperature) * (1.0 - TEMPERATURE * temperature))).sqrt();
    let tint = ((1.0 - gains[1] / exposure) / TINT).clamp(-1.0, 1.0);
    [temperature * 100.0, tint * 100.0, exposure.log2().clamp(-4.0, 4.0)]
}

fn gains([temperature, tint, exposure]: [f64; 3]) -> [f64; 3] {
    let (t, n, e) = (temperature / 100.0, tint / 100.0, exposure.exp2());
    [(1.0 + TEMPERATURE * t) * e, (1.0 - TINT * n) * e, (1.0 - TEMPERATURE * t) * e]
}

fn uneven(light: [f64; 3]) -> f64 {
    let levels = light.map(level);
    levels.iter().copied().fold(0.0, f64::max) - levels.iter().copied().fold(1.0, f64::min)
}

/// Make a spot that should be white or grey neutral, and give the other clips the same correction.
pub fn white(s: &mut Session, ids: &[u64], second: f64, area: Area) -> Step<Value> {
    let clips = chosen(s, ids)?;
    let time = (second.max(0.0) * TICKS_PER_SECOND) as i64;
    let first = clips.iter().find(|c| (c.start..c.start + c.length).contains(&time)).ok_or_else(|| refuse("None of these clips is in the picture at that second"))?.id;
    let before = spot(s, time, area)?;
    let (most, least) = (before.iter().copied().fold(0.0, f64::max), before.iter().copied().fold(f64::MAX, f64::min));
    if most > least * 8.0 {
        return Err(refuse("This spot has a strong colour of its own. Choose something that should be white or grey"));
    }
    let mut made: Vec<[f64; 3]> = Vec::new();
    let mut places = Vec::new();
    let mut now = before;
    // a very strong cast needs more than one effect can give
    while made.is_empty() || (made.len() < 3 && uneven(now) > 0.02) {
        let effect = s.execute("effects.apply", json!({"clips": [first], "effect": "lumetri"}))?["applied"][0]["index"].clone();
        let mut set = [0.0; 3];
        for _ in 0..4 {
            let brightness = |l: [f64; 3]| 0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2];
            let had = gains(set);
            set = settings(std::array::from_fn(|c| had[c] * brightness(before) / now[c].max(1e-4)));
            put(s, first, &effect, set)?;
            now = spot(s, time, area)?;
            if uneven(now) < 0.004 {
                break;
            }
        }
        made.push(set);
        places.push(effect);
    }
    for other in clips.iter().filter(|c| c.id != first) {
        for set in &made {
            let effect = s.execute("effects.apply", json!({"clips": [other.id], "effect": "lumetri"}))?["applied"][0]["index"].clone();
            put(s, other.id, &effect, *set)?;
        }
    }
    let shown = |l: [f64; 3]| l.map(|v| percent(level(v)));
    let effects: Vec<Value> = made.iter().zip(&places).map(|([t, n, e], place)| json!({"effect": place, "temperature": t.round(), "tint": n.round(), "exposure": (e * 100.0).round() / 100.0})).collect();
    Ok(json!({"redGreenBlueBefore": shown(before), "redGreenBlueNow": shown(now), "neutral": uneven(now) <= 0.02, "clip": first, "effects": effects, "clips": ids}))
}

fn put(s: &mut Session, clip: u64, effect: &Value, set: [f64; 3]) -> Step<()> {
    for (param, value) in ["temperature", "tint", "exposure"].into_iter().zip(set) {
        s.execute("effects.setParam", json!({"clip": clip, "effect": effect, "param": param, "value": value}))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipes::{Recipe, run};

    const SPOT: Area = Area { x: 0.4, y: 0.4, width: 0.2, height: 0.2 };

    fn wall(colour: &str) -> (Session, Vec<u64>) {
        let mut s = Session::default();
        s.execute("file.newSequence", json!({"name": "Test", "width": 640, "height": 360, "fps": 30})).unwrap();
        let ids = [0, 2].map(|at| {
            let item = s.execute("file.newColorMatte", json!({"color": colour})).unwrap()["item"].clone();
            let length = 2 * TICKS_PER_SECOND as i64;
            s.execute("timeline.place", json!({"item": item, "track": "V1", "time": at * TICKS_PER_SECOND as i64, "duration": length})).unwrap()["clips"][0].as_u64().unwrap()
        });
        (s, ids.to_vec())
    }

    #[test]
    fn settings_and_gains_undo_each_other() {
        let back = settings(gains([-40.0, 15.0, 0.5]));
        assert!(back.iter().zip([-40.0, 15.0, 0.5]).all(|(a, b)| (a - b).abs() < 1e-6), "{back:?}");
    }

    #[test]
    fn an_orange_wall_becomes_grey_in_every_clip() {
        for colour in ["#d0b890", "#e0b878"] {
            let (mut s, ids) = wall(colour);
            let done = run(&mut s, None, Recipe::WhiteBalance { clips: ids, second: 0.5, area: SPOT }).unwrap();
            assert_eq!(done["results"]["neutral"], true, "{done}");
            let first = &done["results"]["effects"][0];
            let change = json!({"clip": done["results"]["clip"], "effect": first["effect"], "param": "temperature", "value": first["temperature"]});
            s.execute("effects.setParam", change).unwrap();
            s.undo();
            for second in [0.5, 2.5] {
                let seen = read(&picture(&s, (second * TICKS_PER_SECOND) as i64).unwrap(), Some(SPOT));
                assert!(seen["colourPercent"].as_f64().unwrap() < 2.0, "{colour} at {second}: {seen}");
                assert!((seen["brightnessPercent"].as_f64().unwrap() - 73.0).abs() < 4.0, "the brightness stays: {seen}");
            }
            assert_eq!(s.undo().as_deref(), Some("Balance the white"));
        }
    }

    #[test]
    fn a_spot_without_a_usable_colour_is_refused() {
        for (colour, why) in [("#ffffff", "burnt out"), ("#1030e0", "strong colour")] {
            let (mut s, ids) = wall(colour);
            let error = run(&mut s, None, Recipe::WhiteBalance { clips: ids, second: 0.5, area: SPOT }).unwrap_err().message;
            assert!(error.contains(why), "{error}");
        }
    }

    #[test]
    fn a_spot_is_read_on_its_own() {
        let mut image = render::Image::new(100, 50);
        for (i, p) in image.px.chunks_exact_mut(4).enumerate() {
            p.copy_from_slice(if i % 100 < 50 { &[1.0, 0.0, 0.0, 1.0] } else { &[1.0, 1.0, 1.0, 1.0] });
        }
        let half = read(&image, Some(Area { x: 0.0, y: 0.0, width: 0.5, height: 1.0 }));
        assert_eq!((half["redPercent"].as_f64(), half["bluePercent"].as_f64(), half["hueDegrees"].as_f64()), (Some(100.0), Some(0.0), Some(0.0)), "{half}");
        assert_eq!(read(&image, None)["burntOutPercentOfArea"], 50.0);
    }
}
