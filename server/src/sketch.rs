//! Shapes that look drawn by hand: an outline that is drawn twice and shading made of pen strokes.
//! The way of drawing comes from rough (https://github.com/rough-stuff/rough); the code is our own.
//! A drawing comes from its seed alone, never from real chance, so preview and export are the same.

use std::f64::consts::{PI, TAU};

use filmcraft_engine::Session;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::design::{Area, Graphic, Stage, When, color};
use crate::recipes::{Step, refuse};

type Point = [f64; 2];

/// Strokes lean like those of a right-handed person.
const LEAN: f64 = -41.0 * PI / 180.0;
/// More separate strokes than this would make every frame slow.
const MOST_STROKES: usize = 40;
const MOST_LINES: f64 = 80.0;
const MOST_DOTS: f64 = 600.0;
/// Dots appear in this many groups, one after another.
const DOT_GROUPS: usize = 8;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Form {
    Box,
    Circle,
    Line,
    Arrow,
    Polygon,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Shading {
    #[default]
    Lines,
    Crossed,
    Zigzag,
    Dots,
    Solid,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Sketch {
    shape: Form,
    /// For a box and a circle.
    area: Option<Area>,
    /// For a line, an arrow and a polygon: across and down in the picture, from 0 to 1.
    #[serde(default)]
    points: Vec<Point>,
    color: Option<String>,
    /// The colour of the shading. Without it, there is none.
    fill: Option<String>,
    #[serde(default)]
    shading: Shading,
    /// From 0, neat, to 3, wild.
    wobble: Option<f64>,
    /// The same number gives the same drawing.
    seed: Option<u64>,
    /// How long the pen takes, in seconds. 0 shows the whole drawing.
    draw: Option<f64>,
    #[serde(flatten)]
    when: When,
}

/// Numbers that look like chance but always come out the same (splitmix64).
pub struct Hand(pub u64);

impl Hand {
    /// From -1 to 1.
    pub fn shake(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 52) as f64 - 1.0
    }
}

/// What is to be drawn, in pixels.
enum Subject {
    /// Through these points, with an arrowhead or not.
    Open(Vec<Point>, bool),
    Polygon(Vec<Point>),
    Circle { centre: Point, radius: Point },
}

/// How to draw: the size of one pixel of a 1080p picture, and how unsteady the hand is.
#[derive(Clone, Copy)]
struct Style {
    unit: f64,
    wobble: f64,
}

fn between(a: Point, b: Point, k: f64) -> Point {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k]
}

fn far(a: Point, b: Point) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

fn length(points: &[Point]) -> f64 {
    points.windows(2).map(|p| far(p[0], p[1])).sum()
}

fn inside(shape: &[Point], p: Point) -> bool {
    let mut last = shape[shape.len() - 1];
    let mut odd = false;
    for &next in shape {
        if (next[1] > p[1]) != (last[1] > p[1]) && p[0] < (last[0] - next[0]) * (p[1] - next[1]) / (last[1] - next[1]) + next[0] {
            odd = !odd;
        }
        last = next;
    }
    odd
}

/// Whether the way from one place to another goes over the edge of a shape.
fn crosses(edge: &[Point], from: Point, to: Point) -> bool {
    let side = |a: Point, b: Point, p: Point| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]) > 0.0;
    edge.iter().zip(edge.iter().cycle().skip(1)).any(|(a, b)| side(from, to, *a) != side(from, to, *b) && side(*a, *b, from) != side(*a, *b, to))
}

/// One line by hand: the ends miss a little, and it bends in the middle.
fn unsteady(a: Point, b: Point, style: Style, hand: &mut Hand) -> Vec<Point> {
    const PIECES: usize = 13;
    let long = far(a, b).max(1e-6);
    let miss = (4.0 * style.unit).min(long * 0.05) * style.wobble;
    let mut near = |p: Point| [p[0] + hand.shake() * miss, p[1] + hand.shake() * miss];
    let (a, b) = (near(a), near(b));
    let bend = hand.shake() * (6.0 * style.unit).min(long * 0.015) * style.wobble;
    let across = [-(b[1] - a[1]) / long, (b[0] - a[0]) / long];
    (0..=PIECES)
        .map(|i| {
            let k = i as f64 / PIECES as f64;
            let p = between(a, b, k);
            let out = (k * PI).sin() * bend;
            [p[0] + across[0] * out, p[1] + across[1] * out]
        })
        .collect()
}

impl Subject {
    /// The outline, once around. The pen never leaves the picture.
    fn outline(&self, style: Style, hand: &mut Hand) -> Vec<Point> {
        match self {
            Self::Open(points, arrow) => {
                let mut line: Vec<Point> = points.windows(2).flat_map(|p| unsteady(p[0], p[1], style, hand)).collect();
                let tip = points[points.len() - 1];
                if *arrow && let Some(before) = points.iter().rev().find(|p| far(**p, tip) > style.unit) {
                    let long = far(*before, tip);
                    let head = (45.0 * style.unit).min(length(points) * 0.35);
                    let (x, y) = ((before[0] - tip[0]) / long, (before[1] - tip[1]) / long);
                    let (sin, cos) = 0.55f64.sin_cos();
                    let side = |turn: f64| [tip[0] + (x * cos - y * sin * turn) * head, tip[1] + (y * cos + x * sin * turn) * head];
                    let tip = line[line.len() - 1];
                    line.extend(unsteady(tip, side(1.0), style, hand));
                    line.push(tip);
                    line.extend(unsteady(tip, side(-1.0), style, hand));
                }
                line
            }
            Self::Polygon(corners) => {
                let next = corners.iter().cycle().skip(1);
                corners.iter().zip(next).flat_map(|(a, b)| unsteady(*a, *b, style, hand)).collect()
            }
            Self::Circle { centre, radius } => {
                const PIECES: usize = 64;
                // a little more than once around, so that the ends pass each other
                let round = if style.wobble > 0.0 { 6.7 } else { TAU };
                let from = -PI / 2.0 + hand.shake() * 0.6;
                let loose = (5.0 * style.unit / radius[0].min(radius[1])).min(0.06) * style.wobble;
                let (one, two, drift) = (hand.shake() * PI, hand.shake() * PI, hand.shake() * loose);
                (0..=PIECES)
                    .map(|i| {
                        let k = i as f64 / PIECES as f64;
                        let at = from + round * k;
                        let r = 1.0 + drift * (k - 0.5) + loose * 0.5 * ((at + one).sin() + 0.6 * (2.0 * at + two).sin());
                        [centre[0] + at.cos() * radius[0] * r, centre[1] + at.sin() * radius[1] * r]
                    })
                    .collect()
            }
        }
    }

    /// The exact edge around what can be shaded.
    fn edge(&self) -> Option<Vec<Point>> {
        match self {
            Self::Open(..) => None,
            Self::Polygon(corners) => Some(corners.clone()),
            Self::Circle { centre, radius } => Some((0..64).map(|i| { let at = f64::from(i) * TAU / 64.0; [centre[0] + at.cos() * radius[0], centre[1] + at.sin() * radius[1]] }).collect()),
        }
    }
}

/// Slanted lines from edge to edge, joined into as few strokes as the shape allows. Where a join
/// would leave the shape, such as between two teeth of a comb, a new stroke begins.
fn hatch(edge: &[Point], lean: f64, zigzag: bool, style: Style, hand: &mut Hand) -> Vec<Vec<Point>> {
    struct Stroke {
        points: Vec<Point>,
        row: usize,
        /// Whether it ended on the far side of its row.
        far_side: bool,
    }
    let unit = style.unit;
    let (sin, cos) = lean.sin_cos();
    let along = |p: Point| p[0] * cos + p[1] * sin;
    let down = |p: Point| p[1] * cos - p[0] * sin;
    let place = |t: f64, row: f64| [t * cos - row * sin, t * sin + row * cos];
    let (top, bottom) = edge.iter().map(|p| down(*p)).fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)));
    let usual = if zigzag { 11.0 } else { 16.0 };
    let gap = (usual * unit).min((bottom - top) / 5.0).max(5.0 * unit).max((bottom - top) / MOST_LINES);
    let mut strokes: Vec<Stroke> = Vec::new();
    let mut row = 0;
    loop {
        let level = top + gap * (row as f64 + 0.5);
        if level >= bottom {
            break;
        }
        let mut hits: Vec<f64> = Vec::new();
        for (i, a) in edge.iter().enumerate() {
            let b = edge[(i + 1) % edge.len()];
            let (from, to) = (down(*a), down(b));
            if (from <= level) != (to <= level) {
                hits.push(along(*a) + (along(b) - along(*a)) * (level - from) / (to - from));
            }
        }
        hits.sort_by(f64::total_cmp);
        for pair in hits.chunks_exact(2) {
            let margin = 3.0 * unit;
            // a hand stops a little early, never outside
            let mut early = || margin + (hand.shake() + 1.0) * 1.5 * unit * style.wobble;
            let (left, right) = (pair[0] + early(), pair[1] - early());
            if right - left < 3.0 * unit {
                continue;
            }
            let ends = [place(left, level), place(right, level)];
            let joins = |s: &Stroke| {
                let to = ends[usize::from(s.far_side != zigzag)];
                let from = s.points[s.points.len() - 1];
                s.row + 1 == row && inside(edge, between(from, to, 0.5)) && !crosses(edge, from, to)
            };
            let at = strokes.iter().position(joins).unwrap_or_else(|| {
                strokes.push(Stroke { points: vec![ends[0]], row, far_side: false });
                strokes.len() - 1
            });
            let stroke = &mut strokes[at];
            let begins = stroke.points.len() == 1;
            let mut goals = Vec::new();
            if begins {
                goals.push(ends[1]);
            } else if zigzag {
                goals.push(ends[usize::from(!stroke.far_side)]);
            } else {
                goals.extend([ends[usize::from(stroke.far_side)], ends[usize::from(!stroke.far_side)]]);
            }
            for goal in goals {
                let from = stroke.points[stroke.points.len() - 1];
                let long = far(from, goal).max(1e-6);
                let pieces = (long / (70.0 * unit)).ceil().clamp(1.0, 10.0) as usize;
                let bend = hand.shake() * (2.0 * unit).min(long * 0.01) * style.wobble;
                for i in 1..=pieces {
                    let k = i as f64 / pieces as f64;
                    let straight = between(from, goal, k);
                    let out = (k * PI).sin() * bend / long;
                    let bent = [straight[0] - (goal[1] - from[1]) * out, straight[1] + (goal[0] - from[0]) * out];
                    stroke.points.push(if inside(edge, bent) { bent } else { straight });
                }
            }
            stroke.far_side = begins || !stroke.far_side;
            stroke.row = row;
        }
        row += 1;
    }
    strokes.into_iter().map(|s| s.points).collect()
}

/// Dots in rows, in a few groups. Each group is one closed outline: from dot to dot and the same way
/// back, so the way between them has no width and stays unseen.
fn dots(edge: &[Point], style: Style, hand: &mut Hand) -> Vec<Vec<Point>> {
    let unit = style.unit;
    let low = |i: usize| edge.iter().map(|p| p[i]).fold(f64::MAX, f64::min);
    let high = |i: usize| edge.iter().map(|p| p[i]).fold(f64::MIN, f64::max);
    let (left, top, right, bottom) = (low(0), low(1), high(0), high(1));
    let gap = (20.0 * unit).min((right - left).min(bottom - top) / 3.0).max(9.0 * unit).max(((right - left) * (bottom - top) / MOST_DOTS).sqrt());
    let size = gap * 0.17;
    let mut found = Vec::new();
    let mut y = top + gap / 2.0;
    let mut odd = false;
    while y < bottom {
        let mut x = left + gap * if odd { 1.0 } else { 0.5 };
        while x < right {
            let shift = gap * 0.12 * style.wobble;
            let p = [x + hand.shake() * shift, y + hand.shake() * shift];
            let r = size * (1.0 + hand.shake() * 0.15 * style.wobble);
            let ring: Vec<Point> = (0..=8).map(|i| { let at = f64::from(i % 8) * TAU / 8.0; [p[0] + at.cos() * r, p[1] + at.sin() * r] }).collect();
            if ring.iter().all(|p| inside(edge, *p)) {
                found.push(ring);
            }
            x += gap;
        }
        y += gap;
        odd = !odd;
    }
    let each = found.len().div_ceil(DOT_GROUPS).max(1);
    found
        .chunks(each)
        .map(|group| {
            let back = group.iter().rev().skip(1).map(|ring| ring[0]);
            group.iter().flatten().copied().chain(back).collect()
        })
        .collect()
}

/// When a layer appears, as parts of the time the pen needs.
struct Layer {
    layer: u64,
    work: f64,
    /// The pen follows it. Otherwise it fades in.
    line: bool,
}

impl Sketch {
    fn subject(&self, stage: &Stage) -> Step<Subject> {
        if let Form::Box | Form::Circle = self.shape {
            let area = self.area.ok_or_else(|| refuse("A box or a circle needs an area with x, y, width and height from 0 to 1"))?;
            let ([x, y], [w, h]) = stage.pixels(area)?;
            let (w, h) = (w / 2.0, h / 2.0);
            return Ok(if self.shape == Form::Box { Subject::Polygon(vec![[x - w, y - h], [x + w, y - h], [x + w, y + h], [x - w, y + h]]) } else { Subject::Circle { centre: [x, y], radius: [w, h] } });
        }
        let least = if self.shape == Form::Polygon { 3 } else { 2 };
        if !(least..=60).contains(&self.points.len()) || self.points.iter().flatten().any(|v| !(0.0..=1.0).contains(v)) {
            return Err(refuse(&format!("This shape needs {least} to 60 points, each across and down from 0 to 1")));
        }
        let points: Vec<Point> = self.points.iter().map(|[x, y]| [x * stage.w, y * stage.h]).collect();
        if length(&points) < stage.short * 0.02 {
            return Err(refuse("This shape is too small to see"));
        }
        Ok(if self.shape == Form::Polygon { Subject::Polygon(points) } else { Subject::Open(points, self.shape == Form::Arrow) })
    }

    /// Without a seed, the shape and its place decide, so two boxes in one picture differ.
    fn seed(&self) -> u64 {
        // the AI gets it back as a number in JSON, so it must stay exact there
        const EXACT: u64 = (1 << 53) - 1;
        self.seed.unwrap_or_else(|| {
            let area = self.area.map(|a| [a.x, a.y, a.width, a.height]);
            let numbers = [f64::from(self.shape as u8)].into_iter().chain(area.into_iter().flatten()).chain(self.points.iter().flatten().copied());
            numbers.fold(0xcbf2_9ce4_8422_2325, |all: u64, v| (all ^ v.to_bits()).wrapping_mul(0x0100_0000_01b3).rotate_left(23)) & EXACT
        })
    }

    pub fn add(&self, s: &mut Session) -> Step<Value> {
        let stage = Stage::of(s)?;
        let dark = String::from("#222222");
        let ink = color(self.color.as_ref().or(Some(&dark)))?;
        let fill = self.fill.as_ref().map(|c| color(Some(c))).transpose()?;
        let wobble = self.wobble.unwrap_or(1.0);
        if !(0.0..=3.0).contains(&wobble) {
            return Err(refuse("The wobble goes from 0, neat, to 3, wild"));
        }
        let draw = self.draw.unwrap_or(1.0);
        if !(0.0..=60.0).contains(&draw) {
            return Err(refuse("Drawing takes 0 to 60 seconds"));
        }
        let subject = self.subject(&stage)?;
        let edge = subject.edge();
        if fill.is_some() && edge.is_none() {
            return Err(refuse("A line has no inside to shade. Leave out fill, or use a polygon"));
        }
        let seed = self.seed();
        let mut hand = Hand(seed);
        let style = Style { unit: stage.short / 1080.0, wobble };
        let mut g = Graphic::new(self.when)?;

        // shading first, so that it lies under the outline
        let mut shaded = Vec::new();
        if let (Some(fill), Some(edge)) = (&fill, &edge) {
            let closed = matches!(self.shading, Shading::Dots | Shading::Solid);
            let strokes = match self.shading {
                Shading::Lines => hatch(edge, LEAN, false, style, &mut hand),
                Shading::Zigzag => hatch(edge, LEAN, true, style, &mut hand),
                Shading::Crossed => {
                    let mut both = hatch(edge, LEAN, false, style, &mut hand);
                    both.extend(hatch(edge, LEAN + PI / 2.0, false, style, &mut hand));
                    both
                }
                Shading::Dots => dots(edge, style, &mut hand),
                Shading::Solid => vec![edge.clone()],
            };
            if strokes.is_empty() {
                return Err(refuse("This shape is too small for that shading. Use solid, or leave out fill"));
            }
            if strokes.len() > MOST_STROKES {
                return Err(refuse("This shape has too many corners for that shading. Use solid, or fewer points"));
            }
            let props = if closed { json!({"fill_color": fill}) } else { json!({"open": true, "fill": false, "stroke": true, "stroke_color": fill, "stroke_width": 3.2 * style.unit}) };
            for points in &strokes {
                shaded.push(Layer { layer: g.path(s, points, props.clone())?, work: if closed { stage.short * 0.1 } else { length(points) }, line: !closed });
            }
        }

        // a neat hand needs one line, the others go over it again
        let props = json!({"open": true, "fill": false, "stroke": true, "stroke_color": ink, "stroke_width": 5.0 * style.unit});
        let mut outlines = Vec::new();
        for work in [1.0, 0.6].into_iter().take(if wobble > 0.0 { 2 } else { 1 }) {
            let points = subject.outline(style, &mut hand);
            outlines.push(Layer { layer: g.path(s, &points, props.clone())?, work, line: true });
        }

        // the drawing must be there for a while before it leaves
        let draw = draw.min(self.when.seconds * 0.6);
        if draw > 0.0 {
            let all: f64 = shaded.iter().map(|l| l.work).sum();
            shaded.iter_mut().for_each(|l| l.work *= 1.2 / all);
            let whole: f64 = outlines.iter().chain(&shaded).map(|l| l.work).sum();
            let mut from = 0.0;
            for Layer { layer, work, line } in outlines.into_iter().chain(shaded) {
                let to = from + work / whole * draw;
                if line {
                    g.draw(s, layer, from, to)?;
                } else {
                    g.animate(s, layer, &[(from, json!({"opacity": 0.0})), (to, json!({"opacity": 100.0}))])?;
                }
                from = to;
            }
        }
        let mut done = g.finish(s)?;
        done["seed"] = json!(seed);
        done["drawnAt"] = json!(((self.when.start + draw) * 100.0).round() / 100.0);
        Ok(done)
    }
}

#[cfg(test)]
mod tests {
    use filmcraft_engine::render::{self, RenderOptions};
    use filmcraft_engine::time::Tick;

    use super::*;
    use crate::design::ticks;
    use crate::recipes::{Recipe, clips, run};

    const PAPER: [u8; 3] = [255; 3];

    fn paper(width: u32, height: u32) -> Session {
        let mut s = Session::default();
        s.execute("file.newSequence", json!({"name": "Test", "width": width, "height": height, "fps": 30})).unwrap();
        let item = s.execute("file.newColorMatte", json!({"color": "#ffffff", "seconds": 5.0})).unwrap()["item"].clone();
        s.execute("timeline.place", json!({"item": item, "track": "V1", "time": 0})).unwrap();
        s
    }

    fn picture(s: &mut Session, second: f64) -> (usize, Vec<[u8; 3]>) {
        let id = s.state.active_sequence.unwrap();
        let provider = s.media.provider(s.project.clone(), s.services.clone());
        let t = s.sequence_rate().snap(Tick(ticks(second)));
        let image = render::render_sequence(&s.project, id, t, RenderOptions::default(), &provider);
        (image.w as usize, image.over_black_rgba8().chunks_exact(4).map(|p| [p[0], p[1], p[2]]).collect())
    }

    fn ask(s: &mut Session, mut request: Value) -> crate::error::Result<Value> {
        for (name, value) in [("recipe", json!("sketch")), ("start", json!(0.0)), ("seconds", json!(4.0))] {
            if request.get(name).is_none() {
                request[name] = value;
            }
        }
        run(s, None, serde_json::from_value::<Recipe>(request).unwrap())
    }

    fn red(p: &[u8; 3]) -> bool {
        p[0] > 180 && p[1] < 150 && p[2] < 150
    }

    /// How far a place is from the nearest edge.
    fn off(edge: &[Point], p: Point) -> f64 {
        let next = edge.iter().cycle().skip(1);
        edge.iter().zip(next).map(|(a, b)| {
            let k = ((p[0] - a[0]) * (b[0] - a[0]) + (p[1] - a[1]) * (b[1] - a[1])) / far(*a, *b).powi(2).max(1e-9);
            far(p, between(*a, *b, k.clamp(0.0, 1.0)))
        }).fold(f64::MAX, f64::min)
    }

    fn shapes() -> [Value; 6] {
        [
            json!({"shape": "box", "area": {"x": 0.2, "y": 0.2, "width": 0.5, "height": 0.4}}),
            json!({"shape": "box", "area": {"x": 0.4, "y": 0.4, "width": 0.06, "height": 0.06}}),
            json!({"shape": "circle", "area": {"x": 0.2, "y": 0.2, "width": 0.5, "height": 0.4}}),
            json!({"shape": "polygon", "points": [[0.2, 0.8], [0.25, 0.75], [0.9, 0.2], [0.85, 0.3]]}),
            // two teeth: a line from one to the other would cross the gap
            json!({"shape": "polygon", "points": [[0.2, 0.2], [0.35, 0.2], [0.35, 0.6], [0.6, 0.6], [0.6, 0.2], [0.8, 0.2], [0.8, 0.8], [0.2, 0.8]]}),
            json!({"shape": "polygon", "points": [[0.5, 0.1], [0.6, 0.4], [0.9, 0.4], [0.65, 0.6], [0.75, 0.9], [0.5, 0.7], [0.25, 0.9], [0.35, 0.6], [0.1, 0.4], [0.4, 0.4]]}),
        ]
    }

    #[test]
    fn a_seed_always_gives_the_same_drawing() {
        let frame = |seed: Value| {
            let mut s = paper(640, 360);
            let mut request = shapes()[0].clone();
            request["fill"] = json!("#ff0000");
            if !seed.is_null() {
                request["seed"] = seed;
            }
            let made = ask(&mut s, request).unwrap();
            (made["results"]["seed"].as_u64().unwrap(), picture(&mut s, 2.0).1)
        };
        let (seed, first) = frame(json!(null));
        assert!(seed < 1 << 53);
        assert_eq!(frame(json!(null)), (seed, first.clone()));
        assert_eq!(frame(json!(seed)).1, first, "the answer tells which seed it was");
        assert_eq!(frame(json!(7)), frame(json!(7)));
        assert_ne!(frame(json!(7)).1, frame(json!(8)).1);
    }

    #[test]
    fn shading_stays_inside_every_shape() {
        for (w, h) in [(640u32, 360u32), (360, 640)] {
            for shape in shapes() {
                for shading in ["lines", "crossed", "zigzag", "dots", "solid"] {
                    let mut s = paper(w, h);
                    let mut request = shape.clone();
                    request["fill"] = json!("#ff0000");
                    request["shading"] = json!(shading);
                    request["wobble"] = json!(3);
                    request["draw"] = json!(0);
                    let small = ask(&mut s, request.clone());
                    if let Err(e) = small {
                        assert!(e.message.contains("too small"), "{}", e.message);
                        assert_eq!(clips(&mut s, "video").unwrap().len(), 1, "nothing was added");
                        continue;
                    }
                    let edge = serde_json::from_value::<Sketch>({ let mut r = request.clone(); r["start"] = json!(0); r["seconds"] = json!(4); r }).unwrap().subject(&Stage::of(&s).unwrap()).unwrap().edge().unwrap();
                    let (width, pixels) = picture(&mut s, 2.0);
                    let mut seen = 0;
                    for (i, p) in pixels.iter().enumerate().filter(|(_, p)| red(p)) {
                        let at = [(i % width) as f64 + 0.5, (i / width) as f64 + 0.5];
                        let near = inside(&edge, at) || off(&edge, at) < 1.5;
                        assert!(near, "{shading} of {request} left the shape at {at:?}: {p:?}");
                        seen += 1;
                    }
                    assert!(seen > 3, "{shading} of {request} shows nothing at {w}x{h}");
                }
            }
        }
    }

    #[test]
    fn the_pen_draws_the_outline_first_and_then_the_shading() {
        for shading in ["lines", "crossed", "zigzag", "dots", "solid"] {
            let mut s = paper(640, 360);
            let made = ask(&mut s, json!({"shape": "circle", "area": {"x": 0.2, "y": 0.2, "width": 0.5, "height": 0.6}, "fill": "#ff0000", "shading": shading, "draw": 2.0})).unwrap();
            assert_eq!(made["results"]["drawnAt"].as_f64(), Some(2.0));
            assert_eq!(clips(&mut s, "video").unwrap().len(), 2, "all of it is one clip");
            let mut count = |second: f64| { let all = picture(&mut s, second).1; (all.iter().filter(|p| p[0] < 100).count(), all.iter().filter(|p| red(p)).count()) };
            let (early, half, later, done) = (count(0.3), count(1.0), count(1.6), count(2.5));
            assert!(early.0 > 0 && early.0 < half.0, "{shading}: the outline grows {early:?} {half:?}");
            assert_eq!(early.1 + half.1, 0, "{shading}: no shading yet");
            assert!(later.1 < done.1, "{shading}: the shading grows {later:?} {done:?}");
            assert_eq!(count(2.5), count(3.5), "then it rests");
        }
        // a drawing that would take longer than it is shown is done in time
        let mut s = paper(640, 360);
        let made = ask(&mut s, json!({"shape": "line", "points": [[0.1, 0.5], [0.9, 0.5]], "draw": 30, "start": 1.0, "seconds": 2.0})).unwrap();
        assert_eq!(made["results"]["drawnAt"].as_f64(), Some(2.2));
    }

    #[test]
    fn a_line_and_an_arrow_reach_their_places() {
        for (w, h) in [(640, 360), (360, 640)] {
            for shape in ["line", "arrow"] {
                let mut s = paper(w, h);
                ask(&mut s, json!({"shape": shape, "points": [[0.1, 0.5], [0.8, 0.5]], "draw": 0, "color": "#000000"})).unwrap();
                let (width, all) = picture(&mut s, 2.0);
                let dark: Vec<(f64, f64)> = all.iter().enumerate().filter(|(_, p)| p[0] < 120).map(|(i, _)| ((i % width) as f64 / f64::from(w), (i / width) as f64)).collect();
                let (first, last) = dark.iter().fold((1.0f64, 0.0f64), |(a, b), p| (a.min(p.0), b.max(p.0)));
                assert!((first - 0.1).abs() < 0.02 && (last - 0.8).abs() < 0.02, "{shape}: {first} {last}");
                let tall = dark.iter().map(|p| (p.1 - f64::from(h) / 2.0).abs()).fold(0.0, f64::max);
                assert!(if shape == "arrow" { tall > 5.0 } else { tall < 6.0 }, "{shape}: {tall}");
            }
        }
    }

    #[test]
    fn one_undo_takes_the_whole_drawing_away() {
        let mut s = paper(640, 360);
        let before = picture(&mut s, 2.0).1;
        ask(&mut s, json!({"shape": "box", "area": {"x": 0.2, "y": 0.2, "width": 0.5, "height": 0.4}, "fill": "#ff0000", "shading": "crossed"})).unwrap();
        assert_ne!(picture(&mut s, 2.0).1, before);
        s.undo();
        assert_eq!(picture(&mut s, 2.0).1, before);
        assert!(before.iter().all(|p| *p == PAPER));
    }

    #[test]
    fn wrong_requests_say_why_and_change_nothing() {
        let area = json!({"x": 0.2, "y": 0.2, "width": 0.5, "height": 0.4});
        for (request, why) in [
            (json!({"shape": "box"}), "needs an area"),
            (json!({"shape": "box", "area": {"x": 0.9, "y": 0.2, "width": 0.5, "height": 0.4}}), "inside the picture"),
            (json!({"shape": "arrow", "points": [[0.1, 0.1]]}), "2 to 60 points"),
            (json!({"shape": "polygon", "points": [[0.1, 0.1], [0.5, 0.5]]}), "3 to 60 points"),
            (json!({"shape": "line", "points": [[0.1, 0.1], [1.5, 0.5]]}), "from 0 to 1"),
            (json!({"shape": "line", "points": [[0.1, 0.1], [0.1, 0.1]]}), "too small"),
            (json!({"shape": "line", "points": [[0.1, 0.1], [0.5, 0.5]], "fill": "#ff0000"}), "no inside"),
            (json!({"shape": "box", "area": area, "wobble": 4}), "wobble"),
            (json!({"shape": "box", "area": area, "draw": -1}), "0 to 60"),
            (json!({"shape": "box", "area": area, "color": "red"}), "#ffd400"),
            (json!({"shape": "box", "area": area, "fill": "red"}), "#ffd400"),
            (json!({"shape": "box", "area": area, "seconds": 0.1}), "0.3 seconds"),
        ] {
            let mut s = paper(640, 360);
            let e = ask(&mut s, request.clone()).unwrap_err();
            assert!(e.message.contains(why), "{request}: {}", e.message);
            assert_eq!(clips(&mut s, "video").unwrap().len(), 1, "{request}");
        }
    }
}
