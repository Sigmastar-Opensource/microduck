//! `sgs-mediad`: the D2 MJPEG snapshot command.
//!
//! One fixed pipeline — sensor PAD2, VIF -> ISP -> SCL -> VENC(JPEG), 1920x1080@30 q75 — and one
//! HTTP endpoint, `GET /`, that streams `multipart/x-mixed-replace` to a browser. The only knobs
//! are which IQ bin to load and which port to listen on.

use anyhow::{Context, Result};
use clap::Parser;
use sgs_mediad::{Capture, Latest, Server};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// The IQ bin the package ships; see `docs/design/sgs-mediad.md`.
const DEFAULT_IQBIN: &str = "/customer/microduck/etc/iqfile/gc2053_2M30fps.bin";
const DEFAULT_PORT: u16 = 8080;
/// The interval the main thread wakes at to notice a capture thread that stopped on its own.
const IDLE_POLL: Duration = Duration::from_millis(200);

#[derive(Parser)]
#[command(about = "D2 JPEG snapshot: sensor PAD2 -> VIF -> ISP -> SCL -> VENC(JPEG) over MJPEG")]
struct Args {
    /// IQ bin loaded once the ISP is running.
    #[arg(long, default_value = DEFAULT_IQBIN)]
    iqbin: PathBuf,
    /// HTTP MJPEG port, bound on 0.0.0.0.
    #[arg(long, default_value_t = DEFAULT_PORT)]
    port: u16,
}

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();
    let args = Args::parse();

    // Bind before the pipeline starts: a port already in use fails here, not after MI resources
    // have been acquired and then have to be unwound.
    let listener = TcpListener::bind(("0.0.0.0", args.port))
        .with_context(|| format!("bind 0.0.0.0:{}", args.port))?;
    tracing::info!(
        "HTTP MJPEG listening on {} (GET /)",
        listener.local_addr().context("listener address")?
    );

    let latest = Latest::default();
    let stop = Arc::new(AtomicBool::new(false));
    for signal in [signal_hook::consts::SIGINT, signal_hook::consts::SIGTERM] {
        signal_hook::flag::register(signal, Arc::clone(&stop))?;
    }

    let mut server = Server::start(listener, latest.clone())?;
    let mut capture = Capture::start(Some(args.iqbin.clone()), latest.clone(), stop.clone())?;
    tracing::info!(
        "open http://<board-ip>:{}/ in a browser; Ctrl+C to exit",
        args.port
    );

    while !stop.load(Ordering::Acquire) && !latest.closed() && !capture.finished() {
        std::thread::sleep(IDLE_POLL);
    }

    // Wake every listener first, then drain the capture thread, then stop accepting. Doing it in
    // the other order is a client that blocks on a frame that will never come.
    latest.close();
    capture.join();
    server.stop();
    Ok(())
}
