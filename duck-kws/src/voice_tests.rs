use super::*;
use crate::executor::{Done, Job};
use std::sync::mpsc::{Receiver, Sender};

#[derive(Default)]
struct Input {
    generation: u64,
    samples: u64,
    next: Option<String>,
    history_resets: usize,
}
impl Recognition for Input {
    fn generation(&self) -> u64 {
        self.generation
    }
    fn reset(&mut self) {
        self.generation += 1;
        self.samples = 0;
        self.next = None;
    }
    fn clear_keyword_history(&mut self) {
        self.history_resets += 1;
    }
    fn watermark_samples(&self) -> u64 {
        self.samples.saturating_sub(2240) / 5120 * 5120
    }
    fn accept(&mut self, mono: &[f32]) -> Result<Vec<KeywordEvent>> {
        self.samples += mono.len() as u64;
        Ok(self
            .next
            .take()
            .map(|keyword| KeywordEvent {
                keyword,
                generation: self.generation,
                sample_offset: self.watermark_samples(),
                seconds: self.watermark_samples() as f64 / 16000.,
                final_token_posterior: 0.8,
            })
            .into_iter()
            .collect())
    }
}
struct Harness {
    voice: Voice,
    input: Input,
    jobs: Receiver<Job>,
    done: Sender<Done>,
    events: Receiver<LogMessage>,
}
impl Harness {
    fn new() -> Self {
        let (tx, events) = mpsc::sync_channel(128);
        let mut voice =
            Voice::configured(VoiceConfig::default(), true, 0, EventSink { tx }).unwrap();
        let (worker, jobs, done) = Worker::controlled();
        voice.worker = Some(worker);
        Self {
            voice,
            input: Input::default(),
            jobs,
            done,
            events,
        }
    }
    fn feed(&mut self, word: Option<&str>, speech: bool, playing: bool) {
        self.input.next = word.map(str::to_owned);
        let packet = std::array::from_fn::<_, 320, _>(|i| {
            if speech {
                if i % 2 == 0 { 0.1 } else { -0.1 }
            } else {
                0.
            }
        });
        self.voice
            .accept_stream(&mut self.input, &packet, playing, || Some(()))
            .unwrap();
    }
    fn events(&self) -> Vec<VoiceEvent> {
        self.events
            .try_iter()
            .filter_map(|message| match message {
                LogMessage::Event(event) => Some(event),
                LogMessage::Flush(_) => None,
            })
            .collect()
    }
}

#[test]
fn continuous_command_longer_than_one_second_bypasses_prompt() {
    let mut h = Harness::new();
    h.feed(Some("小鸭"), true, false);
    for _ in 0..70 {
        h.feed(None, true, false);
    }
    assert!(
        h.jobs.try_recv().is_err(),
        "prompt must not interrupt ongoing speech"
    );
    h.feed(Some("前滚翻"), true, false);
    let job = h.jobs.try_recv().unwrap();
    assert!(matches!(job.work, Work::Action(ref b, _) if b.action == Action::Roulade));
    assert!(h.jobs.try_recv().is_err());
    assert!(
        h.events()
            .iter()
            .any(|e| e.event == "command" && e.action == Some(Action::Roulade))
    );
}

#[test]
fn prompt_completion_drains_contaminated_packets_before_opening_full_window() {
    let mut h = Harness::new();
    h.feed(Some("小鸭"), true, false);
    for _ in 0..24 {
        h.feed(None, false, false);
    }
    assert!(
        h.jobs.try_recv().is_err(),
        "allow decoder lookahead to drain"
    );
    h.feed(None, false, false);
    let prompt = h.jobs.try_recv().unwrap();
    assert!(matches!(prompt.work, Work::Prompt));
    h.done
        .send(Done {
            session: prompt.session,
            work: prompt.work,
            result: Ok(()),
        })
        .unwrap();
    for _ in 0..10 {
        h.feed(Some("前滚翻"), true, true);
    }
    assert_eq!(h.voice.session.mode, Mode::Prompt);
    assert!(
        h.jobs.try_recv().is_err(),
        "queued playback must not execute commands"
    );
    assert!(
        !h.events()
            .iter()
            .any(|e| e.event == "session_open" || e.event == "command")
    );
    h.feed(None, false, false);
    assert_eq!(h.voice.session.mode, Mode::Command);
    assert!(h.events().iter().any(|e| e.event == "session_open"));
    for _ in 0..230 {
        h.feed(None, false, false);
    }
    h.feed(Some("前滚翻"), true, false);
    assert!(
        matches!(h.jobs.try_recv().unwrap().work, Work::Action(ref b, _) if b.action == Action::Roulade)
    );
}

#[test]
fn continuous_noise_expires_pending_wake_without_playing_a_prompt() {
    let mut h = Harness::new();
    h.feed(Some("小鸭"), true, false);
    for _ in 0..270 {
        h.feed(None, true, false);
    }
    assert_eq!(h.voice.session.mode, Mode::Wake);
    assert!(h.jobs.try_recv().is_err());
    assert!(h.events().iter().any(|e| e.event == "session_timeout"));
}

#[test]
fn playback_control_cancels_and_stale_completion_cannot_restore_echo() {
    let mut h = Harness::new();
    h.feed(Some("小鸭"), true, false);
    h.feed(Some("开始复读"), true, false);
    let job = h.jobs.try_recv().unwrap();
    assert!(matches!(job.work, Work::Action(ref b, _) if b.action == Action::Echo));
    h.feed(Some("停止"), true, true);
    assert_eq!(h.voice.session.mode, Mode::Wake);
    h.done
        .send(Done {
            session: job.session,
            work: job.work,
            result: Ok(()),
        })
        .unwrap();
    h.feed(None, false, false);
    assert_eq!(h.voice.session.mode, Mode::Wake);
    assert!(h.events().iter().any(|e| e.event == "cancelled"));
}

#[test]
fn inference_guard_invalidates_hits_before_dispatch() {
    let mut h = Harness::new();
    h.feed(Some("小鸭"), true, false);
    h.input.next = Some("前滚翻".into());
    h.voice
        .accept_stream(&mut h.input, &[0.; 320], false, || None::<()>)
        .unwrap();
    assert!(h.jobs.try_recv().is_err());
    assert_eq!(h.voice.session.mode, Mode::Wake);
    assert!(h.events().iter().any(|e| e.event == "session_reset"));
}

#[test]
fn observation_waits_for_pause_and_drains_a_thirty_second_window() {
    let mut h = Harness::new();
    h.voice.worker = None;
    h.voice.config.command_window_ms = 30000;
    h.voice.session = Session::new(&h.voice.config);
    h.feed(Some("小鸭"), true, false);
    for _ in 0..70 {
        h.feed(None, true, false);
    }
    assert_eq!(h.voice.session.mode, Mode::Prompt);
    for _ in 0..25 {
        h.feed(None, false, false);
    }
    assert_eq!(h.voice.session.mode, Mode::Command);
    for _ in 0..300 {
        h.feed(None, false, false);
    }
    assert_eq!(
        h.voice.session.mode,
        Mode::Command,
        "six seconds cannot drain this window"
    );
    // Replay appends one configured window plus one second of decoder tail.
    for _ in 0..30000_u64.div_ceil(20) + 50 {
        h.feed(None, false, false);
    }
    assert_eq!(h.voice.session.mode, Mode::Wake);
    assert!(h.events().iter().any(|e| e.event == "session_timeout"));
}

#[test]
fn full_executor_queue_reports_rejection_and_returns_to_wake() {
    let mut h = Harness::new();
    h.feed(Some("小鸭"), true, false);
    h.voice
        .worker
        .as_ref()
        .unwrap()
        .submit(h.voice.session.id, Work::Prompt)
        .unwrap();
    h.feed(Some("前滚翻"), true, false);
    assert_eq!(h.voice.session.mode, Mode::Wake);
    assert!(
        h.events()
            .iter()
            .any(|e| e.event == "rejected" && e.action == Some(Action::Roulade))
    );
}
