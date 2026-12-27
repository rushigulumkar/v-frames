//! Effects that v-frames adds to the engine. How they are drawn: `filmcraft_render::vfx::{people, film, repair, backdrops, prints}`.
//!
//! "Person & Depth" effects read what a model saw in the clip (`filmcraft_render::maps`). Without
//! that, they leave the picture as it is.

use super::vfx::TRACK_CHOICES;
use super::{EffectDef, EffectKind, ang, b, ch, col, f, fs, video};

const PERSON: &[&str] = &["Video Effects", "Person & Depth"];
const FILM: &[&str] = &["Video Effects", "Film Look"];
const REPAIR: &[&str] = &["Video Effects", "Repair"];
const THEMES: &[&str] = &["Video Effects", "Themes"];

/// What `moving_background` can draw.
pub const PATTERNS: &[&str] = &[
    "Mesh Gradient", "Grain Gradient", "Soft Blobs", "Lava", "Silk", "Smoke Ring", "Light Rays", "Nerves", "Cells", "Swirl", "Water", "Line Waves", "Dots", "Grid",
    "Neon Floor", "Sunburst", "Stripes", "Checks", "Confetti", "Stars", "Terrazzo", "Ruled Paper", "Scan Lines", "Lights", "Clouds", "Tiles", "Fans", "Contours", "Plain",
];
const DOTS: &[&str] = &["One Ink", "Four Inks (CMYK)", "Own Colors"];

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
        video(
            "moving_background",
            "Moving Background",
            THEMES,
            vec![
                ch("pattern", "Pattern", PATTERNS, 0),
                col("color1", "Background Color", [0.05, 0.05, 0.09, 1.0]),
                col("color2", "Color 2", [0.35, 0.28, 0.95, 1.0]),
                col("color3", "Color 3", [0.95, 0.35, 0.60, 1.0]),
                col("color4", "Color 4", [1.0, 0.72, 0.35, 1.0]),
                col("color5", "Color 5", [0.25, 0.80, 0.95, 1.0]),
                fs("colors", "Colors Used", 4.0, (2.0, 5.0), (2.0, 5.0), "", 0),
                fs("speed", "Speed", 100.0, (0.0, 1000.0), (0.0, 300.0), "%", 0),
                fs("scale", "Size", 100.0, (10.0, 1000.0), (30.0, 300.0), "%", 0),
                f("amount", "Strength", 50.0, 0.0, 100.0, "%"),
                f("grain", "Grain", 0.0, 0.0, 100.0, "%"),
                fs("seed", "Variation", 1.0, (0.0, 9999.0), (0.0, 100.0), "", 0),
            ],
        ),
        video(
            "halftone",
            "Halftone Dots",
            THEMES,
            vec![
                ch("style", "Style", DOTS, 0),
                fs("size", "Dot Size", 10.0, (2.0, 200.0), (4.0, 40.0), "px", 1),
                f("contrast", "Contrast", 25.0, 0.0, 100.0, "%"),
                ang("angle", "Angle", 0.0),
                col("ink", "Ink", [0.07, 0.07, 0.09, 1.0]),
                col("paper", "Paper", [0.97, 0.95, 0.90, 1.0]),
                f("mix", "Mix", 100.0, 0.0, 100.0, "%"),
            ],
        ),
        video(
            "dither",
            "Dither",
            THEMES,
            vec![
                fs("size", "Pixel Size", 4.0, (1.0, 100.0), (1.0, 20.0), "px", 0),
                fs("steps", "Steps", 2.0, (2.0, 16.0), (2.0, 8.0), "", 0),
                b("own_colors", "Keep Its Own Colors", false),
                col("dark", "Dark Color", [0.06, 0.22, 0.06, 1.0]),
                col("light", "Light Color", [0.61, 0.74, 0.06, 1.0]),
                f("mix", "Mix", 100.0, 0.0, 100.0, "%"),
            ],
        ),
        video(
            "photocopy",
            "Photocopy",
            THEMES,
            vec![
                f("level", "Black Below", 48.0, 0.0, 100.0, "%"),
                f("dirt", "Dirt", 50.0, 0.0, 100.0, "%"),
                col("ink", "Ink", [0.06, 0.06, 0.06, 1.0]),
                col("paper", "Paper", [0.93, 0.92, 0.89, 1.0]),
                f("mix", "Mix", 100.0, 0.0, 100.0, "%"),
            ],
        ),
        video(
            "ribbed_glass",
            "Ribbed Glass",
            THEMES,
            vec![
                fs("size", "Rib Width", 60.0, (3.0, 1000.0), (10.0, 200.0), "px", 0),
                f("strength", "Strength", 60.0, 0.0, 200.0, "%"),
                f("shine", "Shine", 50.0, 0.0, 100.0, "%"),
                fs("blur", "Blur", 4.0, (0.0, 200.0), (0.0, 40.0), "px", 1),
                ang("angle", "Angle", 0.0),
            ],
        ),
        video(
            "pencil_drawing",
            "Pencil Drawing",
            THEMES,
            vec![f("done", "Drawn So Far", 100.0, 0.0, 100.0, "%"), col("color", "Pencil Color", [0.15, 0.15, 0.17, 1.0])],
        ),
        video(
            "old_tape",
            "Old Video Tape",
            THEMES,
            vec![
                f("wear", "Wear", 35.0, 0.0, 100.0, "%"),
                b("edge", "Torn Lower Edge", true),
                b("tracking", "Bad Tracking", false),
                f("mix", "Mix", 100.0, 0.0, 100.0, "%"),
                fs("seed", "Variation", 1.0, (0.0, 9999.0), (0.0, 100.0), "", 0),
            ],
        ),
    ]
}
