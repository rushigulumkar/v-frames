//! The editing skills in `skills/`: one for each factor in docs/VIDEO-EDITING-FACTORS.md, the basics,
//! `god`, the operator that chooses from all of them, and `pioneer`, which learns the person's taste.
//! Others have a category instead of a factor: whole kinds of video, and animated scenes.
//! They are packed into the server. Every AI gets `god`, `pioneer` and `basics` from the start, and
//! reads the others when `god` calls for them.

use serde_json::{Value, json};

use crate::error::{AppError, Result};

const FILES: &[&str] = include!(concat!(env!("OUT_DIR"), "/skills.rs"));

/// The most skills one search returns.
const MOST: usize = 8;

/// Words that say nothing about which skill is meant.
const EMPTY: &[&str] = &["the", "and", "for", "with", "how", "make", "video", "this", "that", "add", "use", "from", "into", "my"];

struct Skill {
    name: &'static str,
    about: &'static str,
    title: &'static str,
    text: &'static str,
}

impl Skill {
    fn of(text: &'static str) -> Option<Self> {
        let line = |start: &str| text.lines().find_map(|l| l.strip_prefix(start)).map(str::trim);
        Some(Self { name: line("name: ")?, about: line("description: ")?.trim_matches('"'), title: line("# ")?, text })
    }

    /// How well the skill fits the words: a word in its name or title counts most.
    fn fits(&self, words: &[String]) -> usize {
        let (title, about, text) = (format!("{} {}", self.name, self.title).to_lowercase(), self.about.to_lowercase(), self.text.to_lowercase());
        words.iter().map(|w| if title.contains(w.as_str()) { 8 } else if about.contains(w.as_str()) { 4 } else { usize::from(text.contains(w.as_str())) }).sum()
    }
}

fn all() -> impl Iterator<Item = Skill> {
    FILES.iter().filter_map(|text| Skill::of(text))
}

/// The skills that fit a job best, with what each is for.
pub fn find(job: &str) -> Value {
    let words: Vec<String> = job
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.len() > 2 && !EMPTY.contains(w))
        // "captions" also finds "caption"
        .map(|w| if w.len() > 4 { w.trim_end_matches('s') } else { w }.to_string())
        .collect();
    let mut found: Vec<(usize, Skill)> = all().map(|s| (s.fits(&words), s)).filter(|(fit, _)| *fit > 0).collect();
    found.sort_by_key(|(fit, _)| std::cmp::Reverse(*fit));
    let skills: Vec<Value> = found.into_iter().take(MOST).map(|(_, s)| json!({"name": s.name, "title": s.title, "about": s.about})).collect();
    json!({"skills": skills, "note": "Read the ones that fit with read_skill."})
}

/// What every AI knows from the first message: who does what, which skill is for what, what this
/// person likes, and how to edit.
pub fn operator() -> String {
    ["god", "pioneer", "basics"].iter().filter_map(|name| named(name)?.text.splitn(3, "---").nth(2)).map(str::trim).collect::<Vec<_>>().join("\n\n")
}

fn named(name: &str) -> Option<Skill> {
    let wanted = name.trim().to_lowercase();
    let factor = format!("{wanted}-");
    all().find(|s| s.name == wanted || (wanted.len() == 3 && s.name.starts_with(&factor)))
}

/// What a skill is called for the person: "Captions and subtitles", not "F36 · Captions and subtitles".
pub fn title(name: &str) -> Option<&'static str> {
    named(name).map(|s| s.title.split_once(" · ").map_or(s.title, |(_, title)| title))
}

/// One skill by its name, or by its factor such as F36.
pub fn text(name: &str) -> Result<&'static str> {
    named(name).map(|s| s.text).ok_or_else(|| AppError::bad(format!("There is no skill called {name:?}. Look for one with find_skills.")))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::{mcp, policy};

    /// Words the skills use for values and results that no list in the engine names.
    const ALSO: &[&str] = &["basics", "god", "pioneer", "taste", "lessons", "mostUsed", "notStudied", "removedByPerson", "sure", "x", "y", "blend", "ducking.fadeS", "start", "target", "focusFrom", "focusTo", "camera", "shares", "says", "repeatedPictures", "choppy", "frameRateChanges", "finishedFileChecks", "lostAt", "changesFrom", "changesTo", "savedLooks", "suitsAPicture", "references", "pictureLocked", "alike", "coversPercent", "headJumpsPercent", "followsCamera", "passes", "silent", "problems", "notUsed", "notPlanned", "hueDegrees", "colourPercent", "burntOutPercentOfArea"];

    fn words(text: &str) -> impl Iterator<Item = String> + '_ {
        text.split(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '.').map(|w| w.trim_matches('.').to_string())
    }

    /// Everything between backticks, with the word before it.
    fn marked(text: &str) -> Vec<(&str, &str)> {
        let parts: Vec<&str> = text.split('`').collect();
        (1..parts.len()).step_by(2).map(|i| (parts[i - 1].split_whitespace().last().unwrap_or_default(), parts[i])).collect()
    }

    #[test]
    fn there_is_a_skill_for_every_factor() {
        for (letter, count) in [('f', 97), ('h', 24)] {
            for n in 1..=count {
                assert!(text(&format!("{letter}{n:02}")).is_ok(), "{letter}{n:02}");
            }
        }
        assert_eq!(all().count(), 154);
        assert!(text("basics").unwrap().contains("propose_plan"));
        assert!(text("nonsense").is_err());
        assert!(text("f3").is_err());
    }

    #[test]
    fn god_is_connected_to_every_other_skill() {
        let god = text("god").unwrap();
        let map = god.split_once("## The map").and_then(|(_, rest)| rest.split_once("## What people say")).unwrap().0;
        for skill in all().filter(|s| s.name != "god") {
            // a factor skill is known by its code, every other one by its name
            let known = skill.title.split_once(" · ").map_or(format!("`{}`", skill.name), |(code, _)| code.to_string());
            assert!(map.contains(&known), "the map in god says nothing about {}", skill.name);
        }
        let start = operator();
        assert!(start.starts_with("# God, the operator") && start.contains("# Pioneer") && start.contains("# Working basics"));
        assert!(!start.contains("description:"));
    }

    #[test]
    fn a_job_in_plain_words_finds_its_skill() {
        for (job, name) in [
            ("add captions for a reel", "f36-captions"),
            ("lower the music under speech", "f76-ducking"),
            ("speed ramp", "f29-speed-ramp"),
            ("remove pauses and fillers", "f85-dead-air"),
            ("white balance is too orange", "f61-white-balance"),
            ("find free stock videos", "free-media"),
            ("study my Pinterest references", "references"),
            ("name banner lower third", "f37-name-banners"),
            ("animate a route on a map", "map-animation"),
            ("reveal our logo", "logo-reveal"),
            ("fake text message conversation", "chat-messages"),
            ("slideshow of wedding photos", "photo-slideshow"),
            ("turn my podcast into a video with a sound wave", "audiogram"),
            ("confetti when we reach the goal", "particles"),
            ("explainer about our service", "explainer-video"),
        ] {
            let found = find(job);
            let names: Vec<&str> = found["skills"].as_array().unwrap().iter().take(3).map(|s| s["name"].as_str().unwrap()).collect();
            assert!(names.contains(&name), "{job}: {names:?}");
        }
        assert!(find("")["skills"].as_array().unwrap().is_empty());
    }

    #[test]
    fn skills_only_name_things_that_exist() {
        let commands = filmcraft_engine::command_specs();
        let tools = json!(mcp::list()).to_string();
        let recipes = json!(mcp::list().iter().find(|t| t["name"] == "recipe").unwrap()["inputSchema"]["properties"]["recipe"]["enum"]).to_string();
        let mut known: BTreeSet<String> = ALSO.iter().map(|w| w.to_string()).collect();
        known.extend(words(&tools));
        known.extend(all().map(|s| s.name.to_string()));
        for c in commands {
            known.extend(words(c.params));
        }
        for e in filmcraft_engine::project::effect::effect_defs() {
            known.insert(e.id.into());
            known.extend(e.params.iter().map(|p| p.id.to_string()));
        }
        let mut wrong = BTreeSet::new();
        for skill in all() {
            for (before, word) in marked(skill.text) {
                let is_name = !word.is_empty() && word.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.');
                if !is_name {
                    continue; // an example, such as "$1/clips/0"
                }
                let good = if before == "recipe" {
                    recipes.contains(&format!("\"{word}\""))
                } else if commands.iter().any(|c| c.id == word) {
                    policy::is_edit(word)
                } else {
                    known.contains(word)
                };
                if !good {
                    wrong.insert(format!("{}: {before} {word}", skill.name));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
