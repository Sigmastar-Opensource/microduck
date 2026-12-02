//! Live and WAV input share the same session and behavior routing.
use crate::{
    Action, KwsEngine, VoiceConfig,
    engine::KeywordEvent,
    executor::{Work, Worker},
    interaction::{Music, Utterance},
    session::{Decision, Event as VoiceEvent, Mode, Session},
};
use anyhow::{Context, Result};
use std::{
    io::Write,
    sync::{Arc, atomic::AtomicBool, mpsc},
    thread,
    time::Duration,
};

// The audio coordinator needs stream timing and resets as well as keyword hits.
// Keeping that boundary local lets tests drive the real routing without IPU hardware.
trait Recognition {
    fn generation(&self) -> u64;
    fn reset(&mut self);
    fn clear_keyword_history(&mut self);
    fn accept(&mut self, mono: &[f32]) -> Result<Vec<KeywordEvent>>;
    fn watermark_samples(&self) -> u64;
}
impl Recognition for KwsEngine {
    fn generation(&self) -> u64 {
        self.generation()
    }
    fn reset(&mut self) {
        self.reset();
    }
    fn clear_keyword_history(&mut self) {
        self.clear_keyword_history();
    }
    fn accept(&mut self, mono: &[f32]) -> Result<Vec<KeywordEvent>> {
        self.accept(mono)
    }
    fn watermark_samples(&self) -> u64 {
        self.watermark_samples()
    }
}

enum LogMessage {
    Event(VoiceEvent),
    Flush(mpsc::Sender<()>),
}
struct EventSink {
    tx: mpsc::SyncSender<LogMessage>,
}
impl EventSink {
    fn new() -> Self {
        let (tx, rx) = mpsc::sync_channel(128);
        thread::spawn(move || {
            let stdout = std::io::stdout();
            let mut out = stdout.lock();
            while let Ok(message) = rx.recv() {
                match message {
                    LogMessage::Event(event) => {
                        if serde_json::to_writer(&mut out, &event).is_err()
                            || writeln!(out).is_err()
                        {
                            break;
                        }
                        if out.flush().is_err() {
                            break;
                        }
                    }
                    LogMessage::Flush(reply) => {
                        let _ = out.flush();
                        let _ = reply.send(());
                    }
                }
            }
        });
        Self { tx }
    }
    fn emit(&self, event: VoiceEvent) -> Result<()> {
        self.tx
            .try_send(LogMessage::Event(event))
            .context("event output stalled; control session stopped")
    }
    fn flush(&self) {
        let (tx, rx) = mpsc::channel();
        if self.tx.try_send(LogMessage::Flush(tx)).is_ok() {
            let _ = rx.recv_timeout(Duration::from_secs(1));
        }
    }
}

pub struct Voice {
    config: VoiceConfig,
    session: Session,
    worker: Option<Worker>,
    sink: EventSink,
    samples: u64,
    origin: u64,
    utterance: Utterance,
    music: Music,
    replay_pending: Option<Vec<f32>>,
    replay_busy: bool,
    prompt_sent: bool,
    prompt_ready: bool,
    prompt_quiet: u64,
    contaminated: bool,
    update_blocked: bool,
    generation: u64,
}
impl Voice {
    pub fn new(config: VoiceConfig, observe: bool, engine: &KwsEngine) -> Result<Self> {
        Self::configured(config, observe, engine.generation(), EventSink::new())
    }
    fn configured(
        config: VoiceConfig,
        observe: bool,
        generation: u64,
        sink: EventSink,
    ) -> Result<Self> {
        config.validate()?;
        Ok(Self {
            session: Session::new(&config),
            worker: (!observe).then(|| Worker::new(config.clone())),
            sink,
            samples: 0,
            origin: 0,
            utterance: Utterance::new(&config),
            music: Music::default(),
            replay_pending: None,
            replay_busy: false,
            prompt_sent: false,
            prompt_ready: false,
            prompt_quiet: 0,
            contaminated: false,
            update_blocked: false,
            generation,
            config,
        })
    }
    pub fn playing_flag(&self) -> Arc<AtomicBool> {
        self.worker
            .as_ref()
            .map(|w| w.playing.clone())
            .unwrap_or_else(|| Arc::new(AtomicBool::new(false)))
    }
    fn events(&mut self) -> Result<()> {
        for event in self.session.events.drain(..) {
            self.sink.emit(event)?;
        }
        Ok(())
    }
    pub fn discontinuity(&mut self, engine: &mut KwsEngine, reason: &str) -> Result<()> {
        self.reset_stream(engine, reason)
    }
    fn reset_stream(&mut self, engine: &mut impl Recognition, reason: &str) -> Result<()> {
        if let Some(worker) = &self.worker {
            worker.cancel();
        }
        engine.reset();
        self.origin = self.samples;
        self.generation = engine.generation();
        self.session.reset(self.samples / 16, reason);
        self.session.sync_generation(engine.generation());
        self.utterance.clear();
        self.music = Music::default();
        self.replay_pending = None;
        self.replay_busy = false;
        self.prompt_sent = false;
        self.prompt_ready = false;
        self.contaminated = false;
        self.events()
    }
    fn acoustic_reset(&mut self, engine: &mut impl Recognition) {
        engine.reset();
        self.origin = self.samples;
        self.generation = engine.generation();
        self.session.sync_generation(engine.generation());
        self.utterance.clear();
        self.replay_pending = None;
    }
    pub fn poll(&mut self, engine: &mut KwsEngine) -> Result<()> {
        self.poll_stream(engine)
    }
    fn poll_stream(&mut self, engine: &mut impl Recognition) -> Result<()> {
        let at = self.samples / 16;
        let mut done = vec![];
        let mut notices = vec![];
        if let Some(worker) = &self.worker {
            done.extend(worker.done.try_iter());
            notices.extend(worker.progress.try_iter());
        }
        for (session, phase, reason) in notices {
            if session == self.session.id || session == 0 {
                self.session.event(&phase, at, None, Some(reason));
            }
        }
        for done in done {
            if done.session != self.session.id {
                continue;
            }
            match done.work {
                Work::Prompt => {
                    self.prompt_sent = false;
                    self.acoustic_reset(engine);
                    match done.result {
                        Ok(()) => self.prompt_ready = true,
                        Err(error) => self
                            .session
                            .reset(at, &format!("wake prompt failed: {error}")),
                    }
                }
                Work::Action(binding, _) => {
                    if matches!(
                        binding.action,
                        Action::Chirp | Action::Greet | Action::MusicQuestion
                    ) {
                        self.acoustic_reset(engine);
                    }
                    self.session.finish(at, &binding.action, done.result);
                    if binding.action == Action::Music {
                        self.music = Music::default();
                    }
                    engine.clear_keyword_history();
                    self.utterance.clear();
                }
                Work::Replay(_) => {
                    self.replay_busy = false;
                    self.acoustic_reset(engine);
                    self.session
                        .event("replay_finished", at, None, done.result.err());
                }
            }
        }
        self.events()
    }
    /// `captured_playback` is stamped by the reader, so queued speaker-contaminated packets
    /// remain suppressed even after the player has finished.
    pub fn accept(
        &mut self,
        engine: &mut KwsEngine,
        mono: &[f32],
        captured_playback: bool,
    ) -> Result<()> {
        self.accept_guarded(engine, mono, captured_playback, || Some(()))
    }
    pub fn accept_guarded<G>(
        &mut self,
        engine: &mut KwsEngine,
        mono: &[f32],
        captured_playback: bool,
        validate: impl FnOnce() -> Option<G>,
    ) -> Result<()> {
        self.accept_stream(engine, mono, captured_playback, validate)
    }
    fn accept_stream<G>(
        &mut self,
        engine: &mut impl Recognition,
        mono: &[f32],
        captured_playback: bool,
        validate: impl FnOnce() -> Option<G>,
    ) -> Result<()> {
        self.poll_stream(engine)?;
        if engine.generation() != self.generation {
            self.reset_stream(engine, "external recognition reset")?;
        }
        // The capture reader stamps each packet. Current player state must not erase
        // speech which was captured before the prompt but processed slightly later.
        let playing = captured_playback;
        let blocked = std::path::Path::new("/run/microduck-updater/installing").exists();
        if blocked && !self.update_blocked {
            self.reset_stream(engine, "software update in progress")?;
        }
        if !blocked && self.update_blocked {
            self.acoustic_reset(engine);
        }
        self.update_blocked = blocked;
        if self.contaminated && !playing {
            self.acoustic_reset(engine);
        }
        self.contaminated = playing;
        if self.prompt_ready && !playing {
            self.prompt_ready = false;
            self.session.open(self.samples / 16);
        }
        self.samples += mono.len() as u64;
        if blocked {
            return Ok(());
        }
        let hits = engine.accept(mono)?;
        let Some(_guard) = validate() else {
            return self.reset_stream(engine, "audio changed during inference");
        };
        for hit in hits {
            let is_wake = hit.keyword == self.config.wake_word;
            tracing::info!(
                target: "duck_kws::keyword",
                keyword = %hit.keyword,
                wake = is_wake,
                generation = hit.generation,
                sample_offset = hit.sample_offset,
                seconds = hit.seconds,
                final_token_posterior = hit.final_token_posterior,
                session = self.session.id,
                mode = ?self.session.mode,
                "keyword recognized"
            );
            if playing
                && !self
                    .config
                    .binding(&hit.keyword)
                    .is_some_and(|b| b.action.control())
            {
                tracing::info!(keyword = %hit.keyword, reason = "speaker playback", "keyword suppressed");
                continue;
            }
            if !is_wake && self.config.binding(&hit.keyword).is_none() {
                tracing::warn!(keyword = %hit.keyword, "keyword has no action binding");
                continue;
            }
            let at = (self.origin + hit.sample_offset) / 16;
            let previous = self.session.mode;
            if let Some(decision) = self.session.hit(&hit, at, &self.config) {
                match decision {
                    Decision::Prompt => {
                        self.prompt_quiet = 0;
                    }
                    Decision::Cancel => {
                        if let Some(worker) = &self.worker {
                            worker.cancel();
                        }
                        self.utterance.clear();
                        self.music = Music::default();
                        self.replay_pending = None;
                        self.replay_busy = false;
                        self.prompt_sent = false;
                        self.prompt_ready = false;
                    }
                    Decision::Execute(binding) => {
                        let reaction = self.music.reaction().to_owned();
                        self.utterance.clear();
                        self.replay_pending = None;
                        if let Some(worker) = &self.worker {
                            if let Err(error) = worker
                                .submit(self.session.id, Work::Action(binding.clone(), reaction))
                            {
                                tracing::warn!(action = ?binding.action, %error, "executor queue rejected action");
                                self.session
                                    .finish(at, &binding.action, Err(error.to_string()));
                            }
                        } else {
                            self.session.event(
                                "would_execute",
                                at,
                                Some(binding.action.clone()),
                                Some("observation mode; no robot or speaker output".into()),
                            );
                            self.session.finish(at, &binding.action, Ok(()));
                        }
                    }
                }
            }
            if self.session.mode != previous && self.session.mode == Mode::Wake {
                engine.clear_keyword_history();
            }
        }
        let watermark = (self.origin + engine.watermark_samples()) / 16;
        let previous = self.session.mode;
        if !self.prompt_sent && !self.prompt_ready {
            self.session.advance(watermark);
        }
        if previous != self.session.mode {
            engine.clear_keyword_history();
        }
        if self.session.mode == Mode::Prompt && !self.prompt_sent && !self.prompt_ready {
            if crate::interaction::rms(mono) < self.config.voice_rms {
                self.prompt_quiet += mono.len() as u64;
            } else {
                self.prompt_quiet = 0;
            }
            // Half a second of silence covers an encoder chunk plus lookahead;
            // never force playback into an utterance which is still in progress.
            let ready = self.prompt_quiet >= 8000;
            if let Some(worker) = &self.worker {
                if ready {
                    match worker.submit(self.session.id, Work::Prompt) {
                        Ok(()) => self.prompt_sent = true,
                        Err(error) => self.session.reset(self.samples / 16, &error.to_string()),
                    }
                }
            } else if ready {
                self.session.open(self.samples / 16);
            }
        }
        if self.session.mode == Mode::Music && !playing {
            self.music.accept(mono);
        }
        if self.session.mode == Mode::Echo && !playing && !self.replay_busy {
            if let Some(clip) = self.utterance.accept(mono) {
                self.replay_pending = Some(clip);
            }
            if let Some(clip) = self.replay_pending.take() {
                if let Some(worker) = &self.worker {
                    match worker.submit(self.session.id, Work::Replay(clip)) {
                        Ok(()) => self.replay_busy = true,
                        Err(error) => self.session.event(
                            "rejected",
                            self.samples / 16,
                            Some(Action::Echo),
                            Some(error.to_string()),
                        ),
                    }
                } else {
                    self.session
                        .event("would_replay", self.samples / 16, Some(Action::Echo), None);
                }
            }
        }
        if playing {
            self.utterance.clear();
        }
        self.events()
    }
}
#[cfg(test)]
#[path = "voice_tests.rs"]
mod tests;

impl Drop for Voice {
    fn drop(&mut self) {
        // Join the cancellable executor before flushing diagnostics. A blocked output pipe must
        // never keep an animation or a microphone alive.
        self.worker.take();
        self.sink.flush();
    }
}
