//! Dictation: what the person says into the microphone, as text for the message box. It is written
//! down on this computer; the sound is never saved and never sent anywhere.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use axum::http::StatusCode;
use craft_asr::transcribe::{self as asr, Options, SAMPLE_RATE, SpeechError, Transcriber, models};
use filmcraft_engine::{speech_models, transcript};
use serde_json::{Value, json};

use crate::error::{AppError, Result};

/// The longest recording, and its size: 16-bit samples, one channel.
const MOST_SECONDS: usize = 600;
pub const MOST_BYTES: usize = MOST_SECONDS * SAMPLE_RATE as usize * 2;

/// The speech model stays in memory between two messages.
static LOADED: Mutex<Option<Arc<dyn Transcriber>>> = Mutex::new(None);

/// The model to use, `wanted` if it is here, and whether it is on this computer.
fn model(wanted: &str) -> (&'static models::ModelInfo, bool) {
    let here = |m: &models::ModelInfo| transcript::models_dir().is_some_and(|dir| speech_models::present(&dir, m).1);
    let first = models::find(wanted).or_else(|| models::find(models::DEFAULT_MODEL)).unwrap_or(&models::catalogue()[0]);
    match std::iter::once(first).chain(models::catalogue()).find(|m| here(m)) {
        Some(m) => (m, true),
        None => (first, false),
    }
}

fn load(wanted: &str) -> Result<Arc<dyn Transcriber>> {
    let (info, here) = model(wanted);
    if !asr::available() {
        return Err(AppError::bad("This v-frames was built without speech to text."));
    }
    let Some(dir) = transcript::models_dir().filter(|_| here) else {
        return Err(AppError::new(StatusCode::CONFLICT, "no_model", format!("Dictation needs the speech model {} first.", info.name)));
    };
    let mut loaded = LOADED.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(ready) = loaded.as_ref().filter(|t| t.id() == info.id) {
        return Ok(ready.clone());
    }
    let ready = asr::load(&dir, info.id).map_err(|e| AppError::internal(format!("The speech model could not be opened: {e}")))?;
    *loaded = Some(ready.clone());
    Ok(ready)
}

/// Whether dictation can start. If it can, the model is opened while the person speaks.
pub fn describe(wanted: String) -> Value {
    let (info, here) = model(&wanted);
    let ready = here && asr::available();
    if ready {
        tokio::task::spawn_blocking(move || load(&wanted));
    }
    json!({"ready": ready, "model": {"id": info.id, "name": info.name, "size": info.size()}, "most_seconds": MOST_SECONDS})
}

/// Sets the flag when dropped: the browser went away, so nobody waits for the words.
struct Gone(Arc<AtomicBool>);

impl Drop for Gone {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

/// `sound` is raw 16-bit little-endian samples, 16,000 a second, one channel.
pub async fn write_down(wanted: String, sound: &[u8]) -> Result<Value> {
    let samples = samples(sound)?;
    let gone = Gone(Arc::default());
    let stop = gone.0.clone();
    tokio::task::spawn_blocking(move || {
        let words = load(&wanted)?;
        let options = Options { diarize: false, ..Options::default() };
        let said = words.transcribe(&samples, &options, &mut |_, _| !stop.load(Ordering::Relaxed)).map_err(|e| match e {
            SpeechError::Cancelled => AppError::bad("The dictation was stopped."),
            e => AppError::internal(format!("The speech could not be written down: {e}")),
        })?;
        Ok(json!({"text": said.text().trim(), "language": said.language}))
    })
    .await
    .map_err(AppError::internal)?
}

fn samples(sound: &[u8]) -> Result<Vec<f32>> {
    let samples: Vec<f32> = sound.as_chunks().0.iter().map(|b| f32::from(i16::from_le_bytes(*b)) / 32768.0).collect();
    if samples.len() < SAMPLE_RATE as usize / 4 {
        return Err(AppError::bad("That was too short. Speak, then press the button again."));
    }
    // asked to write down silence, a speech model makes words up
    if samples.iter().all(|s| s.abs() < 0.005) {
        return Err(AppError::new(StatusCode::BAD_REQUEST, "silence", "Nothing was heard. Check that the right microphone is on and not muted."));
    }
    Ok(samples)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_and_a_slip_of_the_finger_are_not_written_down() {
        let sound = |value: i16, count: usize| std::iter::repeat_n(value.to_le_bytes(), count).flatten().collect::<Vec<u8>>();
        assert_eq!(samples(&sound(0, 32_000)).unwrap_err().code, "silence");
        assert_eq!(samples(&sound(9000, 1000)).unwrap_err().code, "bad_request");
        let heard = samples(&sound(-16_384, 32_000)).unwrap();
        assert_eq!((heard.len(), heard[0]), (32_000, -0.5));
    }
}
