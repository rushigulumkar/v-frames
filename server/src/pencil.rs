//! A photo drawn again with a pencil: thousands of strokes that follow the form, as dark as the
//! photo is there. What is kept is only the ink, on nothing, so it lies on any background.
//!
//! The picture also remembers when the pen came to each place. The effect `pencil_drawing`
//! (`filmcraft_render::vfx::prints`) reads that and shows the drawing as far as it has come.

use std::path::PathBuf;
use std::sync::Arc;

use filmcraft_engine::Session;
use filmcraft_engine::project::ItemId;
use filmcraft_engine::render::{self, Image};
use filmcraft_engine::time::Tick;
use image::{Rgba, RgbaImage};
use rayon::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::design::{Area, Stage, When, color, keyframe, set, ticks};
use crate::engine::Engine;
use crate::error::{AppError, Result};
use crate::materials::{self, Kind};
use crate::notes::Source;
use crate::recipes::{Step, clips, refuse};
use crate::seeing::{self, Face};
use crate::sketch::Hand;
use crate::themes::{above, lay};

/// The drawing's longer side, in pixels. A small one is drawn large all the same: strokes that are
/// fine against the face are what makes it look like the person.
const LONGEST: f64 = 1800.0;
const LEAST: f64 = 1400.0;
/// By this part of the time, the lines are there. The shading comes after them.
const LINES: f32 = 0.4;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    /// Lines and soft shading.
    #[default]
    Pencil,
    /// Lines only.
    Ink,
    /// Lines, and coloured pencils in the colours of the photo.
    Color,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SketchPhoto {
    /// A picture or a video of the materials.
    pub item: u64,
    /// Which moment of a video.
    #[serde(default)]
    pub second: f64,
    /// Where it goes. The drawing keeps its shape and fits inside.
    pub area: Option<Area>,
    #[serde(default)]
    pub style: Style,
    /// A light colour draws the light parts, as chalk does on a blackboard.
    pub color: Option<String>,
    /// Paper behind the drawing alone, in this colour. Without it, all is see-through.
    pub paper: Option<String>,
    /// Draw what is behind the person or thing too.
    #[serde(default)]
    pub keep_background: bool,
    /// How long the pen takes, in seconds. 0 shows the whole drawing.
    pub draw: Option<f64>,
    #[serde(flatten)]
    when: When,
    #[serde(skip)]
    pub made: Made,
}

/// What was drawn before the edit began.
#[derive(Clone, Debug, Default)]
pub struct Made {
    ink: u64,
    paper: Option<u64>,
    colors: Option<u64>,
    size: [f64; 2],
    background: &'static str,
}

/// One value for each pixel.
struct Plane {
    w: usize,
    h: usize,
    px: Vec<f32>,
}

impl Plane {
    fn map(&self, f: impl Fn(f32) -> f32 + Sync) -> Self {
        Self { w: self.w, h: self.h, px: self.px.par_iter().map(|v| f(*v)).collect() }
    }

    fn with(&self, other: &Self, f: impl Fn(f32, f32) -> f32 + Sync) -> Self {
        Self { w: self.w, h: self.h, px: self.px.par_iter().zip(&other.px).map(|(a, b)| f(*a, *b)).collect() }
    }

    fn blurred(&self, sigma: f32) -> Self {
        let reach = (sigma * 3.0).ceil().max(1.0) as isize;
        let mut kernel: Vec<f32> = (-reach..=reach).map(|i| (-(i * i) as f32 / (2.0 * sigma * sigma)).exp()).collect();
        let all: f32 = kernel.iter().sum();
        kernel.iter_mut().for_each(|v| *v /= all);
        let (w, h) = (self.w, self.h);
        let near = |i: usize, k: usize, n: usize| (i as isize + k as isize - reach).clamp(0, n as isize - 1) as usize;
        let mut across = vec![0.0; w * h];
        across.par_chunks_mut(w).zip(self.px.par_chunks(w)).for_each(|(out, row)| {
            for (x, o) in out.iter_mut().enumerate() {
                *o = kernel.iter().enumerate().map(|(k, v)| v * row[near(x, k, w)]).sum();
            }
        });
        let mut px = vec![0.0; w * h];
        px.par_chunks_mut(w).enumerate().for_each(|(y, out)| {
            for (k, v) in kernel.iter().enumerate() {
                let from = near(y, k, h) * w;
                out.iter_mut().zip(&across[from..from + w]).for_each(|(o, a)| *o += v * a);
            }
        });
        Self { w, h, px }
    }

    /// How fast it changes across and down.
    fn slopes(&self) -> (Self, Self) {
        let at = |x: usize, y: usize| self.px[y * self.w + x];
        let make = |f: &(dyn Fn(usize, usize) -> f32 + Sync)| Self { w: self.w, h: self.h, px: (0..self.w * self.h).into_par_iter().map(|i| f(i % self.w, i / self.w)).collect() };
        (make(&|x, y| at((x + 1).min(self.w - 1), y) - at(x.saturating_sub(1), y)), make(&|x, y| at(x, (y + 1).min(self.h - 1)) - at(x, y.saturating_sub(1))))
    }

    /// The value that this part of the pixels lies below, among those that count.
    fn part(&self, counts: &Self, part: f32) -> f32 {
        let mut some: Vec<f32> = self.px.iter().zip(&counts.px).step_by(7).filter(|(_, c)| **c > 0.5).map(|(v, _)| *v).collect();
        if some.is_empty() {
            return part;
        }
        some.sort_unstable_by(f32::total_cmp);
        some[((some.len() - 1) as f32 * part) as usize]
    }
}

/// Which way a stroke runs: along edges, and where there are none, with the form.
fn direction(light: &Plane, k: f32) -> Vec<f32> {
    let (across, down) = light.blurred(2.5 * k).slopes();
    let products = [across.with(&across, |a, b| a * b), across.with(&down, |a, b| a * b), down.with(&down, |a, b| a * b)];
    let flow = |sigma: f32| {
        let [xx, xy, yy] = [0, 1, 2].map(|i| products[i].blurred(sigma).px);
        // the doubled angle, how sure it is, and how strong the edge
        (0..xx.len()).into_par_iter().map(|i| { let (d, e) = (xx[i] - yy[i], 2.0 * xy[i]); let sum = xx[i] + yy[i]; (e.atan2(d) + std::f32::consts::PI, d.hypot(e) / (sum + 1e-9), sum) }).collect::<Vec<_>>()
    };
    let (near, wide) = (flow(6.0 * k), flow(22.0 * k));
    let mut strong: Vec<f32> = near.iter().step_by(7).map(|v| v.2).collect();
    strong.sort_unstable_by(f32::total_cmp);
    let strong = strong[strong.len() * 85 / 100].max(1e-9);
    let mix = |a: f32, b: f32, part: f32| (part * a.sin() + (1.0 - part) * b.sin()).atan2(part * a.cos() + (1.0 - part) * b.cos());
    near.par_iter()
        .zip(&wide)
        .map(|(n, w)| {
            let form = mix(w.0, -std::f32::consts::FRAC_PI_2, w.1.clamp(0.0, 1.0) * 0.65);
            mix(n.0, form, (n.2 / strong).clamp(0.0, 1.0) * n.1) / 2.0
        })
        .collect()
}

/// Lines as a hand draws them: each place looks along the way of the stroke. What goes on there is
/// a line and becomes even; the dots and dashes of a cloth or of skin fade.
fn long_lines(lines: &Plane, way: &[f32], reach: usize) -> Plane {
    let (w, h) = (lines.w, lines.h);
    let px = (0..w * h).into_par_iter().map(|start| {
        let mut sum = lines.px[start];
        for side in [1.0f32, -1.0] {
            let (mut x, mut y) = ((start % w) as f32, (start / w) as f32);
            let (mut dx, mut dy) = (way[start].cos() * side, way[start].sin() * side);
            for _ in 0..reach {
                (x, y) = (x + dx, y + dy);
                let (column, row) = (x.round(), y.round());
                if column < 0.0 || row < 0.0 || column as usize >= w || row as usize >= h {
                    break;
                }
                let i = row as usize * w + column as usize;
                sum += lines.px[i];
                let (nx, ny) = (way[i].cos(), way[i].sin());
                let on = if nx * dx + ny * dy < 0.0 { -1.0 } else { 1.0 };
                (dx, dy) = (nx * on, ny * on);
            }
        }
        sum / (2 * reach + 1) as f32
    }).collect();
    Plane { w, h, px }
}

/// The ink on the paper so far, and when each place got its first and its last.
struct Sheet {
    ink: Plane,
    first: Vec<f32>,
    last: Vec<f32>,
    /// The ink when the lines were done.
    lines: Vec<f32>,
    grain: Plane,
}

/// One layer of strokes.
struct Pass<'a> {
    want: &'a Plane,
    /// How many strokes for each million pixels, and how many times.
    strokes: f32,
    rounds: usize,
    length: f32,
    press: f32,
    /// From when to when, of the whole time.
    time: [f32; 2],
}

impl Sheet {
    fn new(w: usize, h: usize, hand: &mut Hand) -> Self {
        let rough = Plane { w, h, px: (0..w * h).map(|_| hand.shake() as f32).collect() }.blurred(1.0);
        Self { ink: Plane { w, h, px: vec![0.0; w * h] }, first: vec![2.0; w * h], last: vec![0.0; w * h], lines: vec![0.0; w * h], grain: rough.map(|v| (1.0 + v * 0.7).clamp(0.6, 1.4)) }
    }

    /// Strokes begin where ink is missing most, and end where there is enough.
    fn draw(&mut self, pass: &Pass, way: &[f32], [top, bottom]: [f32; 2], k: f32, hand: &mut Hand) {
        let (w, h) = (self.ink.w, self.ink.h);
        let count = (pass.strokes * (w * h) as f32 / 1e6 / k) as usize;
        let mut chance = move || (hand.shake() as f32 + 1.0) / 2.0;
        for round in 0..pass.rounds {
            let mut sum = 0.0f64;
            let missing: Vec<f64> = pass.want.px.iter().zip(&self.ink.px).map(|(want, ink)| { sum += f64::from((want - ink).max(0.0).powf(1.3)); sum }).collect();
            if sum < 1.0 {
                return;
            }
            let mut layer = vec![0.0f32; w * h];
            for _ in 0..count {
                // one number for the whole search: a new one at every step would lead to the middle
                let wanted = f64::from(chance()) * sum;
                let at = missing.partition_point(|v| *v < wanted).min(w * h - 1);
                let (mut x, mut y) = ((at % w) as f32, (at / w) as f32);
                let long = (pass.length * k * (0.5 + 0.8 * chance())).max(4.0);
                let turn = (chance() + chance() + chance() - 1.5) * 0.22;
                let side = if chance() < 0.5 { 1.0 } else { -1.0 };
                let (mut dx, mut dy) = (way[at].cos() * side, way[at].sin() * side);
                // from the top down, but never as if behind a ruler
                let place = ((y - top) / (bottom - top).max(1.0) * 0.8 + x / w as f32 * 0.2).clamp(0.0, 1.0);
                let turn_of = (place * 0.78 + chance() * 0.16 + round as f32 / pass.rounds as f32 * 0.06).min(1.0);
                let moment = pass.time[0] + (pass.time[1] - pass.time[0]) * turn_of;
                for step in 0..long as usize {
                    let (column, row) = (x as usize, y as usize);
                    if x < 0.0 || y < 0.0 || column + 1 >= w || row + 1 >= h {
                        break;
                    }
                    let i = row * w + column;
                    if pass.want.px[i] <= self.ink.px[i] * 0.75 || pass.want.px[i] < 0.03 {
                        break;
                    }
                    let press = pass.press * (std::f32::consts::PI * ((step as f32 + 1.0) / long).clamp(0.04, 0.96)).sin().sqrt();
                    let now = (moment + step as f32 / long * 0.02).clamp(0.004, 1.0);
                    let (u, v) = (x.fract(), y.fract());
                    for (i, part) in [(i, (1.0 - u) * (1.0 - v)), (i + 1, u * (1.0 - v)), (i + w, (1.0 - u) * v), (i + w + 1, u * v)] {
                        layer[i] += press * part;
                        self.first[i] = self.first[i].min(now);
                        self.last[i] = self.last[i].max(now);
                    }
                    let angle = way[i] + turn;
                    let (nx, ny) = (angle.cos(), angle.sin());
                    let on = if nx * dx + ny * dy < 0.0 { -1.0 } else { 1.0 };
                    (dx, dy) = (nx * on, ny * on);
                    (x, y) = (x + dx, y + dy);
                }
            }
            let soft = Plane { w, h, px: layer }.blurred(0.6);
            self.ink.px.par_iter_mut().zip(&soft.px).zip(&self.grain.px).for_each(|((ink, more), grain)| *ink = 1.0 - (1.0 - *ink) * (-more * grain).exp());
        }
    }

    /// As a picture: how much ink is how solid it is. Its red says when the first stroke came, its
    /// blue when the last, and its green how much of the ink belongs to the lines: shades of dark
    /// that hardly show without the effect.
    fn picture(mut self, chalk: bool) -> RgbaImage {
        // the engine mixes light as it is, and a pencil is judged as the eye sees it
        let solid = |ink: f32| if chalk { ink.powf(1.7) } else { 1.0 - (1.0 - ink).powf(2.2) };
        let (w, h) = (self.ink.w, self.ink.h);
        // the soft edge of a stroke comes with the stroke
        let (first, last) = (self.first.clone(), self.last.clone());
        for i in (0..w * h).filter(|i| first[*i] > 1.0) {
            let (x, y) = (i % w, i / w);
            for row in y.saturating_sub(2)..(y + 3).min(h) {
                for i2 in row * w + x.saturating_sub(2)..row * w + (x + 3).min(w) {
                    if first[i2] <= 1.0 {
                        self.first[i] = self.first[i].min(first[i2]);
                        self.last[i] = self.last[i].max(last[i2]);
                    }
                }
            }
        }
        let code = |v: f32| (20.0 + v.clamp(0.0, 1.0) * 64.0).round() as u8;
        RgbaImage::from_fn(w as u32, h as u32, |x, y| {
            let i = y as usize * w + x as usize;
            let all = solid((self.ink.px[i] * 1.02).min(1.0));
            let lines = solid(self.lines[i]) / all.max(1e-4);
            Rgba([code(self.first[i]), code(lines), code(self.last[i]), if self.first[i] > 1.0 { 0 } else { (all * 255.0).round() as u8 }])
        })
    }
}

/// What stands before a plain wall, a sky or a white page: everything that isn't joined to the
/// edge of the picture by its colour.
fn before_plain(photo: &Image) -> Option<Plane> {
    const SMALL: usize = 320;
    let k = SMALL as f32 / photo.w.max(photo.h) as f32;
    let (w, h) = (((photo.w as f32 * k) as usize).max(8), ((photo.h as f32 * k) as usize).max(8));
    let bytes = photo.over_black_rgba8();
    let soft = [0, 1, 2].map(|c| Plane { w: photo.w, h: photo.h, px: bytes.chunks_exact(4).map(|p| f32::from(p[c]) / 255.0).collect() }.blurred(0.6 / k.min(1.0)));
    let at = |i: usize| { let (x, y) = ((((i % w) as f32 + 0.5) / k) as usize, (((i / w) as f32 + 0.5) / k) as usize); [0, 1, 2].map(|c| soft[c].px[y.min(photo.h - 1) * photo.w + x.min(photo.w - 1)]) };
    let small: Vec<[f32; 3]> = (0..w * h).map(at).collect();
    let far = |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum::<f32>().sqrt();
    // things stand on the lower edge, so the wall is asked about at the others
    let border: Vec<usize> = (0..w).chain((0..h * 2 / 3).flat_map(|y| [y * w, y * w + w - 1])).collect();
    let mut usual = [0.0; 3];
    for (c, v) in usual.iter_mut().enumerate() {
        let mut all: Vec<f32> = border.iter().map(|i| small[*i][c]).collect();
        all.sort_unstable_by(f32::total_cmp);
        *v = all[all.len() / 2];
    }
    if border.iter().filter(|i| far(small[**i], usual) < 0.16).count() * 10 < border.len() * 7 {
        return None;
    }
    let mut wall = vec![false; w * h];
    let mut next: Vec<usize> = border.into_iter().filter(|i| far(small[*i], usual) < 0.16).collect();
    next.iter().for_each(|i| wall[*i] = true);
    while let Some(i) = next.pop() {
        let (x, y) = (i % w, i / w);
        for (there, n) in [(x > 0, i.wrapping_sub(1)), (x + 1 < w, i + 1), (y > 0, i.wrapping_sub(w)), (y + 1 < h, i + w)] {
            if there && !wall[n] && far(small[n], small[i]) < 0.045 && far(small[n], usual) < 0.26 {
                wall[n] = true;
                next.push(n);
            }
        }
    }
    // a thing that runs out of the picture on many sides is a place, not a thing
    let open = (0..w).chain((0..h * 2 / 3).flat_map(|y| [y * w, y * w + w - 1])).filter(|i| !wall[*i]).count();
    if open * 16 > w + h * 4 / 3 {
        return None;
    }
    let thing = wall.iter().filter(|w| !**w).count() as f32 / wall.len() as f32;
    (0.03..0.92).contains(&thing).then(|| Plane { w, h, px: wall.iter().map(|w| if *w { 0.0 } else { 1.0 }).collect() }.blurred(1.0).map(|v| ((v - 0.35) / 0.3).clamp(0.0, 1.0)))
}

impl Plane {
    /// At another size, by averaging or in between.
    fn sized(&self, w: usize, h: usize) -> Self {
        let from = if w < self.w { self.blurred((self.w as f32 / w as f32 * 0.45).max(0.3)) } else { Self { w: self.w, h: self.h, px: self.px.clone() } };
        let place = |i: usize, n: usize, of: usize| { let p = ((i as f32 + 0.5) * of as f32 / n as f32 - 0.5).clamp(0.0, of as f32 - 1.0); (p as usize, (p as usize + 1).min(of - 1), p.fract()) };
        let px = (0..w * h).into_par_iter().map(|i| {
            let ((l, r, u), (t, b, v)) = (place(i % w, w, from.w), place(i / w, h, from.h));
            let at = |x: usize, y: usize| from.px[y * from.w + x];
            (at(l, t) * (1.0 - u) + at(r, t) * u) * (1.0 - v) + (at(l, b) * (1.0 - u) + at(r, b) * u) * v
        }).collect();
        Self { w, h, px }
    }

    /// The same shape with its edge where the photo has one (a guided filter).
    fn along(&self, photo: &Self) -> Self {
        let mean = |p: &Self| p.blurred(5.0);
        let (i, p) = (mean(photo), mean(self));
        let (ii, ip) = (mean(&photo.with(photo, |a, b| a * b)), mean(&photo.with(self, |a, b| a * b)));
        let slope = Self { w: self.w, h: self.h, px: (0..self.px.len()).into_par_iter().map(|k| (ip.px[k] - i.px[k] * p.px[k]) / (ii.px[k] - i.px[k] * i.px[k] + 1e-3)).collect() };
        let rest = Self { w: self.w, h: self.h, px: (0..self.px.len()).into_par_iter().map(|k| p.px[k] - slope.px[k] * i.px[k]).collect() };
        let (slope, rest) = (mean(&slope), mean(&rest));
        Self { w: self.w, h: self.h, px: (0..self.px.len()).into_par_iter().map(|k| ((slope.px[k] * photo.px[k] + rest.px[k] - 0.3) / 0.4).clamp(0.0, 1.0)).collect() }
    }
}

/// The nearness that the ground and the wall have in each row, at its left and right end. A floor
/// comes nearer from row to row, but hardly within one.
fn behind(near: &Plane) -> Vec<[f32; 2]> {
    let side = (near.w / 14).max(2);
    let rows: Vec<[f32; 2]> = near.px.chunks(near.w).map(|row| [&row[..side], &row[near.w - side..]].map(|part| { let mut v = part.to_vec(); v.sort_unstable_by(f32::total_cmp); v[v.len() / 2] })).collect();
    let reach = near.h / 40;
    (0..rows.len()).map(|y| { let part = &rows[y.saturating_sub(reach)..(y + reach + 1).min(rows.len())]; [0, 1].map(|s| part.iter().map(|r| r[s]).sum::<f32>() / part.len() as f32) }).collect()
}

/// On how many sides a shape runs out of the picture. People do so below, and perhaps above or at
/// one side. What fills the picture on three sides is a table or a close animal.
fn sides(shape: &[f32], w: usize, h: usize) -> usize {
    let much = |of: &mut dyn Iterator<Item = usize>, all: usize| of.filter(|i| shape[*i] > 0.5).count() * 10 > all;
    [much(&mut (0..w), w), much(&mut (w * (h - 1)..w * h), w), much(&mut (0..h).map(|y| y * w), h), much(&mut (0..h).map(|y| y * w + w - 1), h)].into_iter().filter(|v| *v).count()
}

/// The largest connected part of a shape.
fn largest(shape: &[bool], w: usize) -> Vec<bool> {
    let h = shape.len() / w;
    let (mut seen, mut best) = (vec![false; shape.len()], Vec::new());
    for start in 0..shape.len() {
        if seen[start] || !shape[start] {
            continue;
        }
        seen[start] = true;
        let (mut part, mut next) = (Vec::new(), vec![start]);
        while let Some(i) = next.pop() {
            part.push(i);
            for n in beside(i, w, h) {
                if shape[n] && !seen[n] {
                    seen[n] = true;
                    next.push(n);
                }
            }
        }
        if part.len() > best.len() {
            best = part;
        }
    }
    let mut out = vec![false; shape.len()];
    best.into_iter().for_each(|i| out[i] = true);
    out
}

/// The four neighbours of a pixel, as far as they are there.
fn beside(i: usize, w: usize, h: usize) -> impl Iterator<Item = usize> {
    let (x, y) = (i % w, i / w);
    [(x > 0, i.wrapping_sub(1)), (x + 1 < w, i + 1), (y > 0, i.wrapping_sub(w)), (y + 1 < h, i + w)].into_iter().filter(|(there, _)| *there).map(|(_, n)| n)
}

/// A newspaper or a guitar has an end. A wall or stairs beside the person go on: over a wide front
/// they reach as far as was looked, or run out of the photo. Those are left out again, except what is
/// clearly in front of the person, thin like a tripod, or mostly enclosed like a nose the model missed.
fn leave_places(kept: &mut [bool], core: &[bool], reached: &[Option<(f32, f32)>], near: &Plane, far: f32) {
    let (w, h) = (near.w, near.h);
    let mut seen = core.to_vec();
    for start in 0..w * h {
        if seen[start] || !kept[start] {
            continue;
        }
        seen[start] = true;
        let (mut part, mut next) = (Vec::new(), vec![start]);
        while let Some(i) = next.pop() {
            part.push(i);
            for n in beside(i, w, h) {
                if kept[n] && !seen[n] {
                    seen[n] = true;
                    next.push(n);
                }
            }
        }
        let (mut front, mut out, mut nearer, mut touches, mut rim) = (0, 0, 0.0, 0, 0);
        for i in &part {
            let Some((from, steps)) = reached[*i] else { continue };
            front += usize::from(steps >= far - 1.5);
            out += usize::from(i % w == 0 || i % w == w - 1);
            nearer += near.px[*i] - from;
            for n in beside(*i, w, h) {
                touches += usize::from(core[n]);
                rim += usize::from(!core[n] && !kept[n]);
            }
        }
        // a helmet may be cut off by the photo, for it is clearly in front. What reaches on and on is no
        // helmet, however near it is: a door, an open window
        let before = nearer / (part.len() as f32) >= 0.05;
        let goes_on = front as f32 > (part.len() as f32).sqrt() * 0.25 || out * 12 > h && !before;
        let thin = part.len() * 60 < (touches + rim) * w.max(h);
        if goes_on && !thin && touches < rim {
            part.into_iter().for_each(|i| kept[i] = false);
        }
    }
}

/// The person with what they hold, wear or stand behind: it touches them and is as near as they
/// are, or nearer. A model for people leaves out a helmet, a guitar or a camera.
fn with_held(person: &Plane, near: &Plane, photo: &Plane) -> Plane {
    let (w, h) = (near.w, near.h);
    let who = person.sized(w, h);
    let behind = behind(near);
    let core: Vec<bool> = who.px.iter().map(|v| *v > 0.6).collect();
    let size = core.iter().filter(|c| **c).count();
    let far = (size as f32).sqrt() * 0.9;
    // whoever stands in the photo has only the floor under their feet
    let lowest = core.iter().rposition(|c| *c).map_or(h, |i| i / w);
    let floor = if lowest * 100 < h * 98 { lowest } else { h };
    // each place is asked about against the part of the person it was reached from
    // as it is a little further in: at the very edge, the model mixes the person with the wall
    let mut deep: Vec<f32> = core.iter().zip(&near.px).map(|(c, n)| if *c { *n } else { 0.0 }).collect();
    let reach = (w.max(h) / 60).max(2);
    for turned in [false, true] {
        let from = deep.clone();
        let (long, step) = if turned { (h, w) } else { (w, 1) };
        deep.par_iter_mut().enumerate().for_each(|(i, d)| {
            let at = if turned { i / w } else { i % w };
            *d = (at.saturating_sub(reach)..(at + reach + 1).min(long)).map(|k| from[i + k * step - at * step]).fold(0.0, f32::max);
        });
    }
    let mut reached: Vec<Option<(f32, f32)>> = core.iter().zip(&deep).map(|(c, n)| c.then_some((*n, 0.0))).collect();
    let mut next: std::collections::VecDeque<usize> = (0..w * h).filter(|i| core[*i]).collect();
    while let Some(i) = next.pop_front() {
        let Some((from, steps)) = reached[i] else { continue };
        for n in beside(i, w, h) {
            let [left, right] = behind[n / w];
            if reached[n].is_none() && n / w <= floor && steps < far && near.px[n] > from - 0.06 && near.px[n] > left.min(right) + 0.08 {
                reached[n] = Some((from, steps + 1.0));
                next.push_back(n);
            }
        }
    }
    let mut kept: Vec<bool> = reached.iter().map(Option::is_some).collect();
    leave_places(&mut kept, &core, &reached, near, far);
    // asked only now, for walls and windows are often larger than the people
    let more = kept.iter().filter(|k| **k).count() - size;
    if more as f32 > size as f32 * 1.1 {
        return who;
    }
    let all = Plane { w, h, px: kept.iter().map(|k| if *k { 1.0 } else { 0.0 }).collect() };
    // slivers along the edge are the model's blur, not a thing
    let things = all.with(&who, |a, p| if a > 0.5 && p < 0.6 { 1.0 } else { 0.0 }).blurred(2.0).map(|v| if v > 0.55 { 1.0 } else { 0.0 });
    things.with(&who, f32::max).along(photo).with(&who, f32::max)
}

/// How much nearer a shape is just inside its edge than just outside. A real thing ends suddenly.
/// In a flat picture, such as a photo of a photo, the model sees soft hills. Gives the usual step
/// and that of the softest fifth: feet on a floor are soft too, but only a small part of the edge.
fn edge_step(thing: &[bool], near: &Plane) -> [f32; 2] {
    let (w, h) = (near.w, near.h);
    let reach = (w.max(h) / 90).max(2);
    let mut steps: Vec<f32> = Vec::new();
    for y in reach..h - reach {
        for x in reach..w - reach {
            let i = y * w + x;
            for (inside, outside, over) in [(i - reach, i + reach, i + 1), (i + reach, i - reach, i - 1), (i - reach * w, i + reach * w, i + w), (i + reach * w, i - reach * w, i - w)] {
                if thing[i] && !thing[over] && thing[inside] && !thing[outside] {
                    steps.push(near.px[inside] - near.px[outside]);
                }
            }
        }
    }
    steps.sort_unstable_by(f32::total_cmp);
    [2, 5].map(|part| steps.get(steps.len() / part).copied().unwrap_or(0.0))
}

/// What stands clearly in front of everything beside it: an animal, a statue, a car.
fn in_front(near: &Plane, photo: &Plane) -> Option<Plane> {
    let (w, h) = (near.w, near.h);
    let behind = behind(near);
    let stands: Vec<bool> = (0..w * h).map(|i| { let ([left, right], k) = (behind[i / w], (i % w) as f32 / w as f32); near.px[i] > left + (right - left) * k + 0.14 }).collect();
    let thing = largest(&stands, w);
    let count = |mut of: Box<dyn Iterator<Item = usize> + '_>| { let (mut all, mut some) = (0, 0); for i in of.by_ref() { all += 1; some += usize::from(thing[i]); } some as f32 / all as f32 };
    let whole = count(Box::new(0..w * h));
    let border = count(Box::new((0..w).chain((0..h).flat_map(|y| [y * w, y * w + w - 1]))));
    if !(0.04..0.75).contains(&whole) || border > 0.16 {
        return None;
    }
    // someone takes a photo of what is in its middle
    let (across, filled) = thing.iter().enumerate().filter(|(_, t)| **t).fold((0, 0), |(across, filled), (i, _)| (across + i % w, filled + 1));
    if (across as f32 / filled as f32 / w as f32 - 0.5).abs() > 0.24 {
        return None;
    }
    let [usual, soft] = edge_step(&thing, near);
    if usual < 0.1 || soft < 0.045 {
        return None;
    }
    let shape = Plane { w, h, px: thing.iter().map(|t| if *t { 1.0 } else { 0.0 }).collect() };
    Some(without_holes(shape.blurred(1.5).map(|v| if v > 0.5 { 1.0 } else { 0.0 }), Some(near)).along(photo))
}

/// Without the crumbs: a finger or a bit of cloth that hangs in the air, far smaller than the rest.
fn without_crumbs(mut shape: Plane) -> Plane {
    let (w, h) = (shape.w, shape.h);
    let all = shape.px.iter().filter(|v| **v > 0.5).count();
    let mut seen = vec![false; w * h];
    for start in 0..w * h {
        if seen[start] || shape.px[start] <= 0.2 {
            continue;
        }
        seen[start] = true;
        let (mut part, mut next) = (Vec::new(), vec![start]);
        while let Some(i) = next.pop() {
            part.push(i);
            for n in beside(i, w, h) {
                if shape.px[n] > 0.2 && !seen[n] {
                    seen[n] = true;
                    next.push(n);
                }
            }
        }
        if part.len() * 40 < all {
            part.into_iter().for_each(|i| shape.px[i] = 0.0);
        }
    }
    shape
}

/// Small gaps inside a person, such as a badge the model took for something else, belong to them.
/// Where the wall can be seen, as between an arm and a stick, it is farther away and stays out.
fn without_holes(mut shape: Plane, near: Option<&Plane>) -> Plane {
    let (w, h) = (shape.w, shape.h);
    let mut seen = vec![false; w * h];
    for start in 0..w * h {
        if seen[start] || shape.px[start] > 0.5 {
            continue;
        }
        let (mut gap, mut next, mut outside) = (Vec::new(), vec![start], false);
        seen[start] = true;
        while let Some(i) = next.pop() {
            gap.push(i);
            let (x, y) = (i % w, i / w);
            outside |= x == 0 || y == 0 || x + 1 == w;
            for (there, n) in [(x > 0, i.wrapping_sub(1)), (x + 1 < w, i + 1), (y > 0, i.wrapping_sub(w)), (y + 1 < h, i + w)] {
                if there && !seen[n] && shape.px[n] <= 0.5 {
                    seen[n] = true;
                    next.push(n);
                }
            }
        }
        // the space under a bent arm is larger than this
        let through = near.is_some_and(|near| {
            let mean = |of: &[usize]| of.iter().map(|i| near.px[*i]).sum::<f32>() / of.len().max(1) as f32;
            let rim: Vec<usize> = gap.iter().flat_map(|i| { let (x, y) = (i % w, i / w); [(x + 6 < w, i + 6), (x >= 6, i.wrapping_sub(6)), (y + 6 < h, i + 6 * w), (y >= 6, i.wrapping_sub(6 * w))] }).filter(|(there, n)| *there && shape.px[*n] > 0.5).map(|(_, n)| n).collect();
            mean(&gap) < mean(&rim) - 0.05
        });
        // without the depth, only what is too small to be a view through
        if !outside && !through && gap.len() * if near.is_some() { 60 } else { 250 } < w * h {
            gap.into_iter().for_each(|i| shape.px[i] = 1.0);
        }
    }
    shape
}

/// The box around what is to be drawn, with a little room: left, top, right, bottom, from 0 to 1.
fn bounds(subject: &Plane) -> [f64; 4] {
    let mut b = [1.0f64, 1.0, 0.0, 0.0];
    for (i, _) in subject.px.iter().enumerate().filter(|(_, v)| **v > 0.4) {
        let (x, y) = ((i % subject.w) as f64 / subject.w as f64, (i / subject.w) as f64 / subject.h as f64);
        b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
    }
    if b[2] - b[0] < 0.05 || b[3] - b[1] < 0.05 { [0.0, 0.0, 1.0, 1.0] } else { [(b[0] - 0.03).max(0.0), (b[1] - 0.03).max(0.0), (b[2] + 0.03).min(1.0), (b[3] + 0.03).min(1.0)] }
}

/// A face between white clothes or before a dark coat keeps eyes, nose and wrinkles: half of its
/// light comes from the face alone. It stays a dark or a light face, only not a black or white spot.
fn own_light(mut light: Plane, face: &Face, photo: &Image, [left, top]: [f64; 2], scale: f64) -> Plane {
    let (cx, cy) = (((face.x - left) * photo.w as f64 * scale) as f32, ((face.y - top) * photo.h as f64 * scale) as f32);
    let (rx, ry) = ((face.width * photo.w as f64 * scale * 0.62) as f32, (face.height * photo.h as f64 * scale * 0.62) as f32);
    if rx < 6.0 || ry < 6.0 {
        return light;
    }
    let w = light.w;
    let inside = |i: usize| ((i % w) as f32 - cx).hypot(((i / w) as f32 - cy) * rx / ry) / rx;
    let mut own: Vec<f32> = (0..light.px.len()).filter(|i| inside(*i) < 0.8).step_by(3).map(|i| light.px[i]).collect();
    if own.len() < 50 {
        return light;
    }
    own.sort_unstable_by(f32::total_cmp);
    let (dark, bright) = (own[own.len() * 4 / 100], own[own.len() * 94 / 100]);
    // as far as there is room: a face that already uses the whole range stays as it is
    let (low, high) = (dark.min(0.12), bright.max(0.86));
    light.px.par_iter_mut().enumerate().for_each(|(i, v)| {
        let much = ((1.25 - inside(i)) / 0.4).clamp(0.0, 1.0) * 0.6;
        if much > 0.0 {
            let lifted = (low + (*v - dark) / (bright - dark).max(0.12) * (high - low)).clamp(0.0, 1.0);
            *v += (lifted - *v) * much;
        }
    });
    light
}

/// How the photo is drawn.
struct Wish<'a> {
    subject: Option<&'a Plane>,
    faces: &'a [Face],
    style: Style,
    light: bool,
    /// The drawing's largest width and height, in pixels.
    room: [f64; 2],
    seed: u64,
}

/// The ink, the shape of what was drawn, and the coloured strokes under the ink if they are wanted.
fn drawing(photo: &Image, wish: &Wish) -> (RgbaImage, Plane, Option<RgbaImage>) {
    let [left, top, right, bottom] = wish.subject.map_or([0.0, 0.0, 1.0, 1.0], bounds);
    let (cw, ch) = ((right - left) * photo.w as f64, (bottom - top) * photo.h as f64);
    let long = cw.max(ch);
    let scale = (wish.room[0] / cw).min(wish.room[1] / ch).clamp(LEAST / long, LONGEST / long);
    let (w, h) = (((cw * scale).round() as usize).max(16), ((ch * scale).round() as usize).max(16));
    let from = |x: usize, y: usize| [(left * photo.w as f64 + (x as f64 + 0.5) / scale) as f32, (top * photo.h as f64 + (y as f64 + 0.5) / scale) as f32];
    // the photo may be far larger: read it softly, or single pixels become spots
    let mut near = photo.clone();
    let mut half = 1.0f32;
    while scale * f64::from(half) < 0.6 && near.w > 64 {
        near = near.downsample2();
        half *= 2.0;
    }
    let grey = Plane { w, h, px: (0..w * h).into_par_iter().map(|i| { let [x, y] = from(i % w, i / w); let p = near.sample_bilinear_clamped(x / half, y / half); let l = 0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2]; if l <= 0.003_130_8 { l * 12.92 } else { 1.055 * l.powf(1.0 / 2.4) - 0.055 } }).collect() };
    // everything in the drawing is measured against its size, and finer when the face is small
    let k = w.max(h) as f32 / 1200.0;
    let face = wish.faces.iter().map(|f| (f.height * photo.h as f64 * scale) as f32).fold(0.0, f32::max);
    let fine = if face > 0.0 { (face / (330.0 * k)).clamp(0.45, 1.0) } else { 0.8 };

    // edges of the photo fade, so that nothing ends as if cut off with scissors
    let edge = |far: f32, size: f32, cut: bool| if cut { let v = (far / (size * 0.2)).clamp(0.0, 1.0); v * v * (3.0 - 2.0 * v) } else { 1.0 };
    // only where the drawing really goes on outside. Feet near the edge are whole, and so is a stick
    // that just reaches it
    let runs_out = |side: usize| wish.subject.is_none_or(|s| {
        let much = |of: &mut dyn Iterator<Item = usize>, all: usize| of.filter(|i| s.px[*i] > 0.5).count() * 8 > all;
        match side {
            0 => much(&mut (0..s.h).map(|y| y * s.w), s.h),
            1 => much(&mut (0..s.w), s.w),
            2 => much(&mut (0..s.h).map(|y| y * s.w + s.w - 1), s.h),
            _ => much(&mut (s.w * (s.h - 1)..s.w * s.h), s.w),
        }
    });
    let cut = [left <= 0.0 && runs_out(0), top <= 0.0 && runs_out(1), right >= 1.0 && runs_out(2), bottom >= 1.0 && runs_out(3)];
    let silhouette = Plane {
        w,
        h,
        px: (0..w * h)
            .into_par_iter()
            .map(|i| {
                let (x, y) = (i % w, i / w);
                let inside = wish.subject.map_or(1.0, |s| {
                    let [px, py] = from(x, y);
                    let (px, py) = ((px / photo.w as f32 * s.w as f32 - 0.5).clamp(0.0, s.w as f32 - 1.001), (py / photo.h as f32 * s.h as f32 - 0.5).clamp(0.0, s.h as f32 - 1.001));
                    let (c, r) = (px as usize, py as usize);
                    let (u, v) = (px.fract(), py.fract());
                    let at = |c: usize, r: usize| s.px[r.min(s.h - 1) * s.w + c.min(s.w - 1)];
                    (at(c, r) * (1.0 - u) + at(c + 1, r) * u) * (1.0 - v) + (at(c, r + 1) * (1.0 - u) + at(c + 1, r + 1) * u) * v
                });
                // a little inside, or the colour of the wall comes along
                if wish.subject.is_some() { ((inside - 0.5) / 0.4).clamp(0.0, 1.0) } else { inside }
            })
            .collect(),
    };
    let fades = Plane { w, h, px: (0..w * h).into_par_iter().map(|i| {
        let (fx, fy, fw, fh) = ((i % w) as f32, (i / w) as f32, w as f32, h as f32);
        edge(fx, fw, cut[0]) * edge(fy, fh * 0.7, cut[1]) * edge(fw - fx, fw, cut[2]) * edge(fh - fy, fh, cut[3])
    }).collect() };
    let subject = silhouette.with(&fades, |a, b| a * b);

    let soft = grey.blurred((1.3 * k * fine).max(0.5));
    let (dark, bright) = (soft.part(&subject, 0.02), soft.part(&subject, 0.98));
    let light = soft.map(|v| ((v - dark) / ((bright - dark).max(0.08) * 1.1)).clamp(0.0, 1.0));
    // small dark things, eyes above all, must be darker than what is around them
    let light = light.with(&light.blurred(11.0 * k * fine), |v, a| (v + 0.35 * (v - a)).clamp(0.0, 1.0));
    // a place has bright and dark corners, and each needs its own detail. A person needs it
    // less, or white clothes and dark hair come too close
    let local = if wish.faces.is_empty() { 0.5 } else { 0.3 };
    let light = light.with(&light.blurred(60.0 * k), |v, a| (v + local * (0.55 - a)).clamp(0.0, 1.0));
    let light = wish.faces.iter().take(6).fold(light, |light, f| own_light(light, f, photo, [left, top], scale));
    let way = direction(&light, k * fine);
    // a line is where it is darker than around it. Chalk draws the light side
    let around = light.blurred((2.0 * k * fine).max(0.8));
    let wider = light.blurred((3.3 * k * fine).max(1.3));
    let sign = if wish.light { -1.0 } else { 1.0 };
    let lines = wider.with(&around, |a, b| ((a - b) * sign * 42.0 - 0.24).clamp(0.0, 1.0)).blurred(0.7).with(&subject, |a, b| a * b);
    // a spot stands alone, a line goes on: skin has many spots that nobody would draw
    let lines = lines.with(&lines.blurred((5.0 * k * fine).max(1.5)), |l, near| l * ((near - 0.07) / 0.13).clamp(0.0, 1.0));
    // a line that matters lies where the form changes, not only the pattern on it
    let form = { let (a, b) = light.blurred((5.0 * k * fine).max(1.5)).slopes(); a.with(&b, f32::hypot) };
    let usual = form.part(&subject, 0.88).max(1e-5);
    let shaped = lines.with(&form, |l, f| l * (f / usual).clamp(0.12, 1.0));
    let goes_on = long_lines(&shaped, &way, (15.0 * k * fine).round().max(4.0) as usize).map(|v| ((v - 0.12) / 0.3).clamp(0.0, 1.0));
    // letters and eyes are small but strong, and stay as they are. A weak mark stays if it goes on
    let strong = wider.with(&around, |a, b| (((a - b) * sign - 0.045) / 0.045).clamp(0.0, 1.0));
    let lines = lines.with(&goes_on.with(&strong, f32::max), |l, much| l * much);
    // white clothes on white paper end somewhere too
    let rim = { let s = silhouette.blurred((1.3 * k).max(0.8)); s.map(|v| 4.0 * v * (1.0 - v)) };
    let lines = lines.with(&rim, |l, r| l.max(((r - 0.25) / 0.6).clamp(0.0, 1.0) * if wish.subject.is_some() { 0.42 } else { 0.0 })).with(&fades, |a, b| a * b);
    let tone = light.with(&subject, |v, s| { let much = if wish.light { v } else { 1.0 - v }; ((much * 1.06 - 0.13).clamp(0.0, 1.0)).powf(1.2) * 0.86 * s });

    let mut hand = Hand(wish.seed);
    let mut sheet = Sheet::new(w, h, &mut hand);
    let rows = |part: &Plane| { let inked: Vec<usize> = (0..h).filter(|y| part.px[y * w..(y + 1) * w].iter().any(|v| *v > 0.2)).collect(); [inked.first().map_or(0.0, |v| *v as f32), inked.last().map_or(h as f32, |v| *v as f32)] };
    let span = rows(&subject);
    let mut go = |want: &Plane, strokes: f32, rounds: usize, length: f32, press: f32, time: [f32; 2]| {
        sheet.draw(&Pass { want, strokes: strokes / fine, rounds, length: length * fine, press, time }, &way, span, k, &mut hand);
        if time[0] == 0.0 {
            sheet.lines = sheet.ink.px.clone();
        }
    };
    if wish.style == Style::Ink {
        let strong = lines.map(|v| (v * 1.15).min(0.94));
        go(&strong.map(|v| v * 0.8), 2400.0, 12, 30.0, 0.7, [0.0, LINES]);
        go(&strong, 3000.0, 12, 16.0, 0.5, [LINES, 1.0]);
    } else {
        let whole = lines.with(&tone, |l, t| match (wish.style, wish.light) {
            // the colours do the shading, the dark pencil only the depth
            (Style::Color, _) => (l * 0.7 + t * t * 0.26).min(0.95),
            (_, true) => (l * 0.25 + t * 0.9).max(t).min(0.97),
            _ => (l * 0.62 + t * 0.55).max(t).min(0.97),
        });
        go(&lines.map(|v| v * 0.8), 1800.0, 6, 26.0, 0.55, [0.0, LINES]);
        go(&whole.map(|v| v * 0.6), 2600.0, 6, 56.0, 0.36, [LINES, 0.7]);
        // not more: between the strokes of a pencil there is paper
        go(&whole, 3400.0, 8, 34.0, 0.36, [0.64, 0.92]);
        go(&whole, 3800.0, 6, 18.0, 0.42, [0.86, 1.0]);
    }
    let colors = (wish.style == Style::Color).then(|| {
        let rgb = [0, 1, 2].map(|c| Plane { w, h, px: (0..w * h).into_par_iter().map(|i| { let [x, y] = from(i % w, i / w); let v = near.sample_bilinear_clamped(x / half, y / half)[c].max(0.0); if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 } }).collect() }.blurred((2.2 * k * fine).max(0.7)));
        // a little clearer than the photo, and paper where it is white. Dark skin must stay as dark as it
        // is, so what is darker gets more pencil, not a brighter one
        let pencil = |i: usize| {
            let c = [0, 1, 2].map(|n| rgb[n].px[i]);
            let grey = 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2];
            let strength = c.iter().fold(0.0f32, |m, v| m.max(*v)) - c.iter().fold(1.0f32, |m, v| m.min(*v));
            (c.map(|v| (grey + (v - grey) * 1.08).clamp(0.0, 1.0)), strength, grey)
        };
        let want = Plane { w, h, px: (0..w * h).into_par_iter().map(|i| { let (_, strength, grey) = pencil(i); (0.16 + strength * 0.9 + (1.0 - grey) * 0.95).min(0.93) * if grey > 0.93 && strength < 0.06 { 0.2 } else { 1.0 } * subject.px[i] }).collect() };
        let mut under = Sheet::new(w, h, &mut hand);
        for (strokes, rounds, length, press) in [(2600.0, 9, 60.0, 0.42), (3200.0, 9, 30.0, 0.45)] {
            under.draw(&Pass { want: &want, strokes: strokes / fine, rounds, length: length * fine, press, time: [0.0, 1.0] }, &way, span, k, &mut hand);
        }
        RgbaImage::from_fn(w as u32, h as u32, |x, y| { let i = y as usize * w + x as usize; let [r, g, b] = pencil(i).0.map(|v| (v * 255.0).round() as u8); // as with the dark pencil: mixed as light, thin strokes would let too much white through
            // under the strokes, the pencil is pressed flat into the paper where it is dark
            let base = want.px[i].powi(2) * 0.66;
            let solid = 1.0 - (1.0 - under.ink.px[i].clamp(0.0, 1.0)).powf(2.2) * (1.0 - base);
            Rgba([r, g, b, (solid * 255.0) as u8]) })
    });
    (sheet.picture(wish.light), subject, colors)
}

fn byte_color(css: &str) -> [u8; 3] {
    [1, 3, 5].map(|i| css.get(i..i + 2).and_then(|v| u8::from_str_radix(v, 16).ok()).unwrap_or(0))
}

/// Whether a colour is nearer to white than to black, for the eye.
fn is_light(css: &str) -> bool {
    let [r, g, b] = byte_color(css).map(f64::from);
    0.299 * r + 0.587 * g + 0.114 * b > 140.0
}

impl SketchPhoto {
    fn ink(&self) -> Step<String> {
        let dark = String::from("#26262b");
        color(self.color.as_ref().or(Some(&dark)))
    }

    /// Everything that can be wrong, before the long work.
    fn check(&self, s: &Session) -> Step<[f64; 2]> {
        let ink = self.ink()?;
        if let Some(paper) = &self.paper {
            let paper = color(Some(paper))?;
            if is_light(&paper) == is_light(&ink) {
                return Err(refuse("The pencil can't be seen on this paper. Make one light and the other dark"));
            }
        }
        if !(0.0..=60.0).contains(&self.draw.unwrap_or(0.0)) {
            return Err(refuse("Drawing takes 0 to 60 seconds"));
        }
        if !(0.0..=36_000.0).contains(&self.when.start) || !(0.3..=3_600.0).contains(&self.when.seconds) {
            return Err(refuse("Give a start of 0 or more and 0.3 to 3600 seconds"));
        }
        Ok(Stage::of(s)?.pixels(self.area())?.1)
    }

    fn area(&self) -> Area {
        self.area.unwrap_or(Area { x: 0.05, y: 0.05, width: 0.9, height: 0.9 })
    }

    /// Put the finished drawing on the timeline.
    pub fn add(&self, s: &mut Session) -> Step<Value> {
        self.check(s)?;
        let (centre, room) = Stage::of(s)?.pixels(self.area())?;
        let scale = (room[0] / self.made.size[0]).min(room[1] / self.made.size[1]) * 100.0;
        let (start, seconds) = (self.when.start, self.when.seconds);
        let draw = self.draw.unwrap_or(4.0).min(seconds * 0.6);
        let put = |s: &mut Session, item: u64| -> Step<u64> {
            let track = above(s, start, seconds)?;
            let clip = lay(s, &json!(item), &track, start, seconds)?;
            s.execute("clip.fillFrame", json!({"clips": [clip]}))?;
            set(s, clip, "motion", &[("scale", json!(scale)), ("position", json!(centre))])?;
            // it leaves softly, as other graphics do
            let fade = 0.2f64.min(seconds / 4.0);
            for (after, seen) in [(seconds - fade - 0.05, 100.0), (seconds - 0.05, 0.0)] {
                keyframe(s, clip, "opacity", "opacity", start + after, json!(seen), "linear")?;
            }
            Ok(clip)
        };
        let paper = self.made.paper.map(|item| put(s, item)).transpose()?;
        let colors = self.made.colors.map(|item| put(s, item)).transpose()?;
        if let Some(colors) = colors
            && draw > 0.0
        {
            // from the top down, once the lines are there
            s.execute("effects.apply", json!({"clips": [colors], "effect": "linear_wipe_legacy"}))?;
            set(s, colors, "linear_wipe_legacy", &[("angle", json!(0.0)), ("feather", json!(self.made.size[1] * 0.3))])?;
            for (after, left) in [(0.0, 100.0), (draw * f64::from(LINES) * 0.8, 100.0), (draw, 0.0)] {
                keyframe(s, colors, "linear_wipe_legacy", "completion", start + after, json!(left), "linear")?;
            }
        }
        let ink = put(s, self.made.ink)?;
        s.execute("effects.apply", json!({"clips": [ink], "effect": "pencil_drawing"}))?;
        let [r, g, b] = byte_color(&self.ink()?).map(|v| f64::from(v) / 255.0);
        set(s, ink, "pencil_drawing", &[("color", json!([r, g, b, 1.0]))])?;
        if draw > 0.0 {
            for (after, done) in [(0.0, 0.0), (draw, 100.0)] {
                keyframe(s, ink, "pencil_drawing", "done", start + after, json!(done), "linear")?;
            }
            if let Some(paper) = paper {
                for (after, seen) in [(0.0, 0.0), (draw * 0.5, 100.0)] {
                    keyframe(s, paper, "opacity", "opacity", start + after, json!(seen), "linear")?;
                }
            }
        }
        let parts: Vec<u64> = paper.into_iter().chain(colors).chain([ink]).collect();
        let clip = match parts.len() {
            1 => json!(ink),
            _ => {
                s.execute("timeline.select", json!({"clips": parts}))?;
                let before: Vec<u64> = clips(s, "video")?.iter().map(|c| c.id).collect();
                s.execute("clip.nest", json!({"name": "Pencil drawing"}))?;
                let group = clips(s, "video")?.into_iter().find(|c| !before.contains(&c.id)).ok_or_else(|| refuse("The parts of the drawing could not be grouped"))?;
                json!(group.id)
            }
        };
        Ok(json!({"clip": clip, "drawnAt": ((start + draw) * 100.0).round() / 100.0, "background": self.made.background}))
    }
}

impl Engine {
    /// Draw the photo and add the drawing to the images, or find it there from before.
    pub async fn draw_photo(self: &Arc<Self>, wanted: &SketchPhoto, version: &mut Option<String>) -> Result<Made> {
        let asked = wanted.clone();
        let (room, name, known) = self
            .with(move |s| {
                let room = asked.check(s)?;
                let name = s.project.item(ItemId(asked.item)).map(|i| i.name.clone()).ok_or_else(|| AppError::bad("There is no such material"))?;
                let known: Vec<(u64, String)> = materials::items_of(s, Kind::Image).into_iter().filter_map(|i| Some((i, s.project.item(ItemId(i))?.name.clone()))).collect();
                Ok((room, name, known))
            })
            .await?;
        if !self.can_see(wanted.item) {
            return Err(AppError::bad("This file has no picture to draw"));
        }
        let ink = wanted.ink()?;
        let recipe = format!("24 {} {:.2} {:?} {} {} {:.0} {:.0}", wanted.item, wanted.second, wanted.style, is_light(&ink), wanted.keep_background, room[0], room[1]);
        let seed = Sha256::digest(&recipe);
        let mark: String = seed.iter().take(4).map(|b| format!("{b:02x}")).collect();
        let seed = seed.iter().take(8).fold(0u64, |all, b| all << 8 | u64::from(*b));
        let stem = name.rsplit_once('.').map_or(name.as_str(), |(stem, _)| stem).chars().take(60).collect::<String>();
        let ink_name = format!("{stem}, sketch {mark}.png");
        let paper_name = wanted.paper.as_ref().map(|c| format!("{stem}, paper {mark} {}.png", c.trim_start_matches('#')));
        let find = |name: &str| known.iter().find(|(_, n)| n == name).map(|(i, _)| *i);

        let _turn = seeing::turn().await;
        let asked = wanted.clone();
        let (drawn, shape, colored, background) = self
            .apart(move |engine| {
                let working = engine.working("Drawing the photo", false);
                working.at(0.1);
                let (project, provider) = engine.snapshot();
                let (w, h) = project.source_size(ItemId(asked.item)).ok_or_else(|| AppError::bad("This file has no picture to draw"))?;
                let smaller = (2400.0 / w.max(h).max(1) as f32).min(1.0);
                let photo = render::render_item(&project, ItemId(asked.item), Tick(ticks(asked.second.max(0.0))), smaller, &provider).ok_or_else(|| AppError::bad("There is no picture at this second"))?;
                let faces = seeing::faces(&photo)?;
                let (subject, background) = if asked.keep_background {
                    (None, "kept")
                } else {
                    let (w, h) = { let k = 640.0 / photo.w.max(photo.h) as f32; (((photo.w as f32 * k) as usize).max(16), ((photo.h as f32 * k) as usize).max(16)) };
                    let bytes = photo.over_black_rgba8();
                    let grey = Plane { w: photo.w, h: photo.h, px: bytes.chunks_exact(4).map(|p| (0.3 * f32::from(p[0]) + 0.59 * f32::from(p[1]) + 0.11 * f32::from(p[2])) / 255.0).collect() }.sized(w, h);
                    let near = engine.nearness_in(&photo)?.map(|(nw, nh, px)| Plane { w: nw, h: nh, px }.sized(w, h));
                    // seen from behind, a person has no face, but fills more of the picture
                    let person = engine.person_in(&photo, &faces)?.filter(|(_, _, px)| !faces.is_empty() || (px.iter().sum::<f32>() > px.len() as f32 * 0.12));
                    let person = person.map(|(w, h, px)| { let alone = Plane { w, h, px }; without_crumbs(without_holes(near.as_ref().map_or_else(|| alone.sized(w, h), |near| with_held(&alone, near, &grey)), near.as_ref())) });
                    // a close table has no face, whatever the model takes it for
                    let person = person.filter(|p| !faces.is_empty() || sides(&p.px, p.w, p.h) < 3);
                    match (person, near) {
                        (Some(person), near) => (Some(person), if near.is_some() { "the person was cut out, with what they hold" } else { "the person was cut out" }),
                        (None, near) => match (before_plain(&photo), near) {
                            (Some(thing), _) => (Some(thing), "the plain background was left out"),
                            (None, Some(near)) => in_front(&near, &grey).map_or((None, "kept, because nothing could be cut out cleanly"), |thing| (Some(thing), "what stands in front was cut out")),
                            (None, None) => (None, "kept, because nothing could be cut out cleanly"),
                        },
                    }
                };
                working.at(0.3);
                let (ink, shape, colored) = drawing(&photo, &Wish { subject: subject.as_ref(), faces: &faces, style: asked.style, light: is_light(&ink), room, seed });
                Ok((ink, shape, colored, background))
            })
            .await?;
        let size = [f64::from(drawn.width()), f64::from(drawn.height())];
        let was = self.notes().await?.sources.remove(&wanted.item).unwrap_or_default();
        let origin = if was.origin.is_empty() { name } else { was.origin };
        let source = Source { origin: format!("a pencil drawing of {origin}"), licence: was.licence, made_with_ai: was.made_with_ai };
        let ink = match find(&ink_name) {
            Some(item) => item,
            None => self.keep_drawing(drawn, &ink_name, source.clone(), version).await?,
        };
        let color_name = format!("{stem}, colours {mark}.png");
        let colors = match colored {
            None => None,
            Some(picture) => Some(match find(&color_name) {
                Some(item) => item,
                None => self.keep_drawing(picture, &color_name, source.clone(), version).await?,
            }),
        };
        let paper = match (&wanted.paper, paper_name) {
            (Some(color), Some(name)) => Some(match find(&name) {
                Some(item) => item,
                None => {
                    let [r, g, b] = byte_color(color);
                    let sheet = RgbaImage::from_fn(shape.w as u32, shape.h as u32, |x, y| Rgba([r, g, b, (shape.px[y as usize * shape.w + x as usize] * 255.0) as u8]));
                    self.keep_drawing(sheet, &name, source, version).await?
                }
            }),
            _ => None,
        };
        Ok(Made { ink, paper, colors, size, background })
    }

    async fn keep_drawing(self: &Arc<Self>, picture: RgbaImage, name: &str, source: Source, version: &mut Option<String>) -> Result<u64> {
        let path: PathBuf = self.material_path(Kind::Image, name)?;
        let to = path.clone();
        self.apart(move |_| Ok(crate::assets::save(&picture, &to)?)).await?;
        self.add_made(path, Kind::Image, source, version).await
    }
}

#[cfg(test)]
mod tests {
    use filmcraft_engine::render::RenderOptions;

    use super::*;
    use crate::recipes::{Recipe, run};

    fn photo(w: usize, h: usize, light: impl Fn(f32, f32) -> f32) -> Image {
        let mut image = Image::new(w, h);
        for (i, p) in image.px.chunks_exact_mut(4).enumerate() {
            let v = light((i % w) as f32 / w as f32, (i / w) as f32 / h as f32).powf(2.2);
            p.copy_from_slice(&[v, v, v, 1.0]);
        }
        image
    }

    fn wish(subject: Option<&Plane>, light: bool) -> Wish<'_> {
        Wish { subject, faces: &[], style: Style::Pencil, light, room: [300.0, 300.0], seed: 5 }
    }

    /// How solid the drawing is around a place, from 0 to 1.
    fn ink(drawn: &RgbaImage, x: f32, y: f32) -> f32 {
        let (w, h) = (drawn.width() as f32, drawn.height() as f32);
        let all: Vec<f32> = (0..3600u32).map(|i| f32::from(drawn.get_pixel(((x * w) as u32 + i % 60).saturating_sub(30).min(w as u32 - 1), ((y * h) as u32 + i / 60).saturating_sub(30).min(h as u32 - 1))[3]) / 255.0).collect();
        all.iter().sum::<f32>() / all.len() as f32
    }

    /// A dark ball in front of a bright wall.
    fn ball(x: f32, y: f32) -> f32 {
        let far = (x - 0.5).hypot(y - 0.5);
        if far < 0.3 { 0.15 + far } else { 0.9 }
    }

    #[test]
    fn every_part_of_an_even_grey_gets_as_many_strokes() {
        // black and white at the lower edge, so that grey stays grey
        let even = photo(200, 200, |x, y| if y > 0.97 { if x < 0.5 { 0.0 } else { 1.0 } } else { 0.5 });
        let (drawn, ..) = drawing(&even, &wish(None, false));
        let parts: Vec<f32> = [0.25, 0.5, 0.75].into_iter().flat_map(|y| [0.25, 0.5, 0.75].map(|x| (x, y))).map(|(x, y)| ink(&drawn, x, y)).collect();
        let (least, most) = parts.iter().fold((1.0f32, 0.0f32), |(a, b), v| (a.min(*v), b.max(*v)));
        assert!(least > 0.2 && most - least < 0.12, "{parts:?}");
    }

    #[test]
    fn dark_places_get_ink_and_chalk_draws_the_light_ones() {
        let slope = photo(200, 200, |x, _| x);
        let (pencil, ..) = drawing(&slope, &wish(None, false));
        let (chalk, ..) = drawing(&slope, &wish(None, true));
        assert!(ink(&pencil, 0.25, 0.5) > ink(&pencil, 0.75, 0.5) + 0.2);
        assert!(ink(&chalk, 0.75, 0.5) > ink(&chalk, 0.25, 0.5) + 0.2);
        assert_eq!(pencil, drawing(&slope, &wish(None, false)).0, "the same photo gives the same drawing");
    }

    #[test]
    fn colored_pencils_take_the_colors_of_the_photo() {
        let mut flag = photo(200, 200, |_, _| 0.6);
        for (i, p) in flag.px.chunks_exact_mut(4).enumerate() {
            p.copy_from_slice(if i % 200 < 100 { &[0.6, 0.05, 0.04, 1.0] } else { &[0.04, 0.1, 0.6, 1.0] });
        }
        assert!(drawing(&flag, &wish(None, false)).2.is_none(), "a plain pencil has none");
        let colors = drawing(&flag, &Wish { style: Style::Color, ..wish(None, false) }).2.unwrap();
        let (left, right) = (colors.get_pixel(colors.width() * 3 / 10, colors.height() / 2), colors.get_pixel(colors.width() * 7 / 10, colors.height() / 2));
        assert!(left[0] > left[2] + 80 && right[2] > right[0] + 80, "{left:?} {right:?}");
        assert!(ink(&colors, 0.3, 0.5) > 0.4 && ink(&colors, 0.7, 0.5) > 0.4);
        // brown skin on white paper is about as dark as in the photo
        let mut skin = photo(200, 200, |x, _| if x < 0.1 { 1.0 } else { 0.0 });
        skin.px.chunks_exact_mut(4).enumerate().filter(|(i, _)| i % 200 >= 30).for_each(|(_, p)| p.copy_from_slice(&[0.17, 0.08, 0.045, 1.0]));
        let colors = drawing(&skin, &Wish { style: Style::Color, ..wish(None, false) }).2.unwrap();
        let (mut seen, mut count) = (0.0, 0.0);
        for y in 0..80 {
            for x in 0..80 {
                let p = colors.get_pixel(colors.width() / 2 + x, colors.height() / 2 + y);
                let there = f32::from(p[3]) / 255.0;
                let light = |v: f32| v.powf(2.2);
                seen += (light(f32::from(p[0]) / 255.0) * there + (1.0 - there)).powf(1.0 / 2.2);
                count += 1.0;
            }
        }
        let (seen, real) = (seen / count, 0.17f32.powf(1.0 / 2.2));
        assert!((seen - real).abs() < 0.09, "{seen} instead of {real}");
    }

    #[test]
    fn a_plain_wall_is_left_out_and_a_place_is_kept() {
        let found = before_plain(&photo(300, 200, ball)).unwrap();
        let at = |x: f32, y: f32| found.px[(y * found.h as f32) as usize * found.w + (x * found.w as f32) as usize];
        assert!(at(0.5, 0.5) > 0.9 && at(0.08, 0.1) < 0.1 && at(0.92, 0.9) < 0.1);
        assert!(before_plain(&photo(300, 200, |x, y| if ((x * 7.0) as i32 + (y * 5.0) as i32) % 2 == 0 { 0.1 } else { 0.9 })).is_none());
        // a tower that runs out at the top and at both sides
        assert!(before_plain(&photo(300, 200, |x, y| if y > 0.4 || (0.3..0.6).contains(&x) { 0.2 } else { 0.9 })).is_none());
    }

    #[test]
    fn small_gaps_in_a_person_are_closed_and_a_view_through_stays() {
        let far = |i: usize| ((i % 200) as f32 / 200.0 - 0.5).hypot((i / 200) as f32 / 200.0 - 0.5);
        let ring = |gap: f32| Plane { w: 200, h: 200, px: (0..40_000).map(|i| if (gap..0.4).contains(&far(i)) { 1.0 } else { 0.0 }).collect() };
        let depth = |inside: f32| Plane { w: 200, h: 200, px: (0..40_000).map(|i| if far(i) < 0.05 { inside } else if far(i) < 0.4 { 0.8 } else { 0.2 }).collect() };
        let middle = 100 * 200 + 100;
        let badge = without_holes(ring(0.05), Some(&depth(0.8)));
        assert_eq!((badge.px[middle], badge.px[0]), (1.0, 0.0));
        assert_eq!(without_holes(ring(0.05), Some(&depth(0.3))).px[middle], 0.0, "the wall between an arm and a stick");
        assert_eq!((without_holes(ring(0.03), None).px[middle], without_holes(ring(0.05), None).px[middle]), (1.0, 0.0));
        assert_eq!(without_holes(ring(0.2), None).px[middle], 0.0, "a large opening is one");
    }

    #[test]
    fn only_what_goes_on_outside_the_photo_fades() {
        // a figure that stands just above the lower edge, and one that goes on below it
        let dark = photo(200, 200, |_, _| 0.2);
        let figure = |down: f32| Plane { w: 100, h: 100, px: (0..10_000).map(|i| if (30..70).contains(&(i % 100)) && (i / 100) as f32 > 20.0 && ((i / 100) as f32) < down { 1.0 } else { 0.0 }).collect() };
        let feet = |down: f32| { let shape = drawing(&dark, &wish(Some(&figure(down)), false)).1; let row = shape.h * 94 / 100; shape.px[row * shape.w + shape.w / 2] };
        assert!(feet(98.0) > 0.95, "feet near the edge are whole");
        assert!(feet(100.0) < 0.5, "legs that go on below fade");
    }

    /// A floor that comes nearer downwards, with something in front of it.
    fn depth(thing: impl Fn(f32, f32) -> Option<f32>) -> Plane {
        Plane { w: 160, h: 120, px: (0..160 * 120).map(|i| { let (x, y) = ((i % 160) as f32 / 160.0, (i / 160) as f32 / 120.0); thing(x, y).unwrap_or(y * 0.6) }).collect() }
    }

    fn flat() -> Plane {
        Plane { w: 160, h: 120, px: vec![0.5; 160 * 120] }
    }

    fn at(p: &Plane, x: f32, y: f32) -> f32 {
        p.px[(y * p.h as f32) as usize * p.w + (x * p.w as f32) as usize]
    }

    #[test]
    fn a_person_keeps_what_they_hold_but_not_the_wall_or_the_floor() {
        let body = |x: f32, y: f32| (0.35..0.6).contains(&x) && y > 0.1;
        let helmet = |x: f32, y: f32| (x - 0.65).hypot(y - 0.6) < 0.14;
        let near = depth(|x, y| if helmet(x, y) { Some(0.95) } else if body(x, y) { Some(0.8) } else if x < 0.3 && y < 0.5 { Some(0.55) } else { None });
        let person = Plane { w: 160, h: 120, px: (0..160 * 120).map(|i| if body((i % 160) as f32 / 160.0, (i / 160) as f32 / 120.0) && !helmet((i % 160) as f32 / 160.0, (i / 160) as f32 / 120.0) { 1.0 } else { 0.0 }).collect() };
        // the filter needs an edge in the photo to follow
        let all = with_held(&person, &near, &near);
        assert!(at(&all, 0.45, 0.3) > 0.9 && at(&all, 0.7, 0.6) > 0.7, "the helmet belongs to the person");
        // the same person whole, on a carpet that is nearer than they are
        let whole = Plane { w: 160, h: 120, px: person.px.iter().enumerate().map(|(i, v)| if i / 160 < 108 { *v } else { 0.0 }).collect() };
        let carpet = Plane { w: 160, h: 120, px: near.px.iter().enumerate().map(|(i, v)| if i / 160 >= 110 && i % 160 < 120 { 0.95 } else if i / 160 >= 108 { 0.55 } else { *v }).collect() };
        assert!(at(&with_held(&whole, &carpet, &carpet), 0.4, 0.97) < 0.3, "a carpet is not held");
        assert!(at(&all, 0.15, 0.3) < 0.1 && at(&all, 0.1, 0.95) < 0.1 && at(&all, 0.95, 0.95) < 0.1, "a flag behind and the floor don't");
    }

    #[test]
    fn a_newspaper_is_held_and_a_wall_beside_is_not() {
        let body = |x: f32, y: f32| (0.4..0.6).contains(&x) && (0.1..0.9).contains(&y);
        let paper = |x: f32, y: f32| (0.25..0.4).contains(&x) && (0.4..0.6).contains(&y);
        // as near as the person, and going on to the edge of the photo
        let wall = |x: f32, y: f32| x >= 0.6 && (0.5..0.9).contains(&y);
        let near = depth(|x, y| if body(x, y) || paper(x, y) || wall(x, y) { Some(0.85) } else { Some(0.1) });
        let person = Plane { w: 160, h: 120, px: (0..160 * 120).map(|i| if body((i % 160) as f32 / 160.0, (i / 160) as f32 / 120.0) { 1.0 } else { 0.0 }).collect() };
        let all = with_held(&person, &near, &near);
        assert!(at(&all, 0.3, 0.5) > 0.8, "the newspaper stays");
        assert!(at(&all, 0.8, 0.7) < 0.2 && at(&all, 0.97, 0.7) < 0.2, "the wall goes");
        // a pole as far as the edge of the photo, and a place in the middle that the model missed
        let pole = |x: f32, y: f32| x >= 0.6 && (0.48..0.52).contains(&y);
        let missed = |x: f32, y: f32| (0.45..0.6).contains(&x) && (0.6..0.75).contains(&y);
        let near = depth(|x, y| if body(x, y) || pole(x, y) { Some(0.85) } else { Some(0.1) });
        let mut person = person;
        person.px.iter_mut().enumerate().filter(|(i, _)| missed((i % 160) as f32 / 160.0, (i / 160) as f32 / 120.0)).for_each(|(_, v)| *v = 0.0);
        let all = with_held(&person, &near, &near);
        assert!(at(&all, 0.8, 0.5) > 0.5, "a pole is held");
        assert!(at(&all, 0.52, 0.67) > 0.8, "what is enclosed belongs to them");
    }

    #[test]
    fn someone_in_a_window_is_not_joined_with_its_frame() {
        // the wall and the open window are nearer than the person, the room behind is far
        let opening = |x: f32, y: f32| (0.45..0.85).contains(&x) && (0.15..0.8).contains(&y);
        let body = |x: f32, y: f32| (0.55..0.75).contains(&x) && (0.25..0.8).contains(&y);
        let near = depth(|x, y| Some(if body(x, y) { 0.55 } else if opening(x, y) { 0.2 } else if x < 0.45 { 0.8 } else { 0.72 }));
        let person = Plane { w: 160, h: 120, px: (0..160 * 120).map(|i| if body((i % 160) as f32 / 160.0, (i / 160) as f32 / 120.0) { 1.0 } else { 0.0 }).collect() };
        let all = with_held(&person, &near, &near);
        assert!(at(&all, 0.65, 0.5) > 0.8);
        assert!(at(&all, 0.3, 0.5) < 0.2 && at(&all, 0.5, 0.4) < 0.2 && at(&all, 0.95, 0.5) < 0.2 && at(&all, 0.65, 0.95) < 0.2);
    }

    #[test]
    fn crumbs_go_and_two_people_stay() {
        let shape = Plane { w: 200, h: 100, px: (0..20_000).map(|i| { let (x, y) = (i % 200, i / 200); if (20..60).contains(&x) && y > 20 || (120..150).contains(&x) && y > 40 || (90..95).contains(&x) && (50..56).contains(&y) { 1.0 } else { 0.0 } }).collect() };
        let clean = without_crumbs(shape);
        assert_eq!((clean.px[50 * 200 + 40], clean.px[60 * 200 + 130], clean.px[52 * 200 + 92]), (1.0, 1.0, 0.0));
    }

    #[test]
    fn letters_stay_sharp_and_weak_specks_go() {
        // strong small marks on the left, weak ones on the right, on bright paper
        let mark = |x: f32, y: f32| (x * 500.0) as i32 % 16 < 2 && (y * 500.0) as i32 % 16 < 2;
        let sheet = photo(500, 500, |x, y| if y > 0.95 { x } else if mark(x, y) { if x < 0.5 { 0.15 } else { 0.76 } } else { 0.8 });
        let (drawn, ..) = drawing(&sheet, &Wish { style: Style::Ink, ..wish(None, false) });
        let (w, h) = (drawn.width(), drawn.height());
        // all the ink, for a single stroke is always dark
        let ink = |from: u32, to: u32| (h * 3 / 10..h * 6 / 10).flat_map(|y| (from..to).map(move |x| (x, y))).map(|(x, y)| u64::from(drawn.get_pixel(x, y)[3])).sum::<u64>();
        let (strong, weak) = (ink(w * 25 / 100, w * 45 / 100), ink(w * 55 / 100, w * 75 / 100));
        assert!(strong > 100_000 && weak * 2 < strong, "{strong} {weak}");
    }

    #[test]
    fn a_long_line_stays_and_a_pattern_of_dashes_fades() {
        let lines = Plane { w: 200, h: 100, px: (0..20_000).map(|i| { let (x, y) = (i % 200, i / 200); if y == 30 || (y == 70 && x % 12 < 3) { 1.0 } else { 0.0 } }).collect() };
        let long = long_lines(&lines, &vec![0.0; 20_000], 15);
        assert!(long.px[30 * 200 + 100] > 0.95 && long.px[70 * 200 + 100] < 0.35);
    }

    #[test]
    fn a_dark_face_between_white_clothes_keeps_its_features() {
        let image = photo(300, 300, |_, _| 0.5);
        let face = Face { x: 0.5, y: 0.5, width: 0.3, height: 0.4, sure: 1.0 };
        // skin at 0.15 with eyes at 0.05 and light on the nose at 0.25, white around it
        let light = Plane { w: 300, h: 300, px: (0..90_000).map(|i| { let (x, y) = ((i % 300) as f32 / 300.0, (i / 300) as f32 / 300.0); if (x - 0.5).hypot((y - 0.5) * 0.75) > 0.17 { 0.95 } else if (y - 0.45).abs() < 0.02 { 0.05 } else if (x - 0.5).abs() < 0.02 { 0.25 } else { 0.15 } }).collect() };
        let own = own_light(light, &face, &image, [0.0, 0.0], 1.0);
        let at = |x: usize, y: usize| own.px[y * 300 + x];
        assert!(at(150, 170) - at(130, 135) > 0.35, "eyes and nose stand apart");
        assert!(at(130, 170) < 0.6, "and it is still a dark face");
        assert_eq!(at(10, 10), 0.95, "the clothes stay white");
    }

    #[test]
    fn a_thing_in_front_is_found_only_when_it_is_what_the_photo_shows() {
        let ball = |cx: f32| depth(move |x, y| ((x - cx).hypot(y - 0.55) < 0.22).then_some(0.9));
        let found = in_front(&ball(0.5), &ball(0.5)).unwrap();
        assert!(at(&found, 0.5, 0.55) > 0.8 && at(&found, 0.1, 0.9) < 0.1 && at(&found, 0.9, 0.95) < 0.1);
        assert!(in_front(&ball(0.23), &flat()).is_none(), "a tower at the side");
        let hill = depth(|x, y| Some((1.1 - (x - 0.5).hypot(y - 0.5) * 1.8).clamp(0.0, 1.0)));
        assert!(in_front(&hill, &flat()).is_none(), "a photo of a photo has no edges in depth");
        // a frame that is really there around a photo with a soft hill in it
        let framed = depth(|x, y| ((0.15..0.85).contains(&x) && (0.05..0.95).contains(&y)).then(|| (0.75 + ((x - 0.7).hypot(y - 0.5) - 0.3) * 0.5).clamp(0.55, 0.85)));
        assert!(in_front(&framed, &flat()).is_none_or(|p| at(&p, 0.7, 0.5) > 0.5), "never with a bite out of it");
        let bird = depth(|x, y| ((x - 0.5).abs() < 0.4 && (y - 0.3 - (x - 0.5).abs() * 0.5).abs() < 0.07).then_some(0.9));
        assert!(in_front(&bird, &bird).is_some(), "wings may be spread");
        assert!(in_front(&depth(|_, _| None), &flat()).is_none(), "only a floor");
    }

    #[test]
    fn what_fills_three_sides_is_no_person() {
        let shape = |of: fn(usize, usize) -> bool| (0..100 * 100).map(|i| if of(i % 100, i / 100) { 1.0 } else { 0.0 }).collect::<Vec<f32>>();
        assert_eq!(sides(&shape(|x, _| (30..60).contains(&x)), 100, 100), 2);
        assert_eq!(sides(&shape(|x, y| x < 70 || y > 60), 100, 100), 4);
    }

    fn session() -> Session {
        let mut s = Session::default();
        s.execute("file.newSequence", json!({"name": "Test", "width": 320, "height": 320, "fps": 30})).unwrap();
        let board = s.execute("file.newColorMatte", json!({"color": "#3060c0", "seconds": 6.0})).unwrap()["item"].clone();
        s.execute("timeline.place", json!({"item": board, "track": "V1", "time": 0})).unwrap();
        s
    }

    fn picture(s: &Session, second: f64) -> Vec<[u8; 3]> {
        let provider = s.media.provider(s.project.clone(), s.services.clone());
        let image = render::render_sequence(&s.project, s.state.active_sequence.unwrap(), s.sequence_rate().snap(Tick(ticks(second))), RenderOptions::default(), &provider);
        image.over_black_rgba8().chunks_exact(4).map(|p| [p[0], p[1], p[2]]).collect()
    }

    #[test]
    fn a_drawing_grows_on_any_background_and_covers_nothing_else() {
        let folder = std::env::temp_dir().join(format!("vframes-pencil-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let round = photo(300, 300, ball);
        let subject = before_plain(&round).unwrap();
        let (plain, shape, _) = drawing(&round, &wish(Some(&subject), false));
        let (lines, _, colored) = drawing(&round, &Wish { style: Style::Color, ..wish(Some(&subject), false) });
        let sheet = RgbaImage::from_fn(shape.w as u32, shape.h as u32, |x, y| Rgba([255, 255, 255, (shape.px[y as usize * shape.w + x as usize] * 255.0) as u8]));
        for (paper, color) in [(false, false), (true, false), (false, true), (true, true)] {
            let mut s = session();
            let empty = picture(&s, 1.0);
            let drawn = if color { &lines } else { &plain };
            let mut add = |name: &str, picture: &RgbaImage| { let path = folder.join(format!("{name} {paper} {color}.png")); crate::assets::save(picture, &path).unwrap(); materials::import(&mut s, &path, Kind::Image).unwrap()["item"].as_u64().unwrap() };
            let made = Made { ink: add("ink", drawn), paper: paper.then(|| add("paper", &sheet)), colors: color.then(|| add("colours", colored.as_ref().unwrap())), size: [f64::from(drawn.width()), f64::from(drawn.height())], background: "" };
            let mut wanted: SketchPhoto = serde_json::from_value(json!({"item": 1, "area": {"x": 0.1, "y": 0.1, "width": 0.8, "height": 0.8}, "draw": 2.0, "start": 0.0, "seconds": 5.0})).unwrap();
            wanted.made = made;
            let before = clips(&mut s, "video").unwrap().len();
            let done = run(&mut s, None, Recipe::SketchPhoto(wanted)).unwrap();
            assert_eq!(done["results"]["drawnAt"].as_f64(), Some(2.0));
            assert_eq!(clips(&mut s, "video").unwrap().len(), before + 1, "one clip, whatever it is made of");
            assert_eq!(picture(&s, 0.0), empty, "nothing is there before the first stroke");
            let changed = |second: f64| picture(&s, second).iter().zip(&empty).filter(|(a, b)| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > 12)).count();
            let (early, half, all) = (changed(0.4), changed(1.0), changed(2.5));
            assert!(early > 0 && early <= half && half <= all, "{early} {half} {all}");
            let last = picture(&s, 2.5);
            for corner in [0, 319, 320 * 319, 320 * 320 - 1, 320 * 20 + 20] {
                assert_eq!(last[corner], empty[corner], "the background shows around the drawing");
            }
            let middle = last[160 * 320 + 160];
            assert!(middle[2] < 150 || paper || color, "{middle:?}");
        }
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn wrong_wishes_are_refused_before_the_work() {
        let s = session();
        for (more, why) in [
            (json!({"paper": "#101010"}), "can't be seen"),
            (json!({"paper": "#ffffff", "color": "#eeeeee"}), "can't be seen"),
            (json!({"color": "blue"}), "#ffd400"),
            (json!({"draw": 90}), "0 to 60"),
            (json!({"seconds": 0.1}), "0.3 to 3600"),
            (json!({"area": {"x": 0.5, "y": 0.5, "width": 0.9, "height": 0.2}}), "inside the picture"),
        ] {
            let mut request = json!({"item": 1, "start": 0.0, "seconds": 4.0});
            request.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
            let e = serde_json::from_value::<SketchPhoto>(request).unwrap().check(&s).unwrap_err().to_string();
            assert!(e.contains(why), "{more}: {e}");
        }
    }
}
