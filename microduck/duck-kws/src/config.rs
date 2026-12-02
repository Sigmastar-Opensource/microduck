//! Configuration shared by live control and deterministic event replay.
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Sit,
    Stand,
    Stop,
    Cancel,
    Roulade,
    GroundPick,
    Chirp,
    Greet,
    Nod,
    Shake,
    Tilt,
    Step,
    Skill,
    Echo,
    EndEcho,
    Music,
    EndMusic,
    MusicQuestion,
}
impl Action {
    pub fn control(&self) -> bool {
        matches!(
            self,
            Self::Stop | Self::Cancel | Self::EndEcho | Self::EndMusic
        )
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Binding {
    pub keyword: String,
    pub action: Action,
    pub skill: Option<String>,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub wake_word: String,
    pub command_window_ms: u64,
    pub socket: PathBuf,
    pub playback_device: String,
    pub sound_bank: PathBuf,
    pub prompt: bool,
    pub playback_tail_ms: u64,
    pub action_timeout_ms: u64,
    pub head_amplitude: f64,
    pub step_speed: f64,
    pub step_ms: u64,
    pub echo_pitch: f64,
    pub echo_max_ms: u64,
    pub echo_silence_ms: u64,
    pub voice_rms: f32,
    pub bindings: Vec<Binding>,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            wake_word: "小鸭".into(),
            command_window_ms: 5000,
            socket: "/run/robotd.sock".into(),
            playback_device: "plughw:0".into(),
            sound_bank: "/customer/microduck/sounds".into(),
            prompt: true,
            playback_tail_ms: 250,
            action_timeout_ms: 15000,
            head_amplitude: 0.18,
            step_speed: 0.04,
            step_ms: 400,
            echo_pitch: 1.25,
            echo_max_ms: 8000,
            echo_silence_ms: 800,
            voice_rms: 0.012,
            bindings: [
                ("坐下", Action::Sit),
                ("坐下来", Action::Sit),
                ("站起来", Action::Stand),
                ("起立", Action::Stand),
                ("停止", Action::Stop),
                ("停下来", Action::Stop),
                ("取消", Action::Cancel),
                ("前滚翻", Action::Roulade),
                ("翻跟头", Action::Roulade),
                ("捡东西", Action::GroundPick),
                ("低头捡东西", Action::GroundPick),
                ("叫一声", Action::Chirp),
                ("打招呼", Action::Greet),
                ("问好", Action::Greet),
                ("点头", Action::Nod),
                ("摇头", Action::Shake),
                ("歪头", Action::Tilt),
                ("走一步", Action::Step),
                ("走一小步", Action::Step),
                ("开始复读", Action::Echo),
                ("结束复读", Action::EndEcho),
                ("听音乐", Action::Music),
                ("结束音乐", Action::EndMusic),
                ("感觉怎么样", Action::MusicQuestion),
                ("喜欢这首歌吗", Action::MusicQuestion),
            ]
            .into_iter()
            .map(|(keyword, action)| Binding {
                keyword: keyword.into(),
                action,
                skill: None,
            })
            .collect(),
        }
    }
}
impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let config: Self = toml::from_str(
            &std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?,
        )?;
        config.validate()?;
        Ok(config)
    }
    pub fn validate(&self) -> Result<()> {
        ensure!(!self.wake_word.trim().is_empty(), "empty wake word");
        ensure!(
            (1000..=30000).contains(&self.command_window_ms),
            "command_window_ms must be 1000..30000"
        );
        ensure!(
            (1000..=120000).contains(&self.action_timeout_ms),
            "invalid action timeout"
        );
        ensure!(
            self.head_amplitude.is_finite() && (0.0..=0.3).contains(&self.head_amplitude),
            "head_amplitude must be 0..0.3 radians"
        );
        ensure!(
            self.step_speed.is_finite()
                && (0.0..=0.1).contains(&self.step_speed)
                && (40..=1500).contains(&self.step_ms),
            "invalid bounded step"
        );
        ensure!(
            self.echo_pitch.is_finite() && (0.5..=2.0).contains(&self.echo_pitch),
            "invalid echo pitch"
        );
        ensure!(
            (1000..=10000).contains(&self.echo_max_ms)
                && (500..=2000).contains(&self.echo_silence_ms),
            "invalid echo limits"
        );
        ensure!(
            self.voice_rms.is_finite() && (0.001..=0.5).contains(&self.voice_rms),
            "invalid voice RMS threshold"
        );
        ensure!(self.playback_tail_ms <= 2000, "playback tail too long");
        ensure!(!self.bindings.is_empty(), "empty command bindings");
        let mut keys = HashSet::new();
        for b in &self.bindings {
            ensure!(
                !b.keyword.is_empty() && b.keyword != self.wake_word && keys.insert(&b.keyword),
                "duplicate, empty or wake keyword binding: {}",
                b.keyword
            );
            ensure!(
                (b.action == Action::Skill) == b.skill.is_some(),
                "skill binding needs exactly one skill name"
            );
            if let Some(skill) = &b.skill {
                ensure!(
                    !skill.is_empty()
                        && skill.len() <= 80
                        && skill
                            .bytes()
                            .all(|c| c.is_ascii_alphanumeric() || b"_-".contains(&c)),
                    "invalid skill name"
                );
            }
        }
        Ok(())
    }
    pub fn binding(&self, keyword: &str) -> Option<&Binding> {
        self.bindings.iter().find(|b| b.keyword == keyword)
    }
}
