//! Which engine commands a person's browser and an AI tool may run.
//!
//! An AI tool only gets commands that undo can take back. It can't read or write files, download
//! anything, change preferences or export.

const EDIT_GROUPS: &[&str] = &[
    "captions", "clip", "effects", "essentialSound", "graphics", "lumetri", "markers", "masks",
    "mixer", "sequence", "timeline", "transcript",
];

/// Words in a command's name that mean files, downloads, stored presets or live recording.
const NOT_EDITS: &[&str] = &[
    "close", "download", "export", "fromfile", "import", "model", "open", "preset", "record", "renderfiles",
];

/// Commands that start background work instead of making an edit.
const BACKGROUND: &[&str] = &["clip.generateAudioWaveform", "transcript.generate"];

/// Commands the web app may run directly. Everything that edits goes through the edit route instead.
const BROWSER: &[&str] = &[
    "edit.redo", "edit.undo", "effects.list", "jobs.cancel", "playhead.set", "transcript.downloadModel", "transcript.models",
];

/// An edit that is one undoable change to the open project.
pub fn is_edit(id: &str) -> bool {
    let Some((group, action)) = id.split_once('.') else { return false };
    let action = action.to_ascii_lowercase();
    // closing a gap is an edit; closing a sequence is not
    let named_otherwise = action != "closegap" && NOT_EDITS.iter().any(|word| action.contains(word));
    EDIT_GROUPS.contains(&group) && !BACKGROUND.contains(&id) && !named_otherwise
}

pub fn browser_may_run(id: &str) -> bool {
    BROWSER.contains(&id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edits_are_allowed() {
        for id in ["timeline.place", "timeline.trim", "effects.setParam", "graphics.newText", "transcript.removePauses", "clip.speedDuration", "essentialSound.generateDucking", "sequence.closeGap"] {
            assert!(is_edit(id), "{id}");
        }
    }

    #[test]
    fn files_downloads_and_undo_are_not_edits() {
        for id in [
            "file.open", "file.exportMedia", "captions.export", "captions.import", "transcript.downloadModel",
            "transcript.removeModel", "transcript.generate", "edit.undo", "prefs.set", "graphics.newFromFile", "sequence.close", "app.quit", "nonsense",
        ] {
            assert!(!is_edit(id), "{id}");
        }
    }

    #[test]
    fn the_browser_cannot_reach_files_through_commands() {
        for id in ["file.open", "file.saveAs", "file.import", "prefs.set", "lumetri.exportCube", "timeline.place"] {
            assert!(!browser_may_run(id), "{id}");
        }
        assert!(browser_may_run("edit.undo"));
    }
}
