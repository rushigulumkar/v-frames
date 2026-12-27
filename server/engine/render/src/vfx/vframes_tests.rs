//! Tests for the effects that v-frames adds. Each repair gets a picture with a known fault, and
//! must take most of it away without harming the rest.

use std::sync::Arc;

use filmcraft_project::find_effect;

use super::*;
use crate::maps::{Kind, Plane};

const RATE: f64 = 24.0;

/// A clip that is drawn on demand: `scene(seconds from now)`.
struct Clip<F> {
    scene: F,
    map: Option<Plane>,
    behind: Option<Image>,
}

impl<F: Fn(f64) -> Image + Sync> FxEnv for Clip<F> {
    fn frame(&self, dt: f64, _: &EffectInstance) -> Option<Image> {
        Some((self.scene)(dt))
    }
    fn source_frame(&self, dt: f64, scale: f32) -> Option<Image> {
        let full = (self.scene)(dt);
        let (w, h) = ((full.w as f32 * scale).round().max(1.0) as usize, (full.h as f32 * scale).round().max(1.0) as usize);
        Some(resize(full, w, h))
    }
    fn track(&self, index: usize) -> Option<Image> {
        (index == 0).then(|| self.behind.clone()).flatten()
    }
    fn map(&self, _: Kind, _: f64) -> Option<Arc<Plane>> {
        self.map.as_ref().map(|m| Arc::new(Plane { w: m.w, h: m.h, px: m.px.clone() }))
    }
    fn layer_to_output(&self) -> Affine {
        Affine::IDENTITY
    }
    fn clip_seconds(&self) -> f64 {
        10.0
    }
    fn clip_offset(&self) -> f64 {
        5.0
    }
    fn frame_rate(&self) -> f64 {
        RATE
    }
    fn media_timecode(&self) -> String {
        String::new()
    }
    fn file_name(&self) -> String {
        String::new()
    }
    fn sequence_name(&self) -> String {
        String::new()
    }
    fn sequence_size(&self) -> (u32, u32) {
        self.source_size()
    }
    fn source_size(&self) -> (u32, u32) {
        let now = (self.scene)(0.0);
        (now.w as u32, now.h as u32)
    }
    fn clip_key(&self) -> u64 {
        1
    }
}

fn clip<F: Fn(f64) -> Image + Sync>(scene: F) -> Clip<F> {
    Clip { scene, map: None, behind: None }
}

fn draw<F: Fn(f64) -> Image + Sync>(id: &str, values: &[(&str, ParamValue)], clip: &Clip<F>) -> Image {
    let mut e = find_effect(id).unwrap().instance();
    for (k, v) in values {
        e.param_mut(k).unwrap_or_else(|| panic!("{id} has no {k}")).value = v.clone();
    }
    let cx = FxCtx {
        t: Tick::ZERO,
        px_scale: 1.0,
        mask_scale: 1.0,
        seconds: 5.0,
        timecode: "",
        clip_name: "",
        project: None,
        env: Some(clip),
        frame_rate: RATE,
        working: filmcraft_color::WorkingSpace::Rec709,
    };
    let mut img = (clip.scene)(0.0);
    crate::effects::apply(&mut img, &e, &cx);
    assert!(img.px.iter().all(|v| v.is_finite()), "{id}");
    img
}

fn num(v: f64) -> ParamValue {
    ParamValue::Float(v)
}

fn paint(w: usize, h: usize, f: impl Fn(f32, f32) -> [f32; 3]) -> Image {
    let mut img = Image::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let c = f(x as f32 + 0.5, y as f32 + 0.5);
            img.px[(y * w + x) * 4..(y * w + x) * 4 + 4].copy_from_slice(&[c[0], c[1], c[2], 1.0]);
        }
    }
    img
}

/// Something with detail everywhere, that can be asked for at any place.
fn scenery(x: f32, y: f32) -> [f32; 3] {
    let n = noise3(x / 9.0, y / 9.0, 0.5, 9) * 0.3 + noise3(x / 23.0, y / 23.0, 0.5, 4) * 0.3;
    [(0.35 + n).clamp(0.02, 0.95), (0.3 + n * 0.8).clamp(0.02, 0.95), (0.32 - n * 0.5).clamp(0.02, 0.95)]
}

/// The usual difference between two pictures, `edge` pixels from the border.
fn apart(a: &Image, b: &Image, edge: usize) -> f32 {
    let (mut sum, mut n) = (0.0, 0);
    for y in edge..a.h - edge {
        for x in edge..a.w - edge {
            let (p, q) = (a.get(x, y), b.get(x, y));
            sum += (0..3).map(|c| (p[c] - q[c]).powi(2)).sum::<f32>();
            n += 3;
        }
    }
    (sum / n as f32).sqrt()
}

#[test]
fn noise_goes_and_what_moves_leaves_no_ghost() {
    let clean = |dt: f64| {
        let left = 40.0 + dt * RATE * 8.0;
        paint(160, 90, move |x, y| if (f64::from(x) - left).abs() < 10.0 && y > 30.0 && y < 60.0 { [0.9, 0.9, 0.2] } else { scenery(x, y) })
    };
    let noisy = |dt: f64| {
        let mut img = clean(dt);
        let frame = (dt * RATE).round() as i64 + 100;
        for (i, p) in img.px.chunks_mut(4).enumerate() {
            for c in 0..3 {
                let n = hash01(i as i64, c as i64, frame, 1) + hash01(i as i64, c as i64, frame, 2) - 1.0;
                p[c] = (p[c] + n * 0.08).max(0.0);
            }
        }
        img
    };
    let (before, now) = (noisy(0.0), clean(0.0));
    let after = draw("time_denoise", &[("strength", num(60.0)), ("frames", num(3.0))], &clip(noisy));
    let (was, is) = (apart(&before, &now, 2), apart(&after, &now, 2));
    assert!(is < was * 0.55, "noise {was} became {is}");
    // where the square was a frame ago, and will be
    for x in [24, 58] {
        let p = after.get(x, 45);
        assert!(p[0] < 0.8, "a ghost at {x}: {p:?}");
    }
}

#[test]
fn wandering_bands_go() {
    let lit = |dt: f64| {
        let turn = dt * RATE * 1.9;
        paint(120, 180, move |x, y| {
            let k = 1.0 + 0.22 * ((y / 180.0 * std::f32::consts::TAU * 2.0) + turn as f32).sin();
            scenery(x, y).map(|v| v * k)
        })
    };
    let steady = paint(120, 180, scenery);
    let after = draw("band_flicker", &[("frames", num(8.0))], &clip(lit));
    let (was, is) = (apart(&lit(0.0), &steady, 0), apart(&after, &steady, 0));
    assert!(is < was * 0.3, "bands of {was} became {is}");
}

#[test]
fn a_leaning_picture_stands_up_again() {
    const FAST: f32 = 9.0;
    // the camera turns: every line is read a little later than the one above
    let turning = |dt: f64| {
        paint(320, 180, move |x, y| {
            let late = (y / 180.0 - 0.5) * 0.6;
            scenery(x + 400.0 - FAST * ((dt * RATE) as f32 + late), y)
        })
    };
    let upright = paint(320, 180, |x, y| scenery(x + 400.0, y));
    let after = draw("rolling_shutter", &[("readout", num(60.0))], &clip(turning));
    // the picture is a touch closer, so compare with the same closeness
    let zoom = 1.0 / (1.0 + FAST * 0.6 / 320.0);
    let expected = paint(320, 180, |x, y| {
        let p = upright.sample_bilinear_clamped((x - 160.0) * zoom + 160.0, (y - 90.0) * zoom + 90.0);
        [p[0], p[1], p[2]]
    });
    let (was, is) = (apart(&turning(0.0), &upright, 12), apart(&after, &expected, 12));
    assert!(is < was * 0.35, "a lean of {was} became {is}");
}

#[test]
fn a_locked_camera_is_left_alone() {
    let still = |_: f64| paint(320, 180, scenery);
    let after = draw("rolling_shutter", &[], &clip(still));
    assert!(apart(&after, &still(0.0), 0) < 1e-4);
}

#[test]
fn colour_fringes_go() {
    let (w, h) = (240usize, 136usize);
    let corner = (w as f32 / 2.0).hypot(h as f32 / 2.0);
    let bent = move |_: f64| {
        paint(w, h, move |x, y| {
            let (cx, cy) = (w as f32 / 2.0, h as f32 / 2.0);
            let at = |shift: f32| { let k = 1.0 / (1.0 + shift / corner); scenery((x - cx) * k + cx, (y - cy) * k + cy) };
            [at(4.0)[0], at(0.0)[1], at(-3.0)[2]]
        })
    };
    let straight = paint(w, h, scenery);
    let after = draw("fringe_repair", &[("red", num(4.0)), ("blue", num(-3.0))], &clip(bent));
    let (was, is) = (apart(&bent(0.0), &straight, 8), apart(&after, &straight, 8));
    assert!(is < was * 0.35, "fringes of {was} became {is}");
}

#[test]
fn halation_reddens_the_dark_beside_a_light() {
    let lamp = |_: f64| paint(80, 60, |x, y| if (x - 40.0).hypot(y - 30.0) < 8.0 { [1.0; 3] } else { [0.02; 3] });
    let after = draw("halation", &[], &clip(lamp));
    let (beside, away) = (after.get(52, 30), after.get(2, 2));
    assert!(beside[0] > 0.06 && beside[0] > beside[2] * 1.8, "{beside:?}");
    assert!((away[0] - 0.02).abs() < 0.01, "{away:?}");
}

#[test]
fn density_deepens_colour_and_leaves_greys() {
    let two = |_: f64| paint(20, 10, |x, _| if x < 10.0 { [0.1, 0.15, 0.6] } else { [0.3; 3] });
    let after = draw("film_density", &[("amount", num(60.0))], &clip(two));
    let (blue, grey) = (after.get(4, 5), after.get(15, 5));
    assert!(blue[0] < 0.09 && blue[1] < 0.14 && blue[2] <= 0.601, "{blue:?}");
    assert!((0..3).all(|c| (grey[c] - 0.3).abs() < 0.003), "{grey:?}");
}

#[test]
fn density_protects_skin() {
    let skin = |_: f64| paint(8, 8, |_, _| [0.45, 0.22, 0.14]);
    let change = |protect: f64| apart(&draw("film_density", &[("protect", num(protect))], &clip(skin)), &skin(0.0), 0);
    assert!(change(100.0) < change(0.0) * 0.5, "{} and {}", change(100.0), change(0.0));
}

#[test]
fn grain_keeps_the_brightness() {
    let grey = |_: f64| paint(200, 120, |_, _| [0.2; 3]);
    let after = draw("film_grain", &[("amount", num(60.0))], &clip(grey));
    let mean = after.px.chunks(4).map(|p| p[1]).sum::<f32>() / 24_000.0;
    assert!((mean - 0.2).abs() < 0.008, "{mean}");
    let grain = apart(&after, &grey(0.0), 0);
    assert!((0.015..0.08).contains(&grain), "{grain}");
}

fn left_half() -> Plane {
    Plane { w: 60, h: 40, px: (0..2400).map(|i| if i % 60 < 30 { 255 } else { 0 }).collect() }
}

#[test]
fn a_cutout_follows_the_map() {
    let scene = |_: f64| paint(120, 80, |x, _| if x < 60.0 { [0.7, 0.4, 0.3] } else { [0.1, 0.2, 0.5] });
    let mut here = clip(scene);
    // without a map nothing disappears
    assert!(draw("person_cutout", &[], &here).px.chunks(4).all(|p| p[3] == 1.0));
    here.map = Some(left_half());
    let after = draw("person_cutout", &[], &here);
    assert!(after.get(30, 40)[3] > 0.98 && after.get(90, 40)[3] < 0.02);
    let after = draw("person_cutout", &[("keep", ParamValue::Choice(1))], &here);
    assert!(after.get(30, 40)[3] < 0.02 && after.get(90, 40)[3] > 0.98);
    // the light behind reaches the edge of the cutout, not its middle
    let mut cut = clip(|_: f64| {
        let mut img = paint(120, 80, |_, _| [0.1; 3]);
        for (i, p) in img.px.chunks_mut(4).enumerate() {
            if i % 120 >= 60 {
                p.fill(0.0);
            }
        }
        img
    });
    cut.behind = Some(Image::filled(120, 80, [0.9, 0.9, 0.9, 1.0]));
    let after = draw("light_wrap", &[("width", num(8.0))], &cut);
    assert!(after.get(57, 40)[0] > 0.2 && after.get(10, 40)[0] < 0.11);
}

#[test]
fn only_what_is_out_of_focus_blurs() {
    let checks = |_: f64| paint(120, 80, |x, y| if (x as i32 / 2 + y as i32 / 2) % 2 == 0 { [0.8; 3] } else { [0.1; 3] });
    let mut here = clip(checks);
    here.map = Some(left_half());
    let rough = |img: &Image, x: usize| (30..50).map(|y| (img.get(x, y)[0] - img.get(x, y + 1)[0]).abs()).sum::<f32>();
    for (id, values) in [("portrait_blur", vec![("highlights", num(0.0))]), ("depth_focus", vec![("focus", num(100.0))])] {
        let after = draw(id, &values, &here);
        assert!(rough(&after, 15) > rough(&checks(0.0), 15) * 0.8, "{id}");
        assert!(rough(&after, 105) < rough(&checks(0.0), 105) * 0.2, "{id}");
    }
}

#[test]
fn haze_and_movement_grow_with_distance() {
    let scene = |_: f64| paint(120, 80, |_, _| [0.05; 3]);
    let mut here = clip(scene);
    here.map = Some(left_half());
    let after = draw("depth_haze", &[], &here);
    assert!(after.get(15, 40)[0] < 0.06 && after.get(105, 40)[0] > 0.12, "{:?}", after.get(105, 40));

    let mut posts = clip(|_: f64| paint(240, 60, |x, _| if (x - 60.0).abs() < 4.0 || (x - 180.0).abs() < 4.0 { [0.9; 3] } else { [0.05; 3] }));
    posts.map = Some(left_half());
    let place = |img: &Image, from: usize| {
        let row: Vec<f32> = (from..from + 100).map(|x| img.get(x, 30)[0] - 0.05).collect();
        from as f32 + row.iter().enumerate().map(|(i, v)| i as f32 * v).sum::<f32>() / row.iter().sum::<f32>()
    };
    let moved = |p: f64| draw("depth_parallax", &[("movement", ParamValue::Choice(2)), ("position", num(p)), ("amount", num(5.0))], &posts);
    let (a, b) = (moved(-100.0), moved(100.0));
    let (near, far) = (place(&b, 10) - place(&a, 10), place(&b, 130) - place(&a, 130));
    assert!((near - far).abs() > 8.0 && near * far < 0.0, "near {near}, far {far}");
}

/// A picture with a light, a dark and a coloured part.
fn scene_for_prints(w: usize, h: usize) -> Image {
    let mut img = Image::new(w, h);
    for (i, p) in img.px.chunks_mut(4).enumerate() {
        let (x, y) = ((i % w) as f32 / w as f32, (i / w) as f32 / h as f32);
        let c = if (x - 0.65).hypot((y - 0.5) * 0.56) < 0.17 { [0.75, 0.2, 0.08] } else { [x * 0.8, x * 0.8, x * 0.7 + 0.1] };
        p.copy_from_slice(&[c[0], c[1], c[2], 1.0]);
    }
    img
}

fn drawn(effect: &str, params: &[(&str, ParamValue)], img: &Image, seconds: f64) -> Image {
    let mut e = find_effect(effect).unwrap().instance();
    for (id, value) in params {
        e.param_mut(id).unwrap().value = value.clone();
    }
    let mut out = img.clone();
    let cx = FxCtx {
        t: Tick::ZERO,
        px_scale: img.h as f32 / 1080.0,
        mask_scale: 1.0,
        seconds,
        timecode: "",
        clip_name: "",
        project: None,
        env: None,
        frame_rate: RATE,
        working: Default::default(),
    };
    assert!(apply(&mut out, &e, &cx));
    out
}

#[test]
fn every_moving_background_fills_the_picture_moves_and_comes_out_the_same_twice() {
    let empty = Image::filled(192, 108, [0.0, 0.0, 0.0, 1.0]);
    for (i, name) in filmcraft_project::effect::PATTERNS.iter().enumerate() {
        let params = [("pattern", ParamValue::Choice(i as u32))];
        let (first, again, later) = (drawn("moving_background", &params, &empty, 1.0), drawn("moving_background", &params, &empty, 1.0), drawn("moving_background", &params, &empty, 3.0));
        assert!(first.px == again.px, "{name} is not the same twice");
        assert!(first.px.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v)), "{name}");
        let change = first.px.iter().zip(&later.px).map(|(a, b)| (a - b).abs()).sum::<f32>() / first.px.len() as f32;
        assert!(change > 0.002 || ["Plain", "Terrazzo", "Ruled Paper", "Grid", "Contours", "Scan Lines", "Lights", "Fans", "Tiles", "Checks", "Dots", "Line Waves", "Stars"].contains(name), "{name} stands still: {change}");
        assert!(change > 0.0, "{name}");
    }
}

#[test]
fn print_looks_keep_light_and_dark_apart() {
    let img = scene_for_prints(480, 270);
    let mean = |img: &Image, from: usize, to: usize| {
        let all: Vec<f32> = (0..img.h).flat_map(|y| (from..to).map(move |x| (x, y))).map(|(x, y)| luma([img.get(x, y)[0], img.get(x, y)[1], img.get(x, y)[2]])).collect();
        all.iter().sum::<f32>() / all.len() as f32
    };
    for (effect, params) in [
        ("halftone", vec![]),
        ("halftone", vec![("style", ParamValue::Choice(1))]),
        ("halftone", vec![("style", ParamValue::Choice(2))]),
        ("dither", vec![]),
        ("dither", vec![("own_colors", ParamValue::Bool(true)), ("steps", num(4.0))]),
        ("photocopy", vec![]),
        ("ribbed_glass", vec![]),
        ("old_tape", vec![]),
    ] {
        let out = drawn(effect, &params, &img, 1.0);
        assert!(out.px.iter().all(|v| v.is_finite()), "{effect}");
        assert!(out.px != img.px, "{effect} does something");
        assert!(mean(&out, 0, 60) + 0.1 < mean(&out, 420, 480), "{effect}: {} {}", mean(&out, 0, 60), mean(&out, 420, 480));
        assert!(drawn(effect, &params, &img, 1.0).px == out.px, "{effect} is the same twice");
        // nothing is drawn where the clip is clear
        let clear = drawn(effect, &params, &Image::new(64, 36), 1.0);
        assert!(clear.px.iter().all(|v| *v == 0.0), "{effect} draws on nothing");
    }
}

/// Not a check: `SHEET=folder cargo test … sheet_of_themes -- --ignored` writes a picture of each.
#[test]
#[ignore = "writes pictures to look at"]
fn sheet_of_themes() {
    let Ok(folder) = std::env::var("SHEET") else { return };
    let save = |name: &str, img: &Image| {
        let mut out = format!("P6 {} {} 255\n", img.w, img.h).into_bytes();
        out.extend(img.over_black_rgba8().chunks(4).flat_map(|p| [p[0], p[1], p[2]]));
        std::fs::write(format!("{folder}/{name}.ppm"), out).unwrap();
    };
    let empty = Image::filled(1920, 1080, [0.0, 0.0, 0.0, 1.0]);
    for (i, name) in filmcraft_project::effect::PATTERNS.iter().enumerate() {
        let now = std::time::Instant::now();
        let img = drawn("moving_background", &[("pattern", ParamValue::Choice(i as u32))], &empty, 2.0);
        println!("{name}: {} ms", now.elapsed().as_millis());
        save(&format!("{i:02}-{}", name.replace(' ', "-")), &img);
    }
    let img = scene_for_prints(1920, 1080);
    for (name, effect, params) in [
        ("p1-ink", "halftone", vec![]),
        ("p2-cmyk", "halftone", vec![("style", ParamValue::Choice(1))]),
        ("p3-dither", "dither", vec![("size", num(8.0))]),
        ("p4-photocopy", "photocopy", vec![]),
        ("p5-ribbed", "ribbed_glass", vec![]),
        ("p6-tape", "old_tape", vec![("tracking", ParamValue::Bool(true))]),
    ] {
        let now = std::time::Instant::now();
        let out = drawn(effect, &params, &img, 2.0);
        println!("{name}: {} ms", now.elapsed().as_millis());
        save(name, &out);
    }
}

#[test]
fn a_pencil_drawing_shows_its_lines_first_and_takes_the_color() {
    // left: a line that comes early. Right: shading that comes late. In shades of dark, as v-frames saves them
    let code = |v: f32| filmcraft_color::srgb_to_linear((20.0 + v * 64.0) / 255.0);
    let scene = move |_: f64| {
        let mut i = Image::new(20, 10);
        for (at, p) in i.px.chunks_exact_mut(4).enumerate() {
            let (first, lines, last, ink) = if at % 20 < 10 { (0.1, 1.0, 0.12, 0.8) } else { (0.5, 0.0, 0.9, 0.6) };
            p.copy_from_slice(&[code(first) * ink, code(lines) * ink, code(last) * ink, ink]);
        }
        i
    };
    let at = |done: f64| { let i = draw("pencil_drawing", &[("done", num(done)), ("color", ParamValue::Color([1.0, 0.0, 0.0, 1.0]))], &clip(scene)); (i.get(3, 5), i.get(16, 5)) };
    assert_eq!((at(0.0).0[3], at(0.0).1[3]), (0.0, 0.0));
    let (line, shade) = at(30.0);
    assert!(line[3] > 0.75 && shade[3] == 0.0);
    let half = at(70.0).1[3];
    assert!(half > 0.1 && half < 0.5, "{half}");
    let (line, shade) = at(100.0);
    assert!((line[3] - 0.8).abs() < 1e-3 && (shade[3] - 0.6).abs() < 1e-3);
    assert!((line[0] - 0.8).abs() < 1e-3 && line[1] == 0.0 && line[2] == 0.0);
}
