//! Blocking robot and player work stays off the audio thread.
use crate::{
    config::{Action, Binding, Config},
    rpc::Robot,
};
use anyhow::{Context, Result, bail, ensure};
use serde_json::json;
use std::{
    io::{Read, Write},
    path::Path,
    process::{Child, ChildStdin, Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, Receiver, SyncSender},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

#[derive(Debug)]
pub enum Work {
    Prompt,
    Action(Binding, String),
    Replay(Vec<f32>),
}
#[derive(Debug)]
pub(crate) struct Job {
    pub(crate) session: u64,
    epoch: u64,
    pub(crate) work: Work,
}
#[derive(Debug)]
pub struct Done {
    pub session: u64,
    pub work: Work,
    pub result: Result<(), String>,
}
pub struct Worker {
    tx: Option<SyncSender<Job>>,
    pub done: Receiver<Done>,
    epoch: Arc<AtomicU64>,
    pub playing: Arc<AtomicBool>,
    pub progress: Receiver<(u64, String, String)>,
    stop_requested: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}
impl Worker {
    pub fn new(config: Config) -> Self {
        let (tx, rx) = mpsc::sync_channel::<Job>(1);
        let (out, done) = mpsc::channel();
        let epoch = Arc::new(AtomicU64::new(0));
        let playing = Arc::new(AtomicBool::new(false));
        let (notice, progress) = mpsc::channel();
        let stop_requested = Arc::new(AtomicBool::new(false));
        let worker_stop = stop_requested.clone();
        let worker_epoch = epoch.clone();
        let worker_playing = playing.clone();
        let handle = thread::spawn(move || {
            loop {
                if worker_stop.swap(false, Ordering::SeqCst) {
                    let result = Robot::connect(&config.socket)
                        .and_then(|mut robot| robot.call("robot.stop", json!({})));
                    let _ = notice.send((
                        0,
                        "stop_result".into(),
                        match result {
                            Ok(_) => {
                                "velocity zero accepted; active body skills may continue".into()
                            }
                            Err(error) => format!("{error:#}"),
                        },
                    ));
                }
                let job = match rx.recv_timeout(Duration::from_millis(20)) {
                    Ok(job) => job,
                    Err(mpsc::RecvTimeoutError::Timeout) => continue,
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                };
                let ctx = ContextJob {
                    config: &config,
                    epoch: &worker_epoch,
                    expected: job.epoch,
                    playing: &worker_playing,
                    notice: &notice,
                    session: job.session,
                };
                let result = ctx
                    .check()
                    .and_then(|()| match &job.work {
                        Work::Prompt => ctx.prompt(),
                        Work::Action(binding, reaction) => ctx.execute(binding, reaction),
                        Work::Replay(samples) => ctx.pcm(samples, config.echo_pitch),
                    })
                    .map_err(|e| format!("{e:#}"));
                if out
                    .send(Done {
                        session: job.session,
                        work: job.work,
                        result,
                    })
                    .is_err()
                {
                    break;
                }
            }
        });
        Self {
            tx: Some(tx),
            done,
            epoch,
            playing,
            progress,
            stop_requested,
            thread: Some(handle),
        }
    }
    #[cfg(test)]
    pub(crate) fn controlled() -> (Self, Receiver<Job>, mpsc::Sender<Done>) {
        let (tx, jobs) = mpsc::sync_channel(1);
        let (out, done) = mpsc::channel();
        let (_, progress) = mpsc::channel();
        (
            Self {
                tx: Some(tx),
                done,
                progress,
                epoch: Arc::new(AtomicU64::new(0)),
                playing: Arc::new(AtomicBool::new(false)),
                stop_requested: Arc::new(AtomicBool::new(false)),
                thread: None,
            },
            jobs,
            out,
        )
    }
    pub fn submit(&self, session: u64, work: Work) -> Result<()> {
        self.tx
            .as_ref()
            .context("worker closed")?
            .try_send(Job {
                session,
                epoch: self.epoch.load(Ordering::SeqCst),
                work,
            })
            .context("executor busy; command was not queued")
    }
    pub fn cancel(&self) {
        self.epoch.fetch_add(1, Ordering::SeqCst);
        self.stop_requested.store(true, Ordering::SeqCst);
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.cancel();
        self.tx.take();
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }
}
struct ContextJob<'a> {
    config: &'a Config,
    epoch: &'a AtomicU64,
    expected: u64,
    playing: &'a AtomicBool,
    notice: &'a mpsc::Sender<(u64, String, String)>,
    session: u64,
}
impl ContextJob<'_> {
    fn note(&self, phase: &str, reason: &str) {
        let _ = self
            .notice
            .send((self.session, phase.into(), reason.into()));
    }
    fn check(&self) -> Result<()> {
        ensure!(
            self.epoch.load(Ordering::SeqCst) == self.expected,
            "cancelled"
        );
        ensure!(
            !Path::new("/run/microduck-updater/installing").exists(),
            "software update in progress"
        );
        Ok(())
    }
    fn pause(&self, duration: Duration) -> Result<()> {
        let start = Instant::now();
        while start.elapsed() < duration {
            self.check()?;
            thread::sleep(Duration::from_millis(10));
        }
        Ok(())
    }
    fn robot(&self) -> Result<Robot> {
        Robot::connect(&self.config.socket)
    }
    fn ready(&self, robot: &mut Robot, enable: bool) -> Result<()> {
        self.check()?;
        let policies = robot.call("robot.policies", json!({}))?;
        ensure!(
            policies["enabled"] == true && policies["mode"] == "walk",
            "walking policies unavailable"
        );
        ensure!(
            policies["homed"] == true && policies["sitting"] == false,
            "robot must be standing at HOME"
        );
        // Use the common state stream for both simulation and the real board.
        // robotd owns the backend-specific bus and sensor checks.
        let mut states = self.telemetry()?;
        let state = states.state()?;
        if state.policy == "held" {
            ensure!(enable, "policy is not running");
            self.check()?;
            robot.intent("robot.enable", json!({"on":true}))?;
            let start = Instant::now();
            loop {
                self.check()?;
                let state = states.state()?;
                if state.policy != "held" && state.policy != "homing" {
                    break;
                }
                ensure!(
                    start.elapsed() < Duration::from_secs(3),
                    "policy did not become ready"
                );
            }
        }
        // `safeToRestart` is the updater/restart gate, not a voice-action lock. The
        // daemon owns the final arbitration for actions; using that gate here caused a
        // browser's live movement (or a stale smoothed velocity) to reject speech.
        Ok(())
    }
    fn telemetry(&self) -> Result<Robot> {
        let mut stream = self.robot()?;
        stream.call("robot.subscribe", json!({"hz":25}))?;
        Ok(stream)
    }
    fn execute(&self, binding: &Binding, reaction: &str) -> Result<()> {
        use Action::*;
        match binding.action {
            Echo | Music => return Ok(()),
            Chirp => return self.sound("chirp"),
            Greet => return self.sound("greet"),
            MusicQuestion => return self.sound(reaction),
            Stop | Cancel | EndEcho | EndMusic => {
                let mut robot = self.robot()?;
                robot.call("robot.stop", json!({}))?;
                return Ok(());
            }
            _ => (),
        }
        let mut robot = self.robot()?;
        match binding.action {
            Stand | Sit => self.posture(&mut robot, binding.action == Sit),
            Nod | Shake => {
                self.ready(&mut robot, true)?;
                self.expression(&mut robot, if binding.action == Nod { "yes" } else { "no" })
            }
            Tilt | Step => {
                self.ready(&mut robot, true)?;
                self.animate(&mut robot, binding.action == Action::Step)
            }
            Roulade | GroundPick | Skill => {
                self.ready(&mut robot, true)?;
                let name = match binding.action {
                    Roulade => "roulade",
                    GroundPick => "ground_pick",
                    _ => binding.skill.as_deref().context("missing skill")?,
                };
                let catalog = robot.call("robot.skills", json!({}))?;
                let installed = catalog["skills"]
                    .as_array()
                    .is_some_and(|skills| skills.iter().any(|v| v["name"] == name))
                    || catalog["built_in"]
                        .as_array()
                        .is_some_and(|skills| skills.iter().any(|v| v == name));
                ensure!(installed, "skill {name} is not installed");
                let mut states = self.telemetry()?;
                self.check()?;
                robot.intent("robot.do", json!({"skill":name}))?;
                self.note("accepted", name);
                let started = Instant::now();
                let mut observed = false;
                loop {
                    self.check()?;
                    ensure!(
                        started.elapsed() < Duration::from_millis(self.config.action_timeout_ms),
                        "skill completion not confirmed; do not retry blindly"
                    );
                    let state = states.state()?;
                    if state.policy == name || state.policy.starts_with(&format!("{name}:")) {
                        if !observed {
                            self.note("started", name);
                        }
                        observed = true;
                    }
                    ensure!(
                        observed || started.elapsed() < Duration::from_secs(2),
                        "model did not start; accepted is not completed"
                    );
                    if observed && matches!(state.policy.as_str(), "walk" | "stand") {
                        ensure!(
                            !state.safety.limp && !state.safety.fallen,
                            "skill ended in an unready pose"
                        );
                        return Ok(());
                    }
                }
            }
            _ => unreachable!(),
        }
    }
    fn expression(&self, robot: &mut Robot, name: &str) -> Result<()> {
        let catalog = robot.call("robot.skills", json!({}))?;
        let rows = catalog["expressions"]
            .as_array()
            .context("missing native expression catalog")?;
        let row = rows
            .iter()
            .find(|row| row["name"] == name)
            .context("native head expression unavailable")?;
        let skill = row["silent_skill"]
            .as_str()
            .context("missing silent expression skill")?;
        self.check()?;
        let receipt = robot.intent("robot.do", json!({"skill":skill}))?;
        let id = receipt["request_id"]
            .as_u64()
            .context("missing expression request ID")?;
        self.note("accepted", skill);
        let start = Instant::now();
        let mut observed = false;
        let result = (|| {
            loop {
                self.check()?;
                ensure!(
                    start.elapsed() < Duration::from_millis(self.config.action_timeout_ms),
                    "expression completion timed out"
                );
                let status = robot.call("robot.do", json!({"skill":"emotion_status"}))?;
                ensure!(status["request_id"] == id, "expression was replaced");
                match status["phase"].as_str() {
                    Some("completed") => return Ok(()),
                    Some("pending") => (),
                    Some("playing") => {
                        if !observed {
                            self.note("started", skill);
                            observed = true;
                        }
                    }
                    _ => bail!("expression cancelled or invalid status: {status}"),
                }
                self.pause(Duration::from_millis(50))?;
            }
        })();
        if result.is_err()
            && let Ok(status) = robot.call("robot.do", json!({"skill":"emotion_status"}))
            && status["request_id"] == id
            && matches!(status["phase"].as_str(), Some("pending" | "playing"))
        {
            let _ = robot.intent("robot.do", json!({"skill":format!("emotion_cancel_{id}")}));
        }
        result
    }
    fn posture(&self, robot: &mut Robot, sit: bool) -> Result<()> {
        if !sit {
            self.check()?;
            robot.intent(
                "robot.head",
                json!({"neck_pitch":0.,"head_pitch":0.,"head_yaw":0.,"head_roll":0.}),
            )?;
        }
        let p = robot.call("robot.policies", json!({}))?;
        let current = p["sitting"].as_bool().context("missing sitting state")?;
        if current == sit && p["homed"] == true {
            if !sit {
                self.ready(robot, true)?;
            }
            return Ok(());
        }
        if sit {
            self.ready(robot, true)?;
        } else if current {
            self.check()?;
            robot.intent("robot.enable", json!({"on":true}))?;
        }
        let mut states = self.telemetry()?;
        self.check()?;
        if current != sit {
            robot.intent("robot.do", json!({"skill":"sit_toggle"}))?;
        } else {
            robot.intent("robot.init", json!({}))?;
        }
        self.note("accepted", if sit { "sit_toggle" } else { "stand" });
        let start = Instant::now();
        loop {
            self.check()?;
            ensure!(
                start.elapsed() < Duration::from_millis(self.config.action_timeout_ms),
                "posture completion not confirmed"
            );
            let state = states.state()?;
            let policies = robot.call("robot.policies", json!({}))?;
            let target = policies["sitting"] == sit && policies["homed"] == true;
            if target
                && (if sit {
                    state.policy == "sit"
                } else {
                    matches!(state.policy.as_str(), "walk" | "stand" | "held")
                })
            {
                if !sit {
                    self.ready(robot, true)?;
                }
                return Ok(());
            }
        }
    }
    fn animate(&self, robot: &mut Robot, step: bool) -> Result<()> {
        let mut guard = Monitor::start(&self.config.socket)?;
        if !step {
            let catalog = robot.call("robot.skills", json!({}))?;
            let axis = &catalog["head_limits"]["axes"]["head_roll"];
            ensure!(
                catalog["head_limits"]["unit"] == "rad"
                    && axis["max"]
                        .as_f64()
                        .is_some_and(|limit| limit >= self.config.head_amplitude),
                "tilt exceeds model head range or range is unavailable"
            );
        }
        self.note("accepted", "bounded animation");
        self.note("started", "bounded animation");
        let duration = if step {
            self.config.step_ms as f64 / 1000.
        } else {
            1.2
        };
        let started = Instant::now();
        let result = (|| {
            while started.elapsed().as_secs_f64() < duration {
                self.check()?;
                guard.beat()?;
                let t = started.elapsed().as_secs_f64();
                let a = self.config.head_amplitude;
                if step {
                    robot.notify(
                        "robot.move",
                        json!({"vx":self.config.step_speed,"vy":0.,"vyaw":0.}),
                    )?;
                } else {
                    let roll = a * (t / 0.25).min(1.).min(((duration - t) / 0.25).max(0.));
                    robot.notify(
                        "robot.head",
                        json!({"neck_pitch":0.,"head_pitch":0.,"head_yaw":0.,"head_roll":roll}),
                    )?;
                }
                self.pause(Duration::from_millis(40))?;
            }
            Ok(())
        })();
        // Reset directly as well: a terminal may deliver SIGINT to the entire process
        // group, including the monitor. Neither cleanup depends on the other process.
        let head = robot.intent(
            "robot.head",
            json!({"neck_pitch":0.,"head_pitch":0.,"head_yaw":0.,"head_roll":0.}),
        );
        let stop = robot.intent("robot.stop", json!({}));
        let cleanup = guard.finish();
        result
            .and(head.map(|_| ()))
            .and(stop.map(|_| ()))
            .and(cleanup)
    }
    fn prompt(&self) -> Result<()> {
        if !self.config.prompt {
            return Ok(());
        }
        let samples: Vec<_> = (0..1600)
            .map(|i| {
                let t = i as f32 / 16000.;
                0.12 * (std::f32::consts::TAU * 880. * t).sin()
                    * (std::f32::consts::PI * i as f32 / 1600.).sin()
            })
            .collect();
        self.pcm(&samples, 1.)
    }
    fn sound(&self, tag: &str) -> Result<()> {
        ensure!(
            ["chirp", "greet", "coo", "inquire"].contains(&tag),
            "unknown sound"
        );
        let file = self
            .config
            .sound_bank
            .join(tag)
            .join(format!("{tag}_a.wav"));
        let reader =
            hound::WavReader::open(&file).with_context(|| format!("open {}", file.display()))?;
        let timeout = Duration::from_secs_f64(
            reader.duration() as f64 / reader.spec().sample_rate as f64 + 2.,
        );
        let mut command = Command::new("aplay");
        command
            .args(["-q", "-D", &self.config.playback_device])
            .arg(file)
            .stdin(Stdio::null());
        self.player(command, None, timeout)
    }
    fn pcm(&self, samples: &[f32], pitch: f64) -> Result<()> {
        // Linear interpolation changes both pitch and duration. Bounded utterances stay in RAM.
        let count = (samples.len() as f64 / pitch) as usize;
        let mut bytes = Vec::with_capacity(count * 2);
        for i in 0..count {
            let source = i as f64 * pitch;
            let left = source as usize;
            let frac = (source - left as f64) as f32;
            let v = samples[left] * (1. - frac) + samples[(left + 1).min(samples.len() - 1)] * frac;
            bytes.extend_from_slice(&((v.clamp(-1., 1.) * 32767.) as i16).to_le_bytes());
        }
        let mut command = Command::new("aplay");
        command
            .args([
                "-q",
                "-D",
                &self.config.playback_device,
                "-t",
                "raw",
                "-f",
                "S16_LE",
                "-r",
                "16000",
                "-c",
                "1",
            ])
            .stdin(Stdio::piped());
        self.player(
            command,
            Some(bytes),
            Duration::from_secs_f64(count as f64 / 16000. + 2.),
        )
    }
    fn player(
        &self,
        mut command: Command,
        bytes: Option<Vec<u8>>,
        timeout: Duration,
    ) -> Result<()> {
        self.check()?;
        self.playing.store(true, Ordering::SeqCst);
        let result = (|| {
            let mut child = command
                .stdout(Stdio::null())
                .stderr(Stdio::inherit())
                .spawn()
                .context("start aplay")?;
            let writer = bytes.map(|bytes| {
                let mut stdin = child.stdin.take().expect("piped player stdin");
                thread::spawn(move || stdin.write_all(&bytes))
            });
            let start = Instant::now();
            let result = (|| {
                loop {
                    self.check()?;
                    if let Some(status) = child.try_wait()? {
                        ensure!(status.success(), "aplay failed: {status}");
                        break;
                    }
                    ensure!(start.elapsed() < timeout, "aplay timed out");
                    thread::sleep(Duration::from_millis(10));
                }
                Ok(())
            })();
            if result.is_err() {
                let _ = child.kill();
            }
            let _ = child.wait();
            let write_result = if let Some(writer) = writer {
                writer
                    .join()
                    .map_err(|_| anyhow::anyhow!("player writer panicked"))?
                    .map_err(anyhow::Error::from)
            } else {
                Ok(())
            };
            result.and(write_result)
        })();
        // Keep suppression through the physical speaker's tail, even if a command cancels play.
        thread::sleep(Duration::from_millis(self.config.playback_tail_ms));
        self.playing.store(false, Ordering::SeqCst);
        result
    }
}

struct Monitor {
    child: Child,
    input: Option<ChildStdin>,
}
impl Monitor {
    fn start(socket: &Path) -> Result<Self> {
        let child = Command::new(std::env::current_exe()?)
            .arg("monitor")
            .arg("--socket")
            .arg(socket)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()?;
        let mut monitor = Self { child, input: None };
        let mut ready = [0u8; 1];
        monitor
            .child
            .stdout
            .take()
            .context("missing monitor stdout")?
            .read_exact(&mut ready)?;
        ensure!(ready == *b"R", "motion monitor did not become ready");
        monitor.input = monitor.child.stdin.take();
        Ok(monitor)
    }
    fn beat(&mut self) -> Result<()> {
        self.input
            .as_mut()
            .context("monitor stopped")?
            .write_all(b".")
            .context("motion monitor lost")
    }
    fn finish(&mut self) -> Result<()> {
        self.input.take();
        ensure!(
            self.child.wait()?.success(),
            "motion cleanup monitor failed"
        );
        Ok(())
    }
}
impl Drop for Monitor {
    fn drop(&mut self) {
        self.input.take();
        let _ = self.child.wait();
    }
}
/// Independent process: EOF (parent death) and missed heartbeat both clear latched intents.
/// Uses only existing RPC routes. A dead robotd cannot receive cleanup; errors are reported.
pub fn monitor(socket: &Path) -> Result<()> {
    let stopping = Arc::new(AtomicBool::new(false));
    for signal in [signal_hook::consts::SIGINT, signal_hook::consts::SIGTERM] {
        signal_hook::flag::register(signal, stopping.clone())?;
    }
    let mut robot = Robot::connect(socket)?;
    let (tx, rx) = mpsc::sync_channel(1);
    thread::spawn(move || {
        let mut stdin = std::io::stdin().lock();
        let mut byte = [0u8; 1];
        while stdin.read_exact(&mut byte).is_ok() {
            if tx.send(()).is_err() {
                break;
            }
        }
    });
    std::io::stdout().write_all(b"R")?;
    std::io::stdout().flush()?;
    let mut beat = Instant::now();
    while !stopping.load(Ordering::Relaxed) && beat.elapsed() < Duration::from_millis(500) {
        match rx.recv_timeout(Duration::from_millis(50)) {
            Ok(()) => beat = Instant::now(),
            Err(mpsc::RecvTimeoutError::Timeout) => (),
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    let head = robot.notify(
        "robot.head",
        json!({"neck_pitch":0.,"head_pitch":0.,"head_yaw":0.,"head_roll":0.}),
    );
    let stop = robot.call("robot.stop", json!({}));
    if head.is_err() || stop.is_err() {
        // Cleanup is idempotent; a fresh connection is valid after transport failure.
        let mut retry = Robot::connect(socket)?;
        retry.notify(
            "robot.head",
            json!({"neck_pitch":0.,"head_pitch":0.,"head_yaw":0.,"head_roll":0.}),
        )?;
        retry.call("robot.stop", json!({}))?;
    }
    Ok(())
}
