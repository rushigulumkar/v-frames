//! Voices for Hindi, Marathi and Hinglish, on this computer. With a strong NVIDIA card in Linux it is
//! Maya 2 Native, kept in 8 bits so that it needs 5 GB of the card instead of 8. Every other computer
//! gets Mithi v2, a small model with the same ten people that runs on the processor alone.
//! The person downloads them with one button. Their programs live in a Python of their own inside the
//! data folder, so nothing else on the computer changes.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};

use crate::engine::Engine;
use crate::error::{AppError, Result};
use crate::maker;
use crate::models::{self, File};
use crate::notes::Source;
use crate::programs;

/// What is written once everything is there: another list of libraries means another download.
const DONE: &str = "ready.txt";
const PYTHON: &str = "3.12";
const INSTALL_LIMIT: Duration = Duration::from_secs(4 * 3600);
const START_LIMIT: Duration = Duration::from_secs(240);
const TIME_LIMIT: Duration = Duration::from_secs(900);
const MAX_CHARS: usize = 5000;

/// Place in the folder, address without the name, fingerprint, bytes.
type Part = (&'static str, &'static str, &'static str, u64);

const MITHI_FROM: &str = "https://huggingface.co/Oomni/mithi-v2-flash/resolve/1fc0dd68496a2483508ec764d310146c41ff90be/";
const MAYA_FROM: &str = "https://huggingface.co/maya-research/maya2-native/resolve/87a83efdd6551e038246b6b37836a6264713eec3/";
const MIMI_FROM: &str = "https://huggingface.co/kyutai/mimi/resolve/89091b3e466eb6a9d11e537bf26b144f194978f7/";
const ECAPA_FROM: &str = "https://huggingface.co/speechbrain/spkrec-ecapa-voxceleb/resolve/0f99f2d0ebe89ac095bcc5903c4dd8f72b367286/";

/// A model with the program that runs it.
struct Model {
    name: &'static str,
    folder: &'static str,
    licence: &'static str,
    /// The program's file and what is in it.
    script: (&'static str, &'static str),
    /// Every library with its version, none of them younger than two weeks when they were tried.
    libraries: &'static str,
    /// Which build of the libraries: for the processor, or for NVIDIA cards.
    build: &'static str,
    files: &'static [Part],
    /// Needed only until the small file is made from them.
    big: &'static [Part],
    /// The most it takes on the disk while it is installed, and what stays, in GB.
    room: (u64, u64),
}

const MITHI: Model = Model {
    name: "Mithi v2",
    folder: "mithi",
    licence: "Apache 2.0",
    script: ("speak.py", include_str!("../assets/voices/speak.py")),
    libraries: include_str!("../assets/voices/mithi.txt"),
    build: "cpu",
    files: MITHI_FILES,
    big: &[],
    room: (4, 2),
};
const MAYA: Model = Model {
    name: "Maya 2 Native",
    folder: "maya",
    licence: "Apache 2.0, with the sound decoder Mimi by Kyutai under CC BY 4.0",
    script: ("maya8.py", include_str!("../assets/voices/maya8.py")),
    libraries: include_str!("../assets/voices/maya.txt"),
    build: "cu128",
    files: MAYA_FILES,
    big: MAYA_BIG,
    room: (22, 11),
};
/// What the small file must have at least: a broken one is made again.
const PACKED: u64 = 3_000_000_000;
/// In MB. Maya 2 takes 4.9 GB of the card, and the screen needs some too.
const STRONG: u64 = 5_900;

const MITHI_FILES: &[Part] = &[
    ("model/LICENSE", MITHI_FROM, "c71d239df91726fc519c6eb72d318ec65820627232b2f796219e87dcf35d0ab4", 11_357),
    ("model/run.py", MITHI_FROM, "e36d7d5381d6e5b82f99cfadf05ee1848027dbcf503c6d2ca3443769f5e429ec", 356_050),
    ("model/config.json", MITHI_FROM, "d8fb1c38620ae5c334149fe62f82e39525ac3fbb7155d63fe6ff34a55f775f95", 3_812),
    ("model/decoder.safetensors", MITHI_FROM, "ac23543e42b771a985dd835faff45549e798cdce6893675681f9f0a872478cf8", 117_901_964),
    ("model/voices.safetensors", MITHI_FROM, "8d0fac38a44762260e2177c188328659fc06c549bd3ff1064ea978d050c6c37f", 2_611_992),
    ("model/writer.safetensors", MITHI_FROM, "b64ad7c92e8bfe66797f519ad508532a6a314edb51e2c1cc08003d84ea486562", 37_711_456),
    ("model/README.md", MITHI_FROM, "61755b174acf7312ae7d4f9f3605733b6cdef9968e53163f2ed9eb98cfee36d0", 6_308),
    ("model/indic_encoder/config.json", MITHI_FROM, "4b750e58ef4f52e4fe7c218243af6ba0e3ebf65bb0bb2f76c316fd113a69db3e", 763),
    ("model/indic_encoder/model.safetensors", MITHI_FROM, "839472b327c09e1d68d235c654e20e1ebe9d0101f41b9bc22f31fe9032f6ff9c", 42_628_896),
    ("model/indic_encoder/old2new.npy", MITHI_FROM, "5aafbba764e27ff63fad04dbb5a297cc00fb01cb63b29a0efcd4a532a8d3aa54", 1_600_128),
    ("model/indic_encoder/spiece.model", MITHI_FROM, "3a1173c2b6e144a02c001e289a05b5dbefddf247c50d4dcf42633158b2968fcb", 5_646_064),
];
const MAYA_FILES: &[Part] = &[
    ("model/LICENSE", MAYA_FROM, "bb28c48e3e078166e91cfc2b6db7ffebb8a0973b9e23b3df060561292d8d69ec", 10_140),
    ("model/config.json", MAYA_FROM, "3d87f7e5f7685c583cd443ea0437048927481fe5d12fb87b6b228673bd71547b", 331),
    ("model/maya3_config.json", MAYA_FROM, "aef4ccad45b0caa6c7cb369736075ce136185e1876e15a1d77ac289eb7365601", 1_333),
    ("model/backbone/config.json", MAYA_FROM, "104821897c76516d4a98b9849481fc50d474615fe9d14bd0a99626fb5e694633", 1_418),
    ("model/backbone/generation_config.json", MAYA_FROM, "6174fe0d3a484e4f840d038b58d65c6b5808f55c5615ffe24721ec10f0e2e215", 165),
    ("model/backbone/tokenizer.json", MAYA_FROM, "26c51f9b772f9084ed6bdeabc44b7c15397c12966bfa3e1c09b025e82f4fdbaf", 16_103_051),
    ("model/backbone/tokenizer_config.json", MAYA_FROM, "b531fa1efcc8785538d9f20d40a4510b58632a35df594af1a7c96c5fe2606a3a", 159),
    ("model/voices/voices.json", MAYA_FROM, "cf6a751c7a80076f872f16636860ff2756e8cad42face77256c78b3ade5316ac", 6_013),
    ("mimi/config.json", MIMI_FROM, "aca6f44b04f7bc2e7466b71597d2d51e463ed1cf3cd7025d8848595580546c36", 1_117),
    ("mimi/model.safetensors", MIMI_FROM, "bac7e85083dcded655d24eaadde7e6eea34c0da1b35fa2d284e641bd2b942a5e", 384_649_828),
    ("mimi/preprocessor_config.json", MIMI_FROM, "fcb3805e597e786d4067706e602f6688524640f8d3396790e2e09b5942fcbdfb", 234),
    ("ecapa/embedding_model.ckpt", ECAPA_FROM, "0575cb64845e6b9a10db9bcb74d5ac32b326b8dc90352671d345e2ee3d0126a2", 83_316_686),
];
const MAYA_BIG: &[Part] = &[
    ("model/model.safetensors.index.json", MAYA_FROM, "cf4d4ba9d5a19552bb88592d268992b7d31ddbc922c96324954292b993acb85a", 56_957),
    ("model/model-00001-of-00002.safetensors", MAYA_FROM, "a6f3488abb925ec758a3e6908ffa105f4b2db93662e1471be6819111196c7f8c", 5_000_017_272),
    ("model/model-00002-of-00002.safetensors", MAYA_FROM, "5e3bfab00767a3035a93f527c6021e7ab01988d63ddf137ccbf1edb13e4d75d2", 4_862_496),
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

/// Names such as VisionWrapper are clearer as two words, and without the w that nobody says.
fn spoken(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    let mut before = ' ';
    for c in text.chars() {
        if before.is_ascii_lowercase() && c.is_ascii_uppercase() {
            out.push(' ');
        }
        out.push(c);
        before = c;
    }
    let mut before = ' ';
    let mut letters = out.chars().peekable();
    let mut said = String::with_capacity(out.len());
    while let Some(c) = letters.next() {
        if !before.is_alphanumeric() && matches!((c, letters.peek()), ('W' | 'w', Some('r'))) {
            letters.next();
            said.push(if c == 'W' { 'R' } else { 'r' });
        } else {
            said.push(c);
        }
        before = c;
    }
    said
}

fn check(text: &str) -> Result<()> {
    if text.is_empty() || text.chars().count() > MAX_CHARS {
        return Err(AppError::bad(format!("Write 1 to {MAX_CHARS} characters for the voice to say")));
    }
    Ok(())
}

/// Only Maya 2 reads Hindi in English letters well. Marathi was not tried that way.
fn check_letters(text: &str) -> Result<()> {
    let lower = text.to_lowercase();
    let found = lower.split(|c: char| !c.is_alphabetic()).filter(|w| TELLTALE.contains(w)).count();
    if !text.chars().any(devanagari) && found >= 2 {
        return Err(AppError::bad("Write the Hindi or Marathi words in their own letters, and only the English words in English letters: “आपका brand सबसे अलग दिखेगा” instead of “Aapka brand sabse alag dikhega”. In English letters the voice would say them wrongly."));
    }
    Ok(())
}

impl Voice {
    fn source(self, model: &Model) -> Source {
        Source {
            origin: format!("{}, voice {} ({})", model.name, crate::voice::name(self.person), crate::voice::name(self.language)),
            licence: format!("Free to use, also for business (made with a model under {})", model.licence),
            made_with_ai: true,
        }
    }
}

/// The voice in a note about a material, such as `Charvi (Hindi)`.
pub fn named(origin: &str) -> Option<&str> {
    [&MAYA, &MITHI].iter().find_map(|m| origin.strip_prefix(m.name)?.strip_prefix(", voice "))
}

impl Model {
    fn place(&self, engine: &Engine) -> PathBuf {
        engine.folders.data.join("voice-maker").join(self.folder)
    }

    fn there(&self, folder: &Path) -> bool {
        let packed = self.big.is_empty() || folder.join("model/model.pt").metadata().is_ok_and(|m| m.len() >= PACKED);
        packed && std::fs::read_to_string(folder.join(DONE)).is_ok_and(|had| had == self.libraries) && python(folder).exists() && self.files.iter().all(|f| models::whole(&folder.join(f.0), f.3))
    }

    /// Its program, which has everything it needs and never goes online.
    fn program(&self, folder: &Path) -> Result<Command> {
        let script = folder.join(self.script.0);
        crate::files::replace(&script, self.script.1.as_bytes())?;
        let mut command = Command::new(python(folder));
        command.arg("-u").arg(script).current_dir(folder).kill_on_drop(true);
        command.env("HF_HUB_OFFLINE", "1").env("HF_HOME", folder.join("cache")).env("MAYA3_MIMI_DIR", folder.join("mimi")).env("MAYA3_ECAPA_DIR", folder.join("ecapa"));
        command.env("PYTHONNOUSERSITE", "1").env_remove("PYTHONPATH").env_remove("PYTHONHOME");
        Ok(command)
    }
}

fn python(folder: &Path) -> PathBuf {
    if cfg!(windows) { folder.join("env/Scripts/python.exe") } else { folder.join("env/bin/python") }
}

/// Whether the first NVIDIA card has room for Maya 2. Its engine runs in Linux only.
async fn strong() -> bool {
    static KNOWN: tokio::sync::OnceCell<bool> = tokio::sync::OnceCell::const_new();
    let ask = || async {
        if std::env::consts::OS != "linux" || std::env::consts::ARCH != "x86_64" {
            return false;
        }
        let asked = Command::new("nvidia-smi").args(["--query-gpu=memory.total", "--format=csv,noheader,nounits"]).stdin(Stdio::null()).kill_on_drop(true).output();
        let Ok(Ok(said)) = tokio::time::timeout(Duration::from_secs(10), asked).await else { return false };
        String::from_utf8_lossy(&said.stdout).lines().next().and_then(|l| l.trim().parse::<u64>().ok()).is_some_and(|mb| mb >= STRONG)
    };
    *KNOWN.get_or_init(ask).await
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
    Err(AppError::internal(format!("{what} failed: {}", last_line(&String::from_utf8_lossy(&done.stderr)))))
}

fn last_line(log: &str) -> &str {
    log.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("no reason given").trim()
}

/// Maya 2 while it is loaded. Dropping it stops it and frees the graphics card.
pub struct Speaker {
    child: Child,
    say: ChildStdin,
    answers: Lines<BufReader<ChildStdout>>,
    log: PathBuf,
    pub used: Instant,
}

impl Speaker {
    async fn start(folder: &Path) -> Result<Self> {
        let log = folder.join("last-run.log");
        let mut command = MAYA.program(folder)?;
        command.arg("speak").arg(folder.join("model")).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(std::fs::File::create(&log)?);
        let mut child = command.spawn()?;
        let (Some(say), Some(from)) = (child.stdin.take(), child.stdout.take()) else { return Err(AppError::internal("The voice could not start")) };
        let mut speaker = Self { child, say, answers: BufReader::new(from).lines(), log, used: Instant::now() };
        speaker.answer(START_LIMIT).await?;
        Ok(speaker)
    }

    async fn answer(&mut self, limit: Duration) -> Result<()> {
        let line = tokio::time::timeout(limit, self.answers.next_line()).await.map_err(|_| AppError::internal("The voice took too long, so it was stopped"))??;
        let Some(line) = line else {
            let log = String::from_utf8_lossy(&std::fs::read(&self.log).unwrap_or_default()).to_string();
            let why = last_line(&log);
            if why.to_lowercase().contains("out of memory") {
                return Err(AppError::internal("The graphics card has too little free memory for the voice. Close other programs that use it, then try again."));
            }
            return Err(AppError::internal(format!("The voice stopped: {why}")));
        };
        let said: Value = serde_json::from_str(&line).unwrap_or_default();
        said["error"].as_str().map_or(Ok(()), |why| Err(AppError::internal(format!("The voice could not say this: {why}"))))
    }

    pub async fn stop(mut self) {
        // wait for its end: only then is the graphics memory free
        let _ = self.child.kill().await;
    }

    pub fn end(&mut self) {
        let _ = self.child.start_kill();
    }
}

impl Engine {
    /// The model that would speak now: the better one, where it is installed.
    async fn indian_model(&self) -> Option<&'static Model> {
        let mut choice = if strong().await { vec![&MAYA, &MITHI] } else { vec![&MITHI] };
        choice.retain(|m| m.there(&m.place(self)));
        choice.first().copied()
    }

    /// Whether the voices are here, and what a download would bring.
    pub async fn indian_voices(&self) -> Value {
        let now = self.indian_model().await;
        let best = if strong().await { &MAYA } else { &MITHI };
        json!({"ready": now.is_some(), "model": now.map(|m| m.name), "best": best.name, "gb": best.room.1, "better": now.is_some_and(|m| m.name != best.name)})
    }

    /// Download the voices that suit this computer. Every open browser sees how far it is.
    pub async fn get_indian_voices(self: &Arc<Self>) -> Result<()> {
        let _turn = TURN.lock().await;
        let model = if strong().await { &MAYA } else { &MITHI };
        let folder = model.place(self);
        if model.there(&folder) {
            return Ok(());
        }
        self.room_for(model.room.0 * 1_000_000_000, "the Indian voices")?;
        std::fs::create_dir_all(&folder)?;
        let working = self.working(format!("Downloading the Indian voices ({})", model.name), false);
        let uv = self.uv(&folder).await?;
        let packed = folder.join("model/model.pt");
        let done = packed.metadata().is_ok_and(|m| m.len() >= PACKED);
        let files: Vec<&Part> = model.files.iter().chain(if done { &[] } else { model.big }).collect();
        // about half of the time goes into the files, the rest into the libraries
        let all: u64 = files.iter().map(|f| f.3).sum();
        let mut got = 0;
        for (place, from, sha256, bytes) in files {
            let path = folder.join(place);
            if models::whole(&path, *bytes) {
                got += bytes;
                continue;
            }
            let name = place.split_once('/').map_or(*place, |p| p.1);
            let file = File { name, from: &format!("{from}{name}"), sha256, bytes: *bytes };
            self.save_file(&file, &path, |more| {
                got += more;
                working.at(got as f64 / all as f64 * 0.5);
            }).await?;
        }
        let list = folder.join("requirements.txt");
        std::fs::write(&list, model.libraries)?;
        let uv = |arguments: &[&str]| {
            let mut command = Command::new(&uv);
            // everything stays in this folder, and nothing of the person's own Python setup is used
            command.current_dir(&folder).env("UV_PYTHON_INSTALL_DIR", folder.join("python")).env("UV_CACHE_DIR", folder.join("cache")).env("UV_NO_CONFIG", "1").env("UV_HTTP_TIMEOUT", "900").env("UV_HTTP_RETRIES", "8").args(arguments);
            command
        };
        run(uv(&["venv", "--quiet", "--clear", "--managed-python", "--python", PYTHON, "env"]), None, INSTALL_LIMIT, "Getting Python for the voices").await?;
        working.at(0.55);
        let place = python(&folder);
        // the NVIDIA parts are on two servers: one that is slow must not stop the other
        let install = uv(&["pip", "install", "--quiet", "--torch-backend", model.build, "--index-strategy", "unsafe-best-match", "--requirements", &list.to_string_lossy(), "--python", &place.to_string_lossy()]);
        run(install, None, INSTALL_LIMIT, "Getting the libraries for the voices").await?;
        working.at(0.9);
        // the packed copies aren't needed again
        let _ = std::fs::remove_dir_all(folder.join("cache"));
        if !model.big.is_empty() && !done {
            let mut pack = model.program(&folder)?;
            pack.arg("pack").arg(folder.join("model"));
            run(pack, None, INSTALL_LIMIT, "Preparing the voices").await?;
        }
        std::fs::write(folder.join(DONE), model.libraries)?;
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

    /// Speak `text` into a new WAV file, and say what to note beside it.
    pub async fn speak_indian(self: &Arc<Self>, text: &str, voice: Voice, out: &Path) -> Result<Source> {
        let text = text.trim();
        check(text)?;
        let Some(model) = self.indian_model().await else {
            return Err(AppError::bad("The Hindi, Marathi and Hinglish voices aren't on this computer yet. Only the person can download them: in the Editor, open Voice, choose the language and press Download the Indian voices."));
        };
        if model.big.is_empty() || voice.code == "mr" {
            check_letters(text)?;
        }
        let text = &spoken(text);
        let result = if model.big.is_empty() { self.speak_light(text, voice, out).await } else { self.speak_strong(text, voice, out).await };
        if result.is_err() || !out.is_file() {
            let _ = tokio::fs::remove_file(out).await;
            result?;
            return Err(AppError::internal("The voice made no sound"));
        }
        Ok(voice.source(model))
    }

    async fn speak_light(&self, text: &str, voice: Voice, out: &Path) -> Result<()> {
        let _turn = TURN.lock().await;
        let folder = MITHI.place(self);
        let mut command = MITHI.program(&folder)?;
        command.arg(folder.join("model")).args([voice.code, voice.person]).arg(out);
        run(command, Some(text), TIME_LIMIT, "The voice").await
    }

    async fn speak_strong(self: &Arc<Self>, text: &str, voice: Voice, out: &Path) -> Result<()> {
        let mut card = self.maker.hold().await;
        if self.with(maker::exporting).await? {
            return Err(AppError::busy("An export is running, and it needs the graphics card. Make the voiceover when it is finished."));
        }
        // Taken out while it works: if the person stops waiting, this is dropped, and the work stops too.
        let still_there = card.voice.take().and_then(|mut s| s.child.try_wait().is_ok_and(|end| end.is_none()).then_some(s));
        let mut speaker = match still_there {
            Some(speaker) => speaker,
            None => {
                card.stop().await;
                Speaker::start(&MAYA.place(self)).await?
            }
        };
        let job = json!({"text": text, "language": voice.code, "voice": crate::voice::name(voice.person), "out": out});
        speaker.say.write_all(format!("{job}\n").as_bytes()).await?;
        speaker.answer(TIME_LIMIT).await?;
        speaker.used = Instant::now();
        card.voice = Some(speaker);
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
        for (model, name) in [(&MAYA, "Maya 2 Native"), (&MITHI, "Mithi v2")] {
            let origin = voice.source(model).origin;
            assert_eq!((model.name, named(&origin)), (name, Some("Charvi (Marathi)")), "{origin}");
        }
        assert_eq!(named("Pocket TTS, voice Alba"), None);
        // the English voices keep their names, which may have the same mark in them
        assert!(["bill_boerst", "alba", "charvi", "charvi_tamil", ""].iter().all(|id| find(id).is_none()));
    }

    #[test]
    fn hindi_in_english_letters_is_sent_back() {
        for good in ["आपका brand सबसे अलग दिखेगा", "Your brand deserves to be remembered.", "आजच सुरुवात करा!", "The key is in the car."] {
            assert!(check(good).is_ok() && check_letters(good).is_ok(), "{good}");
        }
        for bad in ["Aapka brand aur aapki kahani", "Yeh product bahut accha hai", "Tumcha brand khup chhan aahe"] {
            assert!(check_letters(bad).is_err(), "{bad}");
        }
        assert!(check("").is_err() && check(&"क".repeat(5001)).is_err());
        assert_eq!(spoken("VisionWrapper के साथ, YouTube पर, OTP"), "Vision Rapper के साथ, You Tube पर, OTP");
        assert_eq!(spoken("write, Wrong, WRAP, playwright, w"), "rite, Rong, WRAP, playwright, w");
    }

    #[test]
    fn every_library_has_one_version() {
        for model in [MITHI, MAYA] {
            let lines: Vec<&str> = model.libraries.lines().filter(|l| !l.trim().is_empty()).collect();
            assert!(lines.len() > 50 && lines.iter().all(|l| l.contains("==") || l.contains(" @ https://github.com/")), "{lines:?}");
            assert!(model.files.iter().chain(model.big).all(|f| f.2.len() == 64 && f.1.ends_with('/')));
        }
    }
}
