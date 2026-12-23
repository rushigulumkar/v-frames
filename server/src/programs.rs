//! Finding other programs on this computer: Claude Code, Codex, Antigravity and Pocket TTS.

use std::path::PathBuf;

/// The full path of a program on PATH.
pub fn find(name: &str) -> Option<PathBuf> {
    let endings: &[&str] = if cfg!(windows) { &[".exe", ".cmd"] } else { &[""] };
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .flat_map(|dir| endings.iter().map(move |end| dir.join(format!("{name}{end}"))))
        .find(|file| file.is_file())
}
