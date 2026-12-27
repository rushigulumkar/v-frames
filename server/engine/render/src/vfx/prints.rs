//! Pictures as other things show them: printed dots, few colours, a copier, ribbed glass and tape.

use std::sync::LazyLock;

use filmcraft_project::EffectInstance;
use ntsc_rs::yiq_fielding::Rgbx;
use ntsc_rs::{Context, NtscEffect};
use rayon::prelude::*;

use super::{FxCtx, Image, bv, chv, cv, dec, enc, fv, hash01, lerp3, luma, noise3, between};
use crate::effects::gaussian;

/// Its worker threads are started once, not for every frame.
static TAPE: LazyLock<Context> = LazyLock::new(Context::new);

fn shown(p: [f32; 4]) -> [f32; 3] {
    enc(Image::unpremul(p)).map(|v| v.clamp(0.0, 1.0))
}

fn color(e: &EffectInstance, id: &str, cx: &FxCtx) -> [f32; 3] {
    let c = cv(e, id, cx);
    [c[0], c[1], c[2]]
}

/// Change every pixel from what the whole picture shows around it.
fn redraw(img: &mut Image, mix: f32, f: impl Fn(&Image, f32, f32) -> [f32; 3] + Sync) {
    let from = img.clone();
    let w = img.w;
    img.px.par_chunks_mut(w * 4).enumerate().for_each(|(y, row)| {
        for (x, p) in row.chunks_mut(4).enumerate() {
            let alpha = p[3];
            if alpha <= 0.0 {
                continue;
            }
            let before = shown([p[0], p[1], p[2], p[3]]);
            let c = dec(lerp3(before, f(&from, x as f32 + 0.5, y as f32 + 0.5), mix));
            for (v, c) in p.iter_mut().zip(c) {
                *v = c * alpha;
            }
        }
    });
}

/// Dots that are larger where there is more ink. With CMYK there are four sheets of dots, each at
/// its own angle, as in magazines.
pub fn halftone(img: &mut Image, e: &EffectInstance, cx: &FxCtx) {
    let size = (fv(e, "size", cx) * cx.px_scale).max(2.0);
    let (style, contrast) = (chv(e, "style"), 1.0 + fv(e, "contrast", cx) / 50.0);
    let (ink, paper) = (color(e, "ink", cx), color(e, "paper", cx));
    let turn = fv(e, "angle", cx).to_radians();
    // the dot next to an edge should know what is there, not one lucky pixel
    let mut soft = img.clone();
    gaussian(&mut soft, size * 0.3, size * 0.3, true);
    soft.px.par_chunks_mut(4).for_each(|p| {
        let c = shown([p[0], p[1], p[2], p[3]]);
        p[..3].copy_from_slice(&c);
    });
    let soft = &soft;
    let dot = |x: f32, y: f32, angle: f32, ink: &dyn Fn([f32; 3]) -> f32| {
        let (s, c) = angle.sin_cos();
        let (u, v) = ((x * c + y * s) / size, (y * c - x * s) / size);
        let mut most = 0.0f32;
        // a dot can be larger than its own place
        for (gu, gv) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
            let (cu, cv) = ((u - 0.5).floor() + gu + 0.5, (v - 0.5).floor() + gv + 0.5);
            let at = ((cu * c - cv * s) * size, (cu * s + cv * c) * size);
            let c = soft.sample_bilinear_clamped(at.0, at.1);
            let much = ((ink([c[0], c[1], c[2]]) - 0.5) * contrast + 0.5).clamp(0.0, 1.0);
            let r = 0.74 * much.sqrt();
            most = most.max(between(0.7, -0.7, ((u - cu).hypot(v - cv) - r) * size));
        }
        most
    };
    redraw(img, fv(e, "mix", cx) / 100.0, |from, x, y| {
        if style == 1 {
            let mut c = paper;
            let sheets: [([f32; 3], f32, usize); 4] = [([0.0, 0.62, 0.89], 15.0, 0), ([0.90, 0.0, 0.49], 75.0, 1), ([1.0, 0.90, 0.0], 0.0, 2), ([0.08, 0.08, 0.10], 45.0, 3)];
            for (ink, angle, i) in sheets {
                let much = dot(x, y, turn + angle.to_radians(), &|c| {
                    let k = 1.0 - c[0].max(c[1]).max(c[2]);
                    if i == 3 { k * k } else { 1.0 - c[i] - k * k * 0.6 }
                });
                for (v, ink) in c.iter_mut().zip(ink) {
                    *v *= 1.0 - much * (1.0 - ink);
                }
            }
            c
        } else {
            let much = dot(x, y, turn + 0.785, &|c| 1.0 - luma(c));
            let ink = if style == 2 { shown(from.sample_bilinear_clamped(x, y)) } else { ink };
            lerp3(paper, ink, much)
        }
    });
}

/// Large pixels in a few colours, mixed in the pattern of old screens and consoles.
pub fn dither(img: &mut Image, e: &EffectInstance, cx: &FxCtx) {
    const ORDER: [[f32; 4]; 4] = [[0.0, 8.0, 2.0, 10.0], [12.0, 4.0, 14.0, 6.0], [3.0, 11.0, 1.0, 9.0], [15.0, 7.0, 13.0, 5.0]];
    let size = (fv(e, "size", cx) * cx.px_scale).round().max(1.0);
    let steps = fv(e, "steps", cx).round().max(2.0) - 1.0;
    let own = bv(e, "own_colors");
    let (dark, light) = (color(e, "dark", cx), color(e, "light", cx));
    redraw(img, fv(e, "mix", cx) / 100.0, |from, x, y| {
        let (gx, gy) = ((x / size).floor(), (y / size).floor());
        let c = shown(from.sample_bilinear_clamped((gx + 0.5) * size, (gy + 0.5) * size));
        let lift = (ORDER[gy as usize % 4][gx as usize % 4] + 0.5) / 16.0;
        let step = |v: f32| ((v * steps + lift).floor() / steps).clamp(0.0, 1.0);
        if own { c.map(step) } else { lerp3(dark, light, step(luma(c))) }
    });
}

/// Black and white with nothing in between, and dirt on the glass.
pub fn photocopy(img: &mut Image, e: &EffectInstance, cx: &FxCtx) {
    let level = fv(e, "level", cx) / 100.0;
    let dirt = fv(e, "dirt", cx) / 100.0;
    let (ink, paper) = (color(e, "ink", cx), color(e, "paper", cx));
    let cell = (1.6 * cx.px_scale).max(1.0);
    // a new sheet about eight times a second
    let sheet = (cx.seconds * 8.0) as i64;
    let mut around = img.clone();
    gaussian(&mut around, 26.0 * cx.px_scale, 26.0 * cx.px_scale, true);
    redraw(img, fv(e, "mix", cx) / 100.0, |from, x, y| {
        let v = luma(shown(from.sample_bilinear_clamped(x, y)));
        // compared with its surroundings, so a face in the shade keeps its features
        let near = luma(shown(around.sample_bilinear_clamped(x, y)));
        let (gx, gy) = ((x / cell) as i64, (y / cell) as i64);
        let speck = hash01(gx, gy, sheet, 5);
        let patch = noise3(x / cell / 90.0, y / cell / 90.0, sheet as f32 * 3.7, 9);
        let edge = level * 0.6 + near * 0.4 + (speck - 0.5) * 0.35 * dirt + patch * 0.16 * dirt;
        let mut black = between(0.035, -0.035, v - edge);
        if speck > 1.0 - 0.012 * dirt {
            black = 1.0 - black;
        }
        lerp3(paper, ink, black)
    });
}

/// Upright glass rods in front of the picture. Each shows a squeezed copy of what is behind it.
pub fn ribbed_glass(img: &mut Image, e: &EffectInstance, cx: &FxCtx) {
    let size = (fv(e, "size", cx) * cx.px_scale).max(3.0);
    let strength = fv(e, "strength", cx) / 100.0;
    let shine = fv(e, "shine", cx) / 100.0;
    let (sin, cos) = fv(e, "angle", cx).to_radians().sin_cos();
    let blur = fv(e, "blur", cx) * cx.px_scale;
    let mut from = img.clone();
    if blur > 0.3 {
        gaussian(&mut from, blur, blur, true);
    }
    let from = &from;
    let w = img.w;
    img.px.par_chunks_mut(w * 4).enumerate().for_each(|(y, row)| {
        for (x, p) in row.chunks_mut(4).enumerate() {
            let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
            let along = x * cos + y * sin;
            let v = along / size - (along / size).floor() - 0.5;
            let push = v * 2.0 * (0.4 + 1.6 * v * v) * strength * size * 1.8;
            let c = from.sample_bilinear_clamped(x + push * cos, y + push * sin);
            let light = shine * (0.22 * between(0.34, 0.5, v.abs()) - 0.20 * between(0.42, 0.5, -v) + 0.10 * between(0.16, 0.0, (v + 0.22).abs()));
            let alpha = c[3];
            for (p, c) in p[..3].iter_mut().zip(c) {
                *p = (c * (1.0 + light) + light.max(0.0) * 0.006 * alpha).max(0.0);
            }
            p[3] = c[3];
        }
    });
}

/// A tape from the 1980s, worked out from the signal itself by ntsc-rs.
pub fn old_tape(img: &mut Image, e: &EffectInstance, cx: &FxCtx) {
    let wear = fv(e, "wear", cx) / 100.0;
    let mut tape = NtscEffect::default();
    tape.random_seed = fv(e, "seed", cx) as i32;
    tape.snow_intensity = 0.0004 + 0.02 * wear * wear;
    tape.composite_noise.settings.intensity = 0.02 + 0.09 * wear;
    tape.luma_noise.settings.intensity = 0.006 + 0.03 * wear;
    tape.chroma_noise.settings.intensity = 0.04 + 0.22 * wear;
    tape.chroma_phase_noise_intensity = 0.02 * wear;
    tape.chroma_delay_horizontal = 1.5 * wear;
    tape.head_switching.enabled = bv(e, "edge");
    tape.tracking_noise.enabled = bv(e, "tracking");
    tape.vhs_settings.enabled = true;
    // tape had 480 lines, whatever the size of the picture here
    let scale = img.h as f32 / 480.0;
    let mut px: Vec<f32> = img.px.par_chunks(4).flat_map_iter(|p| { let c = shown([p[0], p[1], p[2], p[3]]); [c[0], c[1], c[2], 1.0] }).collect();
    let frame = (cx.seconds * cx.frame_rate).round().max(0.0) as usize;
    tape.apply_effect_to_buffer::<Rgbx, f32>(&TAPE, (img.w, img.h), &mut px, frame, [scale, scale]);
    let mix = fv(e, "mix", cx) / 100.0;
    img.px.par_chunks_mut(4).zip(px.par_chunks(4)).for_each(|(p, c)| {
        let (alpha, c) = (p[3], dec([c[0], c[1], c[2]].map(|v| v.clamp(0.0, 1.0))));
        for (v, c) in p[..3].iter_mut().zip(c) {
            *v += (c * alpha - *v) * mix;
        }
    });
}

/// A drawing made by v-frames (`server/src/pencil.rs`), as far as the pencil has come. The red of
/// each pixel says when its first stroke came, the blue when its last, and the green how much of the
/// ink belongs to the lines, which are there before the shading begins.
pub fn pencil_drawing(img: &mut Image, e: &EffectInstance, cx: &FxCtx) {
    /// The same as in `server/src/pencil.rs`.
    const LINES: f32 = 0.4;
    let (done, color) = (fv(e, "done", cx) / 100.0, super::lin(cv(e, "color", cx)));
    let when = |v: f32| (enc([v.clamp(0.0, 1.0); 3])[0] * 255.0 - 20.0) / 64.0;
    img.px.par_chunks_exact_mut(4).for_each(|p| {
        let much = p[3];
        if much <= 0.0 {
            return;
        }
        let (first, last) = (when(p[0] / much), when(p[2] / much));
        let lines = when(p[1] / much).clamp(0.0, 1.0);
        let shade = first.max(LINES);
        let there = if done >= 1.0 {
            1.0
        } else if done <= 0.0 {
            0.0
        } else {
            let drawn = ((done - first) / 0.015).clamp(0.0, 1.0);
            let shaded = ((done - shade) / (last - shade).max(0.015)).clamp(0.0, 1.0);
            lines * drawn + (1.0 - lines) * shaded
        };
        let ink = much * there;
        p.copy_from_slice(&[color[0] * ink, color[1] * ink, color[2] * ink, ink]);
    });
}
