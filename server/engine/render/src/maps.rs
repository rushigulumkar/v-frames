//! What a model saw in a clip: for every frame, where the person is or how near everything is.
//!
//! The server works these out once and keeps them in one folder. The effects only read them, so a
//! preview, an export and an undo all show the same thing. A file belongs to the footage by its
//! contents: renaming or moving a project doesn't lose it.

use std::collections::{HashMap, VecDeque};
use std::fs::File;
use std::io::{Error, ErrorKind, Read, Result, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::SystemTime;

use filmcraft_project::{ItemId, ItemKind, MediaRef, Project};
use rayon::prelude::*;

const MAGIC: &[u8; 8] = b"VFMAP001";
const HEADER: usize = 8 + 4 + 4 + 8 + 8 + 8;
const MOST_FRAMES: u64 = 1_000_000;
/// Planes kept in memory: enough for the frames that are drawn at the same time.
const KEPT: usize = 48;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Kind {
    /// 255 where a person is, 0 elsewhere.
    People,
    /// 255 is nearest, 0 is farthest.
    Depth,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::People => "people",
            Self::Depth => "depth",
        }
    }
}

/// One frame of a map.
pub struct Plane {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
}

impl Plane {
    /// The plane at another size, from 0 to 1.
    pub fn scaled(&self, w: usize, h: usize) -> Vec<f32> {
        let values: Vec<f32> = self.px.iter().map(|v| f32::from(*v) / 255.0).collect();
        resize(&values, self.w, self.h, w, h)
    }
}

/// Bilinear, with the edge repeated.
pub(crate) fn resize(from: &[f32], fw: usize, fh: usize, w: usize, h: usize) -> Vec<f32> {
    if (fw, fh) == (w, h) {
        return from.to_vec();
    }
    let place = |at: usize, n: usize, of: usize| {
        let p = ((at as f32 + 0.5) * of as f32 / n as f32 - 0.5).clamp(0.0, (of - 1) as f32);
        let low = p.floor() as usize;
        (low, (low + 1).min(of - 1), p - low as f32)
    };
    let columns: Vec<_> = (0..w).map(|x| place(x, w, fw)).collect();
    let mut out = vec![0.0; w * h];
    out.par_chunks_mut(w.max(1)).enumerate().for_each(|(y, row)| {
        let (top, below, v) = place(y, h, fh);
        let (top, below) = (&from[top * fw..(top + 1) * fw], &from[below * fw..(below + 1) * fw]);
        for (o, (left, right, u)) in row.iter_mut().zip(&columns) {
            let a = top[*left] + (top[*right] - top[*left]) * u;
            let b = below[*left] + (below[*right] - below[*left]) * u;
            *o = a + (b - a) * v;
        }
    });
    out
}

/// Where the frames of a file are.
struct Index {
    w: usize,
    h: usize,
    /// Frames a second. 0 for a still picture.
    rate: f64,
    first: u64,
    /// Where each frame starts, and where the last one ends.
    starts: Vec<u64>,
}

impl Index {
    /// Where frame `at` of the footage is in the file. Between two parts there may be nothing.
    fn part(&self, at: u64) -> Option<(u64, u64)> {
        let at = usize::try_from(at.checked_sub(self.first)?).ok()?;
        let (from, to) = (*self.starts.get(at)?, *self.starts.get(at + 1)?);
        (to > from).then_some((from, to))
    }
}

type Changed = (SystemTime, u64);

#[derive(Default)]
struct Kept {
    fingerprints: HashMap<PathBuf, (Changed, String)>,
    indexes: HashMap<PathBuf, (Changed, Arc<Index>)>,
    planes: VecDeque<((PathBuf, Changed, u64), Arc<Plane>)>,
}

fn kept() -> MutexGuard<'static, Kept> {
    static KEPT: OnceLock<Mutex<Kept>> = OnceLock::new();
    KEPT.get_or_init(Mutex::default).lock().unwrap_or_else(PoisonError::into_inner)
}

static FOLDER: OnceLock<PathBuf> = OnceLock::new();

/// Say once where the maps are kept.
pub fn keep_in(folder: PathBuf) {
    let _ = FOLDER.set(folder);
}

fn changed(path: &Path) -> Result<Changed> {
    let about = path.metadata()?;
    Ok((about.modified()?, about.len()))
}

/// A name for the footage that stays the same when the file is moved: its size and both ends.
fn fingerprint(path: &Path) -> Result<String> {
    const END: u64 = 256 * 1024;
    let now = changed(path)?;
    if let Some((then, known)) = kept().fingerprints.get(path)
        && *then == now
    {
        return Ok(known.clone());
    }
    let mut file = File::open(path)?;
    let mut read = Vec::new();
    (&mut file).take(END).read_to_end(&mut read)?;
    file.seek(SeekFrom::Start(now.1.saturating_sub(END)))?;
    file.take(END).read_to_end(&mut read)?;
    let hash = |seed: u64| read.iter().fold(seed ^ now.1, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3));
    let found = format!("{:016x}{:016x}", hash(0xcbf2_9ce4_8422_2325), hash(0x9e37_79b9_7f4a_7c15));
    kept().fingerprints.insert(path.to_path_buf(), (now, found.clone()));
    Ok(found)
}

/// Where the map of this footage is, or would be.
pub fn file(footage: &Path, kind: Kind) -> Option<PathBuf> {
    Some(FOLDER.get()?.join(format!("{}-{}.map", fingerprint(footage).ok()?, kind.name())))
}

fn damaged() -> Error {
    Error::new(ErrorKind::InvalidData, "this map file is damaged")
}

fn index(path: &Path) -> Result<(Changed, Arc<Index>)> {
    let now = changed(path)?;
    if let Some((then, known)) = kept().indexes.get(path)
        && *then == now
    {
        return Ok((now, known.clone()));
    }
    let mut file = File::open(path)?;
    let mut head = [0; HEADER];
    file.read_exact(&mut head)?;
    let word = |at: usize| u64::from_le_bytes(head[at..at + 8].try_into().unwrap_or_default());
    let short = |at: usize| u32::from_le_bytes(head[at..at + 4].try_into().unwrap_or_default()) as usize;
    let (w, h, rate, first, count) = (short(8), short(12), f64::from_bits(word(16)), word(24), word(32));
    if &head[..8] != MAGIC || w == 0 || h == 0 || w > 8192 || h > 8192 || !(0.0..=1000.0).contains(&rate) || count == 0 || count > MOST_FRAMES {
        return Err(damaged());
    }
    let mut table = vec![0; (count as usize + 1) * 8];
    file.read_exact(&mut table)?;
    let starts: Vec<u64> = table.as_chunks::<8>().0.iter().map(|b| u64::from_le_bytes(*b)).collect();
    if starts.windows(2).any(|s| s[0] > s[1]) || starts.last().is_none_or(|end| *end != now.1) {
        return Err(damaged());
    }
    let found = Arc::new(Index { w, h, rate, first, starts });
    kept().indexes.insert(path.to_path_buf(), (now, found.clone()));
    Ok((now, found))
}

/// The frame that is shown at `seconds` of footage with this rate.
pub fn frame_at(seconds: f64, rate: f64) -> u64 {
    (seconds.max(0.0) * rate + 1e-4).floor() as u64
}

/// The part of these frames that nobody has looked at yet: the first one and how many.
pub fn missing(footage: &Path, kind: Kind, rate: f64, first: u64, count: u64) -> Option<(u64, u64)> {
    let Some((_, about)) = file(footage, kind).and_then(|p| index(&p).ok()).filter(|(_, a)| a.rate == rate) else { return Some((first, count)) };
    let unknown = |at: &u64| about.part(*at).is_none();
    let from = (first..first + count).find(unknown)?;
    let to = (from..first + count).rev().find(unknown)?;
    Some((from, to - from + 1))
}

/// The map at `seconds` of the footage, or nothing if that moment was not looked at.
pub fn plane(footage: &Path, kind: Kind, seconds: f64) -> Option<Arc<Plane>> {
    let path = file(footage, kind)?;
    let (now, about) = index(&path).ok()?;
    let at = frame_at(seconds, about.rate);
    // the last frame of a file is often shown a little longer than its rate says
    let (at, (from, to)) = [at, at.saturating_sub(1)].into_iter().find_map(|at| Some((at, about.part(at)?)))?;
    let key = (path, now, at);
    if let Some((_, known)) = kept().planes.iter().find(|(k, _)| *k == key) {
        return Some(known.clone());
    }
    let read = || -> Result<Plane> {
        let mut file = File::open(&key.0)?;
        file.seek(SeekFrom::Start(from))?;
        let mut px = Vec::with_capacity(about.w * about.h);
        flate2::read::DeflateDecoder::new(file.take(to - from)).take((about.w * about.h) as u64 + 1).read_to_end(&mut px)?;
        if px.len() == about.w * about.h { Ok(Plane { w: about.w, h: about.h, px }) } else { Err(damaged()) }
    };
    let found = Arc::new(read().ok()?);
    let mut kept = kept();
    if kept.planes.len() >= KEPT {
        kept.planes.pop_front();
    }
    kept.planes.push_back((key, found.clone()));
    Some(found)
}

/// The file behind an item, if it is footage.
pub fn footage(project: &Project, item: ItemId) -> Option<&Path> {
    let clip = match &project.item(item)?.kind {
        ItemKind::Media(clip) => clip,
        ItemKind::Subclip { parent, .. } => match &project.item(*parent)?.kind {
            ItemKind::Media(clip) => clip,
            _ => return None,
        },
        _ => return None,
    };
    match &clip.media {
        MediaRef::File { path } => Some(path.as_ref()),
        MediaRef::Generator(_) => None,
    }
}

/// Pack one frame for [`save`].
pub fn pack(px: &[u8]) -> Result<Vec<u8>> {
    let mut packer = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::fast());
    packer.write_all(px)?;
    packer.finish()
}

/// Write what was seen from frame `first` on, beside what the map already holds. A half-written
/// file is never read: it gets its name when it is complete.
pub fn save(path: &Path, (w, h): (usize, usize), rate: f64, first: u64, frames: &[Vec<u8>]) -> Result<()> {
    let before = index(path).ok().map(|(_, about)| about).filter(|a| (a.w, a.h, a.rate) == (w, h, rate));
    let end = first + frames.len() as u64;
    let (low, high) = before.as_ref().map_or((first, end), |a| (first.min(a.first), end.max(a.first + a.starts.len() as u64 - 1)));
    if high - low > MOST_FRAMES {
        return Err(Error::new(ErrorKind::InvalidInput, "this video is too long"));
    }
    let new = |at: u64| at.checked_sub(first).and_then(|i| frames.get(i as usize));
    let old = |at: u64| before.as_ref().and_then(|a| a.part(at));
    let mut head = Vec::with_capacity(HEADER + (high - low + 1) as usize * 8);
    head.extend(MAGIC);
    head.extend((w as u32).to_le_bytes());
    head.extend((h as u32).to_le_bytes());
    head.extend(rate.to_bits().to_le_bytes());
    head.extend(low.to_le_bytes());
    head.extend((high - low).to_le_bytes());
    let mut at = HEADER as u64 + (high - low + 1) * 8;
    head.extend(at.to_le_bytes());
    for frame in low..high {
        at += new(frame).map_or_else(|| old(frame).map_or(0, |(from, to)| to - from), |f| f.len() as u64);
        head.extend(at.to_le_bytes());
    }
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let half = path.with_extension("half");
    let mut out = std::io::BufWriter::new(File::create(&half)?);
    out.write_all(&head)?;
    let mut earlier = before.as_ref().map(|_| File::open(path)).transpose()?;
    for frame in low..high {
        if let Some(packed) = new(frame) {
            out.write_all(packed)?;
        } else if let (Some((from, to)), Some(file)) = (old(frame), &mut earlier) {
            file.seek(SeekFrom::Start(from))?;
            std::io::copy(&mut file.take(to - from), &mut out)?;
        }
    }
    drop(earlier);
    out.into_inner().map_err(std::io::IntoInnerError::into_error)?.sync_all()?;
    std::fs::rename(&half, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_map_comes_back_and_a_damaged_one_is_refused() {
        let dir = std::env::temp_dir().join(format!("vf-maps-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        keep_in(dir.clone());
        let film = dir.join("film.mp4");
        std::fs::write(&film, vec![7; 1000]).unwrap();
        let path = file(&film, Kind::People).unwrap();
        assert!(plane(&film, Kind::People, 0.0).is_none(), "nothing was looked at yet");
        let frames: Vec<Vec<u8>> = (0..3u8).map(|n| pack(&[n * 100; 12]).unwrap()).collect();
        save(&path, (4, 3), 25.0, 10, &frames).unwrap();
        assert_eq!(missing(&film, Kind::People, 25.0, 10, 3), None);
        assert_eq!(missing(&film, Kind::People, 25.0, 8, 4), Some((8, 2)));
        assert!(plane(&film, Kind::People, 9.0 / 25.0).is_none(), "before the part that was looked at");
        for (frame, value) in [(10, 0), (11, 100), (12, 200), (13, 200)] {
            assert_eq!(plane(&film, Kind::People, f64::from(frame) / 25.0).unwrap().px, vec![value; 12], "frame {frame}");
        }
        assert!(plane(&film, Kind::People, 14.0 / 25.0).is_none(), "after it");
        // a second part of the same footage goes beside the first
        save(&path, (4, 3), 25.0, 30, &[pack(&[50; 12]).unwrap()]).unwrap();
        for (frame, value) in [(10, 0), (12, 200), (30, 50)] {
            assert_eq!(plane(&film, Kind::People, f64::from(frame) / 25.0).unwrap().px, vec![value; 12], "frame {frame}");
        }
        assert!(plane(&film, Kind::People, 20.0 / 25.0).is_none(), "between the two");
        assert_eq!(missing(&film, Kind::People, 25.0, 12, 19), Some((13, 17)));
        // the same footage under another name keeps its map
        let moved = dir.join("moved.mp4");
        std::fs::rename(&film, &moved).unwrap();
        assert!(plane(&moved, Kind::People, 0.4).is_some());
        let whole = std::fs::read(&path).unwrap();
        for cut in [5, HEADER, whole.len() - 1] {
            std::fs::write(&path, &whole[..cut]).unwrap();
            assert!(plane(&moved, Kind::People, 0.4).is_none(), "cut at {cut}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_plane_keeps_its_values_at_another_size() {
        let plane = Plane { w: 2, h: 1, px: vec![0, 255] };
        let wide = plane.scaled(8, 2);
        assert!(wide[0] == 0.0 && wide[7] == 1.0 && wide.windows(2).take(7).all(|v| v[0] <= v[1]));
    }
}
