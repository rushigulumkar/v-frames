//! Packs the skills in `../skills` into the server, so the AI tools can read them anywhere.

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
}
