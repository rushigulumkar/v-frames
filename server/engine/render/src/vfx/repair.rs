//! Repairs for what cameras and lamps do: colour fringes, leaning buildings, noise and flicker.

use filmcraft_project::{EffectInstance, TrackMethod};
use rayon::prelude::*;

use super::{FxCtx, FxEnv, Image, Vec2, blur_plane, dec, enc, fv, luma, smoothstep};
use crate::track::{Gray, Prepared, track_step};

/// A lens bends red and blue a little differently from green. Both are put back in place.
pub fn fringe_repair(img: &mut Image, e: &EffectInstance, cx: &FxCtx) {
    let (red, blue) = (fv(e, "red", cx) * cx.px_scale, fv(e, "blue", cx) * cx.px_scale);
    let (w, h) = (img.w, img.h);
    let (mx, my) = (w as f32 / 2.0, h as f32 / 2.0);
    let corner = mx.hypot(my).max(1.0);
    if red.abs() > 0.01 || blue.abs() > 0.01 {
        let from = img.clone();
        img.px.par_chunks_mut(w * 4).enumerate().for_each(|(y, row)| {
            for x in 0..w {
                let (dx, dy) = (x as f32 + 0.5 - mx, y as f32 + 0.5 - my);
                for (channel, shift) in [(0, red), (2, blue)] {
                    let k = 1.0 + shift / corner;
                    row[x * 4 + channel] = from.sample_bilinear_clamped(mx + dx * k, my + dy * k)[channel];
                }
            }
        });
    }
    let purple = fv(e, "purple", cx) / 100.0;
    if purple > 0.0 {
        // only beside something bright: a purple dress stays purple
        let bright: Vec<f32> = img.px.par_chunks(4).map(|p| smoothstep(0.6, 0.95, luma([p[0], p[1], p[2]]))).collect();
        let beside = blur_plane(&bright, w, h, (4.0 * cx.px_scale).max(0.5));
        img.px.par_chunks_mut(4).zip(&beside).for_each(|(p, near)| {
            let extra = (p[0].min(p[2]) - p[1]).max(0.0);
            let k = purple * smoothstep(0.02, 0.2, *near);
            p[0] -= extra * k;
            p[2] -= extra * k;
        });
    }
}

/// How far the whole picture moves in one frame, in full-size pixels.
fn movement(env: &dyn FxEnv, frame: f64) -> Option<Vec2> {
    const WIDTH: f32 = 320.0;
    let (fw, _) = env.source_size();
    let scale = (WIDTH / fw.max(1) as f32).min(1.0);
    let gray = |dt: f64| {
        let img = env.source_frame(dt, scale)?;
        let px = img.px.par_chunks(4).map(|p| filmcraft_color::linear_to_srgb(luma([p[0], p[1], p[2]]).clamp(0.0, 1.0))).collect();
        Some(Prepared::new(Gray::new(img.w, img.h, px)))
    };
    // between the frame before and the one after, or on one side at the ends of a clip
    let (offset, end) = (env.clip_offset(), env.clip_seconds());
    let (from, to) = (if offset >= frame * 0.99 { -frame } else { 0.0 }, if offset + frame * 1.01 < end { frame } else { 0.0 });
    let frames = (to - from) / frame;
    if frames < 0.5 {
        return None;
    }
    let (a, b) = (gray(from)?, gray(to)?);
    let (w, h) = (a.base().w as f64, a.base().h as f64);
    let all = [Vec2::new(0.0, 0.0), Vec2::new(w, 0.0), Vec2::new(w, h), Vec2::new(0.0, h)];
    let step = track_step(&a, &b, &all, TrackMethod::Position)?;
    // the camera moves everything: a person walking past doesn't count
    if (step.inliers as f64) < step.tracked as f64 * 0.5 {
        return None;
    }
    let middle = Vec2::new(w / 2.0, h / 2.0);
    let there = step.transform.apply(middle);
    let k = f64::from(fw) / w / frames;
    Some(Vec2::new((there.x - middle.x) * k, (there.y - middle.y) * k))
}

/// Most sensors read a picture from top to bottom, so upright things lean while the camera turns.
pub fn rolling_shutter(img: &mut Image, e: &EffectInstance, cx: &FxCtx) {
    let readout = fv(e, "readout", cx) / 100.0;
    let Some(env) = cx.env else { return };
    if readout.abs() < 0.01 || cx.frame_rate <= 0.0 {
        return;
    }
    let Some(moved) = movement(env, 1.0 / cx.frame_rate) else { return };
    let (vx, vy) = (moved.x as f32 * cx.px_scale * readout, moved.y as f32 * cx.px_scale * readout);
    if vx.hypot(vy) < 0.05 {
        return;
    }
    let (w, h) = (img.w, img.h);
    // closer by just enough to hide the edges that lean into the picture
    let zoom = 1.0 / (1.0 + (vx.abs() / w as f32).max(vy.abs() / h as f32));
    let from = img.clone();
    img.px.par_chunks_mut(w * 4).enumerate().for_each(|(y, row)| {
        let line = (y as f32 + 0.5 - h as f32 / 2.0) * zoom;
        let late = line / h as f32;
        for x in 0..w {
            let sx = (x as f32 + 0.5 - w as f32 / 2.0) * zoom + w as f32 / 2.0;
            row[x * 4..x * 4 + 4].copy_from_slice(&from.sample_bilinear_clamped(sx + vx * late, line + h as f32 / 2.0 + vy * late));
        }
    });
}

/// Noise is new in every frame and the picture is not: neighbours that agree are averaged.
pub fn time_denoise(img: &mut Image, e: &EffectInstance, cx: &FxCtx) {
    let strength = fv(e, "strength", cx) / 100.0;
    let Some(env) = cx.env else { return };
    if strength <= 0.0 || cx.frame_rate <= 0.0 {
        return;
    }
    let sides = fv(e, "frames", cx).round().clamp(1.0, 4.0) as i32;
    let (w, h) = (img.w, img.h);
    let shown = |img: &Image| -> Vec<[f32; 3]> { img.px.par_chunks(4).map(|p| enc([p[0].max(0.0), p[1].max(0.0), p[2].max(0.0)])).collect() };
    let now = shown(img);
    let mut sum: Vec<[f32; 4]> = now.par_iter().map(|c| [c[0], c[1], c[2], 1.0]).collect();
    // how different two places may be and still count as the same
    let same = 0.012 + 0.05 * strength;
    for k in (-sides..=sides).filter(|k| *k != 0) {
        let dt = f64::from(k) / cx.frame_rate;
        let at = env.clip_offset() + dt;
        if at < -1e-6 || at >= env.clip_seconds() - 1e-6 {
            continue;
        }
        let Some(other) = env.frame(dt, e).filter(|o| (o.w, o.h) == (w, h)) else { continue };
        let other = shown(&other);
        // compare small areas, not pixels: noise alone must not look like movement
        let apart: Vec<f32> = now.par_iter().zip(&other).map(|(a, b)| luma([a[0] - b[0], a[1] - b[1], a[2] - b[2]])).collect();
        let apart = blur_plane(&apart, w, h, (1.6 * cx.px_scale).max(0.8));
        sum.par_iter_mut().zip(other.par_iter().zip(&apart)).for_each(|(s, (o, d))| {
            let weight = (-(d / same).powi(2)).exp() * strength.sqrt();
            for (s, o) in s.iter_mut().zip(o) {
                *s += o * weight;
            }
            s[3] += weight;
        });
    }
    img.px.par_chunks_mut(4).zip(&sum).for_each(|(p, s)| {
        let clean = dec([s[0] / s[3], s[1] / s[3], s[2] / s[3]]);
        p[..3].copy_from_slice(&clean);
    });
}

/// Lamps on mains power leave light and dark bands that wander through the picture. Each line gets
/// the brightness it has on average in the frames around it.
pub fn band_flicker(img: &mut Image, e: &EffectInstance, cx: &FxCtx) {
    const LINES: usize = 90;
    let strength = fv(e, "strength", cx) / 100.0;
    let Some(env) = cx.env else { return };
    if strength <= 0.0 || cx.frame_rate <= 0.0 {
        return;
    }
    let sides = fv(e, "frames", cx).round().clamp(1.0, 12.0) as i32;
    let scale = (LINES as f32 * 2.0 / env.source_size().1.max(1) as f32).min(1.0);
    let lines = |dt: f64| -> Option<Vec<f32>> {
        let small = env.source_frame(dt, scale)?;
        let each: Vec<f32> = small.px.chunks(small.w * 4).map(|row| row.chunks(4).map(|p| luma([p[0], p[1], p[2]])).sum::<f32>() / small.w as f32).collect();
        Some((0..LINES).map(|i| {
            let part = &each[i * small.h / LINES..((i + 1) * small.h).div_ceil(LINES).min(small.h)];
            part.iter().sum::<f32>() / part.len().max(1) as f32
        }).collect())
    };
    let Some(now) = lines(0.0) else { return };
    let around: Vec<Vec<f32>> = (-sides..=sides)
        .filter(|k| *k != 0)
        .map(|k| f64::from(k) / cx.frame_rate)
        .filter(|dt| (-1e-6..env.clip_seconds() - 1e-6).contains(&(env.clip_offset() + dt)))
        .filter_map(lines)
        // another shot has nothing to say about this one
        .filter(|other| {
            let (a, b) = (now.iter().sum::<f32>(), other.iter().sum::<f32>());
            (a / b.max(1e-6)).clamp(0.0, 9.0).ln().abs() < 0.7
        })
        .collect();
    if around.len() < 2 {
        return;
    }
    let wanted: Vec<f32> = (0..LINES)
        .map(|i| {
            let mean = (now[i] + around.iter().map(|o| o[i]).sum::<f32>()) / (around.len() + 1) as f32;
            ((mean + 1e-4) / (now[i] + 1e-4)).clamp(0.6, 1.7)
        })
        .collect();
    // bands are wide: a single odd line is something in the picture
    let soft: Vec<f32> = (0..LINES)
        .map(|i| {
            let part = &wanted[i.saturating_sub(3)..(i + 4).min(LINES)];
            1.0 + (part.iter().sum::<f32>() / part.len() as f32 - 1.0) * strength
        })
        .collect();
    let (w, h) = (img.w, img.h);
    img.px.par_chunks_mut(w * 4).enumerate().for_each(|(y, row)| {
        let at = ((y as f32 + 0.5) / h as f32 * LINES as f32 - 0.5).clamp(0.0, (LINES - 1) as f32);
        let low = at as usize;
        let k = soft[low] + (soft[(low + 1).min(LINES - 1)] - soft[low]) * (at - low as f32);
        row.chunks_mut(4).for_each(|p| p[..3].iter_mut().for_each(|v| *v *= k));
    });
}
