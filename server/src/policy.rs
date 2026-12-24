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
    "template.install", "template.remove",
];

/// Inputs with which the engine's commands name a file or folder on the computer.
const FILE_INPUTS: &[&str] = &["dir", "file", "files", "path", "paths"];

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

/// Whether an edit's inputs name a file or folder. The engine would read or write it wherever it is,
/// so no edit from a browser or an AI tool may. Look at the inputs the engine really gets: an edit can
/// take them from the results of the edits before it.
pub fn names_a_file(params: &serde_json::Value) -> bool {
    let is_file = |key: &str, value: &serde_json::Value| match value {
        // the path of a mask or shape is a list of points
        serde_json::Value::String(text) if key == "template" => {
            text.contains(['/', '\\']) || text.trim_end().to_ascii_lowercase().ends_with(".fcgt")
        }
        serde_json::Value::String(_) => FILE_INPUTS.contains(&key),
        serde_json::Value::Array(list) => FILE_INPUTS.contains(&key) && list.iter().any(serde_json::Value::is_string),
        _ => false,
    };
    params.as_object().is_some_and(|inputs| inputs.iter().any(|(key, value)| is_file(key, value)))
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
            "transcript.removeModel", "transcript.generate", "graphics.template.install", "graphics.template.remove", "edit.undo", "prefs.set", "graphics.newFromFile", "sequence.close", "app.quit", "nonsense",
        ] {
            assert!(!is_edit(id), "{id}");
        }
    }

    /// If a new version of the engine lets an edit name a file in another way, this fails until
    /// someone has looked at it.
    #[test]
    fn every_input_that_could_be_a_file_is_known() {
        // `folder` is a folder of the effects list; the others are names, web addresses or kinds
        const NO_FILES: &[&str] = &["folder", "mediaName", "url"];
        for command in filmcraft_engine::command_specs().iter().filter(|c| is_edit(c.id)) {
            let inputs = command.params.split('"').skip(1).step_by(2);
            let named: Vec<&str> = inputs.filter(|name| command.params.contains(&format!("\"{name}\":"))).collect();
            for name in named {
                let lower = name.to_lowercase();
                if lower == "dir" || ["directory", "file", "folder", "media", "path", "url"].iter().any(|word| lower.contains(word)) {
                    let known = FILE_INPUTS.contains(&name) || NO_FILES.contains(&name) || lower == "mediatime";
                    assert!(known, "{} has the input {name}: {}", command.id, command.params);
                }
            }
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
