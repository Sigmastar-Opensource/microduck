//! Iford JPEG snapshot pipeline: sensor PAD2 -> VIF -> ISP -> SCL -> VENC(JPEG).
//!
//! The pipeline is fixed by the board — PAD2 with `gc2053_mipi.ko` already loaded,
//! 1920x1080@30, JPEG q75, 3DNR at LEVEL2 — so the only thing [`Camera::open`] is told is which IQ
//! bin to load. `Camera::open` starts the pipeline; [`Camera::next_jpeg`] waits for the next encoded
//! frame, and [`Camera::nr3d`] reports what the channel and the bin ended up with.
//!
//! MI_SYS is reference counted and may be entered by more than one process or more than once in
//! a process (the IPU and media backends share the same guard). The device and channel ids are
//! not: ISP 0/0, SCL 0/0 and VENC JPEG 8/0 are exclusive, so only one `Camera` may be live at a
//! time. A second one fails loudly at `open`.

#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct Error(pub String);
pub type Result<T> = std::result::Result<T, Error>;

/// The geometry the fixed pipeline produces.
pub const OUTPUT_WIDTH: u32 = 1920;
pub const OUTPUT_HEIGHT: u32 = 1080;
pub const PIPELINE_FPS: u32 = 30;
pub const JPEG_QUALITY: u32 = 75;
/// 3DNR is on at LEVEL2. This value is checked against the Iford ISP ABI.
pub const NR3D_LEVEL: u32 = 2;

/// What the ISP channel and the IQ bin ended up with, reported by [`Camera::nr3d`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Nr3dState {
    /// The level the channel is running at; equal to [`NR3D_LEVEL`] once `open` returned.
    pub level: u32,
    /// Whether the IQ bin's NR3D node is enabled. `None` means the bin has no such node to read.
    pub iq_enabled: Option<bool>,
    /// Whether the bin selects its own NR3D parameters over the automatic table.
    pub iq_manual: bool,
}

impl Nr3dState {
    /// True when the level is the only thing turning 3DNR on, so the picture may not have changed:
    /// the noise model then comes from the algorithm's defaults rather than this sensor's tuning.
    pub fn level_only(self) -> bool {
        self.level > 0 && self.iq_enabled != Some(true)
    }
}

/// A complete JPEG frame copied out of the encoder.
#[derive(Debug, Clone)]
pub struct JpegFrame {
    pub bytes: Vec<u8>,
    /// MI PTS, preserved without claiming it is the sensor exposure timestamp.
    pub pts_us: u64,
    pub width: u32,
    pub height: u32,
}

#[cfg(feature = "media")]
mod camera;
#[cfg(feature = "media")]
pub use camera::Camera;

#[cfg(not(feature = "media"))]
pub struct Camera;

#[cfg(not(feature = "media"))]
impl Camera {
    /// Without the SDK build the daemon still compiles and its HTTP side is testable; only the
    /// hardware path is unavailable, and it says so rather than failing at some later step.
    pub fn open(_iq: Option<&std::path::Path>) -> Result<Self> {
        Err(Error(
            "build with sgs-mi/media to use the Iford JPEG pipeline".into(),
        ))
    }
    pub fn next_jpeg(&mut self, _timeout: std::time::Duration) -> Result<Option<JpegFrame>> {
        Err(Error(
            "build with sgs-mi/media to use the Iford JPEG pipeline".into(),
        ))
    }
    pub fn nr3d(&self) -> Result<Nr3dState> {
        Err(Error(
            "build with sgs-mi/media to use the Iford JPEG pipeline".into(),
        ))
    }
    pub fn close(self) -> Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The one thing that can make this change look like it did nothing: a level the ISP took while
    /// the bin leaves NR3D disabled, so the picture changes only as far as the algorithm's defaults.
    #[test]
    fn a_level_without_the_bin_says_so() {
        let at = |iq_enabled| Nr3dState {
            level: NR3D_LEVEL,
            iq_enabled,
            iq_manual: false,
        };
        assert!(!at(Some(true)).level_only());
        assert!(at(Some(false)).level_only());
        assert!(at(None).level_only());
        // A level of zero is 3DNR off, which the bin cannot change.
        assert!(
            !Nr3dState {
                level: 0,
                iq_enabled: Some(false),
                iq_manual: false,
            }
            .level_only()
        );
    }

    /// The SDK id and the number the daemon logs have to stay the same value.
    #[test]
    fn the_level_is_level2() {
        assert_eq!(NR3D_LEVEL, 2);
    }
}
