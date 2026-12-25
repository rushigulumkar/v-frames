//! Effects that v-frames adds to the engine. How they are drawn: `filmcraft_render::vfx::{people, film, repair}`.
//!
//! "Person & Depth" effects read what a model saw in the clip (`filmcraft_render::maps`). Without
//! that, they leave the picture as it is.

use super::vfx::TRACK_CHOICES;
use super::{EffectDef, EffectKind, ang, ch, col, f, fs, video};

const PERSON: &[&str] = &["Video Effects", "Person & Depth"];
const FILM: &[&str] = &["Video Effects", "Film Look"];
const REPAIR: &[&str] = &["Video Effects", "Repair"];

pub const KEEP: &[&str] = &["The person", "The background"];
pub const PARALLAX: &[&str] = &["Slide across", "Small circle", "By keyframes"];

/// An invisible clip that others follow, and the mark of a clip that follows one. Both carry the
/// same key, so they stay together when the controller is cut in two or copied along.
/// They draw nothing: `filmcraft_render::motion_matrix` reads them.
pub const CONTROLLER: &str = "controller";
pub const FOLLOWS: &str = "follows_controller";
pub const KEY: &str = "key";

fn tie(id: &'static str, name: &'static str) -> EffectDef {
    let params = vec![f(KEY, "Key", 0.0, 0.0, 9e15, "")];
    // counts as part of the clip, like Motion, so nothing takes it for a picture effect
    EffectDef { id, name, kind: EffectKind::Video, category: &[], params, intrinsic: true, accelerated: true, float32: true, yuv: true }
}

pub(super) fn defs() -> Vec<EffectDef> {
    vec![
        tie(CONTROLLER, "Controller"),
        tie(FOLLOWS, "Follows a Controller"),
        video(
            "person_cutout",
            "Person Cutout",
            PERSON,
            vec![
                ch("keep", "Keep", KEEP, 0),
                fs("edge", "Grow or Shrink the Edge", 0.0, (-40.0, 40.0), (-20.0, 20.0), "px", 1),
                fs("feather", "Soften the Edge", 0.0, (0.0, 100.0), (0.0, 30.0), "px", 1),
            ],
        ),
        video(
            "portrait_blur",
            "Portrait Blur",
            PERSON,
            vec![
                fs("amount", "Background Blur", 24.0, (0.0, 200.0), (0.0, 60.0), "px", 1),
                f("highlights", "Glowing Highlights", 30.0, 0.0, 100.0, "%"),
            ],
        ),
        video(
            "depth_focus",
            "Depth Focus",
            PERSON,
            vec![
                f("focus", "Focus (0 far, 100 near)", 60.0, 0.0, 100.0, "%"),
                f("range", "Sharp Range", 12.0, 0.0, 100.0, "%"),
                fs("amount", "Blur", 20.0, (0.0, 200.0), (0.0, 60.0), "px", 1),
            ],
        ),
        video(
            "depth_haze",
            "Depth Haze",
            PERSON,
            vec![
                f("density", "Density", 25.0, 0.0, 100.0, "%"),
                f("start", "Clear Until", 35.0, 0.0, 100.0, "%"),
                col("color", "Haze Color", [0.80, 0.85, 0.90, 1.0]),
                f("drift", "Drifting Patches", 25.0, 0.0, 100.0, "%"),
            ],
        ),
        video(
            "depth_parallax",
            "Depth Parallax",
            PERSON,
            vec![
                ch("movement", "Movement", PARALLAX, 0),
                fs("amount", "Amount", 2.5, (0.0, 10.0), (0.0, 6.0), "% of width", 1),
                ang("angle", "Direction", 0.0),
                f("position", "Position", 0.0, -100.0, 100.0, "%"),
            ],
        ),
        video(
            "light_wrap",
            "Light Wrap",
            PERSON,
            vec![
                ch("background", "Background Track", TRACK_CHOICES, 1),
                fs("width", "Width", 18.0, (0.0, 200.0), (0.0, 60.0), "px", 1),
                f("amount", "Amount", 60.0, 0.0, 100.0, "%"),
            ],
        ),
        video(
            "halation",
            "Halation",
            FILM,
            vec![
                f("amount", "Amount", 35.0, 0.0, 100.0, "%"),
                fs("radius", "Radius", 14.0, (0.0, 200.0), (0.0, 60.0), "px", 1),
                f("threshold", "Starts at Brightness", 75.0, 0.0, 100.0, "%"),
                col("color", "Glow Color", [1.0, 0.33, 0.12, 1.0]),
            ],
        ),
        video(
            "film_density",
            "Film Density",
            FILM,
            vec![f("amount", "Color Density", 30.0, 0.0, 100.0, "%"), f("protect", "Protect Skin", 50.0, 0.0, 100.0, "%")],
        ),
        video(
            "film_grain",
            "Film Grain",
            FILM,
            vec![
                f("amount", "Amount", 30.0, 0.0, 100.0, "%"),
                fs("size", "Grain Size", 1.6, (0.5, 8.0), (0.5, 4.0), "px", 1),
                f("color", "Color in the Grain", 25.0, 0.0, 100.0, "%"),
            ],
        ),
        video(
            "motion_blur",
            "Motion Blur",
            FILM,
            vec![f("shutter", "Shutter Angle", 180.0, 0.0, 720.0, "")],
        ),
        video(
            "fringe_repair",
            "Color Fringe Repair",
            REPAIR,
            vec![
                fs("red", "Red Shift at the Edge", 0.0, (-20.0, 20.0), (-6.0, 6.0), "px", 2),
                fs("blue", "Blue Shift at the Edge", 0.0, (-20.0, 20.0), (-6.0, 6.0), "px", 2),
                f("purple", "Remove Purple Edges", 0.0, 0.0, 100.0, "%"),
            ],
        ),
        video(
            "rolling_shutter",
            "Rolling Shutter Repair",
            REPAIR,
            vec![f("readout", "Sensor Readout", 50.0, -100.0, 100.0, "% of a frame")],
        ),
        video(
            "time_denoise",
            "Noise Reduction Across Frames",
            REPAIR,
            vec![f("strength", "Strength", 40.0, 0.0, 100.0, "%"), fs("frames", "Frames on Each Side", 2.0, (1.0, 4.0), (1.0, 4.0), "", 0)],
        ),
        video(
            "band_flicker",
            "Flicker Band Repair",
            REPAIR,
            vec![f("strength", "Strength", 100.0, 0.0, 100.0, "%"), fs("frames", "Frames on Each Side", 4.0, (1.0, 12.0), (1.0, 12.0), "", 0)],
        ),
    ]
}
