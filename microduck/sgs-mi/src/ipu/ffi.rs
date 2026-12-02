use crate::{ElementType, Error, Layout, Result, TensorDesc};
use std::ffi::c_char;

pub(crate) struct RawDesc {
    pub(super) name: [c_char; 256],
    pub(super) rank: u32,
    pub(super) shape: [u32; 10],
    pub(super) format: u32,
    pub(super) layout: u32,
    pub(super) stride: u32,
    pub(super) capacity: u32,
    pub(super) buffer_size: u32,
    pub(super) scale: f32,
    pub(super) zero_point: i64,
}
impl RawDesc {
    pub fn checked(self) -> Result<TensorDesc> {
        let name: Vec<_> = self
            .name
            .iter()
            .take_while(|c| **c != 0)
            .map(|c| *c as u8)
            .collect();
        let name = String::from_utf8(name)
            .map_err(|_| Error::Invalid("tensor name is not UTF-8".into()))?;
        let element_type = match self.format {
            0 => ElementType::U8,
            2 => ElementType::I16,
            3 => ElementType::I32,
            4 => ElementType::I8,
            5 => ElementType::F32,
            11 => ElementType::U16,
            n => {
                return Err(Error::Invalid(format!(
                    "tensor {name}: unsupported element format {n}"
                )));
            }
        };
        let layout = match self.layout {
            0 => Layout::Nhwc,
            1 => Layout::Nchw,
            n => {
                return Err(Error::Invalid(format!(
                    "tensor {name}: unsupported layout {n}"
                )));
            }
        };
        let shape = self
            .shape
            .get(..self.rank as usize)
            .ok_or_else(|| Error::Invalid("invalid tensor rank".into()))?;
        TensorDesc::checked(
            name,
            shape.iter().map(|v| *v as usize).collect(),
            element_type,
            layout,
            self.stride as usize,
            self.capacity as usize,
            self.buffer_size as usize,
            self.scale,
            self.zero_point,
        )
    }
}
