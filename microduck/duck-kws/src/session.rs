//! Audio-time session machine. It never performs I/O or waits for a robot.
use crate::{
    KeywordEvent,
    config::{Action, Binding, Config},
};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Wake,
    Prompt,
    Command,
    Executing,
    Echo,
    Music,
}
#[derive(Debug, Clone, Serialize)]
pub struct Event {
    pub event: String,
    pub session: u64,
    pub audio_ms: u64,
    pub action: Option<Action>,
    pub reason: Option<String>,
}
#[derive(Debug, Clone)]
pub enum Decision {
    Prompt,
    Execute(Binding),
    Cancel,
}
pub struct Session {
    pub mode: Mode,
    pub id: u64,
    deadline: u64,
    window: u64,
    generation: Option<u64>,
    last_hit: Option<(u64, u64, String)>,
    pub events: Vec<Event>,
}
impl Session {
    pub fn new(config: &Config) -> Self {
        Self {
            mode: Mode::Wake,
            id: 0,
            deadline: 0,
            window: config.command_window_ms,
            generation: None,
            last_hit: None,
            events: vec![],
        }
    }
    pub fn event(&mut self, name: &str, at: u64, action: Option<Action>, reason: Option<String>) {
        self.events.push(Event {
            event: name.into(),
            session: self.id,
            audio_ms: at,
            action,
            reason,
        });
    }
    pub fn sync_generation(&mut self, generation: u64) {
        self.generation = Some(generation);
        self.last_hit = None;
    }
    pub fn reset(&mut self, at: u64, reason: &str) {
        self.id = self.id.wrapping_add(1);
        self.mode = Mode::Wake;
        self.last_hit = None;
        self.event("session_reset", at, None, Some(reason.into()));
    }
    pub fn advance(&mut self, watermark_ms: u64) {
        if matches!(self.mode, Mode::Command | Mode::Prompt) && watermark_ms > self.deadline {
            self.event("session_timeout", self.deadline, None, None);
            self.mode = Mode::Wake;
        }
    }
    pub fn open(&mut self, at: u64) {
        if self.mode == Mode::Prompt {
            self.mode = Mode::Command;
            self.deadline = at.saturating_add(self.window);
            self.event("session_open", at, None, None);
        }
    }
    pub fn finish(&mut self, at: u64, action: &Action, result: Result<(), String>) {
        // Completion of a cancelled worker must not re-open its old mode.
        if self.mode != Mode::Executing {
            return;
        }
        let success = result.is_ok();
        let event = if !success {
            "rejected"
        } else if *action == Action::Sit {
            "sit_mode_entered"
        } else {
            "completed"
        };
        self.event(event, at, Some(action.clone()), result.err());
        self.mode = if success {
            match action {
                Action::Echo => Mode::Echo,
                Action::Music | Action::MusicQuestion => Mode::Music,
                _ => Mode::Wake,
            }
        } else {
            Mode::Wake
        };
    }
    pub fn hit(&mut self, hit: &KeywordEvent, at: u64, config: &Config) -> Option<Decision> {
        if self.generation.is_some_and(|g| g != hit.generation) {
            self.reset(at, "recognition generation changed");
        }
        self.generation = Some(hit.generation);
        let key = (hit.generation, hit.sample_offset, hit.keyword.clone());
        if self.last_hit.as_ref() == Some(&key) {
            tracing::debug!(keyword = %hit.keyword, "duplicate keyword ignored");
            return None;
        }
        self.last_hit = Some(key);
        self.advance(at);
        if hit.keyword == config.wake_word {
            match self.mode {
                Mode::Wake => {
                    self.id = self.id.wrapping_add(1);
                    self.mode = Mode::Prompt;
                    self.deadline = at.saturating_add(self.window);
                    self.event("wake", at, None, None);
                    return Some(Decision::Prompt);
                }
                Mode::Command | Mode::Prompt => self.deadline = at.saturating_add(self.window),
                _ => (),
            }
            return None;
        }
        let binding = config.binding(&hit.keyword)?;
        if binding.action.control() && self.mode != Mode::Wake {
            self.event("cancelled", at, Some(binding.action.clone()), None);
            self.id = self.id.wrapping_add(1);
            self.mode = Mode::Wake;
            return Some(Decision::Cancel);
        }
        let allowed = matches!(self.mode, Mode::Command | Mode::Prompt)
            || (self.mode == Mode::Music && binding.action == Action::MusicQuestion);
        let reason = if !allowed {
            Some("no command window or action already running")
        } else if binding.action == Action::MusicQuestion && self.mode != Mode::Music {
            Some("music question requires music mode")
        } else {
            None
        };
        if let Some(reason) = reason {
            tracing::info!(keyword = %hit.keyword, mode = ?self.mode, reason, "keyword not accepted by session");
            return None;
        }
        self.mode = Mode::Executing;
        self.event("command", at, Some(binding.action.clone()), None);
        Some(Decision::Execute(binding.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn hit(word: &str, ms: u64) -> KeywordEvent {
        KeywordEvent {
            keyword: word.into(),
            generation: 0,
            sample_offset: ms * 16,
            seconds: ms as f64 / 1000.,
            final_token_posterior: 0.8,
        }
    }
    #[test]
    fn wake_and_command_in_same_batch_only_execute_once() {
        let c = Config::default();
        let mut s = Session::new(&c);
        assert!(s.hit(&hit("坐下", 20), 20, &c).is_none());
        assert!(matches!(
            s.hit(&hit("小鸭", 100), 100, &c),
            Some(Decision::Prompt)
        ));
        assert!(matches!(
            s.hit(&hit("坐下", 400), 400, &c),
            Some(Decision::Execute(_))
        ));
        assert!(s.hit(&hit("坐下", 400), 400, &c).is_none());
        assert!(s.hit(&hit("站起来", 500), 500, &c).is_none());
        assert!(matches!(
            s.hit(&hit("停止", 600), 600, &c),
            Some(Decision::Cancel)
        ));
        s.finish(700, &Action::Sit, Ok(()));
        assert_eq!(s.mode, Mode::Wake);
    }
    #[test]
    fn deadline_uses_audio_end_and_rewake_extends_window() {
        let c = Config::default();
        let mut s = Session::new(&c);
        s.hit(&hit("小鸭", 100), 100, &c);
        s.open(500);
        assert!(matches!(
            s.hit(&hit("坐下", 5500), 5500, &c),
            Some(Decision::Execute(_))
        ));
        s.reset(6000, "test");
        s.hit(&hit("小鸭", 6100), 6100, &c);
        s.open(6400);
        s.hit(&hit("小鸭", 11000), 11000, &c);
        s.advance(12000);
        assert_eq!(s.mode, Mode::Command);
        assert!(s.hit(&hit("坐下", 16001), 16001, &c).is_none());
        assert_eq!(s.mode, Mode::Wake);
    }
    #[test]
    fn discontinuity_invalidates_armed_session() {
        let c = Config::default();
        let mut s = Session::new(&c);
        s.hit(&hit("小鸭", 100), 100, &c);
        s.open(200);
        let mut command = hit("坐下", 300);
        command.generation = 1;
        assert!(s.hit(&command, 300, &c).is_none());
        assert_eq!(s.mode, Mode::Wake);
    }
}
