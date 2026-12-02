# CoMake D2 部署与第三方资源

[English](README.md)

本目录存放与架构相关的依赖（预编译的 ARMv7 ALSA、ONNX Runtime 和 SigmaStar MI 库），以及用于手动部署到
`/customer/microduck` 的启动脚本源码。`mi/arm/` 下的 MI 运行库是 D2 上 `duck-kws` 和 `sgs-mediad`
使用的 ARMv7 硬浮点库。

将手动打包的 ARMv7 包安装到 `/customer/microduck`。D2 BSP 提供 TLV320AIC3104 内核支持，以及 I2S0/I2C0 的 pinmux 和时钟。MicroDuck 包内含 ALSA 1.2.14 和 D2 mixer 配置。请勿在 D2 上运行 RK/Armbian 的 codec 配置流程。

## 打包与配置

`cargo d2` 会构建带 Iford IPU 后端的 `duck-kws`，以及带 Iford 媒体后端的 `sgs-mediad`。部署包把 MI 运行库放在 `lib/mi/` 下，两个启动脚本都会把 `SGS_MI_LIB_DIR` 设为该目录。详见[运行库加载说明](../sgs-mi/README.md)。

执行 `cargo d2` 之后，再运行 `cargo run -p xtask -- d2`。默认暂存目录为 `dist-armv7`，默认的压缩包和校验文件是仓库根目录下的 `microduck.tar.gz` 和 `microduck.tar.gz.sha256`。压缩包只含一个顶层目录 `microduck/`，因此解压到 `/customer` 会得到 `/customer/microduck/`。包内含 `cargo d2` 构建出的程序，以及所需的运行库和策略资源。

运动策略来自 `Cargo.toml` 中 `[workspace.metadata.d2]` 指定的 model zoo：每个 slot 一个目录，内含 `policy.onnx`、`manifest.json` 和 `deployment-contract.json`。这七个 slot 就是守护进程自己的 `[policy]` slot，并有测试保证两份列表一致。每个 slot 都通过 `wget` 下载，并在暂存前校验：文件的 sha256 必须与两份元数据文档所写一致，且两份文档对 slot 的描述必须一致。`--policy-dir <dir>` 可以从本地检出目录而不是网络获取同一套文件（`../policies` 即此布局），`--policy-base-url <url>` 可指向镜像。`--strip <tool>` 会对暂存的副本执行 strip；给板子用的包应使用 ARMv7 工具链的 `strip`，测试运行则无所谓。

打包时会从 [`3rdparty/alsa/arm/`](alsa/arm/) 复制 ALSA 1.2.14 ARMv7 运行库。该运行库要求 D2 系统具备 ARM 硬浮点加载器和 glibc 2.33 或更高版本。

每个模型目录只包含 `policy.onnx`、`manifest.json`、`deployment-contract.json`，以及（若提供）`deployment-runtime.json` 和 `deployment-execution.json`。后两者保留导出的指令范围和执行参数；训练快照、YAML 文件和溯源报告不会随包发布。部署元数据见 [`docs/policy-manifest.md`](../docs/policy-manifest.md)。

```text
bin/                    robotd、robotctl、configd、sounds、duck-remote、duck-kws、sgs-mediad 和 ALSA 工具
lib/                    ONNX Runtime 和 libasound.so.2
share/alsa/             ALSA 配置和 alsactl init 数据
etc/robotd.toml          应用设置
etc/hd1910-calibration.toml  这只鸭子的 Feetech 关节和 IMU 标定
etc/audio-mixer.tsv      D2 的通路和增益
etc/kws.toml             语音控制设置
etc/iqfile/gc2053_2M30fps.bin  sgs-mediad 加载的 GC2053 ISP 调校文件
etc/*.default           仓库当前默认值，用于对照升级
scripts/audio-init.sh   D2 ALSA 初始化
scripts/alsa-env.sh     包内 ALSA 环境
scripts/d2-common.sh    公共启动准备
policies/current/       HD1910 运动策略，每个 slot 一个目录，外加 `.source`
sounds/                 在板端生成
```

打包到已有目录时，会保留其中生效的 `etc/robotd.toml`、`etc/audio-mixer.tsv`、`etc/kws.toml` 和 `etc/hd1910-calibration.toml`，其中前三个会刷新 `.default` 副本。部署到已有的板子时，也要保留它生效的文件和 `sounds/`。对于使用该标定的板子，若其生效的 `etc/robotd.toml` 中缺少 `[bus].feetech_calibration`，请把它设为 `/customer/microduck/etc/hd1910-calibration.toml`。`audio.enabled = false` 的配置在修改该项之前会一直关闭音频。

### Wi-Fi 配网

`start-real.sh` 和 `start-sim.sh` 都会启动 D2 部署包内的 `configd --d2-wifi`，并让 `duck-remote` 通过 `/run/configd.sock` 提供浏览器配网。`configd` 的日志写入部署目录下的 `configd.log`。升级时保留 `etc/configd/`，以保留已保存的 Wi-Fi 配置。

需要开机自动启动实物鸭时，在板端现有启动钩子中于 `/customer` 和 `/dev/pts` 挂载后运行 `/customer/microduck/start-real.sh`，并移除独立的厂商 Wi-Fi supplicant 启动钩子。无线部署镜像应关闭 BSP 的调试 Telnet 服务。

首次启动后，用手机连接 `duck-setup` 热点，密码为 `12345678`。打开 `http://192.168.43.1:8081/setup`，填写路由器的 WPA2 Wi-Fi 名和密码。配网成功后，将手机切到同一个 Wi-Fi，从路由器的设备列表查找板卡地址。失败时重新连接鸭子热点并打开同一页面查看结果。

连接窗口和回退规则见 [D2 配网设计](../docs/design/app-path-design.md#d2-browser-provisioning)。

## 启动

- `./start-real.sh [--no-policy]` 在真实舵机总线上运行 `robotd`，同时启动 `configd`、`duck-remote`、`duck-kws` 和 `sgs-mediad`。
- `./start-sim.sh <PC_IP:PORT> [--no-policy]` 使用 PC 上的 MuJoCo 本体和 D2 音频运行 `robotd`，同时启动 `configd`、`duck-remote` 和 `duck-kws`。

两个入口都会启动 HTTP/WebSocket 桥接，地址为 `http://<D2_IP>:8081`，通过 `/run/robotd.sock` 通信，输出写入 `remote.log`。语音控制与网页同时运行，监听“小鸭”，之后等待五秒接收指令。其配置为 `etc/kws.toml`，输出为 `duck-kws.log`。

在物理总线上，`sgs-mediad` 以 MJPEG 提供 GC2053（PAD2）摄像头画面，地址为 `http://<D2_IP>:8080/`，输出为 `sgs-mediad.log`。D2 镜像不带 IQ 文件，所以包内携带 GC2053 的 ISP bin，位于 `etc/iqfile/gc2053_2M30fps.bin`，`start-real.sh` 会把 `--iqbin` 指向它。`start-sim.sh` 不启动它，因为模拟器没有 PAD2 传感器。它独占 ISP/SCL/JPEG 硬件，因此同一时间只能运行一个实例；它可以与使用 IPU 的 duck-kws 共存。详见 [`docs/design/sgs-mediad.md`](../docs/design/sgs-mediad.md)。

重启入口脚本时，先停止当前正在运行的服务。两个本体入口都通过 robotd 的 Rust 解析器（`robotd --params ... audio-bank`）读取 `etc/robotd.toml`。启用音频时，它们会检查是否已有 robotd/aplay/arecord 进程（排除短暂存在的 `audio-bank` 探测本身），应用 `etc/audio-mixer.tsv`，然后用配置的 bank 路径运行包内的 `sounds ensure-bank`。robotd 使用同一个 TOML 文件启动。只读模式和调试（commissioning）模式会跳过音频准备。

初始化和 bank 生成的输出写入 `audio-init.log`。失败会被报告，启动仍按 robotd 现有的可选音频行为继续。持久配置不会被改写。设置 `audio.enabled = false` 可跳过音频。没有引入新的重试服务或运行时配置覆盖。

请禁用 BSP 中仍会调用 `/customer/audio-init.sh` 的启动钩子；包内会调用自己的 `scripts/audio-init.sh`。初始化必须在所有音频应用停止的情况下运行。另行启动的音频程序也必须遵守同样的顺序，入口脚本不会监管它们。

启动和手动 mixer 初始化使用 `scripts/alsa-env.sh` 来选择包内的库、ALSA 配置和插件目录。初始化脚本通过绝对路径调用 `bin/amixer`。交互式播放或录音时，把 `D` 设为包的绝对路径，并在当前 shell 中 source `"$D/scripts/alsa-env.sh"`。手动执行 `alsactl init` 时，传入 `-i "$D/share/alsa/init/00main"` 以使用包内的 init 数据。

语音身份默认为 `DUCK_VOICE_SEED=42`。启动前请用每台机器人固定的 u32 整数覆盖它。种子变化会重新生成 bank 并改变声音。bank 路径从 `audio.bank` 读取，包括本地修改过的路径。

## Mixer 配置

`etc/audio-mixer.tsv` 包含控制项名称和值，以字面 Tab 分隔，允许空行和注释。初始化脚本会检查条目格式和重复项，再检查所列的每个 ALSA 控制项是否存在，然后才修改设置。控制项的值由 ALSA 校验。调整增益时请保留完整的 D2 配置；通路和麦克风通道选择取决于 BSP 和板子接线。

无需硬件即可校验：

```sh
sh scripts/audio-init.sh --check etc/audio-mixer.tsv
```

在所有音频应用停止的情况下应用：

```sh
sh scripts/audio-init.sh etc/audio-mixer.tsv
```

脚本最多等待 15 秒让 `/dev/snd/controlC0` 出现，使用原始的 `amixer controls/cset` 而不是 simple mixer，先静音 Line Out，应用配置，仅在成功后取消静音。`Line Playback Switch` 由脚本管理，不得出现在配置中。静音之后若失败，输出保持静音。不会启动任何后台录音。应用的播放必须匹配 card 0；D2 默认是 `plughw:0`。

默认值：SoC 播放增益 0 dB，codec PCM -12 dB，DAC 到 line 0 dB，Line Out 0 dB，录音 PGA +30 dB。mixer 设置成功可能只更新了 regmap 缓存；请在实际 PCM 播放时验证 I2C、时钟和模拟输出。仅凭初始化成功不能判定音频正常。

## 验证

用 `aplay -D plughw:0 <file.wav>` 测试生成的语音 WAV，然后在 robotd 运行时执行 `bin/robotctl --robot-socket /run/robotd.sock quack`。实时合成需要单独验证：它请求单声道 48 kHz S16_LE，缓冲 40 ms，周期 10 ms。

验证 48 kHz 立体声的基本录音，以及 `duck-kws` 使用的 16 kHz 立体声格式。用立体声电平表确认 Mic3R 进入右声道，然后验证唤醒词检测。

```sh
arecord -D hw:0,0 -f S16_LE -r 48000 -c 2 -d 10 -V stereo /tmp/mic-test.wav
arecord -D hw:0,0 -f S16_LE -r 16000 -c 2 -d 10 -V stereo /tmp/mic-kws-test.wav
```

只有右声道承载 Mic3R。D2 配置关闭了抚摸检测。
