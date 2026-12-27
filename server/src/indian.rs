//! Voices for Hindi, Marathi and Hinglish: Mithi v2, a free model that runs on this computer, on the
//! processor alone. The person downloads it with one button. Its program lives in a Python of its own
//! inside the data folder, so nothing else on the computer changes.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

use crate::engine::Engine;
use crate::error::{AppError, Result};
use crate::models::{self, File};
use crate::notes::Source;
use crate::programs;

const SPEAK: &str = include_str!("../assets/voices/speak.py");
/// Every library with its version, none of them younger than two weeks when they were tried.
const LIBRARIES: &str = include_str!("../assets/voices/requirements.txt");
/// What is written once everything is there: another list of libraries means another download.
const DONE: &str = "ready.txt";
const PYTHON: &str = "3.12";
/// With the libraries and the Python they need.
const ROOM: u64 = 3_000_000_000;
const INSTALL_LIMIT: Duration = Duration::from_secs(3600);
const TIME_LIMIT: Duration = Duration::from_secs(600);
const MAX_CHARS: usize = 5000;

const MODEL: &str = "https://huggingface.co/Oomni/mithi-v2-flash/resolve/1fc0dd68496a2483508ec764d310146c41ff90be/";
/// Name, fingerprint, bytes.
const FILES: [(&str, &str, u64); 11] = [
    ("LICENSE", "c71d239df91726fc519c6eb72d318ec65820627232b2f796219e87dcf35d0ab4", 11_357),
    ("run.py", "e36d7d5381d6e5b82f99cfadf05ee1848027dbcf503c6d2ca3443769f5e429ec", 356_050),
    ("config.json", "d8fb1c38620ae5c334149fe62f82e39525ac3fbb7155d63fe6ff34a55f775f95", 3_812),
    ("decoder.safetensors", "ac23543e42b771a985dd835faff45549e798cdce6893675681f9f0a872478cf8", 117_901_964),
    ("voices.safetensors", "8d0fac38a44762260e2177c188328659fc06c549bd3ff1064ea978d050c6c37f", 2_611_992),
    ("writer.safetensors", "b64ad7c92e8bfe66797f519ad508532a6a314edb51e2c1cc08003d84ea486562", 37_711_456),
    ("README.md", "61755b174acf7312ae7d4f9f3605733b6cdef9968e53163f2ed9eb98cfee36d0", 6_308),
    ("indic_encoder/config.json", "4b750e58ef4f52e4fe7c218243af6ba0e3ebf65bb0bb2f76c316fd113a69db3e", 763),
    ("indic_encoder/model.safetensors", "839472b327c09e1d68d235c654e20e1ebe9d0101f41b9bc22f31fe9032f6ff9c", 42_628_896),
    ("indic_encoder/old2new.npy", "5aafbba764e27ff63fad04dbb5a297cc00fb01cb63b29a0efcd4a532a8d3aa54", 1_600_128),
    ("indic_encoder/spiece.model", "3a1173c2b6e144a02c001e289a05b5dbefddf247c50d4dcf42633158b2968fcb", 5_646_064),
];

/// uv gets Python and the libraries. System, processor, name of the file, fingerprint, bytes.
const UV: [(&str, &str, &str, &str, u64); 4] = [
    ("linux", "x86_64", "uv-x86_64-unknown-linux-gnu.tar.gz", "5ef099434875a9c9178db4c6d058b829f9b0619aaf9258ee38dec848acc216b9", 17_300_110),
    ("linux", "aarch64", "uv-aarch64-unknown-linux-gnu.tar.gz", "8c02faed8eca1fba99194a9ee56c4795ff78d894bb28559cc2898257d7a88fef", 16_372_297),
    ("macos", "aarch64", "uv-aarch64-apple-darwin.tar.gz", "9f29a3f22aff771cb5695eb5e3f77e359177e6d09ea0278b0aa3928ec6b63fb1", 14_761_448),
    ("macos", "x86_64", "uv-x86_64-apple-darwin.tar.gz", "07fdb9ee2c47f75a690aa112499a47795d16f4d4c6003e1fb039d129a7f75f45", 17_705_571),
];
const UV_FROM: &str = "https://github.com/astral-sh/uv/releases/download/0.14.0/";

/// The voices, and how each one sounds in its makers' words.
const PEOPLE: [(&str, &str); 10] = [
    ("charvi", "young woman, energetic"),
    ("ahana", "young woman, bright"),
    ("vaidehi", "woman, calm"),
    ("jahnavi", "woman, warm"),
    ("malini", "older woman, narrator"),
    ("satvik", "young man, warm"),
    ("nakul", "young man, bright"),
    ("siddhant", "man, professional"),
    ("anirban", "man, narrator"),
    ("vasant", "older man, narrator"),
];
/// The language as people call it, and the model's code. Hinglish is Hindi with English words in it.
const LANGUAGES: [(&str, &str); 3] = [("hinglish", "hi"), ("hindi", "hi"), ("marathi", "mr")];

/// One download or one voice at a time.
static TURN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Voice {
    person: &'static str,
    language: &'static str,
    code: &'static str,
}

/// `charvi_marathi` is Charvi, who speaks Marathi.
pub fn find(id: &str) -> Option<Voice> {
    let (person, language) = id.split_once('_')?;
    let person = PEOPLE.iter().find(|p| p.0 == person)?.0;
    let (language, code) = *LANGUAGES.iter().find(|l| l.0 == language)?;
    Some(Voice { person, language, code })
}

pub fn list(ready: bool) -> Vec<Value> {
    let voice = |language: &str, (person, sounds): &(&str, &str)| json!({"id": format!("{person}_{language}"), "name": crate::voice::name(person), "language": language, "sounds": sounds, "credit": null, "ready": ready});
    LANGUAGES.iter().flat_map(|(language, _)| PEOPLE.iter().map(move |p| voice(language, p))).collect()
}

/// Hindi or Marathi in English letters is read as English, which sounds wrong. These words give it away.
const TELLTALE: [&str; 36] = [
    "hai", "hain", "aap", "aapka", "aapki", "aapke", "apna", "apni", "apne", "nahi", "nahin", "kya", "kyun", "ke", "ki", "ka", "ko", "mein", "aur", "hum", "yeh", "bahut", "karo", "kijiye",
    "raha", "rahe", "wala", "aahe", "ahe", "ani", "aani", "tumcha", "tumchya", "amhi", "aamhi", "kara",
];

fn devanagari(c: char) -> bool {
    ('\u{900}'..='\u{97f}').contains(&c)
}

fn check(text: &str) -> Result<()> {
    if text.is_empty() || text.chars().count() > MAX_CHARS {
        return Err(AppError::bad(format!("Write 1 to {MAX_CHARS} characters for the voice to say")));
    }
    let lower = text.to_lowercase();
    let found = lower.split(|c: char| !c.is_alphabetic()).filter(|w| TELLTALE.contains(w)).count();
    if !text.chars().any(devanagari) && found >= 2 {
        return Err(AppError::bad("Write the Hindi or Marathi words in their own letters, and only the English words in English letters: “आपका brand सबसे अलग दिखेगा” instead of “Aapka brand sabse alag dikhega”. In English letters the voice would say them wrongly."));
    }
    Ok(())
}

impl Voice {
    pub fn source(self) -> Source {
        Source {
            origin: format!("Mithi v2, voice {} ({})", crate::voice::name(self.person), crate::voice::name(self.language)),
            licence: "Free to use, also for business (made with a model under Apache 2.0)".into(),
            made_with_ai: true,
        }
    }
}

fn folder(engine: &Engine) -> PathBuf {
    engine.folders.data.join("voice-maker")
}

fn python(folder: &Path) -> PathBuf {
    if cfg!(windows) { folder.join("env/Scripts/python.exe") } else { folder.join("env/bin/python") }
}

fn there(folder: &Path) -> bool {
    std::fs::read_to_string(folder.join(DONE)).is_ok_and(|had| had == LIBRARIES) && python(folder).exists() && FILES.iter().all(|f| models::whole(&folder.join("model").join(f.0), f.2))
}

/// Run a program to its end. If the person stops waiting, it stops too.
async fn run(mut command: Command, say: Option<&str>, limit: Duration, what: &str) -> Result<()> {
    command.stdin(if say.is_some() { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::null()).stderr(Stdio::piped()).kill_on_drop(true);
    let mut child = command.spawn()?;
    if let (Some(mut to), Some(text)) = (child.stdin.take(), say) {
        // a program that has already stopped says why below
        let _ = to.write_all(text.as_bytes()).await;
    }
    let done = tokio::time::timeout(limit, child.wait_with_output()).await;
    let done = done.map_err(|_| AppError::internal(format!("{what} took longer than {} minutes, so it was stopped", limit.as_secs() / 60)))??;
    if done.status.success() {
        return Ok(());
    }
    let log = String::from_utf8_lossy(&done.stderr);
    let why = log.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("no reason given").trim();
    Err(AppError::internal(format!("{what} failed: {why}")))
}

impl Engine {
    pub fn has_indian_voices(&self) -> bool {
        there(&folder(self))
    }

    /// Download the voices. Every open browser sees how far it is.
    pub async fn get_indian_voices(self: &Arc<Self>) -> Result<()> {
        let _turn = TURN.lock().await;
        let folder = folder(self);
        if there(&folder) {
            return Ok(());
        }
        self.room_for(ROOM, "the Indian voices")?;
        let working = self.working("Downloading the Indian voices", false);
        let uv = self.uv(&folder).await?;
        // the files are about a quarter of the time, the libraries the rest
        let all: u64 = FILES.iter().map(|f| f.2).sum();
        let mut done = 0;
        for (name, sha256, bytes) in FILES {
            let path = folder.join("model").join(name);
            if !models::whole(&path, bytes) {
                self.save_file(&File { name, from: &format!("{MODEL}{name}"), sha256, bytes }, &path, |_| {}).await?;
            }
            done += bytes;
            working.at(done as f64 / all as f64 * 0.25);
        }
        let list = folder.join("requirements.txt");
        std::fs::write(&list, LIBRARIES)?;
        let uv = |arguments: &[&str]| {
            let mut command = Command::new(&uv);
            // everything stays in this folder, and nothing of the person's own Python setup is used
            command.current_dir(&folder).env("UV_PYTHON_INSTALL_DIR", folder.join("python")).env("UV_CACHE_DIR", folder.join("cache")).env("UV_NO_CONFIG", "1").env("UV_HTTP_TIMEOUT", "900").args(arguments);
            command
        };
        run(uv(&["venv", "--quiet", "--clear", "--managed-python", "--python", PYTHON, "env"]), None, INSTALL_LIMIT, "Getting Python for the voices").await?;
        working.at(0.35);
        let place = python(&folder);
        let install = uv(&["pip", "install", "--quiet", "--torch-backend", "cpu", "--requirements", &list.to_string_lossy(), "--python", &place.to_string_lossy()]);
        run(install, None, INSTALL_LIMIT, "Getting the libraries for the voices").await?;
        // the packed copies aren't needed again
        let _ = std::fs::remove_dir_all(folder.join("cache"));
        std::fs::write(folder.join(DONE), LIBRARIES)?;
        Ok(())
    }

    /// uv, from this computer or downloaded.
    async fn uv(&self, folder: &Path) -> Result<PathBuf> {
        let ours = folder.join("app").join("uv");
        if let Some(known) = programs::find("uv").or_else(|| ours.is_file().then(|| ours.clone())) {
            return Ok(known);
        }
        let system = (std::env::consts::OS, std::env::consts::ARCH);
        let (_, _, name, sha256, bytes) = UV.into_iter().find(|u| (u.0, u.1) == system).ok_or_else(|| AppError::bad("The voices need uv, a free program. Get it from https://docs.astral.sh/uv/, then try again."))?;
        let packed = folder.join("app").join(name);
        self.save_file(&File { name, from: &format!("{UV_FROM}{name}"), sha256, bytes }, &packed, |_| {}).await?;
        let files = models::unpack(&std::fs::read(&packed)?)?;
        let program = files.into_iter().find(|f| f.0 == "uv").ok_or_else(|| AppError::internal("uv was not in its own package"))?;
        crate::files::replace(&ours, &program.1)?;
        std::fs::remove_file(&packed)?;
        #[cfg(unix)]
        std::fs::set_permissions(&ours, std::os::unix::fs::PermissionsExt::from_mode(0o755))?;
        Ok(ours)
    }

    /// Speak `text` into a new WAV file.
    pub async fn speak_indian(&self, text: &str, voice: Voice, out: &Path) -> Result<()> {
        let text = text.trim();
        check(text)?;
        let folder = folder(self);
        if !there(&folder) {
            return Err(AppError::bad("The Hindi, Marathi and Hinglish voices aren't on this computer yet. Only the person can download them: in the Editor, open Voice and press Download the Indian voices."));
        }
        let _turn = TURN.lock().await;
        let script = folder.join("speak.py");
        crate::files::replace(&script, SPEAK.as_bytes())?;
        let mut command = Command::new(python(&folder));
        command.arg(&script).arg(folder.join("model")).args([voice.code, voice.person]).arg(out).current_dir(&folder);
        // it has everything it needs, and never goes online
        command.env("HF_HUB_OFFLINE", "1").env("PYTHONNOUSERSITE", "1").env_remove("PYTHONPATH").env_remove("PYTHONHOME");
        let result = run(command, Some(text), TIME_LIMIT, "The voice").await;
        if result.is_err() || !out.is_file() {
            let _ = tokio::fs::remove_file(out).await;
            return result.and(Err(AppError::internal("The voice made no sound")));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_people_speak_three_languages() {
        let all = list(true);
        assert_eq!(all.len(), 30);
        assert!(all.iter().all(|v| find(v["id"].as_str().unwrap()).is_some()));
        let voice = find("charvi_marathi").unwrap();
        assert_eq!((voice.person, voice.code), ("charvi", "mr"));
        assert_eq!(find("siddhant_hinglish").unwrap().code, "hi");
        assert!(voice.source().origin.contains("Charvi (Marathi)"));
        // the English voices keep their names, which may have the same mark in them
        assert!(["bill_boerst", "alba", "charvi", "charvi_tamil", ""].iter().all(|id| find(id).is_none()));
    }

    #[test]
    fn hindi_in_english_letters_is_sent_back() {
        for good in ["आपका brand सबसे अलग दिखेगा", "Your brand deserves to be remembered.", "आजच सुरुवात करा!", "The key is in the car."] {
            assert!(check(good).is_ok(), "{good}");
        }
        for bad in ["Aapka brand aur aapki kahani", "Yeh product bahut accha hai", "Tumcha brand khup chhan aahe", "", &"क".repeat(5001)] {
            assert!(check(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn every_library_has_one_version() {
        let lines: Vec<&str> = LIBRARIES.lines().filter(|l| !l.trim().is_empty()).collect();
        assert!(lines.len() > 50 && lines.iter().all(|l| l.contains("==") || l.contains(" @ https://github.com/explosion/")), "{lines:?}");
    }
}
