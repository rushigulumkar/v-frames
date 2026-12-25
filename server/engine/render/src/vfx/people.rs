//! Effects that know where the person is and how near things are. See [`crate::maps`].

use filmcraft_project::EffectInstance;
use rayon::prelude::*;

use super::{FxCtx, Image, Vec2, blur_plane, chv, clip_progress, cv, fbm, fv, lin, luma, smoothstep};
use crate::effects::gaussian;
use crate::maps::{Kind, resize};

/// Mean of the values within `r`, both ways.
fn box_mean(from: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let line = |from: &[f32], out: &mut [f32]| {
        let n = from.len();
        let mut sum: f64 = from[..r.min(n)].iter().map(|v| f64::from(*v)).sum();
        for i in 0..n {
            if i + r < n {
                sum += f64::from(from[i + r]);
            }
            if i > r {
                sum -= f64::from(from[i - r - 1]);
            }
            out[i] = (sum / ((i + r).min(n - 1) + 1 - i.saturating_sub(r)) as f64) as f32;
        }
    };
    let turned = |from: &[f32], w: usize, h: usize| {
        let mut out = vec![0.0; w * h];
        out.par_chunks_mut(h).enumerate().for_each(|(x, column)| {
            for (y, o) in column.iter_mut().enumerate() {
                *o = from[y * w + x];
            }
        });
        out
    };
    let across = |from: &[f32], w: usize| {
        let mut out = vec![0.0; from.len()];
        out.par_chunks_mut(w).zip(from.par_chunks(w)).for_each(|(o, f)| line(f, o));
        out
    };
    let rows = across(from, w);
    turned(&across(&turned(&rows, w, h), h), h, w)
}

/// Brightness as the eye sees it.
fn seen(img: &Image) -> Vec<f32> {
    img.px.par_chunks(4).map(|p| filmcraft_color::linear_to_srgb(luma(Image::unpremul([p[0], p[1], p[2], p[3]])).clamp(0.0, 1.0))).collect()
}

/// Fit a coarse map to the edges in the picture (He, Sun and Tang's guided filter, fast version).
fn fit(img: &Image, map: &[f32], mw: usize, mh: usize) -> Vec<f32> {
    const REACH: usize = 3;
    const EVEN: f32 = 4e-4;
    let light = seen(img);
    let small = if (img.w, img.h) == (mw, mh) {
        light.clone()
    } else {
        // average what falls into each point, so fine texture doesn't show up in the edge
        let r = (img.w / mw / 2).max(img.h / mh / 2);
        resize(&if r > 0 { box_mean(&light, img.w, img.h, r) } else { light.clone() }, img.w, img.h, mw, mh)
    };
    let mean = |v: &[f32]| box_mean(v, mw, mh, REACH);
    let times = |a: &[f32], b: &[f32]| a.par_iter().zip(b).map(|(a, b)| a * b).collect::<Vec<f32>>();
    let (mi, mp) = (mean(&small), mean(map));
    let (mii, mip) = (mean(&times(&small, &small)), mean(&times(&small, map)));
    let a: Vec<f32> = (0..mw * mh).into_par_iter().map(|i| (mip[i] - mi[i] * mp[i]) / (mii[i] - mi[i] * mi[i] + EVEN)).collect();
    let b: Vec<f32> = (0..mw * mh).into_par_iter().map(|i| mp[i] - a[i] * mi[i]).collect();
    let (a, b) = (resize(&mean(&a), mw, mh, img.w, img.h), resize(&mean(&b), mw, mh, img.w, img.h));
    light.par_iter().zip(a.par_iter().zip(&b)).map(|(l, (a, b))| (a * l + b).clamp(0.0, 1.0)).collect()
}

/// Where the person is, from 0 to 1, at the size of the picture.
fn person(img: &Image, cx: &FxCtx) -> Option<Vec<f32>> {
    let plane = cx.env?.map(Kind::People, 0.0)?;
    let map: Vec<f32> = plane.px.iter().map(|v| f32::from(*v) / 255.0).collect();
    let mut found = fit(img, &map, plane.w, plane.h);
    // fully in and fully out stay that way: only the edge itself is soft
    found.par_iter_mut().for_each(|v| *v = smoothstep(0.08, 0.92, *v));
    Some(found)
}

/// How near everything is, from 0 (far) to 1.
fn nearness(img: &Image, cx: &FxCtx) -> Option<Vec<f32>> {
    let plane = cx.env?.map(Kind::Depth, 0.0)?;
    let map: Vec<f32> = plane.px.iter().map(|v| f32::from(*v) / 255.0).collect();
    Some(fit(img, &map, plane.w, plane.h))
}

/// Each pixel times its own amount, alpha included.
fn cut(img: &mut Image, amounts: &[f32]) {
    img.px.par_chunks_mut(4).zip(amounts).for_each(|(p, a)| p.iter_mut().for_each(|v| *v *= a));
}

pub fn person_cutout(img: &mut Image, e: &EffectInstance, cx: &FxCtx) {
    let Some(mut found) = person(img, cx) else { return };
    let edge = fv(e, "edge", cx) * cx.px_scale;
    if edge.abs() > 0.2 {
        let half = blur_plane(&found, img.w, img.h, edge.abs() * 0.6);
        let middle = if edge > 0.0 { 0.2 } else { 0.8 };
        found = half.into_par_iter().map(|v| smoothstep(middle - 0.18, middle + 0.18, v)).collect();
    }
    let feather = fv(e, "feather", cx) * cx.px_scale;
    if feather > 0.3 {
        found = blur_plane(&found, img.w, img.h, feather);
    }
    if chv(e, "keep") == 1 {
        found.par_iter_mut().for_each(|v| *v = 1.0 - *v);
    }
    cut(img, &found);
}

/// Blur only what `amounts` lets through, so nothing else bleeds into it.
fn blur_part(img: &Image, amounts: &[f32], sigma: f32) -> Image {
    let mut part = img.clone();
    cut(&mut part, amounts);
    gaussian(&mut part, sigma, sigma, true);
    // every channel was weighed by the same amount, so the alpha tells how much came together
    part.px.par_chunks_mut(4).zip(img.px.par_chunks(4)).for_each(|(p, was)| {
        if p[3] > 1e-3 {
            let k = was[3] / p[3];
            p.iter_mut().for_each(|v| *v *= k);
        } else {
            p.copy_from_slice(was);
        }
    });
    part
}

pub fn portrait_blur(img: &mut Image, e: &EffectInstance, cx: &FxCtx) {
    let sigma = fv(e, "amount", cx) * cx.px_scale;
    if sigma < 0.3 {
        return;
    }
    let Some(found) = person(img, cx) else { return };
    let glow = fv(e, "highlights", cx) / 100.0 * 3.0;
    let mut lit = img.clone();
    if glow > 0.0 {
        // small lights grow into soft discs instead of fading away
        lit.px.par_chunks_mut(4).for_each(|p| {
            let k = 1.0 + glow * smoothstep(0.55, 1.0, luma([p[0], p[1], p[2]]));
            p[..3].iter_mut().for_each(|v| *v *= k);
        });
    }
    let outside: Vec<f32> = found.par_iter().map(|v| (1.0 - v * 1.02).max(0.0).powi(2)).collect();
    let behind = blur_part(&lit, &outside, sigma);
    img.px.par_chunks_mut(4).zip(behind.px.par_chunks(4).zip(&found)).for_each(|(p, (b, m))| {
        for (v, b) in p.iter_mut().zip(b) {
            *v = b + (*v - b) * m;
        }
    });
}

/// A lens that is sharp at one distance. Moving "Focus" with keyframes is a rack focus.
pub fn depth_focus(img: &mut Image, e: &EffectInstance, cx: &FxCtx) {
    const STEPS: usize = 4;
    let most = fv(e, "amount", cx) * cx.px_scale;
    if most < 0.3 {
        return;
    }
    let Some(near) = nearness(img, cx) else { return };
    let (focus, range) = (fv(e, "focus", cx) / 100.0, fv(e, "range", cx) / 200.0);
    let blur: Vec<f32> = near.par_iter().map(|d| smoothstep(range, range + 0.45, (d - focus).abs())).collect();
    let sharp = img.clone();
    for step in 1..=STEPS {
        let (from, to) = ((step - 1) as f32 / STEPS as f32, step as f32 / STEPS as f32);
        // what is sharper than this doesn't bleed into it
        let part: Vec<f32> = blur.par_iter().map(|b| smoothstep(from * 0.5, to, *b).max(1e-4)).collect();
        let layer = blur_part(&sharp, &part, most * to);
        img.px.par_chunks_mut(4).zip(layer.px.par_chunks(4).zip(&blur)).for_each(|(p, (l, b))| {
            let k = ((b - from) / (to - from)).clamp(0.0, 1.0);
            for (v, l) in p.iter_mut().zip(l) {
                *v += (l - *v) * k;
            }
        });
    }
}

pub fn depth_haze(img: &mut Image, e: &EffectInstance, cx: &FxCtx) {
    let density = fv(e, "density", cx) / 100.0 * 4.0;
    if density <= 0.0 {
        return;
    }
    let Some(near) = nearness(img, cx) else { return };
    let (start, drift) = (fv(e, "start", cx) / 100.0, fv(e, "drift", cx) / 100.0);
    let haze = lin(cv(e, "color", cx));
    let (w, h) = (img.w, img.h);
    let (across, time) = (3.0 / w.max(1) as f32, cx.seconds as f32);
    img.px.par_chunks_mut(w * 4).enumerate().for_each(|(y, row)| {
        for x in 0..w {
            let p = &mut row[x * 4..x * 4 + 4];
            let far = ((1.0 - near[y * w + x] - start) / (1.0 - start).max(1e-3)).clamp(0.0, 1.0);
            let lies_low = 0.75 + 0.5 * y as f32 / h as f32;
            let patch = if drift > 0.0 { 1.0 + drift * 1.4 * fbm(x as f32 * across + time * 0.06, y as f32 * across * 1.6, time * 0.05, 3.0, 11) } else { 1.0 };
            let hidden = 1.0 - (-density * far * lies_low * patch.max(0.0)).exp();
            let alpha = p[3];
            for (v, c) in p.iter_mut().zip(haze) {
                *v += (c * alpha - *v) * hidden;
            }
        }
    });
}

/// Near things move more than far ones, so a still picture or a locked shot gets some depth.
pub fn depth_parallax(img: &mut Image, e: &EffectInstance, cx: &FxCtx) {
    let most = fv(e, "amount", cx) / 100.0 * img.w as f32;
    if most < 0.05 {
        return;
    }
    let Some(near) = nearness(img, cx) else { return };
    // soft steps between distances: a hard one would tear
    let near = blur_plane(&near, img.w, img.h, (img.w as f32 / 220.0).max(0.6));
    let (dy, dx) = fv(e, "angle", cx).to_radians().sin_cos();
    let way = clip_progress(cx) as f32;
    let (mx, my) = match chv(e, "movement") {
        0 => ((way * 2.0 - 1.0) * dx, (way * 2.0 - 1.0) * dy),
        1 => ((way * std::f32::consts::TAU).cos(), (way * std::f32::consts::TAU).sin()),
        _ => (fv(e, "position", cx) / 100.0 * dx, fv(e, "position", cx) / 100.0 * dy),
    };
    let from = img.clone();
    let (w, h) = (img.w, img.h);
    // closer by just enough to keep the edges out of sight
    let zoom = 1.0 / (1.0 + 1.1 * most / w as f32 + 1.1 * most / h as f32 * my.abs().max(dy.abs()));
    let at = |x: f32, y: f32| near[(y.clamp(0.0, (h - 1) as f32) as usize) * w + x.clamp(0.0, (w - 1) as f32) as usize] - 0.5;
    img.px.par_chunks_mut(w * 4).enumerate().for_each(|(y, row)| {
        for x in 0..w {
            let (cx, cy) = (w as f32 / 2.0, h as f32 / 2.0);
            let (px, py) = ((x as f32 + 0.5 - cx) * zoom + cx, (y as f32 + 0.5 - cy) * zoom + cy);
            let (mut sx, mut sy) = (px, py);
            for _ in 0..4 {
                let d = at(sx, sy) * most;
                (sx, sy) = (px - d * mx, py - d * my);
            }
            row[x * 4..x * 4 + 4].copy_from_slice(&from.sample_bilinear_clamped(sx, sy));
        }
    });
}

/// Light from the new background creeps around the edge of a cutout, which seats it in the scene.
pub fn light_wrap(img: &mut Image, e: &EffectInstance, cx: &FxCtx) {
    let track = chv(e, "background") as usize;
    let (width, amount) = (fv(e, "width", cx) * cx.px_scale, fv(e, "amount", cx) / 100.0);
    if track == 0 || width < 0.3 || amount <= 0.0 {
        return;
    }
    let Some(env) = cx.env else { return };
    let Some(scene) = env.track(track - 1) else { return };
    let (w, h, to_scene) = (img.w, img.h, env.layer_to_output());
    let mut light = Image::new(w, h);
    light.px.par_chunks_mut(w * 4).enumerate().for_each(|(y, row)| {
        for x in 0..w {
            let o = to_scene.apply(Vec2::new(x as f64 + 0.5, y as f64 + 0.5));
            row[x * 4..x * 4 + 4].copy_from_slice(&scene.sample_bilinear_clamped(o.x as f32, o.y as f32));
        }
    });
    gaussian(&mut light, width, width, true);
    let open: Vec<f32> = img.px.par_chunks(4).map(|p| 1.0 - p[3]).collect();
    let near_edge = blur_plane(&open, w, h, width / 2.0);
    img.px.par_chunks_mut(4).zip(light.px.par_chunks(4).zip(&near_edge)).for_each(|(p, (l, k))| {
        let k = (k * 1.6).min(1.0) * amount * p[3];
        for (v, l) in p[..3].iter_mut().zip(l) {
            // as light does: it brightens, and never beyond the light itself
            *v += (l - *v).max(0.0) * k;
        }
    });
}
