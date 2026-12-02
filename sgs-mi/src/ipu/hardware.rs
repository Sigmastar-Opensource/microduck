use super::ffi::RawDesc;
use crate::{
    Error, Result, TensorDesc,
    mi::{self, Api, Sys, mi_common::MI_PHY, mi_ipu::*},
};
use std::{
    ffi::CString,
    ptr::{NonNull, null_mut},
};

impl From<mi::Status> for Error {
    fn from(status: mi::Status) -> Self {
        Self::Sdk {
            operation: status.operation.into(),
            code: status.code,
        }
    }
}

pub(super) struct Hardware {
    api: &'static Api,
    sys: Sys,
    device: bool,
    channel: Option<MI_IPU_CHN>,
    input: MI_IPU_TensorVector_t,
    output: MI_IPU_TensorVector_t,
    output_ready: bool,
    allocations: [Option<(MI_PHY, u32)>; MI_IPU_MAX_INPUT_TENSOR_CNT as usize],
}

macro_rules! call {
    ( $api:expr, $module:ident, $name:ident($($arg:expr),* $(,)?)) => {
        mi::check(stringify!($name), unsafe { ($api.$module.$name)($($arg),*) })
    };
}

fn capacity(desc: &MI_IPU_TensorDesc_t) -> u32 {
    if desc.s32AlignedBufSize > 0 {
        desc.s32AlignedBufSize as u32
    } else {
        desc.u32BufSize
    }
}

fn descriptors(raw: &[MI_IPU_TensorDesc_t], count: u32) -> Result<Vec<TensorDesc>> {
    let raw = raw
        .get(..count as usize)
        .filter(|raw| !raw.is_empty())
        .ok_or_else(|| Error::Invalid("invalid model tensor count".into()))?;
    let mut descs = Vec::new();
    for d in raw {
        let desc = RawDesc {
            name: d.name,
            rank: d.u32TensorDim,
            shape: d.u32TensorShape,
            format: d.eElmFormat,
            layout: d.eLayoutType,
            stride: d.u32InnerMostStride,
            capacity: capacity(d),
            buffer_size: d.u32BufSize,
            scale: d.fScalar,
            zero_point: d.s64ZeroPoint,
        }
        .checked()?;
        if descs
            .iter()
            .any(|other: &TensorDesc| other.name == desc.name)
        {
            return Err(Error::Invalid(format!(
                "duplicate tensor name: {}",
                desc.name
            )));
        }
        descs.push(desc);
    }
    Ok(descs)
}

impl Hardware {
    pub(super) fn open(path: CString) -> Result<(Self, Vec<TensorDesc>, Vec<TensorDesc>)> {
        let api = mi::api().map_err(Error::Invalid)?;
        let mut hw = Self {
            api,
            sys: Sys::acquire(api)?,
            device: false,
            channel: None,
            input: MI_IPU_TensorVector_t::default(),
            output: MI_IPU_TensorVector_t::default(),
            output_ready: false,
            allocations: [None; MI_IPU_MAX_INPUT_TENSOR_CNT as usize],
        };
        // The vendor signatures accept mutable strings. Give them writable, NUL-terminated storage.
        let mut path = path.into_bytes_with_nul();
        let mut info = MI_IPU_OfflineModelStaticInfo_t::default();
        call!(
            api,
            ipu,
            MI_IPU_GetOfflineModeStaticInfo(None, path.as_mut_ptr().cast(), &mut info)
        )?;
        if info.eBatchMode != E_IPU_BATCH_N_BUF_MODE {
            return Err(Error::Invalid(
                "only N-buffer batch-1 models are supported".into(),
            ));
        }
        let mut device = MI_IPU_DevAttr_t {
            u32MaxVariableBufSize: info.u32VariableBufferSize,
            ..Default::default()
        };
        call!(
            api,
            ipu,
            MI_IPU_CreateDevice(&mut device, None, null_mut(), 0)
        )?;
        hw.device = true;
        let mut attr = MI_IPUChnAttr_t {
            u32OutputBufDepth: 1,
            u32BatchMax: 1,
            ..Default::default()
        };
        let mut channel = 0;
        call!(
            api,
            ipu,
            MI_IPU_CreateCHN(&mut channel, &mut attr, None, path.as_mut_ptr().cast())
        )?;
        hw.channel = Some(channel);
        let mut desc = MI_IPU_SubNet_InputOutputDesc_t::default();
        call!(api, ipu, MI_IPU_GetInOutTensorDesc(channel, &mut desc))?;
        let inputs = descriptors(&desc.astMI_InputTensorDescs, desc.u32InputTensorCount)?;
        let outputs = descriptors(&desc.astMI_OutputTensorDescs, desc.u32OutputTensorCount)?;
        hw.input.u32TensorCount = desc.u32InputTensorCount;
        for (i, d) in inputs.iter().enumerate() {
            let size = u32::try_from(d.capacity)
                .ok()
                .and_then(|n| n.checked_add(63))
                .map(|n| n & !63)
                .filter(|&n| n != 0 && n as usize <= isize::MAX as usize)
                .ok_or_else(|| Error::Invalid("invalid input capacity".into()))?;
            let tensor = &mut hw.input.astArrayTensors[i];
            call!(
                api,
                sys,
                MI_SYS_MMA_Alloc(0, null_mut(), size, &mut tensor.phyTensorAddr[0])
            )?;
            let physical = tensor.phyTensorAddr[0];
            hw.allocations[i] = Some((physical, size));
            let mut address = null_mut();
            call!(api, sys, MI_SYS_Mmap(physical, size, &mut address, 1))?;
            let address = NonNull::new(address)
                .ok_or_else(|| Error::Invalid("MI_SYS_Mmap returned null".into()))?;
            tensor.ptTensorData[0] = address.as_ptr();
            // The cached mapping spans complete cache lines.
            unsafe { address.as_ptr().cast::<u8>().write_bytes(0, size as usize) };
        }
        Ok((hw, inputs, outputs))
    }

    pub(super) fn input(&mut self, i: usize) -> &mut [u8] {
        let (_, size) = self.allocations[i].expect("input allocation");
        // The mapping is owned by this model and stays valid until close.
        unsafe {
            std::slice::from_raw_parts_mut(
                self.input.astArrayTensors[i].ptTensorData[0].cast(),
                size as usize,
            )
        }
    }

    pub(super) fn flush_input(&self, i: usize) -> Result<()> {
        let (_, size) = self.allocations[i].expect("input allocation");
        call!(
            self.api,
            sys,
            MI_SYS_FlushInvCache(self.input.astArrayTensors[i].ptTensorData[0], size)
        )?;
        Ok(())
    }

    pub(super) fn run(&mut self, outputs: &[TensorDesc]) -> Result<()> {
        if self.output_ready {
            return Err(Error::Invalid(
                "previous output vector is still acquired".into(),
            ));
        }
        let channel = self.channel.expect("open model");
        call!(
            self.api,
            ipu,
            MI_IPU_GetOutputTensors(channel, &mut self.output)
        )?;
        self.output_ready = true;
        let result = (|| {
            if self.output.u32TensorCount as usize != outputs.len() {
                return Err(Error::Invalid("unexpected output tensor count".into()));
            }
            call!(
                self.api,
                ipu,
                MI_IPU_Invoke(channel, &mut self.input, &mut self.output)
            )?;
            for (i, desc) in outputs.iter().enumerate() {
                let address = self.output.astArrayTensors[i].ptTensorData[0];
                if address.is_null() || desc.capacity > isize::MAX as usize {
                    return Err(Error::Invalid("invalid output tensor mapping".into()));
                }
                call!(
                    self.api,
                    sys,
                    MI_SYS_FlushInvCache(address, desc.capacity as u32)
                )?;
            }
            Ok(())
        })();
        if result.is_err()
            && let Err(error) = self.release()
        {
            tracing::warn!(%error, "MI_IPU output release failed");
        }
        result
    }

    pub(super) fn output(&self, i: usize, size: usize) -> &[u8] {
        // A successful run checked this mapping. The Outputs guard borrows the model.
        unsafe {
            std::slice::from_raw_parts(self.output.astArrayTensors[i].ptTensorData[0].cast(), size)
        }
    }

    pub(super) fn release(&mut self) -> Result<()> {
        if std::mem::take(&mut self.output_ready) {
            call!(
                self.api,
                ipu,
                MI_IPU_PutOutputTensors(self.channel.expect("open model"), &mut self.output)
            )?;
        }
        Ok(())
    }

    pub(super) fn close(&mut self) -> Result<()> {
        let mut result = self.release();
        let mut record = |step: std::result::Result<(), mi::Status>| {
            if let Err(error) = step {
                if result.is_ok() {
                    result = Err(error.into());
                } else {
                    tracing::warn!(%error, "MI_IPU cleanup failed");
                }
            }
        };
        for (i, allocation) in self.allocations.iter_mut().enumerate() {
            if let Some((physical, size)) = allocation.take() {
                let address = self.input.astArrayTensors[i].ptTensorData[0];
                if !address.is_null() {
                    record(call!(self.api, sys, MI_SYS_Munmap(address, size)));
                }
                record(call!(self.api, sys, MI_SYS_MMA_Free(0, physical)));
            }
        }
        if let Some(channel) = self.channel.take() {
            record(call!(self.api, ipu, MI_IPU_DestroyCHN(channel)));
        }
        if std::mem::take(&mut self.device) {
            record(call!(self.api, ipu, MI_IPU_DestroyDevice()));
        }
        record(self.sys.close());
        result
    }
}

impl Drop for Hardware {
    fn drop(&mut self) {
        if let Err(error) = self.close() {
            tracing::warn!(%error, "MI_IPU cleanup failed");
        }
    }
}
