//! Keep a title on something that moves, and a soft light on a face.

use std::sync::Arc;

use filmcraft_engine::project::mask::{Mask, MaskPath, TrackMethod};
use filmcraft_engine::project::{ItemKind, ParamValue, TrackItem};
use filmcraft_engine::render::track::{Gray, Prepared, track_step};
use filmcraft_engine::render::{self, Affine, Vec2};
use filmcraft_engine::time::Tick;
use filmcraft_engine::{EngineError, Session};
use rayon::prelude::*;
use serde_json::{Value, json};

use crate::engine::{Engine, TICKS_PER_SECOND, round};
use crate::error::{AppError, Result};
use crate::recipes::{Step, chosen, refuse};
use crate::scene::{find, on_a_picture_track};
use crate::seeing::{self, Face};

/// The longest stretch that is followed in one go, in seconds.
const LONGEST: f64 = 60.0;
/// The longer side of the picture that is followed. Smaller loses fine detail, larger takes longer.
const SIDE: f32 = 960.0;
/// How long the thing may be hidden, in frames, before it counts as lost.
const HIDDEN: usize = 8;

/// Where something was in the video, over time.
#[derive(Clone, Debug, Default)]
pub struct Followed {
    /// Ticks on the timeline and the place in pixels of the video.
    pub way: Vec<(i64, [f64; 2])>,
    /// When it could not be followed any further, in seconds.
    pub lost: Option<f64>,
}

impl Engine {
    /// Follow what is at `at` when the title begins, in the footage below the title.
    pub async fn follow_spot(self: &Arc<Self>, title: u64, at: [f64; 2], size: f64) -> Result<Followed> {
        if at.iter().any(|v| !(0.0..=1.0).contains(v)) {
            return Err(AppError::bad("Say where the thing is when the title begins: across and down, from 0 to 1"));
        }
        if !(0.02..=0.6).contains(&size) {
            return Err(AppError::bad("The size must be from 0.02 to 0.6 of the picture's shorter side"));
        }
        let _turn = seeing::turn().await;
        self.apart(move |engine| engine.follow_place(title, at, size)).await
    }

    fn follow_place(&self, title: u64, at: [f64; 2], size: f64) -> Result<Followed> {
        let (project, provider) = self.snapshot();
        let (sequence, title) = find(&project, title).ok_or_else(on_a_picture_track)?;
        let above = sequence.video_tracks.iter().position(|t| t.items.iter().any(|c| c.id == title.id)).unwrap_or(0);
        let filmed = |c: &&TrackItem| c.enabled && project.item(c.item).is_some_and(|i| matches!(i.kind, ItemKind::Media(_)));
        let shot = sequence.video_tracks[..above]
            .iter()
            .rev()
            .filter(|t| t.enabled)
            .find_map(|t| t.item_at(title.start).filter(filmed))
            .ok_or_else(|| AppError::bad("There is no footage below this clip when it begins. Choose the title that should follow, on a track above the footage."))?;
        let (from, to) = (title.start, title.end().min(shot.end()));
        if (to - from).seconds() > LONGEST {
            return Err(AppError::bad(format!("At most {LONGEST} seconds can be followed. Make the title shorter.")));
        }
        let shape = project.source_size(shot.item).ok_or_else(on_a_picture_track)?;
        let par = project.source_par(shot.item);
        let onto = |t: Tick| render::motion_matrix(sequence, shot, shape, par, shot.effect_time_at(t));
        let back = onto(from).inverse().ok_or_else(|| AppError::bad("This footage is too small to see"))?;
        let frame = Vec2::new(f64::from(sequence.settings.width), f64::from(sequence.settings.height));
        let spot = back.apply(Vec2::new(at[0] * frame.x, at[1] * frame.y));
        if spot.x < 0.0 || spot.y < 0.0 || spot.x > f64::from(shape.0) || spot.y > f64::from(shape.1) {
            return Err(AppError::bad("That place is outside the footage"));
        }
        let reach = {
            let side = back.apply(Vec2::new(at[0] * frame.x + size * frame.x.min(frame.y) / 2.0, at[1] * frame.y));
            (side.x - spot.x).hypot(side.y - spot.y)
        };
        let look = |t: Tick| {
            let image = render::render_item(&project, shot.item, shot.source_time_at(t), (SIDE / shape.0.max(shape.1) as f32).min(1.0), &provider).ok_or_else(|| AppError::bad("This footage can't be read"))?;
            Ok::<_, AppError>((image.w, image.h, Gray::from_rgba8(image.w, image.h, &image.over_black_rgba8()).px))
        };
        let step = sequence.settings.frame_rate.tick_of(1).0.max(1);
        let times: Vec<Tick> = (0..).map(|i| from + Tick(i * step)).take_while(|t| *t < to).collect();
        let first = look(from)?;
        let small = first.0 as f64 / f64::from(shape.0.max(1));
        let mut hunt = Hunt::new(first, Vec2::new(spot.x * small, spot.y * small), (reach * small).max(8.0));
        let mut found = vec![(from.0, spot)];
        let (mut hidden, mut lost) = (0, None);
        let working = self.working("Following the picture", true);
        for (i, t) in times.iter().enumerate().skip(1) {
            if seeing::stopped() {
                return Err(AppError::stopped());
            }
            match hunt.next(look(*t)?) {
                Some(p) => {
                    hidden = 0;
                    found.push((t.0, Vec2::new(p.x / small, p.y / small)));
                }
                None => hidden += 1,
            }
            if hidden > HIDDEN {
                lost = found.last().map(|(t, _)| round(*t as f64 / TICKS_PER_SECOND));
                break;
            }
            if i % 5 == 0 {
                working.at(i as f64 / times.len() as f64);
            }
        }
        if found.len() * 4 < times.len() {
            return Err(AppError::bad("This can't be followed: it has too little detail, moves too fast or leaves the picture. Choose something with clear edges, a larger size, or a shorter part."));
        }
        let way: Vec<(i64, [f64; 2])> = found
            .into_iter()
            .map(|(t, p)| {
                let p = onto(Tick(t)).apply(p);
                (t, [p.x, p.y])
            })
            .collect();
        Ok(Followed { way: fewer(&calm(&way), frame.x.min(frame.y) * 0.0012), lost })
    }
}

/// Width, height and brightness.
pub type Look = (usize, usize, Vec<f32>);

/// Something that is followed from frame to frame. Small errors would add up, so each time the
/// picture is also compared with how the thing looked at first.
pub struct Hunt {
    spot: Vec2,
    reach: f64,
    /// How it looked at first, and the way from there to the last frame it was seen in.
    first: Look,
    pub moved: Affine,
    /// That frame, ready to compare and as it is.
    last: Prepared,
    seen: Look,
    /// For how many frames it has not been seen.
    hidden: usize,
}

impl Hunt {
    pub fn new(first: Look, spot: Vec2, reach: f64) -> Self {
        let last = Prepared::new(Gray::new(first.0, first.1, first.2.clone()));
        Self { spot, reach, seen: first.clone(), first, moved: Affine::IDENTITY, last, hidden: 0 }
    }

    fn region(&self, through: &Affine) -> [Vec2; 4] {
        let r = self.reach;
        [(-r, -r), (r, -r), (r, r), (-r, r)].map(|(x, y)| through.apply(Vec2::new(self.spot.x + x, self.spot.y + y)))
    }

    /// Where the thing is in this picture, or None when it can't be seen.
    pub fn next(&mut self, look: Look) -> Option<Vec2> {
        let now = Prepared::new(Gray::new(look.0, look.1, look.2.clone()));
        let moved = self.stepped(&now).or_else(|| self.found_again(&look))?;
        let moved = self.corrected(&look, &moved).unwrap_or(moved);
        let place = moved.apply(self.spot);
        if place.x < 0.0 || place.y < 0.0 || place.x > look.0 as f64 || place.y > look.1 as f64 {
            return None;
        }
        // the way may have slipped onto something else, such as whatever hides it
        let still = alike(&self.first, &look, self.spot, self.reach, &moved);
        if still < 0.3 {
            return None;
        }
        self.moved = moved;
        self.last = now;
        self.seen = look;
        self.hidden = 0;
        Some(place)
    }

    /// The small step since the last frame, from many small details.
    fn stepped(&self, now: &Prepared) -> Option<Affine> {
        let step = track_step(&self.last, now, &self.region(&self.moved), TrackMethod::PositionScaleRotation)?;
        let sure = step.inliers >= 5 && step.inliers * 2 >= step.tracked && step.tracked * 5 >= step.features * 2;
        sure.then(|| step.transform.then_apply(&self.moved))
    }

    /// After a fast move or something in front of it: look around for the same appearance.
    fn found_again(&mut self, now: &Look) -> Option<Affine> {
        self.hidden += 1;
        let place = self.moved.apply(self.spot);
        let around = self.reach * (1.5 + 0.25 * self.hidden as f64);
        let still = Affine { a: 1.0, b: 0.0, c: 0.0, d: 1.0, e: 0.0, f: 0.0 };
        let alike = |off: Vec2| alike(&self.seen, now, place, self.reach, &Affine { e: off.x, f: off.y, ..still });
        let best = |middle: Vec2, reach: f64, step: f64| {
            let count = (reach / step).ceil() as i32;
            (-count..=count)
                .into_par_iter()
                .flat_map_iter(|j| (-count..=count).map(move |i| Vec2::new(middle.x + f64::from(i) * step, middle.y + f64::from(j) * step)))
                .map(|off| (alike(off), off))
                .max_by(|a, b| a.0.total_cmp(&b.0))
        };
        let rough = (self.reach / 8.0).max(1.0);
        let (_, near) = best(Vec2::new(0.0, 0.0), around, rough)?;
        let (sure, off) = best(near, rough, (rough / 4.0).max(0.5))?;
        (sure > 0.7).then(|| Affine { a: 1.0, b: 0.0, c: 0.0, d: 1.0, e: off.x, f: off.y }.then_apply(&self.moved))
    }

    /// Lay this picture over the first one and take away what is still off.
    fn corrected(&self, now: &Look, moved: &Affine) -> Option<Affine> {
        let around = self.reach + 24.0;
        let left = (self.spot.x - around).floor().max(0.0);
        let top = (self.spot.y - around).floor().max(0.0);
        let w = ((self.spot.x + around).ceil().min(self.first.0 as f64) - left).max(0.0) as usize;
        let h = ((self.spot.y + around).ceil().min(self.first.1 as f64) - top).max(0.0) as usize;
        if w < 16 || h < 16 {
            return None;
        }
        let cut = |of: &Look, through: &Affine| {
            let px = (0..w * h).map(|i| sample(of, through.apply(Vec2::new(left + (i % w) as f64, top + (i / w) as f64)))).collect();
            Prepared::new(Gray::new(w, h, px))
        };
        let shift = |x: f64, y: f64| Affine { a: 1.0, b: 0.0, c: 0.0, d: 1.0, e: x, f: y };
        let region = self.region(&shift(-left, -top));
        let step = track_step(&cut(&self.first, &Affine::IDENTITY), &cut(now, moved), &region, TrackMethod::PositionScaleRotation)?;
        let here = Vec2::new(self.spot.x - left, self.spot.y - top);
        let off = step.transform.apply(here);
        // a large difference means that it looks different now, not that the way was wrong
        let sure = step.inliers >= 6 && step.inliers * 10 >= step.tracked * 6 && step.tracked * 2 >= step.features && (off.x - here.x).hypot(off.y - here.y) < 4.0;
        sure.then(|| moved.then_apply(&shift(left, top)).then_apply(&step.transform).then_apply(&shift(-left, -top)))
    }
}

/// How alike a place in one picture and where it went in another are, from -1 to 1, whatever the
/// brightness. The middle counts most: around it, another background may show.
fn alike(one: &Look, other: &Look, place: Vec2, reach: f64, moved: &Affine) -> f64 {
    const SIDE: i32 = 10;
    let (mut n, mut a1, mut b1, mut aa, mut bb, mut ab) = (0.0f64, 0.0, 0.0, 0.0, 0.0, 0.0);
    for j in -SIDE..=SIDE {
        for i in -SIDE..=SIDE {
            let (x, y) = (f64::from(i) / f64::from(SIDE), f64::from(j) / f64::from(SIDE));
            let k = 1.2 - 0.5 * (x * x + y * y);
            let p = Vec2::new(place.x + x * reach, place.y + y * reach);
            let (a, b) = (f64::from(sample(one, p)), f64::from(sample(other, moved.apply(p))));
            n += k;
            a1 += a * k;
            b1 += b * k;
            aa += a * a * k;
            bb += b * b * k;
            ab += a * b * k;
        }
    }
    let (a, b) = (aa / n - (a1 / n).powi(2), bb / n - (b1 / n).powi(2));
    if a < 1e-5 || b < 1e-5 { 0.0 } else { (ab / n - a1 * b1 / n / n) / (a * b).sqrt() }
}

pub fn sample(of: &Look, p: Vec2) -> f32 {
    let (x, y) = (p.x.clamp(0.0, of.0 as f64 - 1.001), p.y.clamp(0.0, of.1 as f64 - 1.001));
    let (i, j, u, v) = (x as usize, y as usize, x.fract() as f32, y.fract() as f32);
    let at = |i: usize, j: usize| of.2[j.min(of.1 - 1) * of.0 + i.min(of.0 - 1)];
    (at(i, j) * (1.0 - u) + at(i + 1, j) * u) * (1.0 - v) + (at(i, j + 1) * (1.0 - u) + at(i + 1, j + 1) * u) * v
}

/// A title that trembles is worse than one that is a pixel off.
fn calm(way: &[(i64, [f64; 2])]) -> Vec<(i64, [f64; 2])> {
    const PARTS: [f64; 5] = [1.0, 2.0, 3.0, 2.0, 1.0];
    (0..way.len())
        .map(|i| {
            // the same reach on both sides, so that nothing lags
            let reach = i.min(way.len() - 1 - i).min(2);
            let part = &way[i - reach..=i + reach];
            let weights = &PARTS[2 - reach..=2 + reach];
            let all: f64 = weights.iter().sum();
            (way[i].0, [0, 1].map(|side| part.iter().zip(weights).map(|((_, p), k)| p[side] * k).sum::<f64>() / all))
        })
        .collect()
}

/// Leave out every key that the others already say, up to `off` pixels.
pub fn fewer(way: &[(i64, [f64; 2])], off: f64) -> Vec<(i64, [f64; 2])> {
    let (Some(first), Some(last)) = (way.first(), way.last()) else { return Vec::new() };
    if way.len() < 3 {
        return way.to_vec();
    }
    let long = (last.0 - first.0).max(1) as f64;
    let apart = |(t, p): &(i64, [f64; 2])| {
        let k = (t - first.0) as f64 / long;
        (p[0] - first.1[0] - (last.1[0] - first.1[0]) * k).hypot(p[1] - first.1[1] - (last.1[1] - first.1[1]) * k)
    };
    let (i, far) = way.iter().map(apart).enumerate().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((0, 0.0));
    if far <= off || i == 0 || i == way.len() - 1 {
        return vec![*first, *last];
    }
    let mut all = fewer(&way[..=i], off);
    all.pop();
    all.extend(fewer(&way[i..], off));
    all
}

/// The title keeps its distance to the thing, so it moves as the thing does.
pub fn follow_object(s: &mut Session, id: u64, found: &Followed) -> Step<Value> {
    chosen(s, &[id])?;
    let start = found.way.first().ok_or_else(|| refuse("There was nothing to follow"))?.1;
    s.edit("Follow an object", |project, state| {
        let sequence = state.active_sequence.and_then(|q| project.sequence_mut(q)).ok_or(EngineError::NoSequence)?;
        let clip = sequence.video_tracks.iter_mut().flat_map(|t| &mut t.items).find(|c| c.id.0 == id).ok_or_else(|| refuse("There is no such clip"))?;
        let keys: Vec<(Tick, [f64; 2])> = found.way.iter().map(|(t, p)| (clip.effect_time_at(Tick(*t)), *p)).collect();
        let place = clip.effects.iter_mut().find(|e| e.effect == "motion").and_then(|e| e.param_mut("position")).ok_or_else(|| refuse("This clip can't be moved"))?;
        let home = place.value_at(keys[0].0).as_vec2().ok_or_else(|| refuse("This clip can't be moved"))?;
        place.keyframes.clear();
        place.value = ParamValue::Vec2(home);
        for (t, p) in keys {
            place.put_keyframe(t, ParamValue::Vec2(Vec2::new(home.x + p[0] - start[0], home.y + p[1] - start[1])));
        }
        Ok(())
    })?;
    let mut done = json!({"clip": id, "keyframes": found.way.len()});
    if let Some(second) = found.lost {
        done["lostAt"] = json!(second);
        done["next"] = json!("It could not be followed after this second. End the title there, or follow again from a later moment.");
    }
    Ok(done)
}

/// Brighten one face with a soft oval that goes along with it.
pub fn light_face(s: &mut Session, id: u64, percent: f64, found: &[(i64, Face)]) -> Step<Value> {
    if !(-100.0..=100.0).contains(&percent) || percent == 0.0 {
        return Err(refuse("The light must be from -100 to 100 percent, and not 0"));
    }
    let clip = chosen(s, &[id])?.remove(0);
    let (w, h) = s.project.source_size(filmcraft_engine::project::ItemId(clip.item)).ok_or_else(|| refuse("This clip has no picture"))?;
    let (w, h) = (f64::from(w), f64::from(h));
    // the same size throughout: a light that breathes is noticed
    let middle = |of: fn(&Face) -> f64| {
        let mut all: Vec<f64> = found.iter().map(|(_, f)| of(f)).collect();
        all.sort_unstable_by(f64::total_cmp);
        all.get(all.len() / 2).copied().ok_or_else(|| refuse("There is no face in this clip"))
    };
    let (wide, high) = (middle(|f| f.width)? * w, middle(|f| f.height)? * h);
    let radius = Vec2::new(wide * 0.85, high * 0.8);
    let way = fewer(&calm(&found.iter().map(|(t, f)| (*t, [f.x * w, f.y * h])).collect::<Vec<_>>()), high * 0.03);
    s.execute("effects.apply", json!({"clips": [id], "effect": "lumetri"}))?;
    s.edit("Light the face", |project, state| {
        let sequence = state.active_sequence.and_then(|q| project.sequence_mut(q)).ok_or(EngineError::NoSequence)?;
        let clip = sequence.video_tracks.iter_mut().flat_map(|t| &mut t.items).find(|c| c.id.0 == id).ok_or_else(|| refuse("There is no such clip"))?;
        let times: Vec<Tick> = way.iter().map(|(t, _)| clip.effect_time_at(Tick(*t))).collect();
        let index = clip.effects.iter().rposition(|e| e.effect == "lumetri").ok_or_else(|| refuse("The light could not be added"))?;
        let light = &mut clip.effects[index];
        light.param_mut("exposure").ok_or_else(|| refuse("The light could not be added"))?.value = ParamValue::Float(percent / 100.0);
        let oval = |p: [f64; 2]| ParamValue::Path(MaskPath::ellipse(Vec2::new(p[0], p[1]), radius));
        let mut mask = Mask::new("Face", MaskPath::ellipse(Vec2::new(way[0].1[0], way[0].1[1]), radius));
        mask.feather.value = ParamValue::Float(high * 0.9);
        if way.len() > 2 || way.iter().any(|(_, p)| (p[0] - way[0].1[0]).hypot(p[1] - way[0].1[1]) > high * 0.05) {
            for (t, (_, p)) in times.iter().zip(&way) {
                mask.path.put_keyframe(*t, oval(*p));
            }
        }
        light.masks.push(mask);
        Ok(json!({"clip": id, "effect": index, "keyframes": way.len()}))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A picture with detail everywhere.
    fn scenery(x: f64, y: f64) -> f32 {
        let blot = |bx: f64, by: f64, r: f64| (-((x - bx).powi(2) + (y - by).powi(2)) / (r * r)).exp();
        let mut v = 0.4 + 0.1 * (x * 0.09).sin() * (y * 0.07).cos();
        for i in 0..60 {
            let (a, b) = (f64::from(i * 73 % 320), f64::from(i * 131 % 240));
            v += blot(a, b, 4.0 + f64::from(i % 5)) * if i % 2 == 0 { 0.4 } else { -0.3 };
        }
        v as f32
    }

    fn seen(moved: &Affine) -> Look {
        let back = moved.inverse().unwrap();
        (320, 240, (0..320 * 240).map(|i| { let p = back.apply(Vec2::new(f64::from(i % 320), f64::from(i / 320))); scenery(p.x, p.y) }).collect())
    }

    #[test]
    fn a_thing_is_still_found_after_two_hundred_frames() {
        let spot = Vec2::new(120.0, 100.0);
        let way = |i: i32| {
            let (k, turn) = (1.0 + f64::from(i) * 0.001, f64::from(i) * 0.0008);
            let (sin, cos) = (turn.sin() * k, turn.cos() * k);
            Affine { a: cos, b: sin, c: -sin, d: cos, e: f64::from(i) * 0.35, f: (f64::from(i) * 0.05).sin() * 12.0 }
        };
        let mut hunt = Hunt::new(seen(&way(0)), spot, 30.0);
        for i in 1..200 {
            let found = hunt.next(seen(&way(i))).unwrap_or_else(|| panic!("lost at {i}"));
            let real = way(i).apply(spot);
            assert!((found.x - real.x).hypot(found.y - real.y) < 0.6, "frame {i}: {found:?} is not {real:?}");
        }
    }

    #[test]
    fn a_jump_and_a_moment_behind_something_are_survived() {
        let spot = Vec2::new(120.0, 100.0);
        let at = |x: f64| Affine { a: 1.0, b: 0.0, c: 0.0, d: 1.0, e: x, f: 0.0 };
        let mut hunt = Hunt::new(seen(&at(0.0)), spot, 24.0);
        let mut hidden = seen(&at(5.0));
        hidden.2.iter_mut().enumerate().for_each(|(i, v)| if (20..280).contains(&(i % 320)) { *v = 0.2 });
        assert!(hunt.next(seen(&at(3.0))).is_some());
        assert!(hunt.next(hidden.clone()).is_none() && hunt.next(hidden).is_none());
        let back = hunt.next(seen(&at(32.0))).expect("it is there again");
        assert!((back.x - 152.0).abs() < 1.0 && (back.y - 100.0).abs() < 1.0, "{back:?}");
    }

    #[test]
    fn a_blank_wall_is_not_followed() {
        let wall = (320, 240, vec![0.5; 320 * 240]);
        assert!(Hunt::new(wall.clone(), Vec2::new(100.0, 100.0), 30.0).next(wall).is_none());
    }

    #[test]
    fn only_keys_that_matter_stay() {
        let straight: Vec<(i64, [f64; 2])> = (0..100).map(|i| (i, [i as f64 * 2.0, 5.0])).collect();
        assert_eq!(fewer(&straight, 0.5), [straight[0], straight[99]]);
        let corner: Vec<(i64, [f64; 2])> = (0..100).map(|i| (i, [(i.min(50)) as f64, 5.0])).collect();
        assert_eq!(fewer(&corner, 0.5), [corner[0], corner[50], corner[99]]);
        // calm keeps an even movement as it is, up to both ends
        assert!(calm(&straight).iter().zip(&straight).all(|(a, b)| (a.1[0] - b.1[0]).abs() < 1e-9));
    }

    #[test]
    fn a_title_keeps_its_distance_and_a_light_stays_on_the_face() {
        let mut s = Session::default();
        s.execute("file.newSequence", json!({"name": "Test", "width": 640, "height": 360, "fps": 30})).unwrap();
        let item = s.execute("file.newColorMatte", json!({"color": "#606060", "seconds": 4.0})).unwrap()["item"].clone();
        let shot = s.execute("timeline.place", json!({"item": item, "track": "V1", "time": 0})).unwrap()["clips"][0].as_u64().unwrap();
        let start = crate::design::ticks(1.0);
        let title = s.execute("graphics.newText", json!({"text": "Here", "newClip": true, "time": start, "seconds": 2.0})).unwrap()["clip"].as_u64().unwrap();
        let place = |s: &Session, second: f64| {
            let project = s.project.clone();
            let (_, clip) = find(&project, title).unwrap();
            let p = clip.effects.iter().find(|e| e.effect == "motion").unwrap().param("position").unwrap().value_at(clip.effect_time_at(Tick(crate::design::ticks(second)))).as_vec2().unwrap();
            [p.x, p.y]
        };
        let home = place(&s, 1.0);
        let way = vec![(start, [100.0, 50.0]), (crate::design::ticks(2.0), [200.0, 80.0]), (crate::design::ticks(2.9), [200.0, 80.0])];
        let done = follow_object(&mut s, title, &Followed { way, lost: Some(2.9) }).unwrap();
        assert_eq!(done["lostAt"], 2.9);
        let near = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).abs() < 0.01 && (a[1] - b[1]).abs() < 0.01;
        assert!(near(place(&s, 1.0), home) && near(place(&s, 1.5), [home[0] + 50.0, home[1] + 15.0]) && near(place(&s, 2.9), [home[0] + 100.0, home[1] + 30.0]));

        // the matte is as large as the video, and the face goes from the left to the right
        let face = |x: f64| Face { x, y: 0.5, width: 0.12, height: 0.3, sure: 0.9 };
        let found: Vec<(i64, Face)> = (0..8).map(|i| (crate::design::ticks(f64::from(i) * 0.5), face(0.2 + f64::from(i) * 0.08))).collect();
        assert!(light_face(&mut s, shot, 0.0, &found).is_err());
        light_face(&mut s, shot, 50.0, &found).unwrap();
        let look = |second: f64, x: f64| {
            let id = s.state.active_sequence.unwrap();
            let provider = s.media.provider(s.project.clone(), s.services.clone());
            let image = render::render_sequence(&s.project, id, Tick(crate::design::ticks(second)), render::RenderOptions::default(), &provider);
            image.over_black_rgba8()[(100 * image.w + (x * image.w as f64) as usize) * 4]
        };
        let dark = look(0.1, 0.95);
        let (first, later) = ((look(0.1, 0.2), look(0.1, 0.75)), (look(3.4, 0.2), look(3.4, 0.75)));
        assert!(first.0 > dark + 8 && first.1.abs_diff(dark) < 3 && later.0.abs_diff(dark) < 3 && later.1 > dark + 8, "{dark} {first:?} {later:?}");
    }
}
