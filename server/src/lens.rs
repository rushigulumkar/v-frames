//! What the camera wrote into a file about itself: its name, the lens and the settings. Phones and
//! cameras write this into videos (QuickTime metadata) and photos (EXIF). Many files lost it on the way.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use serde::Serialize;

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lens {
    pub camera: String,
    pub lens: String,
    /// The focal length as it would be on a full-frame camera, in millimetres.
    pub full_frame: Option<f64>,
    pub focal_length: Option<f64>,
    pub aperture: Option<f64>,
    pub iso: Option<f64>,
    /// How long each picture was exposed, in seconds.
    pub shutter: Option<f64>,
    /// What this lens does to a picture, in plain words.
    pub says: &'static str,
}

/// No honest file needs more for this.
const MOST_BYTES: u64 = 4 << 20;
const MOST_BOXES: usize = 4000;

pub fn read(path: &Path) -> Option<Lens> {
    let mut file = File::open(path).ok()?;
    let mut head = [0; 12];
    file.read_exact(&mut head).ok()?;
    let mut lens = if &head[4..8] == b"ftyp" && !matches!(&head[8..12], b"heic" | b"heix" | b"mif1" | b"avif") || matches!(&head[4..8], b"moov" | b"mdat" | b"wide" | b"free") {
        from_video(&mut file)?
    } else {
        from_photo(&mut file)?
    };
    lens.says = match lens.full_frame.or(lens.focal_length.filter(|_| lens.camera.is_empty())) {
        Some(mm) if mm < 20.0 => "Ultra-wide: faces near the edges stretch, and rooms look much larger",
        Some(mm) if mm < 35.0 => "Wide: good for places and movement. Keep faces near the middle",
        Some(mm) if mm <= 60.0 => "Normal: close to what the eye sees, good for speech",
        Some(_) => "Long: flattering for faces and products, with a flat background",
        None => "",
    };
    (lens != Lens::default()).then_some(lens)
}

fn number(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0, |all, b| all << 8 | u64::from(*b))
}

/// The boxes between two places of the file: kind, where the content begins and where it ends.
fn boxes(file: &mut File, mut at: u64, end: u64, left: &mut usize) -> Vec<([u8; 4], u64, u64)> {
    let mut found = Vec::new();
    while at + 8 <= end && *left > 0 {
        *left -= 1;
        let mut head = [0; 16];
        if file.seek(SeekFrom::Start(at)).is_err() || file.read_exact(&mut head[..8]).is_err() {
            break;
        }
        let kind = [head[4], head[5], head[6], head[7]];
        let (size, skip) = match number(&head[..4]) {
            0 => (end - at, 8),
            1 if file.read_exact(&mut head[8..]).is_ok() => (number(&head[8..]), 16),
            n => (n, 8),
        };
        if size < skip || size > end - at {
            break;
        }
        found.push((kind, at + skip, at + size));
        at += size;
    }
    found
}

fn from_video(file: &mut File) -> Option<Lens> {
    let end = file.metadata().ok()?.len();
    let mut left = MOST_BOXES;
    let (_, from, to) = boxes(file, 0, end, &mut left).into_iter().find(|b| &b.0 == b"moov")?;
    let mut lens = Lens::default();
    for (kind, from, to) in boxes(file, from, to, &mut left) {
        match &kind {
            b"meta" => keys(file, from, to, &mut lens),
            // the lens is written with the picture track, the camera with the whole file
            b"trak" | b"udta" => {
                for (kind, from, to) in boxes(file, from, to, &mut left) {
                    if &kind == b"meta" {
                        keys(file, from, to, &mut lens);
                    }
                }
            }
            _ => {}
        }
    }
    Some(lens)
}

/// One list of names and one list of values, which point at the names by number.
fn keys(file: &mut File, from: u64, to: u64, lens: &mut Lens) {
    if to - from > MOST_BYTES || file.seek(SeekFrom::Start(from)).is_err() {
        return;
    }
    let mut meta = vec![0; (to - from) as usize];
    if file.read_exact(&mut meta).is_err() {
        return;
    }
    // MP4 files have four more bytes here than QuickTime files
    let inside = if meta.get(8..12) == Some(b"hdlr") { &meta[4..] } else { &meta[..] };
    let mut names: Vec<String> = Vec::new();
    for (kind, content) in parts(inside) {
        if kind == b"keys" && content.len() > 8 {
            names = parts(&content[8..]).map(|(_, name)| String::from_utf8_lossy(name).into_owned()).collect();
        }
    }
    for (_, list) in parts(inside).filter(|(kind, _)| kind == b"ilst") {
        for (index, content) in parts(list) {
            let Some(name) = (number(index) as usize).checked_sub(1).and_then(|i| names.get(i)) else { continue };
            let Some((_, data)) = parts(content).find(|(kind, data)| kind == b"data" && data.len() > 8) else { continue };
            let value = &data[8..];
            let text = match (number(&data[..4]), value.len()) {
                (1, _) => String::from_utf8_lossy(value).trim().to_string(),
                (23, 4) => f32::from_be_bytes([value[0], value[1], value[2], value[3]]).to_string(),
                (21 | 22 | 65..=78, 1..=8) => number(value).to_string(),
                _ => continue,
            };
            take(lens, name, &text);
        }
    }
}

fn parts(bytes: &[u8]) -> impl Iterator<Item = (&[u8], &[u8])> {
    let mut rest = bytes;
    std::iter::from_fn(move || {
        let size = number(rest.get(..4)?) as usize;
        let part = rest.get(..size).filter(|p| p.len() >= 8)?;
        rest = &rest[size..];
        Some((&part[4..8], &part[8..]))
    })
}

fn take(lens: &mut Lens, name: &str, value: &str) {
    let value: String = value.chars().filter(|c| !c.is_control()).take(80).collect();
    match name {
        "com.apple.quicktime.model" | "com.android.model" => lens.camera = value,
        "com.apple.quicktime.camera.lens_model" => lens.lens = value,
        "com.apple.quicktime.camera.focal_length.35mm_equivalent" => lens.full_frame = value.parse().ok().filter(|mm| (1.0..5000.0).contains(mm)),
        _ => {}
    }
}

fn from_photo(file: &mut File) -> Option<Lens> {
    let mut head = Vec::new();
    file.seek(SeekFrom::Start(0)).ok()?;
    file.take(MOST_BYTES).read_to_end(&mut head).ok()?;
    let is_tiff = |b: &[u8]| b.starts_with(b"II*\0") || b.starts_with(b"MM\0*");
    let tiff = if is_tiff(&head) { &head[..] } else { head.windows(10).position(|w| w.starts_with(b"Exif\0\0") && is_tiff(&w[6..])).map(|i| &head[i + 6..])? };
    let big = tiff[0] == b'M';
    let int = |at: usize, len: usize| {
        let bytes = tiff.get(at..at.checked_add(len)?)?;
        Some(if big { number(bytes) } else { number(&bytes.iter().rev().copied().collect::<Vec<_>>()) } as usize)
    };
    let list = |at: usize| -> Vec<(usize, usize, usize, usize)> {
        let count = int(at, 2).unwrap_or(0).min(500);
        (0..count).filter_map(|i| { let e = at + 2 + i * 12; Some((int(e, 2)?, int(e + 2, 2)?, int(e + 4, 4)?, e + 8)) }).collect()
    };
    let text = |(_, _, len, at): (usize, usize, usize, usize)| {
        let from = if len <= 4 { Some(at) } else { int(at, 4) };
        let bytes = from.and_then(|from| tiff.get(from..from.checked_add(len.min(80))?)).unwrap_or_default();
        String::from_utf8_lossy(bytes).chars().filter(|c| !c.is_control()).collect::<String>().trim().to_string()
    };
    let value = |(_, kind, _, at): (usize, usize, usize, usize)| match kind {
        3 => int(at, 2).map(|v| v as f64),
        4 => int(at, 4).map(|v| v as f64),
        5 => {
            let from = int(at, 4)?;
            let (up, down) = (int(from, 4)? as f64, int(from.checked_add(4)?, 4)? as f64);
            (down > 0.0).then(|| (up / down * 1e5).round() / 1e5)
        }
        _ => None,
    };
    let mut lens = Lens::default();
    let main = list(int(4, 4)?);
    let more = main.iter().find(|e| e.0 == 0x8769).and_then(|e| int(e.3, 4)).map(list).unwrap_or_default();
    for e in main.into_iter().chain(more) {
        match e.0 {
            0x0110 => lens.camera = text(e),
            0xA434 => lens.lens = text(e),
            0x920A => lens.focal_length = value(e),
            0xA405 => lens.full_frame = value(e).filter(|mm| *mm > 0.0),
            0x829D => lens.aperture = value(e),
            0x829A => lens.shutter = value(e),
            0x8827 => lens.iso = value(e),
            _ => {}
        }
    }
    Some(lens)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(kind: &[u8], content: &[u8]) -> Vec<u8> {
        [&(content.len() as u32 + 8).to_be_bytes(), kind, content].concat()
    }

    fn written(name: &str, bytes: &[u8]) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!("vframes-lens-{}-{name}", std::process::id()));
        std::fs::write(&path, bytes).unwrap();
        path
    }

    /// The way a phone writes it: the camera for the file, the lens for the picture track.
    fn phone() -> Vec<u8> {
        let list = |all: &[(&str, u32, &[u8])]| {
            let names: Vec<u8> = all.iter().flat_map(|(name, ..)| part(b"mdta", name.as_bytes())).collect();
            let keys = part(b"keys", &[&[0; 4][..], &(all.len() as u32).to_be_bytes(), &names].concat());
            let values: Vec<u8> = all.iter().enumerate().flat_map(|(i, (_, kind, v))| part(&(i as u32 + 1).to_be_bytes(), &part(b"data", &[&kind.to_be_bytes()[..], &[0; 4], v].concat()))).collect();
            part(b"meta", &[part(b"hdlr", &[0; 24]), keys, part(b"ilst", &values)].concat())
        };
        let track = part(b"trak", &[part(b"tkhd", &[0; 84]), list(&[
            ("com.apple.quicktime.camera.lens_model", 1, b"iPhone 15 Pro back camera 6.765mm f/1.78"),
            ("com.apple.quicktime.camera.focal_length.35mm_equivalent", 21, &24i32.to_be_bytes()),
        ])].concat());
        [part(b"ftyp", b"qt  \0\0\0\0qt  "), part(b"mdat", &[7; 500]), part(b"moov", &[track, list(&[("com.apple.quicktime.model", 1, b"iPhone 15 Pro")])].concat())].concat()
    }

    fn photo(big: bool) -> Vec<u8> {
        let n = |v: u32, len: usize| { let b = v.to_be_bytes()[4 - len..].to_vec(); if big { b } else { b.into_iter().rev().collect() } };
        let entry = |tag: u32, kind: u32, len: u32, v: Vec<u8>| [n(tag, 2), n(kind, 2), n(len, 4), v].concat();
        let short = |v: u32| [n(v, 2), vec![0, 0]].concat();
        // the first list at 8, the second at 38, longer values from 92
        let first = [n(2, 2), entry(0x0110, 2, 8, n(92, 4)), entry(0x8769, 4, 1, n(38, 4)), n(0, 4)].concat();
        let second = [n(4, 2), entry(0x829D, 5, 1, n(100, 4)), entry(0x8827, 3, 1, short(200)), entry(0x920A, 5, 1, n(108, 4)), entry(0xA405, 3, 1, short(85)), n(0, 4)].concat();
        let tiff = [if big { b"MM\0*".to_vec() } else { b"II*\0".to_vec() }, n(8, 4), first, second, b"ILCE-7M".to_vec(), vec![0], n(28, 4), n(10, 4), n(85, 4), n(1, 4)].concat();
        [&[0xFF, 0xD8, 0xFF, 0xE1, 0, 200][..], b"Exif\0\0", &tiff].concat()
    }

    #[test]
    fn a_phone_video_names_its_camera_and_lens() {
        let path = written("phone.mov", &phone());
        let lens = read(&path).unwrap();
        assert_eq!((lens.camera.as_str(), lens.full_frame), ("iPhone 15 Pro", Some(24.0)));
        assert!(lens.lens.contains("f/1.78") && lens.says.starts_with("Wide"));
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn a_photo_names_its_settings_in_both_byte_orders() {
        for big in [false, true] {
            let path = written(if big { "big.jpg" } else { "small.jpg" }, &photo(big));
            let lens = read(&path).unwrap();
            assert_eq!((lens.camera.as_str(), lens.full_frame, lens.aperture, lens.iso, lens.focal_length), ("ILCE-7M", Some(85.0), Some(2.8), Some(200.0), Some(85.0)));
            assert!(lens.says.starts_with("Long"));
            std::fs::remove_file(path).unwrap();
        }
    }

    /// Files come from anywhere, so no broken one may stop the server.
    #[test]
    fn broken_files_give_nothing_and_never_fail() {
        for (name, whole) in [("cut.mov", phone()), ("cut.jpg", photo(false))] {
            let path = written(name, &whole);
            for i in 0..whole.len() {
                std::fs::write(&path, &whole[..i]).unwrap();
                let _ = read(&path);
                let mut wrong = whole.clone();
                wrong[i] = 0xFF;
                std::fs::write(&path, &wrong).unwrap();
                let _ = read(&path);
            }
            std::fs::remove_file(path).unwrap();
        }
    }
}
