//! Finding other programs on this computer: Claude Code, Codex, Antigravity and Pocket TTS.

use std::path::PathBuf;

/// The full path of a program on PATH, or in the folder where Claude Code, uv and pipx put theirs
/// on every system: a terminal opened before the install doesn't have it on PATH yet.
pub fn find(name: &str) -> Option<PathBuf> {
    let endings: &[&str] = if cfg!(windows) { &[".exe", ".cmd"] } else { &[""] };
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .chain(std::env::home_dir().map(|home| home.join(".local").join("bin")))
        .flat_map(|dir| endings.iter().map(move |end| dir.join(format!("{name}{end}"))))
        .find(|file| file.is_file())
}
