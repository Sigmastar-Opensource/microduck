//! Runtime-loaded SigmaStar MI SDK bindings and owned IPU tensor access.
pub mod ipu;
pub use ipu::{Element, ElementType, Layout, Model, Outputs, TensorDesc, TensorView};

/// The Iford JPEG snapshot pipeline.
pub mod media;

#[cfg(all(
    any(feature = "ipu", feature = "media"),
    not(all(
        target_arch = "arm",
        target_os = "linux",
        target_env = "gnu",
        target_abi = "eabihf"
    ))
))]
compile_error!("the SigmaStar MI backend requires armv7-unknown-linux-gnueabihf");

#[cfg(any(feature = "ipu", feature = "media"))]
mod mi;

/// Load and optionally initialize the bundled MI runtime without opening a pipeline.
#[cfg(any(feature = "ipu", feature = "media"))]
#[doc(hidden)]
pub fn probe(bind_only: bool) -> std::result::Result<Option<String>, String> {
    let api = mi::api()?;
    if bind_only {
        return Ok(None);
    }
    let mut sys = mi::Sys::acquire(api).map_err(|error| error.to_string())?;
    let version = mi::version(api).ok_or_else(|| "MI_SYS_GetVersion failed".to_string());
    sys.close().map_err(|error| error.to_string())?;
    version.map(Some)
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("MI_IPU SDK support is disabled; rebuild with sgs-mi/ipu")]
    SdkDisabled,
    #[error("{operation}: SDK status 0x{code:08x}")]
    Sdk { operation: String, code: i32 },
    #[error("{0}")]
    Invalid(String),
    #[error("{path}: {source}")]
    Io {
        path: String,
        source: std::io::Error,
    },
}
pub type Result<T> = std::result::Result<T, Error>;
