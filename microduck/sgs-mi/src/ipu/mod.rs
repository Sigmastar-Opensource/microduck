#[cfg(feature = "ipu")]
mod ffi;
#[cfg(feature = "ipu")]
mod hardware;
mod model;
mod tensor;

pub use model::{Model, Outputs};
pub use tensor::{Element, ElementType, Layout, TensorDesc, TensorView};
