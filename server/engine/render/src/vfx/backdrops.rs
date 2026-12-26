//! Moving backgrounds for themes. Everything is worked out from the place and the time, so a frame
//! looks the same in the preview, in the export and after a restart.
//!
//! The first eleven follow the shaders of Paper Shaders (Apache 2.0, see
//! `server/assets/licences/paper-shaders.txt`), written again for the processor. The others are
//! v-frames' own.

use std::f32::consts::{PI, TAU};

use filmcraft_project::EffectInstance;

use super::{FxCtx, Image, chv, cv, dec, fv, generate, hash01, lerp3, between};

type Rgb = [f32; 3];
type P = (f32, f32);

fn fract(v: f32) -> f32 {
    v - v.floor()
}
fn rotate((x, y): P, turn: f32) -> P {
    let (s, c) = turn.sin_cos();
    (x * c - y * s, x * s + y * c)
}
fn rand(x: f32, y: f32, seed: u64) -> f32 {
    hash01(x.floor() as i64, y.floor() as i64, 0, seed)
}
fn value_noise((x, y): P, seed: u64) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let ease = |f: f32| f * f * (3.0 - 2.0 * f);
    let (u, v) = (ease(x - xi), ease(y - yi));
    let row = |y: f32| rand(xi, y, seed) * (1.0 - u) + rand(xi + 1.0, y, seed) * u;
    row(yi) * (1.0 - v) + row(yi + 1.0) * v
}
fn layers(p: P, count: i32, seed: u64) -> f32 {
    let (mut p, mut part, mut sum, mut all) = (p, 0.5, 0.0, 0.0);
    for i in 0..count {
        sum += value_noise(p, seed + i as u64) * part;
        all += part;
        p = rotate((p.0 * 2.0, p.1 * 2.0), 0.5);
        part *= 0.5;
    }
    sum / all
}
/// The distance to the nearest whole number, for lines and grids.
fn from_line(v: f32) -> f32 {
    (fract(v + 0.5) - 0.5).abs()
}

/// Everything a pattern needs to know. Colours are as shown, not linear.
struct Scene {
    colors: Vec<Rgb>,
    t: f32,
    /// 0 to 1: how strong the pattern is.
    amount: f32,
    /// One pixel, in the same measure as the places.
    px: f32,
    seed: u64,
    /// Half of the picture's width, where half of its height is 0.5.
    side: f32,
}

impl Scene {
    fn back(&self) -> Rgb {
        self.colors[0]
    }
    /// One of the colours after the background.
    fn pick(&self, i: usize) -> Rgb {
        if self.colors.len() < 2 { self.colors[0] } else { self.colors[1 + i % (self.colors.len() - 1)] }
    }
    /// 0 is the background and 1 the last colour. `soft` 1 blends them all the way.
    fn ramp(&self, v: f32, soft: f32) -> Rgb {
        let v = v.clamp(0.0, 1.0) * (self.colors.len() - 1) as f32;
        let i = (v as usize).min(self.colors.len().saturating_sub(2));
        let k = between(0.5 - 0.5 * soft.max(0.01), 0.5 + 0.5 * soft.max(0.01), v - i as f32);
        lerp3(self.colors[i], self.colors[(i + 1).min(self.colors.len() - 1)], k)
    }
    /// Full inside an edge and nothing outside, one pixel soft.
    fn edge(&self, distance: f32) -> f32 {
        between(self.px, -self.px, distance)
    }

    fn mesh(&self, p: P) -> Rgb {
        let t = 0.5 * (self.t + 41.5 + self.seed as f32 * 7.0);
        let (mut x, mut y) = (p.0 + 0.5, p.1 + 0.5);
        let radius = between(0.0, 1.0, p.0.hypot(p.1));
        let calm = self.amount * (1.0 - radius);
        for i in [1.0f32, 2.0] {
            x += calm / i * (t + i * 0.4 * between(0.0, 1.0, y)).sin() * (0.2 * t + i * 2.4 * between(0.0, 1.0, y)).cos();
            y += calm / i * (t + i * 2.0 * between(0.0, 1.0, x)).cos();
        }
        let (x, y) = rotate((x - 0.5, y - 0.5), 0.6 * self.amount * radius);
        let (mut sum, mut all) = ([0.0; 3], 0.0);
        for (i, c) in self.colors.iter().enumerate() {
            let i = i as f32;
            let sx = 0.5 * (t * (0.6 + fract(i / 3.0) * 0.9) + i * 0.37).sin() * self.side.max(0.5) * 2.0;
            let sy = 0.5 * (t * (0.8 + fract((i + 1.0) / 4.0)) + i * 0.555).cos();
            let weight = 1.0 / ((x - sx).hypot(y - sy).powf(3.5) + 1e-3);
            for (s, v) in sum.iter_mut().zip(c) {
                *s += v * weight;
            }
            all += weight;
        }
        sum.map(|v| v / all)
    }

    fn grain_wave(&self, p: P, pixel: P) -> Rgb {
        let t = 0.1 * (self.t + 7.0);
        let (x, y) = (p.0 * 6.0, p.1 * 3.4);
        let wave = (0.5 * x - 4.0 * t).cos() * (1.5 * x + 2.0 * t).sin() * (0.75 + 0.25 * (6.0 * t).cos());
        let shape = 1.0 - between(-1.0, 1.0, y + wave);
        self.ramp(shape + self.speckle(pixel, p), 0.75)
    }
    /// Sand between two colours.
    fn speckle(&self, (x, y): P, p: P) -> f32 {
        let fine = hash01(x as i64, y as i64, 0, self.seed + 5) - 0.5;
        let patches = layers((p.0 * 5.0 + 3.0, p.1 * 5.0), 3, self.seed + 9) - 0.5;
        self.amount * (fine * 0.42 + patches * 0.25)
    }

    fn blobs(&self, p: P, pixel: P) -> Rgb {
        let t = 0.35 * (self.t + 3.0);
        let paths = [(1.3 * t.sin(), 0.2 + 1.3 * (0.6 * t + 4.0).cos()), (1.2 * (-t).sin(), 1.3 * (1.6 * t).sin()), (1.7 * (0.6 * t).cos(), (1.6 * t).cos()), (1.4 * (0.8 * t).cos(), 1.2 * (-0.6 * t - 3.0).sin())];
        let sum: f32 = paths.iter().map(|(x, y)| 0.5 * (1.0 - (p.0 + 0.27 * x * self.side * 1.6).hypot(p.1 + 0.25 * y).min(1.0)).powi(4)).sum();
        self.ramp(between(0.0, 0.75, sum) + self.speckle(pixel, p) * 0.6, 1.0)
    }

    fn lava(&self, p: P) -> Rgb {
        let t = 0.2 * self.t + 500.0;
        let (mut sum, mut all) = ([0.0; 3], 0.0);
        let count = 6 + (self.amount * 8.0) as usize;
        for i in 0..count {
            let part = i as f32 / count as f32;
            let place = |k: f32, dir: f32| value_noise((TAU * part * k + i as f32 + dir * t * (1.0 - 0.2 * part), 0.0), self.seed + 3) - 0.5;
            let (x, y) = (1.9 * self.side * place(10.0, 1.0), 1.1 * place(20.0, -1.0));
            let ball = between(0.0, 1.0, (1.0 - 0.5 * (p.0 - x).hypot(p.1 - y)).clamp(0.0, 1.0).powf(18.0 + 8.0 * part));
            for (s, v) in sum.iter_mut().zip(self.pick(i)) {
                *s += v * ball;
            }
            all += ball;
        }
        let edge = (self.px * 9.0).max(0.01);
        lerp3(self.back(), sum.map(|v| v / all.max(1e-4)), between(0.4, 0.4 + edge, all))
    }

    fn silk(&self, p: P) -> Rgb {
        let t = 0.0625 * (self.t * 2.0 + 118.0);
        let (mut x, mut y) = (p.0 * 1.4, p.1 * 1.4);
        let turn = value_noise((x + t, y + t), self.seed) * TAU;
        let far = value_noise((x * 2.0 - t, y * 2.0 - t), self.seed) * self.amount;
        (x, y) = (x + far * turn.cos(), y + far * turn.sin());
        for i in 1..9 {
            let i = i as f32;
            x += 0.8 / i * (t * 4.0 + i * 1.5 * y).cos();
            y += 0.8 / i * (t * 4.0 + i * x).cos();
        }
        self.ramp(0.5 + 0.5 * (x * 1.6).sin() * (y * 1.6).cos(), 1.0)
    }

    fn smoke_ring(&self, p: P) -> Rgb {
        let far = p.0.hypot(p.1).max(1e-3);
        let turn = p.1.atan2(p.0);
        let out = 0.5 * far - far.sqrt().recip();
        // a circle through the noise has no seam where the angle starts again
        let at = |time: f32, seed: u64| layers((turn.cos() * 1.6 + time - out * 1.5, turn.sin() * 1.6 + out * 1.5), 6, seed);
        let noise = at(self.t * 0.12, self.seed);
        let r = far * (0.7 + 1.1 * noise * (0.4 + self.amount));
        let ring = (1.0 - between(0.25, 0.75, r)) * between(0.08, 0.25, r);
        let c = self.ramp(ring * ring, 1.0);
        lerp3(self.back(), c, ring)
    }

    fn rays(&self, p: P) -> Rgb {
        let (x, y) = (p.0, p.1 + 0.55);
        let far = x.hypot(y);
        let t = 0.2 * self.t;
        let mut c = self.back();
        for i in 0..self.colors.len().saturating_sub(1).max(1) {
            let k = i as f32;
            let turn = y.atan2(x);
            let ray = |r: f32, many: f32, seed: u64| value_noise((turn * many + 40.0, r), seed).powf(1.6);
            let many = 5.0 + 4.0 * hash01(i as i64, 3, 0, self.seed);
            let light = ray(far * (1.0 + 0.4 * k) - 3.0 * t, many, self.seed + i as u64) * ray(far - 2.0 * t, many * 0.8, self.seed + 20 + i as u64);
            let near = (1.0 - between(0.0, 0.9, far)).powi(3) * 0.5;
            let k = ((light * 2.4 + near) * (0.3 + self.amount) * (1.0 - between(0.7, 1.7, far))).clamp(0.0, 1.0);
            c = lerp3(c, self.pick(i), k);
        }
        c
    }

    fn nerves(&self, p: P) -> Rgb {
        let t = 0.5 * self.t;
        let (mut q, mut sum, mut res, mut scale) = ((p.0 * 0.75, p.1 * 0.75), (0.0, 0.0), 0.0, 8.0);
        for j in 0..15 {
            q = rotate(q, -1.0);
            sum = rotate(sum, -1.0);
            let layer = (q.0 * scale + j as f32 + sum.0 - t, q.1 * scale + j as f32 + sum.1 - t);
            sum = (sum.0 + layer.0.sin(), sum.1 + layer.1.sin());
            res += (1.0 + 0.5 * (layer.0.cos() + layer.1.cos())) / scale;
            scale *= 1.2;
        }
        let light = (1.05 * res * res).powf(1.2 + 3.0 * (1.0 - self.amount)).min(1.4);
        let c = lerp3(self.pick(0), self.pick(1), between(0.7, 1.4, light));
        lerp3(self.back(), c, light.min(1.0))
    }

    fn cells(&self, p: P) -> Rgb {
        let (x, y) = (p.0 * 5.0, p.1 * 5.0);
        let (xi, yi) = (x.floor(), y.floor());
        let centre = |gx: f32, gy: f32| {
            let o = |s: u64| 0.5 + 0.38 * (self.t * 0.7 + TAU * rand(gx, gy, self.seed + s)).sin();
            (gx + o(1), gy + o(2))
        };
        let around = |n: i32| (-n..=n).flat_map(move |j| (-n..=n).map(move |i| (xi + i as f32, yi + j as f32)));
        let mut near = (f32::MAX, (0.0, 0.0), 0.0);
        for (gx, gy) in around(1) {
            let c = centre(gx, gy);
            let d = (c.0 - x).hypot(c.1 - y);
            if d < near.0 {
                near = (d, c, rand(gx, gy, self.seed + 3));
            }
        }
        let mut border = f32::MAX;
        for (gx, gy) in around(2) {
            let (c, m) = (centre(gx, gy), near.1);
            let (dx, dy) = (c.0 - m.0, c.1 - m.1);
            let long = dx.hypot(dy);
            if long > 1e-3 {
                border = border.min((((m.0 + c.0) / 2.0 - x) * dx + ((m.1 + c.1) / 2.0 - y) * dy) / long);
            }
        }
        let gap = 0.03 + 0.05 * self.amount;
        lerp3(self.back(), self.pick((near.2 * 97.0) as usize), between(gap - self.px * 5.0, gap + self.px * 5.0, border))
    }

    fn swirl(&self, p: P) -> Rgb {
        let far = p.0.hypot(p.1).max(1e-3);
        let turn = 4.0 * p.1.atan2(p.0) + self.t;
        let v = fract(far.powf(-0.4 - self.amount) + turn / TAU);
        let bands = (self.colors.len()) as f32;
        let i = (v * bands) as usize;
        let k = between(0.0, (self.px * 4.0 / far).max(0.02), fract(v * bands) / bands);
        let last = self.colors.len() - 1;
        let c = lerp3(self.colors[(i + last) % self.colors.len()], self.colors[i.min(last)], k);
        lerp3(self.back(), c, between(0.0, 0.12, far))
    }

    fn water(&self, p: P) -> Rgb {
        let caustic = |scale: f32, t: f32| {
            let (mut q, mut n, mut sum, mut scale) = ((p.0 * 7.0, p.1 * 7.0), (0.1, 0.1), 0.2, scale);
            for j in 0..6 {
                q = rotate(q, 0.5);
                n = rotate(n, 0.5);
                let k = j as f32;
                let drift = (0.5 + 0.5 * k) * ((j % 2) as f32 - 1.0) * t;
                let v = (q.0 * scale + k + n.0 + drift, q.1 * scale + k + n.1 + drift);
                n = (n.0 + v.0.sin(), n.1 + v.1.sin());
                sum += (v.0.cos() + v.1.cos()) / scale;
                scale *= 1.1;
            }
            sum + 1.0
        };
        let light = (caustic(1.5, self.t) + 0.5 * caustic(2.0, 0.75 * self.t)).powi(2) * 0.11 * (0.4 + self.amount);
        let deep = self.ramp(0.45 + 0.35 * p.1 + 0.3 * (layers((p.0 * 2.0 + self.t * 0.05, p.1 * 2.0), 3, self.seed) - 0.5), 1.0);
        lerp3(deep, [1.0; 3], light.clamp(0.0, 0.8))
    }

    fn line_waves(&self, p: P) -> Rgb {
        let mut c = self.back();
        for i in 0..14 {
            let k = i as f32 / 13.0;
            let y = 0.32 * (k - 0.5) + 0.16 * (0.3 + self.amount) * ((p.0 * 3.0 + self.t * 0.5 + k * 2.2).sin() + 0.5 * (p.0 * 5.3 - self.t * 0.35 + k * 3.1).sin());
            let line = self.edge((p.1 - y).abs() - 0.0016);
            c = lerp3(c, self.pick(i * self.colors.len() / 14), line * (0.25 + 0.75 * k));
        }
        c
    }

    fn dots(&self, p: P) -> Rgb {
        let size = 0.032;
        let (x, y) = rotate(p, 0.4);
        let cell = ((x / size).floor(), (y / size).floor());
        let middle = rotate(((cell.0 + 0.5) * size, (cell.1 + 0.5) * size), -0.4);
        let swell = 0.5 + 0.5 * (middle.0 * 2.2 + middle.1 * 3.0 - self.t * 0.6).sin();
        let r = size * 0.62 * (0.12 + 0.88 * swell * between(-0.6, 0.6, middle.1)) * (0.4 + 0.8 * self.amount);
        let d = (x / size - cell.0 - 0.5).hypot(y / size - cell.1 - 0.5) * size - r;
        lerp3(self.back(), self.pick(0), self.edge(d))
    }

    fn grid(&self, p: P) -> Rgb {
        let line = |size: f32, thick: f32| {
            let d = from_line((p.0 + self.t * 0.006) / size).min(from_line((p.1 + self.t * 0.006) / size)) * size;
            self.edge(d - thick)
        };
        let c = lerp3(self.back(), self.pick(0), line(0.025, 0.0004) * 0.36 * self.amount * 2.0);
        lerp3(c, self.pick(0), line(0.125, 0.0009) * 0.75 * (self.amount * 2.0).min(1.6))
    }

    /// A sun over a glowing floor that comes towards the viewer.
    fn neon_floor(&self, p: P) -> Rgb {
        const HORIZON: f32 = 0.12;
        let (sky, line, sun) = (self.back(), self.pick(0), self.pick(1));
        if p.1 < HORIZON {
            let mut c = lerp3(sky, line, 0.5 * between(-0.45, HORIZON, p.1).powi(2));
            if rand(p.0 * 300.0, p.1 * 300.0, self.seed) > 0.9985 {
                c = lerp3(c, [1.0; 3], 0.5 * between(0.0, -0.3, p.1));
            }
            let d = p.0.hypot(p.1 + 0.06) - 0.26;
            let height = (p.1 + 0.32) / 0.44;
            let gaps = if height > 0.45 { between(0.0, 0.05, fract(height * 9.0 + self.t * 0.25) - (height - 0.45) * 0.9) } else { 1.0 };
            let face = lerp3(self.pick(2), sun, height.clamp(0.0, 1.0));
            c = lerp3(c, sun, 0.45 * (1.0 - between(0.0, 0.3, d)));
            return lerp3(c, face, self.edge(d) * gaps);
        }
        let near = 0.1 / (p.1 - HORIZON + 0.004);
        let (gx, gz) = (p.0 * near * 6.0, near * 4.0 + self.t * 1.2);
        let soft = near * self.px * 7.0;
        let d = from_line(gx) - soft;
        let e = from_line(gz) - soft * near * 5.0;
        let glow = (0.035 / (d.max(0.0) + 0.035)).powi(2).max((0.035 / (e.max(0.0) + 0.035)).powi(2));
        lerp3(lerp3(sky, line, 0.35 * between(0.35, 0.0, p.1 - HORIZON)), line, glow * between(0.0, 0.05, p.1 - HORIZON) * (0.4 + self.amount))
    }

    fn sunburst(&self, p: P) -> Rgb {
        let (x, y) = (p.0, p.1 - 0.12);
        let many = 8.0 + (self.amount * 16.0).round();
        let v = fract((y.atan2(x) + self.t * 0.12) / TAU * many) - 0.5;
        // far from the middle an edge is as wide as anywhere else
        let d = (v.abs() - 0.25) * TAU / many * x.hypot(y);
        lerp3(self.back(), self.pick(0), self.edge(d))
    }

    fn stripes(&self, p: P) -> Rgb {
        let size = 0.05 + 0.16 * self.amount;
        let at = ((p.0 + p.1) * 0.707 + self.t * 0.02) / size;
        let count = self.colors.len() as i64;
        let i = at.floor() as i64;
        let k = between(0.0, self.px / size * 1.5, fract(at));
        lerp3(self.colors[(i - 1).rem_euclid(count) as usize], self.colors[i.rem_euclid(count) as usize], k)
    }

    /// Squares that swell and shrink in slow waves.
    fn checks(&self, p: P) -> Rgb {
        let bend = self.amount * 0.06;
        let x = p.0 + bend * (p.1 * 6.0 + self.t * 0.7).sin();
        let y = p.1 + bend * (p.0 * 6.0 + self.t * 0.6).cos();
        let size = 0.125;
        let (dx, dy) = (from_line(x / size) * size, from_line(y / size) * size);
        let even = ((x / size + 0.0).floor() + (y / size).floor()).rem_euclid(2.0) < 0.5;
        let k = self.edge(-(dx.min(dy))) * 2.0 - 1.0;
        let k = 0.5 + 0.5 * k.clamp(0.0, 1.0) * if even { 1.0 } else { -1.0 };
        lerp3(self.back(), self.pick(0), k)
    }

    /// Squiggles, triangles, rings and bars, drifting apart from each other.
    fn confetti(&self, p: P) -> Rgb {
        let size = 0.17;
        let mut c = self.back();
        let (cx, cy) = ((p.0 / size).floor(), (p.1 / size).floor());
        for (gx, gy) in (-1..=1).flat_map(|j| (-1..=1).map(move |i| (cx + i as f32, cy + j as f32))) {
            let r = |k: u64| rand(gx, gy, self.seed + k);
            if r(1) > 0.35 + 0.5 * self.amount {
                continue;
            }
            let bob = 0.05 * (self.t * (0.4 + r(9)) + TAU * r(8)).sin();
            let at = ((p.0 / size - gx - 0.25 - 0.5 * r(2)), (p.1 / size - gy - 0.25 - 0.5 * r(3) - bob));
            let (x, y) = rotate(at, TAU * r(4) + self.t * 0.25 * (r(5) - 0.5));
            let ring = |x: f32, y: f32, r: f32, w: f32| (x.hypot(y) - r).abs() - w;
            let d = match (r(6) * 6.0) as i32 {
                0 => x.hypot(y) - 0.12,
                1 => ring(x, y, 0.13, 0.03),
                2 => (x.abs() * 0.866 - y * 0.5).max(y) - 0.085,
                3 => (x.abs() - 0.2).max((y - 0.05 * (x * 32.0).sin()).abs() - 0.022),
                4 => (x.abs() - 0.18).max(y.abs() - 0.035),
                _ => (x.abs() - 0.035).max(y.abs() - 0.13).min((y.abs() - 0.035).max(x.abs() - 0.13)),
            };
            c = lerp3(c, self.pick((r(7) * 50.0) as usize), self.edge(d * size));
        }
        c
    }

    fn stars(&self, p: P) -> Rgb {
        let mut c = lerp3(self.back(), self.pick(1), 0.35 * layers((p.0 * 2.0 + self.t * 0.02, p.1 * 2.0), 4, self.seed + 40).powi(2));
        for i in 0..5 {
            let depth = fract(i as f32 / 5.0 + self.t * 0.04);
            let scale = 14.0 * (1.0 - depth) + 1.0;
            let q = (p.0 * scale + i as f32 * 17.0, p.1 * scale);
            let (gx, gy) = (q.0.floor(), q.1.floor());
            let seed = self.seed + 60 + i;
            if rand(gx, gy, seed) < 0.25 + 0.4 * self.amount {
                let at = (gx + 0.2 + 0.6 * rand(gx, gy, seed + 9), gy + 0.2 + 0.6 * rand(gx, gy, seed + 19));
                let d = (q.0 - at.0).hypot(q.1 - at.1) / scale;
                let size = 0.0012 + 0.004 * depth * rand(gx, gy, seed + 29);
                let shine = (size / (d + 1e-5)).powf(1.8).min(1.0) * between(0.0, 0.2, depth) * between(1.0, 0.8, depth);
                c = lerp3(c, self.pick(0), shine);
            }
        }
        c
    }

    fn terrazzo(&self, p: P) -> Rgb {
        let size = 0.085;
        let mut c = self.back();
        let (cx, cy) = ((p.0 / size).floor(), (p.1 / size).floor());
        for (gx, gy) in (-1..=1).flat_map(|j| (-1..=1).map(move |i| (cx + i as f32, cy + j as f32))) {
            let r = |k: u64| rand(gx, gy, self.seed + k);
            let (x, y) = rotate((p.0 / size - gx - 0.5 - 0.7 * (r(1) - 0.5), p.1 / size - gy - 0.5 - 0.7 * (r(2) - 0.5)), TAU * r(3));
            let big = (0.12 + 0.3 * r(4)) * (0.6 + 0.7 * self.amount);
            // a stone is what is left inside a few straight cuts
            let d = (0..5).map(|i| { let a = TAU * (i as f32 + 0.6 * r(10 + i as u64)) / 5.0; x * a.cos() + y * a.sin() - big * (0.55 + 0.5 * r(20 + i as u64)) }).fold(f32::MIN, f32::max);
            c = lerp3(c, self.pick((r(5) * 50.0) as usize), self.edge(d * size));
        }
        c
    }

    fn ruled(&self, p: P) -> Rgb {
        let mut c = self.back();
        let fibre = layers((p.0 * 60.0, p.1 * 60.0), 3, self.seed) - 0.5;
        c = c.map(|v| v + fibre * 0.05 * self.amount);
        c = lerp3(c, self.pick(0), self.edge(from_line(p.1 / 0.055 + 0.3) * 0.055 - 0.0007) * 0.55);
        lerp3(c, self.pick(1), self.edge((p.0 + self.side - 0.16).abs() - 0.0009) * 0.7)
    }

    fn scan_lines(&self, p: P) -> Rgb {
        let far = (p.0 / self.side.max(0.5)).hypot(p.1 * 2.0) * 0.6;
        let c = lerp3(self.back(), self.pick(0), 0.16 * (1.0 - between(0.0, 1.0, far)));
        let line = 0.5 + 0.5 * (p.1 * TAU * 180.0).sin();
        let sweep = (1.0 - (fract(p.1 * 0.5 + 0.25 - self.t * 0.09) * 9.0).min(1.0)).powi(2);
        let flicker = 0.02 * value_noise((self.t * 9.0, 0.0), self.seed);
        lerp3(c, self.pick(0), (line * 0.055 + sweep * 0.07) * (0.4 + self.amount) + flicker)
    }

    fn lights(&self, p: P) -> Rgb {
        let mut c = lerp3(self.back(), self.pick(1), 0.25 * between(-0.5, 0.5, p.1));
        for i in 0..26u64 {
            let r = |k: u64| hash01(i as i64, k as i64, 0, self.seed + 70);
            let big = 0.03 + 0.09 * r(1);
            let x = (r(2) * 2.4 - 1.2) * self.side * 1.2 + 0.05 * (self.t * (0.2 + 0.3 * r(3)) + 9.0 * r(4)).sin();
            let y = 0.7 - fract(r(5) + self.t * 0.018 * (0.5 + r(6))) * 1.4;
            let d = (p.0 - x).hypot(p.1 - y) - big;
            let soft = 0.004 + 0.02 * r(7);
            let k = between(soft, -soft, d) * (0.55 + 0.45 * between(-big * 0.5, 0.0, d)) * (0.1 + 0.35 * r(8)) * (0.4 + self.amount);
            c = lerp3(c, self.pick(i as usize), k);
        }
        c
    }

    fn clouds(&self, p: P) -> Rgb {
        let sky = lerp3(self.back(), self.pick(0), between(-0.5, 0.5, p.1));
        let q = (p.0 * 1.7 + self.t * 0.03, p.1 * 3.0);
        let bend = layers((q.0 + 4.0, q.1 + self.t * 0.02), 3, self.seed);
        let puff = layers((q.0 + bend, q.1 + bend * 0.6), 6, self.seed + 11);
        lerp3(sky, self.pick(1), between(0.62 - 0.25 * self.amount, 0.78, puff) * 0.95)
    }

    /// Quarter circles, halves and diagonals in a grid. One after another turns.
    fn tiles(&self, p: P) -> Rgb {
        let size = 0.25;
        let (gx, gy) = ((p.0 / size).floor(), (p.1 / size).floor());
        let r = |k: u64| rand(gx, gy, self.seed + k);
        let when = self.t * 0.25 + 4.0 * r(9);
        let turn = (r(1) * 4.0).floor() + when.floor() + between(0.8, 1.0, fract(when));
        let (x, y) = rotate((p.0 / size - gx - 0.5, p.1 / size - gy - 0.5), turn * PI / 2.0);
        let ground = self.colors[(r(2) * 50.0) as usize % self.colors.len()];
        let other = |k: u64| self.colors[(((r(2) * 50.0) as usize) + 1 + (r(k) * 50.0) as usize % (self.colors.len() - 1).max(1)) % self.colors.len()];
        let far = (x + 0.5).hypot(y + 0.5);
        let c = match (r(4) * 5.0) as i32 {
            0 => lerp3(ground, other(5), self.edge((far - 1.0) * size)),
            1 => lerp3(lerp3(ground, other(5), self.edge((far - 1.0) * size)), other(6), self.edge((far - 0.5) * size)),
            2 => lerp3(ground, other(5), self.edge((x + y) * 0.7 * size)),
            3 => lerp3(ground, other(5), self.edge((x.hypot(y) - 0.36) * size)),
            _ => lerp3(ground, other(5), self.edge(x * size)),
        };
        // while a tile turns, its corners leave its place: keep them inside
        if x.abs().max(y.abs()) > 0.5 + self.px / size { ground } else { c }
    }

    /// Overlapping fans of thin rings, as on theatres of the 1920s.
    fn fans(&self, p: P) -> Rgb {
        let size = 0.19;
        let y = p.1 / size * 2.0 + self.t * 0.05;
        let mut c = self.back();
        for row in [2, 1, 0, -1] {
            let gy = y.floor() - row as f32 + 1.0;
            let x = p.0 / size + 0.5 * gy.rem_euclid(2.0);
            let d = (fract(x) - 0.5).hypot((y - gy) * 0.5);
            if d < 0.5 {
                let rings = from_line(d * 10.0) / 10.0 - 0.006 - 0.012 * self.amount;
                c = lerp3(self.back(), self.pick(0), self.edge(rings * size));
                c = lerp3(c, self.pick(1), self.edge((d - 0.07) * size));
            }
        }
        c
    }

    fn contours(&self, p: P) -> Rgb {
        let height = |x: f32, y: f32| layers((x * 1.9 + 7.0, y * 1.9 + self.t * 0.02), 3, self.seed) * 14.0 * (0.5 + self.amount);
        let h = height(p.0, p.1);
        let step = self.px * 2.0;
        let slope = ((height(p.0 + step, p.1) - h).hypot(height(p.0, p.1 + step) - h) / step).max(0.5);
        let strong = h.round().rem_euclid(5.0) < 0.5;
        let line = self.edge(from_line(h) / slope - if strong { 0.0014 } else { 0.0005 });
        lerp3(self.back(), self.pick(0), line * if strong { 0.8 } else { 0.45 })
    }

    fn flat(&self, p: P) -> Rgb {
        lerp3(self.back(), self.pick(0), 0.35 * self.amount * between(0.1, 1.0, p.0.hypot(p.1)))
    }
}

pub fn moving_background(img: &mut Image, e: &EffectInstance, cx: &FxCtx) {
    let count = (fv(e, "colors", cx).round() as usize).clamp(2, 5);
    let colors = ["color1", "color2", "color3", "color4", "color5"].iter().take(count).map(|id| { let c = cv(e, id, cx); [c[0], c[1], c[2]] }).collect();
    let (w, h) = (img.w as f32, img.h as f32);
    let scale = (fv(e, "scale", cx) / 100.0).max(0.1);
    let scene = Scene {
        colors,
        t: cx.seconds as f32 * fv(e, "speed", cx) / 100.0,
        amount: fv(e, "amount", cx) / 100.0,
        px: 1.0 / h / scale,
        seed: fv(e, "seed", cx) as u64,
        side: w / h / 2.0 / scale,
    };
    let pattern = chv(e, "pattern");
    let grain = fv(e, "grain", cx) / 100.0 * 0.22;
    let frame = (cx.seconds * cx.frame_rate).round() as i64;
    generate(img, |x, y, under| {
        let p = ((x - w / 2.0) / h / scale, (y - h / 2.0) / h / scale);
        let mut c = match pattern {
            0 => scene.mesh(p),
            1 => scene.grain_wave(p, (x, y)),
            2 => scene.blobs(p, (x, y)),
            3 => scene.lava(p),
            4 => scene.silk(p),
            5 => scene.smoke_ring(p),
            6 => scene.rays(p),
            7 => scene.nerves(p),
            8 => scene.cells(p),
            9 => scene.swirl(p),
            10 => scene.water(p),
            11 => scene.line_waves(p),
            12 => scene.dots(p),
            13 => scene.grid(p),
            14 => scene.neon_floor(p),
            15 => scene.sunburst(p),
            16 => scene.stripes(p),
            17 => scene.checks(p),
            18 => scene.confetti(p),
            19 => scene.stars(p),
            20 => scene.terrazzo(p),
            21 => scene.ruled(p),
            22 => scene.scan_lines(p),
            23 => scene.lights(p),
            24 => scene.clouds(p),
            25 => scene.tiles(p),
            26 => scene.fans(p),
            27 => scene.contours(p),
            _ => scene.flat(p),
        };
        // a trace of noise is always there, or wide soft colours break into bands
        let noise = hash01(x as i64, y as i64, frame, 77) + hash01(x as i64, y as i64, frame, 78) - 1.0;
        c = c.map(|v| (v + noise * (grain + 0.006)).clamp(0.0, 1.0));
        let c = dec(c);
        [c[0] * under[3], c[1] * under[3], c[2] * under[3], under[3]]
    });
}
