# sgs-mediad

[简体中文](README_CN.md)

D2 MJPEG camera snapshot. One fixed pipeline — sensor GC2053 on PAD2 → VIF → ISP → SCL → VENC(JPEG) at
1920×1080@30 q75 with 3DNR at level 2 — served as `multipart/x-mixed-replace` on port 8080, so a
browser can watch `http://<board-ip>:8080/` directly. The 3DNR level is not an argument; why it is
that level, and what the startup log reports about it, is
[`docs/design/sgs-mediad.md`](../docs/design/sgs-mediad.md#3dnr).

```sh
sgs-mediad                                   # IQ /customer/microduck/etc/iqfile/gc2053_2M30fps.bin, port 8080
sgs-mediad --iqbin /path/to/other_gc2053_tuning.bin --port 8080
```

`3rdparty/start-real.sh` starts it on the D2. `start-sim.sh` does not: a simulator has no PAD2.

## Why it exists

A quick way to see what the camera sees while bring-up is in progress, and a reference for the MI
sensor/ISP/SCL/VENC sequence. It is a diagnostic stream, not the robot's video path — there is no
control channel and no return path.

## Build

`cargo d2` builds it for the board. The `media` backend is enabled for `armv7-unknown-linux-gnueabihf`
by `sgs-mediad/Cargo.toml`; a host build compiles without the SDK so the fan-out and HTTP server are
testable.

```sh
cargo test -p sgs-mediad --all-targets
cargo build --release --target armv7-unknown-linux-gnueabihf -p sgs-mediad --features sdk
```

The MI binding lives in `sgs-mi::media`; the resource plan and the fixed geometry are
[`docs/design/sgs-mediad.md`](../docs/design/sgs-mediad.md).
