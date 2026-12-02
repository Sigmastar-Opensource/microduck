# CoMake D2 deployment and third-party assets

[中文](README_CN.md)

This directory holds the architecture-specific dependencies (prebuilt ARMv7 ALSA, ONNX Runtime
and SigmaStar MI libraries) and the source startup scripts for manual `/customer/microduck`
deployment. The `lib/` MI runtime under `mi/arm/` is the ARMv7 hard-float set used by `duck-kws`
and `sgs-mediad` on D2.

Install the manual ARMv7 package at `/customer/microduck`. The D2 BSP provides TLV320AIC3104
kernel support, I2S0/I2C0 pinmux and clocks. The MicroDuck package includes ALSA 1.2.14 and the
D2 mixer setup. Do not run the RK/Armbian codec provisioning on D2.

## Package and configuration

`cargo d2` builds `duck-kws` with the Iford IPU backend and `sgs-mediad` with the Iford media
backend. The deployment package carries the MI runtime under `lib/mi/` and both startup scripts
set `SGS_MI_LIB_DIR` to that directory. See the [runtime-loading details](../sgs-mi/README.md).

Run `cargo run -p xtask -- d2` after `cargo d2`. The default staging directory is `dist-armv7`,
and the default archive and checksum are `microduck.tar.gz` and `microduck.tar.gz.sha256` in the
repository root. The archive contains one top-level `microduck/` directory, so extracting it into
`/customer` creates `/customer/microduck/`. The package contains the programs built by `cargo d2`
and the required runtime and policy assets.

The motion policies come from the model zoo named by `[workspace.metadata.d2]` in `Cargo.toml` —
one directory per slot, holding `policy.onnx`, `manifest.json` and `deployment-contract.json`. The
seven slots are the daemon's own `[policy]` slots, and a test holds the two lists together. Each
slot is fetched with `wget` and checked before it is staged: the file's sha256 must be what both
metadata documents name, and the documents must agree on the slot. `--policy-dir <dir>` takes the
same set from a checkout instead of the network — `../policies` has that layout — and
`--policy-base-url <url>` points at a mirror. `--strip <tool>` strips the staged copies; a package
for a board wants the ARMv7 toolchain's `strip`, and a test run does not care.

Packaging copies the ALSA 1.2.14 ARMv7 runtime from
[`3rdparty/alsa/arm/`](alsa/arm/).
The runtime requires the D2 system's ARM hard-float loader and glibc 2.33 or later.

Each model directory contains only `policy.onnx`, `manifest.json`,
`deployment-contract.json`, and, when supplied, `deployment-runtime.json` and
`deployment-execution.json`. The latter two preserve the exported command ranges and
execution parameters; training snapshots, YAML files and provenance reports are not shipped.
Deployment metadata is documented in [`docs/policy-manifest.md`](../docs/policy-manifest.md).

```text
bin/                    robotd, robotctl, configd, sounds, duck-remote, duck-kws, sgs-mediad and ALSA tools
lib/                    ONNX Runtime and libasound.so.2
share/alsa/             ALSA configuration and alsactl init data
etc/robotd.toml          application settings
etc/hd1910-calibration.toml  Feetech joint and IMU calibration for this duck
etc/audio-mixer.tsv      D2 routes and gains
etc/kws.toml             voice control settings
etc/iqfile/gc2053_2M30fps.bin  GC2053 ISP tuning file loaded by sgs-mediad
etc/*.default           current repository defaults for reviewing upgrades
scripts/audio-init.sh   D2 ALSA initialization
scripts/alsa-env.sh     package-local ALSA environment
scripts/d2-common.sh    shared startup preparation
policies/current/       HD1910 motion policies, one directory per slot, plus `.source`
sounds/                 generated on the board
```

Packaging into an existing directory preserves its active `etc/robotd.toml`,
`etc/audio-mixer.tsv`, `etc/kws.toml` and `etc/hd1910-calibration.toml`. The first three get
refreshed `.default` copies. When deploying to an existing board, preserve its active files and
`sounds/` too. For a board using this calibration, set `[bus].feetech_calibration` in its active
`etc/robotd.toml` to `/customer/microduck/etc/hd1910-calibration.toml` if the setting is missing.
Configurations with `audio.enabled = false` keep audio disabled until that setting is changed.

### Wi-Fi setup

Both `start-real.sh` and `start-sim.sh` launch `configd --d2-wifi` from the D2 package and point `duck-remote` at `/run/configd.sock` for browser setup. `configd` writes to `configd.log` in the package directory. Keep `etc/configd/` when upgrading the board to retain its saved Wi-Fi settings.

For automatic real-machine startup, call `/customer/microduck/start-real.sh` from the existing board boot hook after `/customer` and `/dev/pts` are mounted. Remove the standalone BSP supplicant startup hook. Disable the BSP debug telnet service on images used for wireless deployment.

On first start, connect your phone to the `duck-setup` hotspot; its password is `12345678`. Open `http://192.168.43.1:8081/setup`, enter the router's WPA2 SSID and password, and submit. After a successful join, move the phone to the router's Wi-Fi and get the board's new IP from the router. On failure, reconnect to the setup hotspot and reopen the page for the result.

See [the D2 provisioning design](../docs/design/app-path-design.md#d2-browser-provisioning) for the connection window and fallback behavior.

## Startup

- `./start-real.sh [--no-policy]` runs `robotd` on the physical bus and starts `configd`, `duck-remote`, `duck-kws` and `sgs-mediad`.
- `./start-sim.sh <PC_IP:PORT> [--no-policy]` runs `robotd` with a PC MuJoCo body and D2 audio and starts `configd`, `duck-remote` and `duck-kws`.

Both entry points start the HTTP/WebSocket bridge at `http://<D2_IP>:8081`, using
`/run/robotd.sock`, and write its output to `remote.log`. Voice control runs alongside
the webpage, listens for “小鸭”, and waits five seconds for a command. Its configuration
is `etc/kws.toml` and its output is `duck-kws.log`.

On the physical bus, `sgs-mediad` serves the GC2053 (PAD2) camera as MJPEG at `http://<D2_IP>:8080/`;
its output is `sgs-mediad.log`. The D2 image ships no IQ file, so the package carries the GC2053 ISP
bin at `etc/iqfile/gc2053_2M30fps.bin` and `start-real.sh` points `--iqbin` at it. `start-sim.sh`
does not start it, because a simulator has no PAD2 sensor. It owns the ISP/SCL/JPEG hardware, so run
one instance at a time; it coexists with duck-kws, which uses the IPU. See
[`docs/design/sgs-mediad.md`](../docs/design/sgs-mediad.md).

When restarting an entry point, stop any currently running services first.
Both body entry points read `etc/robotd.toml` through robotd's Rust parser
(`robotd --params ... audio-bank`). When audio is enabled, they check for an existing
robotd/aplay/arecord process while excluding the short-lived `audio-bank` probe itself, apply
`etc/audio-mixer.tsv`, then run the package's `sounds ensure-bank` with the configured bank path.
Robotd starts with that same TOML file.
Read-only and commissioning modes skip audio preparation.

Initialization and bank-generation output goes to `audio-init.log`. Failures are reported and
startup continues with robotd's existing optional-audio behavior. Persistent configuration is
never rewritten. Set `audio.enabled = false` to skip audio. No new retry service or runtime
configuration override is introduced.

Disable any BSP boot hook that still invokes `/customer/audio-init.sh`; the package invokes its
own `scripts/audio-init.sh`. Initialization must run with audio applications stopped. Separately
launched audio programs must respect the same ordering; the entry points do not supervise them.

Startup and manual mixer initialization use `scripts/alsa-env.sh` to select the package's
libraries, ALSA configuration and plugin directory. The initializer calls `bin/amixer` by its
absolute path. For interactive playback or capture, set `D` to the absolute package directory
and source `"$D/scripts/alsa-env.sh"` in the current shell. For manual `alsactl init`, pass
`-i "$D/share/alsa/init/00main"` to select the packaged init data.

Voice identity defaults to `DUCK_VOICE_SEED=42`. Override it with a stable per-robot u32 integer
before startup. A changed seed regenerates the bank and changes the voice. The bank path is read
from `audio.bank`, including locally edited paths.

## Mixer configuration

`etc/audio-mixer.tsv` contains control names and values separated by a literal Tab. Blank lines
and comments are allowed. The initializer checks entry formatting and duplicates, then checks
that every listed ALSA control exists before changing settings. ALSA validates control values.
Keep the complete D2 profile when tuning gains; routes and microphone channel selection depend
on the BSP and board wiring.

Validate without hardware:

```sh
sh scripts/audio-init.sh --check etc/audio-mixer.tsv
```

Apply with all audio applications stopped:

```sh
sh scripts/audio-init.sh etc/audio-mixer.tsv
```

The script waits up to 15 seconds for `/dev/snd/controlC0`, uses raw `amixer controls/cset`
instead of the simple mixer, mutes Line Out, applies the profile, and unmutes only on success.
`Line Playback Switch` is managed by the script and must not appear in the configuration.
A failure after muting leaves output muted. No background recording is started. Application
playback must match card 0; the D2 default is `plughw:0`.

Defaults are SoC playback gain 0 dB, codec PCM -12 dB, DAC-to-line 0 dB, Line Out 0 dB,
and capture PGA +30 dB. Mixer success can update only regmap cache; verify I2C, clocks and
analog output during actual PCM playback. Initialization alone is not an audio health verdict.

## Verification

Test a generated voice WAV with `aplay -D plughw:0 <file.wav>`, then run
`bin/robotctl --robot-socket /run/robotd.sock quack` with robotd running. Verify real-time synthesis
separately: it requests mono 48 kHz S16_LE with a 40 ms buffer and 10 ms period.

Verify basic capture at 48 kHz stereo and the format used by `duck-kws` at 16 kHz stereo.
Use the stereo meter to confirm that Mic3R reaches the right channel, then verify wake word detection.

```sh
arecord -D hw:0,0 -f S16_LE -r 48000 -c 2 -d 10 -V stereo /tmp/mic-test.wav
arecord -D hw:0,0 -f S16_LE -r 16000 -c 2 -d 10 -V stereo /tmp/mic-kws-test.wav
```

Only the right channel carries Mic3R. The D2 profile disables petting detection.
