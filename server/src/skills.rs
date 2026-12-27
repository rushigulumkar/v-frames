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
const EMPTY: &[&str] = &[
    "the", "and", "for", "with", "how", "make", "video", "this", "that", "add", "use", "from", "into", "our", "out", "all", "about", "when", "what", "these", "those", "can", "you", "your", "like",
    "please", "show", "does", "was", "were", "are", "should", "there", "here", "some", "just", "one", "look", "its", "too", "because", "then", "than", "them", "they", "will", "would", "could",
    "has", "have", "need", "want", "get", "put", "new",
];

/// The line of a skill with what people type when they need it.
const SAY: &str = "- People say: ";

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

    /// How much one word says for this skill: most in its name or title, then in what people say.
    fn fits(&self, word: &str) -> f64 {
        let has = |text: &str| text.to_lowercase().split(|c: char| !c.is_alphanumeric()).any(|w| same(word, w));
        let say = self.text.lines().find_map(|l| l.strip_prefix(SAY)).unwrap_or_default();
        if has(self.name) || has(self.title) {
            9.0
        } else if has(say) {
            7.0
        } else if has(self.about) {
            4.0
        } else {
            f64::from(u8::from(has(self.text)))
        }
    }
}

/// Whether two words are the same but for their ending: "draw" and "drawing", not "art" and "chart".
fn same(a: &str, b: &str) -> bool {
    let (short, long) = if a.len() < b.len() { (a, b) } else { (b, a) };
    short == long || short.len() >= 4 && long.starts_with(short) && long.len() - short.len() <= 3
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
    let mut found: Vec<(f64, Skill)> = all().map(|s| (0.0, s)).collect();
    for word in &words {
        let fits: Vec<f64> = found.iter().map(|(_, s)| s.fits(word)).collect();
        // a word that many skills are about, such as "text", decides little
        let common = 1.0 + fits.iter().filter(|f| **f >= 4.0).count() as f64 / 6.0;
        found.iter_mut().zip(fits).for_each(|((sum, _), fit)| *sum += fit / common);
    }
    found.retain(|(fit, _)| *fit > 0.0);
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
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
        assert_eq!(all().count(), 156);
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

    /// The skills a text links to.
    fn links(text: &str) -> impl Iterator<Item = &str> {
        text.split("](../").skip(1).filter_map(|part| part.split_once("/SKILL.md)").map(|(name, _)| name))
    }

    #[test]
    fn no_skill_stands_alone() {
        let linked: BTreeSet<&str> = all().flat_map(|s| links(s.text).collect::<Vec<_>>()).collect();
        for skill in all().filter(|s| !["god", "pioneer", "basics"].contains(&s.name)) {
            assert!(linked.contains(skill.name), "no other skill leads to {}", skill.name);
            if skill.text.contains("\nCategory: ") && skill.name != "themes" {
                assert!(links(skill.text).any(|name| name == "themes"), "{} doesn't lead to the themes", skill.name);
                assert!(skill.text.contains(SAY), "{} doesn't tell what people say", skill.name);
            }
        }
    }

    #[test]
    fn the_styles_named_for_each_video_are_there() {
        let table = text("themes").unwrap().split_once("## Which style for which video").and_then(|(_, rest)| rest.split_once("## Steps")).unwrap().0;
        let rows: Vec<&str> = table.lines().filter(|l| l.starts_with("| ")).skip(1).collect();
        assert!(rows.len() >= 12);
        for name in rows.iter().flat_map(|row| row.split('|').skip(2).take(2)).flat_map(|cell| cell.split(", ")).map(str::trim) {
            let found = crate::themes::find(name).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(found.name, name);
        }
    }

    #[test]
    fn whole_words_are_compared() {
        assert!(same("draw", "drawing") && same("photos", "photo") && same("map", "map"));
        assert!(!same("art", "chart") && !same("car", "card") && !same("port", "portrait"));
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
            ("draw my photo as a pencil sketch", "photo-to-sketch"),
            ("turn this portrait into a drawing", "photo-to-sketch"),
            ("make a coloured pencil drawing of my dog", "photo-to-sketch"),
            ("show my grandfather hand drawn", "photo-to-sketch"),
            ("explain it on a whiteboard", "whiteboard-drawing"),
            ("hand drawn arrows and boxes", "whiteboard-drawing"),
            ("make it look modern with glass cards", "themes"),
            ("I want a retro 80s style", "themes"),
            ("neon cyberpunk look for my titles", "themes"),
            ("make the design look premium and clean", "themes"),
            ("wedding photos with music", "photo-slideshow"),
            ("birthday video from pictures", "photo-slideshow"),
            ("show customer reviews with stars", "testimonial-video"),
            ("what our clients say about us", "testimonial-video"),
            ("50 percent discount offer for Diwali", "sale-promo"),
            ("announce our new app", "launch-video"),
            ("teaser for a product coming soon", "launch-video"),
            ("show how my website works", "product-demo"),
            ("turn my slides into a video", "presentation-video"),
            ("pitch deck for investors", "presentation-video"),
            ("our company's year in numbers", "year-in-review"),
            ("podcast clip without a picture", "audiogram"),
            ("whatsapp chat story", "chat-messages"),
            ("intro for my youtube channel", "channel-intro-and-outro"),
            ("countdown to midnight", "countdown-timer"),
            ("animate my logo", "logo-reveal"),
            ("three versions of my ad", "ad-versions"),
            ("show the route from Pune to Goa", "map-animation"),
            ("flowchart of our process", "diagram-animation"),
            ("explain the Pythagoras theorem", "maths-animation"),
            ("show code being typed", "typed-code"),
            ("confetti and snow", "particles"),
            ("moving background behind my text", "moving-backgrounds"),
            ("infographic with icons and numbers", "animated-infographic"),
            ("animate a poem with drawings", "moving-illustration"),
            ("isometric building in 3D blocks", "isometric-scenes"),
            ("graphics while I talk to the camera", "graphics-over-speech"),
            ("avoid flashing that makes people sick", "comfortable-motion"),
            ("explain what our startup does", "explainer-video"),
            ("subtitles for my reel", "f36-captions"),
            ("remove the silence and the ums", "f85-dead-air"),
            ("music is too loud when I speak", "f76-ducking"),
            ("the video is too dark", "f54-exposure-and-contrast"),
            ("remove noise from my voice", "f79-voice-clean-up"),
            ("remove the background behind me", "f27-person-cutout"),
            ("make it vertical for instagram", "f88-size-and-frame-rate"),
            ("slow motion", "f29-speed-ramp"),
            ("my video is shaky", "f09-stabilise"),
            ("find free music", "free-media"),
            ("copy the style of this reference", "references"),
            ("my grandmother's photo should look like it was drawn by an artist", "photo-to-sketch"),
            ("sketch portrait of our founder", "photo-to-sketch"),
            ("black and white pencil art from this picture", "photo-to-sketch"),
            ("elegant luxury style with gold", "themes"),
            ("album of our honeymoon", "photo-slideshow"),
            ("we open our shop next monday", "launch-video"),
            ("walk through the dashboard of our software", "product-demo"),
            ("convert this powerpoint", "presentation-video"),
            ("what we achieved in 2026", "year-in-review"),
            ("voice note into a reel", "audiogram"),
            ("iphone messages appearing one by one", "chat-messages"),
            ("subscribe screen at the end", "channel-intro-and-outro"),
            ("timer for the exam", "countdown-timer"),
            ("flights from Mumbai to London on a world map", "map-animation"),
            ("steps of our delivery process with arrows", "diagram-animation"),
            ("solve this equation on screen", "maths-animation"),
            ("python tutorial for beginners", "typed-code"),
            ("fireworks for new year", "particles"),
            ("the background is boring behind the title", "moving-backgrounds"),
            ("statistics about water with icons", "animated-infographic"),
            ("the light changes from orange to blue", "f61-white-balance"),
            ("there is an echo in the recording", "f79-voice-clean-up"),
            ("too long, cut the pauses", "f85-dead-air"),
            ("it wobbles because I was walking", "f09-stabilise"),
            ("I speak hindi, add subtitles", "f36-captions"),
            ("make it look like a movie", "f65-colour-harmony"),
            ("use charvi for voiceover and use hinglish", "voiceover"),
            ("voiceover computer voice Hindi charvi", "voiceover"),
            ("read my script in a marathi voice", "voiceover"),
            ("I need a narration for this script", "voiceover"),
            ("I need a square version too", "f88-size-and-frame-rate"),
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
