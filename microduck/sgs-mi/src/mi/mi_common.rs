//! Shared Iford ABI primitives and the MI data-relocation provider.
// ABI declarations generated with bindgen 0.66.1 from the Iford SDK for ARMv7 hard-float.

pub(super) const SONAME: &str = "libmi_common.so";

pub type MI_U8 = ::std::os::raw::c_uchar;
pub type MI_U16 = ::std::os::raw::c_ushort;
pub type MI_U32 = ::std::os::raw::c_uint;
pub type MI_U64 = ::std::os::raw::c_ulonglong;
pub type MI_S8 = ::std::os::raw::c_schar;
pub type MI_S32 = ::std::os::raw::c_int;
pub type MI_S64 = ::std::os::raw::c_longlong;
pub type MI_FLOAT = f32;
pub type MI_PHY = ::std::os::raw::c_ulonglong;
pub type MI_BOOL = ::std::os::raw::c_uchar;
pub type MI_HANDLE = MI_U64;
