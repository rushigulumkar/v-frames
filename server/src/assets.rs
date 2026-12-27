//! The design materials that come with v-frames: icons, fonts, gradients, surfaces and paintings. All of them
//! may be used in any video. Where each comes from: `assets/SOURCES.md`.

use std::collections::{BTreeMap, HashMap};
use std::io::Read as _;
use std::sync::{LazyLock, Once};

use filmcraft_engine::EngineError;
use image::imageops::{self, FilterType};
use image::{Rgba, RgbaImage};
use resvg::{tiny_skia, usvg};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::notes::Source;
use crate::recipes::{Step, refuse};

/// Every file in `assets`, by its path there.
static FILES: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/assets.rs"));

pub fn file(path: &str) -> Option<&'static [u8]> {
    FILES.binary_search_by(|(name, _)| (*name).cmp(path)).ok().map(|at| FILES[at].1)
}

/// The names of the files in a folder that end like this.
fn names(folder: &'static str, ending: &'static str) -> impl Iterator<Item = &'static str> {
    FILES.iter().filter_map(move |(name, _)| name.strip_prefix(folder)?.strip_prefix('/')?.strip_suffix(ending))
}

/// Give the fonts to the engine. The first call does the work.
pub fn fonts() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        for ending in [".ttf", ".otf"] {
            for name in names("fonts", ending) {
                if let Some(data) = file(&format!("fonts/{name}{ending}")) {
                    filmcraft_text::fonts::add_font_data(data.to_vec());
                }
            }
        }
    });
}

/// The heavy cut of a font, if it has one. The engine would thicken a font by itself otherwise,
/// which spoils display letters.
pub fn heavy(family: &str) -> &'static str {
    let short: String = family.split_whitespace().collect();
    if family == "Inter" || names("fonts", "-Bold.ttf").any(|n| n == short) { "Bold" } else { "Regular" }
}

/// Fonts that no theme has by itself: for Hindi and Marathi, and for special titles.
pub const MORE_FONTS: &[&str] = &["Kalam", "Khand", "Tiro Devanagari Hindi", "Yatra One", "League Script", "Knewave", "Ostrich Sans"];

/// Whether a text has letters of Hindi, Marathi or Nepali.
fn devanagari(text: &str) -> bool {
    text.chars().any(|c| ('\u{900}'..='\u{97f}').contains(&c))
}

/// The font itself, or for Hindi and Marathi one of the same character that has their letters.
pub fn suited(font: &'static str, text: &str, heading: bool) -> &'static str {
    const HAVE: &[&str] = &["Baloo 2", "Poppins", "Kalam", "Khand", "Tiro Devanagari Hindi", "Yatra One"];
    const BY_HAND: &[&str] = &["Caveat", "Gaegu", "Permanent Marker", "Special Elite", "League Script", "Knewave"];
    const SERIF: &[&str] = &["Playfair", "Playfair Display", "Cormorant", "Fraunces", "Newsreader", "Instrument Serif", "Cinzel", "UnifrakturCook"];
    const TIGHT: &[&str] = &["Anton", "Bebas Neue", "Archivo Black", "Ostrich Sans", "Oxanium", "Chakra Petch", "Michroma", "Audiowide", "Press Start 2P", "VT323", "JetBrains Mono", "Rubik Glitch"];
    const FESTIVE: &[&str] = &["Righteous", "Limelight", "Monoton", "Poiret One"];
    match font {
        _ if !devanagari(text) || HAVE.contains(&font) => font,
        _ if BY_HAND.contains(&font) => "Kalam",
        _ if SERIF.contains(&font) => "Tiro Devanagari Hindi",
        _ if TIGHT.contains(&font) => "Khand",
        _ if FESTIVE.contains(&font) && heading => "Yatra One",
        "Fredoka" | "Nunito" => "Baloo 2",
        _ => "Poppins",
    }
}

/// Colours that flow into one another.
#[derive(Deserialize)]
pub struct Gradient {
    pub name: String,
    from: String,
    pub colors: Vec<String>,
}

static GRADIENTS: LazyLock<Vec<Gradient>> = LazyLock::new(|| file("gradients/gradients.json").and_then(|f| serde_json::from_slice(f).ok()).unwrap_or_default());

pub fn gradient(name: &str) -> Option<&'static Gradient> {
    GRADIENTS.iter().find(|g| g.name.eq_ignore_ascii_case(name.trim()))
}

/// The gradients that suit these words, by their name and their colours: "blue purple", "sunset".
pub fn gradients(words: &str, most: usize) -> Vec<Value> {
    let words = plain(words);
    let mut found: Vec<(f64, &Gradient)> = GRADIENTS
        .iter()
        .map(|g| {
            let name = plain(&g.name);
            let fit = words.iter().map(|w| {
                let colored = g.colors.iter().filter(|c| is_called(c, w)).count() as f64 / g.colors.len() as f64;
                if name.contains(w) { 2.0 } else { colored }
            });
            (fit.sum(), g)
        })
        .filter(|(fit, _)| *fit > 0.0)
        .collect();
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    found.into_iter().take(most).map(|(_, g)| json!({"name": format!("grad:{}", g.name), "colors": g.colors})).collect()
}

/// Whether people would call a colour like #ff8800 by this word.
fn is_called(color: &str, word: &str) -> bool {
    let part = |i: usize| color.get(i..i + 2).and_then(|v| u8::from_str_radix(v, 16).ok()).map_or(0.0, |v| f64::from(v) / 255.0);
    let (r, g, b) = (part(1), part(3), part(5));
    let (high, low) = (r.max(g).max(b), r.min(g).min(b));
    let (span, light) = (high - low, (high + low) / 2.0);
    let hue = if span <= 0.0 { 0.0 } else if high == r { 60.0 * ((g - b) / span).rem_euclid(6.0) } else if high == g { 60.0 * ((b - r) / span + 2.0) } else { 60.0 * ((r - g) / span + 4.0) };
    let colored = span > 0.15;
    let within = |from: f64, to: f64| colored && (from..to).contains(&hue);
    match word {
        "dark" => light < 0.25,
        "light" | "pastel" | "soft" => light > 0.75,
        "white" => light > 0.93,
        "black" => light < 0.1,
        "grey" | "gray" | "silver" => !colored && (0.1..0.93).contains(&light),
        "red" => light < 0.8 && (within(345.0, 361.0) || within(0.0, 14.0)),
        "orange" => within(14.0, 42.0),
        "yellow" => within(42.0, 68.0),
        "gold" | "golden" => within(35.0, 55.0) && light < 0.7,
        "green" => within(68.0, 165.0),
        "turquoise" | "teal" | "cyan" => within(160.0, 195.0),
        "blue" => within(190.0, 252.0),
        "purple" | "violet" => within(252.0, 295.0),
        "pink" | "magenta" => within(295.0, 345.0) || light > 0.75 && (within(345.0, 361.0) || within(0.0, 12.0)),
        "warm" => within(0.0, 60.0) || within(330.0, 361.0),
        "cool" | "cold" => within(165.0, 270.0),
        _ => false,
    }
}

#[derive(Deserialize)]
struct Icon {
    /// The drawing, as SVG.
    b: String,
    w: Option<f32>,
    h: Option<f32>,
    l: Option<f32>,
    t: Option<f32>,
}

#[derive(Deserialize)]
struct Set {
    width: f32,
    height: f32,
    icons: BTreeMap<String, Icon>,
}

static SETS: LazyLock<BTreeMap<&'static str, Set>> = LazyLock::new(|| {
    let read = |name: &'static str| {
        let mut text = String::new();
        flate2::read::GzDecoder::new(file(&format!("icons/{name}.json.gz"))?).read_to_string(&mut text).ok()?;
        Some((name, serde_json::from_str(&text).ok()?))
    };
    names("icons", ".json.gz").filter_map(read).collect()
});

/// The set of small clay-like 3D objects, which are pictures rather than drawings.
const SOLID: &str = "solid";

pub fn sets() -> impl Iterator<Item = &'static str> {
    SETS.keys().copied().chain([SOLID])
}

/// Weather icons that the drawing library shows as nothing.
const EMPTY: &[&str] = &["pressure-high", "pressure-high-fill", "pressure-low", "pressure-low-fill", "smoke-particles", "smoke-particles-fill"];

fn all_in(set: &str) -> Vec<&'static str> {
    match SETS.get_key_value(set) {
        Some((_, found)) => found.icons.keys().map(String::as_str).filter(|name| set != "weather" || !EMPTY.contains(name)).collect(),
        None if set == SOLID => names("solid", ".png").collect(),
        None => Vec::new(),
    }
}

/// Everyday words for things that the sets call something else.
const ALSO: &[(&str, &str)] = &[
    ("growth", "trending"), ("money", "dollar"), ("cash", "dollar"), ("idea", "bulb"), ("light", "bulb"), ("bulb", "lightbulb"), ("time", "clock"), ("speed", "zap"), ("fast", "zap"),
    ("fast", "rocket"), ("quick", "lightning"), ("launch", "rocket"), ("start", "rocket"), ("safe", "shield"), ("security", "shield"), ("secure", "lock"), ("love", "heart"),
    ("like", "thumb"), ("yes", "check"), ("done", "check"), ("done", "tick"), ("no", "x"), ("person", "user"), ("people", "users"), ("team", "users"), ("customer", "user"), ("place", "map"),
    ("place", "location"), ("shop", "store"), ("shop", "cart"), ("buy", "cart"), ("message", "chat"), ("message", "message"), ("email", "mail"), ("call", "phone"), ("win", "trophy"), ("best", "medal"),
    ("video", "video"), ("film", "camera"), ("photo", "camera"), ("picture", "image"), ("settings", "gear"), ("settings", "setting"), ("tool", "wrench"), ("ai", "sparkles"), ("ai", "sparkle"), ("ai", "robot"), ("magic", "sparkles"),
    ("data", "chart"), ("results", "chart"), ("world", "globe"), ("internet", "globe"), ("internet", "wifi"), ("learn", "book"), ("study", "book"), ("work", "briefcase"), ("music", "music"), ("sound", "speaker"),
    ("home", "house"), ("nature", "leaf"), ("plant", "leaf"), ("warm", "sun"), ("cold", "snow"), ("food", "pizza"), ("drink", "coffee"), ("travel", "plane"), ("car", "car"), ("fire", "flame"), ("hot", "fire"), ("goal", "target"),
    ("search", "search"), ("search", "magnifying"), ("search", "zoom"), ("code", "code"), ("write", "pencil"), ("write", "pen"), ("gift", "gift"), ("party", "confetti"), ("celebrate", "party"),
];

/// How well a name fits the words asked for. 0 is not at all.
fn fits(name: &str, words: &[String]) -> u32 {
    let parts: Vec<&str> = name.split('-').collect();
    let one = |word: &str| {
        if parts.contains(&word) {
            60
        } else if parts.iter().any(|p| p.len() > 2 && word.len() > 2 && (p.starts_with(word) || word.starts_with(p))) {
            30
        } else if word.len() > 3 && name.contains(word) {
            12
        } else {
            0
        }
    };
    let whole: u32 = words
        .iter()
        .map(|word| {
            let also = ALSO.iter().filter(|(said, _)| said == word).map(|(_, meant)| one(meant) * 3 / 4).max().unwrap_or(0);
            one(word).max(also)
        })
        .sum();
    // of two that fit, the plainer one
    if whole == 0 { 0 } else { (whole + 20).saturating_sub(4 * parts.len() as u32).max(1) }
}

fn plain(words: &str) -> Vec<String> {
    words.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_string).collect()
}

/// The icons that suit these words, best first, as `set:name`.
pub fn search(words: &str, set: Option<&str>, most: usize) -> Vec<String> {
    let words = plain(words);
    let mut found: Vec<(u32, String)> = sets()
        .filter(|s| set.is_none_or(|wanted| wanted == *s))
        .flat_map(|s| all_in(s).into_iter().map(move |n| (s, n)))
        .filter_map(|(s, n)| {
            let much = fits(n, &words);
            (much > 0).then(|| (much, format!("{s}:{n}")))
        })
        .collect();
    found.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.len().cmp(&b.1.len())).then_with(|| a.1.cmp(&b.1)));
    found.truncate(most);
    found.into_iter().map(|(_, name)| name).collect()
}

/// The icon somebody means: `set:name`, or words, looked for in one set first and then in the others.
pub fn meant(wanted: &str, first: &str) -> Step<String> {
    if let Some((set, name)) = wanted.split_once(':')
        && all_in(set.trim()).contains(&name.trim())
    {
        return Ok(format!("{}:{}", set.trim(), name.trim()));
    }
    let wanted = wanted.rsplit(':').next().unwrap_or(wanted);
    let close = |set: Option<&str>| search(wanted, set, 1).pop();
    close(Some(first)).or_else(|| close(Some("solid-line"))).or_else(|| close(None)).ok_or_else(|| refuse(&format!("There is no icon for “{wanted}”. Look for one with find_graphics.")))
}

/// Draw an icon that fits inside a square of this many pixels. Icons of one colour take `color`.
pub fn icon(id: &str, color: &str, size: u32) -> Step<RgbaImage> {
    let missing = || refuse(&format!("There is no icon {id}"));
    let (set, name) = id.split_once(':').ok_or_else(missing)?;
    let size = size.clamp(8, 4096);
    if set == SOLID {
        let whole = image::load_from_memory(file(&format!("solid/{name}.png")).ok_or_else(missing)?).map_err(|e| refuse(&e.to_string()))?;
        return Ok(whole.resize(size, size, FilterType::CatmullRom).to_rgba8());
    }
    let of = SETS.get(set).ok_or_else(missing)?;
    let drawing = of.icons.get(name).ok_or_else(missing)?;
    let (w, h) = (drawing.w.unwrap_or(of.width), drawing.h.unwrap_or(of.height));
    let (left, top) = (drawing.l.unwrap_or(0.0), drawing.t.unwrap_or(0.0));
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{w}" height="{h}" viewBox="{left} {top} {w} {h}">{}</svg>"#,
        drawing.b.replace("currentColor", color)
    );
    let tree = usvg::Tree::from_str(&svg, &usvg::Options::default()).map_err(|e| refuse(&format!("The icon {id} can't be drawn: {e}")))?;
    let scale = size as f32 / w.max(h);
    let (across, down) = (((w * scale).round() as u32).max(1), ((h * scale).round() as u32).max(1));
    let mut map = tiny_skia::Pixmap::new(across, down).ok_or_else(missing)?;
    resvg::render(&tree, tiny_skia::Transform::from_scale(scale, scale), &mut map.as_mut());
    let straight = map.pixels().iter().flat_map(|p| { let c = p.demultiply(); [c.red(), c.green(), c.blue(), c.alpha()] }).collect();
    RgbaImage::from_raw(across, down, straight).ok_or_else(missing)
}

/// Lay pictures on a clear page, each with its centre at a place.
pub fn sheet(width: u32, height: u32, parts: &[(RgbaImage, [f64; 2])]) -> RgbaImage {
    let mut page = RgbaImage::new(width, height);
    for (part, [x, y]) in parts {
        imageops::overlay(&mut page, part, (x - f64::from(part.width()) / 2.0) as i64, (y - f64::from(part.height()) / 2.0) as i64);
    }
    page
}

pub fn surfaces() -> Vec<&'static str> {
    names("textures", ".jpg").collect()
}

/// The paintings, with who made them.
static PAINTINGS: LazyLock<HashMap<String, Value>> = LazyLock::new(|| {
    let all: Vec<Value> = file("art/credits.json").and_then(|f| serde_json::from_slice(f).ok()).unwrap_or_default();
    all.into_iter().filter_map(|one| Some((one["name"].as_str()?.to_string(), one))).collect()
});

pub fn paintings() -> Vec<Value> {
    let mut all: Vec<Value> = PAINTINGS.values().map(|p| json!({"name": p["name"], "title": p["title"], "by": p["by"], "date": p["date"]})).collect();
    all.sort_by_key(|p| p["name"].as_str().unwrap_or_default().to_string());
    all
}

/// A surface or painting that fills a picture of this size, pulled towards a colour so that words on
/// it can be read. `tint` goes from 0 to 1.
pub fn fill(name: &str, width: u32, height: u32, color: [u8; 3], tint: f32) -> Step<RgbaImage> {
    let missing = || refuse(&format!("There is no surface or painting {name}"));
    let (folder, short) = name.split_once(':').ok_or_else(missing)?;
    let data = match folder {
        "tex" => file(&format!("textures/{short}.jpg")),
        "art" => file(&format!("art/{short}.jpg")),
        _ => None,
    };
    let whole = image::load_from_memory(data.ok_or_else(missing)?).map_err(|e| refuse(&e.to_string()))?.to_rgba8();
    let mut page = if folder == "art" {
        image::DynamicImage::from(whole).resize_to_fill(width, height, FilterType::CatmullRom).to_rgba8()
    } else {
        // surfaces repeat without a seam; one tile is as wide as the shorter side
        let tile = imageops::resize(&whole, width.min(height), width.min(height), FilterType::CatmullRom);
        let mut page = RgbaImage::new(width, height);
        imageops::tile(&mut page, &tile);
        page
    };
    if folder == "tex" {
        // keep the grain of the surface, but let the theme's own colour decide how light it is
        let sums = page.pixels().fold([0u64; 3], |s, p| [s[0] + u64::from(p[0]), s[1] + u64::from(p[1]), s[2] + u64::from(p[2])]);
        let mean = sums.map(|s| s as f32 / (width as f32 * height as f32));
        for Rgba([r, g, b, _]) in page.pixels_mut() {
            for (c, (mean, goal)) in [r, g, b].into_iter().zip(mean.into_iter().zip(color)) {
                let own = f32::from(*c);
                let moved = f32::from(goal) * (own / mean.max(1.0)).powf(0.9);
                *c = (own * (1.0 - tint) + moved * tint).clamp(0.0, 255.0) as u8;
            }
        }
    } else {
        for Rgba([r, g, b, _]) in page.pixels_mut() {
            for (c, goal) in [r, g, b].into_iter().zip(color) {
                *c = (f32::from(*c) * (1.0 - tint) + f32::from(goal) * tint) as u8;
            }
        }
    }
    Ok(page)
}

/// Where a painting, a surface or a set of icons comes from.
pub fn source(name: &str) -> Source {
    let (kind, short) = name.split_once(':').unwrap_or((name, ""));
    let (origin, licence) = match kind {
        "art" => {
            let about = PAINTINGS.get(short);
            let part = |k: &str| about.and_then(|a| a[k].as_str().map(str::to_string)).unwrap_or_default();
            let by = about.and_then(|a| a["by"][0].as_str().map(str::to_string)).unwrap_or_default();
            (format!("{}, {by}. The Cleveland Museum of Art, {}", part("title"), part("page")), "CC0")
        }
        "tex" => (format!("The surface “{short}”, from ambientCG"), "CC0"),
        "grad" => (format!("The gradient “{short}”, from {}", gradient(short).map_or("uiGradients", |g| &g.from)), "MIT"),
        "solid" => ("3dicons".into(), "CC0"),
        "people" => ("Open Peeps and Notionists".into(), "CC0"),
        "line" => ("Lucide icons".into(), "ISC"),
        "solid-line" => ("Phosphor icons".into(), "MIT"),
        "pixel" => ("Pixelarticons".into(), "MIT"),
        "doodle" => ("Doodle Icons".into(), "MIT"),
        "weather" => ("Meteocons".into(), "MIT"),
        "emoji" => ("Fluent Emoji".into(), "MIT"),
        "shapes" => ("Coolshapes".into(), "MIT"),
        _ => ("Withicons".into(), "MIT"),
    };
    Source { origin, licence: licence.into(), made_with_ai: false }
}

pub fn save(picture: &RgbaImage, path: &std::path::Path) -> Step<()> {
    let failed = |e: &dyn std::fmt::Display| EngineError::Other(format!("The picture could not be saved: {e}"));
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(|e| failed(&e))?;
    }
    // a picture that was cut off halfway must not be taken for a finished one
    let half = path.with_extension("half");
    picture.save_with_format(&half, image::ImageFormat::Png).map_err(|e| failed(&e))?;
    std::fs::rename(&half, path).map_err(|e| failed(&e))
}

#[cfg(test)]
mod tests {
    use rayon::prelude::*;

    use super::*;

    #[test]
    fn everyday_words_find_an_icon() {
        for word in ["rocket", "growth", "money", "idea", "team", "secure", "time", "fast", "home", "ai", "email", "search", "done"] {
            for set in ["line", "solid-line"] {
                assert!(!search(word, Some(set), 3).is_empty(), "{word} in {set}");
            }
        }
        assert_eq!(search("heart", Some("line"), 1), ["line:heart"]);
        assert_eq!(meant("rocket", "solid").unwrap(), "solid:rocket");
        assert_eq!(meant("line:rocket", "solid").unwrap(), "line:rocket");
        assert!(meant("qqqxyz", "line").is_err());
    }

    /// Every icon in every set can be drawn and shows something.
    #[test]
    fn every_icon_draws() {
        assert_eq!(sets().count(), 12);
        let all: Vec<String> = sets().flat_map(|s| all_in(s).into_iter().map(move |n| format!("{s}:{n}"))).collect();
        assert!(all.len() > 13_000, "{}", all.len());
        let empty: Vec<&String> = all.par_iter().filter(|id| icon(id, "#ff0000", 32).map_or(true, |i| i.pixels().map(|p| u32::from(p[3])).sum::<u32>() < 255)).collect();
        assert!(empty.is_empty(), "{} are empty, such as {:?}", empty.len(), &empty[..empty.len().min(20)]);
    }

    #[test]
    fn surfaces_take_the_theme_color_and_paintings_have_a_source() {
        for name in surfaces() {
            let page = fill(&format!("tex:{name}"), 160, 90, [240, 230, 210], 1.0).unwrap();
            let mean = page.pixels().map(|p| f32::from(p[1])).sum::<f32>() / 14_400.0;
            assert!((mean - 225.0).abs() < 30.0, "{name}: {mean}");
        }
        assert_eq!(paintings().len(), 18);
        for p in paintings() {
            let name = format!("art:{}", p["name"].as_str().unwrap());
            assert_eq!(fill(&name, 90, 160, [0, 0, 0], 0.3).unwrap().dimensions(), (90, 160));
            assert!(source(&name).origin.contains("clevelandart.org"), "{name}");
        }
    }
}
