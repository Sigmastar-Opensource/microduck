use std::marker::PhantomData;
use std::path::Path;
use std::rc::Rc;

#[cfg(feature = "ipu")]
use super::hardware::Hardware;
use crate::{Element, Error, Result, TensorDesc, TensorView};

/// One owned MI_SYS/device/channel lifetime. Intentionally neither Send nor Sync:
/// create and use it inside the inference thread until cross-thread SDK semantics are verified.
pub struct Model {
    #[cfg(feature = "ipu")]
    handle: Option<Hardware>,
    inputs: Vec<TensorDesc>,
    outputs: Vec<TensorDesc>,
    written: Vec<bool>,
    failed: bool,
    _thread: PhantomData<Rc<()>>,
}
impl Model {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        #[cfg(not(feature = "ipu"))]
        {
            let _ = path;
            Err(Error::SdkDisabled)
        }
        #[cfg(feature = "ipu")]
        {
            use std::ffi::CString;
            use std::os::unix::ffi::OsStrExt;
            fn cpath(path: &Path) -> Result<CString> {
                CString::new(path.as_os_str().as_bytes())
                    .map_err(|_| Error::Invalid("path contains NUL".into()))
            }
            let path = path.as_ref();
            let metadata = std::fs::metadata(path).map_err(|source| Error::Io {
                path: path.display().to_string(),
                source,
            })?;
            if !metadata.is_file() {
                return Err(Error::Invalid(format!(
                    "not a model file: {}",
                    path.display()
                )));
            }
            let (hardware, inputs, outputs) = Hardware::open(cpath(path)?)?;
            Ok(Self {
                handle: Some(hardware),
                written: vec![false; inputs.len()],
                inputs,
                outputs,
                failed: false,
                _thread: PhantomData,
            })
        }
    }
    pub fn inputs(&self) -> &[TensorDesc] {
        &self.inputs
    }
    pub fn outputs(&self) -> &[TensorDesc] {
        &self.outputs
    }
    pub fn input_index(&self, name: &str) -> Result<usize> {
        index(&self.inputs, name)
    }
    pub fn output_index(&self, name: &str) -> Result<usize> {
        index(&self.outputs, name)
    }
    pub fn write_named<T: Element>(&mut self, name: &str, values: &[T]) -> Result<()> {
        let i = self.input_index(name)?;
        self.write_input(i, values)
    }
    pub fn write_input<T: Element>(&mut self, i: usize, values: &[T]) -> Result<()> {
        let d = self
            .inputs
            .get(i)
            .ok_or_else(|| Error::Invalid(format!("input index {i} out of range")))?;
        d.check::<T>(values.len())?;
        if self.failed {
            return Err(Error::Invalid(
                "model failed; close and reopen before reuse".into(),
            ));
        }
        #[cfg(not(feature = "ipu"))]
        {
            Err(Error::SdkDisabled)
        }
        #[cfg(feature = "ipu")]
        {
            let hardware = self.handle.as_mut().expect("open model");
            d.write(&mut hardware.input(i)[..d.capacity], values)?;
            if let Err(error) = hardware.flush_input(i) {
                self.failed = true;
                return Err(error);
            }
            self.written[i] = true;
            Ok(())
        }
    }
    pub fn run(&mut self) -> Result<Outputs<'_>> {
        if self.failed {
            return Err(Error::Invalid(
                "model failed; close and reopen before reuse".into(),
            ));
        }
        if let Some(i) = self.written.iter().position(|ready| !ready) {
            return Err(Error::Invalid(format!(
                "input {} must be written before each run",
                self.inputs[i].name
            )));
        }
        #[cfg(not(feature = "ipu"))]
        {
            Err(Error::SdkDisabled)
        }
        #[cfg(feature = "ipu")]
        {
            self.written.fill(false);
            if let Err(error) = self.handle.as_mut().expect("open model").run(&self.outputs) {
                self.failed = true;
                return Err(error);
            }
            Ok(Outputs {
                model: self,
                released: false,
            })
        }
    }
    pub fn close(mut self) -> Result<()> {
        self.close_inner()
    }
    fn close_inner(&mut self) -> Result<()> {
        #[cfg(feature = "ipu")]
        if let Some(mut hardware) = self.handle.take() {
            hardware.close()?;
        }
        Ok(())
    }
}
fn index(descs: &[TensorDesc], name: &str) -> Result<usize> {
    descs
        .iter()
        .position(|d| d.name == name)
        .ok_or_else(|| Error::Invalid(format!("missing tensor {name}")))
}
impl Drop for Model {
    fn drop(&mut self) {
        if let Err(error) = self.close_inner() {
            tracing::warn!(%error, "MI_IPU cleanup failed");
        }
    }
}

/// Borrowed SDK output vector. Call finish() to observe SDK release errors explicitly.
pub struct Outputs<'a> {
    model: &'a mut Model,
    released: bool,
}
impl Outputs<'_> {
    pub fn tensor(&self, i: usize) -> Result<TensorView<'_>> {
        let desc = self
            .model
            .outputs
            .get(i)
            .ok_or_else(|| Error::Invalid(format!("output index {i} out of range")))?;
        #[cfg(not(feature = "ipu"))]
        {
            let _ = desc;
            Err(Error::SdkDisabled)
        }
        #[cfg(feature = "ipu")]
        {
            let storage = self
                .model
                .handle
                .as_ref()
                .expect("open model")
                .output(i, desc.capacity);
            Ok(TensorView { desc, storage })
        }
    }
    pub fn named(&self, name: &str) -> Result<TensorView<'_>> {
        self.tensor(self.model.output_index(name)?)
    }
    pub fn finish(mut self) -> Result<()> {
        self.release()
    }
    fn release(&mut self) -> Result<()> {
        if self.released {
            return Ok(());
        }
        self.released = true;
        #[cfg(feature = "ipu")]
        {
            if let Err(error) = self.model.handle.as_mut().expect("open model").release() {
                self.model.failed = true;
                return Err(error);
            }
        }
        Ok(())
    }
}
impl Drop for Outputs<'_> {
    fn drop(&mut self) {
        if let Err(error) = self.release() {
            tracing::warn!(%error, "MI_IPU output release failed");
        }
    }
}
