//! The capture thread: open the fixed pipeline, then hand each JPEG to [`crate::Latest`].
//!
//! `open` happens on the caller's thread so a pipeline that cannot start is an error the daemon
//! exits on, rather than a thread that died quietly while HTTP still answered. The resulting
//! `Camera` is `Send` and moves to the worker.

use crate::Latest;
use anyhow::{Context, Result};
use sgs_mi::media::Camera;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

const READ_TIMEOUT: Duration = Duration::from_millis(200);
/// Consecutive read failures before the worker gives up. A transient `select` interruption is not
/// one, because the bridge reports `EINTR` as "no frame yet".
const MAX_FAILURES: u32 = 5;

pub struct Capture {
    join: Option<JoinHandle<()>>,
}

impl Capture {
    pub fn start(iq: Option<PathBuf>, latest: Latest, stop: Arc<AtomicBool>) -> Result<Self> {
        let mut camera = Camera::open(iq.as_deref()).map_err(|error| anyhow::anyhow!(error))?;
        tracing::info!(
            width = sgs_mi::media::OUTPUT_WIDTH,
            height = sgs_mi::media::OUTPUT_HEIGHT,
            fps = sgs_mi::media::PIPELINE_FPS,
            quality = sgs_mi::media::JPEG_QUALITY,
            "JPEG pipeline ready"
        );
        report_nr3d(&camera);
        let join = thread::Builder::new()
            .name("sgs-mediad-capture".into())
            .spawn(move || {
                stream(&mut camera, &latest, &stop);
                if let Err(error) = camera.close() {
                    tracing::warn!(%error, "jpeg pipeline cleanup failed");
                }
            })
            .context("spawn capture thread")?;
        Ok(Self { join: Some(join) })
    }

    /// True once the worker has returned, so `main` can stop instead of serving a dead stream.
    pub fn finished(&self) -> bool {
        self.join.as_ref().is_some_and(JoinHandle::is_finished)
    }

    pub fn join(&mut self) {
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        self.join();
    }
}

/// 3DNR is fixed at LEVEL2 in the bridge; this reports what the ISP and the IQ bin did with it.
/// It logs rather than fails because the whole pipeline is already up: a bin whose NR3D node is
/// disabled is a picture the level alone is doing less for, not a camera that cannot run.
fn report_nr3d(camera: &Camera) {
    match camera.nr3d() {
        Ok(state) => {
            tracing::info!(
                level = state.level,
                iq_enabled = ?state.iq_enabled,
                iq_manual = state.iq_manual,
                "3DNR"
            );
            if state.level_only() {
                tracing::warn!(
                    level = state.level,
                    "the IQ bin does not enable 3DNR; the level runs on the algorithm's default \
                     noise model, so the picture can look unchanged — retune the bin to fix it"
                );
            }
        }
        Err(error) => tracing::warn!(%error, "3DNR state unavailable"),
    }
}

fn stream(camera: &mut Camera, latest: &Latest, stop: &AtomicBool) {
    let mut failures = 0u32;
    while !stop.load(Ordering::Acquire) && !latest.closed() {
        match camera.next_jpeg(READ_TIMEOUT) {
            Ok(Some(frame)) => {
                failures = 0;
                latest.publish(frame.bytes);
            }
            Ok(None) => {}
            Err(error) => {
                failures += 1;
                tracing::error!(%error, failures, "encoder read failed");
                if failures >= MAX_FAILURES {
                    break;
                }
                thread::sleep(Duration::from_millis(200));
            }
        }
    }
    tracing::info!("capture stopped");
}
