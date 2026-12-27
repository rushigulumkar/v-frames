//! Text to speech with Pocket TTS, a separate free program that runs on this computer.

use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::process::Command;

use crate::error::{AppError, Result};
use crate::notes::Source;
use crate::programs;

/// Where the recording behind a voice comes from, which decides what it may be used for.
/// The list is on <https://huggingface.co/kyutai/tts-voices>.
#[derive(Clone, Copy, PartialEq)]
enum Rights {
    /// CC0: free for everything, no credit asked.
    Given,
    /// CC BY 4.0: free for everything, with this credit.
    Credit(&'static str),
}

const VCTK: Rights = Rights::Credit("Voice from the CSTR VCTK Corpus, University of Edinburgh (CC BY 4.0)");

/// Voice ids in Pocket TTS 4, with the language each one was made for.
const VOICES: &[(&str, &str, Rights)] = &[
    ("alba", "english", Rights::Credit("Voice by Alba MacKenna (CC BY 4.0)")),
    ("anna", "english", VCTK),
    ("azelma", "english", VCTK),
    ("bill_boerst", "english", Rights::Given),
    ("caro_davy", "english", Rights::Given),
    ("charles", "english", VCTK),
    ("daan", "dutch", Rights::Credit("Voice from the CML-TTS dataset (CC BY 4.0)")),
    ("eponine", "english", VCTK),
    ("estelle", "french", Rights::Given),
    ("eve", "english", VCTK),
    ("fantine", "english", VCTK),
    ("george", "english", VCTK),
    ("giovanni", "italian", Rights::Given),
    ("jane", "english", VCTK),
    ("javert", "english", Rights::Given),
    ("lola", "spanish", Rights::Given),
    ("marius", "english", Rights::Given),
    ("mary", "english", VCTK),
    ("michael", "english", VCTK),
    ("paul", "english", VCTK),
    ("peter_yearsley", "english", Rights::Given),
    ("stuart_bell", "english", Rights::Given),
    ("vera", "english", VCTK),
];
/// Voices of Pocket TTS that v-frames doesn't offer, and why.
const LEFT_OUT: &[(&str, &str)] = &[
    ("cosette", "its recording may not be used for business"),
    ("jean", "its recording may not be used for business"),
    ("juergen", "nobody says under which licence its recording is"),
    ("rafael", "nobody says under which licence its recording is"),
];
const MAX_CHARS: usize = 5000;
/// One voice at a time: each one loads its own speech model.
static TURN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
const TIME_LIMIT: Duration = Duration::from_secs(600);

pub fn list(indian: Value) -> Value {
    let ready = programs::find("pocket-tts").is_some();
    let mut voices: Vec<Value> = VOICES
        .iter()
        .map(|(id, language, from)| {
            let credit = if let Rights::Credit(line) = from { Some(line) } else { None };
            json!({"id": id, "name": name(id), "language": language, "credit": credit, "ready": ready})
        })
        .collect();
    voices.extend(crate::indian::list(indian["ready"] == true));
    json!({"ready": ready, "indian": indian, "tool": "Pocket TTS", "voices": voices})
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

const ORIGIN: &str = "Pocket TTS, voice ";

/// What to note beside a voiceover.
pub fn source(id: &str) -> Source {
    let licence = match VOICES.iter().find(|v| v.0 == id).map(|v| v.2) {
        Some(Rights::Credit(line)) => format!("Free to use, also for business, with this credit: {line}"),
        _ => "Free to use, also for business".into(),
    };
    Source { origin: format!("{ORIGIN}{}", name(id)), licence, made_with_ai: true }
}

/// The voice named in a note about a material.
fn named<T>(note: &str, list: &[T], id: impl Fn(&T) -> &'static str) -> Option<usize> {
    let after = note.split_once(ORIGIN)?.1;
    list.iter().position(|v| after.strip_prefix(name(id(v)).as_str()).is_some_and(|rest| !rest.starts_with(char::is_alphanumeric)))
}

/// The credit that a video with this material has to give.
pub fn credit(note: &str) -> Option<&'static str> {
    match VOICES[named(note, VOICES, |v| v.0)?].2 {
        Rights::Credit(line) => Some(line),
        Rights::Given => None,
    }
}

/// Why a voice that was used earlier isn't offered any more.
pub fn left_out(note: &str) -> Option<&'static str> {
    named(note, LEFT_OUT, |v| v.0).map(|at| LEFT_OUT[at].1)
}

/// Speak `text` into a new WAV file.
pub async fn speak(text: &str, voice: &str, out: &Path) -> Result<()> {
    let text = text.trim();
    if text.is_empty() || text.chars().count() > MAX_CHARS {
        return Err(AppError::bad(format!("Write 1 to {MAX_CHARS} characters for the voice to say")));
    }
    if let Some((id, why)) = LEFT_OUT.iter().find(|v| v.0 == voice) {
        return Err(AppError::bad(format!("The voice {} isn't offered: {why}. Choose another one.", name(id))));
    }
    let (id, language, _) = VOICES.iter().find(|v| v.0 == voice).ok_or_else(|| AppError::bad(format!("There is no voice called {voice}")))?;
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
        assert_eq!(VOICES.len(), 23);
    }

    #[test]
    fn a_note_leads_back_to_the_rights() {
        let note = |id| source(id).origin;
        assert!(credit(&note("alba")).unwrap().contains("Alba MacKenna"));
        assert!(credit(&format!("{}. My own words", note("vera"))).unwrap().contains("VCTK"));
        assert_eq!(credit(&note("bill_boerst")), None);
        assert_eq!(credit("Bought from a shop"), None);
        // notes from before these voices were left out
        assert!(left_out("Pocket TTS, voice Jean").unwrap().contains("business"));
        assert_eq!(left_out(&note("jane")), None);
        assert!(VOICES.iter().all(|v| LEFT_OUT.iter().all(|l| l.0 != v.0)));
    }
}
