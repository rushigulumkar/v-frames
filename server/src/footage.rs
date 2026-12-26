//! Finding a moment in the footage: in the notes about what each shot shows, in the spoken words
//! and in the file names.

use std::sync::Arc;

use filmcraft_engine::project::ItemId;
use serde_json::{Value, json};

use crate::engine::{Engine, TICKS_PER_SECOND, round};
use crate::error::{AppError, Result};
use crate::materials::{self, Kind};

const MOST: usize = 40;
/// Seconds of silence, or a number of words, that end a sentence without a full stop.
const PAUSE: f64 = 1.0;
const LONGEST_SENTENCE: usize = 40;

impl Engine {
    pub async fn find_footage(self: &Arc<Self>, wanted: String) -> Result<Value> {
        let words = words_of(&wanted);
        if words.is_empty() {
            return Err(AppError::bad("Write a word to look for"));
        }
        let notes = self.notes().await?;
        self.with(move |s| {
            // the whole phrase first, and its longer words only if nobody says it like that
            let mut said = spoken(s, &wanted)?;
            if said.is_empty() {
                for word in words.iter().filter(|w| w.chars().count() > 3) {
                    said.append(&mut spoken(s, word)?);
                }
            }
            let kinds: Vec<(u64, Kind)> = Kind::ALL.into_iter().flat_map(|k| materials::items_of(s, k).into_iter().map(move |id| (id, k))).collect();
            let name = |item: u64| s.project.item(filmcraft_engine::project::ItemId(item)).map(|i| i.name.clone()).unwrap_or_default();
            let kind = |item: u64| kinds.iter().find(|(id, _)| *id == item).map(|(_, k)| *k);
            let mut found: Vec<(f64, Value)> = Vec::new();
            for note in &notes.findings {
                let Some((item, of)) = note.item.and_then(|item| Some((item, kind(item)?))) else { continue };
                let text = note.size.map_or_else(|| note.text.clone(), |size| format!("{}: {}", size.name(), note.text));
                let best = if note.text.starts_with("BEST") { 0.5 } else { 0.0 };
                if let Some(score) = score(&words, &text) {
                    found.push((score + best, json!({"item": item, "kind": of, "name": name(item), "second": note.second, "text": text, "in": "seen"})));
                }
            }
            for (item, of) in &kinds {
                if let Some(score) = score(&words, &name(*item)) {
                    found.push((score - 0.25, json!({"item": item, "kind": of, "name": name(*item), "second": null, "text": null, "in": "name"})));
                }
            }
            for hit in said {
                let Some((item, of)) = hit["item"].as_u64().and_then(|item| Some((item, kind(item)?))) else { continue };
                let text = hit["context"].as_str().or(hit["text"].as_str()).unwrap_or_default();
                let value = score(&words, text).unwrap_or(0.0);
                found.push((value, json!({"item": item, "kind": of, "name": name(item), "second": hit["start"].as_i64().map(|t| round(t as f64 / TICKS_PER_SECOND)), "text": text, "in": "spoken"})));
            }
            found.sort_by(|a, b| b.0.total_cmp(&a.0));
            let mut moments: Vec<Value> = Vec::new();
            for (_, moment) in found {
                if moments.len() < MOST && !moments.iter().any(|m| m["item"] == moment["item"] && m["second"] == moment["second"]) {
                    moments.push(moment);
                }
            }
            let unseen: Vec<String> = kinds.iter().filter(|(id, k)| matches!(k, Kind::Video | Kind::Image) && !notes.findings.iter().any(|n| n.item == Some(*id))).map(|(id, _)| name(*id)).collect();
            Ok(json!({"moments": moments, "notLookedAtYet": unseen}))
        })
        .await
    }
}

fn spoken(s: &mut filmcraft_engine::Session, words: &str) -> Result<Vec<Value>> {
    let found = s.execute("transcript.search", json!({"scope": "project", "query": words, "limit": MOST}))?;
    Ok(found["matches"].as_array().cloned().unwrap_or_default())
}

/// What is said in a material, on the timeline or not, in seconds of the file itself: whole
/// sentences, or every word between two moments.
pub fn said_in(s: &filmcraft_engine::Session, item: u64, between: Option<(f64, f64)>) -> Result<Value> {
    let none = || AppError::bad(format!("Nobody has written down the words of material {item} yet: use speech_to_text"));
    let (media, _, _) = s.project.resolve_media(ItemId(item)).ok_or_else(|| AppError::bad(format!("There is no material {item}")))?;
    let words = &s.project.transcripts.get(&media).ok_or_else(none)?.words;
    let second = |t: i64| t as f64 / TICKS_PER_SECOND;
    if let Some((from, to)) = between {
        let inside = words.iter().filter(|w| second(w.end.0) >= from && second(w.start.0) <= to);
        let words: Vec<Value> = inside.map(|w| json!([w.text, round(second(w.start.0)), round(second(w.end.0))])).collect();
        return Ok(json!({"item": item, "eachWordIs": ["word", "start second in the file", "end second in the file"], "words": words}));
    }
    let mut sentences: Vec<Value> = Vec::new();
    let mut from = 0;
    for (i, word) in words.iter().enumerate() {
        let pause = words.get(i + 1).is_none_or(|next| second(next.start.0 - word.end.0) > PAUSE);
        if pause || word.text.ends_with(['.', '?', '!', '।']) || i + 1 - from >= LONGEST_SENTENCE {
            let text: Vec<&str> = words[from..=i].iter().map(|w| w.text.trim()).collect();
            sentences.push(json!([round(second(words[from].start.0)), round(second(word.end.0)), text.join(" ")]));
            from = i + 1;
        }
    }
    Ok(json!({"item": item, "eachSentenceIs": ["start second in the file", "end second in the file", "words"], "sentences": sentences}))
}

fn words_of(text: &str) -> Vec<String> {
    text.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect()
}

/// The share of the words that are in the text. `fold` also finds `folds` and `folding`.
fn score(wanted: &[String], text: &str) -> Option<f64> {
    let there = words_of(text);
    let hits = wanted.iter().filter(|w| there.iter().any(|t| t == *w || (w.chars().count() > 2 && t.starts_with(w.as_str())))).count();
    (hits > 0).then(|| hits as f64 / wanted.len() as f64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::NewProject;
    use crate::notes::{Finding, Size};

    #[test]
    fn more_words_found_is_better() {
        let wanted = words_of("Hands fold");
        assert_eq!(score(&wanted, "Close-up, hands folding dough"), Some(1.0));
        assert_eq!(score(&wanted, "Hands on a table"), Some(0.5));
        assert_eq!(score(&wanted, "A street"), None);
        assert_eq!(score(&words_of("a"), "An apple"), None);
    }

    #[tokio::test]
    async fn a_moment_is_found_by_what_is_seen_and_said() {
        let data = std::env::temp_dir().join(format!("vframes-footage-{}", std::process::id()));
        let engine = Engine::open(&data).unwrap();
        engine.new_project(NewProject { name: "Reel".into(), width: 1080, height: 1920, fps: 30.0 }).await.unwrap();
        let file = data.join("Kitchen.wav");
        std::fs::write(&file, crate::engine::wav(8000, &[vec![0.0; 80_000]])).unwrap();
        let item = engine.add_material(file, Kind::Voiceover).await.unwrap()["item"].as_u64().unwrap();
        engine
            .with(move |s| {
                let words = [("fresh", 1), ("bread", 2), ("daily", 3)].map(|(text, at)| json!({"text": text, "start": (f64::from(at) * TICKS_PER_SECOND) as i64, "end": (f64::from(at) * TICKS_PER_SECOND) as i64 + 1000}));
                Ok(s.execute("transcript.set", json!({"item": item, "transcript": {"words": words}}))?)
            })
            .await
            .unwrap();
        let note = |text: &str, second: f64| Finding { item: Some(item), second: Some(second), size: Some(Size::CloseUp), text: text.into() };
        for finding in [note("hands fold dough", 4.0), note("BEST hands wave", 6.0)] {
            engine.change_notes(move |n| n.remember(finding)).await.unwrap();
        }
        let first = async |words: &str| engine.find_footage(words.into()).await.unwrap()["moments"][0].clone();
        assert_eq!(first("hands").await["second"], 6.0, "the best one comes first");
        assert_eq!(first("folding hands close-up").await["in"], "seen");
        let said = first("fresh bread").await;
        assert_eq!((&said["in"], said["second"].as_f64()), (&json!("spoken"), Some(1.0)));
        assert_eq!(first("kitchen").await["in"], "name");
        let said = engine.with(move |s| said_in(s, item, None)).await.unwrap();
        assert_eq!(said["sentences"].as_array().unwrap().len(), 1, "short gaps don't end a sentence: {said}");
        assert_eq!((&said["sentences"][0][0], &said["sentences"][0][2]), (&json!(1.0), &json!("fresh bread daily")));
        let some = engine.with(move |s| said_in(s, item, Some((1.5, 2.5)))).await.unwrap();
        assert_eq!((some["words"].as_array().unwrap().len(), &some["words"][0][0]), (1, &json!("bread")));
        assert!(engine.with(move |s| said_in(s, item + 99, None)).await.is_err());
        assert_eq!(engine.find_footage("mountain".into()).await.unwrap()["moments"], json!([]));
        assert!(engine.find_footage(" ,".into()).await.is_err());
        engine.close();
        std::fs::remove_dir_all(data).unwrap();
    }
}
