use anyhow::{Context, Result, bail, ensure};
use duck_kws::{KwsEngine, Voice, audio::Pcm16};
use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

type Packet = (u64, bool, Vec<u8>);
struct Capture {
    child: Child,
    reader: Option<JoinHandle<()>>,
    stop: Arc<AtomicBool>,
    signals: Vec<signal_hook::SigId>,
}
impl Drop for Capture {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let _ = self.child.kill();
        let _ = self.child.wait();
        if let Some(reader) = self.reader.take() {
            let _ = reader.join();
        }
        for id in self.signals.drain(..) {
            signal_hook::low_level::unregister(id);
        }
    }
}
pub(super) fn run(
    engine: &mut KwsEngine,
    voice: &mut Voice,
    device: &str,
    channel: usize,
    seconds: Option<u64>,
) -> Result<()> {
    ensure!(channel < 2, "D2 capture is stereo; channel must be 0 or 1");
    let stop = Arc::new(AtomicBool::new(false));
    let child = Command::new("arecord")
        .args([
            "-q",
            "-D",
            device,
            "-t",
            "raw",
            "-f",
            "S16_LE",
            "-r",
            "16000",
            "-c",
            "2",
            "--period-time=20000",
            "--buffer-time=80000",
            "--fatal-errors",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .context("start arecord (native 16 kHz S16_LE stereo required)")?;
    let mut capture = Capture {
        child,
        reader: None,
        stop: Arc::clone(&stop),
        signals: vec![],
    };
    for signal in [signal_hook::consts::SIGINT, signal_hook::consts::SIGTERM] {
        capture
            .signals
            .push(signal_hook::flag::register(signal, Arc::clone(&stop))?);
    }
    let mut stdout = capture.child.stdout.take().unwrap();
    // Eight 20 ms packets bound pending audio to 160 ms. Overflow invalidates old work rather
    // than joining audio across a gap. Generation updates and event emission share a lock.
    let (tx, rx) = mpsc::sync_channel::<Packet>(8);
    let epoch = Arc::new(Mutex::new(0u64));
    let reader_epoch = Arc::clone(&epoch);
    let reader_stop = Arc::clone(&stop);
    let playback = voice.playing_flag();
    capture.reader = Some(thread::spawn(move || {
        while !reader_stop.load(Ordering::Relaxed) {
            let playing_before = playback.load(Ordering::SeqCst);
            let mut bytes = vec![0u8; 1280];
            if let Err(error) = stdout.read_exact(&mut bytes) {
                if !reader_stop.load(Ordering::Relaxed) {
                    eprintln!("arecord stream ended: {error}");
                }
                break;
            }
            let mut generation = reader_epoch.lock().unwrap();
            let playing = playing_before || playback.load(Ordering::SeqCst);
            match tx.try_send((*generation, playing, bytes)) {
                Ok(()) => (),
                Err(mpsc::TrySendError::Full(_)) => {
                    *generation = generation.wrapping_add(1);
                }
                Err(mpsc::TrySendError::Disconnected(_)) => break,
            }
        }
    }));
    let started = Instant::now();
    let mut last_audio = Instant::now();
    let mut stalled = false;
    let mut applied = 0;
    let mut pcm = Pcm16::new(2, channel)?;
    let mut mono = Vec::with_capacity(320);
    while !stop.load(Ordering::Relaxed)
        && !seconds.is_some_and(|s| started.elapsed() >= Duration::from_secs(s))
    {
        let (generation, playing, bytes) = match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(packet) => packet,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if last_audio.elapsed() > Duration::from_millis(250) && !stalled {
                    voice.discontinuity(engine, "microphone stream stalled")?;
                    stalled = true;
                }
                ensure!(
                    last_audio.elapsed() < Duration::from_secs(2),
                    "microphone produced no audio for two seconds"
                );
                voice.poll(engine)?;
                continue;
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                if stop.load(Ordering::Relaxed) {
                    break;
                }
                bail!("microphone capture stopped; inspect arecord diagnostics");
            }
        };
        last_audio = Instant::now();
        stalled = false;
        if generation != *epoch.lock().unwrap() {
            continue;
        }
        if generation != applied {
            voice.discontinuity(engine, "audio queue overflow")?;
            pcm = Pcm16::new(2, channel)?;
            applied = generation;
            tracing::warn!(
                generation,
                "audio queue overflow; discarded old audio and reset KWS stream"
            );
        }
        pcm.decode(&bytes, &mut mono);
        voice.accept_guarded(engine, &mono, playing, || {
            let current = epoch.lock().unwrap();
            (*current == generation && !stop.load(Ordering::Relaxed)).then_some(current)
        })?;
    }
    // Capture's Drop stops arecord and joins the reader before engine/model cleanup.
    Ok(())
}
