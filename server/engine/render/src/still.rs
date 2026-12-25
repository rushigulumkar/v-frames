//! Pictures that stay the same from one frame to the next, kept for the GPU plan.
//!
//! Added for v-frames. The plan used to draw every graphic again for every frame and hand the
//! compositor a new pixel buffer each time, so a background that never moves cost a full-size
//! drawing, a conversion and an upload 60 times a second. Here a picture is stored under a hash of
//! everything it depends on, and while that stays the same the plan gets the same [`VideoFrame`],
//! which the compositor uploads only once (it knows a picture by its pixel buffer).

use std::collections::HashMap;
use std::fmt::Write;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use filmcraft_frame::VideoFrame;
use filmcraft_geom::Affine;
use filmcraft_project::graphic::{LayerSpec, is_layer};
use filmcraft_project::graphic_design::RollMode;
use filmcraft_project::{EffectInstance, ItemId, ItemKind, Project, Sequence, TrackItem};
use filmcraft_text::raster::Xform;
use filmcraft_time::Tick;

use crate::Image;
use crate::graphic_clip::{composite_raster, item_layer_specs, layer_matrix, raster_key, raster_layer, raster_layer_cached, tight, xform};


static KEEP_BYTES: AtomicUsize = AtomicUsize::new(384 << 20);

/// Bytes of finished pictures kept for the frames to come.
pub(crate) fn keep_bytes() -> usize {
    KEEP_BYTES.load(Ordering::Relaxed)
}

/// Change how many bytes of finished pictures are kept, to suit the computer's memory. Half as
/// much again is kept for the separate layers of graphics.
pub fn set_keep_bytes(bytes: usize) {
    KEEP_BYTES.store(bytes, Ordering::Relaxed);
}

/// A picture and its place in the output (`x`, `y`); None when nothing shows.
pub type Placed = Option<(Arc<VideoFrame>, i32, i32)>;

#[derive(Default)]
struct Pictures {
    clock: u64,
    kept: HashMap<u64, (u64, Placed)>,
}

fn bytes(p: &Placed) -> usize {
    p.as_ref().map_or(0, |(f, ..)| f.width as usize * f.height as usize * 16)
}

impl Pictures {
    fn get(&mut self, key: u64) -> Option<Placed> {
        self.clock += 1;
        let now = self.clock;
        self.kept.get_mut(&key).map(|e| {
            e.0 = now;
            e.1.clone()
        })
    }

    /// Keep `new`, or hand back the one another thread finished first, so that every user of one
    /// picture holds the same pixels.
    fn keep(&mut self, key: u64, new: Placed, budget: usize) -> Placed {
        if let Some(first) = self.get(key) {
            return first;
        }
        self.kept.insert(key, (self.clock, new.clone()));
        let mut held: usize = self.kept.values().map(|(_, p)| bytes(p)).sum();
        while held > budget || self.kept.len() > 256 {
            let Some(oldest) = self.kept.iter().filter(|(k, _)| **k != key).min_by_key(|(_, v)| v.0).map(|(k, _)| *k) else { break };
            held -= self.kept.remove(&oldest).map_or(0, |(_, p)| bytes(&p));
        }
        new
    }
}

/// The picture stored under `key`, or the one `draw` makes. Two threads may both draw it: waiting
/// for each other could deadlock, since a frame's nested work can pick up another frame.
fn kept(key: u64, draw: impl FnOnce() -> Placed) -> Placed {
    static PICTURES: OnceLock<Mutex<Pictures>> = OnceLock::new();
    let pictures = || PICTURES.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    if let Some(known) = pictures().get(key) {
        return known;
    }
    let new = draw();
    pictures().keep(key, new, keep_bytes())
}

fn frame(img: Image) -> Arc<VideoFrame> {
    Arc::new(VideoFrame::rgba_f32(img.w as u32, img.h as u32, img.px))
}

/// Hashes what `{:?}` prints, without building the text.
struct Print<'a>(&'a mut DefaultHasher);

impl Write for Print<'_> {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.0.write(s.as_bytes());
        Ok(())
    }
}

fn hash_debug(h: &mut DefaultHasher, v: &impl std::fmt::Debug) {
    let _ = write!(Print(h), "{v:?}");
    h.write_u8(0xff);
}

fn hash_affine(h: &mut DefaultHasher, m: &Affine) {
    [m.a, m.b, m.c, m.d, m.e, m.f].iter().for_each(|v| v.to_bits().hash(h));
}

/// A graphic clip's layers at media time `mt`, as pictures that cover only what they cover, to be
/// drawn over each other in order; `m` maps graphic canvas pixels to the `w`×`h` output. One
/// picture unless `split`: then layers that are animated get their own, so that the still ones
/// beside them stay as they are.
pub fn graphic(item: &TrackItem, mt: Tick, canvas: (u32, u32), m: &Affine, size: (usize, usize), split: bool) -> Vec<(Arc<VideoFrame>, i32, i32)> {
    let mut groups: Vec<(bool, Vec<(LayerSpec, Xform)>)> = Vec::new();
    for (index, spec) in item_layer_specs(item, mt, canvas) {
        let lm = xform(&m.then_apply(&layer_matrix(&spec)));
        let moves = split && item.effects.get(index).is_none_or(|e| e.params.values().any(|p| p.is_animated()));
        match groups.last_mut() {
            Some((false, still)) if !moves => still.push((spec, lm)),
            _ => groups.push((moves, vec![(spec, lm)])),
        }
    }
    groups.into_iter().filter_map(|(_, layers)| together(&layers, size)).collect()
}

/// `layers` over each other as one picture.
fn together(layers: &[(LayerSpec, Xform)], (w, h): (usize, usize)) -> Placed {
    let mut hs = DefaultHasher::new();
    ("graphic", w, h).hash(&mut hs);
    layers.iter().for_each(|(spec, lm)| raster_key(spec, lm, w, h).hash(&mut hs));
    kept(hs.finish(), || {
        if let [(spec, lm)] = layers {
            // one layer is the picture: no second copy of it
            return raster_layer(spec, lm, w, h).map(|r| (frame(r.img), r.x, r.y));
        }
        let rasters: Vec<_> = layers.iter().filter_map(|(spec, lm)| raster_layer_cached(spec, lm, w, h)).collect();
        tight(&rasters, w, h).map(|(img, x, y)| (frame(img), x, y))
    })
}

/// Effects outside [`crate::gpufx::GPU_EFFECTS`] whose picture depends on nothing but the layer
/// and their own settings: not on the time, the clip, other tracks or other frames.
const TIMELESS: &[&str] = &[
    "fill",
    "drop_shadow",
    "bevel_alpha",
    "four_color_gradient",
    "ramp",
    "circle",
    "grid",
    "emboss",
    "find_edges",
    "median",
    "mosaic",
    "mosaic_legacy",
    "replicate",
    "corner_pin",
    "spherize",
    "rounded_crop",
    "edge_glow",
    "wonder_glow",
    "alpha_glow",
    "color_emboss",
    "roughen_edges",
    "long_shadow",
    "stroke",
    "gradient",
    "ellipse",
    "checkerboard",
];

/// Whether the effects in `chain` give the same picture at every time (same layer below them).
fn timeless(chain: &[&EffectInstance]) -> bool {
    chain.iter().all(|e| {
        let known = TIMELESS.contains(&e.effect.as_str())
            || crate::gpufx::GPU_EFFECTS.contains(&e.effect.as_str()) && !matches!(e.effect.as_str(), "noise" | "noise_legacy" | "transform");
        known && e.masks.is_empty() && e.params.values().all(|p| p.keyframes.is_empty())
    })
}

/// The enabled standard effects of `item`, in order.
pub(crate) fn standard_effects(item: &TrackItem) -> Vec<&EffectInstance> {
    item.effects.iter().filter(|e| e.enabled && e.def().is_some_and(|d| !d.intrinsic) && !is_layer(e)).collect()
}

/// A graphic clip on its own `gw`×`gh` canvas, `want` canvas pixels per source pixel, with the
/// effects of `chain` and its opacity masks baked in. None when one of them changes with time, or shows the clip's name
/// and the like.
pub fn graphic_canvas(
    item: &TrackItem,
    mt: Tick,
    canvas: (u32, u32),
    want: f32,
    (gw, gh): (usize, usize),
    chain: &[&EffectInstance],
    cx: &crate::effects::FxCtx,
) -> Option<Arc<VideoFrame>> {
    if !timeless(chain) {
        return None;
    }
    let m = Affine::scale(want as f64, want as f64);
    let mut hs = DefaultHasher::new();
    ("canvas", gw, gh, cx.px_scale.to_bits()).hash(&mut hs);
    hash_debug(&mut hs, &cx.working);
    for (_, spec) in item_layer_specs(item, mt, canvas) {
        raster_key(&spec, &xform(&m.then_apply(&layer_matrix(&spec))), gw, gh).hash(&mut hs);
    }
    chain.iter().for_each(|e| hash_debug(&mut hs, e));
    hash_masks(&mut hs, item, mt, cx.mask_scale);
    kept(hs.finish(), || {
        let mut img = Image::new(gw, gh);
        for (_, spec) in item_layer_specs(item, mt, canvas) {
            if let Some(r) = raster_layer_cached(&spec, &xform(&m.then_apply(&layer_matrix(&spec))), gw, gh) {
                composite_raster(&mut img, &r, 0, 0);
            }
        }
        for e in chain {
            crate::mask::apply_effect(&mut img, e, cx);
        }
        crate::mask::apply_opacity_masks(&mut img, item, mt, cx.mask_scale);
        Some((frame(img), 0, 0))
    })
    .map(|(f, ..)| f)
}

/// The opacity masks of `item` as [`crate::mask::apply_opacity_masks`] uses them.
fn hash_masks(hs: &mut DefaultHasher, item: &TrackItem, mt: Tick, scale: f32) {
    if let Some(op) = item.effect("opacity").filter(|e| e.enabled && !e.masks.is_empty()) {
        hash_debug(hs, &crate::mask::prepare(&op.masks, mt, scale));
    }
}

/// The picture of `nested`, the sequence `item` shows, at `want` output pixels per pixel of it,
/// with the item's opacity masks baked in. It is kept while the sequence shows still graphics
/// only; anything else in it is drawn anew each time.
pub(crate) fn nested(project: &Project, item: &TrackItem, nested: &Sequence, t: Tick, want: f32, draw: impl FnOnce() -> Option<Image>) -> Option<Arc<VideoFrame>> {
    let mt = item.effect_time_at(t);
    let mut hs = DefaultHasher::new();
    ("nested", want.to_bits()).hash(&mut hs);
    hash_masks(&mut hs, item, mt, want);
    let masked = || {
        let mut img = draw()?;
        let scale = img.w as f32 / nested.settings.width.max(1) as f32;
        crate::mask::apply_opacity_masks(&mut img, item, mt, scale);
        Some((frame(img), 0, 0))
    };
    let still = hash_look(project, nested, item.source_time_at(t), &mut hs).is_some();
    if still { kept(hs.finish(), masked) } else { masked() }.map(|(f, ..)| f)
}

/// Hash everything the picture of `seq` at `t` depends on; None when it holds more than graphics
/// with timeless effects.
fn hash_look(project: &Project, seq: &Sequence, t: Tick, hs: &mut DefaultHasher) -> Option<()> {
    if !seq.caption_tracks.is_empty() || !seq.settings.color.is_plain() {
        return None;
    }
    filmcraft_text::fonts::generation().hash(hs);
    hash_debug(hs, &seq.settings);
    for track in seq.video_tracks.iter().filter(|t| t.enabled) {
        if track.transitions.iter().any(|x| x.range().contains(t)) {
            return None;
        }
        let Some(item) = track.item_at(t).filter(|i| i.enabled && !i.is_controller()) else { continue };
        let is_graphic = |id: ItemId| project.item(id).is_some_and(|p| matches!(p.kind, ItemKind::Graphic { .. }));
        let rolls = item.graphic.as_deref().is_some_and(|m| m.roll.mode != RollMode::Off);
        let chain = standard_effects(item);
        if !is_graphic(item.item) || rolls || item.has_opacity_masks() || !timeless(&chain) {
            return None;
        }
        let size = crate::source_size(project, item.item)?;
        let mt = item.effect_time_at(t);
        size.hash(hs);
        hash_affine(hs, &crate::motion_matrix(seq, item, size, crate::source_par(project, item.item), mt));
        hash_debug(hs, &crate::opacity_blend(item, mt));
        for (_, spec) in item_layer_specs(item, mt, size) {
            hash_debug(hs, &spec);
        }
        chain.iter().for_each(|e| hash_debug(hs, e));
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(side: u32) -> Placed {
        Some((Arc::new(VideoFrame::transparent_f32(side, side)), 0, 0))
    }

    fn same(a: &Placed, b: &Placed) -> bool {
        matches!((a, b), (Some((a, ..)), Some((b, ..))) if Arc::ptr_eq(a, b))
    }

    #[test]
    fn everyone_gets_the_picture_that_was_finished_first() {
        let mut p = Pictures::default();
        let first = p.keep(1, picture(4), 1 << 20);
        let late = p.keep(1, picture(4), 1 << 20);
        assert!(same(&first, &late));
        assert!(same(&first, &p.get(1).unwrap()));
        assert!(p.get(2).is_none());
    }

    #[test]
    fn the_pictures_used_longest_ago_go_first() {
        let mut p = Pictures::default();
        let budget = 3 * bytes(&picture(8));
        for k in 0..3 {
            p.keep(k, picture(8), budget);
        }
        p.get(0);
        p.keep(3, picture(8), budget);
        assert!(p.get(1).is_none());
        assert!(p.get(0).is_some() && p.get(2).is_some() && p.get(3).is_some());
        // one picture larger than the budget is still kept while it is in use
        p.keep(9, picture(64), budget);
        assert!(p.get(9).is_some() && p.kept.len() == 1);
    }
}
