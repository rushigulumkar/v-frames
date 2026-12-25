//! Old kinds of video. The engine opens AVI files with MPEG-1, MPEG-2 and MPEG-4 part 2 (DivX, Xvid)
//! video, but has no picture for them. This reads those pictures. The sound stays with the engine.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use craft_media::avi::{self, StreamKind};
use filmcraft_codecs::gop::{GopCache, VideoSamples};
use filmcraft_codecs::video::{DecodedFrame, MjpegDecoder, Mpeg2Decoder, VideoDecoder, mpeg2_sequence_header, vui_color};
use filmcraft_codecs::{CodecError, avi::reader_opener};
use filmcraft_engine::time::{FrameRate, Tick};
use filmcraft_frame::{AudioBuffer, Chroma, PixelData, VideoFrame};
use filmcraft_isobmff::{CodecConfig, SampleEntry, esds_object_type};
use filmcraft_media::reader::read_range;
use filmcraft_media::{FrameRequest, MediaError, MediaInfo, MediaSource, SharedReader, SharedSource, cancel};
use oxideav_mpeg4video::compat::DecodeOptions;
use oxideav_mpeg4video::decoder::{Mpeg4VideoDecoder, StreamDecodeError};
use oxideav_mpeg4video::vol::AspectRatio;

type Decoded<T> = std::result::Result<T, CodecError>;

/// Teach the engine to read them. Calling it again changes nothing.
pub fn register() {
    filmcraft_codecs::register_reader_opener(open);
    filmcraft_codecs::register_video_decoder(in_mp4);
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// MPEG-1 and MPEG-2, which the engine can decode but doesn't look for in an AVI file.
    Mpeg2,
    /// MPEG-4 part 2.
    Mpeg4,
}

impl Kind {
    /// The four letters in an AVI file that say what its video is.
    fn of(mut letters: [u8; 4]) -> Option<Self> {
        letters.make_ascii_uppercase();
        match &letters {
            b"PIM1" | b"MPG1" | b"MPEG" | b"PIM2" | b"MPG2" | b"MP2V" | b"MMES" | b"EM2V" | [1 | 2, 0, 0, 16] => Some(Self::Mpeg2),
            b"DIVX" | b"DX50" | b"XVID" | b"XVIX" | b"FMP4" | b"MP4V" | b"MP4S" | b"M4S2" | b"3IV2" | b"3IVX" | b"BLZ0" | b"RMP4" | b"SMP4" | b"UMP4" | b"DXGM" => Some(Self::Mpeg4),
            _ => None,
        }
    }
}

/// One coded picture: where it is in the file, and when it is shown.
struct Picture {
    offset: u64,
    len: usize,
    at: i64,
    key: bool,
    /// Drawn from the picture after it too, so it is stored behind that one.
    between: bool,
}

struct OldVideo {
    info: MediaInfo,
    /// The engine's own reader, for the sound.
    engine: SharedSource,
    reader: SharedReader,
    kind: Kind,
    /// What a decoder has to know before the first picture.
    header: Vec<u8>,
    /// As stored in the file.
    pictures: Vec<Picture>,
    /// When each picture is shown and which one it is, in that order.
    shown: Vec<(i64, usize)>,
    end: i64,
    rate: FrameRate,
    cache: GopCache,
}

struct Bytes<'a>(&'a SharedReader);

impl craft_media::ByteSource for Bytes<'_> {
    fn len(&self) -> u64 {
        self.0.len()
    }
    fn read_at(&self, offset: u64, buf: &mut [u8]) -> std::io::Result<()> {
        self.0.read_at(offset, buf)
    }
}

/// Reads a file from front to back in large parts, which is much faster than picture by picture.
struct Ahead<'a> {
    reader: &'a SharedReader,
    from: u64,
    part: Vec<u8>,
}

impl Ahead<'_> {
    fn get(&mut self, offset: u64, len: usize) -> Option<&[u8]> {
        const PART: usize = 4 << 20;
        let inside = |from: u64, part: &[u8]| offset >= from && offset + len as u64 <= from + part.len() as u64;
        if !inside(self.from, &self.part) {
            self.part = read_range(&**self.reader, offset, len.max(PART)).ok()?;
            self.from = offset;
        }
        let start = usize::try_from(offset - self.from).ok()?;
        self.part.get(start..start + len)
    }
}

/// Where each picture of an MPEG-4 part 2 stream starts.
fn mpeg4_pictures(data: &[u8]) -> Vec<usize> {
    data.windows(5).enumerate().filter(|(_, w)| w.starts_with(&[0, 0, 1, 0xB6])).map(|(i, _)| i).collect()
}

/// Whether the picture that starts here is whole in itself, and whether it is one in between.
fn mpeg4_type(picture: &[u8]) -> (bool, bool) {
    let kind = picture.get(4).map(|b| b >> 6);
    (kind == Some(0), kind == Some(2))
}

/// The settings an MPEG-4 part 2 stream starts with, if they are here.
fn mpeg4_header(data: &[u8]) -> Option<&[u8]> {
    let end = mpeg4_pictures(data).first().copied().unwrap_or(data.len());
    let head = &data[..end];
    let start = head.windows(4).position(|w| matches!(w, [0, 0, 1, 0xB0 | 0xB5 | 0..=0x2F]))?;
    head[start..].windows(4).any(|w| matches!(w, [0, 0, 1, 0x20..=0x2F])).then(|| &head[start..])
}

/// Put pictures in the order they are shown. One that others in between need comes before them in
/// the file, so it waits until the next such picture. `slots` are the places on the clock.
fn in_order(pictures: &mut [Picture], slots: &[i64]) -> Vec<(i64, usize)> {
    let (mut order, mut waiting) = (Vec::with_capacity(pictures.len()), None);
    for (i, picture) in pictures.iter().enumerate() {
        if picture.between {
            order.push(i);
        } else {
            order.extend(waiting.replace(i));
        }
    }
    order.extend(waiting);
    let shown: Vec<(i64, usize)> = slots.iter().copied().zip(order).collect();
    for (at, i) in &shown {
        pictures[*i].at = *at;
    }
    shown
}

fn open(name: &str, head: &[u8], reader: &SharedReader) -> Option<std::result::Result<SharedSource, MediaError>> {
    if !avi::sniff(head) {
        return None;
    }
    // without a picture the engine opens the file as it always did, and the import says what is wrong
    OldVideo::open(name, head, reader).map(|video| Ok(Arc::new(video) as SharedSource))
}

impl OldVideo {
    fn open(name: &str, head: &[u8], reader: &SharedReader) -> Option<Self> {
        let file = avi::open(&Bytes(reader)).ok()?;
        let stream = file.streams.iter().find(|s| s.kind == StreamKind::Video && s.video.is_some() && !s.chunks.is_empty())?;
        let format = stream.video.as_ref()?;
        let kind = Kind::of(format.compression)?;
        let engine = reader_opener(name, head, reader)?.ok()?;

        // a damaged or hostile list can name the same bytes again and again
        let total: u64 = stream.chunks.iter().map(|c| u64::from(c.size)).sum();
        if total > reader.len().saturating_mul(2) {
            return None;
        }
        let mpeg2 = Mpeg2Decoder::new(Vec::new());
        let mut ahead = Ahead { reader, from: 0, part: Vec::new() };
        let (mut pictures, mut slots, mut header, mut waiting) = (Vec::new(), Vec::new(), Vec::new(), 0usize);
        for (slot, chunk) in stream.chunks.iter().enumerate().filter(|(_, c)| c.size > 0) {
            let Some(data) = ahead.get(chunk.offset, chunk.size as usize) else { continue };
            let slot = i64::from(stream.start) + slot as i64;
            let mut add = |from: usize, len: usize, (key, between): (bool, bool)| pictures.push(Picture { offset: chunk.offset + from as u64, len, at: slot, key, between });
            if kind == Kind::Mpeg2 {
                if header.is_empty() {
                    header = mpeg2_sequence_header(data).unwrap_or_default();
                }
                add(0, data.len(), (mpeg2.is_random_access(data) == Some(true), mpeg2.is_disposable(data)));
            } else {
                if header.is_empty() {
                    header = mpeg4_header(data).or_else(|| mpeg4_header(&format.extra)).unwrap_or_default().to_vec();
                }
                let starts = mpeg4_pictures(data);
                // DivX can put two pictures in one place, and then an empty one where the second belongs
                if waiting > 0 && starts.len() == 1 && data.len() < 20 {
                    waiting -= 1;
                } else {
                    waiting += starts.len().saturating_sub(1);
                    for (i, start) in starts.iter().enumerate() {
                        let from = if i == 0 { 0 } else { *start };
                        let to = starts.get(i + 1).copied().unwrap_or(data.len());
                        add(from, to - from, mpeg4_type(&data[*start..]));
                    }
                }
                if starts.is_empty() {
                    continue;
                }
            }
            slots.push(slot);
        }
        let end = i64::from(stream.start) + stream.chunks.len() as i64;
        // a file that was cut off can lack the empty places at its end
        slots.extend((end..).take(pictures.len().saturating_sub(slots.len())));
        let shown = in_order(&mut pictures, &slots);
        let rate = FrameRate::new(i64::from(stream.rate), i64::from(stream.scale));
        let mut video = Self { info: engine.info().clone(), engine, reader: reader.clone(), kind, header, pictures, shown, end, rate, cache: GopCache::new(None) };

        // the first picture can be damaged when the rest is fine
        let first = [0, end / 2].into_iter().find_map(|at| video.cache.frame(&video, at).ok())?;
        let newer = video.header.windows(4).any(|w| w == [0, 0, 1, 0xB5]);
        if let Some(info) = &mut video.info.video {
            (info.width, info.height, info.color) = (first.width, first.height, first.color);
            if info.par == (1, 1) {
                info.par = first.par;
            }
            if kind == Kind::Mpeg2 {
                info.codec = if newer { "MPEG-2 Video" } else { "MPEG-1 Video" }.into();
            }
        }
        Some(video)
    }
}

impl VideoSamples for OldVideo {
    fn count(&self) -> usize {
        self.pictures.len()
    }
    fn pts(&self, i: usize) -> i64 {
        self.pictures.get(i).map_or(0, |p| p.at)
    }
    fn sync_before(&self, i: usize) -> usize {
        self.pictures.iter().take(i + 1).rposition(|p| p.key).unwrap_or(0)
    }
    fn sample_at(&self, at: i64) -> Option<usize> {
        if at >= self.end {
            return self.shown.last().map(|(_, i)| *i);
        }
        let next = self.shown.partition_point(|(shown, _)| *shown <= at);
        self.shown.get(next.saturating_sub(1)).map(|(_, i)| *i)
    }
    fn sample_size(&self, i: usize) -> Option<u64> {
        self.pictures.get(i).map(|p| p.len as u64)
    }
    fn read(&self, i: usize) -> Decoded<Vec<u8>> {
        let picture = self.pictures.get(i).ok_or_else(|| CodecError::Container("no such picture".into()))?;
        read_range(&*self.reader, picture.offset, picture.len).map_err(|e| CodecError::Container(e.to_string()))
    }
    fn make_decoder(&self) -> Decoded<Box<dyn VideoDecoder>> {
        Ok(match self.kind {
            Kind::Mpeg2 => Box::new(Mpeg2Decoder::new(self.header.clone())),
            Kind::Mpeg4 => Box::new(Mpeg4::new(self.header.clone())),
        })
    }
}

impl MediaSource for OldVideo {
    fn info(&self) -> &MediaInfo {
        &self.info
    }
    fn video_frame(&self, request: FrameRequest) -> std::result::Result<Arc<VideoFrame>, MediaError> {
        let time = request.time.max(Tick::ZERO);
        let late = cancel::catch_up().map(|by| self.rate.frame_at(time - by));
        Ok(self.cache.frame_late(self, self.rate.frame_at(time), late)?)
    }
    fn audio(&self, start: i64, frames: usize, sample_rate: u32) -> std::result::Result<AudioBuffer, MediaError> {
        self.engine.audio(start, frames, sample_rate)
    }
    fn audio_stream(&self, stream: usize, start: i64, frames: usize, sample_rate: u32) -> std::result::Result<AudioBuffer, MediaError> {
        self.engine.audio_stream(stream, start, frames, sample_rate)
    }
}

/// MPEG-4 part 2 and Motion JPEG in MP4 and MOV files. The engine opens these itself, and then looks
/// for a decoder.
fn in_mp4(entry: &SampleEntry) -> Option<Decoded<Box<dyn VideoDecoder>>> {
    let CodecConfig::Unknown { fourcc, raw } = &entry.codec else { return None };
    let ours = match &fourcc.0 {
        // the same four letters are used for Motion JPEG
        b"mp4v" if esds_object_type(raw) == Some(0x6C) => return Some(Ok(Box::new(MjpegDecoder))),
        b"mp4v" => esds_object_type(raw) == Some(0x20),
        other => Kind::of(*other) == Some(Kind::Mpeg4),
    };
    ours.then(|| Ok(Box::new(Mpeg4::new(mpeg4_header(raw).unwrap_or_default().to_vec())) as Box<dyn VideoDecoder>))
}

struct Mpeg4 {
    decoder: Mpeg4VideoDecoder,
    header: Vec<u8>,
}

impl Mpeg4 {
    fn new(header: Vec<u8>) -> Self {
        let mut new = Self { decoder: Mpeg4VideoDecoder::new(), header };
        new.reset();
        new
    }

    fn frame(&self, found: &oxideav_mpeg4video::framestore::DecodedFrame) -> Option<DecodedFrame> {
        let settings = self.decoder.vol()?;
        let (width, height) = (usize::from(settings.width), usize::from(settings.height));
        // decoded in blocks of 16, so the edges hold more than the picture
        let cut = |plane: &[u8], across: usize, width: usize, height: usize| {
            let rows: Vec<u8> = plane.chunks_exact(across.max(1)).take(height).filter_map(|row| row.get(..width)).flatten().copied().collect();
            (width > 0 && height > 0 && rows.len() == width * height).then(|| Arc::new(rows))
        };
        let (half_width, half_height) = (width.div_ceil(2), height.div_ceil(2));
        let planes = [
            cut(found.luma_samples(), found.width(), width, height)?,
            cut(found.cb_samples(), found.width() / 2, half_width, half_height)?,
            cut(found.cr_samples(), found.width() / 2, half_width, half_height)?,
        ];
        let (width, height) = (width as u32, height as u32);
        let frame = VideoFrame {
            width,
            height,
            data: PixelData::Yuv8 { planes, chroma: Chroma::C420, alpha: None },
            // 2 is "not said"
            color: vui_color(width, height, 2, 2, 2, false),
            par: pixel_shape(settings.aspect_ratio),
            pts: Tick::ZERO,
        };
        Some(DecodedFrame { pts: found.pts()?, frame, draft: false })
    }
}

fn pixel_shape(shape: AspectRatio) -> (u32, u32) {
    match shape {
        AspectRatio::Par12x11 => (12, 11),
        AspectRatio::Par10x11 => (10, 11),
        AspectRatio::Par16x11 => (16, 11),
        AspectRatio::Par40x33 => (40, 33),
        AspectRatio::Extended { par_width, par_height } if par_width > 0 && par_height > 0 => (par_width.into(), par_height.into()),
        _ => (1, 1),
    }
}

impl VideoDecoder for Mpeg4 {
    fn decode(&mut self, data: &[u8], at: i64) -> Decoded<Vec<DecodedFrame>> {
        // a broken file must not take more with it than its own picture
        let found = catch_unwind(AssertUnwindSafe(|| self.decoder.decode_with_pts(data, Some(at)))).unwrap_or(Ok(Vec::new()));
        match found {
            Ok(frames) => Ok(frames.iter().filter_map(|f| self.frame(f)).collect()),
            // after a jump, the first pictures can need one from before it
            Err(StreamDecodeError::MissingAnchor) => Ok(Vec::new()),
            Err(e) => Err(CodecError::Decode(e.to_string())),
        }
    }
    fn flush(&mut self) -> Vec<DecodedFrame> {
        let frames = self.decoder.flush();
        frames.iter().filter_map(|f| self.frame(f)).collect()
    }
    fn reset(&mut self) {
        // where the standard and the usual players differ, do what the players do
        self.decoder = Mpeg4VideoDecoder::with_options(DecodeOptions::spec().with_ecosystem_compat(true).with_error_concealment(true));
        let _ = catch_unwind(AssertUnwindSafe(|| self.decoder.decode(&self.header)));
    }
    fn name(&self) -> &str {
        "MPEG-4 part 2"
    }
    fn is_random_access(&self, data: &[u8]) -> Option<bool> {
        mpeg4_pictures(data).first().map(|start| mpeg4_type(&data[*start..]).0)
    }
    fn is_disposable(&self, data: &[u8]) -> bool {
        matches!(mpeg4_pictures(data)[..], [start] if mpeg4_type(&data[start..]).1)
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use filmcraft_engine::Session;
    use filmcraft_engine::project::ItemId;

    use super::*;
    use crate::materials;

    fn sample(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("samples").join(name)
    }

    fn add(name: &str) -> crate::error::Result<SharedSource> {
        register();
        let mut s = Session::default();
        let added = materials::import(&mut s, &sample(name), materials::Kind::Video);
        if added.is_err() {
            assert!(materials::items_of(&s, materials::Kind::Video).is_empty(), "{name} stayed in the project");
        }
        Ok(s.source(ItemId(added?["item"].as_u64().unwrap())).unwrap())
    }

    /// In every sample, each picture is 5 steps brighter than the one before. So the brightness
    /// tells which picture this is.
    fn number(video: &SharedSource, seconds: f64) -> i64 {
        let time = Tick((seconds * crate::engine::TICKS_PER_SECOND) as i64);
        let frame = video.video_frame(FrameRequest { time, scale: 1.0 }).unwrap();
        assert_eq!((frame.width, frame.height), (64, 48));
        let mean = |values: &mut dyn Iterator<Item = u8>| values.map(f64::from).sum::<f64>() / (64.0 * 48.0);
        let brightness = match &frame.data {
            PixelData::Yuv8 { planes, .. } => mean(&mut planes[0].iter().copied()),
            // these go from 0 to 255, the others from 16 to 235
            PixelData::Rgba8(pixels) => mean(&mut pixels.iter().copied().step_by(4)) * 219.0 / 255.0 + 16.0,
            _ => panic!("another kind of picture"),
        };
        ((brightness - 48.0) / 5.0).round() as i64
    }

    #[test]
    fn old_videos_show_the_right_picture_at_every_time() {
        for (name, codec) in [
            ("mpeg4.avi", "MPEG-4 Part 2 (DivX / Xvid)"),
            ("mpeg4.mp4", ""),
            ("mpeg1.avi", "MPEG-1 Video"),
            ("mpeg2.avi", "MPEG-2 Video"),
            ("mjpeg.avi", "Motion JPEG"),
            ("mjpeg.mp4", ""),
            ("h264.avi", "H.264"),
        ] {
            let video = add(name).unwrap_or_else(|e| panic!("{name}: {}", e.message));
            let info = video.info().video.clone().unwrap();
            assert!(codec.is_empty() || info.codec == codec, "{name} is {}", info.codec);
            // back and forth, as somebody who looks for a place does
            for picture in [0, 29, 7, 8, 9, 1, 22, 13, 28, 2, 15, 14, 12, 11, 3] {
                let seconds = f64::from(picture) / 10.0 + 0.05;
                let got = number(&video, seconds);
                // MPEG-1 and MPEG-2 have no 10 pictures a second, so these have 25
                let near = i64::from(info.frame_rate.frame_at(Tick(crate::engine::TICKS_PER_SECOND as i64)) == 25);
                assert!((got - i64::from(picture)).abs() <= near, "{name}: picture {got} instead of {picture}");
            }
            let all: Vec<i64> = (0..30).map(|i| number(&video, f64::from(i) / 10.0 + 0.05)).collect();
            assert!(all.is_sorted(), "{name}: {all:?}");
        }
    }

    /// Xvid can store two pictures in one place and an empty one after it.
    #[test]
    fn packed_pictures_come_apart() {
        let video = add("xvid.avi").unwrap();
        // this file has no picture in its second place, so all the others are one later
        for place in [0, 1, 28, 5, 6, 7, 29, 20, 19, 18, 2, 3, 4] {
            assert_eq!(number(&video, f64::from(place) / 10.0 + 0.05), i64::from(place - 1).max(0), "place {place}");
        }
    }

    #[test]
    fn the_sound_of_an_old_video_stays() {
        let video = add("mpeg4.avi").unwrap();
        let sound = video.audio(8000, 800, 8000).unwrap();
        assert!(sound.channels[0].iter().any(|v| v.abs() > 0.05));
    }

    #[test]
    fn a_video_without_a_picture_is_refused_with_advice() {
        for name in ["divx3.avi", "mpeg4.mkv"] {
            let refused = add(name).err().unwrap_or_else(|| panic!("{name} was added")).message;
            assert!(refused.contains(name) && refused.contains("can't show this kind of video") && refused.contains("MP4") && refused.contains("H.264"), "{refused}");
            // the same file, let in by the engine alone
            let mut s = Session::default();
            let done = s.execute("file.import", serde_json::json!({"paths": [sample(name)]})).unwrap();
            let item = ItemId(done["items"][0].as_u64().unwrap());
            assert!(!materials::has_picture(&s.media, item, &s.source(item).unwrap()), "{name}");
        }
    }

    #[test]
    fn broken_files_do_no_harm() {
        register();
        for name in ["mpeg4.avi", "xvid.avi", "mpeg1.avi", "mpeg4.mp4"] {
            let good = std::fs::read(sample(name)).unwrap();
            for turn in 0..24usize {
                let mut bad = good.clone();
                if turn % 4 == 0 {
                    bad.truncate(good.len() * (turn + 1) / 25);
                } else {
                    // the same damage on every run
                    let mut at = turn * 7919;
                    for _ in 0..40 {
                        at = (at * 31 + 17) % bad.len();
                        bad[at] = bad[at].wrapping_mul(17).wrapping_add(turn as u8);
                    }
                }
                let reader: SharedReader = Arc::new(filmcraft_media::reader::MemReader(bad.into()));
                if let Ok(video) = filmcraft_media::reader::open_reader(name, reader, &filmcraft_codecs::reader_openers(), &[]) {
                    for tenth in [0, 25, 11] {
                        let _ = video.video_frame(FrameRequest { time: Tick(tenth * crate::engine::TICKS_PER_SECOND as i64 / 10), scale: 1.0 });
                    }
                }
            }
        }
    }
}
