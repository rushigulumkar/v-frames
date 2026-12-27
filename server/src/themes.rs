//! Design themes: 215 styles, each with its colours, fonts, background, card, icons, movement,
//! transitions and finish. The table is `assets/themes.txt`; `docs/THEMES.md` explains the parts.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use filmcraft_engine::project::ItemId;
use filmcraft_engine::project::ParamValue;
use filmcraft_engine::{EngineError, Session};
use filmcraft_text::TextStyle;
use image::RgbaImage;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::assets;
use crate::design::{Area, Graphic, Stage, When, adjustment, keyframe, set, ticks};
use crate::engine::TICKS_PER_SECOND;
use crate::materials::{self, Kind};
use crate::recipes::{Clip, Step, chosen, clips, refuse};

type Rgb = [u8; 3];

#[derive(Clone, Debug)]
pub struct Theme {
    pub number: u32,
    pub name: &'static str,
    pub group: &'static str,
    pub look: &'static str,
    /// Background, letters, accent, and two more.
    pub colors: [Rgb; 5],
    heading: &'static str,
    body: &'static str,
    background: &'static str,
    card: &'static str,
    icons: &'static str,
    entrance: &'static str,
    transitions: Vec<&'static str>,
    finish: Vec<(&'static str, f64)>,
    /// A picture that this theme lives from, when shapes and patterns aren't enough.
    picture: &'static str,
}

fn hex(color: &str) -> Option<Rgb> {
    let digits = color.trim().trim_start_matches('#');
    if digits.len() != 6 || !digits.is_ascii() {
        return None;
    }
    let part = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).ok();
    Some([part(0)?, part(2)?, part(4)?])
}

fn css([r, g, b]: Rgb) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn mix(a: Rgb, b: Rgb, part: f64) -> Rgb {
    std::array::from_fn(|i| (f64::from(a[i]) * (1.0 - part) + f64::from(b[i]) * part).round() as u8)
}

fn light(color: Rgb) -> f64 {
    let [r, g, b] = color.map(|v| {
        let v = f64::from(v) / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    });
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// How well two colours can be told apart, from 1 to 21. Words need 4.5.
fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (a, b) = (light(a), light(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

const BLACK: Rgb = [16, 16, 18];
const WHITE: Rgb = [255, 255, 255];

fn readable(wanted: Rgb, on: Rgb, enough: f64) -> Rgb {
    if contrast(wanted, on) >= enough { wanted } else if contrast(WHITE, on) > contrast(BLACK, on) { WHITE } else { BLACK }
}

static THEMES: LazyLock<Vec<Theme>> = LazyLock::new(|| include_str!("../assets/themes.txt").lines().filter(|l| !l.starts_with('#')).filter_map(read).collect());

fn read(line: &'static str) -> Option<Theme> {
    let [number, name, group, look, colors, heading, body, background, card, icons, entrance, transitions, finish, picture] = line.split('|').collect::<Vec<_>>().try_into().ok()?;
    let colors: Vec<Rgb> = colors.split(' ').filter_map(hex).collect();
    Some(Theme {
        number: number.parse().ok()?,
        name,
        group,
        look,
        colors: colors.try_into().ok()?,
        heading,
        body,
        background,
        card,
        icons,
        entrance,
        transitions: transitions.split(' ').collect(),
        finish: finish.split(',').filter(|f| !f.is_empty()).map(|f| f.split_once(':').map_or((f, 0.0), |(name, much)| (name, much.parse().unwrap_or(0.0)))).collect(),
        picture,
    })
}

/// What people call a style, and the themes they mean, best first.
const CALLED: &[(&str, &[u32])] = &[
    ("modern", &[33, 1, 44, 207, 35]), ("trendy", &[33, 53, 47, 2]), ("apple", &[2, 33, 3]), ("startup", &[33, 86, 1]), ("saas", &[33, 1, 40]), ("tech", &[40, 1, 79]), ("ai", &[32, 44]),
    ("corporate", &[34, 25, 66]), ("business", &[34, 33, 40]), ("clean", &[18, 35, 212]), ("simple", &[18, 23]), ("elegant", &[29, 28, 160]), ("luxury", &[28, 169, 29]), ("premium", &[28, 26]),
    ("wedding", &[99, 160, 193]), ("cute", &[70, 9, 62]), ("kids", &[65, 64, 9]), ("school", &[100, 96, 42]), ("gaming", &[78, 130, 91]), ("game", &[69, 130, 132]), ("sport", &[55, 176]), ("sports", &[55, 176]),
    ("fitness", &[55, 207]), ("news", &[41, 36]), ("documentary", &[198, 36, 142]), ("movie", &[198, 197]), ("film", &[142, 198]), ("horror", &[203, 201]), ("scary", &[203, 201]), ("gothic", &[199, 201, 200]),
    ("retro", &[142, 145, 83]), ("vintage", &[142, 184, 31]), ("80s", &[145, 143, 147]), ("90s", &[111, 128, 195]), ("70s", &[140, 149, 157]), ("60s", &[181, 179]), ("50s", &[158, 159, 178]), ("2000s", &[126, 135]),
    ("neon", &[78, 146, 145]), ("hacker", &[81, 80]), ("coding", &[81, 38]), ("comic", &[179, 53]), ("paper", &[95, 27, 97]), ("scrapbook", &[92, 104, 105]), ("journal", &[96, 105]), ("sketch", &[96, 100]),
    ("nature", &[187, 189]), ("eco", &[187, 31]), ("food", &[43, 158, 22]), ("travel", &[186, 192, 155]), ("japanese", &[192, 30, 70]), ("space", &[90, 204]), ("dreamy", &[48, 47, 44]), ("soft", &[7, 48, 22]),
    ("bold", &[53, 19, 54]), ("colorful", &[50, 49, 147]), ("colourful", &[50, 49, 147]), ("dark", &[26, 197, 28]), ("light", &[18, 35, 7]), ("party", &[50, 139, 124]), ("fashion", &[36, 29, 124]), ("magazine", &[36, 43]),
    ("beauty", &[136, 48, 29]), ("crypto", &[40, 78]), ("finance", &[40, 28, 34]), ("medical", &[212, 8, 25]), ("christmas", &[163, 65]), ("halloween", &[200, 203, 75]), ("anime", &[71, 70]), ("glass", &[1, 2, 3]),
    ("gradient", &[45, 44, 47]), ("minimal", &[18, 20, 19]), ("cinematic", &[198]), ("street", &[120, 119]), ("magic", &[200, 205, 204]), ("history", &[205, 165, 184]), ("podcast", &[47, 22, 36]),
];

fn words(text: &str) -> Vec<String> {
    text.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty() && !["style", "theme", "video", "the", "a", "in", "and", "look", "like"].contains(w)).map(str::to_string).collect()
}

/// The themes that suit these words, best first. Without words, all of them.
pub fn search(wanted: &str) -> Vec<&'static Theme> {
    if let Ok(number) = wanted.trim().trim_start_matches('#').parse::<u32>() {
        return THEMES.iter().filter(|t| t.number == number).collect();
    }
    let asked = words(wanted);
    if asked.is_empty() {
        return THEMES.iter().collect();
    }
    let mut found: Vec<(u32, &Theme)> = THEMES
        .iter()
        .filter_map(|t| {
            let (name, group, look) = (words(t.name), words(t.group), words(t.look));
            let near = |all: &[String], w: &String| all.contains(w) || (w.len() > 3 && all.iter().any(|n| n.len() > 3 && (n.starts_with(w.as_str()) || w.starts_with(n.as_str()))));
            let mut much = if name == asked { 1000 } else { 0 };
            for word in &asked {
                much += if name.contains(word) { 100 } else if near(&name, word) { 70 } else { 0 };
                // the description counts only for words the name doesn't have
                much += if near(&look, word) && !name.contains(word) { 25 } else { 0 } + if near(&group, word) { 10 } else { 0 };
                if let Some((_, meant)) = CALLED.iter().find(|(said, _)| said == word)
                    && let Some(place) = meant.iter().position(|n| *n == t.number)
                {
                    // a word people use for a style beats a name that happens to have it, such as Swiss Modernism
                    much += 300 - 50 * place.min(5) as u32;
                }
            }
            // of two that fit, the shorter name is the plainer style
            (much > 0).then(|| (much * 10 - (name.len() as u32).min(9), t))
        })
        .collect();
    found.sort_by_key(|(much, t)| (std::cmp::Reverse(*much), t.number));
    found.into_iter().map(|(_, t)| t).collect()
}

pub fn find(wanted: &str) -> Step<Theme> {
    if words(wanted).is_empty() {
        return Err(refuse("Name a theme, such as Bento grid. find_themes lists all of them."));
    }
    search(wanted).first().map(|t| (*t).clone()).ok_or_else(|| refuse(&format!("There is no theme like “{wanted}”. find_themes lists all of them.")))
}

/// What to know about a theme before using it.
pub fn about(t: &Theme) -> Value {
    let mut about = json!({
        "number": t.number, "name": t.name, "group": t.group, "look": t.look,
        "colors": {"background": css(t.colors[0]), "letters": css(t.colors[1]), "accent": css(t.colors[2]), "second": css(t.colors[3]), "third": css(t.colors[4])},
        "fonts": [t.heading, t.body], "background": t.background, "cards": t.card, "icons": t.icons, "movement": t.entrance, "transitions": t.transitions,
        "finish": t.finish.iter().map(|(name, _)| *name).collect::<Vec<_>>(),
    });
    if !t.picture.is_empty() {
        about["suitsAPicture"] = json!(t.picture);
    }
    about
}

/// Which theme, and what the person wants different about it.
#[derive(Clone, Debug, Deserialize)]
pub struct Wanted {
    theme: String,
    /// Other colours, in the order background, letters, accent, second, third. Fewer is fine.
    #[serde(default)]
    colors: Vec<String>,
    /// Other fonts, for titles and for the rest. One is enough.
    #[serde(default)]
    fonts: Vec<String>,
    /// The project's pictures, filled in by the server.
    #[serde(skip)]
    pub folder: PathBuf,
}

impl Wanted {
    fn theme(&self) -> Step<Theme> {
        assets::fonts();
        let mut theme = find(&self.theme)?;
        for (own, wanted) in theme.colors.iter_mut().zip(&self.colors) {
            if !wanted.trim().is_empty() {
                *own = hex(wanted).ok_or_else(|| refuse("Write the colours like #ffd400"))?;
            }
        }
        for (own, wanted) in [&mut theme.heading, &mut theme.body].into_iter().zip(&self.fonts) {
            if !wanted.trim().is_empty() {
                *own = family(wanted).ok_or_else(|| refuse(&format!("v-frames has no font {wanted}. The themes in find_themes name their fonts, and there are also {}", assets::MORE_FONTS.join(", "))))?;
            }
        }
        Ok(theme)
    }

    /// Put a drawn picture into the project, or find it there when it was drawn before.
    fn keep(&self, s: &mut Session, name: &str, recipe: &str, draw: impl FnOnce() -> Step<RgbaImage>) -> Step<u64> {
        let mark: String = Sha256::digest(format!("1 {recipe}")).iter().take(4).map(|b| format!("{b:02x}")).collect();
        let file = format!("{name}, {mark}.png");
        for item in materials::items_of(s, Kind::Image) {
            if s.project.item(ItemId(item)).is_some_and(|i| i.name == file) {
                return Ok(item);
            }
        }
        let path = self.folder.join(&file);
        if !path.is_file() {
            assets::save(&draw()?, &path)?;
        }
        let added = materials::import(s, &path, Kind::Image).map_err(|e| EngineError::Other(e.message))?;
        added["item"].as_u64().ok_or_else(|| refuse("The picture could not be added"))
    }
}

/// A font by its name, however it is written.
fn family(wanted: &str) -> Option<&'static str> {
    let short = |name: &str| name.split_whitespace().collect::<String>().to_lowercase();
    let own = THEMES.iter().flat_map(|t| [t.heading, t.body]);
    assets::MORE_FONTS.iter().copied().chain(own).find(|name| short(name) == short(wanted))
}

/// The five colours that move, from a gradient. Its two ends come first: they are what people see in
/// it, and what lies between them appears by itself where they meet.
fn five(colors: &[String]) -> [Rgb; 5] {
    let all: Vec<Rgb> = colors.iter().filter_map(|c| hex(c)).collect();
    let along = |at: f64| {
        let at = at * all.len().saturating_sub(1) as f64;
        all.get(at.floor() as usize).zip(all.get(at.ceil() as usize)).map_or([0; 3], |(a, b)| mix(*a, *b, at.fract()))
    };
    if all.len() < 3 { [0.0, 1.0, 0.0, 1.0, 0.5].map(along) } else { [0.0, 1.0, 0.5, 0.25, 0.75].map(along) }
}

/// The lowest track that has nothing above it from `start` for `seconds`.
pub fn above(s: &mut Session, start: f64, seconds: f64) -> Step<String> {
    let (from, to) = (ticks(start), ticks(start + seconds));
    let free = clips(s, "video")?.iter().filter(|c| c.start < to && c.start + c.length > from).map(|c| c.track + 1).max().unwrap_or(0);
    let tracks = s.active_sequence().ok_or(EngineError::NoSequence)?.video_tracks.len();
    Ok(if free < tracks { format!("V{}", free + 1) } else { "new".into() })
}

pub fn lay(s: &mut Session, item: &Value, track: &str, start: f64, seconds: f64) -> Step<u64> {
    let placed = s.execute("timeline.place", json!({"item": item, "track": track, "time": ticks(start), "duration": ticks(seconds), "audio": false}))?;
    placed["clips"][0].as_u64().ok_or_else(|| refuse("It could not be placed on the timeline"))
}

fn check(when: When) -> Step<()> {
    if (0.0..=36_000.0).contains(&when.start) && (0.3..=3_600.0).contains(&when.seconds) { Ok(()) } else { Err(refuse("Give a start of 0 or more and 0.3 to 3600 seconds")) }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Background {
    #[serde(flatten)]
    pub wanted: Wanted,
    #[serde(flatten)]
    when: When,
    /// Another pattern, surface or painting than the theme's own.
    background: Option<String>,
}

/// The name of a pattern, and how strong and large it is.
fn pattern(wanted: &str) -> Option<(usize, f64)> {
    let (name, strength) = match wanted.rsplit_once(' ') {
        Some((name, number)) if number.parse::<f64>().is_ok() => (name, number.parse().unwrap_or(50.0)),
        _ => (wanted, 50.0),
    };
    filmcraft_engine::project::effect::PATTERNS.iter().position(|p| p.eq_ignore_ascii_case(name.trim())).map(|at| (at, strength))
}

pub fn patterns() -> &'static [&'static str] {
    filmcraft_engine::project::effect::PATTERNS
}

impl Background {
    pub fn add(&self, s: &mut Session) -> Step<Value> {
        check(self.when)?;
        let (stage, theme) = (Stage::of(s)?, self.wanted.theme()?);
        let wanted = self.background.as_deref().unwrap_or(theme.background);
        let track = above(s, self.when.start, self.when.seconds)?;
        let [ground, letters, a, b, c] = theme.colors;
        if let Some(name) = wanted.strip_prefix("grad:") {
            let gradient = assets::gradient(name).ok_or_else(|| refuse(&format!("There is no gradient {name}. Look for one with find_graphics, with words such as: blue purple")))?;
            let colors = five(&gradient.colors);
            let matte = s.execute("file.newColorMatte", json!({"color": css(colors[0]), "seconds": self.when.seconds}))?["item"].clone();
            let clip = lay(s, &matte, &track, self.when.start, self.when.seconds)?;
            s.execute("effects.apply", json!({"clips": [clip], "effect": "moving_background"}))?;
            let mut values = vec![("pattern", json!("Mesh Gradient")), ("amount", json!(65)), ("seed", json!(theme.number))];
            let names = ["color1", "color2", "color3", "color4", "color5"];
            values.extend(names.into_iter().zip(colors).map(|(name, color)| (name, json!(css(color)))));
            set(s, clip, "moving_background", &values)?;
            // words may lie anywhere on it, so they must be seen on its hardest place
            let least = |on: Rgb| colors.iter().map(|c| contrast(on, *c)).fold(f64::MAX, f64::min);
            let best = [letters, [255; 3], [17; 3]].into_iter().max_by(|a, b| least(*a).total_cmp(&least(*b))).unwrap_or(letters);
            return Ok(json!({"clip": clip, "theme": theme.name, "background": wanted, "track": track, "letters": css(best), "easyToRead": least(best) >= 4.5}));
        }
        if let Some((kind, strength)) = pattern(wanted) {
            let matte = s.execute("file.newColorMatte", json!({"color": css(ground), "seconds": self.when.seconds}))?["item"].clone();
            let clip = lay(s, &matte, &track, self.when.start, self.when.seconds)?;
            s.execute("effects.apply", json!({"clips": [clip], "effect": "moving_background"}))?;
            set(s, clip, "moving_background", &[
                ("pattern", json!(filmcraft_engine::project::effect::PATTERNS[kind])),
                ("color1", json!(css(ground))),
                ("color2", json!(css(a))),
                ("color3", json!(css(b))),
                ("color4", json!(css(c))),
                ("color5", json!(css(mix(a, c, 0.5)))),
                ("amount", json!(strength.clamp(0.0, 100.0))),
                ("seed", json!(theme.number)),
            ])?;
            return Ok(json!({"clip": clip, "theme": theme.name, "background": wanted, "track": track}));
        }
        let painting = wanted.starts_with("art:");
        let (w, h) = (stage.w as u32, stage.h as u32);
        let short = wanted.split_once(':').map_or(wanted, |(_, name)| name).to_string();
        let name = format!("Theme {} {short}", if painting { "painting" } else { "surface" });
        let item = self.wanted.keep(s, &name, &format!("{wanted} {w} {h} {}", css(ground)), || assets::fill(wanted, w, h, ground, if painting { 0.35 } else { 0.85 }))?;
        let clip = lay(s, &json!(item), &track, self.when.start, self.when.seconds)?;
        if painting {
            // a still picture comes to life with a slow move towards it
            keyframe(s, clip, "motion", "scale", self.when.start, json!(100), "linear")?;
            keyframe(s, clip, "motion", "scale", self.when.start + self.when.seconds - 0.05, json!(100.0 + self.when.seconds.min(12.0)), "linear")?;
        }
        Ok(json!({"clip": clip, "theme": theme.name, "background": wanted, "track": track, "made": [{"item": item, "from": wanted}]}))
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum What {
    Title,
    Card,
    Cards,
    Quote,
    Number,
    Banner,
    List,
    Chat,
    Window,
    End,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Item {
    title: String,
    text: String,
    icon: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Piece {
    #[serde(flatten)]
    pub wanted: Wanted,
    kind: What,
    #[serde(default)]
    title: String,
    #[serde(default)]
    text: String,
    #[serde(default)]
    icon: String,
    #[serde(default, alias = "cards")]
    items: Vec<Item>,
    #[serde(flatten)]
    when: When,
    area: Option<Area>,
}

/// A rectangle in pixels.
#[derive(Clone, Copy, Debug)]
struct Rect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

impl Rect {
    fn centre(self) -> [f64; 2] {
        [self.x + self.w / 2.0, self.y + self.h / 2.0]
    }

    fn inside(self, across: f64, down: f64) -> Self {
        Self { x: self.x + across, y: self.y + down, w: (self.w - across * 2.0).max(1.0), h: (self.h - down * 2.0).max(1.0) }
    }

    /// This much from the top, and what is left below it.
    fn cut(self, height: f64) -> (Self, Self) {
        let height = height.min(self.h);
        (Self { h: height, ..self }, Self { y: self.y + height, h: self.h - height, ..self })
    }
}

/// Words broken into lines, as large as fits.
struct Block {
    lines: Vec<String>,
    size: f64,
    lead: f64,
    font: &'static str,
}

impl Block {
    fn fit(text: &str, font: &'static str, heading: bool, room: Rect, most: f64) -> Self {
        let font = assets::suited(font, text, heading);
        let style = if heading { assets::heavy(font) } else { "Regular" };
        // these are drawn as capitals; some have no small letters worth showing
        let text = if heading && ["Anton", "Bebas Neue", "Monoton", "Cinzel", "Archivo Black"].contains(&font) { text.to_uppercase() } else { text.to_string() };
        let wide = |line: &str| f64::from(filmcraft_text::measure(line, &TextStyle { family: font.into(), style: style.into(), size: 100.0, ..TextStyle::default() })) / 100.0;
        let lead = if heading { 1.14 } else { 1.34 };
        let mut size = most;
        loop {
            let mut lines: Vec<String> = Vec::new();
            for part in text.trim().lines() {
                let mut line = String::new();
                for word in part.split_whitespace() {
                    let longer = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
                    if !line.is_empty() && wide(&longer) * size > room.w {
                        lines.push(std::mem::replace(&mut line, word.to_string()));
                    } else {
                        line = longer;
                    }
                }
                lines.push(line);
            }
            let fits = lines.len() as f64 * size * lead <= room.h && lines.iter().all(|l| wide(l) * size <= room.w);
            if fits || size < most * 0.12 {
                return Self { lines, size, lead, font };
            }
            size *= 0.94;
        }
    }

    fn height(&self) -> f64 {
        self.lines.len() as f64 * self.size * self.lead
    }
}

/// The same card style, with how it sits on what is behind it.
struct Panel {
    fill: Rgb,
    ink: Rgb,
}

struct Painter<'a> {
    s: &'a mut Session,
    theme: Theme,
    stage: Stage,
    when: When,
    g: Graphic,
    icons: Vec<(String, [f64; 2], f64, Rgb)>,
    /// When the next part comes in, in seconds after the start.
    next: f64,
    turn: u32,
    /// A glass card blurs what is behind it. More than one would each take a track.
    glass: bool,
}

const FADE: f64 = 0.5;

impl Painter<'_> {
    /// Everything that is drawn comes in the theme's own way.
    fn enter(&mut self, layer: u64, home: [f64; 2], words: Option<&str>) -> Step<()> {
        let at = self.next.min(self.when.seconds * 0.6);
        let long = FADE.min(self.when.seconds * 0.3);
        let step = self.stage.short;
        self.turn += 1;
        let turn = self.turn;
        let eased = |f: &dyn Fn(f64) -> Value| -> Vec<(f64, Value)> { (0..=6).map(|i| (at + long * f64::from(i) / 6.0, f(1.0 - (1.0 - f64::from(i) / 6.0f64).powi(3)))).collect() };
        let from = |across: f64, down: f64| eased(&move |p| json!({"opacity": (p * 160.0).min(100.0), "position": [home[0] + across * (1.0 - p), home[1] + down * (1.0 - p)]}));
        let keys: Vec<(f64, Value)> = match self.theme.entrance {
            "still" => vec![(0.0, json!({"opacity": 0})), (at, json!({"opacity": 0})), (at + 0.03, json!({"opacity": 100}))],
            "rise" => from(0.0, step * 0.05),
            "slide" => from(-step * 0.14, 0.0),
            "wipe" if words.is_none() => eased(&|p| json!({"opacity": if p > 0.0 { 100 } else { 0 }, "scale_width": (p * 100.0).max(0.1)})),
            "wipe" => from(-step * 0.05, 0.0),
            "grow" => eased(&|p| json!({"opacity": (p * 130.0).min(100.0), "scale": 82.0 + 18.0 * p})),
            "pop" => [(0.0, 55.0, 0.0), (0.35, 108.0, 100.0), (0.6, 97.0, 100.0), (0.85, 101.0, 100.0), (1.0, 100.0, 100.0)].map(|(t, scale, seen)| (at + t * long, json!({"scale": scale, "opacity": seen}))).into(),
            "drop" => [(0.0, -0.3, 0.0), (0.45, 0.0, 100.0), (0.62, -0.03, 100.0), (0.8, 0.0, 100.0), (1.0, 0.0, 100.0)].map(|(t, up, seen)| (at + t * long, json!({"position": [home[0], home[1] + up * step], "opacity": seen}))).into(),
            "type" if words.is_some_and(|w| !w.is_empty()) => {
                let all: Vec<char> = words.unwrap_or_default().chars().collect();
                // letters appear at a pace that can be read along, and are all there well before the end
                let steps = all.len().min(24);
                let whole = (all.len() as f64 * 0.045).min(self.when.seconds * 0.35);
                let mut keys = vec![(0.0, json!({"text": ""}))];
                keys.extend((1..=steps).map(|i| (at + whole * i as f64 / steps as f64, json!({"text": all[..all.len() * i / steps].iter().collect::<String>()}))));
                self.next = self.next.max(at + whole - 0.05);
                keys
            }
            // paper that is moved by hand between two pictures, twelve or fewer a second
            "step" | "shake" => {
                let hard = self.theme.entrance == "shake";
                let (pause, much) = if hard { (0.05, step * 0.012) } else { (0.24, step * 0.0016) };
                let places = if hard { 7 } else { ((self.when.seconds - at) / pause).min(40.0) as u32 };
                let mut keys = vec![(0.0, json!({"opacity": 0})), (at, json!({"opacity": 0})), (at + 0.03, json!({"opacity": 100}))];
                for i in 0..places {
                    let wild = |n: u32| (f64::from((turn * 31 + i * 17 + n * 47) % 101) / 50.0 - 1.0) * much * if hard { 1.0 - f64::from(i) / f64::from(places - 1) } else { 1.0 };
                    let place = json!({"position": [home[0] + wild(1), home[1] + wild(2)], "rotation": wild(3) / step * if hard { 220.0 } else { 260.0 }});
                    let begin = at + pause * f64::from(i);
                    keys.extend([(begin, place.clone()), (begin + pause * 0.9, place)]);
                }
                keys
            }
            _ => eased(&|p| json!({"opacity": p * 100.0})),
        };
        if self.theme.entrance == "wipe" && words.is_none() {
            // the width grows on its own, and whether it may can't change over time
            self.g.fix(self.s, layer, json!({"uniform_scale": false}))?;
        }
        self.g.animate(self.s, layer, &keys)?;
        self.next += 0.09;
        Ok(())
    }

    fn shape(&mut self, form: &str, r: Rect, props: Value) -> Step<u64> {
        let layer = self.g.shape(self.s, form, r.centre(), [r.w, r.h], props)?;
        let stay = self.next;
        self.enter(layer, r.centre(), None)?;
        // the parts of one card come in together
        self.next = stay;
        Ok(layer)
    }

    /// `side` is "left" or "center". Gives the height it took.
    fn words(&mut self, block: &Block, r: Rect, side: &str, color: Rgb, heading: bool) -> Step<f64> {
        let x = if side == "center" { r.x + r.w / 2.0 } else { r.x };
        let style = if heading { assets::heavy(block.font) } else { "Regular" };
        for (i, line) in block.lines.iter().enumerate().filter(|(_, l)| !l.is_empty()) {
            let at = [x, r.y + block.size * (0.84 + i as f64 * block.lead)];
            let request = json!({"text": line, "position": at, "size": block.size, "font": block.font, "fontStyle": style});
            let layer = self.g.add(self.s, "graphics.newText", request, json!({"align": side, "fill_color": css(color)}))?;
            self.enter(layer, at, Some(line))?;
        }
        Ok(block.height())
    }

    fn icon(&mut self, wanted: &str, centre: [f64; 2], size: f64, color: Rgb) -> Step<()> {
        let id = assets::meant(wanted, self.theme.icons)?;
        self.icons.push((id, centre, size, color));
        Ok(())
    }

    /// A card in the theme's style. `nth` picks another of the theme's colours where cards are colourful.
    fn panel(&mut self, r: Rect, style: &str, nth: Option<usize>) -> Step<Panel> {
        let [ground, letters, a, b, c] = self.theme.colors;
        let u = self.stage.short;
        let dark = light(ground) < 0.2;
        let surface = if dark { mix(ground, WHITE, 0.10) } else { mix(ground, WHITE, 0.72) };
        let color = nth.map(|n| [a, b, c][n % 3]);
        let radius = |part: f64| (u * part).min(r.w.min(r.h) / 2.0);
        let shadow = |away: f64, blur: f64, much: f64| json!({"shadow": true, "shadow_color": "#000000", "shadow_opacity": much, "shadow_angle": 90, "shadow_distance": u * away, "shadow_blur": u * blur});
        let with = |mut base: Value, more: Value| {
            if let (Some(base), Value::Object(more)) = (base.as_object_mut(), more) {
                base.extend(more);
            }
            base
        };
        let fill = match style {
            "glass" => {
                if self.glass && self.g.is_new() {
                    let blur = adjustment(self.s, ticks(self.when.start), self.when.seconds)?;
                    set(self.s, blur, "motion", &[
                        ("uniform_scale", json!(false)),
                        ("scale", json!(r.h / self.stage.h * 100.0)),
                        ("scale_width", json!(r.w / self.stage.w * 100.0)),
                        ("position", json!(r.centre())),
                    ])?;
                    self.s.execute("effects.apply", json!({"clips": [blur], "effect": "gaussian_blur"}))?;
                    set(self.s, blur, "gaussian_blur", &[("blurriness", json!(u * 0.035)), ("repeat_edge", json!(true))])?;
                    let end = self.when.start + self.when.seconds;
                    for (second, seen) in [(self.when.start, 0), (self.when.start + 0.3, 100), (end - 0.25, 100), (end - 0.05, 0)] {
                        keyframe(self.s, blur, "opacity", "opacity", second, json!(seen), "linear")?;
                    }
                }
                // the blur is a plain rectangle, so the corners of the glass stay nearly square over it
                let round = if self.glass { 0.004 } else { 0.03 };
                self.shape("rectangle", r, json!({"fill_color": css(mix(ground, if dark { WHITE } else { ground }, 0.06)), "background": false, "corner_radius": radius(round), "opacity": 100, "fill_kind": "Solid"}))?;
                let glow = json!({"fill_kind": "Linear Gradient", "gradient_start": css(mix(ground, WHITE, 0.42)), "gradient_end": css(mix(ground, a, 0.16)), "gradient_angle": 38, "corner_radius": radius(round), "stroke": true, "stroke_type": "inner", "stroke_width": u * 0.0022, "stroke_color": css(mix(ground, WHITE, if dark { 0.62 } else { 0.95 }))});
                self.shape("rectangle", r, glow)?;
                mix(ground, WHITE, 0.2)
            }
            "hard" => {
                let fill = color.unwrap_or(surface);
                let edge = if dark { letters } else { BLACK };
                let props = json!({"fill_color": css(fill), "corner_radius": radius(0.012), "stroke": true, "stroke_type": "inner", "stroke_width": u * 0.007, "stroke_color": css(edge),
                    "shadow": true, "shadow_color": css(edge), "shadow_opacity": 100, "shadow_angle": 135, "shadow_distance": u * 0.02, "shadow_blur": 0});
                self.shape("rectangle", r, props)?;
                fill
            }
            "clay" => {
                let fill = mix(color.unwrap_or(surface), WHITE, if color.is_some() { 0.25 } else { 0.0 });
                self.shape("rectangle", r, with(json!({"fill_kind": "Linear Gradient", "gradient_start": css(mix(fill, WHITE, 0.45)), "gradient_end": css(mix(fill, BLACK, 0.07)), "gradient_angle": 80, "corner_radius": radius(0.07)}), shadow(0.018, 0.05, 28.0)))?;
                let shine = Rect { x: r.x + r.w * 0.06, y: r.y + u * 0.014, w: r.w * 0.88, h: u * 0.012 };
                self.g.shape(self.s, "rectangle", shine.centre(), [shine.w, shine.h], json!({"fill_color": "#ffffff", "opacity": 0, "corner_radius": u * 0.006}))?;
                fill
            }
            "neu" => {
                let base = json!({"fill_color": css(ground), "corner_radius": radius(0.05), "shadow": true, "shadow_opacity": 100, "shadow_distance": u * 0.014, "shadow_blur": u * 0.035});
                self.shape("rectangle", r, with(base.clone(), json!({"shadow_color": css(mix(ground, WHITE, 0.9)), "shadow_angle": 315})))?;
                self.shape("rectangle", r, with(base, json!({"shadow_color": css(mix(ground, BLACK, 0.24)), "shadow_angle": 135})))?;
                ground
            }
            "paper" => {
                let sheet = if light(ground) < 0.35 { [243, 234, 216] } else { mix(ground, WHITE, 0.55) };
                self.shape("rectangle", r, with(json!({"fill_color": css(sheet), "corner_radius": u * 0.003}), shadow(0.008, 0.024, 38.0)))?;
                let tape = Rect { x: r.x + r.w / 2.0 - u * 0.06, y: r.y - u * 0.016, w: u * 0.12, h: u * 0.034 };
                let layer = self.g.shape(self.s, "rectangle", tape.centre(), [tape.w, tape.h], json!({"fill_color": css(mix(color.unwrap_or(a), WHITE, 0.35)), "rotation": -2.5}))?;
                let stay = self.next;
                self.g.animate(self.s, layer, &[(0.0, json!({"opacity": 0})), (stay, json!({"opacity": 0})), (stay + 0.15, json!({"opacity": 82}))])?;
                sheet
            }
            "window" => {
                let fill = if dark { mix(ground, WHITE, 0.08) } else { WHITE };
                let bar = (u * 0.05).min(r.h * 0.2);
                self.shape("rectangle", r, json!({"fill_color": css(fill), "stroke": true, "stroke_type": "inner", "stroke_width": u * 0.004, "stroke_color": css(letters),
                    "shadow": true, "shadow_color": "#000000", "shadow_opacity": 45, "shadow_angle": 135, "shadow_distance": u * 0.012, "shadow_blur": 0}))?;
                self.shape("rectangle", Rect { h: bar, ..r }, json!({"fill_color": css(a), "stroke": true, "stroke_type": "inner", "stroke_width": u * 0.004, "stroke_color": css(letters)}))?;
                for i in 0..3 {
                    let side = bar * 0.42;
                    let key = Rect { x: r.x + r.w - (f64::from(i) + 1.0) * side * 1.5 - u * 0.004, y: r.y + (bar - side) / 2.0, w: side, h: side };
                    self.shape("rectangle", key, json!({"fill_color": css(fill), "stroke": true, "stroke_type": "inner", "stroke_width": u * 0.003, "stroke_color": css(letters)}))?;
                }
                fill
            }
            "terminal" => {
                let fill = if dark { mix(ground, BLACK, 0.3) } else { mix(letters, BLACK, 0.5) };
                self.shape("rectangle", r, with(json!({"fill_color": css(fill), "corner_radius": radius(0.014), "stroke": true, "stroke_type": "inner", "stroke_width": u * 0.002, "stroke_color": css(mix(fill, a, 0.6))}), shadow(0.012, 0.04, 50.0)))?;
                for (i, dot) in [a, b, c].into_iter().enumerate() {
                    let side = u * 0.013;
                    self.shape("ellipse", Rect { x: r.x + u * 0.02 + i as f64 * side * 1.7, y: r.y + u * 0.018, w: side, h: side }, json!({"fill_color": css(dot)}))?;
                }
                fill
            }
            "chrome" => {
                let props = json!({"fill_kind": "Linear Gradient", "gradient_start": "#ffffff", "gradient_end": "#9aa7b8", "gradient_angle": 78, "corner_radius": radius(0.032), "stroke": true, "stroke_type": "inner", "stroke_width": u * 0.005, "stroke_color": "#eef3f9"});
                self.shape("rectangle", r, with(props, shadow(0.012, 0.04, 45.0)))?;
                [196, 205, 217]
            }
            "outline" | "line" => {
                self.shape("rectangle", r, json!({"fill_color": css(ground), "corner_radius": if style == "line" { 0.0 } else { radius(0.022) }, "stroke": true, "stroke_type": "inner", "stroke_width": u * 0.0028, "stroke_color": css(color.unwrap_or(a))}))?;
                ground
            }
            "none" => {
                self.shape("rectangle", r, json!({"fill_color": css(ground)}))?;
                ground
            }
            _ => {
                let fill = color.unwrap_or(surface);
                self.shape("rectangle", r, with(json!({"fill_color": css(fill), "corner_radius": radius(0.026)}), shadow(0.006, 0.03, 18.0)))?;
                fill
            }
        };
        self.next += 0.12;
        Ok(Panel { fill, ink: readable(letters, fill, 4.5) })
    }

    /// The room for words inside a card.
    fn room(&self, r: Rect, style: &str) -> Rect {
        let pad = (self.stage.short * 0.045).min(r.w * 0.09).min(r.h * 0.16);
        let inside = r.inside(pad, pad);
        if matches!(style, "window" | "terminal") {
            let bar = (self.stage.short * 0.05).min(r.h * 0.2);
            return Rect { y: r.y + bar + pad * 0.7, h: (r.h - bar - pad * 1.5).max(1.0), ..inside };
        }
        inside
    }

    /// Whether words need a card here, and which colour is behind them.
    fn needs_card(&mut self) -> Step<bool> {
        let now = ticks(self.when.start + 0.01);
        let under = clips(self.s, "video")?.into_iter().filter(|c| c.start <= now && c.start + c.length > now).max_by_key(|c| c.track);
        let letters = self.theme.colors[1];
        let Some(under) = under else { return Ok(contrast(letters, [0, 0, 0]) < 4.5) };
        let name = s_name(self.s, &under);
        let project = &self.s.project;
        let made = crate::scene::find(project, under.id).and_then(|(_, clip)| clip.effects.iter().find(|e| e.effect == "moving_background"));
        Ok(match made {
            Some(effect) => {
                let value = |id: &str| effect.param(id).map(|p| p.value.clone());
                let kind = if let Some(ParamValue::Choice(kind)) = value("pattern") { patterns().get(kind as usize).copied().unwrap_or("") } else { "" };
                let ground = if let Some(ParamValue::Color(c)) = value("color1") { [c[0], c[1], c[2]].map(|v| (v * 255.0).round() as u8) } else { [0, 0, 0] };
                let faint = matches!(value("amount"), Some(ParamValue::Float(much)) if much <= 26.0) && !["Swirl", "Stripes", "Tiles", "Checks", "Sunburst"].contains(&kind);
                // a gradient that is chosen for its letters needs nothing between them
                let shades = ["color1", "color2", "color3", "color4", "color5"].map(|id| if let Some(ParamValue::Color(c)) = value(id) { [c[0], c[1], c[2]].map(|v| (v * 255.0).round() as u8) } else { ground });
                if kind == "Mesh Gradient" && shades.iter().all(|shade| contrast(letters, *shade) >= 4.5) {
                    return Ok(false);
                }
                let quiet = ["Plain", "Ruled Paper", "Scan Lines", "Grid", "Line Waves", "Stars", "Light Rays"].contains(&kind);
                !(quiet || faint) || contrast(letters, ground) < 4.5
            }
            None => !name.starts_with("Theme surface") || contrast(letters, self.theme.colors[0]) < 4.5,
        })
    }

    /// An accent colour that can be seen on this.
    fn accent(&self, on: Rgb) -> Rgb {
        let [_, letters, a, b, c] = self.theme.colors;
        [a, b, c].into_iter().find(|color| contrast(*color, on) >= 3.0).unwrap_or_else(|| readable(letters, on, 4.5))
    }

    fn heading(&self, text: &str, room: Rect, most: f64) -> Block {
        Block::fit(text, self.theme.heading, true, room, self.stage.short * most)
    }

    fn body(&self, text: &str, room: Rect, most: f64) -> Block {
        Block::fit(text, self.theme.body, false, room, self.stage.short * most)
    }

    /// The icons of this piece as one picture above it.
    fn lay_icons(&mut self, wanted: &Wanted) -> Step<Option<(u64, u64, Vec<String>)>> {
        if self.icons.is_empty() {
            return Ok(None);
        }
        let (w, h) = (self.stage.w as u32, self.stage.h as u32);
        let parts = std::mem::take(&mut self.icons);
        let recipe = parts.iter().map(|(id, [x, y], size, color)| format!("{id} {x:.0} {y:.0} {size:.0} {}", css(*color))).collect::<Vec<_>>().join(", ");
        let item = wanted.keep(self.s, "Theme icons", &format!("{w} {h} {recipe}"), || {
            let drawn: Step<Vec<(RgbaImage, [f64; 2])>> = parts.iter().map(|(id, at, size, color)| Ok((assets::icon(id, &css(*color), *size as u32)?, *at))).collect();
            Ok(assets::sheet(w, h, &drawn?))
        })?;
        let track = above(self.s, self.when.start, self.when.seconds)?;
        let clip = lay(self.s, &json!(item), &track, self.when.start, self.when.seconds)?;
        let (start, end) = (self.when.start, self.when.start + self.when.seconds);
        let wait = 0.3f64.min(self.when.seconds * 0.15);
        for (second, seen) in [(start, 0), (start + wait, 0), (start + wait * 2.0, 100), (end - 0.25, 100), (end - 0.05, 0)] {
            keyframe(self.s, clip, "opacity", "opacity", second, json!(seen), "linear")?;
        }
        let from = self.stage.short * 0.03;
        for (second, down) in [(start + wait, from), (start + wait * 2.2, 0.0)] {
            keyframe(self.s, clip, "motion", "position", second, json!([self.stage.w / 2.0, self.stage.h / 2.0 + down]), "easeOut")?;
        }
        Ok(Some((clip, item, parts.into_iter().map(|p| p.0).collect())))
    }
}

fn s_name(s: &Session, clip: &Clip) -> String {
    s.project.item(ItemId(clip.item)).map(|i| i.name.clone()).unwrap_or_default()
}

impl Piece {
    pub fn add(&self, s: &mut Session) -> Step<Value> {
        check(self.when)?;
        let theme = self.wanted.theme()?;
        let stage = Stage::of(s)?;
        let tall = stage.h > stage.w;
        let (name, u) = (theme.name, stage.short);
        // on tall videos, the apps draw their buttons over the lowest fifth
        let usual = match self.kind {
            What::Banner if tall => Area { x: 0.06, y: 0.62, width: 0.8, height: 0.13 },
            What::Banner => Area { x: 0.06, y: 0.72, width: 0.46, height: 0.17 },
            What::Title | What::End | What::Quote | What::Number if tall => Area { x: 0.07, y: 0.24, width: 0.86, height: 0.42 },
            What::Title | What::End | What::Quote | What::Number => Area { x: 0.12, y: 0.2, width: 0.76, height: 0.6 },
            What::Card if tall => Area { x: 0.1, y: 0.3, width: 0.8, height: 0.3 },
            What::Card => Area { x: 0.3, y: 0.22, width: 0.4, height: 0.56 },
            _ if tall => Area { x: 0.07, y: 0.12, width: 0.86, height: 0.66 },
            _ => Area { x: 0.09, y: 0.11, width: 0.82, height: 0.78 },
        };
        let (centre, size) = stage.pixels(self.area.unwrap_or(usual))?;
        let area = Rect { x: centre[0] - size[0] / 2.0, y: centre[1] - size[1] / 2.0, w: size[0], h: size[1] };
        let wants_items = matches!(self.kind, What::Cards | What::List | What::Chat);
        if wants_items && !(1..=8).contains(&self.items.len()) {
            return Err(refuse("Give 1 to 8 items"));
        }
        if !wants_items && self.title.trim().is_empty() && self.text.trim().is_empty() {
            return Err(refuse("Write the words to show"));
        }
        let one_card = !matches!(self.kind, What::Cards | What::Chat);
        let mut p = Painter { s, stage, when: self.when, g: Graphic::new(self.when)?, icons: Vec::new(), next: 0.0, turn: 0, glass: one_card, theme };
        match self.kind {
            What::Title | What::End | What::Quote | What::Number => self.title(&mut p, area)?,
            What::Card => self.card(&mut p, area, &Item { title: self.title.clone(), text: self.text.clone(), icon: self.icon.clone() }, None)?,
            What::Banner => self.banner(&mut p, area)?,
            What::Cards => self.cards(&mut p, area, tall)?,
            What::List => self.list(&mut p, area)?,
            What::Chat => self.chat(&mut p, area)?,
            What::Window => {
                let style = if p.theme.card == "terminal" || p.theme.body.contains("Mono") { "terminal" } else { "window" };
                let panel = p.panel(area, style, None)?;
                let room = p.room(area, style);
                let mut rest = room;
                if !self.title.trim().is_empty() {
                    let head = p.heading(&self.title, Rect { h: room.h * if self.text.is_empty() { 1.0 } else { 0.35 }, ..room }, 0.07);
                    let accent = p.accent(panel.fill);
                    rest = room.cut(p.words(&head, room, "left", accent, true)? + u * 0.015).1;
                }
                let text = p.body(&self.text, rest, 0.045);
                p.words(&text, rest, "left", panel.ink, false)?;
            }
        }
        let icons = p.lay_icons(&self.wanted)?;
        let mut done = p.g.finish(p.s)?;
        done["theme"] = json!(name);
        if let Some((clip, item, from)) = icons {
            done["icons"] = json!(clip);
            done["made"] = json!([{"item": item, "from": from.join(", ")}]);
        }
        Ok(done)
    }

    fn title(&self, p: &mut Painter, area: Rect) -> Step<()> {
        let u = p.stage.short;
        let style = p.theme.card;
        let left = ["Grid and editorial", "Minimal and clean", "Bold and brutal", "Type and motion led"].contains(&p.theme.group) && self.kind == What::Title;
        let side = if left { "left" } else { "center" };
        let carded = p.needs_card()?;
        let inner = if carded { p.room(area, style) } else { area };
        // measure first: a card is only as tall as its words
        let icon = if self.icon.trim().is_empty() { 0.0 } else { u * 0.15 };
        let quote = if self.kind == What::Quote { u * 0.09 } else { 0.0 };
        let has_text = !self.text.trim().is_empty();
        let most = match self.kind { What::Number => 0.34, What::Quote => 0.075, _ => 0.17 };
        let top = if icon > 0.0 { icon + u * 0.03 } else { 0.0 };
        let button = if self.kind == What::End && !self.items.is_empty() { u * 0.12 } else { 0.0 };
        let left_for = (inner.h - top - quote - button).max(u * 0.05);
        let head = p.heading(&self.title, Rect { h: left_for * if has_text { 0.68 } else { 1.0 }, ..inner }, most);
        let gap = if has_text && !self.title.trim().is_empty() { u * 0.022 } else { 0.0 };
        let text = p.body(&self.text, Rect { h: (left_for - head.height() - gap).max(u * 0.03), w: inner.w * if left { 0.8 } else { 1.0 }, ..inner }, 0.05);
        let tall = top + quote + head.height() + gap + if has_text { text.height() } else { 0.0 } + button;
        let mut row = Rect { y: inner.y + (inner.h - tall) / 2.0, h: tall, ..inner };
        let (fill, ink) = if carded {
            let pad = inner.y - area.y;
            let card = Rect { y: row.y - pad, h: tall + pad + (area.y + area.h - inner.y - inner.h), ..area };
            let panel = p.panel(card, style, None)?;
            (panel.fill, panel.ink)
        } else {
            (p.theme.colors[0], p.theme.colors[1])
        };
        let accent = p.accent(fill);
        if icon > 0.0 {
            let x = if left { row.x + icon / 2.0 } else { row.x + row.w / 2.0 };
            p.icon(&self.icon, [x, row.y + icon / 2.0], icon, accent)?;
            row = row.cut(top).1;
        }
        if quote > 0.0 {
            let mark = Block { lines: vec!["“".into()], size: u * 0.2, lead: 1.0, font: p.theme.heading };
            p.words(&mark, Rect { y: row.y - u * 0.02, ..row }, side, accent, true)?;
            row = row.cut(quote).1;
        }
        let color = if self.kind == What::Number { accent } else { ink };
        row = row.cut(p.words(&head, row, side, color, true)? + gap).1;
        if has_text {
            row = row.cut(p.words(&text, row, side, mix(ink, fill, 0.18), false)?).1;
        }
        if button > 0.0 {
            let label = p.heading(&self.items[0].title, Rect { h: u * 0.05, ..row }, 0.042);
            let wide = f64::from(filmcraft_text::measure(&label.lines[0], &TextStyle { family: label.font.into(), style: assets::heavy(label.font).into(), size: label.size as f32, ..TextStyle::default() }));
            let key = Rect { x: row.x + row.w / 2.0 - wide / 2.0 - u * 0.04, y: row.y + u * 0.035, w: wide + u * 0.08, h: u * 0.08 };
            p.shape("rectangle", key, json!({"fill_color": css(accent), "corner_radius": if ["hard", "line", "none", "window", "terminal"].contains(&style) { 0.0 } else { u * 0.04 }}))?;
            p.next += 0.1;
            p.words(&label, Rect { y: key.y + (key.h - label.size * 1.14) / 2.0, ..row }, "center", readable(fill, accent, 4.5), true)?;
        }
        Ok(())
    }

    fn banner(&self, p: &mut Painter, area: Rect) -> Step<()> {
        let u = p.stage.short;
        let style = if p.theme.card == "none" { "flat" } else { p.theme.card };
        let panel = p.panel(area, style, None)?;
        let mut room = p.room(area, style);
        if !self.icon.trim().is_empty() {
            let size = room.h.min(u * 0.11);
            p.icon(&self.icon, [room.x + size / 2.0, room.y + room.h / 2.0], size, p.accent(panel.fill))?;
            room = Rect { x: room.x + size + u * 0.025, w: room.w - size - u * 0.025, ..room };
        }
        let has_text = !self.text.trim().is_empty();
        let head = p.heading(&self.title, Rect { h: room.h * if has_text { 0.58 } else { 1.0 }, ..room }, 0.062);
        let text = p.body(&self.text, Rect { h: (room.h - head.height()).max(1.0), ..room }, 0.036);
        let tall = head.height() + if has_text { text.height() } else { 0.0 };
        let row = Rect { y: room.y + (room.h - tall) / 2.0, h: tall, ..room };
        let rest = row.cut(p.words(&head, row, "left", panel.ink, true)?).1;
        if has_text {
            p.words(&text, rest, "left", p.accent(panel.fill), false)?;
        }
        Ok(())
    }

    fn card(&self, p: &mut Painter, area: Rect, item: &Item, nth: Option<usize>) -> Step<()> {
        let u = p.stage.short;
        let style = if p.theme.card == "none" { "flat" } else { p.theme.card };
        let panel = p.panel(area, style, nth)?;
        let mut room = p.room(area, style);
        let accent = p.accent(panel.fill);
        let has = |t: &str| !t.trim().is_empty();
        if has(&item.icon) {
            let wide = room.w > room.h * 2.4;
            let size = if wide { room.h.min(u * 0.16) } else { (room.h * 0.36).min(u * 0.2).min(room.w * 0.5) };
            p.icon(&item.icon, [room.x + size / 2.0, if wide { room.y + room.h / 2.0 } else { room.y + size / 2.0 }], size, accent)?;
            room = if wide { Rect { x: room.x + size + u * 0.03, w: room.w - size - u * 0.03, ..room } } else { room.cut(size + u * 0.03).1 };
        }
        let both = has(&item.title) && has(&item.text);
        let head = p.heading(&item.title, Rect { h: room.h * if both { 0.5 } else { 1.0 }, ..room }, 0.075);
        let gap = if both { u * 0.012 } else { 0.0 };
        let text = p.body(&item.text, Rect { h: (room.h - head.height() - gap).max(1.0), ..room }, 0.042);
        let tall = head.height() + gap + if has(&item.text) { text.height() } else { 0.0 };
        let row = Rect { y: room.y + (room.h - tall).max(0.0) * if has(&item.icon) && room.w < room.h * 2.4 { 0.4 } else { 0.5 }, ..room };
        let mut rest = row;
        if has(&item.title) {
            rest = row.cut(p.words(&head, row, "left", panel.ink, true)? + gap).1;
        }
        if has(&item.text) {
            p.words(&text, rest, "left", mix(panel.ink, panel.fill, 0.15), false)?;
        }
        Ok(())
    }

    /// A line above the items. Gives the room below it.
    fn header(&self, p: &mut Painter, area: Rect) -> Step<Rect> {
        if self.title.trim().is_empty() {
            return Ok(area);
        }
        let (top, rest) = area.cut(area.h * 0.2);
        let (mut ink, mut row) = (p.theme.colors[1], top);
        if p.needs_card()? {
            let style = if ["glass", "neu", "terminal", "window"].contains(&p.theme.card) { "flat" } else { p.theme.card };
            ink = p.panel(Rect { h: top.h * 0.82, ..top }, style, None)?.ink;
            row = Rect { h: top.h * 0.82, ..top }.inside(p.stage.short * 0.03, top.h * 0.12);
        }
        let head = p.heading(&self.title, Rect { h: row.h.min(top.h * 0.72), ..row }, 0.085);
        p.words(&head, Rect { y: row.y + (row.h.min(top.h * 0.82) - head.height()).max(0.0) / 2.0, ..row }, "left", ink, true)?;
        Ok(rest)
    }

    fn cards(&self, p: &mut Painter, area: Rect, tall: bool) -> Step<()> {
        let rest = self.header(p, area)?;
        let n = self.items.len();
        let gap = p.stage.short * 0.028;
        let across = if tall { if n > 4 { 2 } else { 1 } } else { match n { 1..=3 => n, 4 => 2, _ => n.div_ceil(2) } };
        let rows = n.div_ceil(across);
        let height = (rest.h - gap * (rows - 1) as f64) / rows as f64;
        let vivid = ["hard", "clay"].contains(&p.theme.card) || ["Bold and brutal", "Playful and cute"].contains(&p.theme.group);
        for (i, item) in self.items.iter().enumerate() {
            let (row, column) = (i / across, i % across);
            let in_row = if row == rows - 1 { n - row * across } else { across };
            // boxes of mixed sizes, as in a bento box
            let uneven = across == 2 && in_row == 2 && !tall;
            let whole = rest.w - gap * (in_row - 1) as f64;
            let parts = if uneven { if row % 2 == 0 { [0.58, 0.42] } else { [0.42, 0.58] } } else { [1.0 / in_row as f64; 2] };
            let x = if uneven { if column == 0 { 0.0 } else { whole * parts[0] + gap } } else { column as f64 * (whole * parts[0] + gap) };
            let r = Rect { x: rest.x + x, y: rest.y + row as f64 * (height + gap), w: whole * parts[column % 2], h: height };
            self.card(p, r, item, vivid.then_some(i))?;
        }
        Ok(())
    }

    fn list(&self, p: &mut Painter, area: Rect) -> Step<()> {
        let u = p.stage.short;
        let style = if p.theme.card == "none" { "flat" } else { p.theme.card };
        let carded = p.needs_card()?;
        let (mut room, fill, ink) = if carded {
            let panel = p.panel(area, style, None)?;
            (p.room(area, style), panel.fill, panel.ink)
        } else {
            (area, p.theme.colors[0], p.theme.colors[1])
        };
        let accent = p.accent(fill);
        if !self.title.trim().is_empty() {
            let head = p.heading(&self.title, Rect { h: room.h * 0.22, ..room }, 0.085);
            room = room.cut(p.words(&head, room, "left", ink, true)? + u * 0.03).1;
        }
        let each = (room.h / self.items.len() as f64).min(u * 0.17);
        for (i, item) in self.items.iter().enumerate() {
            let row = Rect { y: room.y + each * i as f64, h: each * 0.86, ..room };
            let mark = (each * 0.58).min(u * 0.085);
            if item.icon.trim().is_empty() {
                let spot = Rect { x: row.x, y: row.y + (row.h - mark) / 2.0, w: mark, h: mark };
                p.shape(if ["hard", "line", "window", "terminal", "none"].contains(&style) { "rectangle" } else { "ellipse" }, spot, json!({"fill_color": css(accent)}))?;
                let number = Block { lines: vec![(i + 1).to_string()], size: mark * 0.56, lead: 1.14, font: p.theme.heading };
                p.words(&number, Rect { y: spot.y + mark * 0.17, ..spot }, "center", readable(fill, accent, 4.5), true)?;
            } else {
                p.icon(&item.icon, [row.x + mark / 2.0, row.y + row.h / 2.0], mark, accent)?;
            }
            let beside = Rect { x: row.x + mark + u * 0.03, w: row.w - mark - u * 0.03, ..row };
            let both = !item.title.trim().is_empty() && !item.text.trim().is_empty();
            let head = p.heading(&item.title, Rect { h: beside.h * if both { 0.55 } else { 1.0 }, ..beside }, 0.055);
            let text = p.body(&item.text, Rect { h: (beside.h - if both { head.height() } else { 0.0 }).max(1.0), ..beside }, if both { 0.034 } else { 0.048 });
            let tall = if item.title.trim().is_empty() { 0.0 } else { head.height() } + if item.text.trim().is_empty() { 0.0 } else { text.height() };
            let mut at = Rect { y: beside.y + (beside.h - tall) / 2.0, ..beside };
            if !item.title.trim().is_empty() {
                at = at.cut(p.words(&head, at, "left", ink, true)?).1;
            }
            if !item.text.trim().is_empty() {
                p.words(&text, at, "left", mix(ink, fill, 0.18), false)?;
            }
            p.next += 0.12;
        }
        Ok(())
    }

    fn chat(&self, p: &mut Painter, area: Rect) -> Step<()> {
        let rest = self.header(p, area)?;
        let u = p.stage.short;
        let [ground, _, a, ..] = p.theme.colors;
        let own = if light(ground) < 0.2 { mix(ground, WHITE, 0.16) } else { mix(ground, WHITE, 0.8) };
        let round = if ["hard", "line", "window", "terminal"].contains(&p.theme.card) { u * 0.006 } else { u * 0.035 };
        let each = rest.h / self.items.len() as f64;
        let pause = (self.when.seconds * 0.6 / self.items.len() as f64).min(1.3);
        for (i, item) in self.items.iter().enumerate() {
            let mine = i % 2 == 1;
            let fill = if mine { a } else { own };
            let said = if item.text.trim().is_empty() { &item.title } else { &item.text };
            let pad = (u * 0.03).min(each * 0.16);
            let text = p.body(said, Rect { w: rest.w * 0.66, h: each * 0.84 - pad * 2.0, ..rest }, 0.05);
            let style = TextStyle { family: text.font.into(), size: text.size as f32, ..TextStyle::default() };
            let wide = text.lines.iter().map(|l| f64::from(filmcraft_text::measure(l, &style))).fold(0.0, f64::max);
            let (w, h) = (wide + pad * 2.4, text.height() + pad * 1.6);
            let bubble = Rect { x: if mine { rest.x + rest.w - w } else { rest.x }, y: rest.y + each * i as f64 + (each - h) / 2.0, w, h };
            p.next = pause * i as f64;
            let edge = json!({"fill_color": css(fill), "corner_radius": round.min(h / 2.0), "stroke": p.theme.card == "hard", "stroke_type": "inner", "stroke_color": css(BLACK), "stroke_width": u * 0.005, "shadow": true, "shadow_opacity": 22, "shadow_angle": 90, "shadow_distance": u * 0.005, "shadow_blur": u * 0.02});
            p.shape("rectangle", bubble, edge)?;
            p.next += 0.1;
            p.words(&text, bubble.inside(pad * 1.2, pad * 0.8), "left", readable(p.theme.colors[1], fill, 4.5), false)?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct IconClip {
    #[serde(flatten)]
    pub wanted: Wanted,
    icon: String,
    #[serde(flatten)]
    when: When,
    /// The middle of the icon, across and down, from 0 to 1.
    #[serde(default = "middle")]
    at: [f64; 2],
    /// As a part of the picture's shorter side.
    #[serde(default = "quarter")]
    size: f64,
    color: Option<String>,
}

fn middle() -> [f64; 2] {
    [0.5, 0.5]
}

fn quarter() -> f64 {
    0.25
}

impl IconClip {
    /// An icon on a track of its own, which can be moved and animated like any picture.
    pub fn add(&self, s: &mut Session) -> Step<Value> {
        check(self.when)?;
        if self.at.iter().any(|v| !(0.0..=1.0).contains(v)) || !(0.02..=1.5).contains(&self.size) {
            return Err(refuse("Give a place from 0 to 1 and a size from 0.02 to 1.5"));
        }
        let (stage, theme) = (Stage::of(s)?, self.wanted.theme()?);
        let color = match &self.color {
            Some(color) => hex(color).ok_or_else(|| refuse("Write the colour like #ffd400"))?,
            None => theme.colors[2],
        };
        let id = assets::meant(&self.icon, theme.icons)?;
        let pixels = (stage.short * self.size).round() as u32;
        let name = id.rsplit(':').next().unwrap_or("icon").to_string();
        let item = self.wanted.keep(s, &format!("Icon {name}"), &format!("{id} {} {pixels}", css(color)), || assets::icon(&id, &css(color), pixels))?;
        let track = above(s, self.when.start, self.when.seconds)?;
        let clip = lay(s, &json!(item), &track, self.when.start, self.when.seconds)?;
        let home = [self.at[0] * stage.w, self.at[1] * stage.h];
        set(s, clip, "motion", &[("scale", json!(100)), ("position", json!(home))])?;
        let (start, end) = (self.when.start, self.when.start + self.when.seconds);
        let long = 0.45f64.min(self.when.seconds * 0.3);
        for (part, size) in [(0.0, 50.0), (0.45, 110.0), (0.75, 97.0), (1.0, 100.0)] {
            keyframe(s, clip, "motion", "scale", start + part * long, json!(size), "easeOut")?;
        }
        for (second, seen) in [(start, 0), (start + long * 0.4, 100), (end - 0.2, 100), (end - 0.05, 0)] {
            keyframe(s, clip, "opacity", "opacity", second, json!(seen), "linear")?;
        }
        Ok(json!({"clip": clip, "icon": id, "made": [{"item": item, "from": id}]}))
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Finish {
    #[serde(flatten)]
    pub wanted: Wanted,
    #[serde(default)]
    start: f64,
    /// Without it, to the end of the video.
    seconds: Option<f64>,
    /// 100 is as the theme has it.
    #[serde(default = "whole")]
    percent: f64,
}

fn whole() -> f64 {
    100.0
}

impl Finish {
    /// What lies over the whole picture: grain, tape, dots and the like.
    pub fn add(&self, s: &mut Session) -> Step<Value> {
        let (stage, theme) = (Stage::of(s)?, self.wanted.theme()?);
        let seconds = self.seconds.unwrap_or(stage.end as f64 / TICKS_PER_SECOND - self.start);
        if seconds < 0.3 {
            return Err(refuse("Put something on the timeline first"));
        }
        check(When { start: self.start, seconds })?;
        if !(5.0..=200.0).contains(&self.percent) {
            return Err(refuse("The strength goes from 5 to 200 percent"));
        }
        if theme.finish.is_empty() {
            return Err(refuse(&format!("{} is a clean theme: nothing belongs over the whole picture", theme.name)));
        }
        let [ground, letters, a, b, _] = theme.colors;
        let (dark, bright) = if light(ground) < light(letters) { (ground, letters) } else { (letters, ground) };
        let clip = adjustment(s, ticks(self.start), seconds)?;
        let part = self.percent / 100.0;
        for (name, much) in &theme.finish {
            let strong = json!((much * part).min(100.0));
            let blend = json!((100.0 * part).min(100.0));
            let (effect, values): (&str, Vec<(&str, Value)>) = match *name {
                "grain" => ("film_grain", vec![("amount", strong)]),
                "dots" => ("halftone", vec![("style", json!("Own Colors")), ("size", json!(much)), ("mix", json!((70.0 * part).min(100.0)))]),
                "dither" => ("dither", vec![("size", json!(much)), ("steps", json!(4)), ("dark", json!(css(dark))), ("light", json!(css(bright))), ("mix", blend)]),
                "own_dither" => ("dither", vec![("size", json!(much)), ("steps", json!(5)), ("own_colors", json!(true)), ("mix", blend)]),
                "copy" => ("photocopy", vec![("dirt", json!(40)), ("mix", json!((60.0 * part).min(100.0)))]),
                "tape" => ("old_tape", vec![("wear", strong), ("tracking", json!(*much > 60.0))]),
                "vignette" => ("vignette", vec![("amount", json!(-(much * part).min(100.0)))]),
                "leak" => ("light_leaks", vec![("c1", json!(css(a))), ("c2", json!(css(b))), ("intensity", strong)]),
                "halation" => ("halation", vec![("amount", strong), ("color", json!(css(a)))]),
                _ => ("rgb_split", vec![("amount", json!(much * part * stage.short / 1080.0))]),
            };
            s.execute("effects.apply", json!({"clips": [clip], "effect": effect}))?;
            set(s, clip, effect, &values)?;
        }
        Ok(json!({"clip": clip, "theme": theme.name, "finish": theme.finish.iter().map(|f| f.0).collect::<Vec<_>>()}))
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Transitions {
    #[serde(flatten)]
    pub wanted: Wanted,
    /// The clips whose ends get one. Without them, every cut on the lowest track that has cuts.
    #[serde(default)]
    clips: Vec<u64>,
    /// Without it, half a second.
    frames: Option<i64>,
}

impl Transitions {
    pub fn add(&self, s: &mut Session) -> Step<Value> {
        let theme = self.wanted.theme()?;
        let mut all = clips(s, "video")?;
        all.sort_by_key(|c| (c.track, c.start));
        let next = |c: &Clip| all.iter().find(|n| n.track == c.track && n.start == c.start + c.length).cloned();
        let firsts: Vec<Clip> = if self.clips.is_empty() {
            let track = all.iter().find(|c| next(c).is_some()).map(|c| c.track).ok_or_else(|| refuse("There are no two clips that touch"))?;
            all.iter().filter(|c| c.track == track && next(c).is_some()).cloned().collect()
        } else {
            chosen(s, &self.clips)?.into_iter().filter(|c| next(c).is_some()).collect()
        };
        if firsts.is_empty() {
            return Err(refuse("None of these clips touches the next one"));
        }
        let rate = s.sequence_rate();
        let one = rate.tick_of(1).0.max(1);
        let usual = self.frames.unwrap_or((TICKS_PER_SECOND * 0.5) as i64 / one);
        if !(2..=300).contains(&usual) {
            return Err(refuse("A transition takes 2 to 300 frames"));
        }
        let (mut done, mut left) = (Vec::new(), Vec::new());
        for clip in &firsts {
            let Some(after) = next(clip) else { continue };
            // a transition may not eat more than a third of either shot
            let frames = usual.min(clip.length.min(after.length) / one / 3).max(2);
            let effect = theme.transitions[done.len() % theme.transitions.len()];
            match s.execute("sequence.applyVideoTransition", json!({"clip": clip.id, "edge": "out", "effect": effect, "frames": frames})) {
                Ok(_) => done.push(json!({"clip": clip.id, "transition": effect, "frames": frames})),
                Err(why) => left.push(json!({"clip": clip.id, "why": why.to_string()})),
            }
        }
        if done.is_empty() {
            return Err(refuse(left[0]["why"].as_str().unwrap_or("No transition could be added")));
        }
        Ok(json!({"theme": theme.name, "added": done, "leftAlone": left}))
    }
}

/// The pictures folder that the recipes keep their drawings in.
pub fn folder(media: &Path) -> PathBuf {
    media.join(Kind::Image.folder())
}

#[cfg(test)]
mod tests {
    use filmcraft_engine::render::{self, RenderOptions};
    use filmcraft_engine::time::Tick;
    use rayon::prelude::*;

    use super::*;
    use crate::recipes::{Recipe, run};

    fn video(width: u32, height: u32) -> Session {
        let mut s = Session::default();
        s.execute("file.newSequence", json!({"name": "Test", "width": width, "height": height, "fps": 30})).unwrap();
        s
    }

    fn made(s: &mut Session, mut request: Value) -> std::result::Result<Value, String> {
        let folder = std::env::temp_dir().join(format!("vframes-themes-{}", std::process::id()));
        if request.get("start").is_none() {
            request["start"] = json!(0);
        }
        let mut recipe: Recipe = serde_json::from_value(request).map_err(|e| e.to_string())?;
        if let Recipe::ThemeBackground(Background { wanted, .. }) | Recipe::ThemeGraphic(Piece { wanted, .. }) | Recipe::ThemeIcon(IconClip { wanted, .. }) = &mut recipe {
            wanted.folder = folder;
        }
        run(s, None, recipe).map(|r| r["results"].clone()).map_err(|e| e.message)
    }

    fn shot(s: &Session, second: f64, scale: f32) -> image::RgbImage {
        let provider = s.media.provider(s.project.clone(), s.services.clone());
        let img = render::render_sequence(&s.project, s.state.active_sequence.unwrap(), Tick(ticks(second)), RenderOptions { scale, ..RenderOptions::default() }, &provider);
        image::RgbImage::from_raw(img.w as u32, img.h as u32, img.over_black_rgba8().chunks(4).flat_map(|p| [p[0], p[1], p[2]]).collect()).unwrap()
    }

    fn piece(theme: &Theme, kind: &str) -> Value {
        let items = json!([
            {"title": "Plan", "text": "Choose one clear goal", "icon": "target"}, {"title": "Make", "text": "Build it step by step", "icon": "rocket"},
            {"title": "Share", "text": "Show it to your friends", "icon": "heart"}, {"title": "Learn", "text": "See what worked", "icon": "chart"}
        ]);
        let mut p = json!({"recipe": "theme_graphic", "theme": theme.number.to_string(), "kind": kind, "title": theme.name, "text": theme.look, "seconds": 4});
        if ["cards", "list", "chat", "end"].contains(&kind) {
            p["items"] = items;
        }
        if ["title", "card"].contains(&kind) {
            p["icon"] = json!("star");
        }
        p
    }

    const KINDS: [&str; 10] = ["title", "card", "cards", "quote", "number", "banner", "list", "chat", "window", "end"];

    #[test]
    fn the_table_is_whole_and_easy_to_read() {
        assert_eq!(THEMES.len(), 215);
        for (i, t) in THEMES.iter().enumerate() {
            assert_eq!(t.number as usize, i + 1, "{}", t.name);
            assert!(contrast(t.colors[0], t.colors[1]) >= 4.5, "{}: letters on the background", t.name);
            assert!(!t.transitions.is_empty(), "{}", t.name);
            assert!(assets::sets().any(|s| s == t.icons), "{}", t.name);
        }
        assert_eq!(THEMES.iter().map(|t| t.group).collect::<std::collections::BTreeSet<_>>().len(), 16);
        for (_, meant) in CALLED {
            assert!(meant.iter().all(|n| (1..=215).contains(n)));
        }
    }

    #[test]
    fn people_find_the_theme_they_mean() {
        for (said, name) in [
            ("Bento grid", "Bento grid"), ("bento", "Bento grid"), ("Glassmorphism", "Glassmorphism (Frosted Touch)"), ("neubrutalism style", "Neubrutalism"), ("a cyberpunk video", "Cyberpunk"), ("VHS", "VHS / analogue"),
            ("Memphis", "Memphis"), ("art deco", "Art Deco"), ("modern", "Bento grid"), ("minimal", "Minimalism"), ("79", "HUD / sci-fi"), ("pixel art", "Pixel art"), ("japanese woodblock", "Ukiyo-e"), ("y2k", "Y2K"),
            ("luxury", "Mono luxury"), ("hand drawn", "Hand-drawn / Human Scribble"), ("swiss", "Swiss / International"), ("dark mode", "Dark mode (OLED)"), ("kawaii", "Kawaii"), ("bauhaus", "Bauhaus"),
        ] {
            assert_eq!(find(said).unwrap().name, name, "{said}");
        }
        assert!(find("qqq zzz").is_err() && find("the style").is_err());
        assert_eq!(search("").len(), 215);
    }

    /// Every theme makes a background, a graphic and its finish, on a wide or a tall video.
    #[test]
    fn every_theme_works() {
        let wrong: Vec<String> = THEMES
            .par_iter()
            .flat_map_iter(|t| {
                let mut wrong = Vec::new();
                let (w, h) = if t.number % 2 == 0 { (1080, 1920) } else { (1920, 1080) };
                let mut s = video(w, h);
                let theme = t.number.to_string();
                let mut tell = |what: &str, r: std::result::Result<Value, String>| if let Err(e) = r { wrong.push(format!("{} {what}: {e}", t.name)) };
                tell("background", made(&mut s, json!({"recipe": "theme_background", "theme": theme, "seconds": 4})));
                tell("graphic", made(&mut s, piece(t, KINDS[t.number as usize % KINDS.len()])));
                if !t.finish.is_empty() {
                    tell("finish", made(&mut s, json!({"recipe": "theme_finish", "theme": theme})));
                }
                let picture = shot(&s, 2.5, 0.1);
                let (low, high) = picture.pixels().fold((255, 0), |(l, h), p| (l.min(p[1]), h.max(p[1])));
                if high - low < 60 {
                    wrong.push(format!("{}: hardly anything to see ({low} to {high})", t.name));
                }
                wrong
            })
            .collect();
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Words stay inside the picture and can be told from what is behind them, whatever the kind.
    #[test]
    fn every_kind_works_with_every_card_and_way_in() {
        let mut seen = std::collections::BTreeSet::new();
        let chosen: Vec<&Theme> = THEMES.iter().filter(|t| seen.insert(t.card) | seen.insert(t.entrance)).collect();
        assert!(chosen.len() >= 12);
        let wrong: Vec<String> = chosen
            .par_iter()
            .flat_map_iter(|t| KINDS.iter().map(move |k| (*t, *k)))
            .filter_map(|(t, kind)| {
                let mut s = video(1080, 1920);
                made(&mut s, json!({"recipe": "theme_background", "theme": t.number.to_string(), "seconds": 4})).and_then(|_| made(&mut s, piece(t, kind))).err().map(|e| format!("{} {kind}: {e}", t.name))
            })
            .collect();
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn every_font_is_there_and_hindi_gets_one_that_has_its_letters() {
        assets::fonts();
        let wide = |family: &str, text: &str| filmcraft_text::measure(text, &TextStyle { family: family.into(), style: assets::heavy(family).into(), size: 100.0, ..TextStyle::default() });
        let unknown = wide("No Such Font", "Handgloves 123");
        for name in assets::MORE_FONTS {
            assert!((wide(name, "Handgloves 123") - unknown).abs() > 1.0, "{name} isn't drawn");
            assert_eq!(family(&name.to_lowercase()), Some(*name));
        }
        for t in THEMES.iter() {
            for (font, heading) in [(t.heading, true), (t.body, false)] {
                assert_eq!(assets::suited(font, "Big sale", heading), font, "English keeps the theme's font");
                let hindi = assets::suited(font, "बड़ी सेल", heading);
                assert!(["Baloo 2", "Poppins", "Kalam", "Khand", "Tiro Devanagari Hindi", "Yatra One"].contains(&hindi), "{}: {hindi}", t.name);
            }
        }
    }

    #[test]
    fn a_gradient_is_found_by_its_colors_and_moves_behind_the_words() {
        let found = assets::gradients("blue purple", 8);
        assert!(found.len() == 8 && found.iter().all(|g| assets::gradient(g["name"].as_str().unwrap().strip_prefix("grad:").unwrap()).is_some()));
        assert!(assets::gradients("qqqq", 8).is_empty());
        let mut s = video(320, 180);
        let done = made(&mut s, json!({"recipe": "theme_background", "theme": "Minimalism", "seconds": 3, "background": "grad:Omolon"})).unwrap();
        assert_eq!(done["letters"], "#ffffff", "white can be read on dark blue: {done}");
        // both ends of the gradient can be seen
        assert_eq!(five(&["#ff0000".into(), "#0000ff".into()])[..2], [[255, 0, 0], [0, 0, 255]]);
        assert_eq!(five(&["#ff0000".into(), "#00ff00".into(), "#0000ff".into()])[..3], [[255, 0, 0], [0, 0, 255], [0, 255, 0]]);
        for (request, why) in [
            (json!({"recipe": "theme_background", "theme": "Minimalism", "seconds": 3, "background": "grad:Nowhere"}), "find_graphics"),
            (json!({"recipe": "theme_background", "theme": "Minimalism", "seconds": 3, "fonts": ["Comic Sans"]}), "no font"),
        ] {
            let e = made(&mut s, request).unwrap_err();
            assert!(e.contains(why), "{e}");
        }
    }

    #[test]
    fn a_background_goes_below_and_a_graphic_above() {
        let mut s = video(1920, 1080);
        let first = made(&mut s, json!({"recipe": "theme_background", "theme": "Aurora", "seconds": 3})).unwrap();
        assert_eq!(first["track"], "V1");
        let title = made(&mut s, json!({"recipe": "theme_graphic", "theme": "Aurora", "kind": "title", "title": "Hello", "seconds": 3})).unwrap();
        let all = clips(&mut s, "video").unwrap();
        let track = |id: &Value| all.iter().find(|c| Some(c.id) == id.as_u64()).unwrap().track;
        assert!(track(&title["clip"]) > track(&first["clip"]));
        // a second scene behind the first one goes back to the lowest track
        let next = made(&mut s, json!({"recipe": "theme_background", "theme": "Aurora", "start": 3, "seconds": 3, "background": "tex:paper"})).unwrap();
        assert_eq!(next["track"], "V1");
        let joined = made(&mut s, json!({"recipe": "theme_transitions", "theme": "Aurora"})).unwrap();
        assert_eq!(joined["added"].as_array().unwrap().len(), 1, "{joined}");
    }

    #[test]
    fn own_colors_and_mistakes() {
        let mut s = video(1920, 1080);
        made(&mut s, json!({"recipe": "theme_background", "theme": "Minimalism", "seconds": 2, "colors": ["#102030"]})).unwrap();
        // the edges are a little shaded, with a fine grain
        let drawn = shot(&s, 1.0, 0.1).get_pixel(5, 5).0;
        assert!(drawn.iter().zip([0x10_u8, 0x20, 0x30]).all(|(d, w)| d.abs_diff(w) <= 8), "{drawn:?}");
        for (bad, why) in [
            (json!({"recipe": "theme_background", "theme": "Minimalism", "seconds": 2, "colors": ["red"]}), "#ffd400"),
            (json!({"recipe": "theme_background", "theme": "qqqq", "seconds": 2}), "find_themes"),
            (json!({"recipe": "theme_background", "theme": "Minimalism", "seconds": 2, "background": "tex:../secret"}), "no surface"),
            (json!({"recipe": "theme_graphic", "theme": "Minimalism", "kind": "cards", "seconds": 2}), "items"),
            (json!({"recipe": "theme_graphic", "theme": "Minimalism", "kind": "title", "seconds": 2}), "words"),
            (json!({"recipe": "theme_icon", "theme": "Minimalism", "icon": "qqqqzz", "seconds": 2}), "find_graphics"),
            (json!({"recipe": "theme_finish", "theme": "Minimalism"}), "clean theme"),
            (json!({"recipe": "theme_transitions", "theme": "Minimalism"}), "touch"),
        ] {
            let told = made(&mut s, bad.clone()).unwrap_err();
            assert!(told.contains(why), "{bad}: {told}");
        }
    }

    /// Not a check: `SHEET=folder` writes a picture of every theme, and `KIND` chooses what is on it.
    #[test]
    #[ignore = "writes pictures to look at"]
    fn sheet_of_themes() {
        let Ok(folder) = std::env::var("SHEET") else { return };
        let only: Vec<u32> = std::env::var("ONLY").unwrap_or_default().split(',').filter_map(|n| n.parse().ok()).collect();
        let kinds: Vec<String> = std::env::var("KIND").unwrap_or("title".into()).split(',').map(str::to_string).collect();
        THEMES.par_iter().filter(|t| only.is_empty() || only.contains(&t.number)).for_each(|t| {
            for kind in &kinds {
                let mut s = if std::env::var("TALL").is_ok() { video(1080, 1920) } else { video(1920, 1080) };
                made(&mut s, json!({"recipe": "theme_background", "theme": t.number.to_string(), "seconds": 4})).unwrap();
                made(&mut s, piece(t, kind)).unwrap();
                if !t.finish.is_empty() {
                    made(&mut s, json!({"recipe": "theme_finish", "theme": t.number.to_string()})).unwrap();
                }
                shot(&s, 2.6, 0.5).save(format!("{folder}/{:03}-{kind}.jpg", t.number)).unwrap();
            }
        });
    }
}
