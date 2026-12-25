//! Graphics and finishing touches, built from the engine's text, shape and effect commands.
//! Places are fractions of the picture (0 is left or top, 1 is right or bottom) and times are
//! seconds, so the same request fits 9:16 and 16:9.

use filmcraft_engine::project::ItemId;
use filmcraft_engine::{EngineError, Session};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::engine::TICKS_PER_SECOND;
use crate::materials::{self, Kind};
use crate::recipes::{Clip, Step, chosen, clips, refuse};

const ACCENT: &str = "#ffd400";
/// Letters are about this wide for each point of text size.
const LETTER: f64 = 0.58;

#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Area {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Copy, Debug, Deserialize)]
pub struct When {
    pub start: f64,
    pub seconds: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct LowerThird {
    title: String,
    #[serde(default)]
    subtitle: String,
    #[serde(flatten)]
    when: When,
    color: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Mark {
    Box,
    Circle,
    Underline,
    Arrow,
    /// Darken everything outside the area.
    Spotlight,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Callout {
    mark: Mark,
    area: Area,
    #[serde(flatten)]
    when: When,
    color: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Card {
    area: Area,
    #[serde(default)]
    text: String,
    #[serde(flatten)]
    when: When,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ProgressBar {
    color: Option<String>,
    #[serde(default)]
    top: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Counter {
    from: f64,
    to: f64,
    #[serde(default)]
    prefix: String,
    #[serde(default)]
    suffix: String,
    #[serde(flatten)]
    when: When,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Bar {
    label: String,
    value: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct BarChart {
    bars: Vec<Bar>,
    #[serde(flatten)]
    when: When,
    color: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct EndCard {
    title: String,
    #[serde(default)]
    subtitle: String,
    seconds: f64,
    color: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Corner {
    TopLeft,
    #[default]
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Watermark {
    #[serde(default)]
    text: String,
    /// A picture from the materials, such as a logo, instead of text.
    item: Option<u64>,
    #[serde(default)]
    corner: Corner,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Layout {
    Stacked,
    SideBySide,
    Grid,
    PictureInPicture,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SplitScreen {
    clips: Vec<u64>,
    layout: Layout,
}

/// The picture's size, and what most sizes are worked out from: its shorter side.
struct Stage {
    w: f64,
    h: f64,
    short: f64,
    end: i64,
}

impl Stage {
    fn of(s: &Session) -> Step<Self> {
        let q = s.active_sequence().ok_or(EngineError::NoSequence)?;
        let (w, h) = (f64::from(q.settings.width), f64::from(q.settings.height));
        Ok(Self { w, h, short: w.min(h), end: q.duration().0 })
    }

    /// Centre and size in pixels.
    fn pixels(&self, a: Area) -> Step<([f64; 2], [f64; 2])> {
        let inside = [a.x, a.y].iter().all(|v| (0.0..1.0).contains(v)) && [a.width, a.height].iter().all(|v| (0.01..=1.0).contains(v));
        if !inside || a.x + a.width > 1.001 || a.y + a.height > 1.001 {
            return Err(refuse("The area must be inside the picture. Its x, y, width and height go from 0 to 1."));
        }
        Ok(([(a.x + a.width / 2.0) * self.w, (a.y + a.height / 2.0) * self.h], [a.width * self.w, a.height * self.h]))
    }

    /// The largest text size up to `most` that keeps `text` inside `width`.
    fn fit(text: &str, width: f64, most: f64) -> f64 {
        let longest = text.lines().map(|l| l.chars().count()).max().unwrap_or(0).max(1) as f64;
        (width / (longest * LETTER)).min(most)
    }
}

pub fn ticks(seconds: f64) -> i64 {
    (seconds * TICKS_PER_SECOND) as i64
}

fn color(chosen: Option<&String>) -> Step<String> {
    let color = chosen.map_or(ACCENT, String::as_str);
    let fine = color.len() == 7 && color.starts_with('#') && color[1..].chars().all(|c| c.is_ascii_hexdigit());
    if fine { Ok(color.into()) } else { Err(refuse("Write the colour like #ffd400")) }
}

/// One graphic clip that shapes and text are added to, back to front.
struct Graphic {
    clip: Option<u64>,
    when: When,
}

impl Graphic {
    fn new(when: When) -> Step<Self> {
        if !(0.0..=36_000.0).contains(&when.start) || !(0.3..=36_000.0).contains(&when.seconds) {
            return Err(refuse("Give a start of 0 or more and at least 0.3 seconds"));
        }
        Ok(Self { clip: None, when })
    }

    fn add(&mut self, s: &mut Session, command: &str, mut request: Value, props: Value) -> Step<u64> {
        match self.clip {
            Some(clip) => request["clip"] = json!(clip),
            None => {
                request["newClip"] = json!(true);
                request["time"] = json!(ticks(self.when.start));
                request["seconds"] = json!(self.when.seconds);
            }
        }
        let made = s.execute(command, request)?;
        let (clip, layer) = (made["clip"].as_u64().unwrap_or_default(), made["layer"].as_u64().unwrap_or_default());
        self.clip = Some(clip);
        s.execute("graphics.set", json!({"clip": clip, "layer": layer, "props": props, "time": ticks(self.when.start)}))?;
        Ok(layer)
    }

    fn shape(&mut self, s: &mut Session, shape: &str, centre: [f64; 2], size: [f64; 2], props: Value) -> Step<u64> {
        self.add(s, "graphics.newShape", json!({"shape": shape, "position": centre, "size": size}), props)
    }

    fn text(&mut self, s: &mut Session, text: &str, at: [f64; 2], size: f64, align: &str, color: &str) -> Step<u64> {
        self.add(s, "graphics.newText", json!({"text": text, "position": at, "size": size, "fontStyle": "Bold"}), json!({"align": align, "fill_color": color}))
    }

    /// Put keyframes on a layer, each at so many seconds after the start.
    fn animate(&self, s: &mut Session, layer: u64, keys: &[(f64, Value)]) -> Step<()> {
        for (after, props) in keys {
            let after = after.min(self.when.seconds - 0.05).max(0.0);
            s.execute("graphics.set", json!({"clip": self.clip, "layer": layer, "props": props, "time": ticks(self.when.start + after), "keyframe": true}))?;
        }
        Ok(())
    }

    /// Fade in and out, so nothing appears or leaves with a jump.
    fn finish(&self, s: &mut Session) -> Step<Value> {
        let clip = self.clip.ok_or_else(|| refuse("There was nothing to show"))?;
        let fade = 0.2f64.min(self.when.seconds / 3.0);
        for (after, seen) in [(0.0, 0.0), (fade, 100.0), (self.when.seconds - fade - 0.05, 100.0), (self.when.seconds - 0.05, 0.0)] {
            keyframe(s, clip, "opacity", "opacity", self.when.start + after, json!(seen), "linear")?;
        }
        Ok(json!({"clip": clip}))
    }
}

fn keyframe(s: &mut Session, clip: u64, effect: &str, param: &str, second: f64, value: Value, ease: &str) -> Step<Value> {
    s.execute("effects.setParam", json!({"clip": clip, "effect": effect, "param": param, "value": value, "time": ticks(second), "keyframe": true, "interp": ease}))
}

pub fn set(s: &mut Session, clip: u64, effect: &str, values: &[(&str, Value)]) -> Step<()> {
    for (param, value) in values {
        s.execute("effects.setParam", json!({"clip": clip, "effect": effect, "param": param, "value": value}))?;
    }
    Ok(())
}

impl LowerThird {
    /// On vertical videos it sits above the buttons and description that the apps draw.
    pub fn add(&self, s: &mut Session) -> Step<Value> {
        let stage = Stage::of(s)?;
        let accent = color(self.color.as_ref())?;
        if self.title.trim().is_empty() {
            return Err(refuse("Write the name or title to show"));
        }
        let left = stage.w * 0.06;
        let title = Stage::fit(&self.title, stage.w * 0.66, stage.short * 0.055);
        let subtitle = Stage::fit(&self.subtitle, stage.w * 0.66, stage.short * 0.036);
        let letters = |text: &str, size: f64| text.chars().count() as f64 * size * LETTER;
        let width = letters(&self.title, title).max(letters(&self.subtitle, subtitle)) + title * 1.6;
        let height = if self.subtitle.is_empty() { title * 1.9 } else { title * 1.9 + subtitle * 1.5 };
        let top = stage.h * if stage.h > stage.w { 0.64 } else { 0.78 };
        let mut g = Graphic::new(self.when)?;
        g.shape(s, "rectangle", [left + width / 2.0, top + height / 2.0], [width, height], json!({"fill_color": "#101010", "opacity": 78}))?;
        let bar = title * 0.16;
        let line = g.shape(s, "rectangle", [left + bar / 2.0, top + height / 2.0], [bar, height], json!({"fill_color": accent}))?;
        g.animate(s, line, &[(0.0, json!({"size": [bar, 1]})), (0.35, json!({"size": [bar, height]}))])?;
        g.text(s, &self.title, [left + title * 0.8, top + title * 1.3], title, "left", "#ffffff")?;
        if !self.subtitle.is_empty() {
            g.text(s, &self.subtitle, [left + title * 0.8, top + title * 1.45 + subtitle * 1.2], subtitle, "left", "#d8d8d8")?;
        }
        g.finish(s)
    }
}

impl Callout {
    pub fn add(&self, s: &mut Session) -> Step<Value> {
        let stage = Stage::of(s)?;
        let accent = color(self.color.as_ref())?;
        let (centre, size) = stage.pixels(self.area)?;
        let line = stage.short * 0.008;
        let mut g = Graphic::new(self.when)?;
        match self.mark {
            Mark::Box | Mark::Circle => {
                let shape = if self.mark == Mark::Box { "rectangle" } else { "ellipse" };
                let props = json!({"fill": false, "stroke": true, "stroke_color": accent, "stroke_width": line, "corner_radius": line * 2.0});
                let layer = g.shape(s, shape, centre, size, props)?;
                g.animate(s, layer, &[(0.0, json!({"scale": 70})), (0.2, json!({"scale": 105})), (0.35, json!({"scale": 100}))])?;
            }
            Mark::Underline => {
                let (left, y) = (centre[0] - size[0] / 2.0, centre[1] + size[1] / 2.0);
                let layer = g.shape(s, "rectangle", [left, y], [1.0, line * 1.5], json!({"fill_color": accent}))?;
                g.animate(s, layer, &[(0.0, json!({"size": [1, line * 1.5], "position": [left, y]})), (0.4, json!({"size": [size[0], line * 1.5], "position": [centre[0], y]}))])?;
            }
            Mark::Arrow => {
                // from below on the side with more room, its tip at the edge of the area
                let side = if centre[0] < stage.w / 2.0 { 1.0 } else { -1.0 };
                let (long, half) = (stage.short * 0.2, stage.short * 0.012);
                let turned: Vec<[f64; 2]> = [[0.0, 0.0], [3.5, 3.0], [3.5, 1.0], [long / half, 1.0], [long / half, -1.0], [3.5, -1.0], [3.5, -3.0]]
                    .iter()
                    .map(|[along, across]| {
                        let (a, b) = (along * half, across * half);
                        [(a - b) * 0.707 * side, (a + b) * 0.707]
                    })
                    .collect();
                let tip = [centre[0] + side * size[0] / 2.0, centre[1] + size[1] / 2.0];
                let layer = g.add(s, "graphics.newShape", json!({"shape": "path", "points": turned, "position": tip}), json!({"fill_color": accent}))?;
                let away = [tip[0] + side * long * 0.3, tip[1] + long * 0.3];
                g.animate(s, layer, &[(0.0, json!({"position": away})), (0.25, json!({"position": tip}))])?;
            }
            Mark::Spotlight => {
                let (left, top) = (centre[0] - size[0] / 2.0, centre[1] - size[1] / 2.0);
                let (right, bottom) = (left + size[0], top + size[1]);
                for [x0, y0, x1, y1] in [[0.0, 0.0, stage.w, top], [0.0, bottom, stage.w, stage.h], [0.0, top, left, bottom], [right, top, stage.w, bottom]] {
                    if x1 - x0 > 1.0 && y1 - y0 > 1.0 {
                        g.shape(s, "rectangle", [(x0 + x1) / 2.0, (y0 + y1) / 2.0], [x1 - x0, y1 - y0], json!({"fill_color": "#000000", "opacity": 65}))?;
                    }
                }
            }
        }
        g.finish(s)
    }
}


impl Card {
    /// Frosted glass: what is behind the card is blurred, and a thin light sheet lies on top.
    pub fn add(&self, s: &mut Session) -> Step<Value> {
        let stage = Stage::of(s)?;
        let (centre, size) = stage.pixels(self.area)?;
        let mut g = Graphic::new(self.when)?;
        // an adjustment layer only changes what is inside its own frame, so it is made card-sized
        let blur = adjustment(s, ticks(self.when.start), self.when.seconds)?;
        set(s, blur, "motion", &[
            ("uniform_scale", json!(false)),
            ("scale", json!(size[1] / stage.h * 100.0)),
            ("scale_width", json!(size[0] / stage.w * 100.0)),
            ("position", json!(centre)),
        ])?;
        s.execute("effects.apply", json!({"clips": [blur], "effect": "gaussian_blur"}))?;
        set(s, blur, "gaussian_blur", &[("blurriness", json!(stage.short * 0.03)), ("repeat_edge", json!(true))])?;
        g.shape(s, "rectangle", centre, size, json!({"fill_color": "#ffffff", "opacity": 16}))?;
        let edge = json!({"fill": false, "stroke": true, "stroke_color": "#ffffff", "stroke_width": stage.short * 0.002, "stroke_type": "inner", "opacity": 45});
        g.shape(s, "rectangle", centre, size, edge)?;
        if !self.text.trim().is_empty() {
            let text = Stage::fit(&self.text, size[0] * 0.86, (size[1] * 0.5).min(stage.short * 0.07));
            g.text(s, &self.text, [centre[0], centre[1] + text * 0.35], text, "center", "#ffffff")?;
        }
        g.finish(s)?;
        Ok(json!({"clip": g.clip, "blur": blur}))
    }
}

impl ProgressBar {
    pub fn add(&self, s: &mut Session) -> Step<Value> {
        let stage = Stage::of(s)?;
        let accent = color(self.color.as_ref())?;
        let when = When { start: 0.0, seconds: stage.end as f64 / TICKS_PER_SECOND };
        let thick = stage.short * 0.009;
        let y = if self.top { thick / 2.0 } else { stage.h - thick / 2.0 };
        let mut g = Graphic::new(when).map_err(|_| refuse("Put something on the timeline first"))?;
        let bar = g.shape(s, "rectangle", [0.0, y], [1.0, thick], json!({"fill_color": accent}))?;
        g.animate(s, bar, &[(0.0, json!({"size": [1, thick], "position": [0, y]})), (when.seconds, json!({"size": [stage.w, thick], "position": [stage.w / 2.0, y]}))])?;
        Ok(json!({"clip": g.clip}))
    }
}

/// Whole numbers get separators: 12,500. Others keep one decimal.
fn shown(value: f64, whole: bool) -> String {
    let text = if whole { format!("{:.0}", value.abs()) } else { format!("{:.1}", value.abs()) };
    let (digits, rest) = text.split_once('.').map_or((text.as_str(), String::new()), |(d, r)| (d, format!(".{r}")));
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(digit);
    }
    let minus = if value < 0.0 && text.chars().any(|c| c.is_ascii_digit() && c != '0') { "-" } else { "" };
    format!("{minus}{out}{rest}")
}

impl Counter {
    /// Counts fast at first and slows down as it reaches the number, then stays there.
    pub fn add(&self, s: &mut Session) -> Step<Value> {
        const STEPS: usize = 30;
        let stage = Stage::of(s)?;
        if !self.from.is_finite() || !self.to.is_finite() || self.from.abs().max(self.to.abs()) > 1e15 {
            return Err(refuse("These numbers are too large to count"));
        }
        let whole = self.from.fract() == 0.0 && self.to.fract() == 0.0;
        let says = |value: f64| format!("{}{}{}", self.prefix, shown(value, whole), self.suffix);
        let longest = if says(self.from).len() > says(self.to).len() { says(self.from) } else { says(self.to) };
        let size = Stage::fit(&longest, stage.w * 0.8, stage.short * 0.2);
        let mut g = Graphic::new(self.when)?;
        let layer = g.text(s, &says(self.from), [stage.w / 2.0, stage.h / 2.0 + size * 0.35], size, "center", "#ffffff")?;
        s.execute("graphics.set", json!({"clip": g.clip, "layer": layer, "props": {"shadow": true}}))?;
        let counting = (self.when.seconds * 0.6).min(2.0);
        let keys: Vec<(f64, Value)> = (0..=STEPS)
            .map(|i| {
                let part = i as f64 / STEPS as f64;
                let value = self.from + (self.to - self.from) * (1.0 - (1.0 - part).powi(3));
                (counting * part, json!({"text": says(if i == STEPS { self.to } else { value })}))
            })
            .collect();
        g.animate(s, layer, &keys)?;
        g.finish(s)
    }
}

impl BarChart {
    /// Bars grow up from one base line, one after another.
    pub fn add(&self, s: &mut Session) -> Step<Value> {
        let stage = Stage::of(s)?;
        let accent = color(self.color.as_ref())?;
        let most = self.bars.iter().map(|b| b.value).fold(0.0, f64::max);
        if !(1..=8).contains(&self.bars.len()) || !most.is_finite() || most <= 0.0 || self.bars.iter().any(|b| b.value.is_nan() || b.value < 0.0) {
            return Err(refuse("A chart needs 1 to 8 bars with values of 0 or more"));
        }
        let whole = self.bars.iter().all(|b| b.value.fract() == 0.0);
        let slot = stage.w * 0.84 / self.bars.len() as f64;
        let (base, tallest) = (stage.h * 0.66, stage.h * 0.34);
        let mut g = Graphic::new(self.when)?;
        for (i, bar) in self.bars.iter().enumerate() {
            let x = stage.w * 0.08 + slot * (i as f64 + 0.5);
            let (width, height) = (slot * 0.62, (bar.value / most * tallest).max(1.0));
            let begins = 0.1 * i as f64;
            let at = |height: f64| json!({"size": [width, height], "position": [x, base - height / 2.0]});
            let layer = g.shape(s, "rectangle", [x, base], [width, 1.0], json!({"fill_color": accent}))?;
            g.animate(s, layer, &[(begins, at(1.0)), (begins + 0.35, at(height * 1.03)), (begins + 0.5, at(height))])?;
            let text = Stage::fit(&bar.label, slot * 0.92, stage.short * 0.04);
            g.text(s, &bar.label, [x, base + text * 1.4], text, "center", "#ffffff")?;
            let says = shown(bar.value, whole);
            let size = Stage::fit(&says, slot * 0.92, stage.short * 0.045);
            let value = g.text(s, &says, [x, base - height - size * 0.5], size, "center", "#ffffff")?;
            g.animate(s, value, &[(begins + 0.3, json!({"opacity": 0})), (begins + 0.5, json!({"opacity": 100}))])?;
        }
        g.finish(s)
    }
}

impl EndCard {
    pub fn add(&self, s: &mut Session) -> Step<Value> {
        let stage = Stage::of(s)?;
        let accent = color(self.color.as_ref())?;
        if stage.end == 0 || self.title.trim().is_empty() {
            return Err(refuse("An end card needs a title, and something on the timeline before it"));
        }
        let mut g = Graphic::new(When { start: stage.end as f64 / TICKS_PER_SECOND, seconds: self.seconds.clamp(1.0, 20.0) })?;
        let middle = [stage.w / 2.0, stage.h / 2.0];
        g.shape(s, "rectangle", middle, [stage.w, stage.h], json!({"fill_color": "#101010"}))?;
        let title = Stage::fit(&self.title, stage.w * 0.8, stage.short * 0.1);
        g.text(s, &self.title, [middle[0], middle[1] - title * 0.3], title, "center", "#ffffff")?;
        if !self.subtitle.trim().is_empty() {
            let size = Stage::fit(&self.subtitle, stage.w * 0.7, stage.short * 0.045);
            let pill = [self.subtitle.chars().count() as f64 * size * LETTER + size * 1.8, size * 2.2];
            let y = middle[1] + title * 0.9;
            g.shape(s, "rectangle", [middle[0], y], pill, json!({"fill_color": accent, "corner_radius": pill[1] / 2.0}))?;
            g.text(s, &self.subtitle, [middle[0], y + size * 0.35], size, "center", "#101010")?;
        }
        g.finish(s)
    }
}

impl Watermark {
    pub fn add(&self, s: &mut Session) -> Step<Value> {
        let stage = Stage::of(s)?;
        if stage.end == 0 {
            return Err(refuse("Put something on the timeline first"));
        }
        let (right, bottom) = match self.corner {
            Corner::TopLeft => (false, false),
            Corner::TopRight => (true, false),
            Corner::BottomLeft => (false, true),
            Corner::BottomRight => (true, true),
        };
        let (side, edge) = (stage.w * 0.05, stage.h * if stage.h > stage.w { 0.1 } else { 0.06 });
        let clip = if let Some(item) = self.item {
            if !materials::items_of(s, Kind::Image).contains(&item) {
                return Err(refuse("Choose an image from the materials"));
            }
            let (w, h) = s.project.source_size(ItemId(item)).ok_or_else(|| refuse("This image can't be read"))?;
            let placed = s.execute("timeline.place", json!({"item": item, "track": "new", "time": 0, "duration": stage.end, "audio": false}))?;
            let clip = placed["clips"][0].as_u64().ok_or_else(|| refuse("The image could not be placed"))?;
            s.execute("clip.fillFrame", json!({"clips": [clip]}))?;
            let scale = (stage.short * 0.16 / f64::from(w.max(h))).min(1.0);
            let (half_w, half_h) = (f64::from(w) * scale / 2.0, f64::from(h) * scale / 2.0);
            let x = if right { stage.w - side - half_w } else { side + half_w };
            let y = if bottom { stage.h - edge - half_h } else { edge + half_h };
            set(s, clip, "motion", &[("scale", json!(scale * 100.0)), ("position", json!([x, y]))])?;
            clip
        } else {
            if self.text.trim().is_empty() {
                return Err(refuse("Write the watermark, or choose an image"));
            }
            let mut g = Graphic::new(When { start: 0.0, seconds: stage.end as f64 / TICKS_PER_SECOND })?;
            let size = Stage::fit(&self.text, stage.w * 0.4, stage.short * 0.035);
            let at = [if right { stage.w - side } else { side }, if bottom { stage.h - edge } else { edge + size }];
            g.text(s, &self.text, at, size, if right { "right" } else { "left" }, "#ffffff")?;
            g.clip.unwrap_or_default()
        };
        set(s, clip, "opacity", &[("opacity", json!(60))])?;
        Ok(json!({"clip": clip}))
    }
}

impl SplitScreen {
    /// Each clip fills its own part of the picture. What doesn't fit is cut off, never squeezed.
    pub fn arrange(&self, s: &mut Session) -> Step<Value> {
        let stage = Stage::of(s)?;
        let found = chosen(s, &self.clips)?;
        let fits = match self.layout {
            Layout::PictureInPicture => found.len() == 2,
            Layout::Grid => found.len() == 4,
            Layout::Stacked | Layout::SideBySide => (2..=3).contains(&found.len()),
        };
        if !fits {
            return Err(refuse("Choose 2 or 3 clips to stack or put side by side, 4 for a grid, or 2 for picture in picture"));
        }
        let together = found.iter().map(|c| c.start).max() < found.iter().map(|c| c.start + c.length).min();
        let mut tracks: Vec<usize> = found.iter().map(|c| c.track).collect();
        tracks.sort_unstable();
        tracks.dedup();
        if !together || tracks.len() != found.len() {
            return Err(refuse("These clips must play at the same time, each on its own video track"));
        }
        let small = found.iter().map(|c| c.track).max();
        let count = found.len() as f64;
        for (i, clip) in found.iter().enumerate() {
            let i_f = i as f64;
            let area = match self.layout {
                Layout::Stacked => Area { x: 0.0, y: i_f / count, width: 1.0, height: 1.0 / count },
                Layout::SideBySide => Area { x: i_f / count, y: 0.0, width: 1.0 / count, height: 1.0 },
                Layout::Grid => Area { x: (i % 2) as f64 / 2.0, y: (i / 2) as f64 / 2.0, width: 0.5, height: 0.5 },
                Layout::PictureInPicture if Some(clip.track) == small => {
                    let width = if stage.h > stage.w { 0.4 } else { 0.28 };
                    let height = width * stage.w * 0.75 / stage.h;
                    Area { x: 0.95 - width, y: if stage.h > stage.w { 0.1 } else { 0.06 }, width, height }
                }
                Layout::PictureInPicture => Area { x: 0.0, y: 0.0, width: 1.0, height: 1.0 },
            };
            into_area(s, &stage, clip, area)?;
        }
        Ok(json!({"clips": self.clips}))
    }
}

fn into_area(s: &mut Session, stage: &Stage, clip: &Clip, area: Area) -> Step<()> {
    let (centre, size) = stage.pixels(area)?;
    let (w, h) = s.project.source_size(ItemId(clip.item)).ok_or_else(|| refuse("One of these clips has no picture"))?;
    let (w, h) = (f64::from(w.max(1)), f64::from(h.max(1)));
    // sets the anchor to the clip's own middle and takes away "scale to frame"
    s.execute("clip.fillFrame", json!({"clips": [clip.id]}))?;
    let scale = (size[0] / w).max(size[1] / h);
    set(s, clip.id, "motion", &[("scale", json!(scale * 100.0)), ("position", json!(centre))])?;
    let (sides, ends) = ((1.0 - size[0] / scale / w) * 50.0, (1.0 - size[1] / scale / h) * 50.0);
    s.execute("effects.apply", json!({"clips": [clip.id], "effect": "crop"}))?;
    set(s, clip.id, "crop", &[("left", json!(sides)), ("right", json!(sides)), ("top", json!(ends)), ("bottom", json!(ends))])
}

/// An adjustment layer above everything at that time. Returns its clip.
pub fn adjustment(s: &mut Session, time: i64, seconds: f64) -> Step<u64> {
    let layer = s.execute("file.newAdjustmentLayer", json!({"seconds": seconds}))?;
    let end = time + ticks(seconds);
    let above = clips(s, "video")?.iter().filter(|c| c.start < end && c.start + c.length > time).map(|c| c.track + 1).max().unwrap_or(0);
    let tracks = s.active_sequence().ok_or(EngineError::NoSequence)?.video_tracks.len();
    let track = if above < tracks { format!("V{}", above + 1) } else { "new".into() };
    let placed = s.execute("timeline.place", json!({"item": layer["item"], "track": track, "time": time, "duration": ticks(seconds)}))?;
    placed["clips"][0].as_u64().ok_or_else(|| refuse("The adjustment layer could not be placed"))
}

/// A trace of moving grain, so skies and dark gradients don't break into bands when the apps
/// compress the video again.
pub fn smooth_gradients(s: &mut Session) -> Step<Value> {
    let stage = Stage::of(s)?;
    if stage.end == 0 {
        return Err(refuse("Put something on the timeline first"));
    }
    let layer = adjustment(s, 0, stage.end as f64 / TICKS_PER_SECOND)?;
    s.execute("effects.apply", json!({"clips": [layer], "effect": "noise"}))?;
    set(s, layer, "noise", &[("amount", json!(1.5)), ("color", json!(false))])?;
    Ok(json!({"clip": layer}))
}

/// Measure the brightness of every frame, then cancel the part that jumps from frame to frame.
pub fn deflicker(s: &mut Session, id: u64) -> Step<Value> {
    const MOST_FRAMES: i64 = 1800;
    let clip = chosen(s, &[id])?.remove(0);
    let rate = s.sequence_rate();
    let first = rate.frame_at(filmcraft_engine::time::Tick(clip.start));
    let frames = clip.length / rate.tick_of(1).0.max(1);
    if !(6..=MOST_FRAMES).contains(&frames) {
        return Err(refuse("This works on clips from 6 to 1800 frames long. Cut a longer clip first."));
    }
    let times: Vec<i64> = (0..frames).map(|i| rate.tick_of(first + i).0).collect();
    let mut levels = Vec::with_capacity(times.len());
    for time in &times {
        let read = s.execute("scopes.read", json!({"scopes": [], "scale": 0.05, "time": time}))?;
        levels.push(read["stats"]["y"]["mean"].as_f64().unwrap_or(0.0));
    }
    let stops = corrections(&levels);
    let strongest = stops.iter().fold(0.0f64, |most, v| most.max(v.abs()));
    if strongest < 0.02 {
        return Err(refuse("This clip's brightness is already steady, so nothing was changed"));
    }
    s.execute("effects.apply", json!({"clips": [id], "effect": "lumetri"}))?;
    for (time, stop) in times.iter().zip(&stops) {
        s.execute("effects.setParam", json!({"clip": id, "effect": "lumetri", "param": "exposure", "value": stop, "time": time, "keyframe": true, "interp": "hold"}))?;
    }
    Ok(json!({"frames": frames, "strongestCorrectionInStops": crate::engine::round(strongest)}))
}

/// How many stops brighter or darker each frame must be to follow the average around it. A big
/// change is a cut or a real change of light, and stays.
fn corrections(levels: &[f64]) -> Vec<f64> {
    const AROUND: usize = 6;
    const GAMMA: f64 = 2.4;
    const REAL_CHANGE: f64 = 1.35;
    let alike = |a: f64, b: f64| a > 0.5 && b > 0.5 && (a / b).max(b / a) < REAL_CHANGE;
    (0..levels.len())
        .map(|i| {
            let level = levels[i];
            let near: Vec<f64> = levels[i.saturating_sub(AROUND)..(i + AROUND + 1).min(levels.len())].iter().copied().filter(|l| alike(*l, level)).collect();
            if near.len() < 3 { 0.0 } else { GAMMA * (near.iter().sum::<f64>() / near.len() as f64 / level).log2() }
        })
        .collect()
}

/// The quietest second of a recording, from its peaks (20 a second, 0 to 255): where only the
/// room is heard. `None` if somebody or something is always loud.
pub fn quiet_part(peaks: &[u8]) -> Option<f64> {
    const LENGTH: usize = 20;
    const LOUDEST: u8 = 20;
    let (at, loudest) = peaks.windows(LENGTH).enumerate().map(|(i, part)| (i, part.iter().copied().max().unwrap_or(255))).filter(|(_, max)| *max > 0).min_by_key(|(_, max)| *max)?;
    (loudest <= LOUDEST).then_some(at as f64 / 20.0)
}

/// The recording that A1 uses most: its room is the one the gaps should sound like.
pub fn main_sound(s: &mut Session) -> Step<u64> {
    let mut used = std::collections::BTreeMap::<u64, i64>::new();
    for clip in clips(s, "audio")?.iter().filter(|c| c.track == 0) {
        *used.entry(clip.item).or_default() += clip.length;
    }
    used.into_iter().max_by_key(|(_, length)| *length).map(|(item, _)| item).ok_or_else(|| refuse("There is no speech on track A1"))
}

/// Fill every gap on A1 with the sound of the empty room, taken from `item` at `second`.
pub fn room_tone(s: &mut Session, item: u64, second: f64) -> Step<Value> {
    const MOST: usize = 500;
    let mut sounds: Vec<Clip> = clips(s, "audio")?.into_iter().filter(|c| c.track == 0).collect();
    sounds.sort_by_key(|c| c.start);
    let frame = s.sequence_rate().tick_of(1).0.max(1);
    let piece = ticks(1.0) / frame * frame;
    let mut filled = 0;
    for pair in sounds.windows(2) {
        let (mut at, until) = (pair[0].start + pair[0].length, pair[1].start);
        while until - at >= frame {
            if filled >= MOST {
                return Err(refuse("The gaps on A1 are too long to fill with room tone"));
            }
            let length = (until - at).min(piece);
            s.execute("timeline.place", json!({"item": item, "track": "A1", "time": at, "sourceIn": {"seconds": second}, "duration": length, "video": false}))?;
            (at, filled) = (at + length, filled + 1);
        }
    }
    if filled == 0 {
        return Err(refuse("There are no gaps between the clips on A1"));
    }
    Ok(json!({"pieces": filled, "takenFromSecond": second}))
}

pub fn adjustment_layer(s: &mut Session) -> Step<Value> {
    let stage = Stage::of(s)?;
    if stage.end == 0 {
        return Err(refuse("Put something on the timeline first"));
    }
    Ok(json!({"clips": [adjustment(s, 0, stage.end as f64 / TICKS_PER_SECOND)?]}))
}

#[cfg(test)]
mod tests {
    use filmcraft_engine::render::{self, RenderOptions};
    use filmcraft_engine::time::Tick;

    use super::*;
    use crate::recipes::{Recipe, run};

    /// A grey video, `seconds` long.
    fn video(width: u32, height: u32, seconds: f64) -> Session {
        let mut s = Session::default();
        s.execute("file.newSequence", json!({"name": "Test", "width": width, "height": height, "fps": 30})).unwrap();
        matte(&mut s, "#808080", "V1", seconds);
        s
    }

    fn matte(s: &mut Session, color: &str, track: &str, seconds: f64) -> u64 {
        let item = s.execute("file.newColorMatte", json!({"color": color, "seconds": seconds})).unwrap()["item"].clone();
        s.execute("timeline.place", json!({"item": item, "track": track, "time": 0})).unwrap()["clips"][0].as_u64().unwrap()
    }

    /// The colour at a place in the picture, both as fractions.
    fn pixel(s: &mut Session, second: f64, x: f64, y: f64) -> [u8; 3] {
        let id = s.state.active_sequence.unwrap();
        let provider = s.media.provider(s.project.clone(), s.services.clone());
        let t = s.sequence_rate().snap(Tick(ticks(second)));
        let image = render::render_sequence(&s.project, id, t, RenderOptions::default(), &provider);
        let (column, row) = ((x * (image.w as f64 - 1.0)) as usize, (y * (image.h as f64 - 1.0)) as usize);
        let at = (row * image.w as usize + column) * 4;
        image.over_black_rgba8()[at..at + 3].try_into().unwrap()
    }

    fn close(a: [u8; 3], b: [u8; 3]) -> bool {
        a.iter().zip(b).all(|(a, b)| a.abs_diff(b) < 24)
    }

    fn recipe(s: &mut Session, request: Value) -> Value {
        run(s, None, serde_json::from_value::<Recipe>(request).unwrap()).unwrap()
    }

    const GREY: [u8; 3] = [128; 3];

    #[test]
    fn a_name_banner_shows_and_leaves_in_both_shapes() {
        for (w, h, y) in [(360, 640, 0.66), (640, 360, 0.80)] {
            let mut s = video(w, h, 5.0);
            recipe(&mut s, json!({"recipe": "lower_third", "title": "Asha Rao", "subtitle": "Architect", "start": 1.0, "seconds": 3.0}));
            assert!(close(pixel(&mut s, 0.5, 0.1, y), GREY));
            assert!(pixel(&mut s, 2.5, 0.1, y)[0] < 80, "the dark panel is there");
            assert!(close(pixel(&mut s, 4.5, 0.1, y), GREY));
        }
    }

    #[test]
    fn a_progress_bar_grows_from_left_to_right() {
        let mut s = video(640, 360, 4.0);
        recipe(&mut s, json!({"recipe": "progress_bar", "color": "#ff0000"}));
        assert!(pixel(&mut s, 2.0, 0.25, 1.0)[1] < 90);
        assert!(close(pixel(&mut s, 2.0, 0.75, 1.0), GREY));
        assert!(pixel(&mut s, 3.9, 0.9, 1.0)[1] < 90);
    }

    #[test]
    fn a_graphic_that_hangs_over_an_edge_shows_the_part_inside() {
        let mut s = video(640, 360, 3.0);
        for (position, x, y) in [([0.0, 180.0], 0.0, 0.5), ([320.0, 0.0], 0.5, 0.0), ([640.0, 180.0], 1.0, 0.5), ([320.0, 360.0], 0.5, 1.0)] {
            let mut g = Graphic::new(When { start: 0.0, seconds: 3.0 }).unwrap();
            g.shape(&mut s, "rectangle", position, [100.0, 100.0], json!({"fill_color": "#ff0000"})).unwrap();
            let [red, green, _] = pixel(&mut s, 1.5, x, y);
            assert!(red > 200 && green < 60, "{position:?}: {red} {green}");
        }
    }

    #[test]
    fn a_spotlight_darkens_only_the_outside() {
        let mut s = video(640, 360, 3.0);
        let area = json!({"x": 0.4, "y": 0.4, "width": 0.2, "height": 0.2});
        recipe(&mut s, json!({"recipe": "callout", "mark": "spotlight", "area": area, "start": 0.0, "seconds": 3.0}));
        assert!(close(pixel(&mut s, 1.5, 0.5, 0.5), GREY));
        assert!(pixel(&mut s, 1.5, 0.1, 0.1)[0] < 90);
        for mark in ["box", "circle", "underline", "arrow"] {
            recipe(&mut s, json!({"recipe": "callout", "mark": mark, "area": area, "start": 0.0, "seconds": 2.0}));
        }
        let outside = json!({"recipe": "callout", "mark": "box", "area": {"x": 0.9, "y": 0.4, "width": 0.4, "height": 0.2}, "start": 0.0, "seconds": 2.0});
        assert!(run(&mut s, None, serde_json::from_value(outside).unwrap()).is_err());
    }

    #[test]
    fn a_split_screen_fills_each_half_without_squeezing() {
        let mut s = video(360, 640, 3.0);
        let first = clips(&mut s, "video").unwrap()[0].id;
        let second = matte(&mut s, "#ff0000", "new", 3.0);
        recipe(&mut s, json!({"recipe": "split_screen", "clips": [second, first], "layout": "stacked"}));
        assert!(pixel(&mut s, 1.0, 0.5, 0.25)[1] < 60, "red is on top");
        assert!(close(pixel(&mut s, 1.0, 0.5, 0.75), GREY));
        assert!(run(&mut s, None, Recipe::SplitScreen(SplitScreen { clips: vec![first], layout: Layout::Stacked })).is_err());
    }

    #[test]
    fn counters_charts_cards_and_end_cards_are_drawn() {
        let mut s = video(640, 360, 4.0);
        let end = s.active_sequence().unwrap().duration().0;
        recipe(&mut s, json!({"recipe": "counter", "from": 0, "to": 12500, "prefix": "₹", "start": 0.0, "seconds": 3.0}));
        recipe(&mut s, json!({"recipe": "bar_chart", "bars": [{"label": "May", "value": 2}, {"label": "June", "value": 4}], "color": "#ff0000", "start": 0.0, "seconds": 3.0}));
        assert!(pixel(&mut s, 2.0, 0.71, 0.5)[1] < 60, "June's bar is tall");
        // beside the counter, which is still in the middle
        assert!(close(pixel(&mut s, 2.0, 0.18, 0.4), GREY), "May's bar is shorter");
        recipe(&mut s, json!({"recipe": "glass_card", "area": {"x": 0.1, "y": 0.1, "width": 0.3, "height": 0.2}, "text": "Hello", "start": 0.0, "seconds": 3.0}));
        assert!(pixel(&mut s, 1.5, 0.12, 0.12)[0] > 134, "the glass is lighter");
        recipe(&mut s, json!({"recipe": "watermark", "text": "v-frames"}));
        recipe(&mut s, json!({"recipe": "end_card", "title": "Thanks", "subtitle": "Follow for more", "seconds": 3.0}));
        assert_eq!(s.active_sequence().unwrap().duration().0, end + ticks(3.0));
        assert!(pixel(&mut s, 5.5, 0.05, 0.05)[0] < 40);
    }

    #[test]
    fn grain_is_light_and_covers_everything() {
        let mut s = video(320, 180, 2.0);
        recipe(&mut s, json!({"recipe": "smooth_gradients"}));
        assert!(close(pixel(&mut s, 1.0, 0.5, 0.5), GREY));
    }

    #[test]
    fn a_steady_clip_needs_no_flicker_repair() {
        let mut s = video(160, 90, 1.0);
        let clip = clips(&mut s, "video").unwrap()[0].id;
        assert!(run(&mut s, None, Recipe::Deflicker { clip }).unwrap_err().message.contains("steady"));
        // and one that flickers gets it
        for i in 0..30 {
            let time = s.sequence_rate().tick_of(i).0;
            s.execute("effects.setParam", json!({"clip": clip, "effect": "opacity", "param": "opacity", "value": if i % 2 == 0 { 100 } else { 90 }, "time": time, "keyframe": true, "interp": "hold"})).unwrap();
        }
        let before = pixel(&mut s, 0.5, 0.5, 0.5)[0].abs_diff(pixel(&mut s, 0.5 + 1.0 / 30.0, 0.5, 0.5)[0]);
        run(&mut s, None, Recipe::Deflicker { clip }).unwrap();
        let after = pixel(&mut s, 0.5, 0.5, 0.5)[0].abs_diff(pixel(&mut s, 0.5 + 1.0 / 30.0, 0.5, 0.5)[0]);
        assert!(after < before, "{after} is less than {before}");
    }

    #[test]
    fn flicker_is_cancelled_but_cuts_stay() {
        let flicker: Vec<f64> = (0..20).map(|i| if i % 2 == 0 { 50.0 } else { 52.0 }).collect();
        let fix = corrections(&flicker);
        assert!(fix[8] > 0.0 && fix[9] < 0.0);
        let cut: Vec<f64> = (0..20).map(|i| if i < 10 { 20.0 } else { 60.0 }).collect();
        assert!(corrections(&cut).iter().all(|stop| stop.abs() < 1e-9));
    }

    #[test]
    fn room_tone_comes_from_the_quietest_second() {
        let mut peaks = vec![200u8; 100];
        peaks[40..60].fill(5);
        assert_eq!(quiet_part(&peaks), Some(2.0));
        assert_eq!(quiet_part(&[200; 100]), None);
        // digital silence is a missing recording, not a room
        assert_eq!(quiet_part(&[0; 100]), None);
    }

    #[test]
    fn numbers_read_well() {
        assert_eq!(shown(1_234_567.0, true), "1,234,567");
        assert_eq!(shown(-999.5, false), "-999.5");
        assert_eq!(shown(-0.2, true), "0");
    }
}
