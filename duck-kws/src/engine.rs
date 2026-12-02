use crate::{fbank::Fbank, keywords::Keywords};
use anyhow::{Result, ensure};
use sgs_mi::{ElementType, Layout, Model, TensorDesc};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};

const STATE_SIZE: usize = 79744;
#[derive(Debug, Clone)]
pub struct KwsConfig {
    pub model_dir: PathBuf,
    pub tokens: PathBuf,
    pub keywords: PathBuf,
    pub token_threshold: f32,
}
impl KwsConfig {
    pub fn new(model_dir: impl AsRef<Path>) -> Self {
        let model_dir = model_dir.as_ref().to_owned();
        Self {
            tokens: model_dir.join("tokens.txt"),
            keywords: model_dir.join("keywords.txt"),
            model_dir,
            token_threshold: 0.25,
        }
    }
}
/// Time is the end of a 4x-subsampled encoder frame, not an acoustic onset estimate.
#[derive(Debug, Clone, serde::Serialize, PartialEq)]
pub struct KeywordEvent {
    pub keyword: String,
    pub generation: u64,
    pub sample_offset: u64,
    pub seconds: f64,
    /// Posterior of the final accepted token, not a calibrated whole-keyword confidence.
    pub final_token_posterior: f64,
}

trait Backend {
    fn encoder(
        &mut self,
        x: &[f32],
        states: &mut [f32],
        processed: i16,
        out: &mut [f32],
    ) -> Result<()>;
    fn decoder(&mut self, context: &[i16; 2], out: &mut [f32]) -> Result<()>;
    fn joiner(&mut self, enc: &[f32], dec: &[f32], out: &mut [f32; 197]) -> Result<()>;
}
struct IpuBackend {
    encoder: Model,
    decoder: Model,
    joiner: Model,
}
fn validate(descs: &[TensorDesc], specs: &[(&str, &[usize], ElementType)]) -> Result<()> {
    ensure!(
        descs.len() == specs.len(),
        "unexpected tensor count: {} (expected {})",
        descs.len(),
        specs.len()
    );
    for (name, shape, ty) in specs {
        let d = descs
            .iter()
            .find(|d| d.name == *name)
            .ok_or_else(|| anyhow::anyhow!("missing model tensor {name}"))?;
        ensure!(
            d.shape == *shape && d.element_type == *ty && d.layout == Layout::Nhwc,
            "unexpected tensor {name}: {d:?}"
        );
    }
    Ok(())
}
impl IpuBackend {
    fn open(c: &KwsConfig) -> Result<Self> {
        // Every Model owns its own Init/CreateDevice/CreateCHN lifetime. No shared Runtime.
        let encoder = Model::open(c.model_dir.join("kws_zipformer_encoder.img"))?;
        let decoder = Model::open(c.model_dir.join("kws_zipformer_decoder.img"))?;
        let joiner = Model::open(c.model_dir.join("kws_zipformer_joiner.img"))?;
        use ElementType::{F32, I16};
        validate(
            encoder.inputs(),
            &[
                ("x", &[1, 45, 80], F32),
                ("states", &[1, 79744], F32),
                ("processed_lens", &[1], I16),
            ],
        )?;
        validate(
            encoder.outputs(),
            &[
                ("encoder_out", &[1, 8, 320], F32),
                ("new_states", &[1, 79744], F32),
            ],
        )?;
        validate(decoder.inputs(), &[("y", &[1, 2], I16)])?;
        validate(decoder.outputs(), &[("decoder_out", &[1, 320], F32)])?;
        validate(
            joiner.inputs(),
            &[
                ("encoder_out", &[1, 320], F32),
                ("decoder_out", &[1, 320], F32),
            ],
        )?;
        validate(joiner.outputs(), &[("logit", &[1, 197], F32)])?;
        Ok(Self {
            encoder,
            decoder,
            joiner,
        })
    }
}
impl Backend for IpuBackend {
    fn encoder(
        &mut self,
        x: &[f32],
        states: &mut [f32],
        processed: i16,
        out: &mut [f32],
    ) -> Result<()> {
        self.encoder.write_named("x", x)?;
        self.encoder.write_named("states", states)?;
        self.encoder.write_named("processed_lens", &[processed])?;
        let output = self.encoder.run()?;
        output.named("encoder_out")?.copy_to(out)?;
        output.named("new_states")?.copy_to(states)?;
        output.finish()?;
        Ok(())
    }
    fn decoder(&mut self, context: &[i16; 2], out: &mut [f32]) -> Result<()> {
        self.decoder.write_named("y", context)?;
        let output = self.decoder.run()?;
        output.named("decoder_out")?.copy_to(out)?;
        output.finish()?;
        Ok(())
    }
    fn joiner(&mut self, enc: &[f32], dec: &[f32], out: &mut [f32; 197]) -> Result<()> {
        self.joiner.write_named("encoder_out", enc)?;
        self.joiner.write_named("decoder_out", dec)?;
        let output = self.joiner.run()?;
        output.named("logit")?.copy_to(out)?;
        output.finish()?;
        Ok(())
    }
}

pub struct KwsEngine {
    stream: Stream<IpuBackend>,
}
impl KwsEngine {
    pub fn open(config: KwsConfig, voice: &crate::VoiceConfig) -> Result<Self> {
        ensure!(
            config.token_threshold.is_finite() && (0.0..=1.0).contains(&config.token_threshold),
            "token threshold must be in [0,1]"
        );
        let keywords = Keywords::load(&config.tokens, &config.keywords)?;
        keywords.validate_voice(voice)?;
        let backend = IpuBackend::open(&config)?;
        Ok(Self {
            stream: Stream::new(backend, keywords, config.token_threshold),
        })
    }
    pub fn accept(&mut self, mono16k: &[f32]) -> Result<Vec<KeywordEvent>> {
        self.stream.accept(mono16k)
    }
    /// Clears acoustic and recognition state; models stay loaded. Events from previous generations
    /// must be discarded by consumers when a capture discontinuity is detected.
    pub fn reset(&mut self) {
        self.stream.reset();
    }
    pub fn clear_keyword_history(&mut self) {
        self.stream.history.clear();
    }
    /// Recognised audio watermark, excluding encoder lookahead. Allows the consumer to drain
    /// in-window audio before expiring a command window.
    pub fn watermark_samples(&self) -> u64 {
        self.stream.chunks * 32 * 160
    }
    pub fn generation(&self) -> u64 {
        self.stream.generation
    }
    pub fn validate_keywords(config: &KwsConfig, voice: &crate::VoiceConfig) -> Result<()> {
        Keywords::load(&config.tokens, &config.keywords)?.validate_voice(voice)
    }
}

struct Stream<B> {
    backend: B,
    keywords: Keywords,
    threshold: f32,
    fbank: Fbank,
    features: Vec<f32>,
    feature_count: usize,
    states: Vec<f32>,
    encoder_out: Vec<f32>,
    decoder_out: Vec<f32>,
    logits: [f32; 197],
    context: [i16; 2],
    dirty: bool,
    history: VecDeque<i16>,
    last_token_offset: Option<u64>,
    processed: i32,
    chunks: u64,
    generation: u64,
    failed: bool,
}
impl<B: Backend> Stream<B> {
    fn new(backend: B, keywords: Keywords, threshold: f32) -> Self {
        Self {
            backend,
            keywords,
            threshold,
            fbank: Fbank::new(),
            features: vec![0.0; 45 * 80],
            feature_count: 0,
            states: vec![0.0; STATE_SIZE],
            encoder_out: vec![0.0; 8 * 320],
            decoder_out: vec![0.0; 320],
            logits: [0.0; 197],
            context: [-1, 0],
            dirty: true,
            history: VecDeque::new(),
            last_token_offset: None,
            processed: 0,
            chunks: 0,
            generation: 0,
            failed: false,
        }
    }
    fn reset_recognition(&mut self) {
        self.states.fill(0.0);
        self.encoder_out.fill(0.0);
        self.decoder_out.fill(0.0);
        self.logits.fill(0.0);
        self.context = [-1, 0];
        self.dirty = true;
        self.processed = 0;
        self.history.clear();
        self.last_token_offset = None;
    }
    fn reset(&mut self) {
        self.fbank.reset();
        self.features.fill(0.0);
        self.feature_count = 0;
        self.reset_recognition();
        self.chunks = 0;
        self.generation = self.generation.wrapping_add(1);
        self.failed = false;
    }
    fn accept(&mut self, samples: &[f32]) -> Result<Vec<KeywordEvent>> {
        ensure!(!self.failed, "KWS stream failed; reset or reopen required");
        let result = self.accept_inner(samples);
        if result.is_err() {
            self.failed = true;
        }
        result
    }
    fn accept_inner(&mut self, samples: &[f32]) -> Result<Vec<KeywordEvent>> {
        ensure!(
            samples
                .iter()
                .all(|s| s.is_finite() && (-1.0..=1.0).contains(s)),
            "expected finite normalized PCM in [-1,1]"
        );
        let mut hits = Vec::new();
        for &s in samples {
            if let Some(frame) = self.fbank.accept(s) {
                self.features[self.feature_count * 80..(self.feature_count + 1) * 80]
                    .copy_from_slice(&frame);
                self.feature_count += 1;
                if self.feature_count == 45 {
                    self.step(&mut hits)?;
                    self.features.copy_within(32 * 80..45 * 80, 0);
                    self.feature_count = 13;
                }
            }
        }
        Ok(hits)
    }
    fn step(&mut self, hits: &mut Vec<KeywordEvent>) -> Result<()> {
        if self.processed >= 32000 {
            self.reset_recognition();
        }
        self.backend.encoder(
            &self.features,
            &mut self.states,
            self.processed as i16,
            &mut self.encoder_out,
        )?;
        finite(&self.states)?;
        finite(&self.encoder_out)?;
        self.processed += 32;
        for frame in 0..8 {
            if self.dirty {
                self.backend.decoder(&self.context, &mut self.decoder_out)?;
                finite(&self.decoder_out)?;
                self.dirty = false;
            }
            self.backend.joiner(
                &self.encoder_out[frame * 320..(frame + 1) * 320],
                &self.decoder_out,
                &mut self.logits,
            )?;
            finite(&self.logits)?;
            // Strict > keeps the first index for a tie, matching std::max_element.
            let mut best = 0;
            for i in 1..197 {
                if self.logits[i] > self.logits[best] {
                    best = i;
                }
            }
            if best == 0 || best == 2 {
                continue;
            }
            let denominator: f64 = self
                .logits
                .iter()
                .map(|v| ((*v as f64) - self.logits[best] as f64).exp())
                .sum();
            let posterior = 1.0 / denominator;
            self.context = [self.context[1], best as i16];
            self.dirty = true;
            if posterior < self.threshold as f64 {
                self.history.clear();
                continue;
            }
            let sample_offset = (self.chunks * 32 + (frame as u64 + 1) * 4) * 160;
            // Silence must not join the first syllable of an old phrase to a new one.
            if self
                .last_token_offset
                .is_some_and(|last| sample_offset.saturating_sub(last) > 16000)
            {
                self.history.clear();
            }
            self.last_token_offset = Some(sample_offset);
            self.history.push_back(best as i16);
            if self.history.len() > self.keywords.max_len {
                self.history.pop_front();
            }
            for keyword in &self.keywords.entries {
                if self.history.len() >= keyword.tokens.len()
                    && keyword.tokens.iter().rev().eq(self
                        .history
                        .iter()
                        .rev()
                        .take(keyword.tokens.len()))
                {
                    hits.push(KeywordEvent {
                        keyword: keyword.text.clone(),
                        generation: self.generation,
                        sample_offset,
                        seconds: sample_offset as f64 / 16000.0,
                        final_token_posterior: posterior,
                    });
                    break;
                }
            }
        }
        self.chunks += 1;
        Ok(())
    }
}
fn finite(data: &[f32]) -> Result<()> {
    ensure!(
        data.iter().all(|v| v.is_finite()),
        "model returned nonfinite output"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Fake {
        emissions: VecDeque<(usize, bool)>,
        contexts: Vec<[i16; 2]>,
        lens: Vec<i16>,
    }
    impl Backend for Fake {
        fn encoder(
            &mut self,
            _: &[f32],
            states: &mut [f32],
            lens: i16,
            out: &mut [f32],
        ) -> Result<()> {
            assert_eq!(states[0], if lens == 0 { 0.0 } else { lens as f32 / 32.0 });
            self.lens.push(lens);
            states[0] += 1.0;
            out.fill(0.0);
            Ok(())
        }
        fn decoder(&mut self, c: &[i16; 2], out: &mut [f32]) -> Result<()> {
            self.contexts.push(*c);
            out.fill(0.0);
            Ok(())
        }
        fn joiner(&mut self, _: &[f32], _: &[f32], out: &mut [f32; 197]) -> Result<()> {
            let (token, confident) = self.emissions.pop_front().unwrap_or((0, true));
            out.fill(if confident { -20.0 } else { 0.0 });
            out[token] = if confident { 20.0 } else { 0.1 };
            Ok(())
        }
    }
    fn stream(emissions: &[(usize, bool)]) -> Stream<Fake> {
        let keywords = Keywords {
            entries: vec![crate::keywords::Keyword {
                tokens: vec![3, 4],
                text: "test".into(),
            }],
            max_len: 2,
        };
        Stream::new(
            Fake {
                emissions: emissions.iter().copied().collect(),
                contexts: vec![],
                lens: vec![],
            },
            keywords,
            0.25,
        )
    }
    #[test]
    fn chunk_boundaries_do_not_change_recognition() {
        let emissions = [(3, true), (0, true), (4, true)];
        let mut a = stream(&emissions);
        let mut b = stream(&emissions);
        let samples = vec![0.0; 16000];
        let expected = a.accept(&samples).unwrap();
        let actual: Vec<_> = samples
            .chunks(137)
            .flat_map(|chunk| b.accept(chunk).unwrap())
            .collect();
        assert_eq!(expected, actual);
        assert_eq!(actual.len(), 1);
        assert_eq!(a.backend.contexts[0], [-1, 0]);
        assert_eq!(a.backend.lens, [0, 32]);
    }
    #[test]
    fn silence_does_not_stitch_syllables_into_a_future_keyword() {
        let mut emissions = vec![(3, true)];
        emissions.extend(std::iter::repeat_n((0, true), 30));
        emissions.push((4, true));
        let mut s = stream(&emissions);
        assert!(s.accept(&vec![0.0; 32000]).unwrap().is_empty());
    }
    #[test]
    fn low_confidence_breaks_match_but_updates_context() {
        let mut s = stream(&[(3, true), (5, false), (4, true)]);
        assert!(s.accept(&vec![0.0; 7320]).unwrap().is_empty());
        assert!(s.backend.contexts.contains(&[3, 5]));
    }
    #[test]
    fn reset_and_counter_boundary_clear_caches() {
        let mut s = stream(&[]);
        s.processed = 32000;
        s.states[0] = 99.0;
        s.accept(&vec![0.0; 7320]).unwrap();
        assert_eq!(s.backend.lens, [0]);
        assert!(s.accept(&[f32::NAN]).is_err());
        assert!(s.accept(&[0.0]).is_err());
        s.reset();
        assert_eq!(s.generation, 1);
        assert_eq!(s.context, [-1, 0]);
        assert!(s.accept(&vec![0.0; 7319]).unwrap().is_empty());
        s.accept(&[0.0]).unwrap();
        assert_eq!(s.backend.lens, [0, 0]);
    }
}
