//! Find a shot that can follow another one through a hard cut because it looks alike: the same
//! shape in the same place, similar colours, the same direction of movement.

use std::sync::Arc;

use filmcraft_engine::Session;
use filmcraft_engine::project::{ItemId, Project};
use filmcraft_engine::render::{self, Affine, SourceProvider, Vec2};
use filmcraft_engine::time::Tick;
use rayon::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};

use crate::design::{set, ticks};
use crate::engine::{Engine, TICKS_PER_SECOND, round};
use crate::error::{AppError, Result};
use crate::joins::make_room;
use crate::materials::{Kind, items_of};
use crate::recipes::{Step, chosen, refuse};
use crate::scene::{find, on_a_picture_track};
use crate::seeing;

/// How many moments are looked at in all, and how close together at most.
const MOST: usize = 480;
const CLOSEST: f64 = 0.5;
/// About this many fields, and pixels to a side of one.
const FIELDS: f64 = 150.0;
const CELL: usize = 6;
/// Directions of an edge.
const WAYS: usize = 6;
/// A shot can be made this much larger, and moved within what that leaves.
const ZOOMS: [f64; 5] = [1.0, 1.12, 1.26, 1.42, 1.6];
const SHOWN: usize = 6;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Match {
    pub item: u64,
    pub name: String,
    pub second: f64,
    /// From 0 to 100.
    pub alike: f64,
    pub shape: f64,
    pub colour: f64,
    pub movement: f64,
    /// Whether one thing in the picture matches, or the picture as a whole.
    pub shares: &'static str,
    /// How the shot has to be framed to lie over the other one.
    pub zoom: f64,
    pub shift: [f64; 2],
}

/// A small picture: red, green, blue from 0 to 1.
struct Small {
    w: usize,
    h: usize,
    px: Vec<[f32; 3]>,
}

impl Small {
    fn gray(&self, x: usize, y: usize) -> f32 {
        let [r, g, b] = self.px[y * self.w + x];
        0.3 * r + 0.59 * g + 0.11 * b
    }

    /// Look at this picture larger, and shifted by parts of its size.
    fn framed(&self, zoom: f64, shift: [f64; 2], w: usize, h: usize) -> Self {
        let px = (0..w * h)
            .map(|i| {
                let part = |at: usize, all: usize, shift: f64| ((at as f64 + 0.5) / all as f64 - 0.5 - shift) / zoom + 0.5;
                let x = (part(i % w, w, shift[0]) * self.w as f64 - 0.5).clamp(0.0, self.w as f64 - 1.001);
                let y = (part(i / w, h, shift[1]) * self.h as f64 - 0.5).clamp(0.0, self.h as f64 - 1.001);
                let (a, b, u, v) = (x as usize, y as usize, x.fract() as f32, y.fract() as f32);
                let at = |x: usize, y: usize| self.px[y.min(self.h - 1) * self.w + x.min(self.w - 1)];
                std::array::from_fn(|c| (at(a, b)[c] * (1.0 - u) + at(a + 1, b)[c] * u) * (1.0 - v) + (at(a, b + 1)[c] * (1.0 - u) + at(a + 1, b + 1)[c] * u) * v)
            })
            .collect();
        Self { w, h, px }
    }
}

/// What a picture looks like, field by field.
struct Look {
    edges: Vec<f32>,
    colour: Vec<[f32; 3]>,
}

impl Look {
    fn new(p: &Small) -> Self {
        let (cols, rows) = (p.w / CELL, p.h / CELL);
        let mut raw = vec![0.0f32; cols * rows * WAYS];
        let mut colour = vec![[0.0f32; 3]; cols * rows];
        for y in 0..rows * CELL {
            for x in 0..cols * CELL {
                let field = y / CELL * cols + x / CELL;
                let c = p.px[y * p.w + x];
                (0..3).for_each(|k| colour[field][k] += c[k] / (CELL * CELL) as f32);
                if x == 0 || y == 0 || x + 1 >= p.w || y + 1 >= p.h {
                    continue;
                }
                let (gx, gy) = (p.gray(x + 1, y) - p.gray(x - 1, y), p.gray(x, y + 1) - p.gray(x, y - 1));
                let strong = (gx * gx + gy * gy).sqrt();
                if strong < 0.02 {
                    continue;
                }
                let way = gy.atan2(gx).rem_euclid(std::f32::consts::PI) / std::f32::consts::PI * WAYS as f32;
                let (one, part) = (way as usize % WAYS, way.fract());
                raw[field * WAYS + one] += strong.sqrt() * (1.0 - part);
                raw[field * WAYS + (one + 1) % WAYS] += strong.sqrt() * part;
            }
        }
        // a shape that is a little off still counts
        let mut edges = vec![0.0f32; raw.len()];
        for y in 0..rows as i32 {
            for x in 0..cols as i32 {
                for (dx, dy, k) in [(0, 0, 1.0f32), (1, 0, 0.35), (-1, 0, 0.35), (0, 1, 0.35), (0, -1, 0.35)] {
                    let (i, j) = (x + dx, y + dy);
                    if (0..cols as i32).contains(&i) && (0..rows as i32).contains(&j) {
                        for w in 0..WAYS {
                            edges[(y as usize * cols + x as usize) * WAYS + w] += k * raw[(j as usize * cols + i as usize) * WAYS + w];
                        }
                    }
                }
            }
        }
        let mean = edges.iter().sum::<f32>() / edges.len().max(1) as f32;
        edges.iter_mut().for_each(|v| *v -= mean);
        let long = edges.iter().map(|v| v * v).sum::<f32>().sqrt();
        edges.iter_mut().for_each(|v| *v /= long.max(1e-6));
        Self { edges, colour }
    }

    fn shape(&self, other: &Self) -> f64 {
        f64::from(self.edges.iter().zip(&other.edges).map(|(a, b)| a * b).sum::<f32>()).clamp(0.0, 1.0)
    }

    fn colours(&self, other: &Self) -> f64 {
        let off: f32 = self.colour.iter().zip(&other.colour).map(|(a, b)| (0..3).map(|c| (a[c] - b[c]).powi(2)).sum::<f32>().sqrt()).sum::<f32>() / self.colour.len().max(1) as f32;
        f64::from(1.0 - off / 0.6).clamp(0.0, 1.0)
    }
}

/// Where each part of the picture goes between two moments, in pixels. None where nothing tells.
fn movement(one: &Small, two: &Small) -> Vec<Option<[f64; 2]>> {
    const REACH: i32 = 6;
    let (cols, rows) = (4, 3);
    (0..cols * rows)
        .map(|i| {
            let (w, h) = (one.w / cols, one.h / rows);
            let (left, top) = (i % cols * w, i / cols * h);
            let cost = |dx: i32, dy: i32| {
                let (mut sum, mut n) = (0.0f32, 0);
                for y in top..top + h {
                    for x in left..left + w {
                        let (a, b) = (x as i32 + dx, y as i32 + dy);
                        if a >= 0 && b >= 0 && (a as usize) < two.w && (b as usize) < two.h {
                            sum += (one.gray(x, y) - two.gray(a as usize, b as usize)).abs();
                            n += 1;
                        }
                    }
                }
                if n * 2 < w * h { f32::MAX } else { sum / n as f32 }
            };
            let still = cost(0, 0);
            let (best, x, y) = (-REACH..=REACH).flat_map(|y| (-REACH..=REACH).map(move |x| (x, y))).map(|(x, y)| (cost(x, y), x, y)).min_by(|a, b| a.0.total_cmp(&b.0))?;
            if still < 0.012 {
                return Some([0.0, 0.0]);
            }
            (best < still * 0.75).then_some([f64::from(x), f64::from(y)])
        })
        .collect()
}

/// 1 when both move the same way, 0.5 when that can't be told.
fn together(a: &[Option<[f64; 2]>], b: &[Option<[f64; 2]>]) -> f64 {
    let both: Vec<f64> = a
        .iter()
        .zip(b)
        .filter_map(|(a, b)| {
            let (a, b) = ((*a)?, (*b)?);
            let long = a[0].hypot(a[1]).max(b[0].hypot(b[1]));
            Some(if long < 1.0 { 1.0 } else { 1.0 - (a[0] - b[0]).hypot(a[1] - b[1]) / (2.0 * long) })
        })
        .collect();
    if both.len() < 3 { 0.5 } else { both.iter().sum::<f64>() / both.len() as f64 }
}

const FORM: usize = 8;

/// One thing of one colour that stands out from what is around it. Places are parts of the picture,
/// `size` is a part of its height.
#[derive(Clone, Debug)]
struct Thing {
    at: [f64; 2],
    size: f64,
    tall: f64,
    /// How much of each part of its box it fills.
    form: [f64; FORM * FORM],
    colour: [f64; 3],
    clear: f64,
}

/// The things that stand out most in a picture.
fn things(p: &Small) -> Vec<Thing> {
    const SAME: f32 = 0.13;
    // smaller or paler, it isn't what people look at
    const SIZE: f64 = 0.15;
    const CLEAR: f64 = 0.4;
    const KEPT: usize = 4;
    let off = |a: [f32; 3], b: [f32; 3]| (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f32>().sqrt();
    let (w, h) = (p.w, p.h);
    let mut of = vec![usize::MAX; w * h];
    let mut found = Vec::new();
    for start in 0..w * h {
        if of[start] != usize::MAX {
            continue;
        }
        let (mut open, mut all, mut sum) = (vec![start], Vec::new(), [0f64; 3]);
        of[start] = start;
        while let Some(i) = open.pop() {
            all.push(i);
            (0..3).for_each(|k| sum[k] += f64::from(p.px[i][k]));
            let mean: [f32; 3] = std::array::from_fn(|k| (sum[k] / all.len() as f64) as f32);
            let (x, y) = (i % w, i / w);
            for j in [(x > 0).then(|| i - 1), (x + 1 < w).then(|| i + 1), (y > 0).then(|| i - w), (y + 1 < h).then(|| i + w)].into_iter().flatten() {
                if of[j] == usize::MAX && off(p.px[j], mean) < SAME {
                    of[j] = start;
                    open.push(j);
                }
            }
        }
        let share = all.len() as f64 / (w * h) as f64;
        if !(0.006..0.35).contains(&share) {
            continue;
        }
        let range = |v: &dyn Fn(usize) -> usize| all.iter().map(|i| v(*i)).fold((usize::MAX, 0), |(a, b), v| (a.min(v), b.max(v)));
        let ((left, right), (top, bottom)) = (range(&|i| i % w), range(&|i| i / w));
        // cut off at the edge, its shape is not known
        if left == 0 || top == 0 || right + 1 == w || bottom + 1 == h {
            continue;
        }
        let (wide, high) = ((right - left + 1) as f64, (bottom - top + 1) as f64);
        if (all.len() as f64) < 0.45 * wide * high || !(0.25..4.0).contains(&(high / wide)) {
            continue;
        }
        let colour = sum.map(|v| v / all.len() as f64);
        // how far the colour is from what lies around it
        let around: Vec<f64> = (0..32)
            .map(|k| {
                let turn = f64::from(k) / 32.0 * std::f64::consts::TAU;
                let x = ((left + right) as f64 / 2.0 + turn.cos() * (wide / 2.0 + 3.0) * 1.1).clamp(0.0, w as f64 - 1.0) as usize;
                let y = ((top + bottom) as f64 / 2.0 + turn.sin() * (high / 2.0 + 3.0) * 1.1).clamp(0.0, h as f64 - 1.0) as usize;
                f64::from(off(p.px[y * w + x], colour.map(|v| v as f32)))
            })
            .collect();
        let clear = around.iter().sum::<f64>() / around.len() as f64;
        let size = (all.len() as f64).sqrt() / h as f64;
        if clear < CLEAR || size < SIZE {
            continue;
        }
        let mut form = [0.0; FORM * FORM];
        for i in &all {
            // a small thing has fewer pixels than parts, so each is spread over what it covers
            for k in 0..4 {
                let part = |at: usize, long: f64, half: usize| (((at as f64 + 0.25 + 0.5 * half as f64) / long * FORM as f64) as usize).min(FORM - 1);
                form[part(i / w - top, high, k / 2) * FORM + part(i % w - left, wide, k % 2)] += (FORM * FORM) as f64 / (4.0 * wide * high);
            }
        }
        found.push(Thing { at: [((left + right + 1) as f64) / 2.0 / w as f64, ((top + bottom + 1) as f64) / 2.0 / h as f64], size, tall: high / wide, form: form.map(|v| v.min(1.0)), colour, clear });
    }
    found.sort_by(|a, b| (b.clear * b.size.sqrt()).total_cmp(&(a.clear * a.size.sqrt())));
    found.truncate(KEPT);
    found
}

/// The two things that are most alike, from 0 to 1, and the framing that lays one over the other.
fn same_thing(here: &[Thing], there: &[Thing]) -> Option<(f64, f64, [f64; 2])> {
    let near = |off: f64, most: f64| (1.0 - off.abs() / most).max(0.0);
    here.iter()
        .flat_map(|a| there.iter().map(move |b| (a, b)))
        .filter_map(|(a, b)| {
            let zoom = (a.size / b.size).clamp(1.0, ZOOMS[ZOOMS.len() - 1]);
            let room = (zoom - 1.0) / 2.0;
            let shift: [f64; 2] = std::array::from_fn(|k| (a.at[k] - 0.5 - (b.at[k] - 0.5) * zoom).clamp(-room, room));
            let left = (0..2).map(|k| (a.at[k] - 0.5 - (b.at[k] - 0.5) * zoom - shift[k]).powi(2)).sum::<f64>().sqrt();
            let colour = (0..3).map(|k| (a.colour[k] - b.colour[k]).powi(2)).sum::<f64>().sqrt();
            let parts = [near(colour, 0.35), near((a.tall / b.tall).ln(), 0.6), near(a.form.iter().zip(&b.form).map(|(a, b)| (a - b).abs()).sum::<f64>() / a.form.len() as f64, 0.25), near(left, 0.15), near((a.size / b.size / zoom).ln(), 0.4)];
            let least = parts.iter().copied().fold(1.0, f64::min);
            let rate = (least + parts.iter().sum::<f64>() / parts.len() as f64) / 2.0 * (a.clear.min(b.clear) / 0.55).min(1.0) * (a.size / 0.25).min(1.0);
            (least > 0.2).then_some((rate, zoom, shift))
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))
}

impl Engine {
    /// The list for the person and the AI.
    pub async fn matches_of(self: &Arc<Self>, clip: u64) -> Result<Value> {
        let found = self.find_matches(clip).await?;
        let best = found.first().map_or(0.0, |m| m.alike);
        let note = if best < 55.0 { "Nothing here matches well. A cut on movement or on the beat, or another ending of this shot, works better than a weak match." } else { "Put the best one in with the recipe match_cut and its item, second, zoom and shift, then look at both sides of the cut." };
        Ok(json!({"matches": found, "note": note}))
    }

    /// The moments in all video materials that look most like the end of this clip.
    pub async fn find_matches(self: &Arc<Self>, clip: u64) -> Result<Vec<Match>> {
        let videos = self.with(|s| Ok(items_of(s, Kind::Video))).await?;
        let _turn = seeing::turn().await;
        self.apart(move |engine| engine.matches(clip, &videos)).await
    }

    fn matches(&self, id: u64, videos: &[u64]) -> Result<Vec<Match>> {
        let (project, provider) = self.snapshot();
        let (sequence, clip) = find(&project, id).ok_or_else(on_a_picture_track)?;
        let wide = f64::from(sequence.settings.width) / f64::from(sequence.settings.height).max(1.0);
        let rows = (FIELDS / wide).sqrt().round().max(3.0) as usize;
        let (w, h) = (((rows as f64 * wide).round() as usize).max(3) * CELL, rows * CELL);
        let frame = sequence.settings.frame_rate.tick_of(1).0.max(1);

        // the end of the clip as it is shown, with its own framing
        let shape = project.source_size(clip.item).ok_or_else(on_a_picture_track)?;
        let shown = |t: Tick| -> Result<Small> {
            let onto = render::motion_matrix(sequence, clip, shape, project.source_par(clip.item), clip.effect_time_at(t));
            let back = onto.inverse().ok_or_else(|| AppError::bad("This footage is too small to see"))?;
            let to = back.then_apply(&Affine::scale(f64::from(sequence.settings.width), f64::from(sequence.settings.height)));
            small(&project, clip.item, clip.source_time_at(t), &to, w, h, &provider)
        };
        let end = (clip.end() - Tick(frame)).max(clip.start);
        let last = shown(end)?;
        let apart = Tick((0.12 * TICKS_PER_SECOND) as i64);
        let going = movement(&shown((end - apart).max(clip.start))?, &last);
        let look = Look::new(&last);
        let stands = things(&last);

        // the part of the material that this clip already shows
        let used = |item: u64, second: f64| {
            let (a, b) = (clip.source_time_at(clip.start).seconds(), clip.source_time_at(end).seconds());
            item == clip.item.0 && second > a.min(b) - 1.0 && second < a.max(b) + 1.0
        };
        let lengths: Vec<(u64, f64)> = videos.iter().filter_map(|i| Some((*i, project.item(ItemId(*i))?.duration().seconds()))).filter(|(i, s)| *s > 0.5 && project.source_size(ItemId(*i)).is_some() && self.can_see(*i)).collect();
        let all: f64 = lengths.iter().map(|(_, s)| s).sum();
        let step = (all / MOST as f64).max(CLOSEST);
        let moments: Vec<(u64, f64)> = lengths.iter().flat_map(|(i, long)| (0..).map(move |n| (*i, 0.1 + f64::from(n) * step)).take_while(move |(_, s)| *s < long - 0.4)).filter(|(i, s)| !used(*i, *s)).collect();
        if moments.is_empty() {
            return Err(AppError::bad("There is no other footage to compare with. Add more videos to the materials first."));
        }

        let working = self.working("Looking for shots that match", true);
        // a picture with some room around the fields, so that it can be looked at closer
        let read = |item: u64, second: f64| {
            let shape = project.source_size(ItemId(item)).unwrap_or((1, 1));
            small(&project, ItemId(item), Tick(ticks(second)), &cover(shape, wide), w * 3 / 2, h * 3 / 2, &provider)
        };
        let mut found: Vec<(f64, f64, f64, f64, [f64; 2], u64, f64, &'static str)> = Vec::new();
        for (i, part) in moments.chunks(16).enumerate() {
            if seeing::stopped() {
                return Err(AppError::stopped());
            }
            let pictures = part.iter().map(|(item, second)| Ok((read(*item, *second)?, *item, *second))).collect::<Result<Vec<_>>>()?;
            found.par_extend(pictures.par_iter().map(|(p, item, second)| {
                let (rate, shape, colour, zoom, shift) = best_framing(&look, p, w, h);
                // the same thing in front of another background is the best match of all
                match same_thing(&stands, &things(p)).map(|(same, zoom, shift)| (0.5 + 0.45 * same, zoom, shift)) {
                    Some((better, zoom, shift)) if better > rate && better > 0.7 => {
                        let other = Look::new(&p.framed(zoom, shift, w, h));
                        (better, look.shape(&other), look.colours(&other), zoom, shift, *item, *second, "one thing")
                    }
                    _ => (rate, shape, colour, zoom, shift, *item, *second, "whole picture"),
                }
            }));
            working.at((i * 16) as f64 / moments.len() as f64);
        }
        let own = clip.item.0;
        found.iter_mut().filter(|f| f.5 == own).for_each(|f| f.0 -= 0.15);
        found.sort_by(|a, b| b.0.total_cmp(&a.0));
        // only the best are worth a look at how they move
        let mut kept: Vec<Match> = Vec::new();
        for (rate, shape, colour, zoom, shift, item, second, shares) in found {
            if kept.len() >= SHOWN * 3 {
                break;
            }
            // different footage makes a match, the same take a moment later only a jump
            let same: Vec<&Match> = kept.iter().filter(|m| m.item == item).collect();
            if same.len() >= 2 || same.iter().any(|m| (m.second - second).abs() < 3.0) {
                continue;
            }
            let moving = movement(&read(item, second)?.framed(zoom, shift, w, h), &read(item, second + 0.12)?.framed(zoom, shift, w, h));
            let movement = together(&going, &moving);
            let percent = |v: f64| (v * 100.0).round();
            let name = project.item(ItemId(item)).map(|i| i.name.clone()).unwrap_or_default();
            kept.push(Match { item, name, second: round(second), alike: percent(rate * 0.85 + movement * 0.15), shape: percent(shape), colour: percent(colour), movement: percent(movement), shares, zoom: round(zoom), shift: shift.map(|v| (v.abs().min((round(zoom) - 1.0) / 2.0) * 1000.0).floor() / 1000.0 * v.signum()) });
        }
        kept.sort_by(|a, b| b.alike.total_cmp(&a.alike));
        kept.truncate(SHOWN);
        Ok(kept)
    }
}

/// How well a picture fits at its best: all in all, by shape, by colour, and how it is framed then.
fn best_framing(look: &Look, picture: &Small, w: usize, h: usize) -> (f64, f64, f64, f64, [f64; 2]) {
    let mut best = (f64::MIN, 0.0, 0.0, 1.0, [0.0; 2]);
    for zoom in ZOOMS {
        let room = (zoom - 1.0) / 2.0;
        let steps: &[f64] = if room > 0.0 { &[-1.0, -0.5, 0.0, 0.5, 1.0] } else { &[0.0] };
        for shift in steps.iter().flat_map(|x| steps.iter().map(move |y| [x * room, y * room])) {
            let other = Look::new(&picture.framed(zoom, shift, w, h));
            let (shape, colour) = (look.shape(&other), look.colours(&other));
            // a larger picture is a softer one, so it needs a reason
            let rate = shape * 0.7 + colour * 0.3;
            if rate - (zoom - 1.0) * 0.08 > best.0 {
                best = (rate - (zoom - 1.0) * 0.08, shape, colour, zoom, shift);
            }
        }
    }
    best
}

/// From parts of the final picture to pixels of the footage, when the footage fills the picture.
fn cover(shape: (u32, u32), wide: f64) -> Affine {
    let (sw, sh) = (f64::from(shape.0), f64::from(shape.1));
    let (w, h) = if sw / sh > wide { (sh * wide, sh) } else { (sw, sw / wide) };
    Affine { a: w, b: 0.0, c: 0.0, d: h, e: (sw - w) / 2.0, f: (sh - h) / 2.0 }
}

/// A small picture of part of the footage. `to` goes from parts of the picture to its pixels.
fn small(project: &Project, item: ItemId, time: Tick, to: &Affine, w: usize, h: usize, provider: &dyn SourceProvider) -> Result<Small> {
    let shape = project.source_size(item).ok_or_else(on_a_picture_track)?;
    // as many pixels as the small picture needs, twice as fine to look calm
    let scale = (2.0 * w as f64 / to.a.hypot(to.b).max(1.0)).min(1.0) as f32;
    let image = render::render_item(project, item, time, scale, provider).ok_or_else(|| AppError::bad("This footage can't be read"))?;
    let k = Vec2::new(image.w as f64 / f64::from(shape.0.max(1)), image.h as f64 / f64::from(shape.1.max(1)));
    let bytes = image.over_black_rgba8();
    let at = |x: f64, y: f64| {
        let p = to.apply(Vec2::new(x, y));
        let (x, y) = ((p.x * k.x) as isize, (p.y * k.y) as isize);
        if x < 0 || y < 0 || x >= image.w as isize || y >= image.h as isize {
            return [0.0; 3];
        }
        let i = (y as usize * image.w + x as usize) * 4;
        [bytes[i], bytes[i + 1], bytes[i + 2]].map(|v| f32::from(v) / 255.0)
    };
    let px = (0..w * h)
        .map(|i| {
            let mut sum = [0.0f32; 3];
            for (dx, dy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                let c = at(((i % w) as f64 + dx) / w as f64, ((i / w) as f64 + dy) / h as f64);
                (0..3).for_each(|k| sum[k] += c[k] / 4.0);
            }
            sum
        })
        .collect();
    Ok(Small { w, h, px })
}

/// Put the shot right after the clip, framed so that both look alike at the cut.
pub fn match_cut(s: &mut Session, id: u64, item: u64, second: f64, seconds: f64, zoom: f64, shift: [f64; 2]) -> Step<Value> {
    if !(0.3..=600.0).contains(&seconds) || second < 0.0 {
        return Err(refuse("The new shot can be 0.3 to 600 seconds long, from a second of the video on"));
    }
    if !(1.0..=3.0).contains(&zoom) || shift.iter().any(|v| v.abs() > (zoom - 1.0) / 2.0 + 0.001) {
        return Err(refuse("The zoom goes from 1 to 3, and the shift may not leave an empty edge: at most half of what the zoom adds"));
    }
    let clip = chosen(s, &[id])?.remove(0);
    let video = s.project.item(ItemId(item)).filter(|i| i.has_video()).ok_or_else(|| refuse("That item is not a video"))?;
    let left = video.duration().seconds() - second;
    if left < 0.3 {
        return Err(refuse("The video ends there"));
    }
    let rate = s.sequence_rate();
    let long = rate.snap(Tick(ticks(seconds.min(left)))).0;
    let end = clip.start + clip.length;
    let stayed = make_room(s, &clip, long)?;
    let placed = s.execute("timeline.place", json!({"item": item, "track": format!("V{}", clip.track + 1), "time": end, "sourceIn": ticks(second), "duration": long, "audio": false}))?;
    let new = placed["clips"][0].as_u64().ok_or_else(|| refuse("The shot could not be placed"))?;
    s.execute("clip.fillFrame", json!({"clips": [new]}))?;
    if zoom > 1.0 {
        let scale = chosen(s, &[new])?[0].scale;
        let size = s.active_sequence().map(|q| (f64::from(q.settings.width), f64::from(q.settings.height))).unwrap_or_default();
        set(s, new, "motion", &[("scale", json!(scale * zoom)), ("position", json!([size.0 * (0.5 + shift[0]), size.1 * (0.5 + shift[1])]))])?;
    }
    let mut done = json!({"clip": new, "cutAt": round(end as f64 / TICKS_PER_SECOND), "seconds": round(long as f64 / TICKS_PER_SECOND)});
    if stayed > 0 {
        done["note"] = json!("Everything after the cut moved back. Music, voice or titles that run over the cut stayed in place: check that they still fit.");
    }
    Ok(done)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A light disc on a dark ground.
    fn disc(w: usize, h: usize, x: f64, y: f64, r: f64) -> Small {
        let px = (0..w * h)
            .map(|i| {
                let off = ((i % w) as f64 / w as f64 - x) * w as f64 / h as f64;
                let far = off.hypot((i / w) as f64 / h as f64 - y);
                [if far < r { 0.9 } else { 0.1 }; 3]
            })
            .collect();
        Small { w, h, px }
    }

    #[test]
    fn the_same_shape_is_found_and_brought_into_place() {
        let (w, h) = (96, 54);
        let look = Look::new(&disc(w, h, 0.5, 0.5, 0.3));
        let same = best_framing(&look, &disc(144, 81, 0.5, 0.5, 0.3), w, h);
        assert!(same.1 > 0.9 && same.3 == 1.0, "{same:?}");
        // smaller and to the left: closer, and moved to the right
        let small = best_framing(&look, &disc(144, 81, 0.42, 0.5, 0.21), w, h);
        assert!(small.1 > 0.8 && small.3 > 1.2 && small.4[0] > 0.05, "{small:?}");
        // stripes are no disc
        let stripes = Small { w: 144, h: 81, px: (0..144 * 81).map(|i| [if i % 144 / 9 % 2 == 0 { 0.9 } else { 0.1 }; 3]).collect() };
        assert!(best_framing(&look, &stripes, w, h).1 < small.1 - 0.2);
    }

    #[test]
    fn the_same_thing_is_found_in_front_of_another_background() {
        // an orange ball over stripes, and one over a checked floor, smaller and higher
        let ball = |w: usize, h: usize, x: f64, y: f64, r: f64, checked: bool, colour: [f32; 3]| {
            let mut p = disc(w, h, x, y, r);
            for (i, c) in p.px.iter_mut().enumerate() {
                let back = if checked { (i % w / 7 + i / w / 7) % 2 == 0 } else { i % w / 5 % 2 == 0 };
                *c = if c[0] > 0.5 { colour } else if back { [0.1, 0.2, 0.4] } else { [0.4, 0.45, 0.6] };
            }
            p
        };
        let orange = [1.0, 0.55, 0.1];
        let here = things(&ball(96, 54, 0.5, 0.45, 0.2, false, orange));
        let (rate, zoom, shift) = same_thing(&here, &things(&ball(144, 81, 0.42, 0.42, 0.15, true, orange))).unwrap();
        assert!(rate > 0.7 && (zoom - 1.33).abs() < 0.08 && (shift[0] - 0.107).abs() < 0.02, "{rate} {zoom} {shift:?}");
        // a green one is something else, and a floor alone is nothing
        assert!(same_thing(&here, &things(&ball(144, 81, 0.42, 0.42, 0.15, true, [0.1, 0.8, 0.2]))).is_none());
        assert!(same_thing(&here, &things(&ball(144, 81, 0.42, 0.42, 0.0, true, orange))).is_none());
    }

    #[test]
    fn movement_has_a_direction() {
        let ground = |at: i32| {
            let px = (0..96 * 54).map(|i| { let (x, y) = (i % 96 + at, i / 96); [((f64::from(x) * 0.7).sin() * (f64::from(y) * 0.45).cos() + (f64::from(x * y) * 0.013).sin()) as f32 / 4.0 + 0.5; 3] }).collect();
            Small { w: 96, h: 54, px }
        };
        let (right, left) = (movement(&ground(0), &ground(3)), movement(&ground(0), &ground(-3)));
        assert_eq!(right[5], Some([-3.0, 0.0]));
        assert!(together(&right, &right) > 0.99 && together(&right, &left) < 0.1);
    }

    #[test]
    fn footage_covers_the_picture() {
        let to = cover((1920, 1080), 9.0 / 16.0);
        assert_eq!((to.apply(Vec2::new(0.5, 0.5)), to.d), (Vec2::new(960.0, 540.0), 1080.0));
        assert!((to.a - 607.5).abs() < 1e-9);
    }

    #[test]
    fn a_match_cut_makes_room_and_keeps_the_picture_full() {
        use crate::joins::tests::{at, stills, title};
        let (mut s, ids, item) = stills("match", &[2, 2]);
        let over = title(&mut s, 1, 1.0, 2.0);
        let done = match_cut(&mut s, ids[0], item, 0.0, 1.0, 1.2, [0.1, -0.05]).unwrap();
        let new = done["clip"].as_u64().unwrap();
        assert_eq!((at(&mut s, new), at(&mut s, ids[1]).1, at(&mut s, over).1), ((0, 2.0, 1.0), 3.0, 1.0));
        assert!((chosen(&mut s, &[new]).unwrap()[0].scale - 480.0).abs() < 1.0, "320 pixels fill 1280, and 1.2 times that");
        // this would leave an empty edge
        assert!(match_cut(&mut s, ids[0], item, 0.0, 1.0, 1.2, [0.2, 0.0]).is_err());
    }
}
