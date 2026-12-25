//! A shape's outline as a line: drawing only a part of it, and turning one shape into another.

use filmcraft_project::graphic::{ShapeProps, StrokeStyle};
use filmcraft_text::Mask;

pub type Point = (f32, f32);

/// A closed line that knows how far along it each corner is, from 0 to 1.
struct Loop {
    points: Vec<Point>,
    at: Vec<f32>,
}

impl Loop {
    fn new(mut points: Vec<Point>, closed: bool) -> Option<Self> {
        points.dedup_by(|a, b| (a.0 - b.0).hypot(a.1 - b.1) < 1e-4);
        if closed {
            let first = *points.first()?;
            if points.last().is_some_and(|l| (l.0 - first.0).hypot(l.1 - first.1) > 1e-4) {
                points.push(first);
            }
        }
        let mut at = vec![0.0];
        for pair in points.windows(2) {
            at.push(at[at.len() - 1] + (pair[1].0 - pair[0].0).hypot(pair[1].1 - pair[0].1));
        }
        let long = *at.last()?;
        if points.len() < 2 || !long.is_finite() || long <= 0.0 {
            return None;
        }
        at.iter_mut().for_each(|v| *v /= long);
        Some(Self { points, at })
    }

    fn point(&self, at: f32) -> Point {
        let at = at.clamp(0.0, 1.0);
        let i = self.at.partition_point(|v| *v < at).clamp(1, self.at.len() - 1);
        let (from, to) = (self.at[i - 1], self.at[i]);
        let k = if to > from { (at - from) / (to - from) } else { 0.0 };
        let (a, b) = (self.points[i - 1], self.points[i]);
        (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k)
    }

    fn part(&self, from: f32, to: f32) -> Vec<Point> {
        let between = self.points.iter().zip(&self.at).filter(|(_, at)| **at > from && **at < to).map(|(p, _)| *p);
        std::iter::once(self.point(from)).chain(between).chain([self.point(to)]).collect()
    }

    fn area(&self) -> f32 {
        self.points.windows(2).map(|p| p[0].0 * p[1].1 - p[1].0 * p[0].1).sum()
    }
}

/// The part of the outline that is drawn, or None when all of it is.
pub fn drawn(shape: &ShapeProps, outline: &[Vec<Point>]) -> Option<Vec<Point>> {
    let (from, to) = shape.trim;
    if !shape.open && from <= 0.0 && to >= 1.0 {
        return None;
    }
    if to - from < 1e-4 {
        return Some(Vec::new());
    }
    Some(outline.first().and_then(|line| Loop::new(line.clone(), !shape.open)).map(|line| line.part(from, to)).unwrap_or_default())
}

/// One outline on its way to another. Every corner of both is kept, so each end is exact.
pub fn between(from: &[Point], to: &[Point], part: f32) -> Vec<Point> {
    const AROUND: usize = 64;
    let (Some(a), Some(mut b)) = (Loop::new(from.to_vec(), true), Loop::new(to.to_vec(), true)) else { return from.to_vec() };
    if a.area() * b.area() < 0.0 {
        b.points.reverse();
        let Some(turned) = Loop::new(b.points, true) else { return from.to_vec() };
        b = turned;
    }
    let step = |i: usize| i as f32 / AROUND as f32;
    // start where the points have the shortest way to go, or the shape turns inside out
    let way = |shift: usize| (0..AROUND).map(|i| { let (p, q) = (a.point(step(i)), b.point(step((i + shift) % AROUND))); (p.0 - q.0).powi(2) + (p.1 - q.1).powi(2) }).sum::<f32>();
    let shift = step((0..AROUND).min_by(|x, y| way(*x).total_cmp(&way(*y))).unwrap_or(0));
    let mut places: Vec<f32> = (0..AROUND).map(step).chain(a.at.iter().copied()).chain(b.at.iter().map(|at| (at - shift).rem_euclid(1.0))).collect();
    places.sort_unstable_by(f32::total_cmp);
    places.dedup_by(|x, y| (*x - *y).abs() < 1e-5);
    places
        .into_iter()
        .map(|at| {
            let (p, q) = (a.point(at), b.point((at + shift).rem_euclid(1.0)));
            (p.0 + (q.0 - p.0) * part, p.1 + (q.1 - p.1) * part)
        })
        .collect()
}

/// A line of this half width with round ends, in a mask whose first pixel is at `origin`.
fn line(points: &[Point], half: f32, origin: (i32, i32), w: usize, h: usize) -> Mask {
    let mut mask = Mask::new(w, h);
    let reach = half + 1.0;
    for pair in points.windows(2) {
        let [a, b] = [pair[0], pair[1]].map(|p| (p.0 - origin.0 as f32, p.1 - origin.1 as f32));
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let long = (dx * dx + dy * dy).max(1e-9);
        let range = |p: f32, q: f32, most: usize| (p.min(q) - reach).floor().clamp(0.0, most as f32) as usize..(p.max(q) + reach).ceil().clamp(0.0, most as f32) as usize;
        for y in range(a.1, b.1, h) {
            for x in range(a.0, b.0, w) {
                let (px, py) = (x as f32 + 0.5 - a.0, y as f32 + 0.5 - a.1);
                let k = ((px * dx + py * dy) / long).clamp(0.0, 1.0);
                let far = (px - dx * k).hypot(py - dy * k);
                let cover = &mut mask.a[y * w + x];
                *cover = cover.max((half + 0.5 - far).clamp(0.0, 1.0));
            }
        }
    }
    mask
}

/// The stroke along a part of an outline. `cover` is the inside of the whole shape.
pub fn stroke(points: &[Point], open: bool, style: &StrokeStyle, scale: f32, cover: &Mask, origin: (i32, i32)) -> Mask {
    let width = style.width * scale;
    if open || style.kind == 1 {
        return line(points, width / 2.0, origin, cover.w, cover.h);
    }
    let mut mask = line(points, width, origin, cover.w, cover.h);
    for (v, inside) in mask.a.iter_mut().zip(&cover.a) {
        *v *= if style.kind == 2 { *inside } else { 1.0 - inside };
    }
    mask
}
