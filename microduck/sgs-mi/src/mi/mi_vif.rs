//! Bindings for `libmi_vif.so`.
// ABI declarations generated with bindgen 0.66.1 from the Iford SDK for ARMv7 hard-float.

use super::{mi_common::*, mi_sys::*};

pub(super) const SONAME: &str = "libmi_vif.so";

pub type MI_VIF_GROUP = MI_U32;
pub type MI_VIF_DEV = MI_U32;
pub type MI_VIF_PORT = MI_U32;
pub const E_MI_VIF_MODE_BT656: MI_VIF_IntfMode_e = 0;
pub const E_MI_VIF_MODE_DIGITAL_CAMERA: MI_VIF_IntfMode_e = 1;
pub const E_MI_VIF_MODE_BT1120_STANDARD: MI_VIF_IntfMode_e = 2;
pub const E_MI_VIF_MODE_BT1120_INTERLEAVED: MI_VIF_IntfMode_e = 3;
pub const E_MI_VIF_MODE_MIPI: MI_VIF_IntfMode_e = 4;
pub const E_MI_VIF_MODE_LVDS: MI_VIF_IntfMode_e = 5;
pub const E_MI_VIF_MODE_MAX: MI_VIF_IntfMode_e = 6;
pub type MI_VIF_IntfMode_e = ::std::os::raw::c_uint;
pub const E_MI_VIF_WORK_MODE_1MULTIPLEX: MI_VIF_WorkMode_e = 0;
pub const E_MI_VIF_WORK_MODE_2MULTIPLEX: MI_VIF_WorkMode_e = 1;
pub const E_MI_VIF_WORK_MODE_4MULTIPLEX: MI_VIF_WorkMode_e = 2;
pub const E_MI_VIF_WORK_MODE_MAX: MI_VIF_WorkMode_e = 3;
pub type MI_VIF_WorkMode_e = ::std::os::raw::c_uint;
pub const E_MI_VIF_FRAMERATE_FULL: MI_VIF_FrameRate_e = 0;
pub const E_MI_VIF_FRAMERATE_HALF: MI_VIF_FrameRate_e = 1;
pub const E_MI_VIF_FRAMERATE_QUARTER: MI_VIF_FrameRate_e = 2;
pub const E_MI_VIF_FRAMERATE_OCTANT: MI_VIF_FrameRate_e = 3;
pub const E_MI_VIF_FRAMERATE_THREE_QUARTERS: MI_VIF_FrameRate_e = 4;
pub const E_MI_VIF_FRAMERATE_MAX: MI_VIF_FrameRate_e = 5;
pub type MI_VIF_FrameRate_e = ::std::os::raw::c_uint;
pub const E_MI_VIF_CLK_EDGE_SINGLE_UP: MI_VIF_ClkEdge_e = 0;
pub const E_MI_VIF_CLK_EDGE_SINGLE_DOWN: MI_VIF_ClkEdge_e = 1;
pub const E_MI_VIF_CLK_EDGE_DOUBLE: MI_VIF_ClkEdge_e = 2;
pub const E_MI_VIF_CLK_EDGE_MAX: MI_VIF_ClkEdge_e = 3;
pub type MI_VIF_ClkEdge_e = ::std::os::raw::c_uint;
pub const E_MI_VIF_HDR_TYPE_OFF: MI_VIF_HDRType_e = 0;
pub const E_MI_VIF_HDR_TYPE_VC: MI_VIF_HDRType_e = 1;
pub const E_MI_VIF_HDR_TYPE_DOL: MI_VIF_HDRType_e = 2;
pub const E_MI_VIF_HDR_TYPE_COMP: MI_VIF_HDRType_e = 3;
pub const E_MI_VIF_HDR_TYPE_LI: MI_VIF_HDRType_e = 4;
pub const E_MI_VIF_HDR_TYPE_COMPVS: MI_VIF_HDRType_e = 5;
pub const E_MI_VIF_HDR_TYPE_DCG: MI_VIF_HDRType_e = 6;
pub const E_MI_VIF_HDR_TYPE_MAX: MI_VIF_HDRType_e = 7;
pub type MI_VIF_HDRType_e = ::std::os::raw::c_uint;
pub const E_MI_VIF_HDR_FUSION_TYPE_NONE: MI_VIF_HDRFusionType_e = 0;
pub const E_MI_VIF_HDR_FUSION_TYPE_2T1: MI_VIF_HDRFusionType_e = 1;
pub const E_MI_VIF_HDR_FUSION_TYPE_3T1: MI_VIF_HDRFusionType_e = 2;
pub const E_MI_VIF_HDR_FUSION_TYPE_MAX: MI_VIF_HDRFusionType_e = 3;
pub type MI_VIF_HDRFusionType_e = ::std::os::raw::c_uint;
pub const E_MI_VIF_MCLK_12MHZ: MI_VIF_MclkSource_e = 0;
pub const E_MI_VIF_MCLK_18MHZ: MI_VIF_MclkSource_e = 1;
pub const E_MI_VIF_MCLK_27MHZ: MI_VIF_MclkSource_e = 2;
pub const E_MI_VIF_MCLK_36MHZ: MI_VIF_MclkSource_e = 3;
pub const E_MI_VIF_MCLK_54MHZ: MI_VIF_MclkSource_e = 4;
pub const E_MI_VIF_MCLK_108MHZ: MI_VIF_MclkSource_e = 5;
pub const E_MI_VIF_MCLK_MAX: MI_VIF_MclkSource_e = 6;
pub type MI_VIF_MclkSource_e = ::std::os::raw::c_uint;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct MI_VIF_MetaDataAttr_s {
    pub u32MetaDataTypeMask: MI_U32,
    pub stCropRect: MI_SYS_WindowRect_t,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VIF_MetaDataAttr_s>() == 12);
    assert!(::std::mem::align_of::<MI_VIF_MetaDataAttr_s>() == 4);
    assert!(::std::mem::offset_of!(MI_VIF_MetaDataAttr_s, u32MetaDataTypeMask) == 0);
    assert!(::std::mem::offset_of!(MI_VIF_MetaDataAttr_s, stCropRect) == 4);
};
pub type MI_VIF_MetaDataAttr_t = MI_VIF_MetaDataAttr_s;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MI_VIF_GroupAttr_s {
    pub eIntfMode: MI_VIF_IntfMode_e,
    pub eWorkMode: MI_VIF_WorkMode_e,
    pub eHDRType: MI_VIF_HDRType_e,
    pub eHDRFusionTpye: MI_VIF_HDRFusionType_e,
    pub u8HDRExposureMask: MI_U8,
    pub eClkEdge: MI_VIF_ClkEdge_e,
    pub eMclk: MI_VIF_MclkSource_e,
    pub eScanMode: MI_SYS_FrameScanMode_e,
    pub u32GroupStitchMask: MI_U32,
    pub stMetaDataAttr: MI_VIF_MetaDataAttr_t,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VIF_GroupAttr_s>() == 48);
    assert!(::std::mem::align_of::<MI_VIF_GroupAttr_s>() == 4);
    assert!(::std::mem::offset_of!(MI_VIF_GroupAttr_s, eIntfMode) == 0);
    assert!(::std::mem::offset_of!(MI_VIF_GroupAttr_s, eWorkMode) == 4);
    assert!(::std::mem::offset_of!(MI_VIF_GroupAttr_s, eHDRType) == 8);
    assert!(::std::mem::offset_of!(MI_VIF_GroupAttr_s, eHDRFusionTpye) == 12);
    assert!(::std::mem::offset_of!(MI_VIF_GroupAttr_s, u8HDRExposureMask) == 16);
    assert!(::std::mem::offset_of!(MI_VIF_GroupAttr_s, eClkEdge) == 20);
    assert!(::std::mem::offset_of!(MI_VIF_GroupAttr_s, eMclk) == 24);
    assert!(::std::mem::offset_of!(MI_VIF_GroupAttr_s, eScanMode) == 28);
    assert!(::std::mem::offset_of!(MI_VIF_GroupAttr_s, u32GroupStitchMask) == 32);
    assert!(::std::mem::offset_of!(MI_VIF_GroupAttr_s, stMetaDataAttr) == 36);
};
impl Default for MI_VIF_GroupAttr_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_VIF_GroupAttr_t = MI_VIF_GroupAttr_s;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MI_VIF_DevAttr_s {
    pub eInputPixel: MI_SYS_PixelFormat_e,
    pub eDataPrecision: MI_SYS_DataPrecision_e,
    pub stInputRect: MI_SYS_WindowRect_t,
    pub eField: MI_SYS_FieldType_e,
    pub bEnH2T1PMode: MI_BOOL,
    pub u16MaxFps: MI_U16,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VIF_DevAttr_s>() == 24);
    assert!(::std::mem::align_of::<MI_VIF_DevAttr_s>() == 4);
    assert!(::std::mem::offset_of!(MI_VIF_DevAttr_s, eInputPixel) == 0);
    assert!(::std::mem::offset_of!(MI_VIF_DevAttr_s, eDataPrecision) == 4);
    assert!(::std::mem::offset_of!(MI_VIF_DevAttr_s, stInputRect) == 8);
    assert!(::std::mem::offset_of!(MI_VIF_DevAttr_s, eField) == 16);
    assert!(::std::mem::offset_of!(MI_VIF_DevAttr_s, bEnH2T1PMode) == 20);
    assert!(::std::mem::offset_of!(MI_VIF_DevAttr_s, u16MaxFps) == 22);
};
impl Default for MI_VIF_DevAttr_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_VIF_DevAttr_t = MI_VIF_DevAttr_s;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MI_VIF_OutputPortAttr_s {
    pub stCapRect: MI_SYS_WindowRect_t,
    pub stDestSize: MI_SYS_WindowSize_t,
    pub ePixFormat: MI_SYS_PixelFormat_e,
    pub eFrameRate: MI_VIF_FrameRate_e,
    pub eCompressMode: MI_SYS_CompressMode_e,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VIF_OutputPortAttr_s>() == 24);
    assert!(::std::mem::align_of::<MI_VIF_OutputPortAttr_s>() == 4);
    assert!(::std::mem::offset_of!(MI_VIF_OutputPortAttr_s, stCapRect) == 0);
    assert!(::std::mem::offset_of!(MI_VIF_OutputPortAttr_s, stDestSize) == 8);
    assert!(::std::mem::offset_of!(MI_VIF_OutputPortAttr_s, ePixFormat) == 12);
    assert!(::std::mem::offset_of!(MI_VIF_OutputPortAttr_s, eFrameRate) == 16);
    assert!(::std::mem::offset_of!(MI_VIF_OutputPortAttr_s, eCompressMode) == 20);
};
impl Default for MI_VIF_OutputPortAttr_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_VIF_OutputPortAttr_t = MI_VIF_OutputPortAttr_s;

api! {
    MI_VIF_CreateDevGroup: unsafe extern "C" fn(
        GroupId: MI_VIF_GROUP,
        pstGroupAttr: *mut MI_VIF_GroupAttr_t,
    ) -> MI_S32,
    MI_VIF_DestroyDevGroup: unsafe extern "C" fn(GroupId: MI_VIF_GROUP) -> MI_S32,
    MI_VIF_SetDevAttr: unsafe extern "C" fn(DevId: MI_VIF_DEV, pstDevAttr: *mut MI_VIF_DevAttr_t) -> MI_S32,
    MI_VIF_EnableDev: unsafe extern "C" fn(DevId: MI_VIF_DEV) -> MI_S32,
    MI_VIF_DisableDev: unsafe extern "C" fn(DevId: MI_VIF_DEV) -> MI_S32,
    MI_VIF_SetOutputPortAttr: unsafe extern "C" fn(
        DevId: MI_VIF_DEV,
        PortId: MI_VIF_PORT,
        pstAttr: *mut MI_VIF_OutputPortAttr_t,
    ) -> MI_S32,
    MI_VIF_EnableOutputPort: unsafe extern "C" fn(DevId: MI_VIF_DEV, PortId: MI_VIF_PORT) -> MI_S32,
    MI_VIF_DisableOutputPort: unsafe extern "C" fn(DevId: MI_VIF_DEV, PortId: MI_VIF_PORT) -> MI_S32,
}
