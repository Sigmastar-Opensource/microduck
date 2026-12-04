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
backend. The deployment package carries the MI runtime under `lib/mi/`. The startup script sets
`SGS_MI_LIB_DIR` to that directory. See the [runtime-loading details](../sgs-mi/README.md).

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
`--policy-base-url <url>` points at a mirror.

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

## Startup

`./start-real.sh [--no-policy]` runs `robotd` on the physical bus and starts `configd`, `duck-remote`, `duck-kws` and `sgs-mediad`.

The script starts the HTTP/WebSocket bridge at `http://<D2_IP>:8081`, using
`/run/robotd.sock`, and write its output to `remote.log`. Voice control runs alongside
the webpage, listens for “小鸭”, and waits five seconds for a command. Its configuration
is `etc/kws.toml` and its output is `duck-kws.log`.

On the physical bus, `sgs-mediad` serves the GC2053 (PAD2) camera as MJPEG at `http://<D2_IP>:8080/`;
its output is `sgs-mediad.log`. The D2 image ships no IQ file, so the package carries the GC2053 ISP
bin at `etc/iqfile/gc2053_2M30fps.bin` and `start-real.sh` points `--iqbin` at it. `sgs-mediad`
owns the ISP/SCL/JPEG hardware, so run one instance at a time. It coexists with duck-kws, which uses the IPU. See
[`docs/design/sgs-mediad.md`](../docs/design/sgs-mediad.md).

For automatic startup of the physical robot, run `/customer/microduck/start-real.sh` from the board's
boot hook after `/customer` and `/dev/pts` are mounted. If the BSP image has standalone supplicant
or `/customer/audio-init.sh` hooks, disable them when configuring boot. Disable BSP debug Telnet on
images used for wireless deployment.

## First use

### Wi-Fi setup

After startup, connect your phone to `duck-sigmastar` (password `12345678`). Open
`http://192.168.43.1:8081/setup` and submit your router's WPA2 network name and password. Once the duck
joins, switch your phone to the router's Wi-Fi and open `http://duck-sigmastar.local:8081/`.
If setup fails, reconnect to `duck-sigmastar` and reopen the setup page for the result.

Wi-Fi diagnostics go to `configd.log`. Keep `etc/configd/` across upgrades to retain the saved
Wi-Fi settings. See the [D2 provisioning design](../docs/design/app-path-design.md#d2-browser-provisioning)
for mDNS requirements and hotspot fallback.

## Audio configuration and diagnostics

With audio enabled, the startup script prepares the mixer and sound bank automatically and logs
both to `audio-init.log`. Read-only and commissioning modes skip audio preparation. Set
`audio.enabled = false` in `etc/robotd.toml` to disable audio or use `audio.bank` to set the bank path.
To choose a voice for a robot, set `DUCK_VOICE_SEED` to a fixed u32 integer before startup. The
seed defaults to 42. Changing it regenerates the bank and changes the voice. See the
[sound bank guide](../sounds/README.md).

For interactive playback or capture, set `D` to the absolute package directory and source
`"$D/scripts/alsa-env.sh"` to select the packaged ALSA environment.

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

The script manages `Line Playback Switch`. Leave that control out of the configuration. A failure
after muting leaves the output muted. Use card 0 for playback. The D2 default is `plughw:0`.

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
