//! Bounded utterance buffering and envelope-based musical responses, all at 16 kHz.
use std::collections::VecDeque;

pub struct Utterance {
    samples: Vec<f32>,
    quiet: usize,
    silence: usize,
    maximum: usize,
    threshold: f32,
}
impl Utterance {
    pub fn new(c: &crate::config::Config) -> Self {
        Self {
            samples: vec![],
            quiet: 0,
            silence: c.echo_silence_ms as usize * 16,
            maximum: c.echo_max_ms as usize * 16,
            threshold: c.voice_rms,
        }
    }
    pub fn clear(&mut self) {
        self.samples.clear();
        self.quiet = 0;
    }
    pub fn accept(&mut self, mono: &[f32]) -> Option<Vec<f32>> {
        let rms = rms(mono);
        if rms < self.threshold && self.samples.is_empty() {
            return None;
        }
        self.samples.extend_from_slice(mono);
        if rms < self.threshold {
            self.quiet += mono.len();
        } else {
            self.quiet = 0;
        }
        if self.quiet >= self.silence || self.samples.len() >= self.maximum {
            let end = self
                .samples
                .len()
                .saturating_sub(self.quiet.saturating_sub(1600));
            let mut result = std::mem::take(&mut self.samples);
            result.truncate(end.min(self.maximum));
            self.quiet = 0;
            if result.len() >= 3200 {
                return Some(result);
            }
        }
        None
    }
}
pub fn rms(mono: &[f32]) -> f32 {
    if mono.is_empty() {
        return 0.;
    }
    let mean = mono.iter().sum::<f32>() / mono.len() as f32;
    (mono.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / mono.len() as f32).sqrt()
}
#[derive(Default)]
pub struct Music {
    levels: VecDeque<f32>,
    partial: Vec<f32>,
}
impl Music {
    pub fn accept(&mut self, mono: &[f32]) {
        for &s in mono {
            self.partial.push(s);
            if self.partial.len() == 320 {
                self.levels.push_back(rms(&self.partial));
                self.partial.clear();
                if self.levels.len() > 400 {
                    self.levels.pop_front();
                }
            }
        }
    }
    pub fn reaction(&self) -> &'static str {
        if self.levels.len() < 150 {
            return "inquire";
        }
        let levels: Vec<_> = self.levels.iter().copied().collect();
        let mean = levels.iter().sum::<f32>() / levels.len() as f32;
        if mean < 0.001 {
            return "inquire";
        }
        let centered: Vec<_> = levels.iter().map(|v| v - mean).collect();
        let variance = centered.iter().map(|v| v * v).sum::<f32>();
        if variance < 1e-8 {
            return "inquire";
        }
        // 40..200 BPM. Penalise weak envelope repetition instead of labelling noise music.
        let (mut score, mut lag_best) = (0., 0);
        for lag in 15..=75 {
            let left = &centered[lag..];
            let right = &centered[..centered.len() - lag];
            let scale = (left.iter().map(|v| v * v).sum::<f32>()
                * right.iter().map(|v| v * v).sum::<f32>())
            .sqrt();
            if scale > 0. {
                let correlation = left.iter().zip(right).map(|(a, b)| a * b).sum::<f32>() / scale;
                if correlation > score {
                    score = correlation;
                    lag_best = lag;
                }
            }
        }
        if score < 0.55 {
            "inquire"
        } else if lag_best <= 27 && mean >= 0.015 {
            "chirp"
        } else if lag_best >= 43 || mean < 0.008 {
            "coo"
        } else {
            "greet"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn echo_is_bounded_and_finishes_after_silence() {
        let c = crate::config::Config::default();
        let mut u = Utterance::new(&c);
        assert!(u.accept(&vec![0.; 16000]).is_none());
        let voice: Vec<_> = (0..6400)
            .map(|i| if i % 2 == 0 { 0.1 } else { -0.1 })
            .collect();
        assert!(u.accept(&voice).is_none());
        let clip = u.accept(&vec![0.; 12800]).unwrap();
        assert_eq!(clip.len(), 8000);
        assert!(u.accept(&vec![0.; 12800]).is_none());
    }
    #[test]
    fn silence_and_short_music_have_no_confident_reaction() {
        let mut m = Music::default();
        m.accept(&vec![0.; 160000]);
        assert_eq!(m.reaction(), "inquire");
        assert_eq!(m.levels.len(), 400);
    }
}
