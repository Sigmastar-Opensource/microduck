//! Bindings for `libmi_sensor.so`.
// ABI declarations generated with bindgen 0.66.1 from the Iford SDK for ARMv7 hard-float.

use super::{mi_common::*, mi_sys::*};

pub(super) const SONAME: &str = "libmi_sensor.so";

pub type MI_SNR_PADID = MI_U32;
#[repr(C, packed(4))]
#[derive(Debug, Default, Copy, Clone)]
pub struct MI_SNR_Res_s {
    pub stCropRect: MI_SYS_WindowRect_t,
    pub stOutputSize: MI_SYS_WindowSize_t,
    pub u32MaxFps: MI_U32,
    pub u32MinFps: MI_U32,
    pub strResDesc: [MI_S8; 32usize],
}
const _: () = {
    assert!(::std::mem::size_of::<MI_SNR_Res_s>() == 52);
    assert!(::std::mem::align_of::<MI_SNR_Res_s>() == 4);
    assert!(::std::mem::offset_of!(MI_SNR_Res_s, stCropRect) == 0);
    assert!(::std::mem::offset_of!(MI_SNR_Res_s, stOutputSize) == 8);
    assert!(::std::mem::offset_of!(MI_SNR_Res_s, u32MaxFps) == 12);
    assert!(::std::mem::offset_of!(MI_SNR_Res_s, u32MinFps) == 16);
    assert!(::std::mem::offset_of!(MI_SNR_Res_s, strResDesc) == 20);
};
pub type MI_SNR_Res_t = MI_SNR_Res_s;
pub const E_MI_SNR_HDR_SOURCE_VC0: MI_SNR_HDRSrc_e = 0;
pub const E_MI_SNR_HDR_SOURCE_VC1: MI_SNR_HDRSrc_e = 1;
pub const E_MI_SNR_HDR_SOURCE_VC2: MI_SNR_HDRSrc_e = 2;
pub const E_MI_SNR_HDR_SOURCE_VC3: MI_SNR_HDRSrc_e = 3;
pub const E_MI_SNR_HDR_SOURCE_MAX: MI_SNR_HDRSrc_e = 4;
pub type MI_SNR_HDRSrc_e = ::std::os::raw::c_uint;
pub const E_MI_SNR_PIN_POLAR_POS: MI_SNR_Polar_e = 0;
pub const E_MI_SNR_PIN_POLAR_NEG: MI_SNR_Polar_e = 1;
pub type MI_SNR_Polar_e = ::std::os::raw::c_uint;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MI_SNR_SyncAttr_s {
    pub eVsyncPolarity: MI_SNR_Polar_e,
    pub eHsyncPolarity: MI_SNR_Polar_e,
    pub ePclkPolarity: MI_SNR_Polar_e,
    pub VsyncDelay: MI_U32,
    pub HsyncDelay: MI_U32,
    pub PclkDelay: MI_U32,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_SNR_SyncAttr_s>() == 24);
    assert!(::std::mem::align_of::<MI_SNR_SyncAttr_s>() == 4);
    assert!(::std::mem::offset_of!(MI_SNR_SyncAttr_s, eVsyncPolarity) == 0);
    assert!(::std::mem::offset_of!(MI_SNR_SyncAttr_s, eHsyncPolarity) == 4);
    assert!(::std::mem::offset_of!(MI_SNR_SyncAttr_s, ePclkPolarity) == 8);
    assert!(::std::mem::offset_of!(MI_SNR_SyncAttr_s, VsyncDelay) == 12);
    assert!(::std::mem::offset_of!(MI_SNR_SyncAttr_s, HsyncDelay) == 16);
    assert!(::std::mem::offset_of!(MI_SNR_SyncAttr_s, PclkDelay) == 20);
};
impl Default for MI_SNR_SyncAttr_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_SNR_SyncAttr_t = MI_SNR_SyncAttr_s;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MI_SNR_AttrParallel_s {
    pub stSyncAttr: MI_SNR_SyncAttr_t,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_SNR_AttrParallel_s>() == 24);
    assert!(::std::mem::align_of::<MI_SNR_AttrParallel_s>() == 4);
    assert!(::std::mem::offset_of!(MI_SNR_AttrParallel_s, stSyncAttr) == 0);
};
impl Default for MI_SNR_AttrParallel_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_SNR_AttrParallel_t = MI_SNR_AttrParallel_s;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct MI_SNR_MipiAttr_s {
    pub u32LaneNum: MI_U32,
    pub u32DataFormat: MI_U32,
    pub u32HsyncMode: MI_U32,
    pub u32Sampling_delay: MI_U32,
    pub u32Hdr_Virchn_num: MI_U32,
    pub u32Long_packet_type: [MI_U32; 2usize],
}
const _: () = {
    assert!(::std::mem::size_of::<MI_SNR_MipiAttr_s>() == 28);
    assert!(::std::mem::align_of::<MI_SNR_MipiAttr_s>() == 4);
    assert!(::std::mem::offset_of!(MI_SNR_MipiAttr_s, u32LaneNum) == 0);
    assert!(::std::mem::offset_of!(MI_SNR_MipiAttr_s, u32DataFormat) == 4);
    assert!(::std::mem::offset_of!(MI_SNR_MipiAttr_s, u32HsyncMode) == 8);
    assert!(::std::mem::offset_of!(MI_SNR_MipiAttr_s, u32Sampling_delay) == 12);
    assert!(::std::mem::offset_of!(MI_SNR_MipiAttr_s, u32Hdr_Virchn_num) == 16);
    assert!(::std::mem::offset_of!(MI_SNR_MipiAttr_s, u32Long_packet_type) == 20);
};
pub type MI_SNR_MipiAttr_t = MI_SNR_MipiAttr_s;
pub const E_MI_SNR_BITORDER_NORMAL: MI_SNR_BitOrder_e = 0;
pub const E_MI_SNR_BITORDER_REVERSED: MI_SNR_BitOrder_e = 1;
pub type MI_SNR_BitOrder_e = ::std::os::raw::c_uint;
pub const E_MI_SNR_CLK_EDGE_SINGLE_UP: MI_SNR_ClkEdge_e = 0;
pub const E_MI_SNR_CLK_EDGE_SINGLE_DOWN: MI_SNR_ClkEdge_e = 1;
pub const E_MI_SNR_CLK_EDGE_DOUBLE: MI_SNR_ClkEdge_e = 2;
pub const E_MI_SNR_CLK_EDGE_MAX: MI_SNR_ClkEdge_e = 3;
pub type MI_SNR_ClkEdge_e = ::std::os::raw::c_uint;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MI_SNR_AttrBt656_s {
    pub u32Multiplex_num: MI_U32,
    pub stSyncAttr: MI_SNR_SyncAttr_t,
    pub eClkEdge: MI_SNR_ClkEdge_e,
    pub eBitSwap: MI_SNR_BitOrder_e,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_SNR_AttrBt656_s>() == 36);
    assert!(::std::mem::align_of::<MI_SNR_AttrBt656_s>() == 4);
    assert!(::std::mem::offset_of!(MI_SNR_AttrBt656_s, u32Multiplex_num) == 0);
    assert!(::std::mem::offset_of!(MI_SNR_AttrBt656_s, stSyncAttr) == 4);
    assert!(::std::mem::offset_of!(MI_SNR_AttrBt656_s, eClkEdge) == 28);
    assert!(::std::mem::offset_of!(MI_SNR_AttrBt656_s, eBitSwap) == 32);
};
impl Default for MI_SNR_AttrBt656_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_SNR_AttrBt656_t = MI_SNR_AttrBt656_s;
#[repr(C)]
#[derive(Copy, Clone)]
pub union MI_SNR_IntfAttr_u {
    pub stParallelAttr: MI_SNR_AttrParallel_t,
    pub stMipiAttr: MI_SNR_MipiAttr_t,
    pub stBt656Attr: MI_SNR_AttrBt656_t,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_SNR_IntfAttr_u>() == 36);
    assert!(::std::mem::align_of::<MI_SNR_IntfAttr_u>() == 4);
    assert!(::std::mem::offset_of!(MI_SNR_IntfAttr_u, stParallelAttr) == 0);
    assert!(::std::mem::offset_of!(MI_SNR_IntfAttr_u, stMipiAttr) == 0);
    assert!(::std::mem::offset_of!(MI_SNR_IntfAttr_u, stBt656Attr) == 0);
};
impl Default for MI_SNR_IntfAttr_u {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub const E_MI_SNR_MODE_BT656: MI_SNR_IntfMode_e = 0;
pub const E_MI_SNR_MODE_DIGITAL_CAMERA: MI_SNR_IntfMode_e = 1;
pub const E_MI_SNR_MODE_BT1120_STANDARD: MI_SNR_IntfMode_e = 2;
pub const E_MI_SNR_MODE_BT1120_INTERLEAVED: MI_SNR_IntfMode_e = 3;
pub const E_MI_SNR_MODE_MIPI: MI_SNR_IntfMode_e = 4;
pub const E_MI_SNR_MODE_LVDS: MI_SNR_IntfMode_e = 5;
pub const E_MI_SNR_MODE_MAX: MI_SNR_IntfMode_e = 6;
pub type MI_SNR_IntfMode_e = ::std::os::raw::c_uint;
pub const E_MI_SNR_HDR_TYPE_OFF: MI_SNR_HDRType_e = 0;
pub const E_MI_SNR_HDR_TYPE_VC: MI_SNR_HDRType_e = 1;
pub const E_MI_SNR_HDR_TYPE_DOL: MI_SNR_HDRType_e = 2;
pub const E_MI_SNR_HDR_TYPE_COMP: MI_SNR_HDRType_e = 3;
pub const E_MI_SNR_HDR_TYPE_LI: MI_SNR_HDRType_e = 4;
pub const E_MI_SNR_HDR_TYPE_COMPVS: MI_SNR_HDRType_e = 5;
pub const E_MI_SNR_HDR_TYPE_DCG: MI_SNR_HDRType_e = 6;
pub const E_MI_SNR_HDR_TYPE_MAX: MI_SNR_HDRType_e = 7;
pub type MI_SNR_HDRType_e = ::std::os::raw::c_uint;
pub const E_MI_SNR_HDR_FUSION_TYPE_NONE: MI_SNR_HDRFusionType_e = 0;
pub const E_MI_SNR_HDR_FUSION_TYPE_2T1: MI_SNR_HDRFusionType_e = 1;
pub const E_MI_SNR_HDR_FUSION_TYPE_3T1: MI_SNR_HDRFusionType_e = 2;
pub const E_MI_SNR_HDR_FUSION_TYPE_MAX: MI_SNR_HDRFusionType_e = 3;
pub type MI_SNR_HDRFusionType_e = ::std::os::raw::c_uint;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MI_SNR_PADInfo_s {
    pub u32PlaneCount: MI_U32,
    pub eIntfMode: MI_SNR_IntfMode_e,
    pub eHDRMode: MI_SNR_HDRType_e,
    pub eHDRFusionType: MI_SNR_HDRFusionType_e,
    pub unIntfAttr: MI_SNR_IntfAttr_u,
    pub bEarlyInit: MI_BOOL,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_SNR_PADInfo_s>() == 56);
    assert!(::std::mem::align_of::<MI_SNR_PADInfo_s>() == 4);
    assert!(::std::mem::offset_of!(MI_SNR_PADInfo_s, u32PlaneCount) == 0);
    assert!(::std::mem::offset_of!(MI_SNR_PADInfo_s, eIntfMode) == 4);
    assert!(::std::mem::offset_of!(MI_SNR_PADInfo_s, eHDRMode) == 8);
    assert!(::std::mem::offset_of!(MI_SNR_PADInfo_s, eHDRFusionType) == 12);
    assert!(::std::mem::offset_of!(MI_SNR_PADInfo_s, unIntfAttr) == 16);
    assert!(::std::mem::offset_of!(MI_SNR_PADInfo_s, bEarlyInit) == 52);
};
impl Default for MI_SNR_PADInfo_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_SNR_PADInfo_t = MI_SNR_PADInfo_s;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MI_SNR_PlaneInfo_s {
    pub u32PlaneID: MI_U32,
    pub s8SensorName: [MI_S8; 32usize],
    pub stCapRect: MI_SYS_WindowRect_t,
    pub eBayerId: MI_SYS_BayerId_e,
    pub ePixPrecision: MI_SYS_DataPrecision_e,
    pub eHdrSrc: MI_SNR_HDRSrc_e,
    pub u32ShutterUs: MI_U32,
    pub u32SensorGainX1024: MI_U32,
    pub u32CompGain: MI_U32,
    pub ePixel: MI_SYS_PixelFormat_e,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_SNR_PlaneInfo_s>() == 72);
    assert!(::std::mem::align_of::<MI_SNR_PlaneInfo_s>() == 4);
    assert!(::std::mem::offset_of!(MI_SNR_PlaneInfo_s, u32PlaneID) == 0);
    assert!(::std::mem::offset_of!(MI_SNR_PlaneInfo_s, s8SensorName) == 4);
    assert!(::std::mem::offset_of!(MI_SNR_PlaneInfo_s, stCapRect) == 36);
    assert!(::std::mem::offset_of!(MI_SNR_PlaneInfo_s, eBayerId) == 44);
    assert!(::std::mem::offset_of!(MI_SNR_PlaneInfo_s, ePixPrecision) == 48);
    assert!(::std::mem::offset_of!(MI_SNR_PlaneInfo_s, eHdrSrc) == 52);
    assert!(::std::mem::offset_of!(MI_SNR_PlaneInfo_s, u32ShutterUs) == 56);
    assert!(::std::mem::offset_of!(MI_SNR_PlaneInfo_s, u32SensorGainX1024) == 60);
    assert!(::std::mem::offset_of!(MI_SNR_PlaneInfo_s, u32CompGain) == 64);
    assert!(::std::mem::offset_of!(MI_SNR_PlaneInfo_s, ePixel) == 68);
};
impl Default for MI_SNR_PlaneInfo_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_SNR_PlaneInfo_t = MI_SNR_PlaneInfo_s;

api! {
    MI_SNR_Enable: unsafe extern "C" fn(ePADId: MI_SNR_PADID) -> MI_S32,
    MI_SNR_Disable: unsafe extern "C" fn(ePADId: MI_SNR_PADID) -> MI_S32,
    MI_SNR_GetPadInfo: unsafe extern "C" fn(ePADId: MI_SNR_PADID, pstPadInfo: *mut MI_SNR_PADInfo_t) -> MI_S32,
    MI_SNR_GetPlaneInfo: unsafe extern "C" fn(
        ePADId: MI_SNR_PADID,
        u32PlaneID: MI_U32,
        pstPlaneInfo: *mut MI_SNR_PlaneInfo_t,
    ) -> MI_S32,
    MI_SNR_SetFps: unsafe extern "C" fn(ePADId: MI_SNR_PADID, u32Fps: MI_U32) -> MI_S32,
    MI_SNR_QueryResCount: unsafe extern "C" fn(ePADId: MI_SNR_PADID, pu32ResCount: *mut MI_U32) -> MI_S32,
    MI_SNR_GetRes: unsafe extern "C" fn(
        ePADId: MI_SNR_PADID,
        u8ResIdx: MI_U8,
        pstRes: *mut MI_SNR_Res_t,
    ) -> MI_S32,
    MI_SNR_SetRes: unsafe extern "C" fn(ePADId: MI_SNR_PADID, u8ResIdx: MI_U8) -> MI_S32,
    MI_SNR_SetPlaneMode: unsafe extern "C" fn(ePADId: MI_SNR_PADID, bEnable: MI_BOOL) -> MI_S32,
}
