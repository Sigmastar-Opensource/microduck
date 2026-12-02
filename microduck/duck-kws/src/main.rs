use anyhow::{Context, Result, ensure};
use clap::{Parser, Subcommand};
use duck_kws::{KwsConfig, KwsEngine, VoiceConfig};
use std::path::PathBuf;

#[derive(Parser)]
#[command(about = "Local voice control: 小鸭 wake word, five-second keyword command window")]
struct Args {
    #[arg(long, default_value = "/customer/microduck/policies/kws")]
    model_dir: PathBuf,
    #[arg(long, default_value = "/customer/microduck/etc/kws.toml")]
    config: PathBuf,
    /// Run the full session machine without robot RPC or speaker playback.
    #[arg(long)]
    observe: bool,
    /// Validate configuration and pinyin coverage without loading models or controlling a robot.
    #[arg(long)]
    check: bool,
    /// Offline 16 kHz S16 WAV session replay; always observes, never moves the robot.
    #[arg(long)]
    wav: Option<PathBuf>,
    #[arg(long, default_value = "hw:0,0")]
    device: String,
    /// Stereo microphone channel; Mic3R is channel 1. WAV channel defaults to 0.
    #[arg(long)]
    channel: Option<usize>,
    #[arg(long)]
    seconds: Option<u64>,
    #[arg(long, default_value_t = 0.25)]
    token_threshold: f32,
    #[command(subcommand)]
    internal: Option<Internal>,
}
#[derive(Subcommand)]
enum Internal {
    #[command(hide = true)]
    Monitor {
        #[arg(long)]
        socket: PathBuf,
    },
}
#[cfg(unix)]
mod capture;

#[cfg(unix)]
fn replay(
    engine: &mut KwsEngine,
    voice: &mut duck_kws::Voice,
    path: PathBuf,
    channel: usize,
    command_window_ms: u64,
) -> Result<()> {
    let mut reader =
        hound::WavReader::open(&path).with_context(|| format!("open {}", path.display()))?;
    let spec = reader.spec();
    ensure!(
        spec.sample_rate == 16000
            && spec.bits_per_sample == 16
            && spec.sample_format == hound::SampleFormat::Int,
        "WAV must be 16 kHz signed 16-bit PCM"
    );
    ensure!(channel < spec.channels as usize, "invalid WAV channel");
    let mut mono = Vec::with_capacity(320);
    let mut count = 0usize;
    for value in reader.samples::<i16>() {
        let value = value?;
        if count % spec.channels as usize == channel {
            mono.push(value as f32 / 32768.);
        }
        count += 1;
        if count.is_multiple_of(spec.channels as usize) && mono.len() == 320 {
            voice.accept(engine, &mono, false)?;
            mono.clear();
        }
    }
    ensure!(
        count.is_multiple_of(spec.channels as usize),
        "truncated WAV frame"
    );
    voice.accept(engine, &mono, false)?;
    // Drain inference lookahead and any final armed session using explicit silence.
    for _ in 0..command_window_ms.div_ceil(20) + 50 {
        voice.accept(engine, &[0.; 320], false)?;
    }
    Ok(())
}
fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();
    let args = Args::parse();
    #[cfg(unix)]
    if let Some(Internal::Monitor { socket }) = args.internal {
        return duck_kws::monitor(&socket);
    }
    let config = VoiceConfig::load(&args.config)?;
    let mut kws = KwsConfig::new(args.model_dir);
    kws.token_threshold = args.token_threshold;
    if args.check {
        KwsEngine::validate_keywords(&kws, &config)?;
        println!(
            "{}",
            serde_json::json!({"event":"config_valid", "wake_word":config.wake_word,
            "command_window_ms":config.command_window_ms, "bindings":config.bindings.len()})
        );
        return Ok(());
    }
    let mut engine = KwsEngine::open(kws, &config)?;
    let command_window_ms = config.command_window_ms;
    #[cfg(unix)]
    {
        let mut voice = duck_kws::Voice::new(config, args.observe || args.wav.is_some(), &engine)?;
        match args.wav {
            Some(path) => replay(
                &mut engine,
                &mut voice,
                path,
                args.channel.unwrap_or(0),
                command_window_ms,
            ),
            None => capture::run(
                &mut engine,
                &mut voice,
                &args.device,
                args.channel.unwrap_or(1),
                args.seconds,
            ),
        }
    }
    #[cfg(not(unix))]
    {
        let _ = (config, engine, command_window_ms);
        anyhow::bail!("voice control requires Unix");
    }
}
