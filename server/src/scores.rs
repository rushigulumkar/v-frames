//! How the person scored finished videos.

use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::error::{AppError, Result};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Score {
    pub project: String,
    /// What was asked for.
    #[serde(default)]
    pub request: String,
    /// 1 (unusable) to 5 (ready to post).
    pub stars: u8,
    #[serde(default)]
    pub why: String,
}

pub fn scores(data: &Path) -> Vec<Score> {
    crate::files::read(&data.join("scores.json")).unwrap_or_default()
}

/// Score a finished video. Scoring the same project again replaces its score.
pub fn score(data: &Path, new: Score) -> Result<Value> {
    if !(1..=5).contains(&new.stars) {
        return Err(AppError::bad("Give 1 to 5 stars"));
    }
    let mut all = scores(data);
    all.retain(|s| s.project != new.project);
    all.push(new);
    crate::files::save(&data.join("scores.json"), &all)?;
    Ok(summary(&all))
}

/// Keep the score when its project gets another name.
pub fn renamed(data: &Path, old: &str, new: &str) -> Result<()> {
    let mut all = scores(data);
    let mut found = false;
    for score in all.iter_mut().filter(|s| s.project == old) {
        score.project = new.into();
        found = true;
    }
    if found { crate::files::save(&data.join("scores.json"), &all) } else { Ok(()) }
}

pub fn summary(all: &[Score]) -> Value {
    let average = if all.is_empty() { None } else { Some(crate::engine::round(all.iter().map(|s| f64::from(s.stars)).sum::<f64>() / all.len() as f64)) };
    json!({"scores": all, "average": average, "enoughToJudge": all.len() >= 10})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scores_are_kept() {
        let dir = std::env::temp_dir().join(format!("vframes-style-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let give = |stars| score(&dir, Score { project: "Reel".into(), request: String::new(), stars, why: String::new() });
        give(2).unwrap();
        assert_eq!(give(4).unwrap()["average"], 4.0);
        assert!(give(6).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
