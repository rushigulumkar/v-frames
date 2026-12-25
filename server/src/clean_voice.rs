//! Keeping only the voice in a recording, with DeepFilterNet3 on this computer.
//!
//! The model (Schröter and others, MIT or Apache-2.0) looks at the sound in 10 ms steps. It first
//! lowers 32 bands where there is no voice, then rebuilds the lowest 4.8 kHz from five steps each.

use std::f32::consts::PI;
use std::sync::Arc;

use realfft::num_complex::Complex32;
use realfft::{ComplexToReal, RealFftPlanner, RealToComplex};
use rten_tensor::prelude::*;
use rten_tensor::{NdTensor, Tensor};

use crate::error::{AppError, Result};
use crate::models::{self, Runner};

pub const RATE: u32 = 48_000;
const WINDOW: usize = 960;
const STEP: usize = 480;
const BINS: usize = WINDOW / 2 + 1;
const BANDS: usize = 32;
/// The bins that are rebuilt.
const REBUILT: usize = 96;
const TAPS: usize = 5;
/// How many steps the model looks ahead, in what it hears and in what it rebuilds.
const AHEAD: usize = 2;
/// How slowly it gets used to a new level.
const CALM: f32 = 0.99;
/// Long recordings are done in parts, each with a run-up so that the model has settled, and a
/// little more at the end for what it hears ahead.
const PART: i64 = 30 * RATE as i64;
const RUN_UP: i64 = 10 * RATE as i64;
const AFTER: i64 = RATE as i64 / 10;

pub struct Cleaner {
    listen: Runner,
    bands: Runner,
    rebuild: Runner,
    widths: [usize; BANDS],
    window: Vec<f32>,
    forward: Arc<dyn RealToComplex<f32>>,
    back: Arc<dyn ComplexToReal<f32>>,
}

/// How many bins each band takes: narrow for low sounds and wide for high ones, as the ear hears.
fn widths() -> [usize; BANDS] {
    const FEWEST: i64 = 2;
    let hearing = |hz: f64| 9.265 * (hz / (24.7 * 9.265)).ln_1p();
    let hertz = |n: f64| 24.7 * 9.265 * ((n / 9.265).exp() - 1.0);
    let step = hearing(f64::from(RATE) / 2.0) / BANDS as f64;
    let (mut found, mut last, mut over) = ([0; BANDS], 0i64, 0i64);
    for (i, width) in found.iter_mut().enumerate() {
        let edge = (hertz((i + 1) as f64 * step) / (f64::from(RATE) / WINDOW as f64)).round() as i64;
        let bins = edge - last - over;
        over = (FEWEST - bins).max(0);
        *width = bins.max(FEWEST) as usize;
        last = edge;
    }
    let others: usize = found[..BANDS - 1].iter().sum();
    found[BANDS - 1] = BINS - others;
    found
}

type Step = Vec<Complex32>;

impl Cleaner {
    pub fn open(packed: &[u8]) -> Result<Self> {
        let files = models::unpack(packed)?;
        let part = |name: &str| {
            let data = files.iter().find(|(n, _)| n == name).ok_or_else(|| AppError::internal("This model file is damaged"))?;
            Runner::open(data.1.clone())
        };
        let mut planner = RealFftPlanner::new();
        Ok(Self {
            listen: part("enc.onnx")?,
            bands: part("erb_dec.onnx")?,
            rebuild: part("df_dec.onnx")?,
            widths: widths(),
            window: (0..WINDOW).map(|i| (PI / 2.0 * (PI * (i as f32 + 0.5) / WINDOW as f32).sin().powi(2)).sin()).collect(),
            forward: planner.plan_fft_forward(WINDOW),
            back: planner.plan_fft_inverse(WINDOW),
        })
    }

    /// A whole recording, part by part: `read(from, samples)` gives it and `write` gets it back
    /// clean. `strength` from 0 to 1 is how much of the noise goes.
    pub fn clean_all(&self, total: i64, strength: f32, mut read: impl FnMut(i64, usize) -> Result<Vec<f32>>, mut write: impl FnMut(&[f32]) -> Result<()>) -> Result<()> {
        let mut at = 0;
        while at < total {
            let (from, to) = ((at - RUN_UP).max(0), (at + PART).min(total));
            let sound = read(from, ((to + AFTER).min(total) - from) as usize)?;
            let clean = self.clean(&sound, strength)?;
            write(&clean[(at - from) as usize..(to - from) as usize])?;
            at = to;
        }
        Ok(())
    }

    pub fn clean(&self, sound: &[f32], strength: f32) -> Result<Vec<f32>> {
        // half a window of nothing in front, so every sample is inside two windows
        let steps = sound.len().div_ceil(STEP) + 1;
        let mut padded = vec![0.0; STEP];
        padded.extend_from_slice(sound);
        padded.resize((steps + 1) * STEP, 0.0);
        let heard = self.spectrum(&padded)?;
        let mut out = vec![0.0; padded.len()];
        let (mut buffer, mut scratch) = (vec![0.0; WINDOW], self.back.make_scratch_vec());
        for (i, (mut step, was)) in self.enhance(&heard)?.into_iter().zip(&heard).enumerate() {
            for (c, was) in step.iter_mut().zip(was) {
                *c = *c * strength + was * (1.0 - strength);
            }
            step[0].im = 0.0;
            step[BINS - 1].im = 0.0;
            self.back.process_with_scratch(&mut step, &mut buffer, &mut scratch).map_err(AppError::internal)?;
            for ((o, b), w) in out[i * STEP..].iter_mut().zip(&buffer).zip(&self.window) {
                *o += b * w;
            }
        }
        Ok(out[STEP..STEP + sound.len()].to_vec())
    }

    fn spectrum(&self, sound: &[f32]) -> Result<Vec<Step>> {
        let mut scratch = self.forward.make_scratch_vec();
        (0..sound.len() / STEP - 1)
            .map(|i| {
                let mut part: Vec<f32> = sound[i * STEP..i * STEP + WINDOW].iter().zip(&self.window).map(|(s, w)| s * w).collect();
                let mut step = self.forward.make_output_vec();
                self.forward.process_with_scratch(&mut part, &mut step, &mut scratch).map_err(AppError::internal)?;
                step.iter_mut().for_each(|c| *c /= WINDOW as f32);
                Ok(step)
            })
            .collect()
    }

    fn enhance(&self, heard: &[Step]) -> Result<Vec<Step>> {
        let steps = heard.len();
        let (loud, shape) = self.features(heard);
        // what comes in a moment is heard now
        let ahead = |from: Vec<f32>, width: usize| -> Vec<f32> {
            let mut out: Vec<f32> = from.into_iter().skip(AHEAD * width).collect();
            out.resize(steps * width, 0.0);
            out
        };
        let loud: Tensor<f32> = NdTensor::from_data([1, 1, steps, BANDS], ahead(loud, BANDS)).into_dyn();
        let (real, imaginary): (Vec<f32>, Vec<f32>) = shape.into_iter().map(|c| (c.re, c.im)).unzip();
        let shape: Tensor<f32> = NdTensor::from_data([1, 2, steps, REBUILT], [ahead(real, REBUILT), ahead(imaginary, REBUILT)].concat()).into_dyn();
        let inner = ["e0", "e1", "e2", "e3", "emb", "c0"];
        let found = self.listen.run(&[("feat_erb", &loud), ("feat_spec", &shape)], &inner, None)?;
        let of = |name: &'static str| (name, &found[inner.iter().position(|n| *n == name).unwrap_or(0)]);
        let gains = self.bands.run(&[of("emb"), of("e3"), of("e2"), of("e1"), of("e0")], &["m"], None)?.swap_remove(0).to_vec();
        let taps = self.rebuild.run(&[of("emb"), of("c0")], &["coefs"], None)?.swap_remove(0).to_vec();
        if gains.len() != steps * BANDS || taps.len() != steps * REBUILT * TAPS * 2 {
            return Err(AppError::internal("The voice model gave an answer of the wrong size"));
        }
        Ok((0..steps)
            .map(|t| {
                let mut step = heard[t].clone();
                let mut bin = 0;
                for (width, gain) in self.widths.iter().zip(&gains[t * BANDS..]) {
                    step[bin..bin + width].iter_mut().for_each(|c| *c *= gain);
                    bin += width;
                }
                for (bin, c) in step[..REBUILT].iter_mut().enumerate() {
                    let taps = &taps[(t * REBUILT + bin) * TAPS * 2..][..TAPS * 2];
                    *c = (0..TAPS)
                        .filter_map(|k| Some(heard.get((t + k).checked_sub(TAPS - 1 - AHEAD)?)?[bin] * Complex32::new(taps[k * 2], taps[k * 2 + 1])))
                        .sum();
                }
                step
            })
            .collect())
    }

    /// What the model hears: how loud each band is, and the low bins, both against their own usual level.
    fn features(&self, heard: &[Step]) -> (Vec<f32>, Vec<Complex32>) {
        let line = |from: f32, to: f32, n: usize| (0..n).map(|i| from + (to - from) * i as f32 / (n - 1) as f32).collect::<Vec<f32>>();
        let (mut usual, mut size) = (line(-60.0, -90.0, BANDS), line(0.001, 0.0001, REBUILT));
        let (mut loud, mut shape) = (Vec::with_capacity(heard.len() * BANDS), Vec::with_capacity(heard.len() * REBUILT));
        for step in heard {
            let mut bin = 0;
            for (width, usual) in self.widths.iter().zip(&mut usual) {
                let power = step[bin..bin + width].iter().map(|c| c.norm_sqr()).sum::<f32>() / *width as f32;
                let level = 10.0 * (power + 1e-10).log10();
                *usual = level * (1.0 - CALM) + *usual * CALM;
                loud.push((level - *usual) / 40.0);
                bin += width;
            }
            for (c, size) in step[..REBUILT].iter().zip(&mut size) {
                *size = c.norm() * (1.0 - CALM) + *size * CALM;
                shape.push(c / size.sqrt());
            }
        }
        (loud, shape)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bands_take_every_bin_once() {
        let widths = widths();
        assert_eq!(widths.iter().sum::<usize>(), BINS);
        assert!(widths.iter().all(|w| *w >= 2) && widths[31] > widths[10]);
    }
}
