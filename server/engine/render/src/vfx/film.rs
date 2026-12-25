//! What film does to light and colour: halation, density and grain.

use filmcraft_project::EffectInstance;
use rayon::prelude::*;

use super::{FxCtx, Image, Vec2, cv, dec, enc, fv, hash01, highlights, lin, luma, smoothstep};
use crate::effects::gaussian;

/// Strong light goes through the film, comes back from behind and reddens what is around it.
pub fn halation(img: &mut Image, e: &EffectInstance, cx: &FxCtx) {
    let (amount, sigma) = (fv(e, "amount", cx) / 100.0, fv(e, "radius", cx) * cx.px_scale);
    if amount <= 0.0 || sigma < 0.3 {
        return;
    }
    let color = lin(cv(e, "color", cx));
    let mut glow = highlights(img, fv(e, "threshold", cx) / 100.0, 0.15);
    glow.px.par_chunks_mut(4).for_each(|p| {
        let l = luma([p[0], p[1], p[2]]);
        for (v, c) in p.iter_mut().zip(color) {
            *v = l * c;
        }
    });
    gaussian(&mut glow, sigma, sigma, true);
    img.px.par_chunks_mut(4).zip(glow.px.par_chunks(4)).for_each(|(p, g)| {
        let alpha = p[3];
        for (v, g) in p[..3].iter_mut().zip(g) {
            // it shows in the dark beside a light, not in the light itself
            let g = g * amount * 2.0 * alpha;
            *v += g * (1.0 - v.min(1.0));
        }
    });
}

/// Colours get deeper by letting less light through, the way dyes do, instead of glowing more.
pub fn film_density(img: &mut Image, e: &EffectInstance, cx: &FxCtx) {
    const DARKEST: f32 = 1.0 / 4096.0;
    let (amount, protect) = (fv(e, "amount", cx) / 100.0, fv(e, "protect", cx) / 100.0);
    if amount <= 0.0 {
        return;
    }
    img.map_rgb(|c, _, _| {
        let density = c.map(|v| -v.max(DARKEST).log10());
        // skin lies where red > green > blue, with green about halfway
        let (high, low) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
        let halfway = if high > low { (c[1] - low) / (high - low) } else { 0.0 };
        let skin = if c[0] >= c[1] && c[1] >= c[2] { smoothstep(0.12, 0.3, halfway) * (1.0 - smoothstep(0.55, 0.75, halfway)) } else { 0.0 };
        let more = 1.0 + amount * 0.9 * (1.0 - protect * skin);
        // the thinnest dye stays, the others get thicker: neutral colours have nothing to add
        let thinnest = density[0].min(density[1]).min(density[2]);
        let deeper = density.map(|d| thinnest + (d - thinnest) * more + (d - thinnest) * amount * 0.08);
        deeper.map(|d| 10f32.powf(-d))
    });
}

/// Real grain is in the picture, not on top of it: strongest in the middle tones, softer than
/// single pixels, and new in every frame.
pub fn film_grain(img: &mut Image, e: &EffectInstance, cx: &FxCtx) {
    let amount = fv(e, "amount", cx) / 100.0 * 0.16;
    if amount <= 0.0 {
        return;
    }
    let size = fv(e, "size", cx) * cx.px_scale;
    // a small preview shows several grains in one pixel, which evens them out
    let (cell, amount) = (size.max(1.0), amount * size.min(1.0));
    let color = fv(e, "color", cx) / 100.0;
    let frame = (cx.seconds * cx.frame_rate).round() as u64;
    let (w, h) = (img.w, img.h);
    let (gw, gh) = ((w as f32 / cell) as usize + 3, (h as f32 / cell) as usize + 3);
    let field = |seed: u64| -> Vec<f32> {
        (0..gw * gh)
            .into_par_iter()
            .map(|i| (0..4).map(|k| hash01((i % gw) as i64, (i / gw) as i64, k, seed ^ (frame << 8))).sum::<f32>() - 2.0)
            .collect()
    };
    let fields = [field(1), field(2), field(3), field(4)];
    let at = |f: &[f32], x: f32, y: f32| {
        let (xi, yi) = (x as usize, y as usize);
        let (u, v) = (x - xi as f32, y - yi as f32);
        let g = |x: usize, y: usize| f[y.min(gh - 1) * gw + x.min(gw - 1)];
        let value = (g(xi, yi) * (1.0 - u) + g(xi + 1, yi) * u) * (1.0 - v) + (g(xi, yi + 1) * (1.0 - u) + g(xi + 1, yi + 1) * u) * v;
        // between two grains the mix is calmer: bring it back up
        value / ((u * u + (1.0 - u) * (1.0 - u)) * (v * v + (1.0 - v) * (1.0 - v))).sqrt()
    };
    img.map_rgb(|c, x, y| {
        let (x, y) = ((x as f32 + 0.5) / cell, (y as f32 + 0.5) / cell);
        let shown = enc(c);
        let l = luma(shown).clamp(0.0, 1.0);
        let strength = amount * (0.25 + 3.0 * l * (1.0 - l)) * smoothstep(0.0, 0.06, l) * (1.0 - 0.9 * smoothstep(0.94, 1.0, l));
        let all = at(&fields[0], x, y);
        let mut out = shown;
        for (k, v) in out.iter_mut().enumerate() {
            let own = if color > 0.0 { at(&fields[k + 1], x, y) } else { 0.0 };
            *v = (*v + strength * (all * (1.0 - color * 0.5) + own * color)).max(0.0);
        }
        dec(out)
    });
}

/// The blur a camera would give to what v-frames moves: the clip's own movement, and for text and
/// shapes also the movement inside them. Footage keeps the blur it was filmed with.
pub fn motion_blur(img: &mut Image, e: &EffectInstance, cx: &FxCtx) {
    let Some(env) = cx.env else { return };
    let open = f64::from(fv(e, "shutter", cx)) / 360.0 / env.frame_rate().max(1.0);
    // nothing is known before the clip begins or after it ends
    let (from, to) = ((-open / 2.0).max(-env.clip_offset()), (open / 2.0).min(env.clip_seconds() - env.clip_offset() - 1e-4));
    if to - from < 1e-5 {
        return;
    }
    let Some(back) = env.layer_to_output().inverse() else { return };
    let (w, h) = (img.w as f64, img.h as f64);
    let moved = |dt: f64| back.then_apply(&env.placed_at(dt));
    let (first, last) = (moved(from), moved(to));
    let far = [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)]
        .map(|(x, y)| { let (a, b) = (first.apply(Vec2::new(x, y)), last.apply(Vec2::new(x, y))); (a.x - b.x).hypot(a.y - b.y) })
        .into_iter()
        .fold(0.0, f64::max);
    let ends = env.is_drawn().then(|| [env.frame(from, e), env.frame(to, e)]);
    let redrawn = matches!(&ends, Some([Some(a), Some(b)]) if a.px != b.px);
    if far < 0.3 && !redrawn {
        return;
    }
    // one picture for every two pixels of the way, or the blur falls apart into copies
    let count = if redrawn { 24 } else { (far / 2.0).ceil().clamp(3.0, 32.0) as usize };
    let now = img.clone();
    let mut sum = vec![0.0f32; img.px.len()];
    for i in 0..count {
        let dt = from + (to - from) * (i as f64 + 0.5) / count as f64;
        let drawn = if redrawn { env.frame(dt, e) } else { None };
        let placed = drawn.as_ref().unwrap_or(&now).transformed(img.w, img.h, &moved(dt));
        sum.par_iter_mut().zip(&placed.px).for_each(|(s, v)| *s += v);
    }
    img.px.par_iter_mut().zip(&sum).for_each(|(p, s)| *p = s / count as f32);
}
