//! Free videos, pictures, music and sounds from three libraries, asked one after the other: Pexels,
//! then Pixabay, then Openverse. Only works that anyone may use and change, also for business, are
//! shown, and no small ones or ones that name a watermark. Works that need a credit line come only on
//! request. Pexels and Pixabay need a free key that the person gets there. Keys stay in one file on
//! this computer and are never sent to the browser.

use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::time::{Duration, Instant};

use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, HeaderValue};
use reqwest::{RequestBuilder, StatusCode, Url};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::io::AsyncWriteExt;

use crate::engine::Engine;
use crate::error::{AppError, Result};
use crate::materials::Kind;
use crate::notes::Source;

const OPENVERSE: &str = "https://api.openverse.org/v1/";
const PEXELS: &str = "https://api.pexels.com/v1/";
const PIXABAY: &str = "https://pixabay.com/api/";
/// No licence that forbids business or changes, or that asks for the same licence on the video.
const LICENCES: &str = "cc0,pdm,by";
/// These need no credit line either.
const NO_CREDIT: &str = "cc0,pdm";
/// Signs that a file is a preview from a paid library. Such files get uploaded as free ones.
const NOT_CLEAN: &[&str] = &["watermark", "shutterstock", "gettyimages", "getty images", "istock", "alamy", "dreamstime", "depositphotos", "123rf", "adobe stock", "adobestock", "bigstock", "pond5", "storyblocks", "envato", "audiojungle", "videohive", "freepik"];
/// Pictures and videos with a shorter side than this look soft in a video.
const SMALLEST_SIDE: u64 = 720;
/// It refuses programs that fetch its files, and Openverse can't show its pictures small.
const NOT_FROM: &str = "wikimedia,wikimedia_audio";
const MOST_BYTES: u64 = 500_000_000;
const MOST_KEPT: usize = 150;
/// With this many works the next library isn't asked.
const ENOUGH: usize = 6;
/// Pixabay asks that the same search isn't sent again for a day. Its addresses work that long too.
const KEPT_FOR: Duration = Duration::from_secs(24 * 60 * 60);
/// Width and height that a video has to fill when no project is open.
const USUAL_FRAME: (u64, u64) = (1920, 1080);
/// The short side of a video that is only shown before it is added.
const SHOWN_SIDE: u64 = 540;

static WEB: LazyLock<reqwest::Client> = LazyLock::new(|| {
    let safe = reqwest::redirect::Policy::custom(|next| if next.previous().len() < 5 && allowed(next.url()) { next.follow() } else { next.stop() });
    reqwest::Client::builder()
        .user_agent("free-media-search/1.0")
        .connect_timeout(Duration::from_secs(15))
        .read_timeout(Duration::from_secs(40))
        .redirect(safe)
        .build()
        .expect("the client starts with these settings")
});

/// The libraries allow a limited number of searches, so the same words are looked up once a day.
/// The answers are kept as they came, because the project they are for can change.
static FOUND: LazyLock<Mutex<HashMap<String, (Instant, Vec<Value>)>>> = LazyLock::new(Mutex::default);

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    Pexels,
    Pixabay,
    #[default]
    Openverse,
}

impl Place {
    fn name(self) -> &'static str {
        match self {
            Self::Pexels => "Pexels",
            Self::Pixabay => "Pixabay",
            Self::Openverse => "Openverse",
        }
    }

    /// Where a kind of work is looked for, in this order.
    fn for_kind(kind: Kind) -> Result<&'static [Self]> {
        Ok(match kind {
            Kind::Video => &[Self::Pexels, Self::Pixabay],
            Kind::Image => &[Self::Pexels, Self::Pixabay, Self::Openverse],
            Kind::Music | Kind::Sound => &[Self::Openverse],
            Kind::Reference | Kind::Voiceover => return Err(AppError::bad("Free videos, pictures, music and sounds can be searched, but not voices")),
        })
    }
}

/// A work of a library, for the list.
#[derive(Clone, Debug, Serialize)]
pub struct Work {
    id: String,
    kind: Kind,
    place: Place,
    title: String,
    by: String,
    /// Where a person can look at the work and its licence.
    page: String,
    /// To see large or listen to before adding. Smaller than the file itself where there is a copy.
    url: String,
    licence: String,
    credit: bool,
    seconds: Option<f64>,
    width: Option<u64>,
    height: Option<u64>,
    small: Option<String>,
    /// The file that is added.
    #[serde(skip)]
    file: String,
    #[serde(skip)]
    source: Source,
}

/// The keys for the libraries that need one. No `Debug`, so a key can't end up in a log.
#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(default)]
struct Keys {
    pexels: String,
    pixabay: String,
}

pub struct Library {
    file: PathBuf,
    keys: Mutex<Keys>,
}

impl Library {
    pub fn open(data: &Path) -> Self {
        let file = data.join("library-keys.json");
        let keys = crate::files::read(&file).unwrap_or_default();
        Self { file, keys: Mutex::new(keys) }
    }

    fn key(&self, place: Place) -> String {
        let keys = self.keys.lock().unwrap_or_else(PoisonError::into_inner);
        match place {
            Place::Pexels => keys.pexels.clone(),
            Place::Pixabay => keys.pixabay.clone(),
            Place::Openverse => String::new(),
        }
    }

    /// Which keys are saved. Never the keys themselves.
    pub fn saved(&self) -> Value {
        json!({"pexels": !self.key(Place::Pexels).is_empty(), "pixabay": !self.key(Place::Pixabay).is_empty()})
    }

    /// Try a key with one search, then keep it. An empty key removes the saved one.
    pub async fn save_key(&self, place: Place, key: &str) -> Result<Value> {
        let key = key.trim();
        if place == Place::Openverse {
            return Err(AppError::bad("Openverse needs no key"));
        }
        if key.len() > 200 || !key.chars().all(|c| c.is_ascii_graphic()) {
            return Err(AppError::bad("That doesn't look like a key. Copy it again, without spaces."));
        }
        if !key.is_empty() {
            search(place, Kind::Image, "sea", false, key).await?;
        }
        let mut keys = self.keys.lock().unwrap_or_else(PoisonError::into_inner);
        let mut next = keys.clone();
        match place {
            Place::Pexels => next.pexels = key.into(),
            _ => next.pixabay = key.into(),
        }
        self.write(&next)?;
        *keys = next;
        drop(keys);
        Ok(self.saved())
    }

    /// Written beside the old file first, so a crash can't leave half a file. Only this user may read it.
    fn write(&self, keys: &Keys) -> Result<()> {
        let draft = self.file.with_extension("new");
        let _ = std::fs::remove_file(&draft);
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        options.open(&draft)?.write_all(&serde_json::to_vec_pretty(keys).map_err(AppError::internal)?)?;
        Ok(std::fs::rename(&draft, &self.file)?)
    }

    /// Works that fit these words. Nothing is downloaded. The next library is asked only if the one
    /// before found little or didn't answer. With `only`, that one library is asked. Works that need
    /// a credit line are left out unless `credit` is set. Videos are chosen to fill the `frame`.
    async fn find(&self, kind: Kind, words: &str, only: Option<Place>, credit: bool, frame: (u64, u64)) -> Result<Value> {
        let order = Place::for_kind(kind)?;
        let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
        if !(2..=100).contains(&words.chars().count()) {
            return Err(AppError::bad("Search with 2 to 100 characters, such as “calm piano”"));
        }
        if only.is_some_and(|place| !order.contains(&place)) {
            return Err(AppError::bad("This library doesn't have that kind of work"));
        }
        let (mut works, mut asked, mut problems) = (Vec::new(), Vec::new(), Vec::new());
        for &place in order.iter().filter(|p| only.is_none_or(|o| o == **p)) {
            if works.len() >= ENOUGH {
                break;
            }
            let key = self.key(place);
            if key.is_empty() && place != Place::Openverse {
                problems.push(format!("{} needs a free key. The person can add it in this search window under Keys.", place.name()));
                continue;
            }
            asked.push(place);
            match known_or_search(place, kind, &words, credit, &key).await {
                Ok(found) => works.extend(found.iter().filter_map(|w| read(place, kind, w, frame)).filter(|w| credit || !w.credit)),
                Err(e) => problems.push(e.message),
            }
        }
        // what is left to ask when these don't fit
        let last = only.or(asked.last().copied()).and_then(|p| order.iter().position(|o| *o == p));
        let next = order.iter().skip(last.map_or(0, |i| i + 1)).find(|p| !asked.contains(p) && (**p == Place::Openverse || !self.key(**p).is_empty()));
        Ok(json!({"works": works, "asked": asked, "next": next, "problems": problems, "note": "Look at the page of a work before you publish: its licence is what the person who uploaded it says."}))
    }
}

/// A file on the public web, not something inside this network.
fn allowed(url: &Url) -> bool {
    url.scheme() == "https" && url.port().is_none() && url.domain().is_some_and(|d| d.contains('.') && !d.ends_with(".local") && !d.ends_with(".internal") && !d.ends_with(".localhost"))
}

fn safe(url: &str) -> Option<String> {
    Url::parse(url).ok().filter(allowed).map(String::from)
}

fn text(v: &Value, name: &str) -> String {
    v[name].as_str().unwrap_or_default().trim().to_string()
}

fn or(text: String, other: &str) -> String {
    if text.is_empty() { other.into() } else { text }
}

fn openverse(kind: Kind, w: &Value) -> Option<Work> {
    let licence = text(w, "license");
    let url = safe(&text(w, "url"))?;
    if !LICENCES.split(',').any(|l| l == licence) {
        return None;
    }
    let page = Url::parse(&text(w, "foreign_landing_url")).ok().filter(|u| matches!(u.scheme(), "https" | "http"))?.to_string();
    let credit = licence == "by";
    // the service adds a sentence about where the licence can be read
    let line = text(w, "attribution");
    let source = Source {
        origin: format!("{}, found with Openverse: {page}", or(text(w, "creator"), "Unknown author")),
        licence: if credit { format!("Free to use, also for business, with this credit: {line}") } else { format!("Free to use, also for business: {line}") },
        made_with_ai: false,
    };
    let (mut width, mut height) = (None, None);
    if let (Kind::Image, Some(wide), Some(high)) = (kind, w["width"].as_f64(), w["height"].as_f64()) {
        // StockSnap gives out a smaller copy than the one it lists. The large one is on its page.
        let given = if url.contains("/960w/") { wide.min(960.0) } else { wide };
        width = Some(given.round() as u64);
        height = Some((high * given / wide.max(1.0)).round() as u64);
    }
    Some(Work {
        id: text(w, "id"),
        kind,
        place: Place::Openverse,
        title: or(text(w, "title"), "Without a title"),
        by: text(w, "creator"),
        page,
        file: url.clone(),
        url,
        licence: match licence.as_str() {
            "by" => format!("CC BY {}", text(w, "license_version")),
            "cc0" => "CC0".into(),
            _ => "Public domain".into(),
        },
        credit,
        seconds: if kind == Kind::Image { None } else { w["duration"].as_f64().map(|ms| (ms / 1000.0).round()) },
        width,
        height,
        small: if kind == Kind::Image { safe(&text(w, "thumbnail")) } else { None },
        source,
    })
}

/// One size of a video.
#[derive(Clone)]
struct Size {
    width: u64,
    height: u64,
    url: String,
}

impl Size {
    fn area(&self) -> u64 {
        self.width * self.height
    }

    /// Whether it covers the frame without being made larger.
    fn fills(&self, (width, height): (u64, u64)) -> bool {
        self.width >= width && self.height >= height
    }
}

/// The smallest copy that is large enough, or the largest there is.
fn large_enough(sizes: &[Size], enough: impl Fn(&Size) -> bool) -> Option<&Size> {
    sizes.iter().filter(|s| enough(s)).min_by_key(|s| s.area()).or_else(|| sizes.iter().max_by_key(|s| s.area()))
}

/// `https://www.pexels.com/video/drone-view-of-a-city-1234/` is called "Drone view of a city".
fn name_in(page: &str) -> String {
    let last = page.trim_end_matches('/').rsplit('/').next().unwrap_or_default();
    let words = last.split('-').filter(|w| !w.is_empty() && !w.chars().all(|c| c.is_ascii_digit())).collect::<Vec<_>>().join(" ");
    let mut letters = words.chars();
    letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

fn pexels(kind: Kind, w: &Value, frame: (u64, u64)) -> Option<Work> {
    let page = safe(&text(w, "url"))?;
    let (by, title, file, url, small, width, height);
    if kind == Kind::Video {
        let sizes: Vec<Size> = w["video_files"].as_array()?.iter().filter(|f| f["file_type"] == "video/mp4").filter_map(|f| Some(Size { width: f["width"].as_u64()?, height: f["height"].as_u64()?, url: safe(&text(f, "link"))? })).collect();
        let best = large_enough(&sizes, |s| s.fills(frame))?;
        by = text(&w["user"], "name");
        title = name_in(&page);
        (file, width, height) = (best.url.clone(), Some(best.width), Some(best.height));
        url = large_enough(&sizes, |s| s.width.min(s.height) >= SHOWN_SIDE)?.url.clone();
        small = safe(&text(w, "image"));
    } else {
        by = text(w, "photographer");
        title = or(text(w, "alt"), &name_in(&page));
        file = safe(&text(&w["src"], "original"))?;
        (width, height) = (w["width"].as_u64(), w["height"].as_u64());
        small = safe(&text(&w["src"], "medium"));
        url = safe(&text(&w["src"], "large2x")).unwrap_or_else(|| file.clone());
    }
    let source = Source {
        origin: format!("{} on Pexels: {page}", or(by.clone(), "Unknown author")),
        licence: "Pexels licence: free to use and change, also for business, and no credit is needed. Not as a logo, not unchanged for sale, and not as if the people or brands in it recommend something.".into(),
        made_with_ai: false,
    };
    Some(Work { id: w["id"].as_u64()?.to_string(), kind, place: Place::Pexels, title: or(title, "Without a title"), by, page, url, licence: "Pexels licence".into(), credit: false, seconds: if kind == Kind::Video { w["duration"].as_f64() } else { None }, width, height, small, file, source })
}

fn pixabay(kind: Kind, w: &Value, frame: (u64, u64)) -> Option<Work> {
    let page = safe(&text(w, "pageURL"))?;
    let by = text(w, "user");
    let (file, url, small, width, height);
    if kind == Kind::Video {
        let sizes: Vec<Size> = ["large", "medium", "small", "tiny"].iter().map(|name| &w["videos"][name]).filter_map(|f| Some(Size { width: f["width"].as_u64()?, height: f["height"].as_u64()?, url: safe(&text(f, "url"))? })).collect();
        let best = large_enough(&sizes, |s| s.fills(frame))?;
        (file, width, height) = (best.url.clone(), Some(best.width), Some(best.height));
        url = large_enough(&sizes, |s| s.width.min(s.height) >= SHOWN_SIDE)?.url.clone();
        small = safe(&text(&w["videos"]["tiny"], "thumbnail"));
    } else {
        let (wide, high) = (w["imageWidth"].as_f64()?, w["imageHeight"].as_f64()?);
        // a normal account gets the copy that is 1280 pixels long, not the original
        let (given, most) = [("imageURL", f64::MAX), ("fullHDURL", 1920.0), ("largeImageURL", 1280.0)].into_iter().find_map(|(name, most)| Some((safe(&text(w, name))?, most)))?;
        let scale = (most / wide.max(high).max(1.0)).min(1.0);
        (width, height) = (Some((wide * scale).round() as u64), Some((high * scale).round() as u64));
        file = given;
        small = safe(&text(w, "webformatURL"));
        url = safe(&text(w, "largeImageURL")).unwrap_or_else(|| file.clone());
    }
    let title: String = text(w, "tags").split(',').map(str::trim).filter(|t| !t.is_empty()).take(4).collect::<Vec<_>>().join(", ");
    let source = Source {
        origin: format!("{} on Pixabay: {page}", or(by.clone(), "Unknown author")),
        licence: "Pixabay content licence: free to use and change, also for business, and no credit is needed. Not as a logo, not unchanged for sale, and not to advertise something if it shows a brand.".into(),
        made_with_ai: w["isAiGenerated"].as_bool().unwrap_or_default(),
    };
    Some(Work { id: w["id"].as_u64()?.to_string(), kind, place: Place::Pixabay, title: or(title, "Without a title"), by, page, url, licence: "Pixabay licence".into(), credit: false, seconds: if kind == Kind::Video { w["duration"].as_f64() } else { None }, width, height, small, file, source })
}

/// The ending a file gets, from what the site says it is.
fn ending(kind: Kind, mime: &str, url: &str) -> Option<&'static str> {
    let mime = mime.split(';').next().unwrap_or_default().trim().to_ascii_lowercase();
    Some(match (kind, mime.as_str()) {
        (Kind::Video, "video/mp4") => "mp4",
        (Kind::Video, "video/quicktime") => "mov",
        // some file stores don't say what a file is
        (Kind::Video, "application/octet-stream" | "binary/octet-stream") if Url::parse(url).is_ok_and(|u| u.path().ends_with(".mp4")) => "mp4",
        (Kind::Image, "image/jpeg" | "image/jpg") => "jpg",
        (Kind::Image, "image/png") => "png",
        (Kind::Music | Kind::Sound, "audio/mpeg" | "audio/mp3") => "mp3",
        (Kind::Music | Kind::Sound, "audio/ogg" | "application/ogg" | "audio/vorbis") => "ogg",
        (Kind::Music | Kind::Sound, "audio/wav" | "audio/x-wav" | "audio/wave" | "audio/vnd.wave") => "wav",
        (Kind::Music | Kind::Sound, "audio/flac" | "audio/x-flac") => "flac",
        _ => return None,
    })
}

/// Pixabay's key is part of the address, so an address never goes into a message.
fn offline(place: Place) -> impl Fn(reqwest::Error) -> AppError {
    move |e| AppError::new(axum::http::StatusCode::BAD_GATEWAY, "offline", format!("{} can't be reached: {}. Check the internet connection, then try again.", place.name(), e.without_url()))
}

async fn ask(place: Place, request: RequestBuilder) -> Result<Value> {
    let answer = request.send().await.map_err(offline(place))?;
    match (answer.status(), place) {
        (StatusCode::TOO_MANY_REQUESTS, Place::Openverse) => return Err(AppError::new(axum::http::StatusCode::TOO_MANY_REQUESTS, "busy", "Openverse allows only a limited number of searches a day from one place, and they are used up. Search on openverse.org yourself, or try again tomorrow.")),
        (StatusCode::TOO_MANY_REQUESTS, _) => return Err(AppError::new(axum::http::StatusCode::TOO_MANY_REQUESTS, "busy", format!("The searches {} allows are used up for now. Try again later.", place.name()))),
        (StatusCode::NOT_FOUND, _) => return Err(AppError::not_found(format!("This work is no longer on {}", place.name()))),
        (StatusCode::BAD_REQUEST | StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN, Place::Pexels | Place::Pixabay) => return Err(AppError::bad(format!("{} refused this. The saved key may be wrong: copy it again from its page.", place.name()))),
        _ => {}
    }
    let text = answer.error_for_status().map_err(offline(place))?.text().await.map_err(offline(place))?;
    serde_json::from_str(&text).map_err(|_| AppError::internal(format!("{} gave an answer that can't be read", place.name())))
}

/// A request to a library: a search, or one work when `id` is given.
fn request(place: Place, kind: Kind, words: &str, id: Option<&str>, credit: bool, key: &str) -> Result<RequestBuilder> {
    let (base, path) = match (place, kind) {
        (Place::Pexels, Kind::Video) => (PEXELS, id.map_or("videos/search".into(), |id| format!("videos/videos/{id}"))),
        (Place::Pexels, _) => (PEXELS, id.map_or("search".into(), |id| format!("photos/{id}"))),
        (Place::Pixabay, Kind::Video) => (PIXABAY, "videos/".into()),
        (Place::Pixabay, _) => (PIXABAY, String::new()),
        (Place::Openverse, Kind::Image) => (OPENVERSE, id.map_or("images/".into(), |id| format!("images/{id}/"))),
        (Place::Openverse, _) => (OPENVERSE, id.map_or("audio/".into(), |id| format!("audio/{id}/"))),
    };
    let mut url = Url::parse(base).and_then(|u| u.join(&path)).map_err(AppError::internal)?;
    if place == Place::Pixabay {
        url.query_pairs_mut().append_pair("key", key);
    }
    match (place, id) {
        (Place::Pixabay, Some(id)) => {
            url.query_pairs_mut().append_pair("id", id);
        }
        (_, Some(_)) => {}
        (Place::Pexels, None) => {
            url.query_pairs_mut().append_pair("query", words).append_pair("per_page", "20");
        }
        (Place::Pixabay, None) => {
            url.query_pairs_mut().append_pair("q", words).append_pair("per_page", "20").append_pair("safesearch", "true");
        }
        (Place::Openverse, None) => {
            let (name, value) = match kind {
                Kind::Music => ("category", "music"),
                Kind::Sound => ("category", "sound_effect"),
                _ => ("size", "large"),
            };
            url.query_pairs_mut().append_pair("q", words).append_pair("license", if credit { LICENCES } else { NO_CREDIT }).append_pair("page_size", "20").append_pair("excluded_source", NOT_FROM).append_pair(name, value);
        }
    }
    let request = WEB.get(url);
    if place != Place::Pexels {
        return Ok(request);
    }
    let mut key = HeaderValue::from_str(key).map_err(|_| AppError::bad("The saved key for Pexels can't be used. Copy it again."))?;
    key.set_sensitive(true);
    Ok(request.header(AUTHORIZATION, key))
}

/// A work that may be used, is large enough and shows no sign of a watermark. The picture itself
/// isn't looked at.
fn read(place: Place, kind: Kind, w: &Value, frame: (u64, u64)) -> Option<Work> {
    let work = match place {
        Place::Pexels => pexels(kind, w, frame),
        Place::Pixabay => pixabay(kind, w, frame),
        Place::Openverse => openverse(kind, w),
    }?;
    let tags = match &w["tags"] {
        Value::String(tags) => tags.clone(),
        Value::Array(tags) => tags.iter().filter_map(|t| t["name"].as_str()).collect::<Vec<_>>().join(", "),
        _ => String::new(),
    };
    let said = format!("{}\n{}\n{}\n{tags}", work.title, work.by, work.page).to_lowercase();
    let large = !matches!(kind, Kind::Video | Kind::Image) || work.width.zip(work.height).is_some_and(|(w, h)| w.min(h) >= SMALLEST_SIDE);
    (large && !NOT_CLEAN.iter().any(|sign| said.contains(sign))).then_some(work)
}

async fn search(place: Place, kind: Kind, words: &str, credit: bool, key: &str) -> Result<Vec<Value>> {
    let mut answer = ask(place, request(place, kind, words, None, credit, key)?).await?;
    let list = match (place, kind) {
        (Place::Pexels, Kind::Video) => "videos",
        (Place::Pexels, _) => "photos",
        (Place::Pixabay, _) => "hits",
        (Place::Openverse, _) => "results",
    };
    Ok(answer.get_mut(list).and_then(Value::as_array_mut).map(std::mem::take).unwrap_or_default())
}

async fn known_or_search(place: Place, kind: Kind, words: &str, credit: bool, key: &str) -> Result<Vec<Value>> {
    // only Openverse is asked in another way for works with a credit line
    let credit = credit && place == Place::Openverse;
    let name = format!("{}|{}|{credit}|{}", place.name(), kind.folder(), words.to_lowercase());
    if let Some((_, known)) = FOUND.lock().unwrap_or_else(PoisonError::into_inner).get(&name).filter(|(when, _)| when.elapsed() < KEPT_FOR) {
        return Ok(known.clone());
    }
    let found = search(place, kind, words, credit, key).await?;
    let mut kept = FOUND.lock().unwrap_or_else(PoisonError::into_inner);
    kept.retain(|_, (when, _)| when.elapsed() < KEPT_FOR);
    if kept.len() >= MOST_KEPT {
        let oldest = kept.iter().min_by_key(|(_, (when, _))| *when).map(|(name, _)| name.clone());
        if let Some(oldest) = oldest {
            kept.remove(&oldest);
        }
    }
    kept.insert(name, (Instant::now(), found.clone()));
    Ok(found)
}

fn good_id(place: Place, id: &str) -> bool {
    match place {
        Place::Openverse => id.len() == 36 && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-'),
        _ => (1..=20).contains(&id.len()) && id.chars().all(|c| c.is_ascii_digit()),
    }
}

impl Engine {
    /// The size of the open video, which stock footage has to fill.
    async fn frame_to_fill(self: &Arc<Self>) -> Result<(u64, u64)> {
        self.with(|s| Ok(s.active_sequence().map_or(USUAL_FRAME, |q| (u64::from(q.settings.width), u64::from(q.settings.height))))).await
    }

    /// Search the free libraries. See [`Library::find`].
    pub async fn find_free(self: &Arc<Self>, kind: Kind, words: &str, only: Option<Place>, credit: bool) -> Result<Value> {
        let frame = self.frame_to_fill().await?;
        self.library.find(kind, words, only, credit, frame).await
    }

    /// Download one work, and note where it is from and what it asks for.
    pub async fn add_free(self: &Arc<Self>, kind: Kind, place: Place, id: &str) -> Result<Value> {
        if !Place::for_kind(kind)?.contains(&place) || !good_id(place, id) {
            return Err(AppError::bad("This is not a work of the free libraries"));
        }
        // a project has to be open before anything is downloaded for it
        self.notes().await?;
        // asked again, so that nobody can slip in another address or licence
        let found = ask(place, request(place, kind, "", Some(id), true, &self.library.key(place))?).await?;
        let found = if place == Place::Pixabay { &found["hits"][0] } else { &found };
        let work = read(place, kind, found, self.frame_to_fill().await?).ok_or_else(|| AppError::bad("This work can't be used: its licence isn't clear, it is too small, or it may have a watermark"))?;
        let mut answer = WEB.get(&work.file).send().await.map_err(offline(place))?;
        if !answer.status().is_success() {
            return Err(AppError::new(axum::http::StatusCode::BAD_GATEWAY, "offline", format!("The site of this work didn't give the file ({}). Open its page, download it there and add it to the materials.", answer.status())));
        }
        let mime = answer.headers().get(CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or_default();
        let ending = ending(kind, mime, &work.file).ok_or_else(|| AppError::bad("The library gives this work in a form that can't be used. Open its page and download it there."))?;
        let size = answer.content_length();
        if size.is_some_and(|s| s > MOST_BYTES) {
            return Err(AppError::bad("This file is larger than 500 MB. Open its page and download it there."));
        }
        self.room_for(size.unwrap_or(MOST_BYTES / 4), "this file")?;
        let title: String = work.title.chars().take(60).collect();
        let to = self.material_path(kind, &format!("{title}.{ending}")).or_else(|_| self.material_path(kind, &format!("Free {}.{ending}", kind.folder())))?;
        let working = self.working(&format!("Downloading from {}", place.name()), false);
        let mut write = async || -> Result<()> {
            let (mut out, mut got) = (tokio::fs::File::create(&to).await?, 0);
            while let Some(part) = answer.chunk().await.map_err(offline(place))? {
                got += part.len() as u64;
                if got > MOST_BYTES {
                    return Err(AppError::bad("This file is larger than 500 MB. Open its page and download it there."));
                }
                out.write_all(&part).await?;
                if let Some(size) = size {
                    working.at(got as f64 / size.max(1) as f64);
                }
            }
            Ok(out.sync_all().await?)
        };
        let added = match write().await {
            Ok(()) => self.add_material(to.clone(), kind).await,
            Err(e) => Err(e),
        };
        let added = match added {
            Ok(added) => added,
            Err(e) => {
                let _ = tokio::fs::remove_file(&to).await;
                return Err(e);
            }
        };
        let item = added["item"].as_u64().ok_or_else(|| AppError::internal("The file could not be added"))?;
        let source = work.source;
        self.change_notes(move |n| Ok(drop(n.sources.insert(item, source)))).await?;
        Ok(added)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song() -> Value {
        json!({"id": "75de4ff8-bced-413e-8643-f9ddf39b6349", "title": "Winter", "creator": "Someone", "license": "by", "license_version": "3.0", "duration": 224_400,
            "url": "https://files.example.com/?track=1", "foreign_landing_url": "https://www.example.com/track/1", "attribution": "\"Winter\" by Someone is licensed under CC BY 3.0."})
    }

    fn empty(name: &str) -> Library {
        let folder = std::env::temp_dir().join(format!("vframes-library-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        Library::open(&folder)
    }

    #[test]
    fn only_works_that_anyone_may_use_and_change_are_shown() {
        let found = openverse(Kind::Music, &song()).unwrap();
        assert_eq!((found.licence.as_str(), found.credit, found.seconds), ("CC BY 3.0", true, Some(224.0)));
        for (name, value) in [("license", "by-nc"), ("license", "by-nd"), ("license", "by-sa"), ("license", ""), ("url", "http://files.example.com/a.mp3"), ("url", "https://192.168.1.1/a.mp3"), ("foreign_landing_url", "javascript:alert(1)")] {
            let mut other = song();
            other[name] = json!(value);
            assert!(openverse(Kind::Music, &other).is_none(), "{name} {value}");
        }
    }

    #[test]
    fn a_picture_is_listed_with_the_size_it_is_given_in() {
        let mut picture = song();
        (picture["url"], picture["width"], picture["height"]) = (json!("https://files.example.com/960w/lake.jpg"), json!(4800), json!(3200));
        let found = openverse(Kind::Image, &picture).unwrap();
        assert_eq!((found.width, found.height), (Some(960), Some(640)));
        let hit = json!({"id": 1, "pageURL": "https://pixabay.com/photos/lake-1/", "tags": "lake, sky", "user": "Someone", "imageWidth": 4000, "imageHeight": 2000,
            "webformatURL": "https://pixabay.com/get/a_640.jpg", "largeImageURL": "https://pixabay.com/get/a_1280.jpg"});
        let found = pixabay(Kind::Image, &hit, USUAL_FRAME).unwrap();
        assert_eq!((found.width, found.height, found.title.as_str()), (Some(1280), Some(640), "lake, sky"));
    }

    #[test]
    fn a_video_is_taken_as_large_as_the_project_and_shown_small() {
        let file = |width: u64, height: u64| json!({"file_type": "video/mp4", "width": width, "height": height, "link": format!("https://videos.pexels.com/{height}.mp4")});
        let mut video = json!({"id": 5, "url": "https://www.pexels.com/video/drone-view-of-a-city-5/", "duration": 12, "image": "https://images.pexels.com/5.jpg", "user": {"name": "Someone"},
            "video_files": [file(3840, 2160), file(640, 360), file(1920, 1080), file(1280, 720)]});
        let found = pexels(Kind::Video, &video, USUAL_FRAME).unwrap();
        assert_eq!((found.height, found.file.as_str(), found.url.as_str()), (Some(1080), "https://videos.pexels.com/1080.mp4", "https://videos.pexels.com/720.mp4"));
        assert_eq!((found.title.as_str(), found.seconds), ("Drone view of a city", Some(12.0)));
        assert!(found.source.origin.contains("Someone on Pexels"));
        // an upright video needs a taller one, so that nothing is made larger
        assert_eq!(pexels(Kind::Video, &video, (1080, 1920)).unwrap().height, Some(2160));
        // the largest there is, when nothing is large enough
        video["video_files"] = json!([file(640, 360), file(1280, 720)]);
        assert_eq!(pexels(Kind::Video, &video, USUAL_FRAME).unwrap().height, Some(720));
        video["video_files"] = json!([]);
        assert!(pexels(Kind::Video, &video, USUAL_FRAME).is_none());
    }

    #[test]
    fn the_credit_line_is_kept_with_the_file() {
        let source = openverse(Kind::Music, &song()).unwrap().source;
        assert!(source.licence.contains("with this credit: \"Winter\" by Someone") && source.origin.contains("https://www.example.com/track/1"));
    }

    #[test]
    fn nothing_inside_this_network_is_asked() {
        for bad in ["http://example.com/", "https://127.0.0.1/", "https://[::1]/", "https://localhost/", "https://printer.local/", "https://example.com:8443/", "file:///etc/passwd"] {
            assert!(!allowed(&Url::parse(bad).unwrap()), "{bad}");
        }
        assert!(allowed(&Url::parse("https://files.example.com/a.mp3").unwrap()));
    }

    #[test]
    fn a_file_is_what_it_says() {
        let url = "https://files.example.com/a.mp4";
        assert_eq!(ending(Kind::Music, "audio/mpeg; charset=x", url), Some("mp3"));
        assert_eq!(ending(Kind::Image, "image/png", url), Some("png"));
        assert_eq!(ending(Kind::Video, "video/mp4", url), Some("mp4"));
        assert_eq!(ending(Kind::Video, "binary/octet-stream", url), Some("mp4"));
        assert!(ending(Kind::Image, "audio/mpeg", url).is_none() && ending(Kind::Music, "text/html", url).is_none() && ending(Kind::Video, "text/html", url).is_none());
    }

    #[test]
    fn small_works_and_works_with_a_watermark_are_left_out() {
        let photo = |alt: &str, width: u64, height: u64| json!({"id": 7, "url": "https://www.pexels.com/photo/lake-7/", "alt": alt, "photographer": "Someone", "width": width, "height": height,
            "src": {"original": "https://images.pexels.com/7.jpeg"}});
        let shown = |w: Value| read(Place::Pexels, Kind::Image, &w, USUAL_FRAME).is_some();
        assert!(shown(photo("A lake", 4000, 3000)));
        assert!(!shown(photo("A lake", 960, 640)) && !shown(photo("A lake with a Watermark", 4000, 3000)) && !shown(photo("shutterstock 123", 4000, 3000)));
        let mut tagged = song();
        assert!(read(Place::Openverse, Kind::Music, &tagged, USUAL_FRAME).is_some());
        tagged["tags"] = json!([{"name": "AudioJungle"}]);
        assert!(read(Place::Openverse, Kind::Music, &tagged, USUAL_FRAME).is_none());
    }

    #[test]
    fn the_libraries_are_asked_in_order() {
        assert_eq!(Place::for_kind(Kind::Image).unwrap(), [Place::Pexels, Place::Pixabay, Place::Openverse]);
        assert_eq!(Place::for_kind(Kind::Video).unwrap(), [Place::Pexels, Place::Pixabay]);
        assert_eq!(Place::for_kind(Kind::Music).unwrap(), [Place::Openverse]);
        assert!(good_id(Place::Pexels, "123") && !good_id(Place::Pexels, "../1") && !good_id(Place::Openverse, "123"));
    }

    #[test]
    fn a_key_goes_only_where_it_belongs() {
        let to = |place, kind| request(place, kind, "city at night", None, false, "secret").unwrap().build().unwrap();
        let pexels = to(Place::Pexels, Kind::Video);
        assert_eq!(pexels.url().as_str(), "https://api.pexels.com/v1/videos/search?query=city+at+night&per_page=20");
        assert!(pexels.headers()[AUTHORIZATION].is_sensitive());
        assert!(to(Place::Pixabay, Kind::Video).url().as_str().starts_with("https://pixabay.com/api/videos/?key=secret&q=city"));
        let openverse = to(Place::Openverse, Kind::Image);
        assert!(openverse.url().as_str().contains("license=cc0%2Cpdm&"), "{}", openverse.url());
        assert!(!openverse.url().as_str().contains("secret") && !openverse.headers().contains_key(AUTHORIZATION));
    }

    #[tokio::test]
    async fn without_keys_a_video_search_says_what_is_missing() {
        let found = empty("keys").find(Kind::Video, "waves", None, false, USUAL_FRAME).await.unwrap();
        assert!(found["works"].as_array().unwrap().is_empty() && found["next"].is_null());
        assert_eq!(found["problems"].as_array().unwrap().len(), 2);
    }

    #[tokio::test]
    async fn odd_wishes_never_reach_a_library() {
        let library = empty("odd");
        assert!(library.find(Kind::Voiceover, "waves", None, false, USUAL_FRAME).await.is_err() && library.find(Kind::Music, " a ", None, false, USUAL_FRAME).await.is_err() && library.find(Kind::Music, &"a".repeat(101), None, false, USUAL_FRAME).await.is_err());
        assert!(library.find(Kind::Music, "waves", Some(Place::Pexels), false, USUAL_FRAME).await.is_err() && library.save_key(Place::Pexels, "two words").await.is_err());
    }
}
