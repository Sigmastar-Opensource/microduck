# sgs-mi

[简体中文](README_CN.md)

Rust bindings for SigmaStar Iford MI on D2 ARMv7/glibc. `Model` owns IPU inference and tensor
buffers. `media::Camera` owns the [PAD2 JPEG pipeline](../docs/design/sgs-mediad.md).

The `ipu` and `media` features enable their respective backends. `cargo d2` builds both daemons
using the ABI declarations in `src/mi/`, with one Rust module per shared library. The declarations
were generated for ARMv7 hard-float from the Iford SDK. `cargo d2` builds directly from these
declarations and checks the C data structure layouts at compile time. Regenerate and recheck the ABI when changing the vendor
runtime or extending the API subset.

The D2 deployment scripts set `SGS_MI_LIB_DIR` to the package's `lib/mi`; standalone runs default
to `/customer/microduck/lib/mi`. Libraries are loaded on first use. CAM wrappers and
`libmi_common.so` are loaded before consumers so data relocations resolve. The ISP algorithm, CUS3A
and ISP libraries have cyclic function dependencies and use `RTLD_LAZY | RTLD_GLOBAL`. Handles stay
live for the process lifetime. Missing libraries and missing API symbols are reported at startup.

MI_SYS is acquired on the first hardware open in the process and exited when the last user
releases it. The D2 BSP supplies the kernel drivers and IPU firmware.

To run the runtime probe, cross-build the example with `cargo zigbuild --release --target
armv7-unknown-linux-gnueabihf.2.33 -p sgs-mi --features ipu,media --example probe`. Run `probe` on D2
with `SGS_MI_LIB_DIR` pointing at the packaged libs. Pass `--bind-only` to exercise loading and
symbol lookup without initializing MI_SYS.
