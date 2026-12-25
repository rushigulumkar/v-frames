//! What the engine's project file has no place for: the brief, the plan and its approval, what the
//! AI tool learned about the footage, and where each material came from.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{AppError, Result};

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Notes {
    pub brief: Brief,
    pub plan: Option<Plan>,
    pub findings: Vec<Finding>,
    /// Shots, beats and loudness of each material that was studied, by project item id.
    pub studied: BTreeMap<u64, serde_json::Value>,
    /// By project item id.
    pub sources: BTreeMap<u64, Source>,
    /// The share of pictures that only repeat the one before, by project item id.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub repeats: BTreeMap<u64, Option<f64>>,
    /// Videos whose picture is final, by project item id.
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub picture_locked: BTreeSet<u64>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Brief {
    pub goal: String,
    pub audience: String,
    pub platform: String,
    pub length: String,
    pub style: String,
}

impl Brief {
    /// Take over what was said now, and keep the rest.
    pub fn update(&mut self, said: Self) {
        for (old, new) in [
            (&mut self.goal, said.goal), (&mut self.audience, said.audience), (&mut self.platform, said.platform),
            (&mut self.length, said.length), (&mut self.style, said.style),
        ] {
            if !new.trim().is_empty() {
                *old = new.trim().to_string();
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Approval {
    #[default]
    Waiting,
    Approved,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Plan {
    pub summary: String,
    pub shots: Vec<Shot>,
    pub approval: Approval,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Shot {
    pub start: f64,
    pub end: f64,
    pub picture: String,
    pub sound: String,
    /// The material it comes from, and where in it the shot begins, in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<f64>,
    /// What is missing for this shot, and what to do about it.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub gap: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Finding {
    pub item: Option<u64>,
    pub second: Option<f64>,
    /// How large the subject is in the picture.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<Size>,
    pub text: String,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Size {
    Wide,
    Medium,
    MediumCloseUp,
    CloseUp,
    Insert,
}

impl Size {
    pub fn name(self) -> &'static str {
        match self {
            Self::Wide => "Wide shot",
            Self::Medium => "Medium shot",
            Self::MediumCloseUp => "Medium close-up",
            Self::CloseUp => "Close-up",
            Self::Insert => "Insert",
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Source {
    pub origin: String,
    pub licence: String,
    pub made_with_ai: bool,
}

const MAX_FINDINGS: usize = 500;

impl Notes {
    /// The notes sit beside the project: `My reel.fcproj` and `My reel.notes.json`.
    pub fn path(project: &Path) -> PathBuf {
        project.with_extension("notes.json")
    }

    pub fn load(project: &Path) -> Result<Self> {
        match std::fs::read(Self::path(project)) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| AppError::internal(format!("The project's notes can't be read: {e}"))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.into()),
        }
    }

    pub fn save(&self, project: &Path) -> Result<()> {
        crate::files::save(&Self::path(project), self)
    }

    pub fn waiting_for_approval(&self) -> bool {
        self.plan.as_ref().is_some_and(|p| p.approval == Approval::Waiting)
    }

    pub fn remember(&mut self, finding: Finding) -> Result<()> {
        if finding.text.trim().is_empty() || finding.text.chars().count() > 500 {
            return Err(AppError::bad("A finding needs 1 to 500 characters"));
        }
        if self.findings.len() >= MAX_FINDINGS {
            self.findings.remove(0);
        }
        self.findings.push(finding);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_survive_saving() {
        let dir = std::env::temp_dir().join(format!("vframes-notes-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let project = dir.join("Reel.fcproj");
        assert!(Notes::load(&project).unwrap().plan.is_none());
        let mut notes = Notes { plan: Some(Plan { summary: "Three shots".into(), ..Default::default() }), ..Default::default() };
        notes.remember(Finding { item: Some(4), second: Some(2.5), size: Some(Size::CloseUp), text: "Best smile".into() }).unwrap();
        assert!(notes.waiting_for_approval());
        notes.save(&project).unwrap();
        let back = Notes::load(&project).unwrap();
        assert_eq!(back.findings[0].text, "Best smile");
        assert!(back.waiting_for_approval());
        notes.brief.update(Brief { goal: "Book a table".into(), platform: "Instagram".into(), ..Default::default() });
        notes.brief.update(Brief { platform: " YouTube ".into(), ..Default::default() });
        assert_eq!((notes.brief.goal.as_str(), notes.brief.platform.as_str()), ("Book a table", "YouTube"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
