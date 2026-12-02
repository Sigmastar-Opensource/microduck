//! Bindings for `libmi_venc.so`.
// ABI declarations generated with bindgen 0.66.1 from the Iford SDK for ARMv7 hard-float.

use super::{mi_common::*, mi_sys::*};

pub(super) const SONAME: &str = "libmi_venc.so";
pub const MI_VENC_DEV_ID_JPEG_0: u32 = 8;
pub type MI_VENC_DEV = MI_S32;
pub type MI_VENC_CHN = MI_S32;

pub const E_MI_VENC_MODTYPE_VENC: MI_VENC_ModType_e = 1;
pub const E_MI_VENC_MODTYPE_H264E: MI_VENC_ModType_e = 2;
pub const E_MI_VENC_MODTYPE_H265E: MI_VENC_ModType_e = 3;
pub const E_MI_VENC_MODTYPE_JPEGE: MI_VENC_ModType_e = 4;
pub const E_MI_VENC_MODTYPE_AV1: MI_VENC_ModType_e = 5;
pub const E_MI_VENC_MODTYPE_MAX: MI_VENC_ModType_e = 6;
pub type MI_VENC_ModType_e = ::std::os::raw::c_uint;
pub const E_MI_VENC_BASE_IDR: MI_VENC_H264eRefType_e = 0;
pub const E_MI_VENC_BASE_P_REFTOIDR: MI_VENC_H264eRefType_e = 1;
pub const E_MI_VENC_BASE_P_REFBYBASE: MI_VENC_H264eRefType_e = 2;
pub const E_MI_VENC_BASE_P_REFBYENHANCE: MI_VENC_H264eRefType_e = 3;
pub const E_MI_VENC_ENHANCE_P_REFBYENHANCE: MI_VENC_H264eRefType_e = 4;
pub const E_MI_VENC_ENHANCE_P_NOTFORREF: MI_VENC_H264eRefType_e = 5;
pub const E_MI_VENC_BASE_SWITCH_FRAME: MI_VENC_H264eRefType_e = 6;
pub const E_MI_VENC_REF_TYPE_MAX: MI_VENC_H264eRefType_e = 7;
pub type MI_VENC_H264eRefType_e = ::std::os::raw::c_uint;
pub use self::MI_VENC_H264eRefType_e as MI_VENC_H265eRefType_e;
pub use self::MI_VENC_H264eRefType_e as MI_VENC_Av1eRefType_e;
pub const E_MI_VENC_H264E_NALU_PSLICE: MI_VENC_H264eNaluType_e = 1;
pub const E_MI_VENC_H264E_NALU_ISLICE: MI_VENC_H264eNaluType_e = 5;
pub const E_MI_VENC_H264E_NALU_SEI: MI_VENC_H264eNaluType_e = 6;
pub const E_MI_VENC_H264E_NALU_SPS: MI_VENC_H264eNaluType_e = 7;
pub const E_MI_VENC_H264E_NALU_PPS: MI_VENC_H264eNaluType_e = 8;
pub const E_MI_VENC_H264E_NALU_IPSLICE: MI_VENC_H264eNaluType_e = 9;
pub const E_MI_VENC_H264E_NALU_PREFIX: MI_VENC_H264eNaluType_e = 14;
pub const E_MI_VENC_H264E_NALU_MAX: MI_VENC_H264eNaluType_e = 15;
pub type MI_VENC_H264eNaluType_e = ::std::os::raw::c_uint;
pub const E_MI_VENC_H264E_REFSLICE_FOR_1X: MI_VENC_H264eRefSliceType_e = 1;
pub const E_MI_VENC_H264E_REFSLICE_FOR_2X: MI_VENC_H264eRefSliceType_e = 2;
pub const E_MI_VENC_H264E_REFSLICE_FOR_4X: MI_VENC_H264eRefSliceType_e = 3;
pub const E_MI_VENC_H264E_REFSLICE_FOR_MAX: MI_VENC_H264eRefSliceType_e = 5;
pub type MI_VENC_H264eRefSliceType_e = ::std::os::raw::c_uint;
pub const E_MI_VENC_JPEGE_PACK_ECS: MI_VENC_JpegePackType_e = 5;
pub const E_MI_VENC_JPEGE_PACK_APP: MI_VENC_JpegePackType_e = 6;
pub const E_MI_VENC_JPEGE_PACK_VDO: MI_VENC_JpegePackType_e = 7;
pub const E_MI_VENC_JPEGE_PACK_PIC: MI_VENC_JpegePackType_e = 8;
pub const E_MI_VENC_JPEGE_PACK_MAX: MI_VENC_JpegePackType_e = 9;
pub type MI_VENC_JpegePackType_e = ::std::os::raw::c_uint;
pub const E_MI_VENC_H265E_NALU_PSLICE: MI_VENC_H265eNaluType_e = 1;
pub const E_MI_VENC_H265E_NALU_ISLICE: MI_VENC_H265eNaluType_e = 19;
pub const E_MI_VENC_H265E_NALU_VPS: MI_VENC_H265eNaluType_e = 32;
pub const E_MI_VENC_H265E_NALU_SPS: MI_VENC_H265eNaluType_e = 33;
pub const E_MI_VENC_H265E_NALU_PPS: MI_VENC_H265eNaluType_e = 34;
pub const E_MI_VENC_H265E_NALU_SEI: MI_VENC_H265eNaluType_e = 39;
pub const E_MI_VENC_H265E_NALU_MAX: MI_VENC_H265eNaluType_e = 40;
pub type MI_VENC_H265eNaluType_e = ::std::os::raw::c_uint;
pub const E_MI_VENC_RC_MODE_H264CBR: MI_VENC_RcMode_e = 1;
pub const E_MI_VENC_RC_MODE_H264VBR: MI_VENC_RcMode_e = 2;
pub const E_MI_VENC_RC_MODE_H264FIXQP: MI_VENC_RcMode_e = 3;
pub const E_MI_VENC_RC_MODE_H264AVBR: MI_VENC_RcMode_e = 4;
pub const E_MI_VENC_RC_MODE_H264UBR: MI_VENC_RcMode_e = 5;
pub const E_MI_VENC_RC_MODE_MJPEGCBR: MI_VENC_RcMode_e = 6;
pub const E_MI_VENC_RC_MODE_MJPEGVBR: MI_VENC_RcMode_e = 7;
pub const E_MI_VENC_RC_MODE_MJPEGFIXQP: MI_VENC_RcMode_e = 8;
pub const E_MI_VENC_RC_MODE_H265CBR: MI_VENC_RcMode_e = 9;
pub const E_MI_VENC_RC_MODE_H265VBR: MI_VENC_RcMode_e = 10;
pub const E_MI_VENC_RC_MODE_H265FIXQP: MI_VENC_RcMode_e = 11;
pub const E_MI_VENC_RC_MODE_H265AVBR: MI_VENC_RcMode_e = 12;
pub const E_MI_VENC_RC_MODE_H265UBR: MI_VENC_RcMode_e = 13;
pub const E_MI_VENC_RC_MODE_AV1CBR: MI_VENC_RcMode_e = 14;
pub const E_MI_VENC_RC_MODE_AV1VBR: MI_VENC_RcMode_e = 15;
pub const E_MI_VENC_RC_MODE_AV1FIXQP: MI_VENC_RcMode_e = 16;
pub const E_MI_VENC_RC_MODE_AV1AVBR: MI_VENC_RcMode_e = 17;
pub const E_MI_VENC_RC_MODE_AV1UBR: MI_VENC_RcMode_e = 18;
pub const E_MI_VENC_RC_MODE_CBR: MI_VENC_RcMode_e = 19;
pub const E_MI_VENC_RC_MODE_VBR: MI_VENC_RcMode_e = 20;
pub const E_MI_VENC_RC_MODE_AVBR: MI_VENC_RcMode_e = 21;
pub const E_MI_VENC_RC_MODE_UBR: MI_VENC_RcMode_e = 22;
pub const E_MI_VENC_RC_MODE_CVBR: MI_VENC_RcMode_e = 23;
pub const E_MI_VENC_RC_MODE_FIXQP: MI_VENC_RcMode_e = 24;
pub const E_MI_VENC_RC_MODE_MAX: MI_VENC_RcMode_e = 25;
pub type MI_VENC_RcMode_e = ::std::os::raw::c_uint;
pub const E_MI_VENC_AV1_OBU_SEQUENCE_HEADER: MI_VENC_Av1ObuType_e = 1;
pub const E_MI_VENC_AV1_OBU_TEMPORAL_DELIMITER: MI_VENC_Av1ObuType_e = 2;
pub const E_MI_VENC_AV1_OBU_METADATA: MI_VENC_Av1ObuType_e = 5;
pub const E_MI_VENC_AV1_OBU_FRAME: MI_VENC_Av1ObuType_e = 6;
pub const E_MI_VENC_AV1_OBU_MAX: MI_VENC_Av1ObuType_e = 16;
pub type MI_VENC_Av1ObuType_e = ::std::os::raw::c_uint;
pub const E_MI_VENC_UBR_MODE_DEFAULT: MI_VENC_UbrMode_e = 0;
pub const E_MI_VENC_UBR_MODE_PIC_BIT_DISABLE: MI_VENC_UbrMode_e = 1;
pub const E_MI_VENC_UBR_MODE_FIXED_BLOCK_QP: MI_VENC_UbrMode_e = 2;
pub const E_MI_VENC_UBR_MODE_MAX: MI_VENC_UbrMode_e = 3;
pub type MI_VENC_UbrMode_e = ::std::os::raw::c_uint;
#[repr(C)]
#[derive(Copy, Clone)]
pub union MI_VENC_DataType_s {
    pub eH264EType: MI_VENC_H264eNaluType_e,
    pub eJPEGEType: MI_VENC_JpegePackType_e,
    pub eH265EType: MI_VENC_H265eNaluType_e,
    pub eAv1Type: MI_VENC_Av1ObuType_e,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VENC_DataType_s>() == 4);
    assert!(::std::mem::align_of::<MI_VENC_DataType_s>() == 4);
    assert!(::std::mem::offset_of!(MI_VENC_DataType_s, eH264EType) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_DataType_s, eJPEGEType) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_DataType_s, eH265EType) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_DataType_s, eAv1Type) == 0);
};
impl Default for MI_VENC_DataType_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_VENC_DataType_t = MI_VENC_DataType_s;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MI_VENC_PackInfo_s {
    pub stPackType: MI_VENC_DataType_t,
    pub u32PackOffset: MI_U32,
    pub u32PackLength: MI_U32,
    pub u32SliceId: MI_U32,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VENC_PackInfo_s>() == 16);
    assert!(::std::mem::align_of::<MI_VENC_PackInfo_s>() == 4);
    assert!(::std::mem::offset_of!(MI_VENC_PackInfo_s, stPackType) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_PackInfo_s, u32PackOffset) == 4);
    assert!(::std::mem::offset_of!(MI_VENC_PackInfo_s, u32PackLength) == 8);
    assert!(::std::mem::offset_of!(MI_VENC_PackInfo_s, u32SliceId) == 12);
};
impl Default for MI_VENC_PackInfo_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_VENC_PackInfo_t = MI_VENC_PackInfo_s;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct MI_VENC_MdInfo_s {
    pub u16SadRangeRatio: [MI_U16; 16usize],
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VENC_MdInfo_s>() == 32);
    assert!(::std::mem::align_of::<MI_VENC_MdInfo_s>() == 2);
    assert!(::std::mem::offset_of!(MI_VENC_MdInfo_s, u16SadRangeRatio) == 0);
};
pub type MI_VENC_MdInfo_t = MI_VENC_MdInfo_s;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MI_VENC_Pack_s {
    pub phyAddr: MI_PHY,
    pub pu8Addr: *mut MI_U8,
    pub u32Len: MI_U32,
    pub u64PTS: MI_U64,
    pub bFrameEnd: MI_BOOL,
    pub stDataType: MI_VENC_DataType_t,
    pub u32Offset: MI_U32,
    pub u32DataNum: MI_U32,
    pub u8FrameQP: MI_U8,
    pub s32PocNum: MI_S32,
    pub u32Gradient: MI_U32,
    pub asackInfo: [MI_VENC_PackInfo_t; 8usize],
    pub stMdInfo: MI_VENC_MdInfo_t,
    pub u8MdInfoSadRangeNum: MI_U8,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VENC_Pack_s>() == 216);
    assert!(::std::mem::align_of::<MI_VENC_Pack_s>() == 8);
    assert!(::std::mem::offset_of!(MI_VENC_Pack_s, phyAddr) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_Pack_s, pu8Addr) == 8);
    assert!(::std::mem::offset_of!(MI_VENC_Pack_s, u32Len) == 12);
    assert!(::std::mem::offset_of!(MI_VENC_Pack_s, u64PTS) == 16);
    assert!(::std::mem::offset_of!(MI_VENC_Pack_s, bFrameEnd) == 24);
    assert!(::std::mem::offset_of!(MI_VENC_Pack_s, stDataType) == 28);
    assert!(::std::mem::offset_of!(MI_VENC_Pack_s, u32Offset) == 32);
    assert!(::std::mem::offset_of!(MI_VENC_Pack_s, u32DataNum) == 36);
    assert!(::std::mem::offset_of!(MI_VENC_Pack_s, u8FrameQP) == 40);
    assert!(::std::mem::offset_of!(MI_VENC_Pack_s, s32PocNum) == 44);
    assert!(::std::mem::offset_of!(MI_VENC_Pack_s, u32Gradient) == 48);
    assert!(::std::mem::offset_of!(MI_VENC_Pack_s, asackInfo) == 52);
    assert!(::std::mem::offset_of!(MI_VENC_Pack_s, stMdInfo) == 180);
    assert!(::std::mem::offset_of!(MI_VENC_Pack_s, u8MdInfoSadRangeNum) == 212);
};
impl Default for MI_VENC_Pack_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_VENC_Pack_t = MI_VENC_Pack_s;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MI_VENC_StreamInfoH264_s {
    pub u32PicBytesNum: MI_U32,
    pub u32PSkipMbNum: MI_U32,
    pub u32IpcmMbNum: MI_U32,
    pub u32Inter16x8MbNum: MI_U32,
    pub u32Inter16x16MbNum: MI_U32,
    pub u32Inter8x16MbNum: MI_U32,
    pub u32Inter8x8MbNum: MI_U32,
    pub u32Intra16MbNum: MI_U32,
    pub u32Intra8MbNum: MI_U32,
    pub u32Intra4MbNum: MI_U32,
    pub eRefSliceType: MI_VENC_H264eRefSliceType_e,
    pub eRefType: MI_VENC_H264eRefType_e,
    pub u32UpdateAttrCnt: MI_U32,
    pub u32StartQp: MI_U32,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VENC_StreamInfoH264_s>() == 56);
    assert!(::std::mem::align_of::<MI_VENC_StreamInfoH264_s>() == 4);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoH264_s, u32PicBytesNum) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoH264_s, u32PSkipMbNum) == 4);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoH264_s, u32IpcmMbNum) == 8);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoH264_s, u32Inter16x8MbNum) == 12);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoH264_s, u32Inter16x16MbNum) == 16);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoH264_s, u32Inter8x16MbNum) == 20);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoH264_s, u32Inter8x8MbNum) == 24);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoH264_s, u32Intra16MbNum) == 28);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoH264_s, u32Intra8MbNum) == 32);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoH264_s, u32Intra4MbNum) == 36);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoH264_s, eRefSliceType) == 40);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoH264_s, eRefType) == 44);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoH264_s, u32UpdateAttrCnt) == 48);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoH264_s, u32StartQp) == 52);
};
impl Default for MI_VENC_StreamInfoH264_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_VENC_StreamInfoH264_t = MI_VENC_StreamInfoH264_s;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct MI_VENC_StreamInfoJpeg_s {
    pub u32PicBytesNum: MI_U32,
    pub u32UpdateAttrCnt: MI_U32,
    pub u32Qfactor: MI_U32,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VENC_StreamInfoJpeg_s>() == 12);
    assert!(::std::mem::align_of::<MI_VENC_StreamInfoJpeg_s>() == 4);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoJpeg_s, u32PicBytesNum) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoJpeg_s, u32UpdateAttrCnt) == 4);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoJpeg_s, u32Qfactor) == 8);
};
pub type MI_VENC_StreamInfoJpeg_t = MI_VENC_StreamInfoJpeg_s;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MI_VENC_StreamInfoH265_s {
    pub u32PicBytesNum: MI_U32,
    pub u32Inter64x64CuNum: MI_U32,
    pub u32Inter32x32CuNum: MI_U32,
    pub u32Inter16x16CuNum: MI_U32,
    pub u32Inter8x8CuNum: MI_U32,
    pub u32Intra32x32CuNum: MI_U32,
    pub u32Intra16x16CuNum: MI_U32,
    pub u32Intra8x8CuNum: MI_U32,
    pub u32Intra4x4CuNum: MI_U32,
    pub eRefType: MI_VENC_H265eRefType_e,
    pub u32UpdateAttrCnt: MI_U32,
    pub u32StartQp: MI_U32,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VENC_StreamInfoH265_s>() == 48);
    assert!(::std::mem::align_of::<MI_VENC_StreamInfoH265_s>() == 4);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoH265_s, u32PicBytesNum) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoH265_s, u32Inter64x64CuNum) == 4);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoH265_s, u32Inter32x32CuNum) == 8);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoH265_s, u32Inter16x16CuNum) == 12);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoH265_s, u32Inter8x8CuNum) == 16);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoH265_s, u32Intra32x32CuNum) == 20);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoH265_s, u32Intra16x16CuNum) == 24);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoH265_s, u32Intra8x8CuNum) == 28);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoH265_s, u32Intra4x4CuNum) == 32);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoH265_s, eRefType) == 36);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoH265_s, u32UpdateAttrCnt) == 40);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoH265_s, u32StartQp) == 44);
};
impl Default for MI_VENC_StreamInfoH265_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_VENC_StreamInfoH265_t = MI_VENC_StreamInfoH265_s;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MI_VENC_StreamInfoAv1_s {
    pub u32PicBytesNum: MI_U32,
    pub u32Inter64x64CuNum: MI_U32,
    pub u32Inter32x32CuNum: MI_U32,
    pub u32Inter16x16CuNum: MI_U32,
    pub u32Inter8x8CuNum: MI_U32,
    pub u32Intra32x32CuNum: MI_U32,
    pub u32Intra16x16CuNum: MI_U32,
    pub u32Intra8x8CuNum: MI_U32,
    pub u32Intra4x4CuNum: MI_U32,
    pub eRefType: MI_VENC_Av1eRefType_e,
    pub u32UpdateAttrCnt: MI_U32,
    pub u32StartQp: MI_U32,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VENC_StreamInfoAv1_s>() == 48);
    assert!(::std::mem::align_of::<MI_VENC_StreamInfoAv1_s>() == 4);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoAv1_s, u32PicBytesNum) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoAv1_s, u32Inter64x64CuNum) == 4);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoAv1_s, u32Inter32x32CuNum) == 8);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoAv1_s, u32Inter16x16CuNum) == 12);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoAv1_s, u32Inter8x8CuNum) == 16);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoAv1_s, u32Intra32x32CuNum) == 20);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoAv1_s, u32Intra16x16CuNum) == 24);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoAv1_s, u32Intra8x8CuNum) == 28);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoAv1_s, u32Intra4x4CuNum) == 32);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoAv1_s, eRefType) == 36);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoAv1_s, u32UpdateAttrCnt) == 40);
    assert!(::std::mem::offset_of!(MI_VENC_StreamInfoAv1_s, u32StartQp) == 44);
};
impl Default for MI_VENC_StreamInfoAv1_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_VENC_StreamInfoAv1_t = MI_VENC_StreamInfoAv1_s;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MI_VENC_Stream_s {
    pub pstPack: *mut MI_VENC_Pack_t,
    pub u32PackCount: MI_U32,
    pub u32Seq: MI_U32,
    pub hMiSys: MI_SYS_BUF_HANDLE,
    pub __bindgen_anon_1: MI_VENC_Stream_s__bindgen_ty_1,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union MI_VENC_Stream_s__bindgen_ty_1 {
    pub stH264Info: MI_VENC_StreamInfoH264_t,
    pub stJpegInfo: MI_VENC_StreamInfoJpeg_t,
    pub stH265Info: MI_VENC_StreamInfoH265_t,
    pub stAv1Info: MI_VENC_StreamInfoAv1_t,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VENC_Stream_s__bindgen_ty_1>() == 56);
    assert!(::std::mem::align_of::<MI_VENC_Stream_s__bindgen_ty_1>() == 4);
    assert!(::std::mem::offset_of!(MI_VENC_Stream_s__bindgen_ty_1, stH264Info) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_Stream_s__bindgen_ty_1, stJpegInfo) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_Stream_s__bindgen_ty_1, stH265Info) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_Stream_s__bindgen_ty_1, stAv1Info) == 0);
};
impl Default for MI_VENC_Stream_s__bindgen_ty_1 {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VENC_Stream_s>() == 80);
    assert!(::std::mem::align_of::<MI_VENC_Stream_s>() == 8);
    assert!(::std::mem::offset_of!(MI_VENC_Stream_s, pstPack) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_Stream_s, u32PackCount) == 4);
    assert!(::std::mem::offset_of!(MI_VENC_Stream_s, u32Seq) == 8);
    assert!(::std::mem::offset_of!(MI_VENC_Stream_s, hMiSys) == 16);
};
impl Default for MI_VENC_Stream_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_VENC_Stream_t = MI_VENC_Stream_s;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct MI_VENC_AttrVenc_s {
    pub u32MaxPicWidth: MI_U32,
    pub u32MaxPicHeight: MI_U32,
    pub u32BufSize: MI_U32,
    pub u32Profile: MI_U32,
    pub bByFrame: MI_BOOL,
    pub u32PicWidth: MI_U32,
    pub u32PicHeight: MI_U32,
    pub u32BFrameNum: MI_U32,
    pub u32RefNum: MI_U32,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VENC_AttrVenc_s>() == 36);
    assert!(::std::mem::align_of::<MI_VENC_AttrVenc_s>() == 4);
    assert!(::std::mem::offset_of!(MI_VENC_AttrVenc_s, u32MaxPicWidth) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_AttrVenc_s, u32MaxPicHeight) == 4);
    assert!(::std::mem::offset_of!(MI_VENC_AttrVenc_s, u32BufSize) == 8);
    assert!(::std::mem::offset_of!(MI_VENC_AttrVenc_s, u32Profile) == 12);
    assert!(::std::mem::offset_of!(MI_VENC_AttrVenc_s, bByFrame) == 16);
    assert!(::std::mem::offset_of!(MI_VENC_AttrVenc_s, u32PicWidth) == 20);
    assert!(::std::mem::offset_of!(MI_VENC_AttrVenc_s, u32PicHeight) == 24);
    assert!(::std::mem::offset_of!(MI_VENC_AttrVenc_s, u32BFrameNum) == 28);
    assert!(::std::mem::offset_of!(MI_VENC_AttrVenc_s, u32RefNum) == 32);
};
pub type MI_VENC_AttrVenc_t = MI_VENC_AttrVenc_s;
pub type MI_VENC_AttrH264_t = MI_VENC_AttrVenc_t;
pub type MI_VENC_AttrH265_t = MI_VENC_AttrVenc_t;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct MI_VENC_AttrAv1_s {
    pub u32MaxPicWidth: MI_U32,
    pub u32MaxPicHeight: MI_U32,
    pub u32BufSize: MI_U32,
    pub u32Profile: MI_U32,
    pub bByFrame: MI_BOOL,
    pub u32PicWidth: MI_U32,
    pub u32PicHeight: MI_U32,
    pub u32RefNum: MI_U32,
    pub bEnableSwitchFrame: MI_BOOL,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VENC_AttrAv1_s>() == 36);
    assert!(::std::mem::align_of::<MI_VENC_AttrAv1_s>() == 4);
    assert!(::std::mem::offset_of!(MI_VENC_AttrAv1_s, u32MaxPicWidth) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_AttrAv1_s, u32MaxPicHeight) == 4);
    assert!(::std::mem::offset_of!(MI_VENC_AttrAv1_s, u32BufSize) == 8);
    assert!(::std::mem::offset_of!(MI_VENC_AttrAv1_s, u32Profile) == 12);
    assert!(::std::mem::offset_of!(MI_VENC_AttrAv1_s, bByFrame) == 16);
    assert!(::std::mem::offset_of!(MI_VENC_AttrAv1_s, u32PicWidth) == 20);
    assert!(::std::mem::offset_of!(MI_VENC_AttrAv1_s, u32PicHeight) == 24);
    assert!(::std::mem::offset_of!(MI_VENC_AttrAv1_s, u32RefNum) == 28);
    assert!(::std::mem::offset_of!(MI_VENC_AttrAv1_s, bEnableSwitchFrame) == 32);
};
pub type MI_VENC_AttrAv1_t = MI_VENC_AttrAv1_s;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct MI_VENC_AttrJpeg_s {
    pub u32MaxPicWidth: MI_U32,
    pub u32MaxPicHeight: MI_U32,
    pub u32BufSize: MI_U32,
    pub bByFrame: MI_BOOL,
    pub u32PicWidth: MI_U32,
    pub u32PicHeight: MI_U32,
    pub bSupportDCF: MI_BOOL,
    pub u32RestartMakerPerRowCnt: MI_U32,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VENC_AttrJpeg_s>() == 32);
    assert!(::std::mem::align_of::<MI_VENC_AttrJpeg_s>() == 4);
    assert!(::std::mem::offset_of!(MI_VENC_AttrJpeg_s, u32MaxPicWidth) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_AttrJpeg_s, u32MaxPicHeight) == 4);
    assert!(::std::mem::offset_of!(MI_VENC_AttrJpeg_s, u32BufSize) == 8);
    assert!(::std::mem::offset_of!(MI_VENC_AttrJpeg_s, bByFrame) == 12);
    assert!(::std::mem::offset_of!(MI_VENC_AttrJpeg_s, u32PicWidth) == 16);
    assert!(::std::mem::offset_of!(MI_VENC_AttrJpeg_s, u32PicHeight) == 20);
    assert!(::std::mem::offset_of!(MI_VENC_AttrJpeg_s, bSupportDCF) == 24);
    assert!(::std::mem::offset_of!(MI_VENC_AttrJpeg_s, u32RestartMakerPerRowCnt) == 28);
};
pub type MI_VENC_AttrJpeg_t = MI_VENC_AttrJpeg_s;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MI_VENC_Attr_s {
    pub eType: MI_VENC_ModType_e,
    pub __bindgen_anon_1: MI_VENC_Attr_s__bindgen_ty_1,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union MI_VENC_Attr_s__bindgen_ty_1 {
    pub stAttrH264e: MI_VENC_AttrH264_t,
    pub stAttrJpeg: MI_VENC_AttrJpeg_t,
    pub stAttrH265e: MI_VENC_AttrH265_t,
    pub stAttrAv1: MI_VENC_AttrAv1_t,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VENC_Attr_s__bindgen_ty_1>() == 36);
    assert!(::std::mem::align_of::<MI_VENC_Attr_s__bindgen_ty_1>() == 4);
    assert!(::std::mem::offset_of!(MI_VENC_Attr_s__bindgen_ty_1, stAttrH264e) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_Attr_s__bindgen_ty_1, stAttrJpeg) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_Attr_s__bindgen_ty_1, stAttrH265e) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_Attr_s__bindgen_ty_1, stAttrAv1) == 0);
};
impl Default for MI_VENC_Attr_s__bindgen_ty_1 {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VENC_Attr_s>() == 40);
    assert!(::std::mem::align_of::<MI_VENC_Attr_s>() == 4);
    assert!(::std::mem::offset_of!(MI_VENC_Attr_s, eType) == 0);
};
impl Default for MI_VENC_Attr_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_VENC_Attr_t = MI_VENC_Attr_s;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct MI_VENC_ChnStat_s {
    pub u32LeftPics: MI_U32,
    pub u32LeftStreamBytes: MI_U32,
    pub u32LeftStreamFrames: MI_U32,
    pub u32LeftStreamMillisec: MI_U32,
    pub u32CurPacks: MI_U32,
    pub u32LeftRecvPics: MI_U32,
    pub u32LeftEncPics: MI_U32,
    pub u32FrmRateNum: MI_U32,
    pub u32FrmRateDen: MI_U32,
    pub u32BitRate: MI_U32,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VENC_ChnStat_s>() == 40);
    assert!(::std::mem::align_of::<MI_VENC_ChnStat_s>() == 4);
    assert!(::std::mem::offset_of!(MI_VENC_ChnStat_s, u32LeftPics) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_ChnStat_s, u32LeftStreamBytes) == 4);
    assert!(::std::mem::offset_of!(MI_VENC_ChnStat_s, u32LeftStreamFrames) == 8);
    assert!(::std::mem::offset_of!(MI_VENC_ChnStat_s, u32LeftStreamMillisec) == 12);
    assert!(::std::mem::offset_of!(MI_VENC_ChnStat_s, u32CurPacks) == 16);
    assert!(::std::mem::offset_of!(MI_VENC_ChnStat_s, u32LeftRecvPics) == 20);
    assert!(::std::mem::offset_of!(MI_VENC_ChnStat_s, u32LeftEncPics) == 24);
    assert!(::std::mem::offset_of!(MI_VENC_ChnStat_s, u32FrmRateNum) == 28);
    assert!(::std::mem::offset_of!(MI_VENC_ChnStat_s, u32FrmRateDen) == 32);
    assert!(::std::mem::offset_of!(MI_VENC_ChnStat_s, u32BitRate) == 36);
};
pub type MI_VENC_ChnStat_t = MI_VENC_ChnStat_s;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct MI_VENC_AttrCbr_s {
    pub u32Gop: MI_U32,
    pub u32StatTime: MI_U32,
    pub u32SrcFrmRateNum: MI_U32,
    pub u32SrcFrmRateDen: MI_U32,
    pub u32BitRate: MI_U32,
    pub u32FluctuateLevel: MI_U32,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VENC_AttrCbr_s>() == 24);
    assert!(::std::mem::align_of::<MI_VENC_AttrCbr_s>() == 4);
    assert!(::std::mem::offset_of!(MI_VENC_AttrCbr_s, u32Gop) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_AttrCbr_s, u32StatTime) == 4);
    assert!(::std::mem::offset_of!(MI_VENC_AttrCbr_s, u32SrcFrmRateNum) == 8);
    assert!(::std::mem::offset_of!(MI_VENC_AttrCbr_s, u32SrcFrmRateDen) == 12);
    assert!(::std::mem::offset_of!(MI_VENC_AttrCbr_s, u32BitRate) == 16);
    assert!(::std::mem::offset_of!(MI_VENC_AttrCbr_s, u32FluctuateLevel) == 20);
};
pub type MI_VENC_AttrCbr_t = MI_VENC_AttrCbr_s;
pub type MI_VENC_AttrH264Cbr_t = MI_VENC_AttrCbr_t;
pub type MI_VENC_AttrH265Cbr_t = MI_VENC_AttrCbr_t;
pub type MI_VENC_AttrAv1Cbr_t = MI_VENC_AttrCbr_t;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct MI_VENC_AttrVbr_s {
    pub u32Gop: MI_U32,
    pub u32StatTime: MI_U32,
    pub u32SrcFrmRateNum: MI_U32,
    pub u32SrcFrmRateDen: MI_U32,
    pub u32MaxBitRate: MI_U32,
    pub u32MaxQp: MI_U32,
    pub u32MinQp: MI_U32,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VENC_AttrVbr_s>() == 28);
    assert!(::std::mem::align_of::<MI_VENC_AttrVbr_s>() == 4);
    assert!(::std::mem::offset_of!(MI_VENC_AttrVbr_s, u32Gop) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_AttrVbr_s, u32StatTime) == 4);
    assert!(::std::mem::offset_of!(MI_VENC_AttrVbr_s, u32SrcFrmRateNum) == 8);
    assert!(::std::mem::offset_of!(MI_VENC_AttrVbr_s, u32SrcFrmRateDen) == 12);
    assert!(::std::mem::offset_of!(MI_VENC_AttrVbr_s, u32MaxBitRate) == 16);
    assert!(::std::mem::offset_of!(MI_VENC_AttrVbr_s, u32MaxQp) == 20);
    assert!(::std::mem::offset_of!(MI_VENC_AttrVbr_s, u32MinQp) == 24);
};
pub type MI_VENC_AttrVbr_t = MI_VENC_AttrVbr_s;
pub type MI_VENC_AttrH264Vbr_t = MI_VENC_AttrVbr_t;
pub type MI_VENC_AttrH265Vbr_t = MI_VENC_AttrVbr_t;
pub type MI_VENC_AttrAv1Vbr_t = MI_VENC_AttrVbr_t;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct MI_VENC_AttrFixQp_s {
    pub u32Gop: MI_U32,
    pub u32SrcFrmRateNum: MI_U32,
    pub u32SrcFrmRateDen: MI_U32,
    pub u32IQp: MI_U32,
    pub u32PQp: MI_U32,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VENC_AttrFixQp_s>() == 20);
    assert!(::std::mem::align_of::<MI_VENC_AttrFixQp_s>() == 4);
    assert!(::std::mem::offset_of!(MI_VENC_AttrFixQp_s, u32Gop) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_AttrFixQp_s, u32SrcFrmRateNum) == 4);
    assert!(::std::mem::offset_of!(MI_VENC_AttrFixQp_s, u32SrcFrmRateDen) == 8);
    assert!(::std::mem::offset_of!(MI_VENC_AttrFixQp_s, u32IQp) == 12);
    assert!(::std::mem::offset_of!(MI_VENC_AttrFixQp_s, u32PQp) == 16);
};
pub type MI_VENC_AttrFixQp_t = MI_VENC_AttrFixQp_s;
pub type MI_VENC_AttrH264FixQp_t = MI_VENC_AttrFixQp_t;
pub type MI_VENC_AttrH265FixQp_t = MI_VENC_AttrFixQp_t;
pub type MI_VENC_AttrAv1FixQp_t = MI_VENC_AttrFixQp_t;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct MI_VENC_AttrAvbr_s {
    pub u32Gop: MI_U32,
    pub u32StatTime: MI_U32,
    pub u32SrcFrmRateNum: MI_U32,
    pub u32SrcFrmRateDen: MI_U32,
    pub u32MaxBitRate: MI_U32,
    pub u32MaxQp: MI_U32,
    pub u32MinQp: MI_U32,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VENC_AttrAvbr_s>() == 28);
    assert!(::std::mem::align_of::<MI_VENC_AttrAvbr_s>() == 4);
    assert!(::std::mem::offset_of!(MI_VENC_AttrAvbr_s, u32Gop) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_AttrAvbr_s, u32StatTime) == 4);
    assert!(::std::mem::offset_of!(MI_VENC_AttrAvbr_s, u32SrcFrmRateNum) == 8);
    assert!(::std::mem::offset_of!(MI_VENC_AttrAvbr_s, u32SrcFrmRateDen) == 12);
    assert!(::std::mem::offset_of!(MI_VENC_AttrAvbr_s, u32MaxBitRate) == 16);
    assert!(::std::mem::offset_of!(MI_VENC_AttrAvbr_s, u32MaxQp) == 20);
    assert!(::std::mem::offset_of!(MI_VENC_AttrAvbr_s, u32MinQp) == 24);
};
pub type MI_VENC_AttrAvbr_t = MI_VENC_AttrAvbr_s;
pub type MI_VENC_AttrH264Avbr_t = MI_VENC_AttrAvbr_t;
pub type MI_VENC_AttrH265Avbr_t = MI_VENC_AttrAvbr_t;
pub type MI_VENC_AttrAv1Avbr_t = MI_VENC_AttrAvbr_t;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MI_VENC_AttrUbr_s {
    pub u32Gop: MI_U32,
    pub u32StatTime: MI_U32,
    pub u32SrcFrmRateNum: MI_U32,
    pub u32SrcFrmRateDen: MI_U32,
    pub u32MaxBitRate: MI_U32,
    pub u32MaxQp: MI_U32,
    pub u32MinQp: MI_U32,
    pub eUbrMode: MI_VENC_UbrMode_e,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VENC_AttrUbr_s>() == 32);
    assert!(::std::mem::align_of::<MI_VENC_AttrUbr_s>() == 4);
    assert!(::std::mem::offset_of!(MI_VENC_AttrUbr_s, u32Gop) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_AttrUbr_s, u32StatTime) == 4);
    assert!(::std::mem::offset_of!(MI_VENC_AttrUbr_s, u32SrcFrmRateNum) == 8);
    assert!(::std::mem::offset_of!(MI_VENC_AttrUbr_s, u32SrcFrmRateDen) == 12);
    assert!(::std::mem::offset_of!(MI_VENC_AttrUbr_s, u32MaxBitRate) == 16);
    assert!(::std::mem::offset_of!(MI_VENC_AttrUbr_s, u32MaxQp) == 20);
    assert!(::std::mem::offset_of!(MI_VENC_AttrUbr_s, u32MinQp) == 24);
    assert!(::std::mem::offset_of!(MI_VENC_AttrUbr_s, eUbrMode) == 28);
};
impl Default for MI_VENC_AttrUbr_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_VENC_AttrUbr_t = MI_VENC_AttrUbr_s;
pub type MI_VENC_AttrH264Ubr_t = MI_VENC_AttrUbr_t;
pub type MI_VENC_AttrH265Ubr_t = MI_VENC_AttrUbr_t;
pub type MI_VENC_AttrAv1Ubr_t = MI_VENC_AttrUbr_t;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct MI_VENC_AttrCvbr_s {
    pub u32Gop: MI_U32,
    pub u32StatTime: MI_U32,
    pub u32SrcFrmRateNum: MI_U32,
    pub u32SrcFrmRateDen: MI_U32,
    pub u32MaxBitRate: MI_U32,
    pub u32ShortTermStatsTime: MI_U32,
    pub u32LongTermStatsTime: MI_U32,
    pub u32LongTermMaxBitRate: MI_U32,
    pub u32LongTermMinBitRate: MI_U32,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VENC_AttrCvbr_s>() == 36);
    assert!(::std::mem::align_of::<MI_VENC_AttrCvbr_s>() == 4);
    assert!(::std::mem::offset_of!(MI_VENC_AttrCvbr_s, u32Gop) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_AttrCvbr_s, u32StatTime) == 4);
    assert!(::std::mem::offset_of!(MI_VENC_AttrCvbr_s, u32SrcFrmRateNum) == 8);
    assert!(::std::mem::offset_of!(MI_VENC_AttrCvbr_s, u32SrcFrmRateDen) == 12);
    assert!(::std::mem::offset_of!(MI_VENC_AttrCvbr_s, u32MaxBitRate) == 16);
    assert!(::std::mem::offset_of!(MI_VENC_AttrCvbr_s, u32ShortTermStatsTime) == 20);
    assert!(::std::mem::offset_of!(MI_VENC_AttrCvbr_s, u32LongTermStatsTime) == 24);
    assert!(::std::mem::offset_of!(MI_VENC_AttrCvbr_s, u32LongTermMaxBitRate) == 28);
    assert!(::std::mem::offset_of!(MI_VENC_AttrCvbr_s, u32LongTermMinBitRate) == 32);
};
pub type MI_VENC_AttrCvbr_t = MI_VENC_AttrCvbr_s;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct MI_VENC_AttrMjpegCbr_s {
    pub u32BitRate: MI_U32,
    pub u32SrcFrmRateNum: MI_U32,
    pub u32SrcFrmRateDen: MI_U32,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VENC_AttrMjpegCbr_s>() == 12);
    assert!(::std::mem::align_of::<MI_VENC_AttrMjpegCbr_s>() == 4);
    assert!(::std::mem::offset_of!(MI_VENC_AttrMjpegCbr_s, u32BitRate) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_AttrMjpegCbr_s, u32SrcFrmRateNum) == 4);
    assert!(::std::mem::offset_of!(MI_VENC_AttrMjpegCbr_s, u32SrcFrmRateDen) == 8);
};
pub type MI_VENC_AttrMjpegCbr_t = MI_VENC_AttrMjpegCbr_s;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct MI_VENC_AttrMjpegVbr_s {
    pub u32MaxBitRate: MI_U32,
    pub u32SrcFrmRateNum: MI_U32,
    pub u32SrcFrmRateDen: MI_U32,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VENC_AttrMjpegVbr_s>() == 12);
    assert!(::std::mem::align_of::<MI_VENC_AttrMjpegVbr_s>() == 4);
    assert!(::std::mem::offset_of!(MI_VENC_AttrMjpegVbr_s, u32MaxBitRate) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_AttrMjpegVbr_s, u32SrcFrmRateNum) == 4);
    assert!(::std::mem::offset_of!(MI_VENC_AttrMjpegVbr_s, u32SrcFrmRateDen) == 8);
};
pub type MI_VENC_AttrMjpegVbr_t = MI_VENC_AttrMjpegVbr_s;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct MI_VENC_AttrMjpegFixQp_s {
    pub u32SrcFrmRateNum: MI_U32,
    pub u32SrcFrmRateDen: MI_U32,
    pub u32Qfactor: MI_U32,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VENC_AttrMjpegFixQp_s>() == 12);
    assert!(::std::mem::align_of::<MI_VENC_AttrMjpegFixQp_s>() == 4);
    assert!(::std::mem::offset_of!(MI_VENC_AttrMjpegFixQp_s, u32SrcFrmRateNum) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_AttrMjpegFixQp_s, u32SrcFrmRateDen) == 4);
    assert!(::std::mem::offset_of!(MI_VENC_AttrMjpegFixQp_s, u32Qfactor) == 8);
};
pub type MI_VENC_AttrMjpegFixQp_t = MI_VENC_AttrMjpegFixQp_s;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MI_VENC_RcAttr_s {
    pub eRcMode: MI_VENC_RcMode_e,
    pub __bindgen_anon_1: MI_VENC_RcAttr_s__bindgen_ty_1,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union MI_VENC_RcAttr_s__bindgen_ty_1 {
    pub stAttrH264Cbr: MI_VENC_AttrH264Cbr_t,
    pub stAttrH264Vbr: MI_VENC_AttrH264Vbr_t,
    pub stAttrH264FixQp: MI_VENC_AttrH264FixQp_t,
    pub stAttrH264Avbr: MI_VENC_AttrH264Avbr_t,
    pub stAttrH264Ubr: MI_VENC_AttrH264Ubr_t,
    pub stAttrH265Cbr: MI_VENC_AttrH265Cbr_t,
    pub stAttrH265Vbr: MI_VENC_AttrH265Vbr_t,
    pub stAttrH265FixQp: MI_VENC_AttrH265FixQp_t,
    pub stAttrH265Avbr: MI_VENC_AttrH265Avbr_t,
    pub stAttrH265Ubr: MI_VENC_AttrH265Ubr_t,
    pub stAttrAv1Cbr: MI_VENC_AttrAv1Cbr_t,
    pub stAttrAv1Vbr: MI_VENC_AttrAv1Vbr_t,
    pub stAttrAv1FixQp: MI_VENC_AttrAv1FixQp_t,
    pub stAttrAv1Avbr: MI_VENC_AttrAv1Avbr_t,
    pub stAttrAv1Ubr: MI_VENC_AttrAv1Ubr_t,
    pub stAttrMjpegCbr: MI_VENC_AttrMjpegCbr_t,
    pub stAttrMjpegVbr: MI_VENC_AttrMjpegVbr_t,
    pub stAttrMjpegFixQp: MI_VENC_AttrMjpegFixQp_t,
    pub stAttrCbr: MI_VENC_AttrCbr_t,
    pub stAttrVbr: MI_VENC_AttrVbr_t,
    pub stAttrFixQp: MI_VENC_AttrFixQp_t,
    pub stAttrAvbr: MI_VENC_AttrAvbr_t,
    pub stAttrUbr: MI_VENC_AttrUbr_t,
    pub stAttrCvbr: MI_VENC_AttrCvbr_t,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VENC_RcAttr_s__bindgen_ty_1>() == 36);
    assert!(::std::mem::align_of::<MI_VENC_RcAttr_s__bindgen_ty_1>() == 4);
    assert!(::std::mem::offset_of!(MI_VENC_RcAttr_s__bindgen_ty_1, stAttrH264Cbr) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_RcAttr_s__bindgen_ty_1, stAttrH264Vbr) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_RcAttr_s__bindgen_ty_1, stAttrH264FixQp) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_RcAttr_s__bindgen_ty_1, stAttrH264Avbr) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_RcAttr_s__bindgen_ty_1, stAttrH264Ubr) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_RcAttr_s__bindgen_ty_1, stAttrH265Cbr) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_RcAttr_s__bindgen_ty_1, stAttrH265Vbr) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_RcAttr_s__bindgen_ty_1, stAttrH265FixQp) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_RcAttr_s__bindgen_ty_1, stAttrH265Avbr) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_RcAttr_s__bindgen_ty_1, stAttrH265Ubr) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_RcAttr_s__bindgen_ty_1, stAttrAv1Cbr) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_RcAttr_s__bindgen_ty_1, stAttrAv1Vbr) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_RcAttr_s__bindgen_ty_1, stAttrAv1FixQp) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_RcAttr_s__bindgen_ty_1, stAttrAv1Avbr) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_RcAttr_s__bindgen_ty_1, stAttrAv1Ubr) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_RcAttr_s__bindgen_ty_1, stAttrMjpegCbr) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_RcAttr_s__bindgen_ty_1, stAttrMjpegVbr) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_RcAttr_s__bindgen_ty_1, stAttrMjpegFixQp) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_RcAttr_s__bindgen_ty_1, stAttrCbr) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_RcAttr_s__bindgen_ty_1, stAttrVbr) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_RcAttr_s__bindgen_ty_1, stAttrFixQp) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_RcAttr_s__bindgen_ty_1, stAttrAvbr) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_RcAttr_s__bindgen_ty_1, stAttrUbr) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_RcAttr_s__bindgen_ty_1, stAttrCvbr) == 0);
};
impl Default for MI_VENC_RcAttr_s__bindgen_ty_1 {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VENC_RcAttr_s>() == 40);
    assert!(::std::mem::align_of::<MI_VENC_RcAttr_s>() == 4);
    assert!(::std::mem::offset_of!(MI_VENC_RcAttr_s, eRcMode) == 0);
};
impl Default for MI_VENC_RcAttr_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_VENC_RcAttr_t = MI_VENC_RcAttr_s;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MI_VENC_ChnAttr_s {
    pub stVeAttr: MI_VENC_Attr_t,
    pub stRcAttr: MI_VENC_RcAttr_t,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VENC_ChnAttr_s>() == 80);
    assert!(::std::mem::align_of::<MI_VENC_ChnAttr_s>() == 4);
    assert!(::std::mem::offset_of!(MI_VENC_ChnAttr_s, stVeAttr) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_ChnAttr_s, stRcAttr) == 40);
};
impl Default for MI_VENC_ChnAttr_s {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
pub type MI_VENC_ChnAttr_t = MI_VENC_ChnAttr_s;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct MI_VENC_InitParam_s {
    pub u32MaxWidth: MI_U32,
    pub u32MaxHeight: MI_U32,
}
const _: () = {
    assert!(::std::mem::size_of::<MI_VENC_InitParam_s>() == 8);
    assert!(::std::mem::align_of::<MI_VENC_InitParam_s>() == 4);
    assert!(::std::mem::offset_of!(MI_VENC_InitParam_s, u32MaxWidth) == 0);
    assert!(::std::mem::offset_of!(MI_VENC_InitParam_s, u32MaxHeight) == 4);
};
pub type MI_VENC_InitParam_t = MI_VENC_InitParam_s;

api! {
    MI_VENC_CreateDev: unsafe extern "C" fn(VeDev: MI_VENC_DEV, pstInitParam: *mut MI_VENC_InitParam_t) -> MI_S32,
    MI_VENC_DestroyDev: unsafe extern "C" fn(VeDev: MI_VENC_DEV) -> MI_S32,
    MI_VENC_CreateChn: unsafe extern "C" fn(
        VeDev: MI_VENC_DEV,
        VeChn: MI_VENC_CHN,
        pstAttr: *mut MI_VENC_ChnAttr_t,
    ) -> MI_S32,
    MI_VENC_DestroyChn: unsafe extern "C" fn(VeDev: MI_VENC_DEV, VeChn: MI_VENC_CHN) -> MI_S32,
    MI_VENC_StartRecvPic: unsafe extern "C" fn(VeDev: MI_VENC_DEV, VeChn: MI_VENC_CHN) -> MI_S32,
    MI_VENC_StopRecvPic: unsafe extern "C" fn(VeDev: MI_VENC_DEV, VeChn: MI_VENC_CHN) -> MI_S32,
    MI_VENC_Query: unsafe extern "C" fn(
        VeDev: MI_VENC_DEV,
        VeChn: MI_VENC_CHN,
        pstStat: *mut MI_VENC_ChnStat_t,
    ) -> MI_S32,
    MI_VENC_GetStream: unsafe extern "C" fn(
        VeDev: MI_VENC_DEV,
        VeChn: MI_VENC_CHN,
        pstStream: *mut MI_VENC_Stream_t,
        s32MilliSec: MI_S32,
    ) -> MI_S32,
    MI_VENC_ReleaseStream: unsafe extern "C" fn(
        VeDev: MI_VENC_DEV,
        VeChn: MI_VENC_CHN,
        pstStream: *mut MI_VENC_Stream_t,
    ) -> MI_S32,
    MI_VENC_GetFd: unsafe extern "C" fn(VeDev: MI_VENC_DEV, VeChn: MI_VENC_CHN) -> MI_S32,
    MI_VENC_CloseFd: unsafe extern "C" fn(VeDev: MI_VENC_DEV, VeChn: MI_VENC_CHN) -> MI_S32,
}
