<h1 align="center">Microduck on CoMake D2</h1>

<p align="center">
  <em>A 15-servo biped that walks on reinforcement-learning policies, running on the CoMake D2 (SigmaStar iford).</em>
</p>

<p align="center">
  <a href="README_CN.md">中文</a> ·
  <a href="3rdparty/README.md">D2 deployment</a> ·
  <a href="docs/design/architecture.md">How it works</a> ·
  <a href="CONTRIBUTING.md">Contributing</a> ·
  <a href="https://github.com/fanhao375/microduck-replica">Hardware replica</a>
</p>

---

## 1. Introduction

**This repo is the duck's brain, adapted to the D2.** A 50 Hz control loop (`robotd`) drives fifteen
Feetech servos from neural policies; a browser console, a local wake-word and a per-robot voice sit
on top. Everything ships as one ARMv7 package that is unpacked into `/customer/microduck`.

> **Hardware prerequisite:** To build the physical robot from scratch, see the [hardware assembly guide](https://github.com/fanhao375/microduck-replica) for 3D printing, mechanical assembly, servo installation, and calibration.

The design and the policies come from Pollen Robotics' Microduck. The policies are trained in
**[microduck_rl](https://github.com/Sigmastar-Opensource/microduck_rl)** (MuJoCo and PPO) and exported to
ONNX; the D2 package downloads the exported set over the network with `wget` from the `policy_base_url` in
`[workspace.metadata.d2]` in [`Cargo.toml`](Cargo.toml).

> **Note:** the console on port 8081 has no login. Anyone on the same network can drive the robot,
> so only use it on a network you trust. On first power-up, hold the duck off the ground until
> `robotctl health` looks normal.


### What it does

The package ships these policy slots:

| Slot | Behaviour |
|---|---|
| `walk` | Walks, driven from the console |
| `sitstand` | Sits and stands up; also gets the duck back up after a fall |
| `ground_pick` | Beak to the floor, picks something up |
| `kick_left`, `kick_right` | Kicks a ball |
| `roulade` | Rolls forward on command |

### Programs used on D2

| Program | Role |
|---|---|
| [`robotd`](robotd/README.md) | Runs the 50 Hz control loop, reads the IMU, drives the Feetech servos, and handles policy inference, safety and audio. |
| [`duck-remote`](duck-remote/README.md) | Serves the LAN browser console on port 8081 and relays commands to `robotd`. |
| [`configd`](configd/README.md) | Manages D2 Wi-Fi via the BSP radio stack. The browser setup page is served by `duck-remote`. |
| [`duck-kws`](duck-kws/README.md) | Listens for the wake word and routes spoken commands to `robotd`. |
| [`sgs-mediad`](sgs-mediad/README.md) | Serves the PAD2 camera over MJPEG on port 8080 in `start-real.sh`. |
| [`sounds`](sounds/README.md) | Generates the robot's voice bank during startup when audio is enabled. |
| [`robotctl`](robotctl/README.md) | Checks health, lists policies and runs commands such as `robot init` and `quack`. On D2, pass `--robot-socket /run/robotd.sock`. |
| [`aplay`, `arecord`, `amixer`, `alsactl`](3rdparty/README.md) | Bundled ALSA tools for playback, capture, mixer settings and codec setup. |

`duck-remote`, `duck-kws` and `robotctl` talk to `robotd` over JSON-RPC at `/run/robotd.sock`.
The D2 configuration template is [`deploy/d2/robotd.toml`](deploy/d2/robotd.toml). The servo and
IMU calibration is installed as `etc/hd1910-calibration.toml`.

## 2. Quick start

### 2.1 SDK image build

If you do not need to build the SDK image yourself, you can use the provided image and skip the build steps in this section.

The D2 image is built from the SigmaStar SDK; the microduck package is deployed on top of it. Host
requirements are in the vendor's
[environment setup guide](https://doc.comake.online/d2_sigdoc_zh/customer/IPC/EnvironmentSetup/Environmentsetup_D2_zh.html).
The build host needs Ubuntu 18.04 or newer and the SDK's build dependencies (`bc`, `bison`, `flex`,
`cmake`, `libncurses5-dev`, `squashfs-tools`, `mtd-utils`, …), with bash as the default shell.

Unpack the cross toolchain into the repository-local `.toolchain/` directory:

```sh
mkdir -p .toolchain
tar -xvf gcc-11.1.0-20210608-sigmastar-glibc-x86_64_arm-linux-gnueabihf.tar.xz -C .toolchain
```

Export the build variables in the current shell (or a project-local environment script):

```sh
export PATH="$PWD/.toolchain/gcc-11.1.0-20210608-sigmastar-glibc-x86_64_arm-linux-gnueabihf/bin:$PATH"
export CROSS_COMPILE=arm-linux-gnueabihf-
export ARCH=arm
```

Select the D2 defconfig and build the image:

```sh
cd SourceCode/project
make ipc_iford.emmc.glibc-11.1.0-ext4fs.ssc029d.256.bga8_lpddr4x_d2_microduck_defconfig
make clean; make image -j16          # first full build, boot and kernel included
make image-usb-factory -j16          # empty-flash image
```

The image lands in `project/image/output/images/Usb_Ufu_Upgrade/`, together with the flashing
tools. Always `make clean` after switching defconfig; for later kernel-only or boot-only changes,
rebuild just those (`make linux-kernel`, `make boot`).

On first boot, configure the network from the board (a USB RNDIS virtual NIC, board address
`192.168.7.2`):

```sh
sh /customer/sample_code/bin/resource/setup_rndis.sh
```

Once the PC has an interface on the same subnet, files can be mounted:

```sh
mount -t nfs -o nolock -o tcp 192.168.7.20:/d/nfs /mnt
```

> This is the USB network for development; putting a duck on a normal network still uses the Wi-Fi
> steps in §2.4.

The image does not contain the microduck package; building, packaging and installing it are
§2.2–§2.4.

### 2.2 Build

Before building the microduck package, prepare the build prerequisites:

- Rust 1.99 or newer (see `rust-version` in [`Cargo.toml`](Cargo.toml)). Use rustup to add the ARMv7
  target's standard library — this installs only Rust's `std` for that triple, not a C compiler or
  linker:

  ```sh
  rustup target add armv7-unknown-linux-gnueabihf
  ```

- `zig` and `cargo-zigbuild`, which supply the linker, C compiler and sysroot.
  `cargo d2` pins the glibc floor to 2.33, the board's own:

  ```sh
  pip install ziglang          # or inside a conda env; provides `zig`
  cargo install cargo-zigbuild
  ```
- `wget`, to download the policies from the model URL (`policy_base_url`).

`cargo d2` is the alias in [`.cargo/config.toml`](.cargo/config.toml) that builds the package's
crates and nothing else. A plain `cargo build --target armv7-unknown-linux-gnueabihf` builds only the
default members, which is not this image.

```sh
cargo d2        # release build for armv7-unknown-linux-gnueabihf
```

### 2.3 Package

```sh
cargo run -p xtask -- d2
# → microduck.tar.gz and microduck.tar.gz.sha256
```

Binaries are packed unstripped. To shrink the package, pass `--strip <tool>` with an
ARMv7-capable `strip` (e.g. the vendor's `arm-linux-gnueabihf-strip`); the host's x86 `strip`
cannot read ARM ELF.

The policies are downloaded with `wget` from the model URL (`policy_base_url`) and checked against their own metadata before
they are staged. `--policy-dir <dir>` takes the same set from a local checkout, and
`--policy-base-url <url>` points at a mirror. The staging directory defaults to `dist-armv7/`; `microduck.tar.gz` and `microduck.tar.gz.sha256` are written to the current repository directory.

### 2.4 Board setup

1. Copy `microduck.tar.gz` to the D2 and unpack it. The archive has one top-level `microduck/`
   directory:

   ```sh
   tar -xzf microduck.tar.gz -C /customer      # creates /customer/microduck
   cd /customer/microduck
   chmod +x ./*                      # make the shell scripts and binaries executable
   ```

2. Review the configuration in `etc/`: `robotd.toml` (application settings), `hd1910-calibration.toml`
   (servo and IMU calibration for this duck; `[bus].feetech_calibration` must point to
   `/customer/microduck/etc/hd1910-calibration.toml`), `audio-mixer.tsv` (D2 routes and gains) and
   `kws.toml` (voice control).
3. Audio: startup runs the package's own `scripts/audio-init.sh`, which applies `etc/audio-mixer.tsv`.
   Optionally set a stable per-robot voice with `DUCK_VOICE_SEED`
   (default 42) before startup. Set `audio.enabled = false` in `robotd.toml` to skip audio. [Sound bank guide](sounds/README.md)
4. For Wi-Fi provisioning with `configd`, follow the [D2 Wi-Fi setup instructions](3rdparty/README.md#wi-fi-setup).

5. Start (stop any running services first):

   ```sh
   ./start-real.sh                   # physical servo bus (also starts sgs-mediad camera)
   ./start-sim.sh <PC_IP:PORT>      # or: a MuJoCo body on a PC
   ```

   Both scripts start `configd`, `robotd`, `duck-remote` and `duck-kws`. `./start-real.sh` also starts `sgs-mediad`.
   See the [deployment guide](3rdparty/README.md) for the package layout and audio setup, and the [simulation guide](docs/robot/simulation.md) for MuJoCo setup.

### 2.5 First use

After startup, try the controls, voice commands and camera preview.

- **Browser console**. On a trusted LAN, open `http://<D2_IP>:8081/`. On the physical robot, support the body before pressing **舵机使能** to enable the servos, then **启用策略** to enable the policy. Use the left stick to move and the right stick to turn. Press `Space` or **■ 停止移动** to stop moving while keeping torque on. [Console guide](duck-remote/README.md)
- **Voice control**. Say 「小鸭」, wait for the cue, then say 「叫一声」 within five seconds to hear the duck chirp. [Voice guide and keyword list](duck-kws/README.md#commands)
- **Camera preview**. After running `start-real.sh`, open `http://<D2_IP>:8080/` to see the live feed. [Camera service guide](sgs-mediad/README.md)

## Version and license

Version 0.15.1 (`[workspace.package]` in [`Cargo.toml`](Cargo.toml)), Apache-2.0 — see [LICENSE](LICENSE).

## Documentation index

| Task | Documents |
|---|---|
| Deploy on D2 | [Package layout, startup and audio setup](3rdparty/README.md) |
| Operate the robot | [`robotctl` cheat sheet](docs/robot/cheatsheet.md) · [LAN console](duck-remote/README.md) · [Simulation](docs/robot/simulation.md) |
| Integrate with the robot | [FAQ](docs/faq.md) · [Policy manifest](docs/policy-manifest.md) |
| Understand D2 services | [Architecture](docs/design/architecture.md) · [Control loop](docs/design/robotd-design.md) · [LAN control](docs/design/duck-remote.md) · [Voice control](docs/design/voice-control.md) · [Camera preview](docs/design/sgs-mediad.md) |
| Contribute | [Build, test and release](CONTRIBUTING.md) |

See the [full documentation index](docs/README.md) for robot guides, design documents, project records and ideas.
