//! What an MP4 or MOV file says about itself: how its pictures and sound are stored.

use std::fs::File;
use std::path::Path;

use filmcraft_isobmff::{ColorInfo, Track, TrackKind};

#[derive(Debug, Default, PartialEq)]
pub struct Inside {
    pub picture: Option<Picture>,
    pub sound: Option<Sound>,
}

#[derive(Debug, PartialEq)]
pub struct Picture {
    pub codec: &'static str,
    /// Megabits a second.
    pub megabits: f64,
    /// The longest time between two full pictures, in seconds.
    pub full_every: f64,
    /// Primaries, brightness curve and matrix, by their standard numbers, and whether the file uses
    /// the full range. BT.709 is 1, 1, 1.
    pub tags: Option<([u16; 3], bool)>,
    /// The slowest and the fastest pictures a second.
    pub rates: (f64, f64),
}

#[derive(Debug, PartialEq)]
pub struct Sound {
    pub codec: &'static str,
    pub rate: f64,
    pub channels: u32,
    pub kilobits: f64,
}

pub fn read(path: &Path) -> Option<Inside> {
    let file = filmcraft_isobmff::open(File::open(path).ok()?).ok()?;
    let track = |kind| file.track_of_kind(kind).and_then(|i| file.tracks.get(i));
    let inside = Inside { picture: track(TrackKind::Video).and_then(picture), sound: track(TrackKind::Audio).and_then(sound) };
    (inside != Inside::default()).then_some(inside)
}

fn seconds(track: &Track) -> Option<f64> {
    let long: u64 = track.samples.iter().map(|s| u64::from(s.duration)).sum();
    (long > 0 && track.timescale > 0).then(|| long as f64 / f64::from(track.timescale))
}

fn bits(track: &Track) -> f64 {
    track.samples.iter().map(|s| f64::from(s.size)).sum::<f64>() * 8.0
}

fn picture(track: &Track) -> Option<Picture> {
    let (long, scale) = (seconds(track)?, f64::from(track.timescale));
    let entry = track.entries.first()?;
    let tags = match entry.video.as_ref()?.color.as_ref() {
        Some(ColorInfo::Nclx { primaries, transfer, matrix, full_range }) => Some(([*primaries, *transfer, *matrix], *full_range)),
        Some(ColorInfo::Nclc { primaries, transfer, matrix }) => Some(([*primaries, *transfer, *matrix], false)),
        _ => None,
    };
    let start = track.samples.first()?.dts;
    let mut full: Vec<f64> = track.samples.iter().filter(|s| s.is_sync).map(|s| (s.dts - start) as f64 / scale).collect();
    full.push(long);
    let full_every = full.windows(2).map(|w| w[1] - w[0]).fold(0.0, f64::max);
    Some(Picture { codec: entry.codec.name(), megabits: bits(track) / long / 1e6, full_every, tags, rates: rates(track.samples.iter().map(|s| s.pts).collect(), scale) })
}

fn sound(track: &Track) -> Option<Sound> {
    let entry = track.entries.first()?;
    let audio = entry.audio.as_ref()?;
    Some(Sound { codec: entry.codec.name(), rate: audio.sample_rate, channels: audio.channels, kilobits: bits(track) / seconds(track)? / 1e3 })
}

/// A few odd pictures are normal, so the fastest and slowest twentieth don't count.
fn rates(mut times: Vec<i64>, scale: f64) -> (f64, f64) {
    times.sort_unstable();
    let mut gaps: Vec<i64> = times.windows(2).map(|w| w[1] - w[0]).filter(|g| *g > 0).collect();
    if gaps.is_empty() {
        return (0.0, 0.0);
    }
    gaps.sort_unstable();
    let rate = |i: usize| scale / gaps[i] as f64;
    (rate((gaps.len() - 1) * 19 / 20), rate(gaps.len() / 20))
}

impl Picture {
    /// Phones and screen recorders often change the speed while they record.
    pub fn uneven(&self) -> Option<String> {
        let (slow, fast) = self.rates;
        (slow > 0.0 && fast / slow > 1.15).then(|| format!("The frame rate changes while it was recorded, from about {slow:.0} to {fast:.0} pictures a second. Check at the start, middle and end that sound and lips match."))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_changing_frame_rate_is_seen_and_one_lost_picture_is_not() {
        let steady: Vec<i64> = (0..300).map(|i| i * 20).collect();
        let of = |times: Vec<i64>| Picture { codec: "h264", megabits: 1.0, full_every: 1.0, tags: None, rates: rates(times, 600.0) };
        assert_eq!(of(steady.clone()).rates, (30.0, 30.0));
        let lost: Vec<i64> = steady.iter().copied().filter(|t| *t != 2000).collect();
        assert_eq!(of(lost).uneven(), None);
        let slower: Vec<i64> = (0..300).map(|i| if i < 150 { i * 20 } else { 3000 + (i - 150) * 40 }).collect();
        assert!(of(slower).uneven().unwrap().contains("15 to 30"));
        assert_eq!(of(vec![0]).uneven(), None);
    }

    #[test]
    fn a_file_that_is_no_video_gives_nothing() {
        let path = std::env::temp_dir().join(format!("vframes-inside-{}", std::process::id()));
        std::fs::write(&path, b"no video at all").unwrap();
        assert_eq!(read(&path), None);
        std::fs::remove_file(path).unwrap();
    }
}
