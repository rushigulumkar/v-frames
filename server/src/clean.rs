//! Take something small out of a shot: a sign, a cable, a stain. A patch lies over the place, filled
//! with what is around it or with a moment in which the thing isn't there, and goes along when the
//! camera moves.

use std::path::PathBuf;
use std::sync::Arc;

use filmcraft_engine::project::{ParamValue, TrackItem};
use filmcraft_engine::render::track::Gray;
use filmcraft_engine::render::{self, Affine, Vec2};
use filmcraft_engine::time::Tick;
use filmcraft_engine::{EngineError, Session};
use image::{ExtendedColorType, ImageEncoder};
use rten_tensor::prelude::*;
use rten_tensor::{NdTensor, Tensor};
use serde_json::{Value, json};

use crate::design::{Area, set, ticks};
use crate::engine::{Engine, TICKS_PER_SECOND, round};
use crate::error::{AppError, Result};
use crate::follow::Hunt;
use crate::joins::{moves, track_above};
use crate::materials::Kind;
use crate::models::{FILL, Runner};
use crate::notes::Source;
use crate::recipes::{Step, chosen, refuse};
use crate::scene::{find, on_a_picture_track};
use crate::seeing::{self, STOPPED};

/// The fill model works on pictures of this size.
const SIDE: usize = 512;
/// The largest part of the footage that is filled, and that is taken from another moment.
const MOST_FILLED: f64 = 0.2;
const MOST_TAKEN: f64 = 0.6;
const LONGEST: f64 = 120.0;
/// The picture is followed at this size.
const LOOK: f32 = 960.0;

/// The patch, ready to be placed.
#[derive(Clone, Debug, Default)]
pub struct Patch {
    item: u64,
    /// Where it goes: ticks, and from the pixels of the footage at first to the final picture.
    /// Empty when the camera stands still.
    way: Vec<(i64, Affine)>,
    middle: [f64; 2],
    /// Until when it can be followed, in ticks.
    until: Option<i64>,
    from: Option<i64>,
    /// How much the footage flickers, from 0 to 1.
    grain: f64,
    /// Seconds in which something passes in front.
    passes: Vec<[f64; 2]>,
}

type Rgb = (usize, usize, Vec<u8>);

/// Pixels of the footage: left, top, width, height.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hole {
    x: usize,
    y: usize,
    w: usize,
    h: usize,
}

impl Hole {
    /// The box around these points, as far as it is inside the footage.
    fn around(points: &[Vec2], w: usize, h: usize) -> Option<Self> {
        let least = |of: fn(&Vec2) -> f64| points.iter().map(of).fold(f64::MAX, f64::min).floor().max(0.0) as usize;
        let most = |of: fn(&Vec2) -> f64| points.iter().map(of).fold(0.0, f64::max).ceil() as usize;
        let (x, y, right, bottom) = (least(|p| p.x), least(|p| p.y), most(|p| p.x).min(w), most(|p| p.y).min(h));
        (right > x + 3 && bottom > y + 3).then(|| Self { x, y, w: right - x, h: bottom - y })
    }

    /// How far a pixel is outside, 0 for one inside.
    fn off(&self, x: usize, y: usize) -> f64 {
        let far = |at: usize, from: usize, size: usize| (from.saturating_sub(at)).max((at + 1).saturating_sub(from + size)) as f64;
        far(x, self.x, self.w).hypot(far(y, self.y, self.h))
    }
}

impl Engine {
    /// Make the patch and add it to the images.
    pub async fn make_patch(self: &Arc<Self>, id: u64, area: Area, time: Option<f64>, clean_at: Option<f64>, version: &mut Option<String>) -> Result<Patch> {
        let inside = |v: f64| (0.0..=1.0).contains(&v);
        if ![area.x, area.y, area.x + area.width, area.y + area.height].into_iter().all(inside) || area.width <= 0.0 || area.height <= 0.0 {
            return Err(AppError::bad("The area must be inside the picture. Its x, y, width and height go from 0 to 1."));
        }
        let model = match clean_at {
            Some(_) => None,
            None => Some(self.model_files(FILL)?.remove(0)),
        };
        let project = self.snapshot().0;
        let item = find(&project, id).ok_or_else(on_a_picture_track)?.1.item;
        let name = project.item(item).map(|i| i.name.clone()).unwrap_or_default();
        let stem = name.rsplit_once('.').map_or(name.as_str(), |(stem, _)| stem);
        let path = self.material_path(Kind::Image, &format!("{stem}, patch.png"))?;
        let _turn = seeing::turn().await;
        let to = path.clone();
        let mut patch = self.apart(move |engine| engine.patch(id, area, time, clean_at, model, to)).await?;
        let was = self.notes().await?.sources.remove(&item.0).unwrap_or_default();
        let how = if clean_at.is_some() { "a patch from another moment of" } else { "a patch filled with LaMa for" };
        let origin = if was.origin.is_empty() { name } else { was.origin };
        let source = Source { origin: format!("{how} {origin}"), licence: was.licence, made_with_ai: was.made_with_ai || clean_at.is_none() };
        patch.item = self.add_made(path, Kind::Image, source, version).await?;
        Ok(patch)
    }

    fn patch(&self, id: u64, area: Area, time: Option<f64>, clean_at: Option<f64>, model: Option<PathBuf>, to: PathBuf) -> Result<Patch> {
        let (project, provider) = self.snapshot();
        let (sequence, clip) = find(&project, id).ok_or_else(on_a_picture_track)?;
        let shape = project.source_size(clip.item).ok_or_else(on_a_picture_track)?;
        if clip.duration.seconds() > LONGEST {
            return Err(AppError::bad(format!("At most {LONGEST} seconds can be cleaned in one go. Cut the clip first.")));
        }
        let frame = sequence.settings.frame_rate.tick_of(1).0.max(1);
        let within = |seconds: f64| {
            let t = sequence.settings.frame_rate.snap(Tick(ticks(seconds)));
            (t >= clip.start && t < clip.end()).then_some(t).ok_or_else(|| AppError::bad(format!("This clip goes from {} to {} seconds", round(clip.start.seconds()), round(clip.end().seconds()))))
        };
        let base = time.map_or(Ok(clip.start), within)?;
        let clean = clean_at.map(within).transpose()?;
        let par = project.source_par(clip.item);
        let onto = |t: Tick| render::motion_matrix(sequence, clip, shape, par, clip.effect_time_at(t));
        let back = onto(base).inverse().ok_or_else(|| AppError::bad("This footage is too small to see"))?;
        let (wide, high) = (f64::from(sequence.settings.width), f64::from(sequence.settings.height));
        let corners = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)].map(|(x, y)| back.apply(Vec2::new((area.x + x * area.width) * wide, (area.y + y * area.height) * high)));
        let read = |t: Tick, scale: f32| -> Result<Rgb> {
            let image = render::render_item(&project, clip.item, clip.source_time_at(t), scale, &provider).ok_or_else(|| AppError::bad("This footage can't be read"))?;
            Ok((image.w, image.h, image.over_black_rgba8().chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect()))
        };
        if !self.can_see(clip.item.0) {
            return Err(AppError::bad("This footage can't be read"));
        }
        let picture = read(base, 1.0)?;
        let (w, h) = (picture.0, picture.1);
        let hole = Hole::around(&corners, w, h).ok_or_else(|| AppError::bad("That place is outside the footage, or too small"))?;
        let share = (hole.w * hole.h) as f64 / (w * h) as f64;
        if share > if clean.is_some() { MOST_TAKEN } else { MOST_FILLED } {
            return Err(AppError::bad(if clean.is_some() {
                "This is too large to take out. Choose a smaller area."
            } else {
                "This is too large to fill: at most a fifth of the picture. Choose a smaller area, or a moment of this shot in which the thing isn't there (clean_second)."
            }));
        }

        let working = self.working("Cleaning the picture", true);
        let small = (LOOK / shape.0.max(shape.1).max(1) as f32).min(1.0);
        let first = read(base, small)?;
        // is it the same picture throughout?
        let others = (0..9).map(|i| read(clip.start + Tick((clip.duration.0 - frame).max(0) * i / 8), small)).collect::<Result<Vec<_>>>()?;
        let still = !others.iter().any(|o| moves(&first, o));
        if !still && clean.is_some() {
            return Err(AppError::bad("The camera moves in this shot, so another moment doesn't fit over this one. Leave clean_second out, and the place is filled with what is around it."));
        }
        let mut patch = Patch { middle: [hole.x as f64 + hole.w as f64 / 2.0, hole.y as f64 + hole.h as f64 / 2.0], ..Patch::default() };
        patch.grain = flicker(&read(base, 1.0)?, &read(if base.0 + frame < clip.end().0 { base + Tick(frame) } else { Tick(base.0 - frame).max(clip.start) }, 1.0)?, &hole);

        let new = match (clean, &model) {
            (Some(t), _) => taken(&picture, &read(t, 1.0)?, &hole),
            (None, Some(model)) => filled(&Runner::open(std::fs::read(model)?)?, &picture, &hole)?,
            (None, None) => return Err(AppError::internal("There is nothing to fill with")),
        };
        self.room_for((w * h) as u64, "the patch")?;
        std::fs::write(&to, png(&new, &hole)?)?;
        let done = self.follow_patch(&mut patch, &Shot { clip, base, frame, still, small: f64::from(small), hole, first }, &read, &onto, &working);
        if done.is_err() {
            let _ = std::fs::remove_file(&to);
        }
        done.map(|()| patch)
    }

    fn follow_patch(&self, patch: &mut Patch, shot: &Shot, read: &impl Fn(Tick, f32) -> Result<Rgb>, onto: &impl Fn(Tick) -> Affine, working: &crate::engine::Working<'_>) -> Result<()> {
        let Shot { clip, base, frame, still, small, hole, first } = shot;
        let count = clip.duration.0 / frame;
        if *still {
            // who walks through?
            let step = (frame * count / 240).max((TICKS_PER_SECOND * 0.2) as i64);
            let mut seen: Vec<[f64; 2]> = Vec::new();
            for i in 0..=(clip.duration.0 - frame) / step {
                if seeing::stopped() {
                    return Err(AppError::bad(STOPPED));
                }
                let t = clip.start + Tick(i * step);
                if changed(first, &read(t, *small as f32)?, hole, *small) {
                    let (from, to) = (t.seconds(), (t + Tick(step)).seconds());
                    match seen.last_mut() {
                        Some(last) if from - last[1] < 0.5 => last[1] = to,
                        _ => seen.push([from, to]),
                    }
                }
                working.at((i * step) as f64 / clip.duration.0 as f64);
            }
            patch.passes = seen.into_iter().map(|s| s.map(round)).collect();
            return Ok(());
        }
        let gray = |p: Rgb| {
            let rgba: Vec<u8> = p.2.chunks_exact(3).flat_map(|c| [c[0], c[1], c[2], 255]).collect();
            (p.0, p.1, Gray::from_rgba8(p.0, p.1, &rgba).px)
        };
        let middle = Vec2::new(patch.middle[0] * small, patch.middle[1] * small);
        let reach = (hole.w.max(hole.h) as f64 * small * 0.75).max(24.0);
        let mut way = vec![(base.0, Affine::IDENTITY)];
        let mut done = 0;
        for (direction, end) in [(1i64, clip.end()), (-1, clip.start - Tick(1))] {
            let mut hunt = Hunt::new(gray(first.clone()), middle, reach);
            let mut hidden = 0;
            for i in 1.. {
                let t = *base + Tick(direction * i * frame);
                if t >= clip.end() || t < clip.start || (direction > 0 && t >= end) {
                    break;
                }
                if seeing::stopped() {
                    return Err(AppError::bad(STOPPED));
                }
                let look = gray(read(t, *small as f32)?);
                if hunt.next(look).is_some() {
                    hidden = 0;
                    way.push((t.0, hunt.moved));
                } else {
                    hidden += 1;
                }
                if hidden > 8 {
                    let last = way.iter().map(|(t, _)| *t);
                    if direction > 0 { patch.until = last.max().map(|t| t + frame) } else { patch.from = last.min() }
                    break;
                }
                done += 1;
                working.at(done as f64 / count.max(1) as f64);
            }
        }
        way.sort_unstable_by_key(|(t, _)| *t);
        if way.len() < 3 {
            return Err(AppError::bad("The camera moves, and this place can't be followed: it has too little detail around it. Choose a larger area, or a shorter part."));
        }
        // from the small pictures to the pixels of the footage, and on into the final picture
        let (down, up) = (Affine::scale(*small, *small), Affine::scale(1.0 / small, 1.0 / small));
        patch.way = way.into_iter().map(|(t, m)| (t, onto(Tick(t)).then_apply(&up).then_apply(&m).then_apply(&down))).collect();
        Ok(())
    }
}

struct Shot<'a> {
    clip: &'a TrackItem,
    base: Tick,
    frame: i64,
    still: bool,
    small: f64,
    hole: Hole,
    first: Rgb,
}

/// Whether something else is in this place now, whatever the light does.
fn changed(first: &Rgb, now: &Rgb, hole: &Hole, small: f64) -> bool {
    let (x0, y0) = ((hole.x as f64 * small) as usize, (hole.y as f64 * small) as usize);
    let (x1, y1) = ((((hole.x + hole.w) as f64 * small) as usize).min(first.0), (((hole.y + hole.h) as f64 * small) as usize).min(first.1));
    let mut off: Vec<[i32; 3]> = Vec::new();
    for y in y0..y1 {
        for x in x0..x1 {
            let at = (y * first.0 + x) * 3;
            off.push(std::array::from_fn(|c| i32::from(now.2[at + c]) - i32::from(first.2[at + c])));
        }
    }
    if off.is_empty() {
        return false;
    }
    let light: [i32; 3] = std::array::from_fn(|c| {
        let mut all: Vec<i32> = off.iter().map(|o| o[c]).collect();
        all.sort_unstable();
        all[all.len() / 2].clamp(-12, 12)
    });
    off.iter().filter(|o| (0..3).any(|c| (o[c] - light[c]).abs() > 30)).count() * 12 > off.len()
}

/// How much one pixel differs between two frames where nothing moves, from 0 to 1.
fn flicker(one: &Rgb, two: &Rgb, hole: &Hole) -> f64 {
    let around = hole.w.max(hole.h) / 2 + 8;
    let (x0, y0) = (hole.x.saturating_sub(around), hole.y.saturating_sub(around));
    let (x1, y1) = ((hole.x + hole.w + around).min(one.0), (hole.y + hole.h + around).min(one.1));
    let mut off: Vec<f64> = (y0..y1)
        .flat_map(|y| (x0..x1).map(move |x| (y * one.0 + x) * 3 + 1))
        .map(|at| (f64::from(one.2[at]) - f64::from(two.2[at])).abs())
        .collect();
    off.sort_unstable_by(f64::total_cmp);
    // the mean of the calmer half, so that movement doesn't count, brought to a standard deviation
    let calm = &off[..off.len() / 2];
    let mean = calm.iter().sum::<f64>() / calm.len().max(1) as f64;
    mean / 0.325 / std::f64::consts::SQRT_2 / 255.0
}

/// The same place at another moment, with the light of this one.
fn taken(now: &Rgb, then: &Rgb, hole: &Hole) -> Rgb {
    let ring = (hole.w.max(hole.h) as f64 * 0.15).max(4.0);
    let (mut sum, mut n) = ([0i64; 3], 0i64);
    for y in 0..now.1 {
        for x in 0..now.0 {
            let off = hole.off(x, y);
            if off > 0.0 && off <= ring {
                let at = (y * now.0 + x) * 3;
                (0..3).for_each(|c| sum[c] += i64::from(now.2[at + c]) - i64::from(then.2[at + c]));
                n += 1;
            }
        }
    }
    let light = sum.map(|s| (s / n.max(1)) as i32);
    (now.0, now.1, then.2.iter().enumerate().map(|(i, v)| (i32::from(*v) + light[i % 3]).clamp(0, 255) as u8).collect())
}

/// Fill the hole with what is around it.
fn filled(model: &Runner, picture: &Rgb, hole: &Hole) -> Result<Rgb> {
    let (w, h) = (picture.0, picture.1);
    // enough around it to see how things go on
    let side = ((hole.w.max(hole.h) as f64 * 2.5) as usize).max(SIDE / 2).min(w.min(h).max(hole.w.max(hole.h) + 16));
    let (cw, ch) = (side.min(w), side.min(h));
    let begin = |middle: usize, size: usize, all: usize| middle.saturating_sub(size / 2).min(all - size);
    let (left, top) = (begin(hole.x + hole.w / 2, cw, w), begin(hole.y + hole.h / 2, ch, h));
    let (kx, ky) = (cw as f64 / SIDE as f64, ch as f64 / SIDE as f64);
    let mut image = vec![0f32; 3 * SIDE * SIDE];
    let mut mask = vec![0f32; SIDE * SIDE];
    for y in 0..SIDE {
        for x in 0..SIDE {
            let to = y * SIDE + x;
            let (sx, sy) = (left as f64 + (x as f64 + 0.5) * kx, top as f64 + (y as f64 + 0.5) * ky);
            for c in 0..3 {
                image[c * SIDE * SIDE + to] = area_mean(picture, sx, sy, kx, ky, c) / 255.0;
            }
            if hole.off((sx as usize).min(w - 1), (sy as usize).min(h - 1)) <= kx.max(ky) {
                mask[to] = 1.0;
            }
        }
    }
    let image: Tensor<f32> = NdTensor::from_data([1, 3, SIDE, SIDE], image).into_dyn();
    let mask: Tensor<f32> = NdTensor::from_data([1, 1, SIDE, SIDE], mask).into_dyn();
    let found = model.run(&[("image", &image), ("mask", &mask)], &["output"], None)?;
    let found = found[0].to_vec();
    let mut out = picture.clone();
    for y in hole.y..hole.y + hole.h {
        for x in hole.x..hole.x + hole.w {
            let (sx, sy) = ((x as f64 + 0.5 - left as f64) / kx - 0.5, (y as f64 + 0.5 - top as f64) / ky - 0.5);
            let (i, j) = (sx.clamp(0.0, SIDE as f64 - 1.001), sy.clamp(0.0, SIDE as f64 - 1.001));
            let (u, v, i, j) = (i.fract(), j.fract(), i as usize, j as usize);
            for c in 0..3 {
                let at = |i: usize, j: usize| f64::from(found[c * SIDE * SIDE + j * SIDE + i]);
                let value = (at(i, j) * (1.0 - u) + at(i + 1, j) * u) * (1.0 - v) + (at(i, j + 1) * (1.0 - u) + at(i + 1, j + 1) * u) * v;
                out.2[(y * w + x) * 3 + c] = value.round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    Ok(out)
}

/// The mean of the pixels that one pixel of the small picture covers, or a value between two.
fn area_mean(p: &Rgb, x: f64, y: f64, kx: f64, ky: f64, c: usize) -> f32 {
    let at = |x: usize, y: usize| f64::from(p.2[(y.min(p.1 - 1) * p.0 + x.min(p.0 - 1)) * 3 + c]);
    if kx <= 1.0 && ky <= 1.0 {
        let (x, y) = ((x - 0.5).max(0.0), (y - 0.5).max(0.0));
        let (i, j, u, v) = (x as usize, y as usize, x.fract(), y.fract());
        return ((at(i, j) * (1.0 - u) + at(i + 1, j) * u) * (1.0 - v) + (at(i, j + 1) * (1.0 - u) + at(i + 1, j + 1) * u) * v) as f32;
    }
    let (x0, y0) = ((x - kx / 2.0).max(0.0) as usize, (y - ky / 2.0).max(0.0) as usize);
    let (x1, y1) = (((x + kx / 2.0).ceil() as usize).clamp(x0 + 1, p.0.max(x0 + 1)), ((y + ky / 2.0).ceil() as usize).clamp(y0 + 1, p.1.max(y0 + 1)));
    let sum: f64 = (y0..y1).flat_map(|y| (x0..x1).map(move |x| (x, y))).map(|(x, y)| at(x, y)).sum();
    (sum / ((x1 - x0) * (y1 - y0)) as f64) as f32
}

/// As large as the footage, and see-through except for the patch and a soft edge around it.
fn png(picture: &Rgb, hole: &Hole) -> Result<Vec<u8>> {
    let soft = (hole.w.min(hole.h) as f64 * 0.06).clamp(3.0, 24.0);
    let (w, h) = (picture.0, picture.1);
    let mut rgba = Vec::with_capacity(w * h * 4);
    for (i, p) in picture.2.chunks_exact(3).enumerate() {
        let off = hole.off(i % w, i / w);
        // the edge lies outside the hole, where the patch shows the footage itself
        let k = (1.0 - off / soft).clamp(0.0, 1.0);
        let alpha = (k * k * (3.0 - 2.0 * k) * 255.0).round() as u8;
        rgba.extend(if alpha == 0 { [0; 4] } else { [p[0], p[1], p[2], alpha] });
    }
    let mut out = Vec::new();
    image::codecs::png::PngEncoder::new(&mut out).write_image(&rgba, w as u32, h as u32, ExtendedColorType::Rgba8).map_err(AppError::internal)?;
    Ok(out)
}

/// Lay the patch over the clip, with everything that was done to the clip.
pub fn remove_thing(s: &mut Session, id: u64, patch: &Patch) -> Step<Value> {
    let clip = chosen(s, &[id])?.remove(0);
    let (from, to) = (patch.from.unwrap_or(clip.start).max(clip.start), patch.until.unwrap_or(i64::MAX).min(clip.start + clip.length));
    let above = track_above(s, &clip, from, to)?;
    let placed = s.execute("timeline.place", json!({"item": patch.item, "track": above, "time": from, "duration": to - from, "audio": false}))?;
    let new = placed["clips"][0].as_u64().ok_or_else(|| refuse("The patch could not be placed"))?;
    s.edit("Patch", |project, state| {
        let sequence = state.active_sequence.and_then(|q| project.sequence_mut(q)).ok_or(EngineError::NoSequence)?;
        let mut all = sequence.video_tracks.iter_mut().flat_map(|t| &mut t.items);
        let below = all.find(|c| c.id.0 == id).cloned().ok_or_else(|| refuse("There is no such clip"))?;
        let still = sequence.video_tracks.iter_mut().flat_map(|t| &mut t.items).find(|c| c.id.0 == new).ok_or_else(|| refuse("The patch could not be placed"))?;
        // the same clock, so that every key of the clip falls on the same moment
        let own = TrackItem { id: still.id, item: still.item, name: still.name.clone(), label: still.label, link: None, group: None, markers: Vec::new(), ..below.clone() };
        *still = TrackItem { start: Tick(from), duration: Tick(to - from), source_in: below.moving_source_time_at(Tick(if below.reverse { to - 1 } else { from })), frame_hold: None, ..own };
        if !patch.way.is_empty() {
            let keys: Vec<(Tick, Affine)> = patch.way.iter().map(|(t, m)| (still.effect_time_at(Tick(*t)), *m)).collect();
            let middle = Vec2::new(patch.middle[0], patch.middle[1]);
            still.scale_to_frame = false;
            let motion = still.effects.iter_mut().find(|e| e.effect == "motion").ok_or_else(|| refuse("This clip can't be moved"))?;
            motion.enabled = true;
            let mut write = |name: &str, of: &dyn Fn(&Affine) -> ParamValue| {
                if let Some(p) = motion.param_mut(name) {
                    p.keyframes.clear();
                    p.value = of(&keys[0].1);
                    keys.iter().for_each(|(t, m)| p.put_keyframe(*t, of(m)));
                }
            };
            write("position", &|m| ParamValue::Vec2(m.apply(middle)));
            write("scale", &|m| ParamValue::Float(m.determinant().abs().sqrt() * 100.0));
            write("rotation", &|m| ParamValue::Float(m.b.atan2(m.a).to_degrees()));
            if let Some(p) = motion.param_mut("anchor") {
                p.keyframes.clear();
                p.value = ParamValue::Vec2(middle);
            }
            if let Some(p) = motion.param_mut("uniform_scale") {
                p.value = ParamValue::Bool(true);
            }
        }
        Ok(())
    })?;
    // a patch without grain stands out in footage that has some
    let amount = (patch.grain / 0.092 * 100.0).min(60.0);
    if amount >= 5.0 {
        s.execute("effects.apply", json!({"clips": [new], "effect": "film_grain"}))?;
        set(s, new, "film_grain", &[("amount", json!(amount)), ("size", json!(1.2))])?;
    }
    let seconds = |t: i64| round(t as f64 / TICKS_PER_SECOND);
    let mut done = json!({"clip": new, "item": patch.item, "start": seconds(from), "seconds": seconds(to - from), "followsCamera": !patch.way.is_empty()});
    if to - from < clip.length {
        done["warning"] = json!("The place could not be followed through the whole clip. Outside these seconds the thing still shows: cut there, or clean that part on its own.");
    }
    if !patch.passes.is_empty() {
        done["passes"] = json!(patch.passes);
        done["next"] = json!("In these seconds something passes in front, and the patch would cover it. Cut the patch out there, or keep a person in front of it.");
    }
    Ok(done)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(w: usize, h: usize, of: impl Fn(usize, usize) -> [u8; 3]) -> Rgb {
        (w, h, (0..w * h).flat_map(|i| of(i % w, i / w)).collect())
    }

    #[test]
    fn a_hole_stays_inside_the_picture() {
        let hole = Hole::around(&[Vec2::new(-10.0, 5.2), Vec2::new(20.0, 25.2)], 100, 20).unwrap();
        assert_eq!(hole, Hole { x: 0, y: 5, w: 20, h: 15 });
        assert!(Hole::around(&[Vec2::new(120.0, 0.0), Vec2::new(140.0, 20.0)], 100, 20).is_none());
        assert_eq!((hole.off(3, 6), hole.off(20, 6), hole.off(22, 6)), (0.0, 1.0, 3.0));
    }

    #[test]
    fn another_moment_takes_on_the_light_of_this_one() {
        let hole = Hole { x: 20, y: 20, w: 10, h: 10 };
        // a red thing now; the moment without it is a little darker
        let now = picture(60, 60, |x, y| if hole.off(x, y) == 0.0 { [200, 0, 0] } else { [100, 110, 120] });
        let then = picture(60, 60, |_, _| [90, 100, 110]);
        let clean = taken(&now, &then, &hole);
        assert_eq!(&clean.2[(25 * 60 + 25) * 3..][..3], [100, 110, 120]);
        assert!(!changed(&now, &now, &hole, 1.0) && changed(&now, &then, &hole, 1.0));
    }

    #[test]
    fn the_patch_covers_the_hole_and_fades_outside_of_it() {
        let hole = Hole { x: 20, y: 20, w: 20, h: 20 };
        let bytes = png(&picture(60, 60, |_, _| [10, 20, 30]), &hole).unwrap();
        let read = image::load_from_memory(&bytes).unwrap().to_rgba8();
        assert_eq!((read.get_pixel(20, 39).0, read.get_pixel(0, 0).0[3]), ([10, 20, 30, 255], 0));
        assert!((1..255).contains(&read.get_pixel(18, 30).0[3]));
    }

    #[test]
    fn a_patch_lies_above_the_clip_and_goes_along() {
        use crate::joins::tests::{at, stills};
        let (mut s, ids, item) = stills("patch", &[2, 2]);
        let way = (0..50).map(|i| (s.sequence_rate().tick_of(50 + i).0, Affine { a: 2.0, b: 0.0, c: 0.0, d: 2.0, e: i as f64, f: 0.0 })).collect();
        let done = remove_thing(&mut s, ids[1], &Patch { item, way, middle: [100.0, 50.0], grain: 0.02, ..Patch::default() }).unwrap();
        let new = done["clip"].as_u64().unwrap();
        assert_eq!((at(&mut s, new), done["followsCamera"].as_bool()), ((1, 2.0, 2.0), Some(true)));
        let sequence = s.active_sequence().unwrap();
        let still = &sequence.video_tracks[1].items[0];
        let onto = |seconds: f64| render::motion_matrix(sequence, still, (320, 180), None, still.effect_time_at(Tick(ticks(seconds)))).apply(Vec2::new(100.0, 50.0));
        assert!((onto(2.0).x - 200.0).abs() < 0.1 && (onto(3.0).x - 225.0).abs() < 0.1 && (onto(3.0).y - 100.0).abs() < 0.1, "{:?} {:?}", onto(2.0), onto(3.0));
        assert!(still.effects.iter().any(|e| e.effect == "film_grain"));
    }
}
