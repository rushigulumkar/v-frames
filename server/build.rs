//! Packs the skills in `../skills` and the design materials in `assets` into the server, so both are
//! there wherever it runs.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::{env, fs};

fn main() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../skills");
    println!("cargo:rerun-if-changed={}", folder.display());
    let mut files: Vec<PathBuf> = fs::read_dir(&folder)
        .expect("the skills folder is next to the server folder")
        .filter_map(|entry| Some(entry.ok()?.path().join("SKILL.md")))
        .filter(|file| file.is_file())
        .collect();
    files.sort();
    let mut list = String::from("&[\n");
    for file in files {
        println!("cargo:rerun-if-changed={}", file.display());
        let file = file.canonicalize().expect("the skill was just found");
        writeln!(list, "    include_str!({:?}),", file.display().to_string()).expect("writing to memory works");
    }
    list.push(']');
    let out = env::var("OUT_DIR").expect("cargo sets OUT_DIR");
    fs::write(Path::new(&out).join("skills.rs"), list).expect("the build folder can be written");
    fs::write(Path::new(&out).join("assets.rs"), assets()).expect("the build folder can be written");
}

/// Every design material with its path, in order of the path.
fn assets() -> String {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    println!("cargo:rerun-if-changed={}", folder.display());
    let mut files = Vec::new();
    for sub in ["art", "fonts", "gradients", "icons", "solid", "textures"] {
        println!("cargo:rerun-if-changed={}", folder.join(sub).display());
        for entry in fs::read_dir(folder.join(sub)).expect("the design materials are there").flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if !name.ends_with(".txt") {
                files.push(format!("{sub}/{name}"));
            }
        }
    }
    files.sort();
    let mut list = String::from("&[\n");
    for file in files {
        writeln!(list, "    ({file:?}, include_bytes!({:?})),", folder.join(&file).display().to_string()).expect("writing to memory works");
    }
    list.push(']');
    list
}
