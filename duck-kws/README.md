# duck-kws

[简体中文](README_CN.md)

Local Chinese voice control for SigmaStar D2 / Iford. Say **小鸭**, wait for the
short cue, then say **叫一声** within **5 seconds**. You should hear the duck chirp.
See [Commands](#commands) for the full keyword list.

The [voice-control design](../docs/design/voice-control.md) describes session timing, action routing and audio modes.

## Run on D2

Both D2 startup scripts launch `duck-kws` alongside the browser console. Start the
one that matches your setup.

```sh
# Real robot
/customer/microduck/start-real.sh

# Robot connected to a PC simulator
/customer/microduck/start-sim.sh <PC_IP:PORT>
```

Use the simulator's listening port for `PORT`. The console is available at
`http://<D2_IP>:8081/`. Check `/customer/microduck/duck-kws.log` for voice events
and keyword matches. A match can appear in the log even when the session filters it out.
See the [logging details](../docs/design/voice-control.md#capture-and-playback).

The installed configuration is `/customer/microduck/etc/kws.toml`. The three Iford
models, vocabulary and keyword file are under `/customer/microduck/policies/kws`.
Capture uses native 16 kHz S16_LE stereo, right channel 1 (Mic3R).

## Commands

1. Say **小鸭** and wait for the short cue.
2. Say one keyword within **5 seconds**. Start with **叫一声** to check speaker playback.
3. Say **小鸭** again before the next ordinary command. You can also say **小鸭，叫一声** in one breath to skip the cue if the command is recognised in time.

Unrecognised speech gets no reply. The recogniser can trigger on keywords inside
negations or quotations. Say **停止** or **取消** without waking again when a voice
session, action or audio mode is active. This requests a stop of robot motion through
`robot.stop`. A body skill already running, such as a front roll, may continue.
See the [session and execution contract](../docs/design/voice-control.md#sessions).

These are the defaults used when `kws.toml` omits `bindings`.

| What you want to do | Say |
|---|---|
| Wake the duck | 小鸭 |
| Hear a chirp | 叫一声 |
| Hear a greeting | 打招呼、问好 |
| Sit down | 坐下、坐下来 |
| Stand up | 站起来、起立 |
| Stop | 停止、停下来 |
| Cancel | 取消 |
| Roll forward | 前滚翻、翻跟头 |
| Pick something up from the ground | 捡东西、低头捡东西 |
| Nod | 点头 |
| Shake the head | 摇头 |
| Tilt the head | 歪头 |
| Move forward briefly | 走一步、走一小步 |
| Start echo mode | 开始复读 |
| End echo mode | 结束复读 |
| Start music mode | 听音乐 |
| End music mode | 结束音乐 |
| Ask for a reaction while music mode is active | 感觉怎么样、喜欢这首歌吗 |

Echo mode repeats short utterances. Music mode listens to the music around the
robot and responds to the question keywords. Both modes stay active after the
initial command window closes. Use the corresponding end keyword or say **停止**
or **取消** to leave the mode. See the [audio mode details](../docs/design/voice-control.md#capture-and-playback).

## Validate and troubleshoot

```sh
/customer/microduck/bin/duck-kws --check
/customer/microduck/bin/duck-kws --observe
/customer/microduck/bin/duck-kws --wav sample.wav
```

- `--check` validates configuration and keyword coverage without opening the IPU,
  microphone, robot socket or player.
- `--observe` listens to the live microphone and reports proposed actions without
  calling `robotd` or playing audio. Stop the instance launched by the startup script
  before opening the microphone with a second instance. Run the binary without flags
  for normal command execution through `/run/robotd.sock`.
- `--wav` replays a 16 kHz signed 16-bit PCM recording in observation mode. It reads
  channel 0 by default. Use `--channel` to select another channel.

JSON session events go to stdout and keyword diagnostics go to stderr. Use
`--seconds` to limit live capture. SIGINT and SIGTERM stop capture and cancel local work.

## Configure keywords

`kws.toml` controls head roll amplitude, bounded step speed/duration, echo limits,
playback device and the keyword-to-action mapping. A custom `bindings` array
replaces the built-in mappings; include the control bindings you want. Add matching
pinyin token entries to `keywords.txt`. For a custom skill use `action = "skill"`
and `skill = "<installed robotd skill name>"`. Startup refuses missing token or
keyword coverage. Keyword changes do not require recompiling the IPU models.

Sound playback, expressions and motion cleanup follow the
[execution contract](../docs/design/voice-control.md#execution).

## Build and verify

```sh
cargo test -p duck-kws --all-targets
cargo clippy -p duck-kws --all-targets --no-deps -- -D warnings
cargo run -p duck-kws -- --config deploy/d2/kws.toml --model-dir duck-kws/models --check
```

Build the ARMv7 target to enable the bundled static backend, as described
in [sgs-mi](../sgs-mi/README.md). Host tests cover sessions, audio buffering,
transport errors, executor completion/cancellation and independent cleanup. They do
not establish D2 recognition accuracy or hardware action correctness. Calibrate
head roll, step parameters and capture/playback suppression on the board before
unattended operation.
