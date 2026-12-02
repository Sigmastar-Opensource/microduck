use crate::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElementType {
    U8,
    I8,
    I16,
    U16,
    I32,
    F32,
}
impl ElementType {
    pub fn bytes(self) -> usize {
        match self {
            Self::U8 | Self::I8 => 1,
            Self::I16 | Self::U16 => 2,
            Self::I32 | Self::F32 => 4,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    Nhwc,
    Nchw,
}

/// Storage geometry is distinct from the logical shape: each innermost row may have padding.
#[derive(Debug, Clone)]
pub struct TensorDesc {
    pub name: String,
    pub shape: Vec<usize>,
    pub element_type: ElementType,
    pub layout: Layout,
    pub stride: usize,
    pub capacity: usize,
    /// Vendor metadata; integer data is never silently dequantized.
    pub scale: f32,
    pub zero_point: i64,
    rows: usize,
    row_bytes: usize,
    elements: usize,
}
impl TensorDesc {
    #[cfg(any(feature = "ipu", test))]
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn checked(
        name: String,
        shape: Vec<usize>,
        element_type: ElementType,
        layout: Layout,
        stride: usize,
        capacity: usize,
        buffer_size: usize,
        scale: f32,
        zero_point: i64,
    ) -> Result<Self> {
        let invalid = || {
            Error::Invalid(format!(
                "invalid tensor geometry for {name}: {shape:?}, stride {stride}, capacity {capacity}"
            ))
        };
        if shape.is_empty() || shape.len() > 10 || shape.contains(&0) {
            return Err(invalid());
        }
        let elements = shape
            .iter()
            .try_fold(1usize, |a, b| a.checked_mul(*b))
            .ok_or_else(invalid)?;
        let columns = *shape.last().unwrap();
        let rows = elements / columns;
        let row_bytes = columns
            .checked_mul(element_type.bytes())
            .ok_or_else(invalid)?;
        let stride = if stride == 0 { row_bytes } else { stride };
        let span = (rows - 1)
            .checked_mul(stride)
            .and_then(|n| n.checked_add(row_bytes))
            .ok_or_else(invalid)?;
        if stride < row_bytes
            || !stride.is_multiple_of(element_type.bytes())
            || capacity < span
            || buffer_size < span
            || capacity > u32::MAX as usize
            || capacity > isize::MAX as usize
        {
            return Err(invalid());
        }
        Ok(Self {
            name,
            shape,
            element_type,
            layout,
            stride,
            capacity,
            scale,
            zero_point,
            rows,
            row_bytes,
            elements,
        })
    }
    pub fn elements(&self) -> usize {
        self.elements
    }
    pub fn logical_bytes(&self) -> usize {
        self.elements * self.element_type.bytes()
    }
    pub fn check<T: Element>(&self, len: usize) -> Result<()> {
        if self.element_type != T::TYPE || self.elements != len {
            return Err(Error::Invalid(format!(
                "tensor {} expects {:?} {:?} ({} elements), got {:?} ({len} elements)",
                self.name,
                self.element_type,
                self.shape,
                self.elements,
                T::TYPE
            )));
        }
        Ok(())
    }
    #[cfg(any(feature = "ipu", test))]
    pub(crate) fn write<T: Element>(&self, storage: &mut [u8], values: &[T]) -> Result<()> {
        self.check::<T>(values.len())?;
        if storage.len() < self.capacity {
            return Err(Error::Invalid("short tensor storage".into()));
        }
        storage.fill(0);
        let columns = self.row_bytes / T::TYPE.bytes();
        for (row, values) in values.chunks_exact(columns).enumerate() {
            for (i, value) in values.iter().enumerate() {
                value.encode(
                    &mut storage[row * self.stride + i * T::TYPE.bytes()..][..T::TYPE.bytes()],
                );
            }
        }
        Ok(())
    }
    pub(crate) fn read<T: Element>(&self, storage: &[u8], out: &mut [T]) -> Result<()> {
        self.check::<T>(out.len())?;
        if storage.len() < self.capacity {
            return Err(Error::Invalid("short tensor storage".into()));
        }
        let columns = self.row_bytes / T::TYPE.bytes();
        for row in 0..self.rows {
            for i in 0..columns {
                out[row * columns + i] = T::decode(
                    &storage[row * self.stride + i * T::TYPE.bytes()..][..T::TYPE.bytes()],
                );
            }
        }
        Ok(())
    }
}

mod sealed {
    pub trait Sealed {}
}
/// Only primitive tensor element types implement this trait. Native endian matches the local SDK.
pub trait Element: sealed::Sealed + Copy + Default {
    const TYPE: ElementType;
    #[doc(hidden)]
    fn encode(self, out: &mut [u8]);
    #[doc(hidden)]
    fn decode(bytes: &[u8]) -> Self;
}
macro_rules! element {
    ($t:ty, $variant:ident) => {
        impl sealed::Sealed for $t {}
        impl Element for $t {
            const TYPE: ElementType = ElementType::$variant;
            fn encode(self, out: &mut [u8]) {
                out.copy_from_slice(&self.to_ne_bytes());
            }
            fn decode(bytes: &[u8]) -> Self {
                Self::from_ne_bytes(bytes.try_into().unwrap())
            }
        }
    };
}
element!(f32, F32);
element!(i16, I16);
element!(u16, U16);
element!(i32, I32);
element!(i8, I8);
element!(u8, U8);

pub struct TensorView<'a> {
    pub desc: &'a TensorDesc,
    pub(crate) storage: &'a [u8],
}
impl TensorView<'_> {
    pub fn copy_to<T: Element>(&self, out: &mut [T]) -> Result<()> {
        self.desc.read(self.storage, out)
    }
    pub fn to_vec<T: Element>(&self) -> Result<Vec<T>> {
        let mut out = vec![T::default(); self.desc.elements()];
        self.copy_to(&mut out)?;
        Ok(out)
    }
    /// FP32 output only. Quantized formats require an explicit model-specific interpretation.
    pub fn to_f32_vec(&self) -> Result<Vec<f32>> {
        self.to_vec()
    }
    /// Includes padding. Use typed copies for logical elements.
    pub fn storage(&self) -> &[u8] {
        self.storage
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn desc(stride: usize, capacity: usize) -> Result<TensorDesc> {
        TensorDesc::checked(
            "y".into(),
            vec![2, 2],
            ElementType::I16,
            Layout::Nhwc,
            stride,
            capacity,
            capacity,
            1.0,
            0,
        )
    }
    #[test]
    fn signed_context_and_padding_roundtrip() {
        let d = desc(8, 16).unwrap();
        let mut storage = [0xff; 16];
        d.write(&mut storage, &[-1i16, 0, 12, 196]).unwrap();
        assert_eq!(&storage[4..8], &[0; 4]);
        let mut out = [0i16; 4];
        d.read(&storage, &mut out).unwrap();
        assert_eq!(out, [-1, 0, 12, 196]);
        assert!(d.write(&mut storage, &[0f32; 4]).is_err());
        assert!(d.write(&mut storage, &[0i16; 3]).is_err());
    }
    #[test]
    fn malformed_geometry_is_rejected() {
        assert!(desc(2, 16).is_err());
        assert!(desc(5, 16).is_err());
        assert!(desc(8, 11).is_err());
        assert!(
            TensorDesc::checked(
                "bad".into(),
                vec![usize::MAX, 2],
                ElementType::F32,
                Layout::Nhwc,
                0,
                64,
                64,
                1.0,
                0
            )
            .is_err()
        );
    }
}
