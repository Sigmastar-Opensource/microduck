//! Bindings for `libmi_sys.so`.
// ABI declarations generated with bindgen 0.66.1 from the Iford SDK for ARMv7 hard-float.

use super::mi_common::*;

pub(super) const SONAME: &str = "libmi_sys.so";

pub const E_MI_MODULE_ID_IVE: MI_ModuleId_e = 0;
pub const E_MI_MODULE_ID_VDF: MI_ModuleId_e = 1;
pub const E_MI_MODULE_ID_VENC: MI_ModuleId_e = 2;
pub const E_MI_MODULE_ID_RGN: MI_ModuleId_e = 3;
pub const E_MI_MODULE_ID_AI: MI_ModuleId_e = 4;
pub const E_MI_MODULE_ID_AO: MI_ModuleId_e = 5;
pub const E_MI_MODULE_ID_VIF: MI_ModuleId_e = 6;
pub const E_MI_MODULE_ID_VPE: MI_ModuleId_e = 7;
pub const E_MI_MODULE_ID_VDEC: MI_ModuleId_e = 8;
pub const E_MI_MODULE_ID_SYS: MI_ModuleId_e = 9;
pub const E_MI_MODULE_ID_FB: MI_ModuleId_e = 10;
pub const E_MI_MODULE_ID_HDMI: MI_ModuleId_e = 11;
pub const E_MI_MODULE_ID_DIVP: MI_ModuleId_e = 12;
pub const E_MI_MODULE_ID_GFX: MI_ModuleId_e = 13;
pub const E_MI_MODULE_ID_VDISP: MI_ModuleId_e = 14;
pub const E_MI_MODULE_ID_DISP: MI_ModuleId_e = 15;
pub const E_MI_MODULE_ID_OS: MI_ModuleId_e = 16;
pub const E_MI_MODULE_ID_IAE: MI_ModuleId_e = 17;
pub const E_MI_MODULE_ID_MD: MI_ModuleId_e = 18;
pub const E_MI_MODULE_ID_OD: MI_ModuleId_e = 19;
pub const E_MI_MODULE_ID_SHADOW: MI_ModuleId_e = 20;
pub const E_MI_MODULE_ID_WARP: MI_ModuleId_e = 21;
pub const E_MI_MODULE_ID_UAC: MI_ModuleId_e = 22;
pub const E_MI_MODULE_ID_LDC: MI_ModuleId_e = 23;
pub const E_MI_MODULE_ID_SD: MI_ModuleId_e = 24;
pub const E_MI_MODULE_ID_PANEL: MI_ModuleId_e = 25;
pub const E_MI_MODULE_ID_CIPHER: MI_ModuleId_e = 26;
pub const E_MI_MODULE_ID_SNR: MI_ModuleId_e = 27;
pub const E_MI_MODULE_ID_WLAN: MI_ModuleId_e = 28;
pub const E_MI_MODULE_ID_IPU: MI_ModuleId_e = 29;
pub const E_MI_MODULE_ID_MIPITX: MI_ModuleId_e = 30;
pub const E_MI_MODULE_ID_GYRO: MI_ModuleId_e = 31;
pub const E_MI_MODULE_ID_JPD: MI_ModuleId_e = 32;
pub const E_MI_MODULE_ID_ISP: MI_ModuleId_e = 33;
pub const E_MI_MODULE_ID_SCL: MI_ModuleId_e = 34;
pub const E_MI_MODULE_ID_WBC: MI_ModuleId_e = 35;
pub const E_MI_MODULE_ID_DSP: MI_ModuleId_e = 36;
pub const E_MI_MODULE_ID_PCIE: MI_ModuleId_e = 37;
pub const E_MI_MODULE_ID_DUMMY: MI_ModuleId_e = 38;
pub const E_MI_MODULE_ID_NIR: MI_ModuleId_e = 39;
pub const E_MI_MODULE_ID_DPU: MI_ModuleId_e = 40;
pub const E_MI_MODULE_ID_HVP: MI_ModuleId_e = 41;
pub const E_MI_MODULE_ID_HDMIRX: MI_ModuleId_e = 42;
pub const E_MI_MODULE_ID_PSPI: MI_ModuleId_e = 43;
pub const E_MI_MODULE_ID_IQSERVER: MI_ModuleId_e = 44;
pub const E_MI_MODULE_ID_DEBUG: MI_ModuleId_e = 45;
pub const E_MI_MODULE_ID_MAX: MI_ModuleId_e = 46;
pub type MI_ModuleId_e = ::std::os::raw::c_uint;
pub type MI_SYS_BUF_HANDLE = MI_HANDLE;
pub const E_MI_SYS_DATA_PRECISION_8BPP: MI_SYS_DataPrecision_e = 0;
pub const E_MI_SYS_DATA_PRECISION_10BPP: MI_SYS_DataPrecision_e = 1;
pub const E_MI_SYS_DATA_PRECISION_12BPP: MI_SYS_DataPrecision_e = 2;
pub const E_MI_SYS_DATA_PRECISION_14BPP: MI_SYS_DataPrecision_e = 3;
pub const E_MI_SYS_DATA_PRECISION_16BPP: MI_SYS_DataPrecision_e = 4;
pub const E_MI_SYS_DATA_PRECISION_MAX: MI_SYS_DataPrecision_e = 5;
pub type MI_SYS_DataPrecision_e = ::std::os::raw::c_uint;
pub const E_MI_SYS_PIXEL_BAYERID_RG: MI_SYS_BayerId_e = 0;
pub const E_MI_SYS_PIXEL_BAYERID_GR: MI_SYS_BayerId_e = 1;
pub const E_MI_SYS_PIXEL_BAYERID_BG: MI_SYS_BayerId_e = 2;
pub const E_MI_SYS_PIXEL_BAYERID_GB: MI_SYS_BayerId_e = 3;
pub const E_MI_SYS_PIXEL_RGBIR_R0: MI_SYS_BayerId_e = 4;
pub const E_MI_SYS_PIXEL_RGBIR_G0: MI_SYS_BayerId_e = 5;
pub const E_MI_SYS_PIXEL_RGBIR_B0: MI_SYS_BayerId_e = 6;
pub const E_MI_SYS_PIXEL_RGBIR_G1: MI_SYS_BayerId_e = 7;
pub const E_MI_SYS_PIXEL_RGBIR_G2: MI_SYS_BayerId_e = 8;
pub const E_MI_SYS_PIXEL_RGBIR_I0: MI_SYS_BayerId_e = 9;
pub const E_MI_SYS_PIXEL_RGBIR_G3: MI_SYS_BayerId_e = 10;
pub const E_MI_SYS_PIXEL_RGBIR_I1: MI_SYS_BayerId_e = 11;
pub const E_MI_SYS_PIXEL_BAYERID_MAX: MI_SYS_BayerId_e = 12;
pub type MI_SYS_BayerId_e = ::std::os::raw::c_uint;
pub const E_MI_SYS_PIXEL_FRAME_YUV422_YUYV: MI_SYS_PixelFormat_e = 0;
pub const E_MI_SYS_PIXEL_FRAME_ARGB8888: MI_SYS_PixelFormat_e = 1;
pub const E_MI_SYS_PIXEL_FRAME_ABGR8888: MI_SYS_PixelFormat_e = 2;
pub const E_MI_SYS_PIXEL_FRAME_BGRA8888: MI_SYS_PixelFormat_e = 3;
pub const E_MI_SYS_PIXEL_FRAME_RGB565: MI_SYS_PixelFormat_e = 4;
pub const E_MI_SYS_PIXEL_FRAME_ARGB1555: MI_SYS_PixelFormat_e = 5;
pub const E_MI_SYS_PIXEL_FRAME_ARGB4444: MI_SYS_PixelFormat_e = 6;
pub const E_MI_SYS_PIXEL_FRAME_I2: MI_SYS_PixelFormat_e = 7;
pub const E_MI_SYS_PIXEL_FRAME_I4: MI_SYS_PixelFormat_e = 8;
pub const E_MI_SYS_PIXEL_FRAME_I8: MI_SYS_PixelFormat_e = 9;
pub const E_MI_SYS_PIXEL_FRAME_YUV_SEMIPLANAR_422: MI_SYS_PixelFormat_e = 10;
pub const E_MI_SYS_PIXEL_FRAME_YUV_SEMIPLANAR_420: MI_SYS_PixelFormat_e = 11;
pub const E_MI_SYS_PIXEL_FRAME_YUV_SEMIPLANAR_420_NV21: MI_SYS_PixelFormat_e = 12;
pub const E_MI_SYS_PIXEL_FRAME_YUV_TILE_420: MI_SYS_PixelFormat_e = 13;
pub const E_MI_SYS_PIXEL_FRAME_YUV422_UYVY: MI_SYS_PixelFormat_e = 14;
pub const E_MI_SYS_PIXEL_FRAME_YUV422_YVYU: MI_SYS_PixelFormat_e = 15;
pub const E_MI_SYS_PIXEL_FRAME_YUV422_VYUY: MI_SYS_PixelFormat_e = 16;
pub const E_MI_SYS_PIXEL_FRAME_YUV422_PLANAR: MI_SYS_PixelFormat_e = 17;
pub const E_MI_SYS_PIXEL_FRAME_YUV420_PLANAR: MI_SYS_PixelFormat_e = 18;
pub const E_MI_SYS_PIXEL_FRAME_FBC_420: MI_SYS_PixelFormat_e = 19;
pub const E_MI_SYS_PIXEL_FRAME_RGB_BAYER_BASE: MI_SYS_PixelFormat_e = 20;
pub const E_MI_SYS_PIXEL_FRAME_RGB_BAYER_NUM: MI_SYS_PixelFormat_e = 79;
pub const E_MI_SYS_PIXEL_FRAME_RGB888: MI_SYS_PixelFormat_e = 80;
pub const E_MI_SYS_PIXEL_FRAME_BGR888: MI_SYS_PixelFormat_e = 81;
pub const E_MI_SYS_PIXEL_FRAME_GRAY8: MI_SYS_PixelFormat_e = 82;
pub const E_MI_SYS_PIXEL_FRAME_RGB101010: MI_SYS_PixelFormat_e = 83;
pub const E_MI_SYS_PIXEL_FRAME_RGB888_PLANAR: MI_SYS_PixelFormat_e = 84;
pub const E_MI_SYS_PIXEL_FRAME_FORMAT_MAX: MI_SYS_PixelFormat_e = 85;
pub type MI_SYS_PixelFormat_e = ::std::os::raw::c_uint;
pub const E_MI_SYS_COMPRESS_MODE_NONE: MI_SYS_CompressMode_e = 0;
pub const E_MI_SYS_COMPRESS_MODE_SEG: MI_SYS_CompressMode_e = 1;
pub const E_MI_SYS_COMPRESS_MODE_LINE: MI_SYS_CompressMode_e = 2;
pub const E_MI_SYS_COMPRESS_MODE_FRAME: MI_SYS_CompressMode_e = 3;
pub const E_MI_SYS_COMPRESS_MODE_TO_8BIT: MI_SYS_CompressMode_e = 4;
pub const E_MI_SYS_COMPRESS_MODE_TO_6BIT: MI_SYS_CompressMode_e = 5;
pub const E_MI_SYS_COMPRESS_MODE_IFC: MI_SYS_CompressMode_e = 6;
pub const E_MI_SYS_COMPRESS_MODE_SFBC0: MI_SYS_CompressMode_e = 7;
pub const E_MI_SYS_COMPRESS_MODE_SFBC1: MI_SYS_CompressMode_e = 8;
pub const E_MI_SYS_COMPRESS_MODE_SFBC2: MI_SYS_CompressMode_e = 9;
pub const E_MI_SYS_COMPRESS_MODE_BUTT: MI_SYS_CompressMode_e = 10;
pub type MI_SYS_CompressMode_e = ::std::os::raw::c_uint;
pub const E_MI_SYS_FRAME_SCAN_MODE_PROGRESSIVE: MI_SYS_FrameScanMode_e = 0;
pub const E_MI_SYS_FRAME_SCAN_MODE_INTERLACE: MI_SYS_FrameScanMode_e = 1;
pub const E_MI_SYS_FRAME_SCAN_MODE_MAX: MI_SYS_FrameScanMode_e = 2;
pub type MI_SYS_FrameScanMode_e = ::std::os::raw::c_uint;
pub const E_MI_SYS_FIELDTYPE_NONE: MI_SYS_FieldType_e = 0;
pub const E_MI_SYS_FIELDTYPE_TOP: MI_SYS_FieldType_e = 1;
pub const E_MI_SYS_FIELDTYPE_BOTTOM: MI_SYS_FieldType_e = 2;
pub const E_MI_SYS_FIELDTYPE_BOTH: MI_SYS_FieldType_e = 3;
pub const E_MI_SYS_FIELDTYPE_NUM: MI_SYS_FieldType_e = 4;
pub type MI_SYS_FieldType_e = ::std::os::raw::c_uint;
pub const E_MI_SYS_ROTATE_NONE: MI_SYS_Rotate_e = 0;
pub const E_MI_SYS_ROTATE_90: MI_SYS_Rotate_e = 1;
pub const E_MI_SYS_ROTATE_180: MI_SYS_Rotate_e = 2;
pub const E_MI_SYS_ROTATE_270: MI_SYS_Rotate_e = 3;
pub const E_MI_SYS_ROTATE_NUM: MI_SYS_Rotate_e = 4;
pub type MI_SYS_Rotate_e = ::std::os::raw::c_uint;
pub const E_MI_SYS_BIND_TYPE_FRAME_BASE: MI_SYS_BindType_e = 1;
pub const E_MI_SYS_BIND_TYPE_SW_LOW_LATENCY: MI_SYS_BindType_e = 2;
pub const E_MI_SYS_BIND_TYPE_REALTIME: MI_SYS_BindType_e = 4;
pub const E_MI_SYS_BIND_TYPE_HW_AUTOSYNC: MI_SYS_BindType_e = 8;
pub const E_MI_SYS_BIND_TYPE_HW_RING: MI_SYS_BindType_e = 16;
pub type MI_SYS_BindType_e = ::std::os::raw::c_uint;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MI_SYS_ChnPort_s {
    pub eModId: MI_ModuleId_e,
    pub u32DevId: MI_U32,
    pub u32ChnId: MI_U32,
    pub u32PortId: MI_U32,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_SYS_ChnPort_s>() == 16);
    assert!(::std::mem::align_of::<MI_SYS_ChnPort_s>() == 4);
    assert!(::std::mem::offset_of!(MI_SYS_ChnPort_s, eModId) == 0);
    assert!(::std::mem::offset_of!(MI_SYS_ChnPort_s, u32DevId) == 4);
    assert!(::std::mem::offset_of!(MI_SYS_ChnPort_s, u32ChnId) == 8);
    assert!(::std::mem::offset_of!(MI_SYS_ChnPort_s, u32PortId) == 12);
};
impl Default for MI_SYS_ChnPort_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_SYS_ChnPort_t = MI_SYS_ChnPort_s;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct MI_SYS_WindowRect_s {
    pub u16X: MI_U16,
    pub u16Y: MI_U16,
    pub u16Width: MI_U16,
    pub u16Height: MI_U16,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_SYS_WindowRect_s>() == 8);
    assert!(::std::mem::align_of::<MI_SYS_WindowRect_s>() == 2);
    assert!(::std::mem::offset_of!(MI_SYS_WindowRect_s, u16X) == 0);
    assert!(::std::mem::offset_of!(MI_SYS_WindowRect_s, u16Y) == 2);
    assert!(::std::mem::offset_of!(MI_SYS_WindowRect_s, u16Width) == 4);
    assert!(::std::mem::offset_of!(MI_SYS_WindowRect_s, u16Height) == 6);
};
pub type MI_SYS_WindowRect_t = MI_SYS_WindowRect_s;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct MI_SYS_WindowSize_s {
    pub u16Width: MI_U16,
    pub u16Height: MI_U16,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_SYS_WindowSize_s>() == 4);
    assert!(::std::mem::align_of::<MI_SYS_WindowSize_s>() == 2);
    assert!(::std::mem::offset_of!(MI_SYS_WindowSize_s, u16Width) == 0);
    assert!(::std::mem::offset_of!(MI_SYS_WindowSize_s, u16Height) == 2);
};
pub type MI_SYS_WindowSize_t = MI_SYS_WindowSize_s;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MI_SYS_Version_s {
    pub u8Version: [MI_U8; 128usize],
}
const _: () = {
    assert!(::std::mem::size_of::<MI_SYS_Version_s>() == 128);
    assert!(::std::mem::align_of::<MI_SYS_Version_s>() == 1);
    assert!(::std::mem::offset_of!(MI_SYS_Version_s, u8Version) == 0);
};
impl Default for MI_SYS_Version_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_SYS_Version_t = MI_SYS_Version_s;

api! {
    MI_SYS_Init: unsafe extern "C" fn(u16SocId: MI_U16) -> MI_S32,
    MI_SYS_Exit: unsafe extern "C" fn(u16SocId: MI_U16) -> MI_S32,
    #[cfg(feature = "media")]
    MI_SYS_BindChnPort: unsafe extern "C" fn(
        u16SocId: MI_U16,
        pstSrcChnPort: *mut MI_SYS_ChnPort_t,
        pstDstChnPort: *mut MI_SYS_ChnPort_t,
        u32SrcFrmrate: MI_U32,
        u32DstFrmrate: MI_U32,
        eBindType: MI_SYS_BindType_e,
        u32BindParam: MI_U32,
    ) -> MI_S32,
    #[cfg(feature = "media")]
    MI_SYS_UnBindChnPort: unsafe extern "C" fn(
        u16SocId: MI_U16,
        pstSrcChnPort: *mut MI_SYS_ChnPort_t,
        pstDstChnPort: *mut MI_SYS_ChnPort_t,
    ) -> MI_S32,
    MI_SYS_GetVersion: unsafe extern "C" fn(u16SocId: MI_U16, pstVersion: *mut MI_SYS_Version_t) -> MI_S32,
    #[cfg(feature = "media")]
    MI_SYS_InitPtsBase: unsafe extern "C" fn(u16SocId: MI_U16, u64PtsBase: MI_U64) -> MI_S32,
    #[cfg(feature = "media")]
    MI_SYS_SyncPts: unsafe extern "C" fn(u16SocId: MI_U16, u64Pts: MI_U64) -> MI_S32,
    #[cfg(feature = "media")]
    MI_SYS_SetChnOutputPortDepth: unsafe extern "C" fn(
        u16SocId: MI_U16,
        pstChnPort: *mut MI_SYS_ChnPort_t,
        u32UserFrameDepth: MI_U32,
        u32BufQueueDepth: MI_U32,
    ) -> MI_S32,
    #[cfg(feature = "ipu")]
    MI_SYS_MMA_Alloc: unsafe extern "C" fn(
        u16SocId: MI_U16,
        pstMMAHeapName: *mut MI_U8,
        u32BlkSize: MI_U32,
        phyAddr: *mut MI_PHY,
    ) -> MI_S32,
    #[cfg(feature = "ipu")]
    MI_SYS_MMA_Free: unsafe extern "C" fn(u16SocId: MI_U16, phyAddr: MI_PHY) -> MI_S32,
    #[cfg(feature = "ipu")]
    MI_SYS_Mmap: unsafe extern "C" fn(
        phyAddr: MI_U64,
        u32Size: MI_U32,
        ppVirtualAddress: *mut *mut ::std::os::raw::c_void,
        bCache: MI_BOOL,
    ) -> MI_S32,
    #[cfg(feature = "ipu")]
    MI_SYS_Munmap: unsafe extern "C" fn(
        pVirtualAddress: *mut ::std::os::raw::c_void,
        u32Size: MI_U32,
    ) -> MI_S32,
    #[cfg(feature = "ipu")]
    MI_SYS_FlushInvCache: unsafe extern "C" fn(
        pVirtualAddress: *mut ::std::os::raw::c_void,
        u32Length: MI_U32,
    ) -> MI_S32,
}
