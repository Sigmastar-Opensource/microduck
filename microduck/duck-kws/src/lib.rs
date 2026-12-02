//! Streaming Chinese keyword spotting. Algorithms live here; MI_IPU ownership lives in sgs-mi.
pub mod audio;
mod config;
mod engine;
#[cfg(unix)]
mod executor;
#[cfg(all(test, unix))]
mod executor_tests;
mod fbank;
mod interaction;
mod keywords;
#[cfg(unix)]
mod rpc;
mod session;

#[cfg(unix)]
mod voice;
#[cfg(unix)]
pub use voice::Voice;

#[cfg(unix)]
pub use executor::monitor;

pub use config::{Action, Binding, Config as VoiceConfig};
pub use engine::{KeywordEvent, KwsConfig, KwsEngine};
