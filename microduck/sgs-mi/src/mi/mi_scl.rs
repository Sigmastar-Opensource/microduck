//! Bindings for `libmi_scl.so`.
// ABI declarations generated with bindgen 0.66.1 from the Iford SDK for ARMv7 hard-float.

use super::{mi_common::*, mi_sys::*};

pub(super) const SONAME: &str = "libmi_scl.so";
pub const E_MI_SCL_HWSCL0: u32 = 0x0001;
pub const E_MI_SCL_HWSCL1: u32 = 0x0002;

pub type MI_SCL_DEV = MI_U32;
pub type MI_SCL_CHANNEL = MI_U32;
pub type MI_SCL_PORT = MI_U32;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct MI_SCL_DevAttr_s {
    pub u32NeedUseHWOutPortMask: MI_U32,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_SCL_DevAttr_s>() == 4);
    assert!(::std::mem::align_of::<MI_SCL_DevAttr_s>() == 4);
    assert!(::std::mem::offset_of!(MI_SCL_DevAttr_s, u32NeedUseHWOutPortMask) == 0);
};
pub type MI_SCL_DevAttr_t = MI_SCL_DevAttr_s;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct MI_SCL_ChannelAttr_s {
    pub u32Reserved: MI_U32,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_SCL_ChannelAttr_s>() == 4);
    assert!(::std::mem::align_of::<MI_SCL_ChannelAttr_s>() == 4);
    assert!(::std::mem::offset_of!(MI_SCL_ChannelAttr_s, u32Reserved) == 0);
};
pub type MI_SCL_ChannelAttr_t = MI_SCL_ChannelAttr_s;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MI_SCL_ChnParam_s {
    pub eRot: MI_SYS_Rotate_e,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_SCL_ChnParam_s>() == 4);
    assert!(::std::mem::align_of::<MI_SCL_ChnParam_s>() == 4);
    assert!(::std::mem::offset_of!(MI_SCL_ChnParam_s, eRot) == 0);
};
impl Default for MI_SCL_ChnParam_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_SCL_ChnParam_t = MI_SCL_ChnParam_s;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MI_SCL_OutPortParam_s {
    pub stSCLOutCropRect: MI_SYS_WindowRect_t,
    pub stSCLOutputSize: MI_SYS_WindowSize_t,
    pub bMirror: MI_BOOL,
    pub bFlip: MI_BOOL,
    pub ePixelFormat: MI_SYS_PixelFormat_e,
    pub eCompressMode: MI_SYS_CompressMode_e,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_SCL_OutPortParam_s>() == 24);
    assert!(::std::mem::align_of::<MI_SCL_OutPortParam_s>() == 4);
    assert!(::std::mem::offset_of!(MI_SCL_OutPortParam_s, stSCLOutCropRect) == 0);
    assert!(::std::mem::offset_of!(MI_SCL_OutPortParam_s, stSCLOutputSize) == 8);
    assert!(::std::mem::offset_of!(MI_SCL_OutPortParam_s, bMirror) == 12);
    assert!(::std::mem::offset_of!(MI_SCL_OutPortParam_s, bFlip) == 13);
    assert!(::std::mem::offset_of!(MI_SCL_OutPortParam_s, ePixelFormat) == 16);
    assert!(::std::mem::offset_of!(MI_SCL_OutPortParam_s, eCompressMode) == 20);
};
impl Default for MI_SCL_OutPortParam_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_SCL_OutPortParam_t = MI_SCL_OutPortParam_s;

api! {
    MI_SCL_CreateDevice: unsafe extern "C" fn(DevId: MI_SCL_DEV, pstSclDevAttr: *mut MI_SCL_DevAttr_t) -> MI_S32,
    MI_SCL_DestroyDevice: unsafe extern "C" fn(DevId: MI_SCL_DEV) -> MI_S32,
    MI_SCL_CreateChannel: unsafe extern "C" fn(
        DevId: MI_SCL_DEV,
        ChnId: MI_SCL_CHANNEL,
        pstChnAttr: *mut MI_SCL_ChannelAttr_t,
    ) -> MI_S32,
    MI_SCL_DestroyChannel: unsafe extern "C" fn(DevId: MI_SCL_DEV, ChnId: MI_SCL_CHANNEL) -> MI_S32,
    MI_SCL_SetChnParam: unsafe extern "C" fn(
        DevId: MI_SCL_DEV,
        ChnId: MI_SCL_CHANNEL,
        pstChnParam: *mut MI_SCL_ChnParam_t,
    ) -> MI_S32,
    MI_SCL_StartChannel: unsafe extern "C" fn(DevId: MI_SCL_DEV, ChnId: MI_SCL_CHANNEL) -> MI_S32,
    MI_SCL_StopChannel: unsafe extern "C" fn(DevId: MI_SCL_DEV, ChnId: MI_SCL_CHANNEL) -> MI_S32,
    MI_SCL_SetOutputPortParam: unsafe extern "C" fn(
        DevId: MI_SCL_DEV,
        ChnId: MI_SCL_CHANNEL,
        PortId: MI_SCL_PORT,
        pstOutPortParam: *mut MI_SCL_OutPortParam_t,
    ) -> MI_S32,
    MI_SCL_EnableOutputPort: unsafe extern "C" fn(
        DevId: MI_SCL_DEV,
        ChnId: MI_SCL_CHANNEL,
        PortId: MI_SCL_PORT,
    ) -> MI_S32,
    MI_SCL_DisableOutputPort: unsafe extern "C" fn(
        DevId: MI_SCL_DEV,
        ChnId: MI_SCL_CHANNEL,
        PortId: MI_SCL_PORT,
    ) -> MI_S32,
}
