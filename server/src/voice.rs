//! Text to speech with Pocket TTS, a separate free program that runs on this computer.

use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::process::Command;

use crate::error::{AppError, Result};
use crate::programs;

/// Voice ids in Pocket TTS 4, with the language each one was made for.
const VOICES: &[(&str, &str)] = &[
    ("alba", "english"), ("anna", "english"), ("azelma", "english"), ("bill_boerst", "english"), ("caro_davy", "english"),
    ("charles", "english"), ("cosette", "english"), ("daan", "dutch"), ("eponine", "english"), ("estelle", "french"),
    ("eve", "english"), ("fantine", "english"), ("george", "english"), ("giovanni", "italian"), ("jane", "english"),
    ("javert", "english"), ("jean", "english"), ("juergen", "german"), ("lola", "spanish"), ("marius", "english"),
    ("mary", "english"), ("michael", "english"), ("paul", "english"), ("peter_yearsley", "english"), ("rafael", "portuguese"),
    ("stuart_bell", "english"), ("vera", "english"),
];
const MAX_CHARS: usize = 5000;
/// One voice at a time: each one loads its own speech model.
static TURN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
const TIME_LIMIT: Duration = Duration::from_secs(600);

pub fn list() -> Value {
    let voices: Vec<Value> = VOICES.iter().map(|(id, language)| json!({"id": id, "name": name(id), "language": language})).collect();
    json!({"ready": programs::find("pocket-tts").is_some(), "tool": "Pocket TTS", "voices": voices})
}

/// `bill_boerst` is shown as `Bill Boerst`.
pub fn name(id: &str) -> String {
    id.split('_')
        .map(|word| {
            let mut letters = word.chars();
            letters.next().map(|first| first.to_uppercase().chain(letters).collect::<String>()).unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Speak `text` into a new WAV file.
pub async fn speak(text: &str, voice: &str, out: &Path) -> Result<()> {
    let text = text.trim();
    if text.is_empty() || text.chars().count() > MAX_CHARS {
        return Err(AppError::bad(format!("Write 1 to {MAX_CHARS} characters for the voice to say")));
    }
    let (id, language) = VOICES.iter().find(|(id, _)| *id == voice).ok_or_else(|| AppError::bad(format!("There is no voice called {voice}")))?;
    let program = programs::find("pocket-tts")
        .ok_or_else(|| AppError::bad("Pocket TTS isn't installed. Install it with: pip install pocket-tts \"tokenizers<1\""))?;
    let _turn = TURN.lock().await;
    let child = Command::new(program)
        // `--text=…` keeps a script that starts with a dash from being read as an option
        .arg("generate")
        .arg(format!("--text={text}"))
        .args(["--voice", id, "--language", language, "--quiet", "--output-path"])
        .arg(out)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()?;
    let done = tokio::time::timeout(TIME_LIMIT, child.wait_with_output())
        .await
        .map_err(|_| AppError::internal("The voice took longer than 10 minutes, so it was stopped"))??;
    if !done.status.success() || !out.is_file() {
        let _ = tokio::fs::remove_file(out).await;
        let log = String::from_utf8_lossy(&done.stderr);
        let reason = log.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("no reason given");
        return Err(AppError::internal(format!("Pocket TTS failed: {reason}")));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn voice_ids_become_names() {
        assert_eq!(name("bill_boerst"), "Bill Boerst");
        assert_eq!(VOICES.len(), 27);
    }
}
