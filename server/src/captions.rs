//! Captions from the words that were spoken, at the times they were spoken.

use filmcraft_engine::Session;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::engine::{self, Edit, EditRequest, TICKS_PER_SECOND};
use crate::error::{AppError, Result};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    /// Whole lines on a caption track: long videos, and SRT files.
    Lines,
    /// Two or three words at a time, with the spoken word in colour: short videos.
    Words,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Request {
    pub style: Style,
    pub color: String,
    pub highlight: String,
    pub words_at_a_time: usize,
    /// Each new group of words pops in.
    pub pop: bool,
    pub version: Option<String>,
}

impl Default for Request {
    fn default() -> Self {
        Self { style: Style::Words, color: "#ffffff".into(), highlight: "#ffd400".into(), words_at_a_time: 3, pop: false, version: None }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Word {
    text: String,
    start: i64,
    end: i64,
}

/// A pause this long starts a new group of words.
const PAUSE: f64 = 0.6;
const MAX_WORDS: usize = 3000;

pub fn create(s: &mut Session, r: &Request) -> Result<Value> {
    for color in [&r.color, &r.highlight] {
        if color.len() != 7 || !color.starts_with('#') || !color[1..].chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(AppError::bad(format!("`{color}` is not a colour like #ffd400")));
        }
    }
    let settings = s.active_sequence().map(|q| (q.settings.width, q.settings.height, q.video_tracks.len()));
    let (w, h, tracks) = settings.ok_or_else(|| AppError::bad("Open a project first"))?;
    let frame = s.sequence_rate().tick_of(1).0.max(1);
    let words = words(s)?;
    if words.is_empty() {
        return Err(AppError::bad("There are no spoken words on the timeline yet. Turn the speech into text first."));
    }
    if words.len() > MAX_WORDS && r.style == Style::Words {
        return Err(AppError::bad("This video has too many words for word-by-word captions. Use whole lines."));
    }
    let edits = match r.style {
        Style::Lines => lines(w, h, r),
        Style::Words => highlighted(&words, w, h, tracks, frame, r),
    };
    engine::apply(s, EditRequest { version: r.version.clone(), label: "Add captions".into(), edits })
}

fn words(s: &mut Session) -> Result<Vec<Word>> {
    let found = s.execute("transcript.inspect", json!({}))?;
    Ok(found["words"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|w| Some(Word { text: w["text"].as_str()?.trim().to_string(), start: w["start"].as_i64()?, end: w["end"].as_i64()? }))
        .filter(|w| !w.text.is_empty() && w.end > w.start)
        .collect())
}

/// Portrait videos keep captions above the buttons and description the apps draw at the bottom.
fn bottom_margin(w: u32, h: u32) -> f64 {
    if h > w { 0.28 } else { 0.08 }
}

fn lines(w: u32, h: u32, r: &Request) -> Vec<Edit> {
    let portrait = h > w;
    vec![
        Edit::new("transcript.createCaptions", json!({"maxChars": if portrait { 24 } else { 42 }, "lines": if portrait { 1 } else { 2 }, "minSeconds": 0.7, "maxSeconds": 6.0, "name": "Captions"})),
        Edit::new("captions.setStyle", json!({
            "track": "$1/track", "fontStyle": "Bold", "size": f64::from(w.min(h)) * if portrait { 0.07 } else { 0.05 },
            "color": r.color, "background": true, "backgroundColor": "#000000b0", "align": "center", "anchor": "bottom", "margin": bottom_margin(w, h),
        })),
    ]
}

/// Up to `size` words together; a pause or the end of a sentence starts a new group.
fn groups(words: &[Word], size: usize) -> Vec<&[Word]> {
    let mut found = Vec::new();
    let mut from = 0;
    for i in 1..=words.len() {
        let ends = i == words.len()
            || i - from >= size
            || (words[i].start - words[i - 1].end) as f64 > PAUSE * TICKS_PER_SECOND
            || words[i - 1].text.ends_with(['.', '?', '!']);
        if ends {
            found.push(&words[from..i]);
            from = i;
        }
    }
    found
}

/// One text clip per spoken word: the whole group is shown and the word being said is coloured.
/// The engine can't colour words over time inside one caption (its issue 4982).
fn highlighted(words: &[Word], w: u32, h: u32, tracks: usize, frame: i64, r: &Request) -> Vec<Edit> {
    let (wide, high) = (f64::from(w), f64::from(h));
    let mut edits = vec![Edit::new("sequence.addTracks", json!({"video": 1, "audio": 0}))];
    let size = r.words_at_a_time.clamp(1, 6);
    // speech doesn't keep to frames, so each word begins and ends on the nearest one, after the word before
    let nearest = |time: i64| (time + frame / 2).div_euclid(frame);
    let mut free = 0;
    for group in groups(words, size) {
        let text = group.iter().map(|word| word.text.as_str()).collect::<Vec<_>>().join(" ");
        let letters = text.chars().count().max(1) as f64;
        // about 0.58 of the text size per letter, kept inside 84% of the width
        let size = (wide * 0.84 / (letters * 0.58)).min(wide.min(high) * 0.105);
        let mut at = 0;
        for (i, word) in group.iter().enumerate() {
            let until = group.get(i + 1).map_or(word.end, |next| next.start);
            let from = nearest(word.start).max(free);
            let frames = nearest(until) - from;
            let (start, seconds) = (from * frame, (frames * frame) as f64 / TICKS_PER_SECOND);
            let length = word.text.chars().count();
            if frames > 0 {
                free = from + frames;
                edits.push(Edit::new("graphics.newText", json!({
                    "text": text, "time": start, "seconds": seconds, "track": tracks, "newClip": true, "size": size, "fontStyle": "Bold",
                    "position": [wide / 2.0, high * (1.0 - bottom_margin(w, h))],
                })));
                let clip = format!("${}/clip", edits.len());
                edits.push(Edit::new("graphics.set", json!({"clip": clip, "layer": 0, "props": {
                    "align": "center", "fill_color": r.color, "stroke": true, "stroke_color": "#000000", "stroke_width": size * 0.09,
                }})));
                if r.pop && i == 0 {
                    // grow from the middle of the words, not from the middle of the picture
                    let middle = json!([wide / 2.0, high * (1.0 - bottom_margin(w, h)) - size * 0.35]);
                    for param in ["anchor", "position"] {
                        edits.push(Edit::new("effects.setParam", json!({"clip": clip, "effect": "motion", "param": param, "value": middle})));
                    }
                    let quick = (seconds / 3.0).min(0.1);
                    for (after, scale) in [(0.0, 72.0), (quick, 108.0), (quick * 2.0, 100.0)] {
                        let time = start + (after * TICKS_PER_SECOND) as i64;
                        edits.push(Edit::new("effects.setParam", json!({"clip": clip, "effect": "motion", "param": "scale", "value": scale, "time": time, "keyframe": true, "interp": "easeOut"})));
                    }
                }
                edits.push(Edit::new("graphics.setCharStyle", json!({"clip": clip, "layer": 0, "start": at, "end": at + length, "style": {"color": r.highlight}})));
            }
            at += length + 1;
        }
    }
    edits
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(text: &str, start: f64, end: f64) -> Word {
        Word { text: text.into(), start: (start * TICKS_PER_SECOND) as i64, end: (end * TICKS_PER_SECOND) as i64 }
    }

    /// At 30 frames a second.
    const FRAME: i64 = 8_467_200_000;

    /// Times as speech recognition really gives them: between frames, touching, and very short.
    #[test]
    fn real_speech_times_fit_every_frame_rate() {
        let spoken = [
            ("Good", 0.28, 0.36), ("morning,", 0.36, 0.9), ("this", 0.9, 1.04), ("is", 1.04, 1.16), ("a", 1.16, 1.18), ("short", 1.18, 1.44),
            ("test", 1.44, 1.74), ("of", 1.74, 1.96), ("the", 1.96, 2.08), ("whole", 2.08, 2.26), ("pipeline.", 2.26, 2.92), ("We", 3.25, 3.32),
            ("cut", 3.32, 3.52), ("it", 3.52, 3.53), ("I", 3.53, 3.54), ("mean", 3.54, 4.14),
        ];
        let words: Vec<Word> = spoken.iter().map(|(text, start, end)| word(text, *start, *end)).collect();
        for fps in [23.976, 24.0, 25.0, 29.97, 30.0, 60.0] {
            for pop in [false, true] {
                let mut s = Session::default();
                s.execute("file.newSequence", json!({"name": "Test", "width": 1080, "height": 1920, "fps": fps, "video": 3})).unwrap();
                let frame = s.sequence_rate().tick_of(1).0;
                let edits = highlighted(&words, 1080, 1920, 3, frame, &Request { pop, ..Request::default() });
                engine::apply(&mut s, EditRequest { version: None, label: "Add captions".into(), edits }).unwrap_or_else(|e| panic!("{fps} fps: {}", e.message));
            }
        }
    }

    #[test]
    fn groups_break_at_pauses_and_sentences() {
        let words = [word("So", 0.0, 0.2), word("listen.", 0.2, 0.6), word("This", 0.7, 0.9), word("is", 2.0, 2.1), word("it", 2.1, 2.2)];
        let sizes: Vec<usize> = groups(&words, 3).iter().map(|g| g.len()).collect();
        assert_eq!(sizes, [2, 1, 2]);
    }

    #[test]
    fn the_spoken_word_is_the_coloured_one() {
        let words = [word("Hi", 0.0, 0.3), word("Zoë", 0.4, 0.8)];
        let edits = highlighted(&words, 1080, 1920, 3, FRAME, &Request::default());
        assert_eq!(edits.len(), 1 + 2 * 3);
        assert_eq!(edits[6].params["start"], 3);
        assert_eq!(edits[6].params["end"], 6);
        assert_eq!(edits[6].params["clip"], "$5/clip");
        // popping moves only the first word of a group
        let popping = highlighted(&words, 1080, 1920, 3, FRAME, &Request { pop: true, ..Request::default() });
        assert_eq!(popping.len(), edits.len() + 5);
        // the first word stays up until the second begins
        assert!((edits[1].params["seconds"].as_f64().unwrap() - 0.4).abs() < 1e-6);
    }
}
