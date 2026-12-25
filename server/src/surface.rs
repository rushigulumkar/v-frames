//! Put a picture on something flat in the footage, such as a screen, a page or a wall.
//!
//! The surface is followed as a whole, with its perspective: many small details of it are found
//! again in the next frame, and the one change of perspective that most of them agree on is kept.
//! What moves in front of it disagrees, so it doesn't count.

use std::sync::Arc;

use filmcraft_engine::project::{ItemId, ItemKind, ParamValue, find_effect};
use filmcraft_engine::render::track::{Gray, Prepared, moved_details};
use filmcraft_engine::render::{self, Vec2};
use filmcraft_engine::time::Tick;
use filmcraft_engine::{EngineError, Session};
use serde_json::{Value, json};

use crate::engine::{Engine, TICKS_PER_SECOND, round};
use crate::error::{AppError, Result};
use crate::follow::{Look, fewer, sample};
use crate::recipes::{Step, chosen, clips, refuse};
use crate::scene::{find, on_a_picture_track};
use crate::seeing::{self, STOPPED};

/// The longest shot, in seconds.
const LONGEST: f64 = 60.0;
/// The longer side of the picture in which the surface is followed.
const SIDE: f32 = 960.0;
/// How many frames in a row the surface may be out of sight.
const HIDDEN: usize = 8;
/// Frames that are read together when going back in time, because footage only plays forward.
const BLOCK: usize = 40;
const DETAILS: usize = 240;
/// A detail this far off, in pixels, is not part of the surface. The second is for frames that are
/// blurred, or bent because the camera reads them line by line.
const OFF: [f64; 2] = [1.0, 2.5];

/// Where the corners were in the video, over time.
#[derive(Clone, Debug, Default)]
pub struct Surface {
    /// Ticks on the timeline, and the corners in pixels of the video.
    pub way: Vec<(i64, Quad)>,
    /// When it could not be followed any further back or forward, in seconds.
    pub lost: [Option<f64>; 2],
    /// The length of a frame in ticks.
    pub step: i64,
}

type Quad = [Vec2; 4];

/// A change of perspective: where a point of one picture is in another.
#[derive(Clone, Copy, Debug, PartialEq)]
struct View([f64; 9]);

impl View {
    const SAME: Self = Self([1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);

    fn shift(x: f64, y: f64) -> Self {
        Self([1.0, 0.0, x, 0.0, 1.0, y, 0.0, 0.0, 1.0])
    }

    /// This one after `first`.
    fn after(&self, first: &Self) -> Self {
        let (a, b) = (&self.0, &first.0);
        let all: [f64; 9] = std::array::from_fn(|i| (0..3).map(|k| a[i / 3 * 3 + k] * b[k * 3 + i % 3]).sum());
        let k = if all[8].abs() > 1e-12 { all[8] } else { 1.0 };
        Self(all.map(|v| v / k))
    }

    /// None for what would be behind the camera.
    fn at(&self, p: Vec2) -> Option<Vec2> {
        let m = &self.0;
        let w = m[6] * p.x + m[7] * p.y + m[8];
        (w > 1e-6).then(|| Vec2::new((m[0] * p.x + m[1] * p.y + m[2]) / w, (m[3] * p.x + m[4] * p.y + m[5]) / w))
    }

    fn quad(&self, q: &Quad) -> Option<Quad> {
        let p = q.map(|p| self.at(p));
        Some([p[0]?, p[1]?, p[2]?, p[3]?])
    }

    /// The one that brings all of `pairs` closest to where they went. Without `deep`, the surface
    /// keeps its perspective: safer when there is little to see.
    fn of(pairs: &[(Vec2, Vec2)], deep: bool) -> Option<Self> {
        Self::weighed(pairs, &[], deep)
    }

    /// The same, where each pair has its own weight.
    fn weighed(pairs: &[(Vec2, Vec2)], weights: &[f64], deep: bool) -> Option<Self> {
        let unknown = if deep { 8 } else { 6 };
        if pairs.len() * 2 < unknown {
            return None;
        }
        // centred and to one size, so that every unknown counts alike
        let level = |of: fn(&(Vec2, Vec2)) -> Vec2| {
            let n = pairs.len() as f64;
            let c = pairs.iter().map(of).fold(Vec2::ZERO, |a, p| a + p) * (1.0 / n);
            let far = pairs.iter().map(|p| (of(p) - c).length()).sum::<f64>() / n;
            (c, 1.0 / far.max(1e-9))
        };
        let ((c, k), (d, l)) = (level(|p| p.0), level(|p| p.1));
        let mut m = [[0.0f64; 9]; 8];
        for (n, (a, b)) in pairs.iter().enumerate() {
            let weight = weights.get(n).copied().unwrap_or(1.0);
            let (p, q) = ((*a - c) * k, (*b - d) * l);
            for (row, goal) in [([p.x, p.y, 1.0, 0.0, 0.0, 0.0, -p.x * q.x, -p.y * q.x], q.x), ([0.0, 0.0, 0.0, p.x, p.y, 1.0, -p.x * q.y, -p.y * q.y], q.y)] {
                for i in 0..unknown {
                    (0..unknown).for_each(|j| m[i][j] += row[i] * row[j] * weight);
                    m[i][8] += row[i] * goal * weight;
                }
            }
        }
        let mut found = [0.0; 9];
        found[..8].copy_from_slice(&solve(m, unknown)?);
        found[8] = 1.0;
        let (into, back) = (Self([k, 0.0, -c.x * k, 0.0, k, -c.y * k, 0.0, 0.0, 1.0]), Self([1.0 / l, 0.0, d.x, 0.0, 1.0 / l, d.y, 0.0, 0.0, 1.0]));
        Some(back.after(&Self(found)).after(&into))
    }

    /// What most of `pairs` agree on, up to `most` pixels, and how many those are.
    fn agreed(pairs: &[(Vec2, Vec2)], most: f64) -> Option<(Self, usize)> {
        const TRIES: usize = 400;
        let fits = |v: &Self| -> Vec<(Vec2, Vec2)> { pairs.iter().filter(|(a, b)| v.at(*a).is_some_and(|p| (p - *b).length() < most)).copied().collect() };
        if pairs.len() < 4 {
            return None;
        }
        let mut seed = 0x9E37_79B9_7F4A_7C15u64 ^ pairs.len() as u64;
        let mut any = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            pairs[(seed % pairs.len() as u64) as usize]
        };
        let mut best = Vec::new();
        for _ in 0..TRIES {
            let some = [any(), any(), any(), any()];
            // each three of them must span an area, or they say nothing about the whole
            let flat = (0..4).any(|i| {
                let [a, b, c] = [some[(i + 1) % 4].0, some[(i + 2) % 4].0, some[(i + 3) % 4].0];
                ((b - a).x * (c - a).y - (b - a).y * (c - a).x).abs() < 40.0
            });
            let Some(v) = (!flat).then(|| Self::of(&some, true)).flatten() else { continue };
            let agree = fits(&v);
            if agree.len() > best.len() {
                best = agree;
            }
            if best.len() == pairs.len() {
                break;
            }
        }
        let deep = best.len() >= 14;
        for _ in 0..3 {
            let agree = fits(&Self::of(&best, deep)?);
            if agree.len() < best.len() {
                break;
            }
            best = agree;
        }
        // among those, the ones that agree best count most: the edge of a hand is only a little off
        let mut view = Self::of(&best, deep)?;
        for _ in 0..6 {
            let off: Vec<f64> = best.iter().map(|(a, b)| view.at(*a).map_or(most, |p| (p - *b).length())).collect();
            let mut sorted = off.clone();
            sorted.sort_unstable_by(f64::total_cmp);
            let usual = (sorted[sorted.len() / 2] * 1.5).max(0.02);
            let weights: Vec<f64> = off.iter().map(|o| (1.0 + (o / usual).powi(2)).powi(-2)).collect();
            view = Self::weighed(&best, &weights, deep)?;
        }
        Some((view, best.len()))
    }
}

/// Gauss with the largest number first. The last column holds what the rows add up to.
fn solve(mut m: [[f64; 9]; 8], n: usize) -> Option<[f64; 8]> {
    for i in 0..n {
        let best = (i..n).max_by(|a, b| m[*a][i].abs().total_cmp(&m[*b][i].abs()))?;
        if m[best][i].abs() < 1e-12 {
            return None;
        }
        m.swap(i, best);
        let lead = m[i];
        for row in m.iter_mut().take(n).skip(i + 1) {
            let k = row[i] / lead[i];
            (i..9).for_each(|j| row[j] -= lead[j] * k);
        }
    }
    let mut out = [0.0; 8];
    for i in (0..n).rev() {
        out[i] = (m[i][8] - (i + 1..n).map(|j| m[i][j] * out[j]).sum::<f64>()) / m[i][i];
    }
    Some(out)
}

/// Twice the area, positive while the corners go around the right way and none points inwards.
fn area(q: &Quad) -> f64 {
    let turn = |i: usize| {
        let [a, b, c] = [q[i], q[(i + 1) % 4], q[(i + 2) % 4]];
        (b - a).x * (c - b).y - (b - a).y * (c - b).x
    };
    if (0..4).any(|i| turn(i) <= 0.0) { 0.0 } else { turn(0) + turn(2) }
}

/// A flat surface that is followed from frame to frame.
struct Hunt {
    first: Look,
    /// The corners in the first frame, and a little around them: a dark screen shows nothing but
    /// its edge.
    corners: Quad,
    around: Quad,
    /// From the first frame to the last one in which it was seen.
    view: View,
    last: Prepared,
    /// How it moved from the frame before, in case it goes on like that.
    hidden: usize,
}

impl Hunt {
    fn new(first: Look, corners: Quad) -> Self {
        let middle = corners.iter().fold(Vec2::ZERO, |a, p| a + *p) * 0.25;
        let around = corners.map(|p| {
            let out = p - middle;
            p + out * (0.12f64).max(6.0 / out.length().max(1.0))
        });
        let last = Prepared::new(Gray::new(first.0, first.1, first.2.clone()));
        Self { first, corners, around, view: View::SAME, last, hidden: 0 }
    }

    fn next(&mut self, look: Look) -> Option<Quad> {
        let now = Prepared::new(Gray::new(look.0, look.1, look.2.clone()));
        let found = self.stepped(&now).or_else(|| self.found_again(&look));
        let Some(view) = found else {
            self.hidden += 1;
            return None;
        };
        // each step is a little off, so the picture is also compared with the first one
        let corrected = (0..2).try_fold(view, |v, _| self.corrected(&look, &v));
        let sure = corrected.is_some();
        let view = corrected.unwrap_or(view);
        let good = view.quad(&self.corners).filter(|q| {
            let (then, now) = (area(&self.corners), area(q));
            now > then / 40.0 && now < then * 40.0 && (sure || self.alike(&look, &view) > 0.3)
        });
        if good.is_none() {
            self.hidden += 1;
            return None;
        }
        self.view = view;
        self.last = now;
        self.hidden = 0;
        good
    }

    fn stepped(&self, now: &Prepared) -> Option<View> {
        let (looked, pairs) = moved_details(&self.last, now, &self.view.quad(&self.around)?, DETAILS);
        let enough = pairs.len() * 5 >= looked;
        OFF.iter().filter(|_| enough).find_map(|most| {
            let (step, agree) = View::agreed(&pairs, *most)?;
            (agree >= 8 && agree * 5 >= pairs.len() * 2).then(|| step.after(&self.view))
        })
    }

    /// After a fast move or something in front of it: look around for the same appearance.
    fn found_again(&self, now: &Look) -> Option<View> {
        let q = self.view.quad(&self.corners)?;
        let size = area(&q).max(1.0).sqrt() / 1.4;
        let best = |middle: Vec2, reach: f64, step: f64| {
            let count = (reach / step).ceil() as i32;
            (-count..=count)
                .flat_map(|j| (-count..=count).map(move |i| Vec2::new(middle.x + f64::from(i) * step, middle.y + f64::from(j) * step)))
                .map(|off| (self.alike(now, &View::shift(off.x, off.y).after(&self.view)), off))
                .max_by(|a, b| a.0.total_cmp(&b.0))
        };
        let rough = (size / 14.0).max(1.5);
        let (_, near) = best(Vec2::ZERO, size * (0.6 + 0.1 * self.hidden as f64), rough)?;
        let (sure, off) = best(near, rough, (rough / 4.0).max(0.5))?;
        (sure > 0.75).then(|| View::shift(off.x, off.y).after(&self.view))
    }

    /// Lay this picture over the first one and take away what is still off.
    fn corrected(&self, now: &Look, view: &View) -> Option<View> {
        let side = |of: fn(&Vec2) -> f64, most: usize| {
            let all = self.around.map(|p| of(&p));
            let low = (all.iter().copied().fold(f64::INFINITY, f64::min) - 24.0).floor().max(0.0);
            (low, ((all.iter().copied().fold(0.0, f64::max) + 24.0).ceil().min(most as f64) - low).max(0.0) as usize)
        };
        let ((left, w), (top, h)) = (side(|p| p.x, self.first.0), side(|p| p.y, self.first.1));
        if w < 24 || h < 24 {
            return None;
        }
        let into = View::shift(left, top);
        let cut = |of: &Look, view: &View| {
            let px = (0..w * h).map(|i| view.at(Vec2::new((i % w) as f64, (i / w) as f64)).map_or(0.0, |p| sample(of, p))).collect();
            Prepared::new(Gray::new(w, h, px))
        };
        let region = self.around.map(|p| Vec2::new(p.x - left, p.y - top));
        let (looked, pairs) = moved_details(&cut(&self.first, &into), &cut(now, &view.after(&into)), &region, DETAILS);
        let enough = pairs.len() * 4 >= looked;
        let (step, agree) = OFF.iter().filter(|_| enough).find_map(|most| View::agreed(&pairs, *most).filter(|(_, agree)| *agree >= 10 && agree * 2 >= pairs.len()))?;
        let off = step.quad(&region)?.iter().zip(&region).map(|(a, b)| (*a - *b).length()).fold(0.0, f64::max);
        let better = view.after(&into).after(&step).after(&View::shift(-left, -top));
        // a large correction needs many to agree, and has to make it look more like the first one
        let large = off >= 8.0;
        (!large || (agree >= 20 && off * off < area(&region) / 25.0 && self.alike(now, &better) > self.alike(now, view))).then_some(better)
    }

    /// How much the surface looks as it did at first, from -1 to 1, whatever the brightness.
    fn alike(&self, now: &Look, view: &View) -> f64 {
        const SIDE: usize = 24;
        let q = &self.around;
        let (mut n, mut a1, mut b1, mut aa, mut bb, mut ab) = (0.0f64, 0.0, 0.0, 0.0, 0.0, 0.0);
        for i in 0..SIDE * SIDE {
            let (x, y) = (((i % SIDE) as f64 + 0.5) / SIDE as f64, ((i / SIDE) as f64 + 0.5) / SIDE as f64);
            let p = (q[0] * (1.0 - x) + q[1] * x) * (1.0 - y) + (q[3] * (1.0 - x) + q[2] * x) * y;
            let Some(to) = view.at(p).filter(|t| t.x >= 0.0 && t.y >= 0.0 && t.x < now.0 as f64 && t.y < now.1 as f64) else { continue };
            let (a, b) = (f64::from(sample(&self.first, p)), f64::from(sample(now, to)));
            n += 1.0;
            a1 += a;
            b1 += b;
            aa += a * a;
            bb += b * b;
            ab += a * b;
        }
        // most of it has to be in the picture
        if n < (SIDE * SIDE) as f64 * 0.4 {
            return 0.0;
        }
        let (a, b) = (aa / n - (a1 / n).powi(2), bb / n - (b1 / n).powi(2));
        if a < 1e-5 || b < 1e-5 { 0.0 } else { (ab / n - a1 * b1 / n / n) / (a * b).sqrt() }
    }
}

impl Engine {
    /// Follow a flat surface through the whole shot, forward and back from the moment its corners
    /// were marked.
    pub async fn follow_surface(self: &Arc<Self>, clip: u64, corners: [[f64; 2]; 4], second: Option<f64>) -> Result<Surface> {
        if corners.iter().flatten().any(|v| !(-0.5..=1.5).contains(v)) {
            return Err(AppError::bad("Say where the four corners are: across and down, from 0 to 1"));
        }
        let q = corners.map(|c| Vec2::new(c[0], c[1]));
        if area(&q) < 0.002 {
            return Err(AppError::bad("Mark the corners in this order: top left, top right, bottom right, bottom left. The surface must not be tiny or folded."));
        }
        let _turn = seeing::turn().await;
        self.apart(move |engine| engine.surface_of(clip, &q, second)).await
    }

    fn surface_of(&self, clip: u64, corners: &Quad, second: Option<f64>) -> Result<Surface> {
        let (project, provider) = self.snapshot();
        let (sequence, shot) = find(&project, clip).ok_or_else(on_a_picture_track)?;
        if !project.item(shot.item).is_some_and(|i| matches!(i.kind, ItemKind::Media(_) | ItemKind::Subclip { .. })) {
            return Err(AppError::bad("Choose the footage that shows the surface"));
        }
        if shot.duration.seconds() > LONGEST {
            return Err(AppError::bad(format!("At most {LONGEST} seconds can be followed. Cut the shot first.")));
        }
        let step = sequence.settings.frame_rate.tick_of(1).0.max(1);
        let times: Vec<Tick> = (0..).map(|i| shot.start + Tick(i * step)).take_while(|t| *t < shot.end()).collect();
        let marked = second.map_or(shot.start.0, |s| (s * TICKS_PER_SECOND) as i64);
        if marked < shot.start.0 || marked >= shot.end().0 {
            return Err(AppError::bad("The corners must be marked while this shot is seen"));
        }
        let from = (((marked - shot.start.0) + step / 2) / step).min(times.len() as i64 - 1) as usize;
        let shape = project.source_size(shot.item).ok_or_else(on_a_picture_track)?;
        let par = project.source_par(shot.item);
        let onto = |t: Tick| render::motion_matrix(sequence, shot, shape, par, shot.effect_time_at(t));
        let back = onto(times[from]).inverse().ok_or_else(|| AppError::bad("This footage is too small to see"))?;
        let small = f64::from((SIDE / shape.0.max(shape.1).max(1) as f32).min(1.0));
        let look = |t: Tick| -> Result<Look> {
            if seeing::stopped() {
                return Err(AppError::bad(STOPPED));
            }
            let image = render::render_item(&project, shot.item, shot.source_time_at(t), small as f32, &provider).ok_or_else(|| AppError::bad("This footage can't be read"))?;
            Ok((image.w, image.h, Gray::from_rgba8(image.w, image.h, &image.over_black_rgba8()).px))
        };
        let first = look(times[from])?;
        // the picture that was read may be a pixel smaller than asked for
        let small = Vec2::new(first.0 as f64 / f64::from(shape.0.max(1)), first.1 as f64 / f64::from(shape.1.max(1)));
        let (wide, high) = (f64::from(sequence.settings.width), f64::from(sequence.settings.height));
        let start = corners.map(|c| {
            let p = back.apply(Vec2::new(c.x * wide, c.y * high));
            Vec2::new(p.x * small.x, p.y * small.y)
        });
        let working = self.working("Following the surface", true);
        let mut way = vec![(from, start)];
        let mut lost = [None, None];
        let mut done = 0usize;
        for (side, last) in lost.iter_mut().enumerate() {
            let mut hunt = Hunt::new(first.clone(), start);
            let ahead: Vec<usize> = if side == 1 { (from + 1..times.len()).collect() } else { (0..from).rev().collect() };
            'all: for block in ahead.chunks(BLOCK) {
                // read in the order of the footage, look in the order of the hunt
                let mut looks = Vec::with_capacity(block.len());
                if side == 0 {
                    for i in block.iter().rev() {
                        looks.push((*i, look(times[*i])?));
                    }
                    looks.reverse();
                }
                let mut looks = looks.into_iter();
                for i in block {
                    let seen = match looks.next() {
                        Some((_, l)) => l,
                        None => look(times[*i])?,
                    };
                    if let Some(q) = hunt.next(seen) {
                        way.push((*i, q));
                    } else if hunt.hidden > HIDDEN {
                        let edge = way.iter().map(|(i, _)| *i);
                        let edge = if side == 1 { edge.max() } else { edge.min() }.unwrap_or(from);
                        *last = Some(round(times[edge].0 as f64 / TICKS_PER_SECOND));
                        break 'all;
                    }
                    done += 1;
                    if done.is_multiple_of(5) {
                        working.at(done as f64 / times.len() as f64);
                    }
                }
            }
        }
        if way.len() < 5.min(times.len()) || way.len() * 10 < times.len() {
            return Err(AppError::bad("This surface can't be followed: it has too little detail, moves too fast or leaves the picture. Mark a surface with clear edges or print on it, at a moment when it is sharp and nothing covers it."));
        }
        way.sort_unstable_by_key(|(i, _)| *i);
        let way = way
            .into_iter()
            .map(|(i, q)| {
                let to = onto(times[i]);
                (times[i].0, q.map(|p| to.apply(Vec2::new(p.x / small.x, p.y / small.y))))
            })
            .collect();
        Ok(Surface { way, lost, step })
    }
}

/// How wide the surface is for its height, as far as its sides tell.
fn shape(q: &Quad) -> f64 {
    let side = |a: usize, b: usize| (q[a] - q[b]).length();
    (side(0, 1) + side(3, 2)) / (side(0, 3) + side(1, 2)).max(1.0)
}

/// Place the picture above the footage, in a group as large as the video, and pin its corners.
pub fn put(s: &mut Session, shot: u64, item: u64, found: &Surface) -> Step<Value> {
    let shot = chosen(s, &[shot])?.remove(0);
    let (Some(first), Some(last)) = (found.way.first(), found.way.last()) else { return Err(refuse("There was no surface to follow")) };
    let (start, end) = (first.0, (last.0 + found.step).min(shot.start + shot.length));
    let known = s.project.item(ItemId(item)).ok_or_else(|| refuse("There is no such material to put there"))?;
    let still = s.source(ItemId(item)).is_some_and(|m| m.info().kind == filmcraft_media::MediaKind::Still);
    let long = if still { end - start } else { (end - start).min(known.duration().0) };
    let size = s.project.source_size(ItemId(item)).ok_or_else(|| refuse("Choose a picture or a video to put there"))?;
    // right above the footage, below everything else
    let taken = |s: &mut Session| Ok::<_, EngineError>(clips(s, "video")?.iter().any(|c| c.track == shot.track + 1 && c.start < start + long && c.start + c.length > start));
    if s.active_sequence().ok_or(EngineError::NoSequence)?.video_tracks.len() <= shot.track + 1 || taken(s)? {
        s.execute("sequence.addTracks", json!({"video": 1, "audio": 0, "videoAfter": format!("V{}", shot.track + 1)}))?;
    }
    let placed = s.execute("timeline.place", json!({"item": item, "track": format!("V{}", shot.track + 2), "time": start, "duration": long, "audio": false}))?;
    let picture = placed["clips"][0].as_u64().ok_or_else(|| refuse("The picture could not be placed"))?;
    let middle = &found.way[found.way.len() / 2].1;
    let (wanted, own) = (shape(middle), f64::from(size.0) / f64::from(size.1.max(1)));
    s.edit("Fit the picture", |project, state| {
        let q = state.active_sequence.and_then(|q| project.sequence_mut(q)).ok_or(EngineError::NoSequence)?;
        let (wide, high) = (f64::from(q.settings.width), f64::from(q.settings.height));
        let clip = q.video_tracks.iter_mut().flat_map(|t| &mut t.items).find(|c| c.id.0 == picture).ok_or_else(|| refuse("The picture could not be placed"))?;
        clip.scale_to_frame = false;
        // filling the group means filling the surface. A picture of another shape is cut at its
        // sides; one of nearly the same shape was made for it and is shown whole.
        let near = (own / wanted).max(wanted / own) < 1.2;
        let more = if near { [1.0, 1.0] } else { [(own / wanted).max(1.0), (wanted / own).max(1.0)] };
        let scale = [wide / f64::from(size.0.max(1)) * more[0] * 100.0, high / f64::from(size.1.max(1)) * more[1] * 100.0];
        let motion = clip.effect_mut("motion").ok_or_else(|| refuse("This picture can't be moved"))?;
        for (name, value) in [
            ("uniform_scale", ParamValue::Bool(false)),
            ("scale_width", ParamValue::Float(scale[0])),
            ("scale", ParamValue::Float(scale[1])),
            ("position", ParamValue::Vec2(Vec2::new(wide / 2.0, high / 2.0))),
        ] {
            if let Some(p) = motion.param_mut(name) {
                p.keyframes.clear();
                p.value = value;
            }
        }
        Ok(())
    })?;
    s.execute("timeline.select", json!({"clips": [picture]}))?;
    s.execute("clip.nest", json!({"name": "On a surface"}))?;
    let group = clips(s, "video")?.into_iter().find(|c| c.track == shot.track + 1 && c.start == start).ok_or_else(|| refuse("The picture could not be grouped"))?.id;
    let mut keys = 0;
    s.edit("Pin the corners", |project, state| {
        let q = state.active_sequence.and_then(|q| project.sequence_mut(q)).ok_or(EngineError::NoSequence)?;
        let off = f64::from(q.settings.width.min(q.settings.height)) * 0.00015;
        let clip = q.video_tracks.iter_mut().flat_map(|t| &mut t.items).find(|c| c.id.0 == group).ok_or_else(|| refuse("The picture could not be grouped"))?;
        let mut pin = find_effect("corner_pin").ok_or_else(|| refuse("The corners can't be pinned"))?.instance();
        for (i, name) in ["upper_left", "upper_right", "lower_right", "lower_left"].into_iter().enumerate() {
            let way: Vec<(i64, [f64; 2])> = found.way.iter().filter(|(t, _)| *t < start + long).map(|(t, q)| (*t, [q[i].x, q[i].y])).collect();
            let Some(p) = pin.param_mut(name) else { continue };
            for (t, at) in fewer(&way, off) {
                p.put_keyframe(clip.effect_time_at(Tick(t)), ParamValue::Vec2(Vec2::new(at[0], at[1])));
                keys += 1;
            }
        }
        clip.effects.push(pin);
        Ok(())
    })?;
    let seconds = |t: i64| round(t as f64 / TICKS_PER_SECOND);
    let mut done = json!({"clip": group, "picture": picture, "from": seconds(start), "to": seconds(start + long), "keyframes": keys});
    let [before, after] = found.lost;
    if before.is_some() || after.is_some() {
        done["lostAt"] = json!([before, after].into_iter().flatten().collect::<Vec<_>>());
        done["next"] = json!("The surface could not be followed through the whole shot, so the picture is only on it from `from` to `to`. Look at both ends. Cut the shot there, or mark the corners again at another second.");
    } else {
        done["next"] = json!("Look at the first, middle and last frame. What moves in front of the surface is covered by the picture: use behind_person for a person.");
    }
    Ok(done)
}

#[cfg(test)]
mod tests {
    use filmcraft_engine::render::RenderOptions;

    use super::*;

    const W: usize = 480;
    const H: usize = 270;

    /// What is printed on the wall, with detail everywhere.
    fn print(x: f64, y: f64) -> f32 {
        let blot = |bx: f64, by: f64, r: f64| (-((x - bx).powi(2) + (y - by).powi(2)) / (r * r)).exp();
        let mut v = 0.45 + 0.08 * (x * 0.09).sin() * (y * 0.07).cos();
        for i in 0..90 {
            v += blot(f64::from(i * 73 % 200), f64::from(i * 131 % 130), 3.0 + f64::from(i % 4)) * if i % 2 == 0 { 0.4 } else { -0.35 };
        }
        v as f32
    }

    /// The wall is 200 by 130, seen by a camera that goes around it and comes closer.
    fn corners(i: f64) -> Quad {
        let turn = (i * 0.03).sin() * 0.6;
        let near = 1.0 + i * 0.002;
        [(-100.0, -65.0), (100.0, -65.0), (100.0, 65.0), (-100.0, 65.0)].map(|(x, y): (f64, f64)| {
            let (across, deep) = (x * turn.cos(), 420.0 + x * turn.sin());
            let k = 420.0 / deep * near;
            Vec2::new(240.0 + i * 0.4 + across * k, 135.0 + (i * 0.1).sin() * 6.0 + y * k)
        })
    }

    fn view(from: &Quad, to: &Quad) -> View {
        View::of(&[(from[0], to[0]), (from[1], to[1]), (from[2], to[2]), (from[3], to[3])], true).unwrap()
    }

    fn picture(i: f64) -> Look {
        let wall = [(0.0, 0.0), (200.0, 0.0), (200.0, 130.0), (0.0, 130.0)].map(|(x, y)| Vec2::new(x, y));
        let back = view(&corners(i), &wall);
        let px = (0..W * H)
            .map(|k| {
                let (x, y) = ((k % W) as f64, (k / W) as f64);
                // the room behind it stands still
                let room = 0.3 + 0.1 * ((x * 0.31).sin() * (y * 0.27).cos()) as f32;
                back.at(Vec2::new(x, y)).filter(|p| p.x >= 0.0 && p.y >= 0.0 && p.x <= 200.0 && p.y <= 130.0).map_or(room, |p| print(p.x, p.y))
            })
            .collect();
        (W, H, px)
    }

    fn off(a: &Quad, b: &Quad) -> f64 {
        a.iter().zip(b).map(|(a, b)| (*a - *b).length()).fold(0.0, f64::max)
    }

    #[test]
    fn four_corners_give_the_view_and_a_few_wrong_details_do_not_change_it() {
        let v = view(&corners(0.0), &corners(30.0));
        assert!(off(&v.quad(&corners(0.0)).unwrap(), &corners(30.0)) < 1e-6);
        let mut pairs: Vec<(Vec2, Vec2)> = (0..60).map(|i| Vec2::new(160.0 + f64::from(i * 37 % 160), 80.0 + f64::from(i * 53 % 110))).map(|p| (p, v.at(p).unwrap())).collect();
        pairs.iter_mut().step_by(3).for_each(|p| p.1.x += 30.0);
        let (found, agree) = View::agreed(&pairs, OFF[0]).unwrap();
        assert_eq!(agree, 40);
        assert!(off(&found.quad(&corners(0.0)).unwrap(), &corners(30.0)) < 0.01);
    }

    #[test]
    fn a_wall_is_followed_with_its_perspective() {
        let mut hunt = Hunt::new(picture(0.0), corners(0.0));
        let mut worst: f64 = 0.0;
        for i in 1..90 {
            let q = hunt.next(picture(f64::from(i))).unwrap_or_else(|| panic!("lost at {i}"));
            worst = worst.max(off(&q, &corners(f64::from(i))));
        }
        assert!(worst < 0.8, "{worst} pixels off");
    }

    #[test]
    fn a_hand_in_front_of_it_and_a_moment_out_of_sight_are_survived() {
        let mut hunt = Hunt::new(picture(0.0), corners(0.0));
        for i in 1..50 {
            let mut now = picture(f64::from(i));
            // something striped goes across a third of it
            let hand = 100 + i as usize * 6;
            now.2.iter_mut().enumerate().filter(|(k, _)| (hand..hand + 60).contains(&(k % W))).for_each(|(k, v)| *v = if (k % W - hand + k / W) % 9 < 4 { 0.9 } else { 0.1 });
            if (20..24).contains(&i) {
                now.2.fill(0.5);
            }
            let found = hunt.next(now);
            assert_eq!(found.is_none(), (20..24).contains(&i), "frame {i}");
            if let Some(q) = found {
                assert!(off(&q, &corners(f64::from(i))) < 1.5, "frame {i}: {}", off(&q, &corners(f64::from(i))));
            }
        }
    }

    #[test]
    fn what_has_no_detail_is_not_followed() {
        let blank = (W, H, vec![0.5; W * H]);
        assert!(Hunt::new(blank.clone(), corners(0.0)).next(blank).is_none());
    }

    #[test]
    fn corners_must_go_around() {
        let q = corners(0.0);
        assert!(area(&q) > 0.0);
        assert_eq!(area(&[q[0], q[2], q[1], q[3]]), 0.0);
        assert_eq!(area(&[q[1], q[0], q[3], q[2]]), 0.0);
    }

    #[test]
    fn the_picture_fills_the_corners_between_the_footage_and_the_title() {
        let (mut s, ids, item) = crate::joins::tests::stills("surface", &[4]);
        let title = crate::joins::tests::title(&mut s, 1, 0.0, 4.0);
        let step = s.sequence_rate().tick_of(1).0;
        let at = |x: f64| [(x, 200.0), (x + 400.0, 260.0), (x + 400.0, 460.0), (x, 520.0)].map(|(x, y)| Vec2::new(x, y));
        let way = (25..75).map(|i| (i * step, at(100.0 + i as f64 * 4.0))).collect();
        let done = put(&mut s, ids[0], item, &Surface { way, lost: [Some(1.0), None], step }).unwrap();
        let group = done["clip"].as_u64().unwrap();
        assert_eq!(crate::joins::tests::at(&mut s, group), (1, 1.0, 2.0));
        assert_eq!(crate::joins::tests::at(&mut s, title).0, 2);
        assert_eq!((done["lostAt"].clone(), done["keyframes"].as_i64()), (json!([1.0]), Some(8)), "an even move needs its ends only");
        let provider = s.media.provider(s.project.clone(), s.services.clone());
        let shot = |second: f64| render::render_sequence(&s.project, s.state.active_sequence.unwrap(), Tick((second * TICKS_PER_SECOND) as i64), RenderOptions::default(), &provider);
        // the picture goes from dark to red across and to green down
        let (with, without) = (shot(2.0), shot(3.5));
        let px = |i: &render::Image, x: usize, y: usize| { let p = &i.over_black_rgba8()[(y * i.w + x) * 4..][..3]; [p[0], p[1]] };
        let (left, right) = (px(&with, 304, 230), px(&with, 600, 440));
        assert!(left[0] < 20 && left[1] < 30 && right[0].abs_diff(208) < 8 && right[1].abs_diff(153) < 8, "{left:?} {right:?}");
        assert_eq!(px(&with, 290, 300), px(&without, 290, 300), "beside it, the footage is as it was");
    }
}
