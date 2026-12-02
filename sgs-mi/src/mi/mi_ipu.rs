//! Bindings for `libmi_ipu.so`.
// ABI declarations generated with bindgen 0.66.1 from the Iford SDK for ARMv7 hard-float.

use super::mi_common::*;

pub(super) const SONAME: &str = "libmi_ipu.so";
pub const MI_IPU_MAX_INPUT_TENSOR_CNT: u32 = 60;
pub const MI_IPU_MAX_OUTPUT_TENSOR_CNT: u32 = 60;

pub type MI_IPU_CHN = MI_U32;
pub type SerializedReadFunc = ::std::option::Option<
    unsafe extern "C" fn(
        dst_buf: *mut ::std::os::raw::c_void,
        offset: ::std::os::raw::c_int,
        size: ::std::os::raw::c_int,
        ctx: *mut ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int,
>;
pub const MI_IPU_FORMAT_U8: MI_IPU_ELEMENT_FORMAT = 0;
pub const MI_IPU_FORMAT_NV12: MI_IPU_ELEMENT_FORMAT = 1;
pub const MI_IPU_FORMAT_INT16: MI_IPU_ELEMENT_FORMAT = 2;
pub const MI_IPU_FORMAT_INT32: MI_IPU_ELEMENT_FORMAT = 3;
pub const MI_IPU_FORMAT_INT8: MI_IPU_ELEMENT_FORMAT = 4;
pub const MI_IPU_FORMAT_FP32: MI_IPU_ELEMENT_FORMAT = 5;
pub const MI_IPU_FORMAT_RESERVED: MI_IPU_ELEMENT_FORMAT = 6;
pub const MI_IPU_FORMAT_ARGB8888: MI_IPU_ELEMENT_FORMAT = 7;
pub const MI_IPU_FORMAT_ABGR8888: MI_IPU_ELEMENT_FORMAT = 8;
pub const MI_IPU_FORMAT_GRAY: MI_IPU_ELEMENT_FORMAT = 9;
pub const MI_IPU_FORMAT_COMPLEX64: MI_IPU_ELEMENT_FORMAT = 10;
pub const MI_IPU_FORMAT_UINT16: MI_IPU_ELEMENT_FORMAT = 11;
pub const MI_IPU_FORMAT_UNKNOWN: MI_IPU_ELEMENT_FORMAT = 255;
pub type MI_IPU_ELEMENT_FORMAT = ::std::os::raw::c_uint;
pub const E_IPU_BATCH_N_BUF_MODE: MI_IPU_BatchMode_e = 0;
pub const E_IPU_BATCH_ONE_BUF_MODE: MI_IPU_BatchMode_e = 1;
pub type MI_IPU_BatchMode_e = ::std::os::raw::c_uint;
pub const E_IPU_LAYOUT_TYPE_NHWC: MI_IPU_LayoutType_e = 0;
pub const E_IPU_LAYOUT_TYPE_NCHW: MI_IPU_LayoutType_e = 1;
pub type MI_IPU_LayoutType_e = ::std::os::raw::c_uint;
pub const E_IPU_IPU_WORK_MODE_SINGLECORE: MI_IPU_IpuWorkMode_e = 0;
pub const E_IPU_IPU_WORK_MODE_MULTICORE: MI_IPU_IpuWorkMode_e = 1;
pub type MI_IPU_IpuWorkMode_e = ::std::os::raw::c_uint;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MI_IPU_TensorDesc_s {
    pub u32TensorDim: MI_U32,
    pub eElmFormat: MI_IPU_ELEMENT_FORMAT,
    pub u32TensorShape: [MI_U32; 10usize],
    pub name: [::std::os::raw::c_char; 256usize],
    pub u32InnerMostStride: MI_U32,
    pub fScalar: MI_FLOAT,
    pub s64ZeroPoint: MI_S64,
    pub s32AlignedBufSize: MI_S32,
    pub u32BufSize: MI_U32,
    pub u32InputWidthAlignment: MI_U32,
    pub u32InputHeightAlignment: MI_U32,
    pub eLayoutType: MI_IPU_LayoutType_e,
    pub au32Reserve: [MI_U32; 4usize],
}
const _: () = {
    assert!(::std::mem::size_of::<MI_IPU_TensorDesc_s>() == 360);
    assert!(::std::mem::align_of::<MI_IPU_TensorDesc_s>() == 8);
    assert!(::std::mem::offset_of!(MI_IPU_TensorDesc_s, u32TensorDim) == 0);
    assert!(::std::mem::offset_of!(MI_IPU_TensorDesc_s, eElmFormat) == 4);
    assert!(::std::mem::offset_of!(MI_IPU_TensorDesc_s, u32TensorShape) == 8);
    assert!(::std::mem::offset_of!(MI_IPU_TensorDesc_s, name) == 48);
    assert!(::std::mem::offset_of!(MI_IPU_TensorDesc_s, u32InnerMostStride) == 304);
    assert!(::std::mem::offset_of!(MI_IPU_TensorDesc_s, fScalar) == 308);
    assert!(::std::mem::offset_of!(MI_IPU_TensorDesc_s, s64ZeroPoint) == 312);
    assert!(::std::mem::offset_of!(MI_IPU_TensorDesc_s, s32AlignedBufSize) == 320);
    assert!(::std::mem::offset_of!(MI_IPU_TensorDesc_s, u32BufSize) == 324);
    assert!(::std::mem::offset_of!(MI_IPU_TensorDesc_s, u32InputWidthAlignment) == 328);
    assert!(::std::mem::offset_of!(MI_IPU_TensorDesc_s, u32InputHeightAlignment) == 332);
    assert!(::std::mem::offset_of!(MI_IPU_TensorDesc_s, eLayoutType) == 336);
    assert!(::std::mem::offset_of!(MI_IPU_TensorDesc_s, au32Reserve) == 340);
};
impl Default for MI_IPU_TensorDesc_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_IPU_TensorDesc_t = MI_IPU_TensorDesc_s;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MI_IPU_SubNet_InputOutputDesc_s {
    pub u32InputTensorCount: MI_U32,
    pub u32OutputTensorCount: MI_U32,
    pub astMI_InputTensorDescs: [MI_IPU_TensorDesc_t; 60usize],
    pub astMI_OutputTensorDescs: [MI_IPU_TensorDesc_t; 60usize],
}
const _: () = {
    assert!(::std::mem::size_of::<MI_IPU_SubNet_InputOutputDesc_s>() == 43208);
    assert!(::std::mem::align_of::<MI_IPU_SubNet_InputOutputDesc_s>() == 8);
    assert!(::std::mem::offset_of!(MI_IPU_SubNet_InputOutputDesc_s, u32InputTensorCount) == 0);
    assert!(::std::mem::offset_of!(MI_IPU_SubNet_InputOutputDesc_s, u32OutputTensorCount) == 4);
    assert!(::std::mem::offset_of!(MI_IPU_SubNet_InputOutputDesc_s, astMI_InputTensorDescs) == 8);
    assert!(
        ::std::mem::offset_of!(MI_IPU_SubNet_InputOutputDesc_s, astMI_OutputTensorDescs) == 21608
    );
};
impl Default for MI_IPU_SubNet_InputOutputDesc_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_IPU_SubNet_InputOutputDesc_t = MI_IPU_SubNet_InputOutputDesc_s;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MI_IPU_Tensor_s {
    pub ptTensorData: [*mut ::std::os::raw::c_void; 2usize],
    pub phyTensorAddr: [MI_PHY; 2usize],
}
const _: () = {
    assert!(::std::mem::size_of::<MI_IPU_Tensor_s>() == 24);
    assert!(::std::mem::align_of::<MI_IPU_Tensor_s>() == 8);
    assert!(::std::mem::offset_of!(MI_IPU_Tensor_s, ptTensorData) == 0);
    assert!(::std::mem::offset_of!(MI_IPU_Tensor_s, phyTensorAddr) == 8);
};
impl Default for MI_IPU_Tensor_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_IPU_Tensor_t = MI_IPU_Tensor_s;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MI_IPU_TensorVector_s {
    pub u32TensorCount: MI_U32,
    pub astArrayTensors: [MI_IPU_Tensor_t; 60usize],
}
const _: () = {
    assert!(::std::mem::size_of::<MI_IPU_TensorVector_s>() == 1448);
    assert!(::std::mem::align_of::<MI_IPU_TensorVector_s>() == 8);
    assert!(::std::mem::offset_of!(MI_IPU_TensorVector_s, u32TensorCount) == 0);
    assert!(::std::mem::offset_of!(MI_IPU_TensorVector_s, astArrayTensors) == 8);
};
impl Default for MI_IPU_TensorVector_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_IPU_TensorVector_t = MI_IPU_TensorVector_s;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct MI_IPU_DevAttr_s {
    pub u32MaxVariableBufSize: MI_U32,
    pub u32YUV420_W_Pitch_Alignment: MI_U32,
    pub u32YUV420_H_Pitch_Alignment: MI_U32,
    pub u32XRGB_W_Pitch_Alignment: MI_U32,
    pub u32VariableGroup: MI_U32,
    pub u32CoreMask: MI_U32,
    pub au32Reserve: [MI_U32; 6usize],
}
const _: () = {
    assert!(::std::mem::size_of::<MI_IPU_DevAttr_s>() == 48);
    assert!(::std::mem::align_of::<MI_IPU_DevAttr_s>() == 4);
    assert!(::std::mem::offset_of!(MI_IPU_DevAttr_s, u32MaxVariableBufSize) == 0);
    assert!(::std::mem::offset_of!(MI_IPU_DevAttr_s, u32YUV420_W_Pitch_Alignment) == 4);
    assert!(::std::mem::offset_of!(MI_IPU_DevAttr_s, u32YUV420_H_Pitch_Alignment) == 8);
    assert!(::std::mem::offset_of!(MI_IPU_DevAttr_s, u32XRGB_W_Pitch_Alignment) == 12);
    assert!(::std::mem::offset_of!(MI_IPU_DevAttr_s, u32VariableGroup) == 16);
    assert!(::std::mem::offset_of!(MI_IPU_DevAttr_s, u32CoreMask) == 20);
    assert!(::std::mem::offset_of!(MI_IPU_DevAttr_s, au32Reserve) == 24);
};
pub type MI_IPU_DevAttr_t = MI_IPU_DevAttr_s;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct MI_IPUChnAttr_s {
    pub u32SubNetId: MI_U32,
    pub u32OutputBufDepth: MI_U32,
    pub u32InputBufDepth: MI_U32,
    pub u32BatchMax: MI_U32,
    pub au32Reserve: [MI_U32; 8usize],
}
const _: () = {
    assert!(::std::mem::size_of::<MI_IPUChnAttr_s>() == 48);
    assert!(::std::mem::align_of::<MI_IPUChnAttr_s>() == 4);
    assert!(::std::mem::offset_of!(MI_IPUChnAttr_s, u32SubNetId) == 0);
    assert!(::std::mem::offset_of!(MI_IPUChnAttr_s, u32OutputBufDepth) == 4);
    assert!(::std::mem::offset_of!(MI_IPUChnAttr_s, u32InputBufDepth) == 8);
    assert!(::std::mem::offset_of!(MI_IPUChnAttr_s, u32BatchMax) == 12);
    assert!(::std::mem::offset_of!(MI_IPUChnAttr_s, au32Reserve) == 16);
};
pub type MI_IPUChnAttr_t = MI_IPUChnAttr_s;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MI_IPU_OfflineModelStaticInfo_s {
    pub u32VariableBufferSize: MI_U32,
    pub u32OfflineModelSize: MI_U32,
    pub eBatchMode: MI_IPU_BatchMode_e,
    pub u32TotalBatchNumTypes: MI_U32,
    pub au32BatchNumTypes: [MI_U32; 10usize],
    pub eIpuWorkMode: MI_IPU_IpuWorkMode_e,
    pub au32Reserve: [MI_U32; 8usize],
}
const _: () = {
    assert!(::std::mem::size_of::<MI_IPU_OfflineModelStaticInfo_s>() == 92);
    assert!(::std::mem::align_of::<MI_IPU_OfflineModelStaticInfo_s>() == 4);
    assert!(::std::mem::offset_of!(MI_IPU_OfflineModelStaticInfo_s, u32VariableBufferSize) == 0);
    assert!(::std::mem::offset_of!(MI_IPU_OfflineModelStaticInfo_s, u32OfflineModelSize) == 4);
    assert!(::std::mem::offset_of!(MI_IPU_OfflineModelStaticInfo_s, eBatchMode) == 8);
    assert!(::std::mem::offset_of!(MI_IPU_OfflineModelStaticInfo_s, u32TotalBatchNumTypes) == 12);
    assert!(::std::mem::offset_of!(MI_IPU_OfflineModelStaticInfo_s, au32BatchNumTypes) == 16);
    assert!(::std::mem::offset_of!(MI_IPU_OfflineModelStaticInfo_s, eIpuWorkMode) == 56);
    assert!(::std::mem::offset_of!(MI_IPU_OfflineModelStaticInfo_s, au32Reserve) == 60);
};
impl Default for MI_IPU_OfflineModelStaticInfo_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_IPU_OfflineModelStaticInfo_t = MI_IPU_OfflineModelStaticInfo_s;

api! {
    MI_IPU_CreateDevice: unsafe extern "C" fn(
        pstIPUDevAttr: *mut MI_IPU_DevAttr_t,
        pReadFunc: SerializedReadFunc,
        pReadCtx: *mut ::std::os::raw::c_char,
        FWSize: MI_U32,
    ) -> MI_S32,
    MI_IPU_DestroyDevice: unsafe extern "C" fn() -> MI_S32,
    MI_IPU_CreateCHN: unsafe extern "C" fn(
        ptChnId: *mut MI_IPU_CHN,
        pstChnAttr: *mut MI_IPUChnAttr_t,
        pReadFunc: SerializedReadFunc,
        pReadCtx: *mut ::std::os::raw::c_char,
    ) -> MI_S32,
    MI_IPU_DestroyCHN: unsafe extern "C" fn(u32ChnId: MI_IPU_CHN) -> MI_S32,
    MI_IPU_GetInOutTensorDesc: unsafe extern "C" fn(
        u32ChnId: MI_IPU_CHN,
        pstDesc: *mut MI_IPU_SubNet_InputOutputDesc_t,
    ) -> MI_S32,
    MI_IPU_GetOutputTensors: unsafe extern "C" fn(
        u32ChnId: MI_IPU_CHN,
        pstInputTensorVector: *mut MI_IPU_TensorVector_t,
    ) -> MI_S32,
    MI_IPU_PutOutputTensors: unsafe extern "C" fn(
        u32ChnId: MI_IPU_CHN,
        pstInputTensorVector: *mut MI_IPU_TensorVector_t,
    ) -> MI_S32,
    MI_IPU_Invoke: unsafe extern "C" fn(
        u32ChnId: MI_IPU_CHN,
        pstInputTensorVector: *mut MI_IPU_TensorVector_t,
        pstOutputTensorVector: *mut MI_IPU_TensorVector_t,
    ) -> MI_S32,
    MI_IPU_GetOfflineModeStaticInfo: unsafe extern "C" fn(
        pReadFunc: SerializedReadFunc,
        pReadCtx: *mut ::std::os::raw::c_char,
        pStaticInfo: *mut MI_IPU_OfflineModelStaticInfo_t,
    ) -> MI_S32,
}
