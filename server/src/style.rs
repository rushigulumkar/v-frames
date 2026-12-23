//! What stays the same from video to video: the person's own style rules, and how they scored
//! finished videos. Both are plain files that the person can read and change.

use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::error::{AppError, Result};

const MAX_STYLE: usize = 8000;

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

pub fn style(data: &Path) -> String {
    std::fs::read_to_string(data.join("style.md")).unwrap_or_default()
}

pub fn set_style(data: &Path, text: &str) -> Result<()> {
    if text.chars().count() > MAX_STYLE {
        return Err(AppError::bad(format!("Keep the style under {MAX_STYLE} characters")));
    }
    Ok(std::fs::write(data.join("style.md"), text.trim())?)
}

/// Add one rule, unless it is there already.
pub fn learn(data: &Path, rule: &str) -> Result<()> {
    let rule = rule.trim().replace(['\r', '\n'], " ");
    if rule.is_empty() || rule.chars().count() > 300 {
        return Err(AppError::bad("Write one rule of 1 to 300 characters"));
    }
    let now = style(data);
    if now.lines().any(|line| line.trim_start_matches("- ").eq_ignore_ascii_case(&rule)) {
        return Ok(());
    }
    set_style(data, &format!("{now}\n- {rule}"))
}

pub fn scores(data: &Path) -> Vec<Score> {
    std::fs::read(data.join("scores.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// Score a finished video. Scoring the same project again replaces its score.
pub fn score(data: &Path, new: Score) -> Result<Value> {
    if !(1..=5).contains(&new.stars) {
        return Err(AppError::bad("Give 1 to 5 stars"));
    }
    let mut all = scores(data);
    all.retain(|s| s.project != new.project);
    all.push(new);
    std::fs::write(data.join("scores.json"), serde_json::to_vec_pretty(&all).map_err(AppError::internal)?)?;
    Ok(summary(&all))
}

pub fn summary(all: &[Score]) -> Value {
    let average = if all.is_empty() { None } else { Some(crate::engine::round(all.iter().map(|s| f64::from(s.stars)).sum::<f64>() / all.len() as f64)) };
    json!({"scores": all, "average": average, "enoughToJudge": all.len() >= 10})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn style_and_scores_are_kept() {
        let dir = std::env::temp_dir().join(format!("vframes-style-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        learn(&dir, "Captions are yellow").unwrap();
        learn(&dir, "captions are yellow").unwrap();
        learn(&dir, "No whoosh sounds").unwrap();
        assert_eq!(style(&dir), "- Captions are yellow\n- No whoosh sounds");
        let give = |stars| score(&dir, Score { project: "Reel".into(), request: String::new(), stars, why: String::new() });
        give(2).unwrap();
        assert_eq!(give(4).unwrap()["average"], 4.0);
        assert!(give(6).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
