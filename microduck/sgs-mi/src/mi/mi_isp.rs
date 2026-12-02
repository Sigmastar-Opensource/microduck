//! Bindings for `libmi_isp.so`.
// ABI declarations generated with bindgen 0.66.1 from the Iford SDK for ARMv7 hard-float.

use super::{mi_common::*, mi_sys::*};

pub(super) const SONAME: &str = "libmi_isp.so";

pub type MI_ISP_DEV = MI_U32;
pub type MI_ISP_CHANNEL = MI_U32;
pub type MI_ISP_PORT = MI_U32;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct MI_ISP_DevAttr_s {
    pub u32DevStitchMask: MI_U32,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_ISP_DevAttr_s>() == 4);
    assert!(::std::mem::align_of::<MI_ISP_DevAttr_s>() == 4);
    assert!(::std::mem::offset_of!(MI_ISP_DevAttr_s, u32DevStitchMask) == 0);
};
pub type MI_ISP_DevAttr_t = MI_ISP_DevAttr_s;
pub const E_MI_ISP_HDR_TYPE_OFF: MI_ISP_HDRType_e = 0;
pub const E_MI_ISP_HDR_TYPE_VC: MI_ISP_HDRType_e = 1;
pub const E_MI_ISP_HDR_TYPE_DOL: MI_ISP_HDRType_e = 2;
pub const E_MI_ISP_HDR_TYPE_COMP: MI_ISP_HDRType_e = 3;
pub const E_MI_ISP_HDR_TYPE_LI: MI_ISP_HDRType_e = 4;
pub const E_MI_ISP_HDR_TYPE_COMPVS: MI_ISP_HDRType_e = 5;
pub const E_MI_ISP_HDR_TYPE_DCG: MI_ISP_HDRType_e = 6;
pub const E_MI_ISP_HDR_TYPE_MAX: MI_ISP_HDRType_e = 7;
pub type MI_ISP_HDRType_e = ::std::os::raw::c_uint;
pub const E_MI_ISP_HDR_FUSION_TYPE_NONE: MI_ISP_HDRFusionType_e = 0;
pub const E_MI_ISP_HDR_FUSION_TYPE_2TO1: MI_ISP_HDRFusionType_e = 1;
pub const E_MI_ISP_HDR_FUSION_TYPE_3TO1: MI_ISP_HDRFusionType_e = 2;
pub const E_MI_ISP_HDR_FUSION_TYPE_MAX: MI_ISP_HDRFusionType_e = 3;
pub type MI_ISP_HDRFusionType_e = ::std::os::raw::c_uint;
pub const E_MI_ISP_3DNR_LEVEL_OFF: MI_ISP_3DNR_Level_e = 0;
pub const E_MI_ISP_3DNR_LEVEL1: MI_ISP_3DNR_Level_e = 1;
pub const E_MI_ISP_3DNR_LEVEL2: MI_ISP_3DNR_Level_e = 2;
pub const E_MI_ISP_3DNR_LEVEL3: MI_ISP_3DNR_Level_e = 3;
pub const E_MI_ISP_3DNR_LEVEL4: MI_ISP_3DNR_Level_e = 4;
pub const E_MI_ISP_3DNR_LEVEL5: MI_ISP_3DNR_Level_e = 5;
pub const E_MI_ISP_3DNR_LEVEL6: MI_ISP_3DNR_Level_e = 6;
pub const E_MI_ISP_3DNR_LEVEL7: MI_ISP_3DNR_Level_e = 7;
pub const E_MI_ISP_3DNR_LEVEL_NUM: MI_ISP_3DNR_Level_e = 8;
pub type MI_ISP_3DNR_Level_e = ::std::os::raw::c_uint;
pub const E_MI_ISP_BUFFER_LAYOUT_ONE_FRAME: MI_ISP_BufferLayout_e = 0;
pub const E_MI_ISP_BUFFER_LAYOUT_MULTI_PLANE: MI_ISP_BufferLayout_e = 1;
pub const E_MI_ISP_BUFFER_LAYOUT_MAX: MI_ISP_BufferLayout_e = 2;
pub type MI_ISP_BufferLayout_e = ::std::os::raw::c_uint;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MI_ISP_VersionPara_s {
    pub u32Revision: MI_U32,
    pub u32Size: MI_U32,
    pub u8Data: [MI_U8; 64usize],
}
const _: () = {
    assert!(::std::mem::size_of::<MI_ISP_VersionPara_s>() == 72);
    assert!(::std::mem::align_of::<MI_ISP_VersionPara_s>() == 4);
    assert!(::std::mem::offset_of!(MI_ISP_VersionPara_s, u32Revision) == 0);
    assert!(::std::mem::offset_of!(MI_ISP_VersionPara_s, u32Size) == 4);
    assert!(::std::mem::offset_of!(MI_ISP_VersionPara_s, u8Data) == 8);
};
impl Default for MI_ISP_VersionPara_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_ISP_VersionPara_t = MI_ISP_VersionPara_s;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MI_ISP_CustIQParam_s {
    pub stVersion: MI_ISP_VersionPara_t,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_ISP_CustIQParam_s>() == 72);
    assert!(::std::mem::align_of::<MI_ISP_CustIQParam_s>() == 4);
    assert!(::std::mem::offset_of!(MI_ISP_CustIQParam_s, stVersion) == 0);
};
impl Default for MI_ISP_CustIQParam_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_ISP_CustIQParam_t = MI_ISP_CustIQParam_s;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MI_ISP_ChannelAttr_s {
    pub u32SensorBindId: MI_U32,
    pub stIspCustIqParam: MI_ISP_CustIQParam_t,
    pub u32Sync3AType: MI_U32,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_ISP_ChannelAttr_s>() == 80);
    assert!(::std::mem::align_of::<MI_ISP_ChannelAttr_s>() == 4);
    assert!(::std::mem::offset_of!(MI_ISP_ChannelAttr_s, u32SensorBindId) == 0);
    assert!(::std::mem::offset_of!(MI_ISP_ChannelAttr_s, stIspCustIqParam) == 4);
    assert!(::std::mem::offset_of!(MI_ISP_ChannelAttr_s, u32Sync3AType) == 76);
};
impl Default for MI_ISP_ChannelAttr_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_ISP_ChannelAttr_t = MI_ISP_ChannelAttr_s;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MI_ISP_ChnParam_s {
    pub eHDRType: MI_ISP_HDRType_e,
    pub e3DNRLevel: MI_ISP_3DNR_Level_e,
    pub bMirror: MI_BOOL,
    pub bFlip: MI_BOOL,
    pub eRot: MI_SYS_Rotate_e,
    pub bY2bEnable: MI_BOOL,
    pub bLdcEnable: MI_BOOL,
    pub eHDRFusionType: MI_ISP_HDRFusionType_e,
    pub u16HDRExposureMask: MI_U16,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_ISP_ChnParam_s>() == 28);
    assert!(::std::mem::align_of::<MI_ISP_ChnParam_s>() == 4);
    assert!(::std::mem::offset_of!(MI_ISP_ChnParam_s, eHDRType) == 0);
    assert!(::std::mem::offset_of!(MI_ISP_ChnParam_s, e3DNRLevel) == 4);
    assert!(::std::mem::offset_of!(MI_ISP_ChnParam_s, bMirror) == 8);
    assert!(::std::mem::offset_of!(MI_ISP_ChnParam_s, bFlip) == 9);
    assert!(::std::mem::offset_of!(MI_ISP_ChnParam_s, eRot) == 12);
    assert!(::std::mem::offset_of!(MI_ISP_ChnParam_s, bY2bEnable) == 16);
    assert!(::std::mem::offset_of!(MI_ISP_ChnParam_s, bLdcEnable) == 17);
    assert!(::std::mem::offset_of!(MI_ISP_ChnParam_s, eHDRFusionType) == 20);
    assert!(::std::mem::offset_of!(MI_ISP_ChnParam_s, u16HDRExposureMask) == 24);
};
impl Default for MI_ISP_ChnParam_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_ISP_ChnParam_t = MI_ISP_ChnParam_s;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MI_ISP_OutPortParam_s {
    pub stCropRect: MI_SYS_WindowRect_t,
    pub ePixelFormat: MI_SYS_PixelFormat_e,
    pub eCompressMode: MI_SYS_CompressMode_e,
    pub eBufLayout: MI_ISP_BufferLayout_e,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_ISP_OutPortParam_s>() == 20);
    assert!(::std::mem::align_of::<MI_ISP_OutPortParam_s>() == 4);
    assert!(::std::mem::offset_of!(MI_ISP_OutPortParam_s, stCropRect) == 0);
    assert!(::std::mem::offset_of!(MI_ISP_OutPortParam_s, ePixelFormat) == 8);
    assert!(::std::mem::offset_of!(MI_ISP_OutPortParam_s, eCompressMode) == 12);
    assert!(::std::mem::offset_of!(MI_ISP_OutPortParam_s, eBufLayout) == 16);
};
impl Default for MI_ISP_OutPortParam_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_ISP_OutPortParam_t = MI_ISP_OutPortParam_s;
pub const E_SS_IQ_FALSE: MI_ISP_IQ_Bool_e = 0;
pub const E_SS_IQ_TRUE: MI_ISP_IQ_Bool_e = 1;
pub const E_SS_IQ_BOOL_MAX: MI_ISP_IQ_Bool_e = 2;
pub type MI_ISP_IQ_Bool_e = ::std::os::raw::c_uint;
pub const E_SS_IQ_OP_TYP_AUTO: MI_ISP_IQ_OpType_e = 0;
pub const E_SS_IQ_OP_TYP_MANUAL: MI_ISP_IQ_OpType_e = 1;
pub const E_SS_IQ_OP_TYP_MODE_MAX: MI_ISP_IQ_OpType_e = 2;
pub type MI_ISP_IQ_OpType_e = ::std::os::raw::c_uint;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct MI_ISP_IQ_Nr3dParam_s {
    pub u8TfStrY: MI_U8,
    pub u8TfStrC: MI_U8,
    pub u8MdThd: MI_U8,
    pub u16MdGain: MI_U16,
    pub u16MotEdgeRefineStr: MI_U16,
    pub u8MdThdByY: [MI_U8; 12usize],
    pub u8MdGainByY: [MI_U8; 12usize],
    pub u8MdThdByMot: [MI_U8; 16usize],
    pub u8MdGainByMot: [MI_U8; 16usize],
    pub u16M2SLut: [MI_U16; 16usize],
    pub u8M2SHistDelayByDiff: [MI_U8; 16usize],
    pub u8ShdMotSensitivity: MI_U8,
    pub u8TfLut: [MI_U8; 15usize],
    pub u8MotShpBlendLut: [MI_U8; 16usize],
}
const _: () = {
    assert!(::std::mem::size_of::<MI_ISP_IQ_Nr3dParam_s>() == 144);
    assert!(::std::mem::align_of::<MI_ISP_IQ_Nr3dParam_s>() == 2);
    assert!(::std::mem::offset_of!(MI_ISP_IQ_Nr3dParam_s, u8TfStrY) == 0);
    assert!(::std::mem::offset_of!(MI_ISP_IQ_Nr3dParam_s, u8TfStrC) == 1);
    assert!(::std::mem::offset_of!(MI_ISP_IQ_Nr3dParam_s, u8MdThd) == 2);
    assert!(::std::mem::offset_of!(MI_ISP_IQ_Nr3dParam_s, u16MdGain) == 4);
    assert!(::std::mem::offset_of!(MI_ISP_IQ_Nr3dParam_s, u16MotEdgeRefineStr) == 6);
    assert!(::std::mem::offset_of!(MI_ISP_IQ_Nr3dParam_s, u8MdThdByY) == 8);
    assert!(::std::mem::offset_of!(MI_ISP_IQ_Nr3dParam_s, u8MdGainByY) == 20);
    assert!(::std::mem::offset_of!(MI_ISP_IQ_Nr3dParam_s, u8MdThdByMot) == 32);
    assert!(::std::mem::offset_of!(MI_ISP_IQ_Nr3dParam_s, u8MdGainByMot) == 48);
    assert!(::std::mem::offset_of!(MI_ISP_IQ_Nr3dParam_s, u16M2SLut) == 64);
    assert!(::std::mem::offset_of!(MI_ISP_IQ_Nr3dParam_s, u8M2SHistDelayByDiff) == 96);
    assert!(::std::mem::offset_of!(MI_ISP_IQ_Nr3dParam_s, u8ShdMotSensitivity) == 112);
    assert!(::std::mem::offset_of!(MI_ISP_IQ_Nr3dParam_s, u8TfLut) == 113);
    assert!(::std::mem::offset_of!(MI_ISP_IQ_Nr3dParam_s, u8MotShpBlendLut) == 128);
};
pub type MI_ISP_IQ_Nr3dParam_t = MI_ISP_IQ_Nr3dParam_s;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct MI_ISP_IQ_Nr3dManualAttr_s {
    pub stParaAPI: MI_ISP_IQ_Nr3dParam_t,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_ISP_IQ_Nr3dManualAttr_s>() == 144);
    assert!(::std::mem::align_of::<MI_ISP_IQ_Nr3dManualAttr_s>() == 2);
    assert!(::std::mem::offset_of!(MI_ISP_IQ_Nr3dManualAttr_s, stParaAPI) == 0);
};
pub type MI_ISP_IQ_Nr3dManualAttr_t = MI_ISP_IQ_Nr3dManualAttr_s;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct MI_ISP_IQ_Nr3dAutoAttr_s {
    pub stParaAPI: [MI_ISP_IQ_Nr3dParam_t; 16usize],
}
const _: () = {
    assert!(::std::mem::size_of::<MI_ISP_IQ_Nr3dAutoAttr_s>() == 2304);
    assert!(::std::mem::align_of::<MI_ISP_IQ_Nr3dAutoAttr_s>() == 2);
    assert!(::std::mem::offset_of!(MI_ISP_IQ_Nr3dAutoAttr_s, stParaAPI) == 0);
};
pub type MI_ISP_IQ_Nr3dAutoAttr_t = MI_ISP_IQ_Nr3dAutoAttr_s;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MI_ISP_IQ_Nr3dType_s {
    pub bEnable: MI_ISP_IQ_Bool_e,
    pub bDbgEn: MI_ISP_IQ_Bool_e,
    pub enOpType: MI_ISP_IQ_OpType_e,
    pub stAuto: MI_ISP_IQ_Nr3dAutoAttr_t,
    pub stManual: MI_ISP_IQ_Nr3dManualAttr_t,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_ISP_IQ_Nr3dType_s>() == 2460);
    assert!(::std::mem::align_of::<MI_ISP_IQ_Nr3dType_s>() == 4);
    assert!(::std::mem::offset_of!(MI_ISP_IQ_Nr3dType_s, bEnable) == 0);
    assert!(::std::mem::offset_of!(MI_ISP_IQ_Nr3dType_s, bDbgEn) == 4);
    assert!(::std::mem::offset_of!(MI_ISP_IQ_Nr3dType_s, enOpType) == 8);
    assert!(::std::mem::offset_of!(MI_ISP_IQ_Nr3dType_s, stAuto) == 12);
    assert!(::std::mem::offset_of!(MI_ISP_IQ_Nr3dType_s, stManual) == 2316);
};
impl Default for MI_ISP_IQ_Nr3dType_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_ISP_IQ_Nr3dType_t = MI_ISP_IQ_Nr3dType_s;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MI_ISP_IQ_ParamInitInfoParam_s {
    pub bFlag: MI_ISP_IQ_Bool_e,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_ISP_IQ_ParamInitInfoParam_s>() == 4);
    assert!(::std::mem::align_of::<MI_ISP_IQ_ParamInitInfoParam_s>() == 4);
    assert!(::std::mem::offset_of!(MI_ISP_IQ_ParamInitInfoParam_s, bFlag) == 0);
};
impl Default for MI_ISP_IQ_ParamInitInfoParam_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_ISP_IQ_ParamInitInfoParam_t = MI_ISP_IQ_ParamInitInfoParam_s;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MI_ISP_IQ_ParamInitInfoType_s {
    pub stParaAPI: MI_ISP_IQ_ParamInitInfoParam_t,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_ISP_IQ_ParamInitInfoType_s>() == 4);
    assert!(::std::mem::align_of::<MI_ISP_IQ_ParamInitInfoType_s>() == 4);
    assert!(::std::mem::offset_of!(MI_ISP_IQ_ParamInitInfoType_s, stParaAPI) == 0);
};
impl Default for MI_ISP_IQ_ParamInitInfoType_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_ISP_IQ_ParamInitInfoType_t = MI_ISP_IQ_ParamInitInfoType_s;

api! {
    MI_ISP_CreateDevice: unsafe extern "C" fn(DevId: MI_ISP_DEV, pstDevAttr: *mut MI_ISP_DevAttr_t) -> MI_S32,
    MI_ISP_DestoryDevice: unsafe extern "C" fn(DevId: MI_ISP_DEV) -> MI_S32,
    MI_ISP_CreateChannel: unsafe extern "C" fn(
        DevId: MI_ISP_DEV,
        ChnId: MI_ISP_CHANNEL,
        pstChAttr: *mut MI_ISP_ChannelAttr_t,
    ) -> MI_S32,
    MI_ISP_DestroyChannel: unsafe extern "C" fn(DevId: MI_ISP_DEV, ChnId: MI_ISP_CHANNEL) -> MI_S32,
    MI_ISP_SetChnParam: unsafe extern "C" fn(
        DevId: MI_ISP_DEV,
        ChnId: MI_ISP_CHANNEL,
        pstChnParam: *mut MI_ISP_ChnParam_t,
    ) -> MI_S32,
    MI_ISP_GetChnParam: unsafe extern "C" fn(
        DevId: MI_ISP_DEV,
        ChnId: MI_ISP_CHANNEL,
        pstChnParam: *mut MI_ISP_ChnParam_t,
    ) -> MI_S32,
    MI_ISP_StartChannel: unsafe extern "C" fn(DevId: MI_ISP_DEV, ChnId: MI_ISP_CHANNEL) -> MI_S32,
    MI_ISP_StopChannel: unsafe extern "C" fn(DevId: MI_ISP_DEV, ChnId: MI_ISP_CHANNEL) -> MI_S32,
    MI_ISP_SetOutputPortParam: unsafe extern "C" fn(
        DevId: MI_ISP_DEV,
        ChnId: MI_ISP_CHANNEL,
        PortId: MI_ISP_PORT,
        pstOutPortParam: *mut MI_ISP_OutPortParam_t,
    ) -> MI_S32,
    MI_ISP_EnableOutputPort: unsafe extern "C" fn(
        DevId: MI_ISP_DEV,
        ChnId: MI_ISP_CHANNEL,
        PortId: MI_ISP_PORT,
    ) -> MI_S32,
    MI_ISP_DisableOutputPort: unsafe extern "C" fn(
        DevId: MI_ISP_DEV,
        ChnId: MI_ISP_CHANNEL,
        PortId: MI_ISP_PORT,
    ) -> MI_S32,
    MI_ISP_IQ_GetParaInitStatus: unsafe extern "C" fn(
        DevId: MI_U32,
        Channel: MI_U32,
        data: *mut MI_ISP_IQ_ParamInitInfoType_t,
    ) -> MI_S32,
    MI_ISP_IQ_GetNr3d: unsafe extern "C" fn(
        DevId: MI_U32,
        Channel: MI_U32,
        data: *mut MI_ISP_IQ_Nr3dType_t,
    ) -> MI_S32,
    MI_ISP_ApiCmdLoadBinFile: unsafe extern "C" fn(
        DevId: MI_U32,
        Channel: MI_U32,
        filepath: *mut ::std::os::raw::c_char,
        user_key: MI_U32,
    ) -> MI_S32,
}

pub(super) const ALGORITHM_DEPENDENCY: &std::ffi::CStr = c"MI_ISP_AE_QueryExposureInfo";
