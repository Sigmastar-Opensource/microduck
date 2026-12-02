use libloading::os::unix::{Library, RTLD_GLOBAL, RTLD_LAZY};
use std::{
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
};

// Look up each API in its own library, and retain all the handles in Runtime.
macro_rules! api {
    ($($(#[$attr:meta])* $name:ident: $ty:ty,)*) => {
        pub(crate) struct Api {
            $($(#[$attr])* pub(crate) $name: $ty,)*
        }
        impl Api {
            pub(super) fn bind(library: &super::Library) -> Result<Self, String> {
                Ok(Self {
                    $($(#[$attr])* $name: unsafe {
                        super::symbol(library, concat!(stringify!($name), "\0").as_bytes(), SONAME)?
                    },)*
                })
            }
        }
    };
}

mod cam_fs_wrapper;
mod cam_os_wrapper;
#[cfg(feature = "media")]
mod cus3a;
#[cfg(feature = "media")]
mod ispalgo;
#[allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    dead_code
)]
pub(crate) mod mi_common;
#[cfg(feature = "ipu")]
#[allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    dead_code
)]
pub(crate) mod mi_ipu;
#[cfg(feature = "media")]
#[allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    dead_code
)]
pub(crate) mod mi_isp;
#[cfg(feature = "media")]
#[allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    dead_code
)]
pub(crate) mod mi_scl;
#[cfg(feature = "media")]
#[allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    dead_code
)]
pub(crate) mod mi_sensor;
#[allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    dead_code
)]
pub(crate) mod mi_sys;
#[cfg(feature = "media")]
#[allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    dead_code
)]
pub(crate) mod mi_venc;
#[cfg(feature = "media")]
#[allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    dead_code
)]
pub(crate) mod mi_vif;

use mi_sys::MI_SYS_Version_t;

pub(crate) struct Api {
    pub(crate) sys: mi_sys::Api,
    #[cfg(feature = "ipu")]
    pub(crate) ipu: mi_ipu::Api,
    #[cfg(feature = "media")]
    pub(crate) sensor: mi_sensor::Api,
    #[cfg(feature = "media")]
    pub(crate) vif: mi_vif::Api,
    #[cfg(feature = "media")]
    pub(crate) isp: mi_isp::Api,
    #[cfg(feature = "media")]
    pub(crate) scl: mi_scl::Api,
    #[cfg(feature = "media")]
    pub(crate) venc: mi_venc::Api,
}

unsafe fn symbol<T: Copy>(library: &Library, name: &[u8], soname: &str) -> Result<T, String> {
    unsafe { library.get::<T>(name) }
        .map(|symbol| *symbol)
        .map_err(|error| format!("{soname}: {error}"))
}

fn open(path: &Path) -> Result<Library, String> {
    unsafe { Library::open(Some(path), RTLD_LAZY | RTLD_GLOBAL) }
        .map_err(|error| format!("cannot load {}: {error}", path.display()))
}

struct Runtime {
    api: Api,
    _libraries: Vec<Library>,
}

impl Runtime {
    fn load() -> Result<Self, String> {
        let dir = std::env::var_os("SGS_MI_LIB_DIR")
            .filter(|dir| !dir.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/customer/microduck/lib/mi"));
        let dir = dir
            .canonicalize()
            .map_err(|error| format!("MI runtime directory {}: {error}", dir.display()))?;
        // Data relocations need mi_common first. The ISP/3A libraries have cyclic function
        // references. Some SDK objects omit their system dependencies.
        let mut libraries = Vec::new();
        for name in ["libm.so.6", "libpthread.so.0", "librt.so.1"] {
            libraries.push(open(Path::new(name))?);
        }
        let cam_os_wrapper = open(&dir.join(cam_os_wrapper::SONAME))?;
        let cam_fs_wrapper = open(&dir.join(cam_fs_wrapper::SONAME))?;
        let mi_common = open(&dir.join(mi_common::SONAME))?;
        let mi_sys = open(&dir.join(mi_sys::SONAME))?;
        #[cfg(feature = "media")]
        let mi_sensor = open(&dir.join(mi_sensor::SONAME))?;
        #[cfg(feature = "media")]
        let mi_vif = open(&dir.join(mi_vif::SONAME))?;
        #[cfg(feature = "media")]
        let mi_scl = open(&dir.join(mi_scl::SONAME))?;
        #[cfg(feature = "media")]
        let mi_venc = open(&dir.join(mi_venc::SONAME))?;
        #[cfg(feature = "ipu")]
        let mi_ipu = open(&dir.join(mi_ipu::SONAME))?;
        #[cfg(feature = "media")]
        let ispalgo = open(&dir.join(ispalgo::SONAME))?;
        #[cfg(feature = "media")]
        let cus3a = open(&dir.join(cus3a::SONAME))?;
        #[cfg(feature = "media")]
        let mi_isp = open(&dir.join(mi_isp::SONAME))?;
        #[cfg(feature = "media")]
        for (library, soname, name) in [
            (&cus3a, cus3a::SONAME, cus3a::ISP_DEPENDENCY),
            (&ispalgo, ispalgo::SONAME, ispalgo::ISP_DEPENDENCY),
            (&mi_isp, mi_isp::SONAME, mi_isp::ALGORITHM_DEPENDENCY),
        ] {
            unsafe { symbol::<*const ()>(library, name.to_bytes_with_nul(), soname) }?;
        }
        let api = Api {
            sys: mi_sys::Api::bind(&mi_sys)?,
            #[cfg(feature = "ipu")]
            ipu: mi_ipu::Api::bind(&mi_ipu)?,
            #[cfg(feature = "media")]
            sensor: mi_sensor::Api::bind(&mi_sensor)?,
            #[cfg(feature = "media")]
            vif: mi_vif::Api::bind(&mi_vif)?,
            #[cfg(feature = "media")]
            isp: mi_isp::Api::bind(&mi_isp)?,
            #[cfg(feature = "media")]
            scl: mi_scl::Api::bind(&mi_scl)?,
            #[cfg(feature = "media")]
            venc: mi_venc::Api::bind(&mi_venc)?,
        };
        libraries.extend([
            cam_os_wrapper,
            cam_fs_wrapper,
            mi_common,
            mi_sys,
            #[cfg(feature = "media")]
            mi_sensor,
            #[cfg(feature = "media")]
            mi_vif,
            #[cfg(feature = "media")]
            mi_scl,
            #[cfg(feature = "media")]
            mi_venc,
            #[cfg(feature = "ipu")]
            mi_ipu,
            #[cfg(feature = "media")]
            ispalgo,
            #[cfg(feature = "media")]
            cus3a,
            #[cfg(feature = "media")]
            mi_isp,
        ]);
        tracing::info!(path = %dir.display(), "loaded SigmaStar MI runtime");
        Ok(Self {
            api,
            _libraries: libraries,
        })
    }
}

pub(crate) fn api() -> Result<&'static Api, String> {
    static RUNTIME: OnceLock<Result<Runtime, String>> = OnceLock::new();
    RUNTIME
        .get_or_init(Runtime::load)
        .as_ref()
        .map(|runtime| &runtime.api)
        .map_err(Clone::clone)
}

pub(crate) struct Status {
    pub(crate) operation: &'static str,
    pub(crate) code: i32,
}

impl std::fmt::Display for Status {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} (0x{:08x})", self.operation, self.code)
    }
}

pub(crate) fn check(operation: &'static str, code: i32) -> Result<(), Status> {
    if code == 0 {
        Ok(())
    } else {
        Err(Status { operation, code })
    }
}

static SYS_USERS: Mutex<usize> = Mutex::new(0);

pub(crate) struct Sys(Option<&'static Api>);

impl Sys {
    pub(crate) fn acquire(api: &'static Api) -> Result<Self, Status> {
        let mut users = SYS_USERS
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        if *users == 0 {
            check("MI_SYS_Init", unsafe { (api.sys.MI_SYS_Init)(0) })?;
            if let Some(version) = version(api) {
                tracing::info!(%version, "SigmaStar MI runtime version");
            }
        }
        *users += 1;
        Ok(Self(Some(api)))
    }

    pub(crate) fn close(&mut self) -> Result<(), Status> {
        if let Some(api) = self.0.take() {
            let mut users = SYS_USERS
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            *users -= 1;
            if *users == 0 {
                check("MI_SYS_Exit", unsafe { (api.sys.MI_SYS_Exit)(0) })?;
            }
        }
        Ok(())
    }
}

impl Drop for Sys {
    fn drop(&mut self) {
        if let Err(error) = self.close() {
            tracing::warn!(%error, "MI system cleanup failed");
        }
    }
}

pub(crate) fn version(api: &Api) -> Option<String> {
    let mut version = MI_SYS_Version_t::default();
    if unsafe { (api.sys.MI_SYS_GetVersion)(0, &mut version) } != 0 {
        return None;
    }
    let bytes: Vec<u8> = version
        .u8Version
        .iter()
        .copied()
        .take_while(|&byte| byte != 0)
        .map(|byte| byte as u8)
        .collect();
    Some(String::from_utf8_lossy(&bytes).into_owned())
}
