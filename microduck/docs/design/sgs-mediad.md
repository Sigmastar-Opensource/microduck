# Camera snapshot: `sgs-mediad`

`sgs-mediad` turns the D2's GC2053 camera on PAD2 into a live MJPEG stream on port 8080. It is a
diagnostic
view of the camera, not the robot's video path: it has no control channel, no return path and no
audio, and it is the only consumer of the ISP/SCL/VENC resources it takes. Anything that needs a
session should be built on WebRTC instead.

## Scope

- One fixed pipeline: sensor GC2053 (PAD2) → VIF(group 1/dev 4) → ISP(0/0) → SCL(0/0) → VENC JPEG(dev 8/chn 0).
- Output fixed at 1920×1080 @ 30 fps, JPEG quality 75, 3DNR at LEVEL2. There is no geometry,
  quality or denoise argument.
- One HTTP endpoint, `GET /`, answered with `multipart/x-mixed-replace`.
- The IQ bin is `etc/iqfile/gc2053_2M30fps.bin` inside the package by default, overridable with
  `--iqbin`.

It contains no GStreamer, no WebSocket, no control channel and no configuration file. `robotd`'s
`[camera]` section (read by `mediad` on the RK board) is not consulted here.

## Why the pipeline is fixed

One board, one sensor, one use. A geometry argument would be a second place the 1920×1080 assumption
lives, and the SCL and VENC channel attributes are built from it before anything can be validated.
On the D2 the sensor is a GC2053 and the sensor mode is always 0.

The IQ path is the one real failure mode and the one argument worth having: a wrong or missing bin
produces a picture rather than an error.

## Resource ownership

One `sgs_mi::media::Camera` owns the whole lifecycle and loads the bundled MI runtime on first
open. See [`sgs-mi`](../../sgs-mi/README.md) for library loading and the ABI bindings.

| Resource | Reservation |
| --- | --- |
| Sensor / VIF | GC2053 on PAD2, group 1, device 4, port 0 |
| ISP | device 0, channel 0, port 0 |
| SCL | device 0, channel 0, port 0 |
| VENC JPEG | device 8, channel 0 |

`sgs-mi` manages the MI_SYS lifetime in each process. The device and channel ids above are
exclusive: a second `sgs-mediad` on the same board fails at `open` with an MI error, and the error
message says which step. `sgs-mediad` and `duck-kws` do not overlap and run together.

`Camera::open` initializes in this order and records each step: SYS, sensor, VIF group/device, ISP
(including the 3DNR level, read back), IQ bin, SCL, VENC, the three bindings, the SCL output port,
and finally the VIF output port — the source is enabled last so nothing is produced while downstream
is incomplete. Every failure path and `close` tear down the resources that were acquired. A bin that is missing or
never becomes loadable is an error: an untuned ISP produces a picture, just a wrong one.

## 3DNR

The ISP channel runs with `e3DNRLevel = E_MI_ISP_3DNR_LEVEL2`, fixed in
[`sgs-mi/src/media/camera.rs`](../../sgs-mi/src/media/camera.rs). It is not an argument: `open` is told
an IQ bin and nothing else, because a level argument would be a second place the picture is
described, and the level cannot be changed while the channel runs — the vendor's own runtime command
(`isp_3dnr`) brackets the change with `MI_ISP_StopChannel`/`StartChannel`.

LEVEL2 is what the vendor ships. Of the nine SDK samples under
`SourceCode/sdk/verify/sample_code` that turn 3DNR on, eight use LEVEL2 (`pmf`, `eis`, `drag`, UVC,
AOV, AI-glasses, two RTOS preloads) and one uses LEVEL1 (`1snr_4m30p_ipu_ptree.json`, the only
ptree config at 30 fps); `isp_3dnr`'s help text calls `0~2` the range even though the enum goes to
LEVEL7, and the IQ dialog's spin box defaults to 2. Nothing in the SDK uses level 3 or above, and
the shipping ptree configs top out at 2.

This is a deliberate departure from the closest vendor sample, `venc/jpeg_snapshot`, which is
otherwise the reference for this file's resource ids, bind types, port depth and IQ-readiness wait
and which leaves 3DNR at `OFF`. A JPEG snapshot needs no temporal filtering; a stream somebody
watches does, and 3DNR at level 2 is the mildest setting that the vendor tunes for.

**Two things are checked at open, because either can leave the picture unchanged with no error:**

- The level is read back with `MI_ISP_GetChnParam`. A level the ISP did not take fails `open`.
- The IQ bin's own NR3D node is read with `MI_ISP_IQ_GetNr3d` and reported by `Camera::nr3d`. If the
  bin does not enable NR3D, the level runs on the algorithm's default noise model and the daemon
  logs a warning rather than pretending otherwise. This is not hypothetical: the vendor's
  `iqfile/` tree ships no GC2053 tuning at all, so what that bin contains has never been inspected
  in this repository.

**No `ne` calibration is loaded.** 3DNR's noise-shape calibration is a separate file
(`E_SS_CALI_ITEM_NE`, loaded with `MI_ISP_ApiCmdLoadCaliData`), and the vendor ships one only for
imx681 (`12m_ne_cali.data`, `3m_ne_cali.data`). It is an optimisation, not an enable: `pmf`, `eis`,
UVC and AOV all run 3DNR without it. The follow-up if the picture deserves it is an IQ Tool
3DNR-calibration pass for this sensor, not a code change.

What is not known here and needs a board: whether `gc2053_2M30fps.bin` enables NR3D (the startup
log now says), the reference-frame cost at 1080p30 alongside `duck-kws` on the IPU, and whether
level 2 smears real motion badly enough for this to be a diagnostic view rather than a camera.

## The package carries the IQ bin

The D2 kernel loads `gc2053_mipi.ko` at boot, but the image ships no IQ file, so the package installs
`etc/iqfile/gc2053_2M30fps.bin` beside the binaries and the start script points `--iqbin` at it.
`sgs-mediad` therefore does not insmod anything and carries no bin of its own; it only reads the one
it is pointed at.

## The frame path

`sgs_mi::media::Camera::next_jpeg(timeout)` selects on the VENC fd, queries, gathers the packs into
one owned JPEG, releases the stream, and returns `None` on timeout. The MI PTS is preserved but is
not presented as exposure time.

The daemon keeps one latest frame behind a mutex and a condition variable. Every listener waits for
the next generation; a client that falls behind skips frames rather than queueing them, which is
what keeps a browser stream live. It is bounded to 8 concurrent clients, and the rest are refused
with `503`.

## Signal and shutdown

`SIGINT`/`SIGTERM` set a flag. `main` then closes the latest-frame cell, which wakes every HTTP
listener, joins the capture thread, and only then stops the listener and releases the MI pipeline.
Closing the listeners first would leave a client blocked on a frame that will never arrive. The
listener is bound before the pipeline starts, so a port already in use fails before MI resources are
acquired.

## Build

`cargo d2` builds it for the D2. The `media` feature is enabled for `armv7-unknown-linux-gnueabihf`
by `[target.armv7-unknown-linux-gnueabihf.dependencies]` in `sgs-mediad/Cargo.toml`; a host build
compiles without the SDK and `Camera::open` reports that the backend is off.

```sh
cargo test -p sgs-mediad --all-targets
cargo clippy -p sgs-mi --all-targets --target armv7-unknown-linux-gnueabihf
```

## Startup

`3rdparty/start-real.sh` starts it alongside `robotd`, `duck-remote` and `duck-kws`:

```sh
"$D/bin/sgs-mediad" --iqbin "$D/etc/iqfile/gc2053_2M30fps.bin" --port 8080
```

`start-sim.sh` does not, because a simulator has no PAD2 sensor.

## Validation

Host tests cover the frame fan-out, the multipart framing, request handling and the client bound.
The pipeline itself — sensor modes, IQ color, JPEG quality, long-running stability — needs a D2 with
the camera attached.
