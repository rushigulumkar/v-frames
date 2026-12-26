//! Added by v-frames: transitions that the design themes use. The ideas are common ones (see also
//! the GL Transitions collection); the code was written here.

use super::{Tx, add_light, bell, fbm, hash, mix, paint, scale4, smoothstep};
use crate::image::Image;

const SEED: u32 = 11;

pub(super) fn apply(id: &str, t: &Tx) -> Option<Image> {
    let p = t.p.clamp(0.0, 1.0);
    let (w, h) = (t.wf, t.hf);
    // places are counted in picture heights, so every size of video looks the same
    let at = move |x: f32, y: f32| (x / h, y / h);
    let wide = w / h;
    // nothing of an effect may be left on the first or the last picture
    if p <= 0.0 || p >= 1.0 {
        let last = p >= 1.0;
        return ["paper_tear", "ink_bleed", "burn_through", "pixelate", "kaleidoscope", "glitch_bands", "film_burn", "code_rain"]
            .contains(&id)
            .then(|| paint(t.w, t.h, |x, y| if last { t.pb(x, y) } else { t.pa(x, y) }));
    }
    Some(match id {
        "paper_tear" => paint(t.w, t.h, |x, y| {
            let (u, v) = at(x, y);
            let rough = (fbm(u * 3.0, v * 3.0, SEED) - 0.5) * 0.22 + (fbm(u * 26.0, v * 26.0, SEED + 1) - 0.5) * 0.035;
            let fringe = 0.012 + 0.03 * fbm(u * 9.0, v * 9.0, SEED + 2);
            let line = -0.3 + p * (wide + 0.75);
            let away = u + (v - 0.5) * 0.22 + rough - line;
            if away > fringe {
                t.pa(x, y)
            } else if away > 0.0 {
                let grain = 0.82 + 0.16 * hash(x as i32, y as i32, SEED);
                [grain, grain * 0.98, grain * 0.94, 1.0]
            } else {
                // the torn sheet throws a shadow on what lies below
                let shade = 1.0 - 0.45 * smoothstep(-0.05, 0.0, away);
                let c = t.pb(x, y);
                [c[0] * shade, c[1] * shade, c[2] * shade, c[3]]
            }
        }),
        "ink_bleed" => paint(t.w, t.h, |x, y| {
            let (u, v) = at(x, y);
            let far = (u - wide / 2.0).hypot(v - 0.5) / (wide / 2.0).hypot(0.5);
            let field = far * 0.6 + fbm(u * 5.0, v * 5.0, SEED) * 0.55 + fbm(u * 22.0, v * 22.0, SEED + 3) * 0.12;
            let away = p * 1.45 - 0.08 - field;
            let k = smoothstep(0.0, 0.05, away);
            let edge = smoothstep(-0.05, 0.0, away) * (1.0 - smoothstep(0.0, 0.12, away));
            let c = mix(t.pa(x, y), t.pb(x, y), k);
            let dark = 1.0 - 0.75 * edge;
            [c[0] * dark, c[1] * dark, c[2] * dark, c[3]]
        }),
        "burn_through" => paint(t.w, t.h, |x, y| {
            let (u, v) = at(x, y);
            let field = fbm(u * 3.2, v * 3.2, SEED) * 0.8 + fbm(u * 15.0, v * 15.0, SEED + 4) * 0.2;
            let away = p * 1.3 - 0.15 - field;
            if away > 0.0 {
                return t.pb(x, y);
            }
            let charred = smoothstep(-0.12, -0.02, away);
            let glow = smoothstep(-0.045, -0.006, away);
            let c = t.pa(x, y);
            let k = 1.0 - charred * 0.95;
            let fire = glow * (0.7 + 0.3 * fbm(u * 30.0, v * 30.0 + p * 20.0, SEED + 5));
            add_light([c[0] * k, c[1] * k, c[2] * k, c[3]], [1.0, 0.34, 0.06, 0.0], fire * 1.3)
        }),
        "pixelate" => {
            let block = (h / 12.0 * bell(p)).max(1.0);
            let k = smoothstep(0.42, 0.58, p);
            paint(t.w, t.h, |x, y| {
                let (bx, by) = (((x / block).floor() + 0.5) * block, ((y / block).floor() + 0.5) * block);
                mix(t.sac(bx, by), t.sbc(bx, by), k)
            })
        }
        "kaleidoscope" => {
            let much = bell(p);
            let k = smoothstep(0.35, 0.65, p);
            paint(t.w, t.h, |x, y| {
                let (dx, dy) = (x - w / 2.0, y - h / 2.0);
                let (far, slice) = (dx.hypot(dy), std::f32::consts::TAU / 6.0);
                let turned = dy.atan2(dx) + p * 2.2;
                let folded = (turned.rem_euclid(slice) - slice / 2.0).abs();
                let (kx, ky) = (w / 2.0 + folded.cos() * far * 0.8, h / 2.0 + folded.sin() * far * 0.8);
                let plain = mix(t.pa(x, y), t.pb(x, y), k);
                let mirrored = mix(t.sac(kx, ky), t.sbc(kx, ky), k);
                mix(plain, mirrored, smoothstep(0.05, 0.4, much))
            })
        }
        "glitch_bands" => {
            let (much, beat) = (bell(p), (p * 14.0) as i32);
            paint(t.w, t.h, |x, y| {
                let band = (y / h * 18.0 + hash(0, beat, SEED) * 5.0) as i32;
                let jump = hash(band, beat, SEED);
                let push = if jump > 0.45 { (hash(band, beat, SEED + 6) - 0.5) * w * 0.3 * much } else { 0.0 };
                let split = h * 0.012 * much;
                let k = if p > 0.15 + 0.7 * hash(band, 3, SEED + 7) { 1.0 } else { 0.0 };
                let read = |away: f32| mix(t.sac(x + push + away, y), t.sbc(x + push + away, y), k);
                let (r, g, b) = (read(-split), read(0.0), read(split));
                [r[0], g[1], b[2], g[3]]
            })
        }
        "film_burn" => {
            let much = bell(p);
            let k = smoothstep(0.4, 0.6, p);
            paint(t.w, t.h, |x, y| {
                let (u, v) = at(x, y);
                let cloud = fbm(u * 1.6 - p * 2.4, v * 1.6 + p * 0.6, SEED);
                let heat = (smoothstep(1.0 - much * 1.1, 1.35 - much * 0.95, cloud + (u / wide) * 0.25) * 1.2 + (much - 0.8).max(0.0) * 4.0).min(2.0);
                let c = mix(t.pa(x, y), t.pb(x, y), k);
                add_light(scale4(c, 1.0), [1.0, 0.36, 0.08, 0.0], heat).map(|c| c.min(1.0))
            })
        }
        "code_rain" => {
            let cell = h / 34.0;
            paint(t.w, t.h, |x, y| {
                let (column, row) = ((x / cell) as i32, (y / cell) as i32);
                let head = (p * 1.9 - hash(column, 1, SEED) * 0.8) * 34.0;
                let behind = head - row as f32;
                if behind < 0.0 {
                    return t.pa(x, y);
                }
                let c = mix(t.pa(x, y), t.pb(x, y), smoothstep(3.0, 9.0, behind));
                // each letter is a pattern of small squares that changes as it falls
                let (sx, sy) = (((x / cell).fract() * 6.0) as i32, ((y / cell).fract() * 8.0) as i32);
                let on = sx < 5 && sy < 7 && hash(column * 7 + sx.min(4 - sx), row * 11 + sy, SEED + (p * 20.0) as u32) > 0.52;
                let bright = if on { 1.0 - smoothstep(1.0, 11.0, behind) } else { 0.0 };
                let color = if behind < 1.0 { [0.8, 1.0, 0.85, 0.0] } else { [0.03, 0.9, 0.2, 0.0] };
                let dark = 1.0 - 0.7 * (1.0 - smoothstep(4.0, 11.0, behind));
                add_light([c[0] * dark, c[1] * dark, c[2] * dark, c[3]], color, bright).map(|c| c.min(1.0))
            })
        }
        _ => return None,
    })
}
