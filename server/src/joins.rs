//! Two ways to hide a cut: something that passes the camera pulls the next shot in, or a small jump
//! in a face is smoothed over at the best moment near it.

use std::sync::Arc;

use filmcraft_engine::project::mask::{Mask, MaskPath, TrackMethod};
use filmcraft_engine::project::{ItemId, ParamValue, Sequence, TrackItem};
use filmcraft_engine::render::track::{Gray, Prepared, track_step};
use filmcraft_engine::render::{self, Image, Vec2, flow};
use filmcraft_engine::time::Tick;
use filmcraft_engine::{EngineError, Session};
use rayon::prelude::*;
use serde_json::{Value, json};

use crate::engine::{Engine, TICKS_PER_SECOND, round};
use crate::error::{AppError, Result};
use crate::recipes::{Clip, Step, chosen, clips, refuse};
use crate::scene::{find, on_a_picture_track};
use crate::seeing::{self, Face};

/// How far back from the end of a shot a passing object is looked for, in seconds.
const LOOK_BACK: f64 = 30.0;
/// The picture is searched at this width, in this many rows.
const WIDE: usize = 320;
const ROWS: usize = 12;
/// How many moments show the background without the object.
const PLATES: usize = 31;
/// A colour this far from the background, 0 to 255, is the object.
const DIFFERENT: u8 = 26;
/// The object has to fill this share of the height, or the trick shows.
const LEAST_HIGH: f64 = 0.55;

/// Something that crossed the picture: for each frame, where its back edge is in every row.
#[derive(Clone, Debug, Default)]
pub struct Pass {
    /// Ticks on the timeline, and the edges as parts of the width.
    edges: Vec<(i64, [f64; ROWS])>,
    end: i64,
    right: bool,
    /// The share of the height that it fills.
    high: f64,
    /// How far the edge moves from one frame to the next, as a part of the width.
    speed: f64,
}

/// The clip that follows directly on the same track.
fn after<'a>(sequence: &'a Sequence, clip: &TrackItem) -> Result<&'a TrackItem> {
    sequence
        .video_tracks
        .iter()
        .find(|t| t.items.iter().any(|c| c.id == clip.id))
        .and_then(|t| t.items.iter().find(|c| c.start == clip.end()))
        .ok_or_else(|| AppError::bad("The next shot has to follow this one directly, on the same track"))
}

/// In each row, the first and last place that isn't background.
fn rows(picture: &[u8], plate: &[u8], w: usize, h: usize) -> [Option<(f64, f64)>; ROWS] {
    std::array::from_fn(|row| {
        let (top, bottom) = (row * h / ROWS, ((row + 1) * h / ROWS).max(row * h / ROWS + 1));
        let filled = |x: usize| {
            let count = (top..bottom)
                .filter(|y| {
                    let at = (y * w + x) * 3;
                    (0..3).any(|c| picture[at + c].abs_diff(plate[at + c]) > DIFFERENT)
                })
                .count();
            count * 5 >= (bottom - top) * 2
        };
        // the widest stretch, with small holes in it
        let (hole, mut best, mut now) = (w / 12, None::<(usize, usize)>, None::<(usize, usize)>);
        for x in (0..w).filter(|x| filled(*x)) {
            now = Some(match now {
                Some((from, to)) if x - to <= hole => (from, x),
                _ => (x, x),
            });
            if best.zip(now).is_none_or(|(b, n)| n.1 - n.0 >= b.1 - b.0) {
                best = now;
            }
        }
        best.filter(|(from, to)| to - from >= w / 25).map(|(from, to)| (from as f64 / w as f64, (to + 1) as f64 / w as f64))
    })
}

type Row = [Option<(f64, f64)>; ROWS];

/// The last time something goes all the way across.
fn crossing(seen: &[(i64, Row)], end: i64) -> std::result::Result<Pass, &'static str> {
    const NOTHING: &str = "Nothing crosses the whole picture in this shot. Something has to come in on one side and leave on the other, close to the camera. Use a wipe or push transition instead.";
    let middle = |of: &mut Vec<f64>| {
        of.sort_unstable_by(f64::total_cmp);
        of.get(of.len() / 2).copied()
    };
    // stretches in which something large is there
    let there = |row: &Row| row.iter().flatten().count() >= 3;
    let mut stretches: Vec<(usize, usize)> = Vec::new();
    for (i, _) in seen.iter().enumerate().filter(|(_, (_, r))| there(r)) {
        match stretches.last_mut() {
            Some((_, to)) if i - *to <= 2 => *to = i,
            _ => stretches.push((i, i)),
        }
    }
    let mut low = false;
    for (from, to) in stretches.into_iter().rev().filter(|(from, to)| to - from >= 2) {
        let side = |i: usize, first: bool| middle(&mut seen[i].1.iter().flatten().map(|(l, r)| if first { *l } else { *r }).collect()).unwrap_or(0.5);
        let right = if side(from, true) < 0.12 && side(to, false) > 0.88 {
            true
        } else if side(from, false) > 0.88 && side(to, true) < 0.12 {
            false
        } else {
            continue;
        };
        // seen as if it always went to the right
        let edge = |i: usize| -> [Option<f64>; ROWS] { seen[i].1.map(|r| r.map(|(l, r)| if right { l } else { 1.0 - r })) };
        let typical = |i: usize| middle(&mut edge(i).into_iter().flatten().collect()).unwrap_or(0.0);
        // it begins when the back edge leaves the side
        let first = (from..=to).rev().find(|i| typical(*i) < 0.03).unwrap_or(from);
        if to - first < 2 {
            continue;
        }
        let high = {
            let mut all: Vec<f64> = (first..=to).filter(|i| (0.1..0.8).contains(&typical(*i))).map(|i| edge(i).iter().flatten().count() as f64 / ROWS as f64).collect();
            middle(&mut all).unwrap_or(0.0)
        };
        if high < LEAST_HIGH {
            low = true;
            continue;
        }
        let mut edges: Vec<(i64, [f64; ROWS])> = Vec::new();
        let mut last = [0.0f64; ROWS];
        for i in first..=to {
            let now = filled(&edge(i));
            // what has been uncovered stays uncovered
            for (last, now) in last.iter_mut().zip(now) {
                *last = last.max(now);
            }
            edges.push((seen[i].0, if i == first { [0.0; ROWS] } else { last }));
        }
        let end = seen.get(to + 1).map_or(end, |(t, _)| *t);
        let speed = 1.0 / edges.len() as f64;
        return Ok(Pass { edges, end, right, high, speed });
    }
    Err(if low { "What passes here fills too little of the picture's height, so the old shot would show around it. Use a wipe or push transition in the same direction instead." } else { NOTHING })
}

/// Rows in which the object isn't seen take the edge of the rows beside them.
fn filled(edge: &[Option<f64>; ROWS]) -> [f64; ROWS] {
    let near = |i: usize| (0..ROWS).filter_map(|j| Some((i.abs_diff(j), edge[j]?))).min_by_key(|(d, _)| *d).map_or(0.0, |(_, e)| e);
    let mut known: Vec<f64> = edge.iter().flatten().copied().collect();
    known.sort_unstable_by(f64::total_cmp);
    let middle = known.get(known.len() / 2).copied().unwrap_or(0.0);
    // one row far off is a shadow or an arm, not the edge
    let raw: [f64; ROWS] = std::array::from_fn(|i| edge[i].unwrap_or_else(|| near(i)).clamp(middle - 0.07, middle + 0.07));
    std::array::from_fn(|i| {
        let (a, b) = (raw[i.saturating_sub(1)], raw[(i + 1).min(ROWS - 1)]);
        (a + 2.0 * raw[i] + b) / 4.0
    })
}

/// How the two sides of a cut fit together.
#[derive(Clone, Debug, Default)]
pub struct Join {
    /// The cut moves by this many frames.
    roll: i64,
    /// How far the head still jumps, as a percentage of the picture's height.
    apart: f64,
    /// How sharp the face stays in the middle, from 0 to 1.
    sharp: f64,
    /// The share of the picture that is elsewhere after the cut, as a percentage.
    jumps: f64,
}

impl Engine {
    /// What crosses the picture last in this shot.
    pub async fn find_pass(self: &Arc<Self>, id: u64) -> Result<Pass> {
        let _turn = seeing::turn().await;
        self.apart(move |engine| engine.pass(id)).await
    }

    fn pass(&self, id: u64) -> Result<Pass> {
        let (project, provider) = self.snapshot();
        let (sequence, clip) = find(&project, id).ok_or_else(on_a_picture_track)?;
        after(sequence, clip)?;
        let shape = project.source_size(clip.item).ok_or_else(on_a_picture_track)?;
        let look = |t: Tick| -> Result<(usize, usize, Vec<u8>)> {
            let image = render::render_item(&project, clip.item, clip.source_time_at(t), (WIDE as f32 / shape.0.max(1) as f32).min(1.0), &provider).ok_or_else(|| AppError::bad("This footage can't be read"))?;
            Ok((image.w, image.h, image.over_black_rgba8().chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect()))
        };
        let rate = sequence.settings.frame_rate;
        let from = rate.snap(clip.start.max(clip.end() - Tick((LOOK_BACK * TICKS_PER_SECOND) as i64)));
        let step = rate.tick_of(1).0.max(1);
        let times: Vec<Tick> = (0..).map(|i| from + Tick(i * step)).take_while(|t| *t < clip.end()).collect();
        let working = self.working("Looking for something that passes", true);
        let mut all = Vec::with_capacity(times.len());
        for (i, t) in times.iter().enumerate() {
            if seeing::stopped() {
                return Err(AppError::stopped());
            }
            all.push(look(*t)?);
            if i % 10 == 0 {
                working.at(i as f64 / times.len() as f64);
            }
        }
        let (Some(first), Some(last)) = (all.first(), all.last()) else { return Err(AppError::bad("This clip is empty")) };
        let (w, h) = (first.0, first.1);
        if moves(first, last) {
            return Err(AppError::bad("The camera moves in this shot, so what passes can't be told from the background. Use a wipe or push transition instead."));
        }
        let plates: Vec<&[u8]> = (0..PLATES.min(all.len())).map(|i| all[i * (all.len() - 1) / (PLATES.min(all.len()) - 1).max(1)].2.as_slice()).collect();
        let plate: Vec<u8> = (0..w * h * 3)
            .into_par_iter()
            .map(|i| {
                let mut seen: Vec<u8> = plates.iter().map(|p| p[i]).collect();
                seen.sort_unstable();
                seen[seen.len() / 2]
            })
            .collect();
        let seen: Vec<(i64, Row)> = all.par_iter().zip(&times).map(|((_, _, px), t)| (t.0, rows(px, &plate, w, h))).collect();
        crossing(&seen, clip.end().0).map_err(AppError::bad)
    }

    /// The best moment near a cut to go from one take of a face to the next.
    pub async fn find_join(self: &Arc<Self>, id: u64, frames: i64) -> Result<Join> {
        if !(2..=30).contains(&frames) {
            return Err(AppError::bad("The smooth cut can be 2 to 30 frames long"));
        }
        let _turn = seeing::turn().await;
        self.apart(move |engine| engine.join(id, frames)).await
    }

    fn join(&self, id: u64, frames: i64) -> Result<Join> {
        /// How far the cut may move, in seconds.
        const REACH: f64 = 0.4;
        const TRIED: usize = 3;
        let (project, provider) = self.snapshot();
        let (sequence, one) = find(&project, id).ok_or_else(on_a_picture_track)?;
        let two = after(sequence, one)?;
        let rate = sequence.settings.frame_rate;
        let (cut, frame) = (one.end(), rate.tick_of(1).0.max(1));
        let spare = Tick((frames / 2 + 1) * frame);
        // both sides need pictures beyond the cut
        let there = |clip: &TrackItem, t: Tick| {
            let at = clip.source_time_at(t);
            at >= Tick(0) && project.item(clip.item).is_some_and(|i| i.duration().0 == 0 || at.0 < i.duration().0)
        };
        let reach = ((REACH * TICKS_PER_SECOND) as i64 / frame).max(2);
        let fits = |d: &i64| {
            let at = cut + Tick(d * frame);
            at - spare > one.start && at + spare < two.end() && there(one, at + spare) && there(two, at - spare)
        };
        let places: Vec<i64> = (-reach..=reach).filter(fits).collect();
        if places.is_empty() {
            return Err(AppError::bad("Both shots need a few spare pictures beyond the cut. Shorten one of them a little first."));
        }
        let look = |clip: &TrackItem, t: Tick| -> Result<(Image, Option<Face>)> {
            let shape = project.source_size(clip.item).ok_or_else(on_a_picture_track)?;
            let image = render::render_item(&project, clip.item, clip.source_time_at(t), (640.0 / shape.0.max(shape.1).max(1) as f32).min(1.0), &provider).ok_or_else(|| AppError::bad("This footage can't be read"))?;
            let face = seeing::faces(&image)?.into_iter().next();
            Ok((image, face))
        };
        let working = self.working("Finding the best moment for the cut", true);
        let mut tried: Vec<(f64, i64, Side, Side)> = Vec::new();
        for (i, d) in places.iter().enumerate() {
            if seeing::stopped() {
                return Err(AppError::stopped());
            }
            let at = cut + Tick(d * frame);
            if let ((a, Some(fa)), (b, Some(fb))) = (look(one, at - Tick(frame))?, look(two, at)?)
                && (a.w, a.h) == (b.w, b.h)
            {
                let (a, b) = (Side::new(a, fa), Side::new(b, fb));
                // a moved cut needs a reason
                tried.push((a.unlike(&b) + d.abs() as f64 * 0.0004, *d, a, b));
            }
            working.at(i as f64 / places.len() as f64);
        }
        if tried.is_empty() {
            return Err(AppError::bad("This works on a face that is seen on both sides of the cut, in footage of the same size. Hide the cut with a punch-in or another shot instead."));
        }
        tried.sort_by(|a, b| a.0.total_cmp(&b.0));
        tried.truncate(TRIED);
        let best = tried
            .iter()
            .map(|(_, d, a, b)| Join { roll: *d, apart: round(a.apart(b) * 100.0), sharp: round(a.halfway(b)), jumps: round(a.jumps(b) * 100.0) })
            .max_by(|a, b| (a.sharp - a.apart * 0.05 - a.jumps * 0.05).total_cmp(&(b.sharp - b.apart * 0.05 - b.jumps * 0.05)))
            .unwrap_or_default();
        if best.apart > 6.0 {
            return Err(AppError::bad(format!("The head is in another place after the cut ({}% of the picture's height), so a smooth cut would look strange. Hide it with a punch-in or another shot instead.", best.apart)));
        }
        Ok(best)
    }
}

/// Whether the background is somewhere else in the last picture.
pub fn moves(first: &(usize, usize, Vec<u8>), last: &(usize, usize, Vec<u8>)) -> bool {
    let gray = |p: &(usize, usize, Vec<u8>)| Prepared::new(Gray::from_rgba8(p.0, p.1, &p.2.chunks_exact(3).flat_map(|c| [c[0], c[1], c[2], 255]).collect::<Vec<u8>>()));
    let (w, h) = (first.0 as f64, first.1 as f64);
    let all = [Vec2::new(4.0, 4.0), Vec2::new(w - 4.0, 4.0), Vec2::new(w - 4.0, h - 4.0), Vec2::new(4.0, h - 4.0)];
    track_step(&gray(first), &gray(last), &all, TrackMethod::PositionScaleRotation).filter(|s| s.inliers >= 8 && s.inliers * 2 >= s.tracked).is_some_and(|s| {
        let far = all.iter().any(|p| {
            let to = s.transform.apply(*p);
            (to.x - p.x).hypot(to.y - p.y) > w * 0.01
        });
        // what walks through the picture can be tracked too: only when the whole picture fits
        // better in the new place did the camera move
        far && apart(first, last, |p| s.transform.apply(p)) < apart(first, last, |p| p) * 0.75
    })
}

/// How different most of the picture is when each place is looked for somewhere else.
fn apart(first: &(usize, usize, Vec<u8>), last: &(usize, usize, Vec<u8>), to: impl Fn(Vec2) -> Vec2) -> f64 {
    let (w, h) = (first.0, first.1);
    let light = |p: &[u8], i: usize| i32::from(p[i * 3]) + i32::from(p[i * 3 + 1]) + i32::from(p[i * 3 + 2]);
    let mut off: Vec<i32> = (0..w * h)
        .filter_map(|i| {
            let at = to(Vec2::new((i % w) as f64 + 0.5, (i / w) as f64 + 0.5));
            let there = at.x >= 0.0 && at.y >= 0.0 && at.x < last.0 as f64 && at.y < last.1 as f64;
            there.then(|| (light(&first.2, i) - light(&last.2, at.y as usize * last.0 + at.x as usize)).abs())
        })
        .collect();
    off.sort_unstable();
    // the middle half: neither what passes nor the empty wall
    let part = &off[off.len() / 4..off.len() * 3 / 4];
    f64::from(part.iter().sum::<i32>()) / part.len().max(1) as f64
}

/// One side of a cut.
struct Side {
    image: Image,
    gray: Gray,
    face: Face,
}

impl Side {
    fn new(image: Image, face: Face) -> Self {
        Self { gray: Gray::from_rgba8(image.w, image.h, &image.over_black_rgba8()), image, face }
    }

    /// How far the head jumps, with its size, as a part of the height.
    fn apart(&self, other: &Self) -> f64 {
        let wide = self.gray.w as f64 / self.gray.h.max(1) as f64;
        ((self.face.x - other.face.x) * wide).hypot(self.face.y - other.face.y) + (self.face.height - other.face.height).abs() / 2.0
    }

    /// The part of the picture that looks clearly different, like a hand in another place.
    fn jumps(&self, other: &Self) -> f64 {
        let clear = self.gray.px.iter().zip(&other.gray.px).filter(|(a, b)| (*a - *b).abs() > 0.2).count();
        clear as f64 / self.gray.px.len().max(1) as f64
    }

    /// 0 for the same picture. The face counts most, mouth and eyes included.
    fn unlike(&self, other: &Self) -> f64 {
        let patch = |side: &Self, x: f64, y: f64| {
            let f = side.face;
            side.gray.sample(((f.x + x * f.width * 0.6) * side.gray.w as f64) as f32, ((f.y + y * f.height * 0.6) * side.gray.h as f64) as f32)
        };
        const FINE: i32 = 24;
        let mut face = 0.0;
        for j in -FINE..=FINE {
            for i in -FINE..=FINE {
                let (x, y) = (f64::from(i) / f64::from(FINE), f64::from(j) / f64::from(FINE));
                face += f64::from((patch(self, x, y) - patch(other, x, y)).abs());
            }
        }
        let face = face / f64::from((2 * FINE + 1) * (2 * FINE + 1));
        let all = self.gray.px.iter().zip(&other.gray.px).map(|(a, b)| f64::from((a - b).abs())).sum::<f64>() / self.gray.px.len().max(1) as f64;
        self.apart(other) * 2.0 + face + all + self.jumps(other) * 2.0
    }

    /// How sharp the face is in the middle of the blend, compared with both sides.
    fn halfway(&self, other: &Self) -> f64 {
        let middle = Self::new(flow::interpolate(&self.image, &other.image, 0.5), self.face);
        let detail = |side: &Self, face: &Face| {
            let g = &side.gray;
            let (x0, x1) = (((face.x - face.width / 2.0) * g.w as f64).max(1.0) as usize, (((face.x + face.width / 2.0) * g.w as f64) as usize).min(g.w - 2));
            let (y0, y1) = (((face.y - face.height / 2.0) * g.h as f64).max(1.0) as usize, (((face.y + face.height / 2.0) * g.h as f64) as usize).min(g.h - 2));
            let mut sum = 0.0;
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let at = |x: usize, y: usize| f64::from(g.px[y * g.w + x]);
                    sum += (4.0 * at(x, y) - at(x - 1, y) - at(x + 1, y) - at(x, y - 1) - at(x, y + 1)).powi(2);
                }
            }
            sum
        };
        let sides = (detail(self, &self.face) * detail(other, &other.face)).sqrt();
        (detail(&middle, &self.face) / sides.max(1e-9)).sqrt().min(1.0)
    }
}

/// The clip after this one on its track.
fn next(s: &mut Session, clip: &Clip) -> Step<Clip> {
    clips(s, "video")?.into_iter().find(|c| c.track == clip.track && c.start == clip.start + clip.length).ok_or_else(|| refuse("The next shot has to follow this one directly, on the same track"))
}

/// A track right above this clip that is empty from `from` to `to`. Makes one if there is none.
pub fn track_above(s: &mut Session, clip: &Clip, from: i64, to: i64) -> Step<String> {
    let above = clip.track + 1;
    let tracks = s.active_sequence().ok_or(EngineError::NoSequence)?.video_tracks.len();
    let taken = above >= tracks || clips(s, "video")?.iter().any(|c| c.track == above && c.start < to && c.start + c.length > from);
    if taken {
        s.execute("sequence.addTracks", json!({"video": 1, "videoAfter": format!("V{above}")}))?;
    }
    Ok(format!("V{}", above + 1))
}

/// The end of the shot moves one track up, over the start of the next one, and only what lies
/// ahead of the passing object stays of it.
pub fn object_wipe(s: &mut Session, id: u64, pass: &Pass) -> Step<Value> {
    let clip = chosen(s, &[id])?.remove(0);
    let following = next(s, &clip)?;
    let frame = s.sequence_rate().tick_of(1).0.max(1);
    let begin = pass.edges.first().ok_or_else(|| refuse("Nothing passes in this shot"))?.0.max(clip.start + 2 * frame);
    if following.length <= pass.end - begin {
        return Err(refuse("The next shot is shorter than the moment in which the object passes. Make it longer first."));
    }
    let (w, h) = s.project.source_size(ItemId(clip.item)).ok_or_else(|| refuse("This clip has no picture"))?;
    let (w, h) = (f64::from(w), f64::from(h));
    // far enough that nothing later on that track gets in the way when everything moves forward
    let above = track_above(s, &clip, clip.start, clip.start + clip.length + (pass.end - begin))?;
    let copied = s.execute("timeline.move", json!({"moves": [{"clip": id, "track": above, "time": clip.start}], "copy": true, "linked": false}))?;
    let copy = copied["copied"][0].as_u64().ok_or_else(|| refuse("The clip could not be copied"))?;
    let end = clip.start + clip.length;
    if pass.end < end {
        s.execute("timeline.trim", json!({"clip": copy, "edge": "out", "mode": "regular", "delta": pass.end - end, "linked": false}))?;
    }
    s.execute("timeline.trim", json!({"clip": copy, "edge": "in", "mode": "regular", "delta": begin - clip.start, "linked": false}))?;
    s.edit("Follow the passing object", |project, state| {
        let sequence = state.active_sequence.and_then(|q| project.sequence_mut(q)).ok_or(EngineError::NoSequence)?;
        let item = sequence.video_tracks.iter_mut().flat_map(|t| &mut t.items).find(|c| c.id.0 == copy).ok_or_else(|| refuse("There is no such clip"))?;
        let times: Vec<Tick> = pass.edges.iter().map(|(t, _)| item.effect_time_at(Tick(*t))).collect();
        let last = item.effect_time_at(Tick(pass.end));
        let opacity = item.effects.iter_mut().find(|e| e.effect == "opacity").ok_or_else(|| refuse("This clip can't be masked"))?;
        let mut mask = Mask::new("Passing object", ahead(&pass.edges[0].1, pass.right, w, h));
        mask.feather.value = ParamValue::Float((pass.speed * w * 0.3).clamp(h * 0.006, h * 0.05));
        for (t, (_, edges)) in times.iter().zip(&pass.edges) {
            mask.path.put_keyframe(*t, ParamValue::Path(ahead(edges, pass.right, w, h)));
        }
        mask.path.put_keyframe(last, ParamValue::Path(ahead(&[1.0; ROWS], pass.right, w, h)));
        opacity.masks.push(mask);
        Ok(())
    })?;
    let stayed = close_up(s, &clip, end - begin)?;
    let mut done = json!({"clip": copy, "next": following.id, "start": round(begin as f64 / TICKS_PER_SECOND), "seconds": round((pass.end - begin) as f64 / TICKS_PER_SECOND), "coversPercent": (pass.high * 100.0).round()});
    if stayed > 0 {
        done["note"] = json!(format!("The next shot starts {:.2} s earlier. {stayed} {} with music, voice or titles that run over the cut stayed in place: check that they still fit.", (end - begin) as f64 / TICKS_PER_SECOND, if stayed == 1 { "track" } else { "tracks" }));
    }
    Ok(done)
}

/// Make room of `by` ticks after a shot. Tells on how many tracks something runs over the cut.
pub fn make_room(s: &mut Session, clip: &Clip, by: i64) -> Step<usize> {
    let end = clip.start + clip.length;
    let mut moves = Vec::new();
    let mut over = 0;
    for (kind, name) in [("video", "V"), ("audio", "A")] {
        let all = clips(s, kind)?;
        moves.extend(all.iter().filter(|c| c.start >= end).map(|c| json!({"clip": c.id, "track": format!("{name}{}", c.track + 1), "time": c.start + by})));
        over += all.iter().filter(|c| c.start < end && c.start + c.length > end).count();
    }
    if !moves.is_empty() {
        s.execute("timeline.move", json!({"moves": moves, "linked": false}))?;
    }
    Ok(over)
}

/// End a shot earlier by `by` ticks, and let what comes later follow. Music, a voice-over or a
/// title that runs over the cut stays where it is. Tells how many tracks stayed.
fn close_up(s: &mut Session, clip: &Clip, by: i64) -> Step<usize> {
    let end = clip.start + clip.length;
    // the sound of the shot and of the next ones goes with the picture, also when it starts or
    // ends a little beside the cut
    let (mine, theirs): (Vec<u64>, Vec<u64>) = {
        let sequence = s.active_sequence().ok_or(EngineError::NoSequence)?;
        let sound = |later: bool| -> Vec<u64> {
            let links: Vec<_> = sequence.video_tracks.get(clip.track).into_iter().flat_map(|t| &t.items).filter(|c| if later { c.start.0 >= end } else { c.id.0 == clip.id }).filter_map(|c| c.link).collect();
            sequence.audio_tracks.iter().flat_map(|t| &t.items).filter(|c| c.link.is_some_and(|l| links.contains(&l))).map(|c| c.id.0).collect()
        };
        (sound(false), sound(true))
    };
    let mut moves = Vec::new();
    let mut stay = 0;
    for kind in ["video", "audio"] {
        let all = clips(s, kind)?;
        for track in 0..=all.iter().map(|c| c.track).max().unwrap_or(0) {
            let on: Vec<&Clip> = all.iter().filter(|c| c.track == track).collect();
            let after = |c: &Clip| c.start >= end || theirs.contains(&c.id);
            let later: Vec<&&Clip> = on.iter().filter(|c| after(c)).collect();
            // what the trim below makes shorter isn't in the way
            let own = |c: &Clip| c.id == clip.id || mine.contains(&c.id);
            let over = on.iter().any(|c| c.start < end && c.start + c.length > end && !own(c) && !after(c));
            stay += usize::from(over);
            let Some(first) = later.iter().map(|c| c.start).min() else { continue };
            let free = on.iter().filter(|c| !own(c) && !after(c)).all(|c| c.start + c.length <= first - by);
            if free {
                moves.extend(later.iter().map(|c| json!({"clip": c.id, "track": format!("{}{}", if kind == "video" { "V" } else { "A" }, track + 1), "time": c.start - by})));
            } else if later.iter().any(|c| theirs.contains(&c.id)) {
                return Err(refuse("The sound of one of these shots runs over the cut. Move it to a track of its own first."));
            } else {
                stay += usize::from(!over);
            }
        }
    }
    s.execute("timeline.trim", json!({"clip": clip.id, "edge": "out", "mode": "regular", "delta": -by}))?;
    s.execute("timeline.move", json!({"moves": moves, "linked": false}))?;
    Ok(stay)
}

/// The part of the picture that the object has not passed yet, in pixels of the footage.
fn ahead(edges: &[f64; ROWS], right: bool, w: f64, h: f64) -> MaskPath {
    // slightly inside the object, never behind it
    const INSIDE: f64 = 0.012;
    let far = 0.2 * w;
    let x = |edge: f64| {
        // beyond the side, so that a soft edge doesn't show there
        let at = if edge <= 0.0 { -far } else if edge >= 1.0 { w + far } else { (edge + INSIDE) * w };
        if right { at } else { w - at }
    };
    let side = if right { w + 1.5 * far } else { -1.5 * far };
    let mut points = vec![Vec2::new(side, -far), Vec2::new(x(edges[0]), -far)];
    points.extend(edges.iter().enumerate().map(|(i, e)| Vec2::new(x(*e), (i as f64 + 0.5) / ROWS as f64 * h)));
    points.push(Vec2::new(x(edges[ROWS - 1]), h + far));
    points.push(Vec2::new(side, h + far));
    MaskPath::polygon(&points)
}

/// Move the cut to the best moment, and let one take flow into the other. The sound stays.
pub fn smooth_cut(s: &mut Session, id: u64, frames: i64, join: &Join) -> Step<Value> {
    let clip = chosen(s, &[id])?.remove(0);
    let following = next(s, &clip)?;
    if join.roll != 0 {
        s.execute("timeline.roll", json!({"left": id, "right": following.id, "deltaFrames": join.roll, "followLinks": false}))?;
    }
    s.execute("sequence.applyVideoTransition", json!({"clip": id, "edge": "out", "effect": "morph_cut", "frames": frames}))?;
    let cut = clip.start + clip.length + s.sequence_rate().tick_of(1).0 * join.roll;
    let mut done = json!({"clip": id, "next": following.id, "cutAt": round(cut as f64 / TICKS_PER_SECOND), "movedFrames": join.roll, "headJumpsPercent": join.apart, "sharpPercent": (join.sharp * 100.0).round(), "elsewherePercent": join.jumps});
    if join.jumps > 1.0 {
        done["warning"] = json!("Hands or something else are in another place after the cut, and may show double for a moment. Look at it closely. A closer punch-in on both shots leaves the hands out.");
    } else if join.sharp < 0.6 {
        done["warning"] = json!("The face gets soft in the middle. Look at it closely. If it shows, take the transition off and use a punch-in or another shot.");
    }
    Ok(done)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A video of stills, one second each on V1, in a folder of its own.
    pub fn stills(name: &str, seconds: &[i64]) -> (Session, Vec<u64>, u64) {
        let dir = std::env::temp_dir().join(format!("vframes-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("still.png");
        image::RgbImage::from_fn(320, 180, |x, y| image::Rgb([x as u8, y as u8, 90])).save(&path).unwrap();
        let mut s = Session::default();
        s.execute("file.newSequence", json!({"name": "Test", "width": 1280, "height": 720, "fps": 25})).unwrap();
        let item = crate::materials::import(&mut s, &path, crate::materials::Kind::Image).unwrap()["item"].as_u64().unwrap();
        let mut at = 0;
        let ids = seconds
            .iter()
            .map(|long| {
                let long = long * TICKS_PER_SECOND as i64;
                let id = s.execute("timeline.place", json!({"item": item, "track": "V1", "time": at, "duration": long})).unwrap()["clips"][0].as_u64().unwrap();
                at += long;
                id
            })
            .collect();
        (s, ids, item)
    }

    pub fn title(s: &mut Session, track: usize, start: f64, seconds: f64) -> u64 {
        s.execute("graphics.newText", json!({"text": "Hi", "track": track, "time": crate::design::ticks(start), "seconds": seconds, "newClip": true})).unwrap();
        clips(s, "video").unwrap().into_iter().filter(|c| c.track == track).max_by_key(|c| c.id).unwrap().id
    }

    pub fn at(s: &mut Session, id: u64) -> (usize, f64, f64) {
        let c = clips(s, "video").unwrap().into_iter().find(|c| c.id == id).unwrap();
        (c.track, round(c.start as f64 / TICKS_PER_SECOND), round(c.length as f64 / TICKS_PER_SECOND))
    }

    /// Someone who fills these rows, from one side to the other in 20 frames.
    fn walk(high: usize, right: bool) -> Vec<(i64, Row)> {
        (0..40)
            .map(|i| {
                let left = (f64::from(i) - 10.0) / 20.0 * 1.3 - 0.3;
                let (from, to) = (left.max(0.0), (left + 0.3).min(1.0));
                let seen = (to - from > 0.04).then_some(if right { (from, to) } else { (1.0 - to, 1.0 - from) });
                (i64::from(i), std::array::from_fn(|row| if row >= ROWS - high { seen } else { None }))
            })
            .collect()
    }

    #[test]
    fn what_crosses_the_picture_is_found_in_both_directions() {
        for right in [true, false] {
            let pass = crossing(&walk(ROWS, right), 40).unwrap();
            assert_eq!((pass.right, pass.high), (right, 1.0));
            assert!(pass.edges.windows(2).all(|w| (0..ROWS).all(|r| w[1].1[r] >= w[0].1[r])), "what is uncovered stays uncovered");
            assert!((10..16).contains(&pass.edges[0].0) && (28..32).contains(&pass.end), "{} to {}", pass.edges[0].0, pass.end);
        }
        assert!(crossing(&walk(5, true), 40).unwrap_err().contains("too little"));
        // someone who comes in and stays doesn't cross
        assert!(crossing(&walk(ROWS, true)[..24], 24).unwrap_err().contains("Nothing crosses"));
    }

    #[test]
    fn a_camera_moves_and_a_passer_by_does_not_move_it() {
        const WIDTH: usize = 320;
        // a wall with patches, and someone dark in front of it
        let wall = |shift: usize, person: Option<usize>| {
            let px = (0..180 * WIDTH)
                .flat_map(|i| {
                    let (x, y) = (i % WIDTH + shift, i / WIDTH);
                    let patch = ((x / 13 * 7919 + y / 11 * 104_729) % 97 * 2 + 40) as u8;
                    let there = person.is_some_and(|p| (p..p + 90).contains(&(i % WIDTH)) && y > 20);
                    if there { [(x % 9 * 6) as u8, (y % 7 * 7) as u8, 20] } else { [patch, patch / 2 + 60, 200 - patch / 2] }
                })
                .collect();
            (WIDTH, 180, px)
        };
        assert!(moves(&wall(0, None), &wall(12, None)));
        assert!(moves(&wall(0, Some(40)), &wall(12, Some(60))));
        assert!(!moves(&wall(0, None), &wall(0, None)));
        assert!(!moves(&wall(0, Some(40)), &wall(0, Some(150))));
    }

    #[test]
    fn an_object_wipe_pulls_the_next_shot_forward_and_leaves_the_music_alone() {
        let (mut s, ids, _) = stills("wipe", &[4, 6]);
        let (over, later) = (title(&mut s, 1, 3.0, 4.0), title(&mut s, 2, 8.0, 1.0));
        let frame = s.sequence_rate().tick_of(1).0;
        let edges = (0..=10).map(|i| ((50 + i) * frame, [i as f64 / 10.0; ROWS])).collect();
        let done = object_wipe(&mut s, ids[0], &Pass { edges, end: 61 * frame, right: true, high: 0.9, speed: 0.1 }).unwrap();
        let copy = done["clip"].as_u64().unwrap();
        assert_eq!((at(&mut s, ids[0]), at(&mut s, ids[1])), ((0, 0.0, 2.0), (0, 2.0, 6.0)));
        assert_eq!(at(&mut s, copy), (1, 2.0, 0.44));
        assert_eq!((at(&mut s, over).1, at(&mut s, later).1), (3.0, 6.0));
        assert!(done["note"].is_string());
        let sequence = s.active_sequence().unwrap();
        let masks = &sequence.video_tracks[1].items[0].effects.iter().find(|e| e.effect == "opacity").unwrap().masks;
        assert_eq!((masks.len(), masks[0].path.keyframes.len()), (1, 12));
    }

    #[test]
    fn a_smooth_cut_moves_only_the_cut() {
        let (mut s, ids, _) = stills("smooth", &[2, 2]);
        let done = smooth_cut(&mut s, ids[0], 8, &Join { roll: 5, apart: 0.5, sharp: 0.9, jumps: 0.1 }).unwrap();
        assert_eq!((done["cutAt"].as_f64(), done["warning"].is_null()), (Some(2.2), true));
        assert_eq!((at(&mut s, ids[0]), at(&mut s, ids[1])), ((0, 0.0, 2.2), (0, 2.2, 1.8)));
        assert_eq!(s.active_sequence().unwrap().video_tracks[0].transitions.len(), 1);
    }
}
