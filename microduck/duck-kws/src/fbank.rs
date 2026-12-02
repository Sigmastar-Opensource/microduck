//! Online fbank matching the model's normalized-PCM calibration contract.
use rustfft::{Fft, FftPlanner, num_complex::Complex32};
use std::sync::Arc;

pub(crate) struct Fbank {
    fft: Arc<dyn Fft<f32>>,
    scratch: Vec<Complex32>,
    spectrum: Vec<Complex32>,
    window: [f32; 400],
    weights: Vec<[f32; 257]>,
    raw: [f32; 400],
    write: usize,
    count: usize,
    until_frame: usize,
    first: bool,
}
impl Fbank {
    pub fn new() -> Self {
        let fft = FftPlanner::new().plan_fft_forward(512);
        let window = std::array::from_fn(|i| {
            (0.5 - 0.5 * (2.0 * std::f64::consts::PI * i as f64 / 399.0).cos()).powf(0.85) as f32
        });
        let mel = |hz: f64| 1127.0 * (hz / 700.0).ln_1p();
        let low = mel(20.0);
        let step = (mel(7600.0) - low) / 81.0;
        let weights = (0..80)
            .map(|bin| {
                let left = low + bin as f64 * step;
                let center = left + step;
                let right = center + step;
                std::array::from_fn(|k| {
                    let p = mel(k as f64 * 16000.0 / 512.0);
                    if p > left && p < right {
                        (if p <= center {
                            (p - left) / (center - left)
                        } else {
                            (right - p) / (right - center)
                        }) as f32
                    } else {
                        0.0
                    }
                })
            })
            .collect();
        Self {
            scratch: vec![Complex32::default(); fft.get_inplace_scratch_len()],
            fft,
            spectrum: vec![Complex32::default(); 512],
            window,
            weights,
            raw: [0.0; 400],
            write: 0,
            count: 0,
            until_frame: 280,
            first: true,
        }
    }
    pub fn reset(&mut self) {
        self.raw.fill(0.0);
        self.write = 0;
        self.count = 0;
        self.until_frame = 280;
        self.first = true;
    }
    pub fn accept(&mut self, sample: f32) -> Option<[f32; 80]> {
        self.raw[self.write] = sample;
        self.write = (self.write + 1) % 400;
        self.count = (self.count + 1).min(400);
        self.until_frame -= 1;
        if self.until_frame != 0 {
            return None;
        }
        let frame = self.compute();
        self.first = false;
        self.until_frame = 160;
        Some(frame)
    }
    fn compute(&mut self) -> [f32; 80] {
        let oldest = (self.write + 400 - self.count) % 400;
        let mut samples: [f32; 400] = std::array::from_fn(|i| {
            let offset = if self.first {
                if i < 120 { 119 - i } else { i - 120 }
            } else {
                i
            };
            self.raw[(oldest + offset) % 400]
        });
        let mean = (samples.iter().map(|s| *s as f64).sum::<f64>() / 400.0) as f32;
        for s in &mut samples {
            *s -= mean;
        }
        for i in (1..400).rev() {
            samples[i] -= 0.97 * samples[i - 1];
        }
        samples[0] -= 0.97 * samples[0];
        self.spectrum.fill(Complex32::default());
        for (i, s) in samples.iter().enumerate() {
            self.spectrum[i].re = s * self.window[i];
        }
        self.fft
            .process_with_scratch(&mut self.spectrum, &mut self.scratch);
        std::array::from_fn(|bin| {
            let mut energy = 0.0f32;
            for k in 0..257 {
                let p = self.spectrum[k];
                energy += self.weights[bin][k] * (p.re * p.re + p.im * p.im);
            }
            energy.max(f32::EPSILON).ln()
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matches_sgs_kws_cpp_reference() {
        // Golden output from sgs_kws/src/fbank.cpp (compiled at -O2); deterministic sawtooth
        // samples are exactly representable. Covers reflection, nonzero FFT and mel weights.
        let expected: Vec<f32> = include_str!("../tests/data/fbank-reference.txt")
            .lines()
            .map(|v| v.parse().unwrap())
            .collect();
        let mut f = Fbank::new();
        let mut actual = Vec::new();
        for i in 0..600 {
            let sample = ((i * 37) % 2001 - 1000) as f32 / 4096.0;
            if let Some(frame) = f.accept(sample) {
                actual.extend(frame);
            }
        }
        assert_eq!(actual.len(), expected.len());
        for (i, (a, b)) in actual.iter().zip(&expected).enumerate() {
            assert!((a - b).abs() < 2e-4, "fbank element {i}: {a} vs {b}");
        }
    }
    #[test]
    fn reflection_hop_and_reset() {
        let mut f = Fbank::new();
        for _ in 0..279 {
            assert!(f.accept(0.0).is_none());
        }
        let frame = f.accept(0.0).unwrap();
        assert!(frame.iter().all(|v| (*v - f32::EPSILON.ln()).abs() < 1e-5));
        for _ in 0..159 {
            assert!(f.accept(0.0).is_none());
        }
        assert!(f.accept(0.0).is_some());
        let collect = |f: &mut Fbank| {
            (0..16000)
                .filter_map(|i| f.accept(0.1 * (i as f32 * 0.17).sin()))
                .collect::<Vec<_>>()
        };
        f.reset();
        let a = collect(&mut f);
        f.reset();
        let b = collect(&mut f);
        assert_eq!(a.len(), 99);
        assert_eq!(a, b);
    }
}
