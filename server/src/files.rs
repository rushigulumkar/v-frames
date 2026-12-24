//! Small files that must survive a crash: written beside the old one first, and never thrown away
//! because they can't be read.

use std::io::Write;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::error::{AppError, Result};

/// Replace the file in one step, so a crash leaves the old one or the new one, never half of one.
pub fn save(path: &Path, value: &impl Serialize) -> Result<()> {
    let bytes = serde_json::to_vec_pretty(value).map_err(AppError::internal)?;
    replace(path, &bytes)
}

/// [`save`] for bytes. They have to be on the disk before the old file goes, or a power cut could
/// leave an empty one.
pub fn replace(path: &Path, bytes: &[u8]) -> Result<()> {
    let draft = beside(path, "new");
    let written = std::fs::File::create(&draft).and_then(|mut file| file.write_all(bytes).and_then(|()| file.sync_all())).and_then(|()| std::fs::rename(&draft, path));
    Ok(written.inspect_err(|_| drop(std::fs::remove_file(&draft)))?)
}

/// What the file holds, or nothing when there is none yet. A damaged file is kept under another
/// name, because it may only need a small repair by hand.
pub fn read<T: DeserializeOwned>(path: &Path) -> Option<T> {
    let bytes = std::fs::read(path).ok()?;
    match serde_json::from_slice(&bytes) {
        Ok(value) => Some(value),
        Err(e) => {
            let seconds = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
            let kept = beside(path, &format!("broken-{seconds}"));
            eprintln!("{} could not be read ({e}). It is kept as {}", path.display(), kept.display());
            let _ = std::fs::rename(path, kept);
            None
        }
    }
}

/// `Reel.json` becomes `Reel.json.new`, an ending no list of projects or chats looks for.
fn beside(path: &Path, ending: &str) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".");
    name.push(ending);
    path.with_file_name(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_damaged_file_is_kept() {
        let dir = std::env::temp_dir().join(format!("vframes-files-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("My reel.v2.json");
        assert_eq!(read::<Vec<u8>>(&file), None);
        save(&file, &vec![1, 2]).unwrap();
        save(&file, &vec![1, 2, 3]).unwrap();
        assert_eq!(read(&file), Some(vec![1, 2, 3]));
        std::fs::write(&file, "[1, 2").unwrap();
        assert_eq!(read::<Vec<u8>>(&file), None);
        let left: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into()).collect();
        assert!(left.len() == 1 && left[0].starts_with("My reel.v2.json.broken-"), "{left:?}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
