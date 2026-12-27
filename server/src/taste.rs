//! What v-frames knows about the person's taste, for every video. The `pioneer` skill says how to
//! use it. Three things come together here:
//!
//! - what the person said and did, collected by v-frames itself, so nothing depends on an AI
//!   remembering to save it;
//! - the lessons an AI drew from that, each with the words that prove it;
//! - the settings their videos really have, measured and never guessed.
//!
//! It is one file on this computer, `taste.json`. The person can see and remove every lesson.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use filmcraft_engine::Session;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::engine::{TICKS_PER_SECOND, round};
use crate::error::{AppError, Result};
use crate::materials::{self, Kind as Material};
use crate::notes::Notes;

pub const TOPICS: &[&str] = &[
    "story", "opening", "ending", "pace", "cuts", "motion", "text", "captions", "graphics", "colour", "voice", "music", "sound", "format", "words", "working together", "general",
];

const MAX_LESSONS: usize = 60;
const MAX_HEARD: usize = 60;
/// How much of what nobody has learned from yet is shown at once.
const SHOWN: usize = 15;
const SHOWN_LETTERS: usize = 600;
/// Shorter messages, such as "ok" or "b", say nothing about taste.
const SHORTEST: usize = 8;
/// What the buttons under a plan write. The decision itself is noted with the plan.
const BUTTONS: [&str; 2] = ["I approve the plan. Go ahead.", "I don't want this plan. Ask me what to change."];

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// "Always" or "never", in the person's own words.
    Rule,
    /// A value they chose as their normal one: a voice, a font, a colour.
    Setting,
    Like,
    Dislike,
    /// How they think about a video: what it is for, and what makes it good.
    Thinking,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Videos {
    #[default]
    Every,
    Vertical,
    Wide,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct Proof {
    said: String,
    project: String,
    /// The message or action that v-frames found it in. Without one, nobody can say it is true.
    from: Option<u64>,
    /// They said it in their own words.
    spoken: bool,
    when: u64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct Lesson {
    id: u64,
    kind: Kind,
    topic: String,
    text: String,
    #[serde(default)]
    videos: Videos,
    #[serde(default)]
    proof: Vec<Proof>,
    /// The person said themselves that this is right.
    #[serde(default)]
    confirmed: bool,
}

impl Lesson {
    /// Sure enough to follow without asking. Everything else is a good guess that can be wrong.
    fn sure(&self) -> bool {
        let clear = matches!(self.kind, Kind::Rule | Kind::Setting) && self.proof.iter().any(|p| p.spoken);
        // two quotes from one message are still one time
        self.confirmed || clear || self.proof.iter().filter_map(|p| p.from).collect::<BTreeSet<_>>().len() >= 2
    }

    fn short(&self) -> Value {
        json!({"id": self.id, "kind": self.kind, "topic": self.topic, "text": self.text, "videos": self.videos, "sure": self.sure()})
    }
}

/// Something the person said or did, that lessons can be drawn from.
#[derive(Clone, Debug, Deserialize, Serialize)]
struct Heard {
    id: u64,
    project: String,
    /// They said it. Otherwise they did it.
    said: bool,
    text: String,
    when: u64,
    studied: bool,
    #[serde(skip)]
    shown: bool,
}

/// Setting to values, such as `font` to `Inter SemiBold`.
pub type Settings = BTreeMap<String, Vec<String>>;

#[derive(Default, Deserialize, Serialize)]
#[serde(default)]
struct Taste {
    lessons: Vec<Lesson>,
    heard: Vec<Heard>,
    /// What the person took out, so that no AI learns it again.
    removed: Vec<String>,
    /// The settings of each project's video.
    videos: BTreeMap<String, Settings>,
    last_id: u64,
}

/// One lesson, as an AI sends it.
#[derive(Debug, Deserialize)]
pub struct Learned {
    /// A lesson that this repeats, sharpens or turns around.
    id: Option<u64>,
    kind: Option<Kind>,
    topic: Option<String>,
    text: Option<String>,
    videos: Option<Videos>,
    /// The person's own words, or what they did: one for each time.
    #[serde(default)]
    said: Vec<String>,
    /// They changed their mind, so the old proof counts no longer.
    #[serde(default)]
    turned: bool,
}

/// What the person changes in the list themselves.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Change {
    Add(String),
    Confirm(u64),
    Remove(u64),
}

pub struct Memory {
    file: PathBuf,
    taste: Mutex<Taste>,
}

impl Memory {
    pub fn open(data: &Path) -> Self {
        let file = data.join("taste.json");
        let taste = match std::fs::read(&file) {
            Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|e| {
                // keep what is there: it may only need a small repair by hand
                let kept = data.join(format!("taste.broken-{}.json", now()));
                eprintln!("Your taste could not be read ({e}). It is kept as {}", kept.display());
                let _ = std::fs::rename(&file, kept);
                Taste::default()
            }),
            Err(_) => before(data),
        };
        Self { file, taste: Mutex::new(taste) }
    }

    fn taste(&self) -> MutexGuard<'_, Taste> {
        self.taste.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn save(&self, taste: &Taste) -> Result<()> {
        crate::files::save(&self.file, taste)
    }

    fn keep(&self, taste: &Taste) {
        if let Err(e) = self.save(taste) {
            eprintln!("Your taste could not be saved: {}", e.message);
        }
    }

    pub fn person_said(&self, project: &str, words: &str) {
        self.hear(project, true, words);
    }

    pub fn person_did(&self, project: &str, what: &str) {
        self.hear(project, false, what);
    }

    fn hear(&self, project: &str, said: bool, text: &str) {
        let text = text.trim();
        let mut taste = self.taste();
        if !tells(text) || taste.heard.iter().any(|h| !h.studied && h.project == project && h.text == text) {
            return;
        }
        if taste.heard.len() >= MAX_HEARD {
            // what was studied can go first
            let oldest = taste.heard.iter().position(|h| h.studied).unwrap_or(0);
            taste.heard.remove(oldest);
        }
        taste.last_id += 1;
        let id = taste.last_id;
        taste.heard.push(Heard { id, project: project.into(), said, text: text.into(), when: now(), studied: false, shown: false });
        self.keep(&taste);
    }

    /// The settings a project's video has now. An export stays known after later edits.
    pub fn video_has(&self, project: &str, mut settings: Settings) {
        let mut taste = self.taste();
        let old = taste.videos.get(project);
        if let Some(export) = old.and_then(|o| o.get(EXPORT)).filter(|_| !settings.contains_key(EXPORT)) {
            settings.insert(EXPORT.into(), export.clone());
        }
        if settings.is_empty() || old == Some(&settings) {
            return;
        }
        taste.videos.insert(project.into(), settings);
        self.keep(&taste);
    }

    /// Keep what is known about a project when it gets another name.
    pub fn renamed(&self, old: &str, new: &str) {
        let mut taste = self.taste();
        if let Some(settings) = taste.videos.remove(old) {
            taste.videos.insert(new.into(), settings);
        }
        let Taste { heard, lessons, .. } = &mut *taste;
        let places = heard.iter_mut().map(|h| &mut h.project).chain(lessons.iter_mut().flat_map(|l| l.proof.iter_mut().map(|p| &mut p.project)));
        for project in places.filter(|p| *p == old) {
            *project = new.into();
        }
        self.keep(&taste);
    }

    pub fn exported(&self, project: &str, how: String) {
        let mut taste = self.taste();
        taste.videos.entry(project.into()).or_default().insert(EXPORT.into(), vec![how]);
        self.keep(&taste);
    }

    /// Take in what an AI learned. Returns the lessons that are new or say something else now.
    pub fn learn(&self, project: &str, lessons: Vec<Learned>) -> Result<Value> {
        if lessons.len() > 12 {
            return Err(AppError::bad("Send at most 12 lessons. The ones that matter for the next video come first."));
        }
        let mut taste = self.taste();
        // work on a copy, so that one bad lesson leaves nothing half done
        let mut list = taste.lessons.clone();
        let mut last_id = taste.last_id;
        let (mut news, mut guesses) = (Vec::new(), 0);
        for new in lessons {
            let proof: Vec<Proof> = new.said.iter().filter(|s| !s.trim().is_empty()).map(|s| taste.prove(s, project)).collect();
            let spoken = proof.iter().any(|p| p.spoken);
            guesses += usize::from(proof.iter().all(|p| p.from.is_none()));
            if let Some(topic) = new.topic.as_deref().filter(|t| !TOPICS.contains(t)) {
                return Err(AppError::bad(format!("There is no topic {topic:?}. Use one of: {}", TOPICS.join(", "))));
            }
            let text = new.text.as_deref().map(one_line).transpose()?;
            let same = new.id.or_else(|| list.iter().find(|l| text.as_ref().is_some_and(|t| plain(t) == plain(&l.text))).map(|l| l.id));
            let Some(id) = same else {
                let (Some(kind), Some(topic), Some(text)) = (new.kind, new.topic, text) else {
                    return Err(AppError::bad("A new lesson needs a kind, a topic and a text"));
                };
                if taste.removed.iter().any(|r| plain(r) == plain(&text)) {
                    return Err(AppError::bad(format!("The person removed this lesson, so leave it out: {text}")));
                }
                if list.len() >= MAX_LESSONS {
                    return Err(AppError::bad(format!("There are {MAX_LESSONS} lessons already. Sharpen one of them by its id instead.")));
                }
                last_id += 1;
                let lesson = Lesson { id: last_id, kind, topic, text, videos: new.videos.unwrap_or_default(), proof, confirmed: false };
                news.push(lesson.short());
                list.push(lesson);
                continue;
            };
            let lesson = list.iter_mut().find(|l| l.id == id).ok_or_else(|| AppError::not_found(format!("There is no lesson {id}")))?;
            let differs = new.turned || text.as_ref().is_some_and(|t| *t != lesson.text);
            if differs && lesson.sure() && !spoken {
                return Err(AppError::bad(format!("The person is sure about lesson {id}. Changing it needs their exact words in `said`.")));
            }
            if new.turned {
                lesson.proof.clear();
                lesson.confirmed = false;
            }
            for new in proof {
                if !lesson.proof.iter().any(|p| plain(&p.said) == plain(&new.said) && (p.from == new.from || new.from.is_none())) {
                    lesson.proof.push(new);
                }
            }
            lesson.kind = new.kind.unwrap_or(lesson.kind);
            lesson.videos = new.videos.unwrap_or(lesson.videos);
            lesson.topic = new.topic.unwrap_or_else(|| lesson.topic.clone());
            lesson.text = text.unwrap_or_else(|| lesson.text.clone());
            if differs {
                news.push(lesson.short());
            }
        }
        taste.lessons = list;
        taste.last_id = last_id;
        for heard in taste.heard.iter_mut().filter(|h| h.shown) {
            heard.studied = true;
        }
        self.save(&taste)?;
        let note = if guesses == 0 { "Saved for every video from now on" } else { "Saved. Where `said` wasn't found in the person's own words, the lesson is only a guess until they say it again." };
        Ok(json!({"lessons": news, "note": note}))
    }

    /// What the person changes by hand always counts.
    pub fn change(&self, change: Change) -> Result<()> {
        let mut taste = self.taste();
        let missing = || AppError::not_found("This is not in the list any more");
        match change {
            Change::Add(text) => {
                let text = one_line(&text)?;
                if let Some(lesson) = taste.lessons.iter_mut().find(|l| plain(&l.text) == plain(&text)) {
                    lesson.confirmed = true;
                } else if taste.lessons.len() >= MAX_LESSONS {
                    return Err(AppError::bad(format!("The list is full at {MAX_LESSONS}. Remove something first.")));
                } else {
                    taste.last_id += 1;
                    taste.removed.retain(|r| plain(r) != plain(&text));
                    let id = taste.last_id;
                    taste.lessons.push(Lesson { id, kind: Kind::Rule, topic: "general".into(), text, videos: Videos::Every, proof: Vec::new(), confirmed: true });
                }
            }
            Change::Confirm(id) => taste.lessons.iter_mut().find(|l| l.id == id).ok_or_else(missing)?.confirmed = true,
            Change::Remove(id) => {
                let at = taste.lessons.iter().position(|l| l.id == id).ok_or_else(missing)?;
                let gone = taste.lessons.remove(at);
                taste.removed.push(gone.text);
                let extra = taste.removed.len().saturating_sub(20);
                taste.removed.drain(..extra);
            }
        }
        self.save(&taste)
    }

    /// What an AI needs for this video, short enough to read with every message.
    pub fn for_video(&self, tall: bool) -> Value {
        let mut taste = self.taste();
        let fits = |v: Videos| v == Videos::Every || (v == Videos::Vertical) == tall;
        let mut lessons: Vec<&Lesson> = taste.lessons.iter().filter(|l| fits(l.videos)).collect();
        lessons.sort_by_key(|l| !l.sure());
        let lessons: Vec<Value> = lessons.into_iter().map(Lesson::short).collect();
        let used: Vec<String> = taste.most_used().iter().map(|u| format!("{}: {} ({} of {} videos)", u.setting, u.value, u.videos, u.of)).collect();
        let removed = taste.removed.clone();
        let mut waiting = Vec::new();
        for heard in taste.heard.iter_mut().filter(|h| !h.studied).take(SHOWN) {
            heard.shown = true;
            waiting.push(json!({"project": heard.project, "person": if heard.said { "said" } else { "did" }, "text": heard.text.chars().take(SHOWN_LETTERS).collect::<String>()}));
        }
        let next = if waiting.is_empty() { "Follow the lessons as the skill `pioneer` says." } else { "Nobody has learned from `notStudied` yet. Follow the skill `pioneer`: save what it shows with learn_taste before you finish, or send an empty list if it shows no taste." };
        json!({"lessons": lessons, "mostUsed": used, "removedByPerson": removed, "notStudied": waiting, "next": next})
    }

    /// Everything, for the person.
    pub fn all(&self) -> Value {
        let taste = self.taste();
        let lessons: Vec<Value> = taste
            .lessons
            .iter()
            .rev()
            .map(|l| {
                let mut shown = l.short();
                shown["proof"] = l.proof.iter().map(|p| json!({"said": p.said, "project": p.project, "real": p.from.is_some()})).collect();
                shown
            })
            .collect();
        json!({"lessons": lessons, "mostUsed": taste.most_used(), "waiting": taste.heard.iter().filter(|h| !h.studied).count()})
    }
}

const EXPORT: &str = "export";

#[derive(Debug, Serialize)]
struct Use {
    setting: String,
    value: String,
    videos: usize,
    /// How many videos have this setting at all.
    of: usize,
}

impl Taste {
    /// Look for a quote in what the person really said or did.
    fn prove(&self, quote: &str, project: &str) -> Proof {
        let words = plain(quote);
        let found = self.heard.iter().rev().filter(|_| words.len() >= SHORTEST).find(|h| {
            let all = plain(&h.text);
            // the rest of an action, a plan or the name of an edit, was written by an AI
            if h.said { format!(" {all} ").contains(&format!(" {words} ")) } else { all.starts_with(&words) }
        });
        Proof {
            said: quote.trim().chars().take(300).collect(),
            project: found.map_or(project, |h| &h.project).into(),
            from: found.map(|h| h.id),
            spoken: found.is_some_and(|h| h.said),
            when: found.map_or_else(now, |h| h.when),
        }
    }

    /// The most used value of each setting, and up to four effects and transitions.
    fn most_used(&self) -> Vec<Use> {
        let mut counts: BTreeMap<&str, (usize, BTreeMap<&str, usize>)> = BTreeMap::new();
        for (setting, values) in self.videos.values().flatten() {
            let (of, seen) = counts.entry(setting).or_default();
            *of += 1;
            for value in values {
                *seen.entry(value).or_default() += 1;
            }
        }
        let mut found = Vec::new();
        for (setting, (of, seen)) in counts {
            let mut seen: Vec<(&str, usize)> = seen.into_iter().collect();
            seen.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
            let most = if ["effects", "transitions"].contains(&setting) { 4 } else { 1 };
            found.extend(seen.into_iter().take(most).map(|(value, videos)| Use { setting: setting.into(), value: value.into(), videos, of }));
        }
        found
    }
}

/// The first start: take over the style rules and the chats from before there was a taste.
fn before(data: &Path) -> Taste {
    let mut taste = Taste::default();
    let rules = std::fs::read_to_string(data.join("style.md")).unwrap_or_default();
    for rule in rules.lines().filter_map(|l| one_line(l.trim_start_matches(['-', '*', ' '])).ok()).take(MAX_LESSONS / 2) {
        taste.last_id += 1;
        taste.lessons.push(Lesson { id: taste.last_id, kind: Kind::Rule, topic: "general".into(), text: rule, videos: Videos::Every, proof: Vec::new(), confirmed: true });
    }
    let mut chats: Vec<PathBuf> = std::fs::read_dir(data.join("agent")).into_iter().flatten().filter_map(|f| Some(f.ok()?.path())).filter(|p| p.extension().is_some_and(|e| e == "json")).collect();
    chats.sort();
    for chat in chats {
        let saved: Value = std::fs::read(&chat).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let project = chat.file_stem().unwrap_or_default().to_string_lossy().to_string();
        let words = saved["messages"].as_array().into_iter().flatten().filter(|m| m["from"] == "you").filter_map(|m| m["text"].as_str());
        for text in words.filter(|t| tells(t.trim())) {
            taste.last_id += 1;
            taste.heard.push(Heard { id: taste.last_id, project: project.clone(), said: true, text: text.trim().into(), when: now(), studied: false, shown: false });
        }
    }
    let extra = taste.heard.len().saturating_sub(MAX_HEARD);
    taste.heard.drain(..extra);
    taste
}

/// The settings a video really has. An empty video has none.
pub fn measure(s: &mut Session, notes: &Notes) -> Result<Settings> {
    let sequence = s.execute("sequence.inspect", json!({}))?;
    let seconds = sequence["duration"].as_f64().unwrap_or(0.0) / TICKS_PER_SECOND;
    let mut found = Settings::new();
    if seconds <= 0.0 {
        return Ok(found);
    }
    let mut add = |setting: &str, values: Vec<String>| {
        if !values.is_empty() {
            found.insert(setting.into(), values);
        }
    };
    let set = &sequence["settings"];
    let (w, h) = (set["width"].as_u64().unwrap_or(0), set["height"].as_u64().unwrap_or(0));
    add("shape", vec![format!("{} {w} x {h}", if h > w { "vertical" } else if w > h { "wide" } else { "square" })]);
    let rate = set["frame_rate"]["num"].as_f64().unwrap_or(0.0) / set["frame_rate"]["den"].as_f64().unwrap_or(1.0).max(1.0);
    add("frame rate", vec![format!("{} fps", round(rate))]);
    let length = [(15.5, "up to 15 s"), (30.5, "16 to 30 s"), (60.5, "31 to 60 s"), (180.5, "1 to 3 minutes")].into_iter().find(|(most, _)| seconds <= *most).map_or("over 3 minutes", |(_, name)| name);
    add("length", vec![length.into()]);

    let clips = |kind: &str| -> Vec<Value> { sequence[kind].as_array().into_iter().flatten().flat_map(|t| t["items"].as_array().cloned().unwrap_or_default()).filter(|c| c["enabled"] != false).collect() };
    let (pictures, sounds) = (clips("video"), clips("audio"));
    let (mut fonts, mut colours, mut effects, mut texts) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new(), 0);
    for effect in pictures.iter().chain(&sounds).flat_map(|c| c["effects"].as_array().into_iter().flatten()) {
        let name = effect["effect"].as_str().unwrap_or_default();
        let value = |param: &str| effect["params"][param]["value"].as_str().unwrap_or_default();
        if name == "graphic_text" {
            texts += 1;
            let font = [quoted(value("font")), quoted(value("font_style"))].into_iter().flatten().collect::<Vec<_>>().join(" ");
            if !font.is_empty() {
                *fonts.entry(font).or_insert(0) += 1;
            }
            if let Some(colour) = hex(value("fill_color")) {
                *colours.entry(colour).or_insert(0) += 1;
            }
        } else if !["motion", "opacity", "volume", "channel_volume", "panner", "time_remap", "graphic_shape", "controller", "follows_controller", ""].contains(&name) {
            *effects.entry(name.replace('_', " ")).or_insert(0) += 1;
        }
    }
    add("font", top(fonts, 1));
    add("text colour", top(colours, 1));
    add("effects", top(effects, 8));
    let mut transitions = BTreeMap::new();
    for t in ["video", "audio"].iter().flat_map(|k| sequence[*k].as_array().into_iter().flatten()).flat_map(|t| t["transitions"].as_array().into_iter().flatten()) {
        *transitions.entry(t["effect"].as_str().unwrap_or_default().replace('_', " ")).or_insert(0) += 1;
    }
    add("transitions", top(transitions, 8));

    let used: Vec<u64> = sounds.iter().filter_map(|c| c["item"].as_u64()).collect();
    let mut voices = BTreeMap::new();
    for item in &used {
        if let Some(voice) = notes.sources.get(item).and_then(|s| Some(s.origin.split_once(" TTS, voice ").or_else(|| s.origin.split_once("Mithi v2, voice "))?.1)) {
            *voices.entry(voice.to_string()).or_insert(0) += 1;
        }
    }
    add("voice", top(voices, 1));
    let music = materials::items_of(s, Material::Music);
    add("music", vec![if used.iter().any(|item| music.contains(item)) { "with music" } else { "without music" }.into()]);
    let words = s.execute("transcript.inspect", json!({})).ok().and_then(|t| t["words"].as_array().map(Vec::len)).unwrap_or(0);
    if words > 5 {
        let track = s.active_sequence().is_some_and(|q| q.caption_tracks.iter().any(|t| !t.captions.is_empty()));
        add("captions", vec![if track { "a caption track" } else if texts >= words / 6 { "words in the picture" } else { "no captions" }.into()]);
    }
    Ok(found)
}

fn top(counts: BTreeMap<String, usize>, most: usize) -> Vec<String> {
    let mut all: Vec<(String, usize)> = counts.into_iter().collect();
    all.sort_by(|a, b| b.1.cmp(&a.1));
    all.into_iter().take(most).map(|(name, _)| name).collect()
}

/// The engine shows a text as `Text("Inter")`.
fn quoted(shown: &str) -> Option<String> {
    shown.strip_prefix("Text(\"")?.strip_suffix("\")").filter(|t| !t.is_empty()).map(String::from)
}

/// The engine shows a colour as `Color([1.0, 0.83, 0.0, 1.0])`.
fn hex(shown: &str) -> Option<String> {
    let parts: Vec<f64> = shown.strip_prefix("Color([")?.strip_suffix("])")?.split(", ").filter_map(|p| p.parse().ok()).collect();
    let [r, g, b, _] = parts[..] else { return None };
    let part = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    Some(format!("#{:02x}{:02x}{:02x}", part(r), part(g), part(b)))
}

/// Whether a message can say anything about taste.
fn tells(text: &str) -> bool {
    text.chars().count() >= SHORTEST && !BUTTONS.contains(&text)
}

fn one_line(text: &str) -> Result<String> {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() || text.chars().count() > 300 {
        return Err(AppError::bad("Write 1 to 300 characters"));
    }
    Ok(text)
}

/// Only the words, to compare what was said without its commas and capitals.
fn plain(text: &str) -> String {
    text.to_lowercase().replace(['\'', '’'], "").split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("vframes-taste-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("agent")).unwrap();
        dir
    }

    fn lesson(value: Value) -> Vec<Learned> {
        vec![serde_json::from_value(value).unwrap()]
    }

    #[test]
    fn a_lesson_grows_from_a_guess_to_something_sure() {
        let dir = folder("grows");
        let memory = Memory::open(&dir);
        memory.person_said("Reel", "I don't want that zoom, it feels shaky and loud!");
        memory.person_said("Reel", "ok");
        let seen = memory.for_video(true);
        assert_eq!(seen["notStudied"].as_array().unwrap().len(), 1, "short answers are left out");
        let zoom = json!({"kind": "dislike", "topic": "motion", "text": "Shaky, loud zooms", "said": ["i dont want that zoom, it feels shaky", "shaky and loud"]});
        assert_eq!(memory.learn("Reel", lesson(zoom.clone())).unwrap()["lessons"][0]["sure"], false);
        assert!(memory.for_video(true)["notStudied"].as_array().unwrap().is_empty());
        // the same words are no new proof
        assert!(memory.learn("Reel", lesson(zoom)).unwrap()["lessons"].as_array().unwrap().is_empty());
        assert_eq!(memory.all()["lessons"][0]["sure"], false);
        memory.person_did("Next", "took back your edit: Zoom on the logo");
        memory.learn("Next", lesson(json!({"id": 2, "said": ["took back your edit: Zoom on the logo"]}))).unwrap();
        assert_eq!(memory.all()["lessons"][0]["sure"], true);
        // it is still there after a restart
        let again = Memory::open(&dir);
        assert_eq!(again.for_video(false)["lessons"][0]["text"], "Shaky, loud zooms");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn invented_words_never_make_a_rule_sure() {
        let dir = folder("invented");
        let memory = Memory::open(&dir);
        let rule = |said: &str| lesson(json!({"kind": "rule", "topic": "colour", "text": "Everything is pink", "said": [said]}));
        assert_eq!(memory.learn("Reel", rule("always make it pink")).unwrap()["lessons"][0]["sure"], false);
        memory.person_said("Reel", "Please always make it pink from now on");
        memory.learn("Reel", rule("always make it pink from now on")).unwrap();
        assert_eq!(memory.all()["lessons"][0]["sure"], true);
        let id = memory.all()["lessons"][0]["id"].clone();
        // now only the person's own words can change it
        assert!(memory.learn("Reel", lesson(json!({"id": id, "text": "Everything is green", "said": ["green is nicer"]}))).is_err());
        memory.person_said("Reel", "No more pink. I want green now.");
        let turned = memory.learn("Reel", lesson(json!({"id": id, "text": "Everything is green", "said": ["I want green now"], "turned": true}))).unwrap();
        assert_eq!(turned["lessons"][0]["text"], "Everything is green");
        assert_eq!(memory.all()["lessons"][0]["proof"].as_array().unwrap().len(), 1);
        assert!(memory.learn("Reel", lesson(json!({"kind": "like", "topic": "nonsense", "text": "x"}))).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn an_ai_cannot_quote_its_own_plan() {
        let dir = folder("plan");
        let memory = Memory::open(&dir);
        memory.person_did("Reel", "approved your plan: Everything is pink and loud");
        let pink = |said: &str| lesson(json!({"kind": "rule", "topic": "colour", "text": "Everything is pink", "said": [said]}));
        memory.learn("Reel", pink("everything is pink and loud")).unwrap();
        assert_eq!(memory.all()["lessons"][0]["proof"][0]["real"], false);
        memory.learn("Reel", pink("approved your plan")).unwrap();
        assert_eq!(memory.all()["lessons"][0]["sure"], false, "approving a plan is not saying always");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_person_has_the_last_word() {
        let dir = folder("person");
        let memory = Memory::open(&dir);
        memory.learn("Reel", lesson(json!({"kind": "like", "topic": "pace", "text": "Very fast cuts"}))).unwrap();
        memory.change(Change::Remove(1)).unwrap();
        assert!(memory.change(Change::Remove(1)).is_err());
        assert!(memory.learn("Reel", lesson(json!({"kind": "like", "topic": "pace", "text": "very fast cuts."}))).is_err(), "a removed lesson came back");
        memory.change(Change::Add("  Very fast   cuts ".into())).unwrap();
        assert_eq!(memory.all()["lessons"][0]["text"], "Very fast cuts");
        assert_eq!(memory.all()["lessons"][0]["sure"], true);
        assert!(memory.change(Change::Add(" ".into())).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn lessons_for_one_shape_stay_with_it() {
        let dir = folder("shape");
        let memory = Memory::open(&dir);
        memory.learn("Reel", lesson(json!({"kind": "like", "topic": "captions", "text": "Three words at a time", "videos": "vertical"}))).unwrap();
        assert_eq!(memory.for_video(true)["lessons"].as_array().unwrap().len(), 1);
        assert!(memory.for_video(false)["lessons"].as_array().unwrap().is_empty());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_most_used_settings_are_counted_by_video() {
        let dir = folder("used");
        let memory = Memory::open(&dir);
        let video = |font: &str| Settings::from([("font".into(), vec![font.into()]), ("effects".into(), vec!["noise".into(), "vignette".into()])]);
        memory.video_has("One", video("Inter Bold"));
        memory.exported("One", "H.264".into());
        memory.video_has("One", video("Inter Bold"));
        memory.video_has("Two", video("Inter Bold"));
        memory.video_has("Three", video("Lora"));
        let used = memory.for_video(true)["mostUsed"].to_string();
        assert!(used.contains("font: Inter Bold (2 of 3 videos)"), "{used}");
        assert!(used.contains("effects: vignette (3 of 3 videos)"), "{used}");
        assert!(used.contains("export: H.264 (1 of 1 videos)"), "{used}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn old_rules_and_chats_are_taken_over_and_a_broken_file_is_kept() {
        let dir = folder("before");
        std::fs::write(dir.join("style.md"), "- Always the same voice\n- No long dashes\n").unwrap();
        let chat = json!({"messages": [{"from": "you", "text": "The ending is not clear"}, {"from": "assistant", "text": "I will change the ending"}, {"from": "you", "text": "c"}]});
        std::fs::write(dir.join("agent/Reel.json"), chat.to_string()).unwrap();
        std::fs::write(dir.join("agent/tools.config"), "{}").unwrap();
        let memory = Memory::open(&dir);
        let seen = memory.for_video(true);
        assert_eq!(seen["lessons"].as_array().unwrap().len(), 2);
        assert_eq!(seen["lessons"][1]["text"], "No long dashes");
        assert_eq!(seen["notStudied"], json!([{"project": "Reel", "person": "said", "text": "The ending is not clear"}]));
        std::fs::write(dir.join("taste.json"), "{ broken").unwrap();
        assert!(Memory::open(&dir).all()["lessons"].as_array().unwrap().len() <= 2);
        assert!(std::fs::read_dir(&dir).unwrap().any(|f| f.unwrap().file_name().to_string_lossy().starts_with("taste.broken-")));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn engine_values_become_readable() {
        assert_eq!(quoted("Text(\"Inter\")").as_deref(), Some("Inter"));
        assert_eq!(quoted("Text(\"\")"), None);
        assert_eq!(hex("Color([1.0, 0.8313726, 0.0, 1.0])").as_deref(), Some("#ffd400"));
        assert_eq!(hex("Choice(0)"), None);
    }
}
