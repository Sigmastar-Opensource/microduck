use super::{
    Error, JPEG_QUALITY, JpegFrame, NR3D_LEVEL, Nr3dState, OUTPUT_HEIGHT, OUTPUT_WIDTH,
    PIPELINE_FPS, Result,
};
use crate::mi::{
    self, Api, Sys, mi_isp::*, mi_scl::*, mi_sensor::*, mi_sys::*, mi_venc::*, mi_vif::*,
};
use std::{ffi::CString, os::unix::ffi::OsStrExt, path::Path, time::Duration};

// Fixed resources on the D2 GC2053 pipeline.
const SNR_PAD: MI_SNR_PADID = 2;
const SENSOR_MODE: u8 = 0;
const VIF_GROUP: MI_VIF_GROUP = 1;
const VIF_DEV: MI_VIF_DEV = 4;
const VIF_PORT: MI_VIF_PORT = 0;
const ISP_DEV: MI_ISP_DEV = 0;
const ISP_CHN: MI_ISP_CHANNEL = 0;
const ISP_PORT: MI_ISP_PORT = 0;
const SCL_DEV: MI_SCL_DEV = 0;
const SCL_CHN: MI_SCL_CHANNEL = 0;
const SCL_PORT: MI_SCL_PORT = 0;
const VENC_DEV: MI_VENC_DEV = MI_VENC_DEV_ID_JPEG_0 as MI_VENC_DEV;
const VENC_CHN: MI_VENC_CHN = 0;
const MAX_PACKS: usize = 4096;
const MAX_FRAME: usize = 32 * 1024 * 1024;
const IQ_POLL: Duration = Duration::from_millis(10);
const _: () = assert!(E_MI_ISP_3DNR_LEVEL2 == NR3D_LEVEL);

macro_rules! call {
    ( $api:expr, $module:ident, $name:ident($($arg:expr),* $(,)?)) => {
        mi::check(stringify!($name), unsafe { ($api.$module.$name)($($arg),*) })
    };
}

impl From<mi::Status> for Error {
    fn from(status: mi::Status) -> Self {
        Self(status.to_string())
    }
}

fn port(module: MI_ModuleId_e, device: u32, channel: u32, port: u32) -> MI_SYS_ChnPort_t {
    MI_SYS_ChnPort_t {
        eModId: module,
        u32DevId: device,
        u32ChnId: channel,
        u32PortId: port,
    }
}
fn vif_src() -> MI_SYS_ChnPort_t {
    port(E_MI_MODULE_ID_VIF, VIF_DEV, 0, VIF_PORT)
}
fn isp_dst() -> MI_SYS_ChnPort_t {
    port(E_MI_MODULE_ID_ISP, ISP_DEV, ISP_CHN, 0)
}
fn isp_src() -> MI_SYS_ChnPort_t {
    port(E_MI_MODULE_ID_ISP, ISP_DEV, ISP_CHN, ISP_PORT)
}
fn scl_dst() -> MI_SYS_ChnPort_t {
    port(E_MI_MODULE_ID_SCL, SCL_DEV, SCL_CHN, SCL_PORT)
}
fn venc_dst() -> MI_SYS_ChnPort_t {
    port(E_MI_MODULE_ID_VENC, VENC_DEV as u32, VENC_CHN as u32, 0)
}

fn bind_port(
    api: &Api,
    mut src: MI_SYS_ChnPort_t,
    mut dst: MI_SYS_ChnPort_t,
    kind: MI_SYS_BindType_e,
) -> std::result::Result<(), mi::Status> {
    call!(
        api,
        sys,
        MI_SYS_BindChnPort(0, &mut src, &mut dst, PIPELINE_FPS, PIPELINE_FPS, kind, 0)
    )
}
fn unbind_port(
    api: &Api,
    mut src: MI_SYS_ChnPort_t,
    mut dst: MI_SYS_ChnPort_t,
) -> std::result::Result<(), mi::Status> {
    call!(api, sys, MI_SYS_UnBindChnPort(0, &mut src, &mut dst))
}

fn jpeg_channel() -> MI_VENC_ChnAttr_t {
    let mut a = MI_VENC_ChnAttr_t::default();
    a.stVeAttr.eType = E_MI_VENC_MODTYPE_JPEGE;
    a.stVeAttr.__bindgen_anon_1.stAttrJpeg = MI_VENC_AttrJpeg_t {
        u32PicWidth: OUTPUT_WIDTH,
        u32PicHeight: OUTPUT_HEIGHT,
        u32MaxPicWidth: OUTPUT_WIDTH,
        u32MaxPicHeight: OUTPUT_HEIGHT,
        bByFrame: 1,
        u32RestartMakerPerRowCnt: 0,
        u32BufSize: OUTPUT_WIDTH * OUTPUT_HEIGHT * 2,
        bSupportDCF: 0,
        ..Default::default()
    };
    a.stRcAttr.eRcMode = E_MI_VENC_RC_MODE_MJPEGFIXQP;
    a.stRcAttr.__bindgen_anon_1.stAttrMjpegFixQp = MI_VENC_AttrMjpegFixQp_t {
        u32Qfactor: JPEG_QUALITY,
        u32SrcFrmRateNum: PIPELINE_FPS,
        u32SrcFrmRateDen: 1,
        ..Default::default()
    };
    a
}

fn load_iq(api: &Api, iq: Option<&Path>) -> Result<()> {
    let Some(iq) = iq.filter(|path| !path.as_os_str().is_empty()) else {
        return Ok(());
    };
    let path = CString::new(iq.as_os_str().as_bytes())
        .map_err(|_| Error("IQ path contains NUL".into()))?;
    std::fs::File::open(iq).map_err(|error| Error(format!("IQ bin {}: {error}", iq.display())))?;
    let mut path = path.into_bytes_with_nul();
    for _ in 0..200 {
        let mut status = MI_ISP_IQ_ParamInitInfoType_t::default();
        if call!(
            api,
            isp,
            MI_ISP_IQ_GetParaInitStatus(ISP_DEV, ISP_CHN, &mut status)
        )
        .is_ok()
            && status.stParaAPI.bFlag == E_SS_IQ_TRUE
        {
            call!(
                api,
                isp,
                MI_ISP_ApiCmdLoadBinFile(ISP_DEV, ISP_CHN, path.as_mut_ptr().cast(), 1234)
            )?;
            std::thread::sleep(IQ_POLL);
            return Ok(());
        }
        std::thread::sleep(IQ_POLL);
    }
    Err(Error("ISP IQ init not ready within 2s".into()))
}

#[derive(Clone, Copy)]
enum Stage {
    Sensor,
    VifGroup,
    VifDev,
    IspDev,
    IspChn,
    IspRun,
    IspPort,
    SclDev,
    SclChn,
    SclRun,
    VencDev,
    VencChn,
    VencRun,
    VifBind,
    IspBind,
    VencBind,
    SclPort,
    VifPort,
}
impl Stage {
    fn bit(self) -> u32 {
        1 << self as u32
    }
}

pub struct Camera {
    api: &'static Api,
    sys: Sys,
    active: u32,
    fd: Option<i32>,
    nr3d: Nr3dState,
}

impl Camera {
    pub fn open(iq: Option<&Path>) -> Result<Self> {
        let api = mi::api().map_err(Error)?;
        let mut camera = Self {
            api,
            sys: Sys::acquire(api)?,
            active: 0,
            fd: None,
            nr3d: Nr3dState {
                level: 0,
                iq_enabled: None,
                iq_manual: false,
            },
        };
        if let Err(mut error) = camera.start(iq) {
            if let Err(cleanup) = camera.close_inner() {
                error.0.push_str(&format!("; cleanup: {cleanup}"));
            }
            return Err(error);
        }
        Ok(camera)
    }

    fn start(&mut self, iq: Option<&Path>) -> Result<()> {
        let api = self.api;
        let pts = 0;
        call!(api, sys, MI_SYS_InitPtsBase(0, pts))?;
        call!(api, sys, MI_SYS_SyncPts(0, pts))?;

        let mut count = 0;
        let mut res = MI_SNR_Res_t::default();
        call!(api, sensor, MI_SNR_SetPlaneMode(SNR_PAD, 0))?;
        call!(api, sensor, MI_SNR_QueryResCount(SNR_PAD, &mut count))?;
        if u32::from(SENSOR_MODE) >= count {
            return Err(Error(format!(
                "sensor mode {SENSOR_MODE} out of range (count {count})"
            )));
        }
        call!(api, sensor, MI_SNR_GetRes(SNR_PAD, SENSOR_MODE, &mut res))?;
        call!(api, sensor, MI_SNR_SetRes(SNR_PAD, SENSOR_MODE))?;
        if res.u32MaxFps > PIPELINE_FPS {
            call!(api, sensor, MI_SNR_SetFps(SNR_PAD, PIPELINE_FPS))?;
        }
        call!(api, sensor, MI_SNR_Enable(SNR_PAD))?;
        self.active |= Stage::Sensor.bit();

        let mut pad = MI_SNR_PADInfo_t::default();
        let mut plane = MI_SNR_PlaneInfo_t::default();
        call!(api, sensor, MI_SNR_GetPadInfo(SNR_PAD, &mut pad))?;
        call!(api, sensor, MI_SNR_GetPlaneInfo(SNR_PAD, 0, &mut plane))?;
        let width = plane.stCapRect.u16Width;
        let height = plane.stCapRect.u16Height;
        if OUTPUT_WIDTH > u32::from(width) || OUTPUT_HEIGHT > u32::from(height) {
            return Err(Error(format!(
                "output {OUTPUT_WIDTH}x{OUTPUT_HEIGHT} exceeds sensor capture {width}x{height}"
            )));
        }
        let mut group = MI_VIF_GroupAttr_t::default();
        group.eIntfMode = pad.eIntfMode;
        group.eClkEdge = if group.eIntfMode == E_MI_VIF_MODE_BT656 {
            // This union member is valid only in BT656 mode.
            unsafe { pad.unIntfAttr.stBt656Attr.eClkEdge }
        } else {
            E_MI_VIF_CLK_EDGE_DOUBLE
        };
        group.eWorkMode = E_MI_VIF_WORK_MODE_1MULTIPLEX;
        group.eScanMode = E_MI_SYS_FRAME_SCAN_MODE_PROGRESSIVE;
        group.eHDRType = E_MI_VIF_HDR_TYPE_OFF;
        call!(api, vif, MI_VIF_CreateDevGroup(VIF_GROUP, &mut group))?;
        self.active |= Stage::VifGroup.bit();

        let mut vd = MI_VIF_DevAttr_t::default();
        vd.stInputRect = plane.stCapRect;
        vd.eInputPixel = if plane.eBayerId >= E_MI_SYS_PIXEL_BAYERID_MAX {
            plane.ePixel
        } else {
            E_MI_SYS_PIXEL_FRAME_RGB_BAYER_BASE
                + plane.ePixPrecision * E_MI_SYS_PIXEL_BAYERID_MAX
                + plane.eBayerId
        };
        vd.eField = E_MI_SYS_FIELDTYPE_NONE;
        call!(api, vif, MI_VIF_SetDevAttr(VIF_DEV, &mut vd))?;
        call!(api, vif, MI_VIF_EnableDev(VIF_DEV))?;
        self.active |= Stage::VifDev.bit();

        let mut vp = MI_VIF_OutputPortAttr_t::default();
        vp.stCapRect.u16Width = plane.stCapRect.u16Width;
        vp.stCapRect.u16Height = plane.stCapRect.u16Height;
        vp.stDestSize.u16Width = plane.stCapRect.u16Width;
        vp.stDestSize.u16Height = plane.stCapRect.u16Height;
        vp.ePixFormat = vd.eInputPixel;
        vp.eFrameRate = E_MI_VIF_FRAMERATE_FULL;
        call!(
            api,
            vif,
            MI_VIF_SetOutputPortAttr(VIF_DEV, VIF_PORT, &mut vp)
        )?;

        let mut idd = MI_ISP_DevAttr_t::default();
        let mut ic = MI_ISP_ChannelAttr_t::default();
        let mut ip = MI_ISP_ChnParam_t::default();
        call!(api, isp, MI_ISP_CreateDevice(ISP_DEV, &mut idd))?;
        self.active |= Stage::IspDev.bit();
        ic.u32SensorBindId = 1 << SNR_PAD;
        call!(api, isp, MI_ISP_CreateChannel(ISP_DEV, ISP_CHN, &mut ic))?;
        self.active |= Stage::IspChn.bit();
        ip.eRot = E_MI_SYS_ROTATE_NONE;
        ip.e3DNRLevel = E_MI_ISP_3DNR_LEVEL2;
        ip.eHDRType = E_MI_ISP_HDR_TYPE_OFF;
        call!(api, isp, MI_ISP_SetChnParam(ISP_DEV, ISP_CHN, &mut ip))?;

        // Read the level back before starting the channel.
        let mut taken = MI_ISP_ChnParam_t::default();
        call!(api, isp, MI_ISP_GetChnParam(ISP_DEV, ISP_CHN, &mut taken))?;
        if taken.e3DNRLevel != E_MI_ISP_3DNR_LEVEL2 {
            return Err(Error(format!(
                "ISP did not take the 3DNR level (asked {NR3D_LEVEL}, got {})",
                taken.e3DNRLevel
            )));
        }
        self.nr3d.level = taken.e3DNRLevel;
        call!(api, isp, MI_ISP_StartChannel(ISP_DEV, ISP_CHN))?;
        self.active |= Stage::IspRun.bit();

        let mut io = MI_ISP_OutPortParam_t::default();
        io.ePixelFormat = E_MI_SYS_PIXEL_FRAME_YUV_SEMIPLANAR_420;
        io.eCompressMode = E_MI_SYS_COMPRESS_MODE_NONE;
        io.eBufLayout = E_MI_ISP_BUFFER_LAYOUT_ONE_FRAME;
        call!(
            api,
            isp,
            MI_ISP_SetOutputPortParam(ISP_DEV, ISP_CHN, ISP_PORT, &mut io)
        )?;
        call!(
            api,
            isp,
            MI_ISP_EnableOutputPort(ISP_DEV, ISP_CHN, ISP_PORT)
        )?;
        self.active |= Stage::IspPort.bit();

        // Load the IQ bin before enabling the source, then report what the bin actually enabled.
        load_iq(api, iq)?;
        let mut nr = MI_ISP_IQ_Nr3dType_t::default();
        if call!(api, isp, MI_ISP_IQ_GetNr3d(ISP_DEV, ISP_CHN, &mut nr)).is_ok() {
            self.nr3d.iq_enabled = Some(nr.bEnable != 0);
            self.nr3d.iq_manual = nr.enOpType == E_SS_IQ_OP_TYP_MANUAL;
        }

        let mut sd = MI_SCL_DevAttr_t::default();
        let mut sc = MI_SCL_ChannelAttr_t::default();
        let mut sp = MI_SCL_ChnParam_t::default();
        sd.u32NeedUseHWOutPortMask = E_MI_SCL_HWSCL0 | E_MI_SCL_HWSCL1;
        call!(api, scl, MI_SCL_CreateDevice(SCL_DEV, &mut sd))?;
        self.active |= Stage::SclDev.bit();
        call!(api, scl, MI_SCL_CreateChannel(SCL_DEV, SCL_CHN, &mut sc))?;
        self.active |= Stage::SclChn.bit();
        sp.eRot = E_MI_SYS_ROTATE_NONE;
        call!(api, scl, MI_SCL_SetChnParam(SCL_DEV, SCL_CHN, &mut sp))?;
        call!(api, scl, MI_SCL_StartChannel(SCL_DEV, SCL_CHN))?;
        self.active |= Stage::SclRun.bit();

        let mut vi = MI_VENC_InitParam_t::default();
        vi.u32MaxWidth = OUTPUT_WIDTH;
        vi.u32MaxHeight = OUTPUT_HEIGHT;
        call!(api, venc, MI_VENC_CreateDev(VENC_DEV, &mut vi))?;
        self.active |= Stage::VencDev.bit();
        let mut va = jpeg_channel();
        call!(api, venc, MI_VENC_CreateChn(VENC_DEV, VENC_CHN, &mut va))?;
        self.active |= Stage::VencChn.bit();
        call!(api, venc, MI_VENC_StartRecvPic(VENC_DEV, VENC_CHN))?;
        self.active |= Stage::VencRun.bit();

        bind_port(api, vif_src(), isp_dst(), E_MI_SYS_BIND_TYPE_REALTIME)?;
        self.active |= Stage::VifBind.bit();
        bind_port(api, isp_src(), scl_dst(), E_MI_SYS_BIND_TYPE_REALTIME)?;
        self.active |= Stage::IspBind.bit();
        bind_port(api, scl_dst(), venc_dst(), E_MI_SYS_BIND_TYPE_FRAME_BASE)?;
        self.active |= Stage::VencBind.bit();

        let mut sop = MI_SCL_OutPortParam_t::default();
        sop.ePixelFormat = E_MI_SYS_PIXEL_FRAME_YUV_SEMIPLANAR_420;
        sop.eCompressMode = E_MI_SYS_COMPRESS_MODE_NONE;
        sop.stSCLOutputSize.u16Width = OUTPUT_WIDTH as u16;
        sop.stSCLOutputSize.u16Height = OUTPUT_HEIGHT as u16;
        call!(
            api,
            scl,
            MI_SCL_SetOutputPortParam(SCL_DEV, SCL_CHN, SCL_PORT, &mut sop)
        )?;
        let mut depth = scl_dst();
        call!(api, sys, MI_SYS_SetChnOutputPortDepth(0, &mut depth, 0, 4))?;
        call!(
            api,
            scl,
            MI_SCL_EnableOutputPort(SCL_DEV, SCL_CHN, SCL_PORT)
        )?;
        self.active |= Stage::SclPort.bit();

        // Enable the source once downstream is ready.
        call!(api, vif, MI_VIF_EnableOutputPort(VIF_DEV, VIF_PORT))?;
        self.active |= Stage::VifPort.bit();

        let fd = unsafe { (api.venc.MI_VENC_GetFd)(VENC_DEV, VENC_CHN) };
        if fd < 0 {
            return Err(Error(
                mi::Status {
                    operation: "MI_VENC_GetFd",
                    code: fd,
                }
                .to_string(),
            ));
        }
        self.fd = Some(fd);
        Ok(())
    }

    pub fn nr3d(&self) -> Result<Nr3dState> {
        Ok(self.nr3d)
    }

    pub fn close(mut self) -> Result<()> {
        self.close_inner()
    }

    fn close_inner(&mut self) -> Result<()> {
        let api = self.api;
        let mut errors = Vec::new();
        let mut record = |result: std::result::Result<(), mi::Status>| {
            if let Err(error) = result {
                errors.push(error.to_string());
            }
        };
        if self.fd.take().is_some() {
            record(call!(api, venc, MI_VENC_CloseFd(VENC_DEV, VENC_CHN)));
        }
        macro_rules! finish {
            ($stage:expr, $cleanup:expr) => {
                if self.active & $stage.bit() != 0 {
                    self.active &= !$stage.bit();
                    record($cleanup);
                }
            };
        }
        finish!(
            Stage::SclPort,
            call!(
                api,
                scl,
                MI_SCL_DisableOutputPort(SCL_DEV, SCL_CHN, SCL_PORT)
            )
        );
        finish!(Stage::VencBind, unbind_port(api, scl_dst(), venc_dst()));
        finish!(
            Stage::VencRun,
            call!(api, venc, MI_VENC_StopRecvPic(VENC_DEV, VENC_CHN))
        );
        finish!(
            Stage::VencChn,
            call!(api, venc, MI_VENC_DestroyChn(VENC_DEV, VENC_CHN))
        );
        finish!(
            Stage::VencDev,
            call!(api, venc, MI_VENC_DestroyDev(VENC_DEV))
        );
        finish!(
            Stage::VifPort,
            call!(api, vif, MI_VIF_DisableOutputPort(VIF_DEV, VIF_PORT))
        );
        finish!(Stage::IspBind, unbind_port(api, isp_src(), scl_dst()));
        finish!(
            Stage::SclRun,
            call!(api, scl, MI_SCL_StopChannel(SCL_DEV, SCL_CHN))
        );
        finish!(
            Stage::SclChn,
            call!(api, scl, MI_SCL_DestroyChannel(SCL_DEV, SCL_CHN))
        );
        finish!(
            Stage::SclDev,
            call!(api, scl, MI_SCL_DestroyDevice(SCL_DEV))
        );
        finish!(Stage::VifBind, unbind_port(api, vif_src(), isp_dst()));
        finish!(
            Stage::IspPort,
            call!(
                api,
                isp,
                MI_ISP_DisableOutputPort(ISP_DEV, ISP_CHN, ISP_PORT)
            )
        );
        finish!(
            Stage::IspRun,
            call!(api, isp, MI_ISP_StopChannel(ISP_DEV, ISP_CHN))
        );
        finish!(
            Stage::IspChn,
            call!(api, isp, MI_ISP_DestroyChannel(ISP_DEV, ISP_CHN))
        );
        finish!(
            Stage::IspDev,
            call!(api, isp, MI_ISP_DestoryDevice(ISP_DEV))
        );
        finish!(Stage::VifDev, call!(api, vif, MI_VIF_DisableDev(VIF_DEV)));
        finish!(
            Stage::VifGroup,
            call!(api, vif, MI_VIF_DestroyDevGroup(VIF_GROUP))
        );
        finish!(Stage::Sensor, call!(api, sensor, MI_SNR_Disable(SNR_PAD)));
        record(self.sys.close());
        if errors.is_empty() {
            Ok(())
        } else {
            Err(Error(errors.join("; ")))
        }
    }

    pub fn next_jpeg(&mut self, timeout: Duration) -> Result<Option<JpegFrame>> {
        let api = self.api;
        let fd = self
            .fd
            .ok_or_else(|| Error("JPEG encoder is not open".into()))?;
        let mut ready = libc::pollfd {
            fd,
            events: libc::POLLIN,
            revents: 0,
        };
        let timeout_ms = timeout.as_millis().min(i32::MAX as u128) as i32;
        // MI owns the fd and keeps it valid until CloseFd.
        let count = unsafe { libc::poll(&mut ready, 1, timeout_ms) };
        if count < 0 {
            let error = std::io::Error::last_os_error();
            if error.kind() == std::io::ErrorKind::Interrupted {
                return Ok(None);
            }
            return Err(Error(format!("poll on the VENC fd: {error}")));
        }
        if count == 0 {
            return Ok(None);
        }
        if ready.revents & libc::POLLIN == 0 {
            return Err(Error(format!(
                "unexpected VENC fd events: {:#x}",
                ready.revents
            )));
        }
        let mut status = MI_VENC_ChnStat_t::default();
        call!(api, venc, MI_VENC_Query(VENC_DEV, VENC_CHN, &mut status))?;
        let count = status.u32CurPacks as usize;
        if count == 0 {
            return Ok(None);
        }
        if count > MAX_PACKS {
            return Err(Error("invalid VENC pack count".into()));
        }
        let guard = Stream::acquire(api, count)?;
        let frame = guard.copy_frame();
        let release = guard.finish();
        match (frame, release) {
            (Ok(frame), Ok(())) => Ok(Some(frame)),
            (Err(error), Ok(())) | (Ok(_), Err(error)) => Err(error),
            (Err(error), Err(cleanup)) => Err(Error(format!("{error}; cleanup: {cleanup}"))),
        }
    }
}

impl Drop for Camera {
    fn drop(&mut self) {
        if let Err(error) = self.close_inner() {
            tracing::warn!(%error, "MI camera cleanup failed");
        }
    }
}

struct Stream {
    api: &'static Api,
    raw: Option<MI_VENC_Stream_t>,
    packs: Vec<MI_VENC_Pack_t>,
}

impl Stream {
    fn acquire(api: &'static Api, count: usize) -> Result<Self> {
        let mut packs = vec![MI_VENC_Pack_t::default(); count];
        let mut raw = MI_VENC_Stream_t {
            pstPack: packs.as_mut_ptr(),
            u32PackCount: count as u32,
            ..Default::default()
        };
        call!(
            api,
            venc,
            MI_VENC_GetStream(VENC_DEV, VENC_CHN, &mut raw, 0)
        )?;
        Ok(Self {
            api,
            raw: Some(raw),
            packs,
        })
    }

    fn copy_frame(&self) -> Result<JpegFrame> {
        let raw = self.raw.as_ref().expect("acquired stream");
        let packs = self
            .packs
            .get(..raw.u32PackCount as usize)
            .filter(|packs| !packs.is_empty() && std::ptr::eq(raw.pstPack, packs.as_ptr()))
            .ok_or_else(|| Error("invalid VENC stream pack array".into()))?;
        let mut total = 0;
        for pack in packs {
            let size = pack
                .u32Len
                .checked_sub(pack.u32Offset)
                .filter(|&n| {
                    !pack.pu8Addr.is_null()
                        && pack.u32Len as usize <= isize::MAX as usize
                        && n as usize <= MAX_FRAME - total
                })
                .ok_or_else(|| Error("invalid VENC pack layout".into()))?;
            total += size as usize;
        }
        if total == 0 {
            return Err(Error("empty VENC access unit".into()));
        }
        let mut bytes = Vec::with_capacity(total);
        for pack in packs {
            let size = (pack.u32Len - pack.u32Offset) as usize;
            // MI owns the checked payload until ReleaseStream. Copy it before relinquishing it.
            let payload = unsafe {
                std::slice::from_raw_parts(pack.pu8Addr.add(pack.u32Offset as usize), size)
            };
            bytes.extend_from_slice(payload);
        }
        Ok(JpegFrame {
            bytes,
            pts_us: packs[0].u64PTS,
            width: OUTPUT_WIDTH,
            height: OUTPUT_HEIGHT,
        })
    }

    fn finish(mut self) -> Result<()> {
        self.release()
    }

    fn release(&mut self) -> Result<()> {
        if let Some(mut raw) = self.raw.take() {
            call!(
                self.api,
                venc,
                MI_VENC_ReleaseStream(VENC_DEV, VENC_CHN, &mut raw)
            )?;
        }
        Ok(())
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        if let Err(error) = self.release() {
            tracing::warn!(%error, "MI VENC stream release failed");
        }
    }
}
