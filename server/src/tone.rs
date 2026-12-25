//! The tone of the sound in a few numbers, for an AI tool that can't listen.

use realfft::RealFftPlanner;
use serde_json::{Value, json};

const WINDOW: usize = 8192;
/// Name, from and to in Hz.
const BANDS: [(&str, f64, f64); 6] =
    [("rumble 20-80", 20.0, 80.0), ("low 80-200", 80.0, 200.0), ("warmth 200-500", 200.0, 500.0), ("middle 500-2000", 500.0, 2000.0), ("clarity 2000-6000", 2000.0, 6000.0), ("air 6000-12000", 6000.0, 12000.0)];

/// The mean power of each band in one short stretch.
pub fn bands(channels: &[&[f32]], rate: u32) -> [f64; BANDS.len()] {
    let mut power = [0f64; BANDS.len()];
    let fft = RealFftPlanner::<f32>::new().plan_fft_forward(WINDOW);
    let shape: Vec<f32> = (0..WINDOW).map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / WINDOW as f32).cos()).collect();
    let weight = shape.iter().map(|w| f64::from(*w).powi(2)).sum::<f64>() * WINDOW as f64;
    let mut out = fft.make_output_vec();
    let mut windows = 0usize;
    for channel in channels {
        for part in channel.windows(WINDOW).step_by(WINDOW / 2) {
            let mut shaped: Vec<f32> = part.iter().zip(&shape).map(|(x, w)| x * w).collect();
            if fft.process(&mut shaped, &mut out).is_err() {
                continue;
            }
            windows += 1;
            for (i, bin) in out.iter().enumerate() {
                let hz = i as f64 * f64::from(rate) / WINDOW as f64;
                if let Some(band) = BANDS.iter().position(|(_, from, to)| hz >= *from && hz < *to) {
                    power[band] += 2.0 * f64::from(bin.norm_sqr()) / weight;
                }
            }
        }
    }
    power.map(|p| p / windows.max(1) as f64)
}

/// The bands of the loud parts and of the pauses, from stretches of (level in dB, band powers).
pub fn summary(parts: &[(f64, [f64; BANDS.len()])]) -> Value {
    let mut levels: Vec<f64> = parts.iter().map(|p| p.0).filter(|l| *l > -90.0).collect();
    if levels.is_empty() {
        return Value::Null;
    }
    levels.sort_by(f64::total_cmp);
    let at = |share: f64| levels[((levels.len() - 1) as f64 * share).round() as usize];
    let (loud, quiet) = (at(0.9), at(0.1));
    let of = |fits: &dyn Fn(f64) -> bool| {
        let chosen: Vec<_> = parts.iter().filter(|p| p.0 > -90.0 && fits(p.0)).collect();
        let shown = BANDS.iter().enumerate().map(|(i, band)| {
            let power = chosen.iter().map(|p| p.1[i]).sum::<f64>() / chosen.len().max(1) as f64;
            (band.0.to_string(), json!((power.max(1e-12).log10() * 100.0).round() / 10.0))
        });
        Value::Object(shown.collect())
    };
    // without pauses there is nothing to compare
    let pauses = if quiet < loud - 6.0 { of(&|l| l <= quiet + 3.0) } else { Value::Null };
    json!({"unit": "dB in each band of Hz", "loudParts": of(&|l| l >= loud - 8.0), "pauses": pauses})
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(hz: f64, level: f64) -> Vec<f32> {
        (0..24_000).map(|i| (level * (std::f64::consts::TAU * hz * f64::from(i) / 48_000.0).sin()) as f32).collect()
    }

    #[test]
    fn a_tone_is_loud_in_its_own_band_only() {
        let sound = tone(1000.0, 0.1);
        let found = bands(&[&sound], 48_000).map(|p| 10.0 * p.max(1e-12).log10());
        assert!((found[3] + 23.0).abs() < 0.3, "a sine of 0.1 has -23 dB, got {found:?}");
        assert!(found.iter().enumerate().all(|(i, l)| i == 3 || *l < -60.0), "{found:?}");
    }

    #[test]
    fn hum_shows_in_the_pauses() {
        let (hum, voice) = (tone(50.0, 0.01), tone(1000.0, 0.2));
        let speech: Vec<f32> = hum.iter().zip(&voice).map(|(a, b)| a + b).collect();
        let part = |x: &[f32], level| (level, bands(&[x], 48_000));
        let shown = summary(&[part(&speech, -17.0), part(&speech, -17.0), part(&speech, -17.0), part(&hum, -43.0), part(&hum, -43.0)]);
        let pauses = &shown["pauses"];
        assert!(pauses["rumble 20-80"].as_f64().unwrap() > pauses["middle 500-2000"].as_f64().unwrap() + 20.0, "{shown}");
        assert!(shown["loudParts"]["middle 500-2000"].as_f64().unwrap() > -18.0, "{shown}");
        assert_eq!(summary(&[]), Value::Null);
    }
}
