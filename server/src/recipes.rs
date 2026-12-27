//! Editing techniques that take many engine commands, each done as one undo step.

use filmcraft_engine::{EngineError, Session};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::balance;
use crate::clean::{self, Patch};
use crate::follow::Followed;
use crate::joins::{self, Join, Pass};
use crate::looks::{self, Title};
use crate::matches;
use crate::seeing::Face;
use crate::controller;
use crate::design::{self, Area};
use crate::engine::{self, TICKS_PER_SECOND};
use crate::error::{AppError, Result};
use crate::materials::{self, Kind};
use crate::pencil::SketchPhoto;
use crate::scene;
use crate::sketch::Sketch;
use crate::sounds;
use crate::stems::{self, Split};
use crate::surface::{self, Surface};
use crate::themes;

pub type Step<T> = std::result::Result<T, EngineError>;

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "recipe", rename_all = "snake_case")]
pub enum Recipe {
    /// Put one material on the timeline: footage on V1 with its sound on A1, voiceovers on A2,
    /// music on A3 and sound effects on A4, so none of them covers another.
    Place {
        item: u64,
        /// A track such as "V2" instead of the usual one.
        onto: Option<String>,
        /// In ticks. Without it, pictures go after the last one and sounds go to the start.
        time: Option<i64>,
        /// Use exactly this time, replacing what is there. Otherwise it moves to the next free spot.
        #[serde(default)]
        exact: bool,
    },
    /// Change the video's shape. Footage is scaled to fill it, never stretched.
    Format {
        width: u32,
        height: u32,
        /// Keep the original and work on a copy, e.g. a 9:16 short from a 16:9 video.
        #[serde(default)]
        copy: bool,
    },
    /// Every second clip on a track is shown closer, which hides jump cuts.
    PunchIns { track: usize, percent: f64 },
    /// A slow move closer (or away, with a negative percentage) over a whole clip.
    PushIn { clips: Vec<u64>, percent: f64 },
    /// Change speed smoothly, in small steps. For clips without sound.
    SpeedRamp { clip: u64, from: f64, to: f64 },
    /// Pictures and videos one after another, each cut on a beat.
    CutToBeat {
        items: Vec<u64>,
        music: u64,
        beats_per_cut: usize,
        #[serde(default)]
        beats: Vec<f64>,
    },
    /// Music gets quieter whenever somebody speaks.
    DuckMusic,
    /// Very short fades on every sound cut, so none of them clicks.
    SmoothSoundCuts,
    /// An empty layer above everything: effects on it change the whole picture underneath.
    AdjustmentLayer,
    /// Turn several clips into one that moves and gets effects as a whole.
    Group { clips: Vec<u64>, name: String },
    /// An invisible clip above these, which they follow when it is moved, turned or resized.
    Controller { clips: Vec<u64> },
    /// These clips follow no controller any more.
    ReleaseController { clips: Vec<u64> },
    /// Make something that should be white or grey neutral.
    WhiteBalance { clips: Vec<u64>, second: f64, area: design::Area },
    /// Clips pop in with a slight overshoot, one after another.
    PopIn {
        clips: Vec<u64>,
        /// How much later each clip comes than the one before.
        #[serde(default = "a_short_wait")]
        stagger_frames: i64,
    },
    LowerThird(design::LowerThird),
    Callout(design::Callout),
    GlassCard(design::Card),
    ProgressBar(design::ProgressBar),
    Counter(design::Counter),
    BarChart(design::BarChart),
    EndCard(design::EndCard),
    Watermark(design::Watermark),
    SplitScreen(design::SplitScreen),
    /// Repeat a sound, such as an ambience, until the video ends.
    LoopSound { clip: u64 },
    /// Give clips the colours of an uploaded .cube file.
    Lut {
        clips: Vec<u64>,
        name: String,
        /// Found by the server.
        #[serde(skip)]
        path: Option<std::path::PathBuf>,
    },
    /// A trace of grain against banding.
    SmoothGradients,
    /// Even out brightness that jumps from frame to frame.
    Deflicker { clip: u64 },
    /// A whoosh, pop, click, hit, riser or bell that lands exactly on a moment.
    SoundEffect(sounds::Effects),
    /// Keep only the person. With a material or a colour, that becomes the new background;
    /// without, the tracks below show.
    RemoveBackground { clip: u64, behind: Option<u64>, color: Option<String> },
    /// A copy of only the person on the top track, so text or pictures in between are behind them.
    BehindPerson { clip: u64 },
    BlurBackground {
        clip: u64,
        #[serde(default = "half")]
        percent: f64,
    },
    /// Focus on one place after filming, or move the focus from one place to another.
    Focus {
        clip: u64,
        /// Across and down in the video, from 0 to 1. Without it, the main face.
        at: Option<[f64; 2]>,
        then: Option<[f64; 2]>,
        /// When the focus begins to move, in seconds of the video, and for how long.
        start: Option<f64>,
        seconds: Option<f64>,
        #[serde(default = "half")]
        percent: f64,
        /// Found by the server: how near the two places are.
        #[serde(skip)]
        near: [f64; 2],
    },
    /// Fog that gets thicker with distance.
    Haze {
        clip: u64,
        #[serde(default = "quarter")]
        percent: f64,
        #[serde(skip)]
        near: f64,
    },
    /// Near things move more than far ones, so a still picture gets some depth.
    Parallax {
        clip: u64,
        #[serde(default = "a_little")]
        percent: f64,
        #[serde(default)]
        circle: bool,
    },
    /// Move the picture so the main face stays well placed, such as in a vertical video.
    FollowFace {
        clip: u64,
        /// Closer by this much, which gives room to move.
        #[serde(default)]
        percent: f64,
        #[serde(skip)]
        found: Vec<(i64, Face)>,
    },
    /// A soft light on the main face, or a shade with a negative percentage.
    LightFace {
        clip: u64,
        #[serde(default = "a_light")]
        percent: f64,
        #[serde(skip)]
        found: Vec<(i64, Face)>,
    },
    /// A title goes along with something in the footage below it.
    FollowObject {
        clip: u64,
        /// Where the thing is when the title begins: across and down in the video, from 0 to 1.
        at: [f64; 2],
        /// How large it is, as a part of the picture's shorter side.
        #[serde(default = "a_thing")]
        size: f64,
        #[serde(skip)]
        found: Followed,
    },
    /// A picture or video on something flat in the footage, such as a screen, a page or a wall.
    OnSurface {
        /// The footage.
        clip: u64,
        /// What to put there.
        item: u64,
        /// The corners in the video, from 0 to 1: top left, top right, bottom right, bottom left.
        corners: [[f64; 2]; 4],
        /// When the corners are there, in seconds of the video. Without it, as the footage begins.
        second: Option<f64>,
        #[serde(skip)]
        found: Surface,
    },
    /// A line that is drawn through points, such as a route.
    DrawLine(design::Line),
    /// A shape that looks drawn by hand, with shading.
    Sketch(Sketch),
    /// A photo drawn again with a pencil, on nothing.
    SketchPhoto(SketchPhoto),
    /// One shape turns into another.
    Morph(design::Morph),
    /// Give clips a look that was saved under a name.
    Look { clips: Vec<u64>, name: String },
    /// A saved title again, with other words.
    SavedTitle {
        name: String,
        start: f64,
        #[serde(default)]
        texts: Vec<String>,
        /// Found by the server.
        #[serde(skip)]
        title: Option<Box<Title>>,
    },
    /// A moving background, a surface or a painting in the style of a theme.
    ThemeBackground(themes::Background),
    /// A title, card, quote, list, chat or other graphic in the style of a theme.
    ThemeGraphic(themes::Piece),
    /// An icon on its own.
    ThemeIcon(themes::IconClip),
    /// Grain, tape, dots or whatever a theme has over the whole picture.
    ThemeFinish(themes::Finish),
    /// The transitions of a theme on the cuts.
    ThemeTransitions(themes::Transitions),
    /// Keep the voice and take away wind, traffic, fans and echo.
    CleanVoice {
        clips: Vec<u64>,
        #[serde(default = "all")]
        percent: f64,
        #[serde(skip)]
        cleaned: Vec<(u64, u64)>,
    },
    /// Lay a patch over something that shouldn't be in the shot.
    RemoveThing {
        clip: u64,
        area: Area,
        /// The second at which the thing is in this area. Without it, the start of the clip.
        second: Option<f64>,
        /// A second at which the thing isn't there. Without it, the place is filled.
        clean_second: Option<f64>,
        #[serde(skip)]
        patch: Patch,
    },
    /// Put a shot that looks alike right after this one.
    MatchCut {
        clip: u64,
        item: u64,
        second: f64,
        #[serde(default = "three")]
        seconds: f64,
        #[serde(default = "one")]
        zoom: f64,
        #[serde(default)]
        shift: [f64; 2],
    },
    /// Something that passes the camera pulls the next shot in.
    ObjectWipe {
        clip: u64,
        #[serde(skip)]
        pass: Pass,
    },
    /// Go from one take of a face to the next without a visible jump.
    SmoothCut {
        clip: u64,
        #[serde(default = "a_moment")]
        frames: i64,
        #[serde(skip)]
        join: Join,
    },
    /// Take a song apart: drums, bass, melody and vocals, each on its own track.
    SplitMusic {
        clips: Vec<u64>,
        #[serde(skip)]
        split: Split,
    },
    /// Fill the gaps in the speech with the sound of the empty room.
    RoomTone {
        /// Found by the server: the recording and where its quiet second begins.
        #[serde(skip)]
        from: Option<(u64, f64)>,
    },
}

const fn a_short_wait() -> i64 {
    4
}

const fn a_light() -> f64 {
    30.0
}

const fn a_thing() -> f64 {
    0.12
}

const fn one() -> f64 {
    1.0
}

const fn three() -> f64 {
    3.0
}

const fn a_moment() -> i64 {
    8
}

const fn half() -> f64 {
    45.0
}

const fn quarter() -> f64 {
    25.0
}

const fn a_little() -> f64 {
    2.5
}

const fn all() -> f64 {
    100.0
}

#[derive(Clone, Debug, Default)]
pub struct Clip {
    pub id: u64,
    pub item: u64,
    pub start: i64,
    pub length: i64,
    pub scale: f64,
    pub linked: bool,
    pub track: usize,
}

pub fn run(s: &mut Session, version: Option<&str>, recipe: Recipe) -> Result<Value> {
    match recipe {
        Recipe::Place { item, onto, time, exact } => engine::change(s, version, "Add to the timeline", |s| place(s, item, onto, time, exact)),
        Recipe::Format { width, height, copy } => engine::change(s, version, &format!("Change to {width} × {height}"), |s| format(s, width, height, copy)),
        Recipe::PunchIns { track, percent } => {
            let zoom = within(percent, 2.0, 50.0, "The zoom")?;
            engine::change(s, version, "Add punch-ins", |s| {
                let clips: Vec<Clip> = clips(s, "video")?.into_iter().filter(|c| c.track == track).collect();
                if clips.len() < 2 {
                    return Err(refuse("Punch-ins need at least two clips on that track"));
                }
                for clip in clips.iter().skip(1).step_by(2) {
                    s.execute("effects.setParam", json!({"clip": clip.id, "effect": "motion", "param": "scale", "value": clip.scale * (1.0 + zoom / 100.0)}))?;
                }
                Ok(json!({"clips": clips.len() / 2}))
            })
        }
        Recipe::PushIn { clips: ids, percent } => {
            let zoom = within(percent, -30.0, 50.0, "The zoom")?;
            engine::change(s, version, "Add a slow push-in", |s| {
                for clip in chosen(s, &ids)? {
                    let last = clip.start + clip.length - s.sequence_rate().tick_of(1).0;
                    key(s, &clip, "scale", clip.start, clip.scale, "easeOut")?;
                    key(s, &clip, "scale", last, clip.scale * (1.0 + zoom / 100.0), "easeIn")?;
                }
                Ok(json!({"clips": ids.len()}))
            })
        }
        Recipe::SpeedRamp { clip, from, to } => {
            within(from, 10.0, 1000.0, "The first speed")?;
            within(to, 10.0, 1000.0, "The last speed")?;
            engine::change(s, version, "Add a speed ramp", |s| speed_ramp(s, clip, from, to))
        }
        Recipe::CutToBeat { items, music, beats_per_cut, beats } => {
            let cuts = cuts(&beats, beats_per_cut, items.len());
            if items.is_empty() || cuts.len() <= items.len() {
                return Err(AppError::bad("The music is too short for that many pictures. Use fewer pictures, or fewer beats for each one."));
            }
            engine::change(s, version, "Cut to the beat", |s| cut_to_beat(s, &items, music, &cuts))
        }
        Recipe::DuckMusic => engine::change(s, version, "Lower music under speech", duck),
        Recipe::SmoothSoundCuts => engine::change(s, version, "Smooth every sound cut", |s| {
            let (mut smoothed, mut left_alone) = (0, 0);
            let all = clips(s, "audio")?;
            for clip in &all {
                for (edge, at) in [("in", clip.start), ("out", clip.start + clip.length)] {
                    // where two pieces touch, the fade plays sound from beyond the cut: keep it too short for a stray word
                    let touches = all.iter().any(|c| c.track == clip.track && if edge == "in" { c.start + c.length == at } else { c.start == at });
                    let frames = if touches { 1 } else { 3 };
                    match s.execute("sequence.applyAudioTransition", json!({"clip": clip.id, "effect": "constant_power", "frames": frames, "edge": edge})) {
                        Ok(_) => smoothed += 1,
                        // a cut that already has a fade, or a clip shorter than the fade
                        Err(_) => left_alone += 1,
                    }
                }
            }
            if smoothed == 0 {
                return Err(refuse("There was no sound cut to smooth"));
            }
            Ok(json!({"smoothed": smoothed, "leftAlone": left_alone}))
        }),
        Recipe::AdjustmentLayer => engine::change(s, version, "Add an adjustment layer", design::adjustment_layer),
        Recipe::LowerThird(d) => engine::change(s, version, "Add a name banner", |s| d.add(s)),
        Recipe::Callout(d) => engine::change(s, version, "Point something out", |s| d.add(s)),
        Recipe::GlassCard(d) => engine::change(s, version, "Add a glass card", |s| d.add(s)),
        Recipe::ProgressBar(d) => engine::change(s, version, "Add a progress bar", |s| d.add(s)),
        Recipe::Counter(d) => engine::change(s, version, "Add a counter", |s| d.add(s)),
        Recipe::BarChart(d) => engine::change(s, version, "Add a bar chart", |s| d.add(s)),
        Recipe::EndCard(d) => engine::change(s, version, "Add an end card", |s| d.add(s)),
        Recipe::Watermark(d) => engine::change(s, version, "Add a watermark", |s| d.add(s)),
        Recipe::SplitScreen(d) => engine::change(s, version, "Split the screen", |s| d.arrange(s)),
        Recipe::LoopSound { clip } => engine::change(s, version, "Repeat a sound to the end", |s| loop_sound(s, clip)),
        Recipe::Lut { clips: ids, path, .. } => {
            let path = path.ok_or_else(|| AppError::not_found("There is no LUT with that name"))?;
            engine::change(s, version, "Apply a LUT", |s| {
                for clip in chosen(s, &ids)? {
                    s.execute("lumetri.setInputLut", json!({"clip": clip.id, "path": path.to_string_lossy()}))?;
                }
                Ok(json!({"clips": ids.len()}))
            })
        }
        Recipe::SmoothGradients => engine::change(s, version, "Protect smooth gradients", design::smooth_gradients),
        Recipe::Deflicker { clip } => engine::change(s, version, "Remove flicker", |s| design::deflicker(s, clip)),
        Recipe::SoundEffect(effects) => engine::change(s, version, "Add sound effects", |s| effects.add(s)),
        Recipe::RoomTone { from } => {
            let (item, second) = from.ok_or_else(|| AppError::bad("No part of this recording is quiet enough to use as room tone"))?;
            engine::change(s, version, "Fill gaps with room tone", |s| design::room_tone(s, item, second))
        }
        recipe @ (Recipe::RemoveBackground { .. } | Recipe::BehindPerson { .. }) => engine::change(s, version, "Cut out the person", |s| scene::run(s, &recipe)),
        recipe @ Recipe::BlurBackground { percent, .. } => {
            within(percent, 1.0, 100.0, "The blur")?;
            engine::change(s, version, "Blur the background", |s| scene::run(s, &recipe))
        }
        recipe @ Recipe::Focus { percent, .. } => {
            within(percent, 1.0, 100.0, "The blur")?;
            engine::change(s, version, "Change the focus", |s| scene::run(s, &recipe))
        }
        recipe @ Recipe::Haze { percent, .. } => {
            within(percent, 1.0, 100.0, "The haze")?;
            engine::change(s, version, "Add haze", |s| scene::run(s, &recipe))
        }
        recipe @ Recipe::Parallax { percent, .. } => {
            within(percent, 0.2, 10.0, "The movement")?;
            engine::change(s, version, "Add depth to the movement", |s| scene::run(s, &recipe))
        }
        recipe @ Recipe::FollowFace { .. } => engine::change(s, version, "Keep the face in the frame", |s| scene::run(s, &recipe)),
        recipe @ Recipe::LightFace { .. } => engine::change(s, version, "Light the face", |s| scene::run(s, &recipe)),
        Recipe::OnSurface { clip, item, found, .. } => engine::change(s, version, "Put a picture on a surface", |s| surface::put(s, clip, item, &found)),
        recipe @ Recipe::FollowObject { .. } => engine::change(s, version, "Follow an object", |s| scene::run(s, &recipe)),
        Recipe::DrawLine(d) => engine::change(s, version, "Draw a line", |s| d.add(s)),
        Recipe::Sketch(d) => engine::change(s, version, "Draw by hand", |s| d.add(s)),
        Recipe::SketchPhoto(d) => engine::change(s, version, "Draw a photo", |s| d.add(s)),
        Recipe::Morph(d) => engine::change(s, version, "Turn one shape into another", |s| d.add(s)),
        Recipe::ThemeBackground(d) => engine::change(s, version, "Add a theme background", |s| d.add(s)),
        Recipe::ThemeGraphic(d) => engine::change(s, version, "Add a theme graphic", |s| d.add(s)),
        Recipe::ThemeIcon(d) => engine::change(s, version, "Add an icon", |s| d.add(s)),
        Recipe::ThemeFinish(d) => engine::change(s, version, "Add a theme finish", |s| d.add(s)),
        Recipe::ThemeTransitions(d) => engine::change(s, version, "Add theme transitions", |s| d.add(s)),
        Recipe::Look { clips, name } => engine::change(s, version, "Apply a saved look", |s| looks::apply(s, &clips, &name)),
        Recipe::SavedTitle { title, start, texts, .. } => {
            let title = title.ok_or_else(|| AppError::not_found("There is no saved title with that name"))?;
            engine::change(s, version, "Add a saved title", |s| looks::place(s, &title, start, &texts))
        }
        Recipe::RemoveThing { clip, patch, .. } => engine::change(s, version, "Take something out of the picture", |s| clean::remove_thing(s, clip, &patch)),
        Recipe::MatchCut { clip, item, second, seconds, zoom, shift } => engine::change(s, version, "Match cut", |s| matches::match_cut(s, clip, item, second, seconds, zoom, shift)),
        Recipe::ObjectWipe { clip, pass } => engine::change(s, version, "Wipe with a passing object", |s| joins::object_wipe(s, clip, &pass)),
        Recipe::SmoothCut { clip, frames, join } => engine::change(s, version, "Smooth a cut", |s| joins::smooth_cut(s, clip, frames, &join)),
        Recipe::SplitMusic { split, .. } => engine::change(s, version, "Take the music apart", |s| stems::lay_out(s, &split)),
        recipe @ Recipe::CleanVoice { .. } => engine::change(s, version, "Clean the voice", |s| scene::run(s, &recipe)),
        Recipe::Group { clips: ids, name } => engine::change(s, version, "Group clips", |s| {
            if ids.is_empty() {
                return Err(refuse("Choose the clips to group"));
            }
            s.execute("timeline.select", json!({"clips": ids}))?;
            s.execute("clip.nest", json!({"name": name}))
        }),
        Recipe::WhiteBalance { clips, second, area } => engine::change(s, version, "Balance the white", |s| balance::white(s, &clips, second, area)),
        Recipe::Controller { clips } => engine::change(s, version, "Add a controller", |s| controller::add(s, &clips)),
        Recipe::ReleaseController { clips } => engine::change(s, version, "Release from the controller", |s| controller::release(s, &clips)),
        Recipe::PopIn { clips: ids, stagger_frames } => engine::change(s, version, "Pop clips in", |s| {
            let rate = s.sequence_rate();
            for (i, clip) in chosen(s, &ids)?.iter().enumerate() {
                let at = |frame: i64| clip.start + rate.tick_of(frame + stagger_frames.clamp(0, 30) * i as i64).0;
                if at(12) >= clip.start + clip.length {
                    return Err(refuse("One of these clips is too short to pop in"));
                }
                for (frame, size, ease) in [(0, 0.6, "easeOut"), (7, 1.06, "easeOut"), (12, 1.0, "easeIn")] {
                    key(s, clip, "scale", at(frame), clip.scale * size, ease)?;
                }
                for (frame, seen) in [(0, 0.0), (4, 100.0)] {
                    s.execute("effects.setParam", json!({"clip": clip.id, "effect": "opacity", "param": "opacity", "value": seen, "time": at(frame), "keyframe": true, "interp": "linear"}))?;
                }
            }
            Ok(json!({"clips": ids.len()}))
        }),
    }
}

fn place(s: &mut Session, item: u64, onto: Option<String>, time: Option<i64>, exact: bool) -> Step<Value> {
    let kind = Kind::ALL.into_iter().find(|k| materials::items_of(s, *k).contains(&item)).ok_or_else(|| refuse("Add this file to the materials first"))?;
    let (home, picture) = match kind {
        Kind::Video | Kind::Image | Kind::Reference => ("V1", true),
        Kind::Voiceover => ("A2", false),
        Kind::Music => ("A3", false),
        Kind::Sound => ("A4", false),
    };
    let length = s.project.item(filmcraft_engine::project::ItemId(item)).map_or(0, |i| i.duration().0);
    let track = match (onto.filter(|t| t.starts_with('V') == picture), kind, time) {
        (Some(track), ..) => track,
        // an effect belongs on its moment: it takes another track rather than a later time
        (None, Kind::Sound, Some(time)) => crate::sounds::free_track(s, time.max(0), length)?,
        _ => home.into(),
    };
    // V1 carries the main sound. A video laid over it comes without its own.
    let with_sound = kind == Kind::Video && track == "V1";
    let mut busy = Vec::new();
    for (list, letter) in [("video", 'V'), ("audio", 'A')] {
        for clip in clips(s, list)? {
            let on = format!("{letter}{}", clip.track + 1);
            if on == track || (with_sound && on == "A1") {
                busy.push((clip.start, clip.start + clip.length));
            }
        }
    }
    let last = busy.iter().map(|(_, end)| *end).max().unwrap_or(0);
    let wanted = time.unwrap_or(if picture { last } else { 0 }).max(0);
    let at = if exact { wanted } else { free_spot(busy, wanted, length) };
    let mut request = json!({"item": item, "track": track, "time": at});
    if with_sound {
        request["audioTrack"] = json!("A1");
    } else if picture {
        request["audio"] = json!(false);
    }
    let placed = s.execute("timeline.place", request)?;
    if picture {
        let new: Vec<u64> = placed["clips"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect();
        let shown: Vec<u64> = clips(s, "video")?.into_iter().map(|c| c.id).filter(|id| new.contains(id)).collect();
        s.execute("clip.fillFrame", json!({"clips": shown}))?;
    }
    Ok(json!({"clips": placed["clips"], "track": track, "time": at, "withSound": with_sound || !picture}))
}

/// The first moment from `from` where `length` fits between the busy stretches.
fn free_spot(mut busy: Vec<(i64, i64)>, from: i64, length: i64) -> i64 {
    busy.sort_unstable();
    let mut at = from;
    for (start, end) in busy {
        if start >= at + length {
            break;
        }
        at = at.max(end);
    }
    at
}

fn format(s: &mut Session, width: u32, height: u32, copy: bool) -> Step<Value> {
    if copy {
        let same = s.active_sequence().is_some_and(|q| (q.settings.width, q.settings.height) == (width, height));
        let original = s.state.active_sequence.ok_or(EngineError::NoSequence)?;
        s.execute("project.select", json!({"items": [original.0]}))?;
        let made = s.execute("edit.duplicate", json!({}))?;
        s.execute("sequence.open", json!({"item": made["items"][0]}))?;
        // another version in the same shape keeps the size and place of every picture
        if same {
            return Ok(json!({"filled": 0}));
        }
    }
    s.execute("sequence.settings", json!({"width": width, "height": height}))?;
    let mut footage = materials::items_of(s, Kind::Video);
    footage.extend(materials::items_of(s, Kind::Image));
    let ids: Vec<u64> = clips(s, "video")?.into_iter().filter(|c| footage.contains(&c.item)).map(|c| c.id).collect();
    if !ids.is_empty() {
        s.execute("clip.fillFrame", json!({"clips": ids}))?;
    }
    Ok(json!({"filled": ids.len()}))
}

const RAMP_STEPS: i64 = 10;

/// The engine saves speed keyframes but doesn't render them yet, so a ramp is made of short pieces
/// whose speeds change little by little.
fn speed_ramp(s: &mut Session, id: u64, from: f64, to: f64) -> Step<Value> {
    let clip = chosen(s, &[id])?.remove(0);
    if clip.linked {
        return Err(refuse("This clip has sound linked to it. Place the video without its sound, then add the ramp."));
    }
    let rate = s.sequence_rate();
    let frames = clip.length / rate.tick_of(1).0.max(1);
    let steps = RAMP_STEPS.min(frames / 3);
    if steps < 2 {
        return Err(refuse("This clip is too short for a speed ramp"));
    }
    let track = format!("V{}", clip.track + 1);
    let first = rate.frame_at(filmcraft_engine::time::Tick(clip.start));
    for i in 1..steps {
        s.execute("timeline.razor", json!({"time": rate.tick_of(first + frames * i / steps).0, "track": track}))?;
    }
    let end = clip.start + clip.length;
    let mut pieces: Vec<Clip> = clips(s, "video")?.into_iter().filter(|c| c.track == clip.track && c.start >= clip.start && c.start < end).collect();
    pieces.sort_by_key(|c| c.start);
    let speeds = speeds(from, to, pieces.len());
    // From the last piece back, so each change of length doesn't move the pieces still to do.
    for (piece, speed) in pieces.iter().zip(&speeds).rev() {
        s.execute("clip.speedDuration", json!({"clips": [piece.id], "speed": speed, "ripple": true, "interpolation": "opticalFlow"}))?;
    }
    Ok(json!({"pieces": pieces.iter().map(|p| p.id).collect::<Vec<_>>(), "speeds": speeds}))
}

/// Even steps to the ear and eye: each speed is the one before times the same amount.
fn speeds(from: f64, to: f64, count: usize) -> Vec<f64> {
    let last = count.saturating_sub(1).max(1) as f64;
    (0..count).map(|i| engine::round(from * (to / from).powf(i as f64 / last))).collect()
}

/// Cut times in seconds: the start, then every `per_cut` beats.
fn cuts(beats: &[f64], per_cut: usize, pictures: usize) -> Vec<f64> {
    let mut found = vec![0.0];
    found.extend(beats.iter().copied().filter(|b| *b > 0.2).skip(per_cut.max(1) - 1).step_by(per_cut.max(1)).take(pictures));
    found
}

fn cut_to_beat(s: &mut Session, items: &[u64], music: u64, cuts: &[f64]) -> Step<Value> {
    let rate = s.sequence_rate();
    let frame = |second: f64| rate.tick_of((second * TICKS_PER_SECOND / rate.tick_of(1).0.max(1) as f64).round() as i64).0;
    let mut placed = Vec::new();
    for (item, cut) in items.iter().zip(cuts.windows(2)) {
        let (from, to) = (frame(cut[0]), frame(cut[1]));
        let done = s.execute("timeline.place", json!({"item": item, "track": "V1", "time": from, "duration": to - from, "audio": false}))?;
        placed.extend(done["clips"].as_array().into_iter().flatten().filter_map(Value::as_u64));
    }
    s.execute("clip.fillFrame", json!({"clips": placed}))?;
    let end = frame(cuts[items.len()]);
    s.execute("timeline.place", json!({"item": music, "track": "A3", "time": 0, "duration": end}))?;
    Ok(json!({"clips": placed, "seconds": engine::round(end as f64 / TICKS_PER_SECOND)}))
}

fn duck(s: &mut Session) -> Step<Value> {
    let music = materials::items_of(s, Kind::Music);
    let mut speech = materials::items_of(s, Kind::Voiceover);
    speech.extend(materials::items_of(s, Kind::Video));
    let sounds = clips(s, "audio")?;
    let of = |items: &[u64]| sounds.iter().filter(|c| items.contains(&c.item)).map(|c| c.id).collect::<Vec<u64>>();
    let (music, speech) = (of(&music), of(&speech));
    if music.is_empty() || speech.is_empty() {
        return Err(refuse("This needs music and speech on the timeline"));
    }
    s.execute("essentialSound.setType", json!({"clips": speech, "type": "dialogue"}))?;
    s.execute("essentialSound.setType", json!({"clips": music, "type": "music"}))?;
    s.execute("essentialSound.generateDucking", json!({"clips": music}))
}

fn loop_sound(s: &mut Session, id: u64) -> Step<Value> {
    const MOST: usize = 200;
    let sound = clips(s, "audio")?.into_iter().find(|c| c.id == id).ok_or_else(|| refuse("Choose a clip on a sound track"))?;
    let end = clips(s, "video")?.iter().map(|c| c.start + c.length).max().unwrap_or(0);
    if sound.start + sound.length >= end {
        return Err(refuse("This sound already reaches the end of the video"));
    }
    // each copy starts before the last one ends, and the two blend, so the join has no hole or bump
    let rate = s.sequence_rate();
    let frame = rate.tick_of(1).0.max(1);
    let half_second = (crate::engine::TICKS_PER_SECOND / 2.0) as i64;
    let blend = (half_second.min(sound.length / 4) / frame * frame).max(frame);
    let step = sound.length - blend;
    let first = format!("A{}", sound.track + 1);
    let busy: Vec<usize> = clips(s, "audio")?.iter().filter(|c| c.id != id && c.start < end && c.start + c.length > sound.start).map(|c| c.track).collect();
    if busy.contains(&sound.track) {
        return Err(refuse("Something else is on this track later on. Move the sound to an empty track first"));
    }
    let tracks = s.execute("sequence.inspect", json!({}))?["audio"].as_array().map_or(0, Vec::len);
    let mut second = (sound.track + 1..tracks).find(|t| !busy.contains(t)).map_or_else(|| "new".to_string(), |t| format!("A{}", t + 1));
    let (mut at, mut made) = (sound.start + step, Vec::new());
    while at + blend < end {
        if made.len() >= MOST {
            return Err(refuse("This sound is too short to repeat for the whole video"));
        }
        let track = if made.len() % 2 == 0 { second.clone() } else { first.clone() };
        // a copy keeps the level, the effects and the kind of sound
        s.execute("timeline.move", json!({"moves": [{"clip": id, "track": track, "time": at}], "copy": true, "linked": false, "insert": false}))?;
        let copy = clips(s, "audio")?.into_iter().find(|c| c.item == sound.item && c.start == at && c.id != id).ok_or_else(|| refuse("The sound could not be copied"))?;
        second = if made.is_empty() { format!("A{}", copy.track + 1) } else { second };
        if at + copy.length > end {
            s.execute("timeline.trim", json!({"clip": copy.id, "edge": "out", "mode": "regular", "delta": end - at - copy.length, "linked": false}))?;
        }
        made.push(copy.id);
        at += step;
    }
    let frames = (blend / frame).max(1);
    let last = made.len();
    for (i, clip) in std::iter::once(id).chain(made.iter().copied()).enumerate() {
        for edge in ["in", "out"] {
            // a fade that is already there stays
            let outside = (i == 0 && edge == "in") || (i == last && edge == "out");
            let faded = s.execute("sequence.applyAudioTransition", json!({"clip": clip, "effect": "constant_power", "frames": frames, "edge": edge}));
            if !outside {
                faded?;
            }
        }
    }
    Ok(json!({"clips": made, "blendSeconds": blend as f64 / crate::engine::TICKS_PER_SECOND}))
}

fn key(s: &mut Session, clip: &Clip, param: &str, time: i64, value: f64, ease: &str) -> Step<Value> {
    s.execute("effects.setParam", json!({"clip": clip.id, "effect": "motion", "param": param, "value": value, "time": time, "keyframe": true, "interp": ease}))
}

pub fn chosen(s: &mut Session, ids: &[u64]) -> Step<Vec<Clip>> {
    let all = clips(s, "video")?;
    let found: Vec<Clip> = ids.iter().filter_map(|id| all.iter().find(|c| c.id == *id).cloned()).collect();
    if found.is_empty() || found.len() != ids.len() {
        return Err(refuse("Choose clips that are on a video track"));
    }
    Ok(found)
}

pub fn clips(s: &mut Session, kind: &str) -> Step<Vec<Clip>> {
    let sequence = s.execute("sequence.inspect", json!({}))?;
    let tracks = sequence[kind].as_array().cloned().unwrap_or_default();
    Ok(tracks
        .iter()
        .enumerate()
        .flat_map(|(track, t)| t["items"].as_array().into_iter().flatten().filter_map(move |c| clip(track, c)))
        .collect())
}

fn clip(track: usize, c: &Value) -> Option<Clip> {
    let motion = c["effects"].as_array().into_iter().flatten().find(|e| e["effect"] == "motion");
    Some(Clip {
        id: c["clip"].as_u64()?,
        item: c["item"].as_u64()?,
        start: c["start"].as_i64()?,
        length: c["duration"].as_i64()?,
        scale: motion.and_then(|m| number(m["params"]["scale"]["value"].as_str()?)).unwrap_or(100.0),
        linked: !c["link"].is_null(),
        track,
    })
}

/// The engine shows a value as `Float(100.0)`.
fn number(shown: &str) -> Option<f64> {
    shown.strip_prefix("Float(")?.strip_suffix(')')?.parse().ok()
}

pub fn refuse(why: &str) -> EngineError {
    EngineError::Other(why.into())
}

fn within(value: f64, low: f64, high: f64, what: &str) -> Result<f64> {
    if (low..=high).contains(&value) { Ok(value) } else { Err(AppError::bad(format!("{what} must be from {low} to {high} percent"))) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reel(texts: usize) -> Session {
        let mut s = Session::default();
        s.execute("file.newSequence", json!({"name": "Test", "width": 1080, "height": 1920, "fps": 30})).unwrap();
        for i in 0..texts {
            s.execute("graphics.newText", json!({"text": "Hi", "track": 0, "time": s.sequence_rate().tick_of(60 * i as i64).0, "seconds": 2, "newClip": true})).unwrap();
        }
        s
    }

    #[test]
    fn a_ramp_speeds_up_step_by_step() {
        assert_eq!(speeds(100.0, 400.0, 3), [100.0, 200.0, 400.0]);
    }

    #[test]
    fn cuts_land_on_beats() {
        assert_eq!(cuts(&[0.0, 0.5, 1.0, 1.5, 2.0], 2, 2), [0.0, 1.0, 2.0]);
        assert_eq!(cuts(&[0.5, 1.0], 1, 5).len(), 3);
    }

    #[test]
    fn a_new_clip_goes_to_the_next_free_spot() {
        assert_eq!(free_spot(vec![], 5, 10), 5);
        assert_eq!(free_spot(vec![(0, 10), (12, 20)], 0, 2), 10);
        assert_eq!(free_spot(vec![(12, 20), (0, 10)], 0, 5), 20);
        assert_eq!(free_spot(vec![(0, 10)], 15, 5), 15);
    }

    #[test]
    fn engine_numbers_are_read() {
        assert_eq!(number("Float(112.5)"), Some(112.5));
        assert_eq!(number("Vec2(1, 2)"), None);
    }

    #[test]
    fn punch_ins_change_every_second_clip() {
        let mut s = reel(3);
        run(&mut s, None, Recipe::PunchIns { track: 0, percent: 15.0 }).unwrap();
        let scales: Vec<f64> = clips(&mut s, "video").unwrap().iter().map(|c| c.scale.round()).collect();
        assert_eq!(scales, [100.0, 115.0, 100.0]);
        assert_eq!(s.undo().as_deref(), Some("Add punch-ins"));
    }

    #[test]
    fn an_adjustment_layer_covers_the_whole_video() {
        let mut s = reel(2);
        let length = s.active_sequence().unwrap().duration();
        run(&mut s, None, Recipe::AdjustmentLayer).unwrap();
        let q = s.active_sequence().unwrap();
        // the footage is on V1, so the first free track above it is V2
        assert_eq!(q.video_tracks[1].items.len(), 1);
        assert_eq!(q.duration(), length);
    }

    #[test]
    fn a_copy_in_the_same_shape_keeps_the_size_of_a_logo() {
        let file = std::env::temp_dir().join(format!("vframes-logo-{}.png", std::process::id()));
        image::RgbImage::new(40, 20).save(&file).unwrap();
        let mut s = reel(1);
        let item = materials::import(&mut s, &file, Kind::Image).unwrap()["item"].as_u64().unwrap();
        s.execute("timeline.place", json!({"item": item, "track": "V2", "time": 0})).unwrap();
        let of = |s: &mut Session| clips(s, "video").unwrap().into_iter().find(|c| c.item == item).unwrap();
        let logo = of(&mut s).id;
        s.execute("effects.setParam", json!({"clip": logo, "effect": "motion", "param": "scale", "value": 30.0})).unwrap();
        run(&mut s, None, Recipe::Format { width: 1080, height: 1920, copy: true }).unwrap();
        assert_ne!(of(&mut s).id, logo);
        assert_eq!(of(&mut s).scale, 30.0);
        // in another shape the pictures fill the frame, as before
        run(&mut s, None, Recipe::Format { width: 1920, height: 1080, copy: true }).unwrap();
        assert!(of(&mut s).scale > 100.0);
        std::fs::remove_file(file).unwrap();
    }

    #[test]
    fn a_vertical_copy_leaves_the_original_alone() {
        let mut s = reel(1);
        let original = s.state.active_sequence.unwrap();
        run(&mut s, None, Recipe::Format { width: 1920, height: 1080, copy: true }).unwrap();
        assert_ne!(s.state.active_sequence, Some(original));
        assert_eq!(s.project.sequence(original).unwrap().settings.width, 1080);
        assert_eq!(s.active_sequence().unwrap().settings.width, 1920);
        // a person can go back, and an edit planned on the copy is then outdated
        let on_the_copy = engine::version(&s);
        engine::open_video(&mut s, original.0).unwrap();
        assert_eq!(s.active_sequence().unwrap().settings.width, 1080);
        assert_ne!(engine::version(&s), on_the_copy);
        assert!(engine::open_video(&mut s, 999_999).is_err());
    }
}
