<h1 align="center">Microduck · CoMake D2</h1>

<p align="center">
  <em>一台 15 关节的双足机器人，靠强化学习策略行走，跑在 CoMake D2（SigmaStar iford）上。</em>
</p>

<p align="center">
  <a href="README.md">English</a> ·
  <a href="3rdparty/README_CN.md">D2 部署</a> ·
  <a href="docs/design/architecture.md">工作原理</a> ·
  <a href="CONTRIBUTING.md">参与开发</a> ·
  <a href="https://github.com/fanhao375/microduck-replica">硬件复刻</a>
</p>

---

## 1. 仓库介绍

**这个仓库是鸭子的"脑子"，已适配到 D2。** 50 Hz 控制循环（`robotd`）用神经网络策略驱动 15 个
Feetech 舵机，上面挂着浏览器控制台、本地唤醒词和每台机器专属的叫声。所有东西打成一个 ARMv7
包，解到 `/customer/microduck` 就能跑。

本仓库基于 Pollen Robotics 的官方 Microduck 项目完成 CoMake D2 平台适配（[官方仓库](https://github.com/pollen-robotics/microduck)）。
飞特（Feetech）HD1910 舵机适配参考了社区复刻项目（[Microduck-kissqy](https://github.com/kissqy/Microduck-kissqy)）。

> **硬件前置条件：** 从零开始构建物理机器人（3D 打印、机械组装、舵机安装与标定）请参考[硬件组装指南](https://github.com/fanhao375/microduck-replica)。

> **CoMake D2 板卡资料**
>
> V2.0 硬件手册包含主板与扩展板布局、供电、调试串口和摄像头接口说明。
>
> [V2.0 硬件手册](https://doc.comake.online/d2_sigdoc_zh/customer/IPC/EnvironmentSetup/Comake_Pi_D2_V2_zh.html)
>
> **硬件照片**
>
> <table align="center">
>   <tr>
>     <td align="center">
>       <img src="docs/images/hardware/comake-d2-board.jpg" width="380" alt="CoMake D2 板卡">
>     </td>
>     <td align="center">
>       <img src="docs/images/hardware/comake-d2-on-microduck.jpg" width="380" alt="CoMake D2 安装在 Microduck 上">
>     </td>
>   </tr>
>   <tr>
>     <td colspan="2" align="center">
>       <img src="docs/images/hardware/comake-d2-vs-radxa-zero3w.jpg" width="500" alt="CoMake D2 与 Radxa Zero 3W 对比">
>     </td>
>   </tr>
>   <tr>
>     <td colspan="2" align="center">
>       <sub>CoMake D2 板卡（左上）、安装在 Microduck 机器人上的效果（右上）、与 Radxa Zero 3W 的尺寸对比（下）。<br>
>       <b>CoMake D2 与 Radxa Zero 3W 引脚兼容</b>，共享相同的 40 针 GPIO 排针布局。</sub>
>     </td>
>   </tr>
> </table>

运动策略源自上游项目，在
**[microduck_rl](https://github.com/Sigmastar-Opensource/microduck_rl)** 里用 MuJoCo 和 PPO 训练，导出
ONNX；D2 包通过 `wget` 从网络下载模型，地址为 [`Cargo.toml`](Cargo.toml) 中 `[workspace.metadata.d2]` 的 `policy_base_url`（`https://oss-download.comake.online/comakeweb/sgs-model-zoo/microduck_rl`）。

> **注意：** 8081 端口的控制台没有登录，同一网络里的任何人都能操控机器人，只在可信的网络里使用。
> 第一次上电时，先托住鸭子让它离地，等 `robotctl health` 正常后再放下。


### 能做什么

包里包含以下策略槽：

| 槽位 | 行为 |
|---|---|
| `walk` | 走，由控制台驱动 |
| `sitstand` | 坐下、起身；摔倒后也靠它自己站起来 |
| `ground_pick` | 低头到地面，衔起东西 |
| `kick_left`、`kick_right` | 踢球 |
| `roulade` | 按指令向前滚 |

### D2 使用的程序

| 程序 | 作用 |
|---|---|
| [`robotd`](robotd/README_CN.md) | 以 50 Hz 读取 IMU、驱动 Feetech 舵机，并负责策略推理、安全保护和音频。 |
| [`duck-remote`](duck-remote/README_CN.md) | 在 8081 端口提供局域网浏览器控制台，将操作指令转发给 `robotd`。 |
| [`configd`](configd/README_CN.md) | 通过 BSP 无线网络组件管理 D2 的 Wi-Fi，由 `duck-remote` 提供浏览器配网页面。 |
| [`duck-kws`](duck-kws/README_CN.md) | 识别唤醒词和语音指令，将指令发给 `robotd`。 |
| [`sgs-mediad`](sgs-mediad/README_CN.md) | 由 `start-real.sh` 启动，在 8080 端口提供 PAD2 摄像头的 MJPEG 预览。 |
| [`sounds`](sounds/README_CN.md) | 启用音频时，在启动阶段生成机器人的声音库。 |
| [`robotctl`](robotctl/README_CN.md) | 用于检查健康状态、查询策略、使能舵机和播放叫声等操作。在 D2 上需传入 `--robot-socket /run/robotd.sock`。 |
| [`aplay`、`arecord`、`amixer`、`alsactl`](3rdparty/README_CN.md) | 随包提供的 ALSA 工具，用于播放、录音、混音设置和编解码器初始化。 |

`duck-remote`、`duck-kws` 和 `robotctl` 通过 `/run/robotd.sock` 向 `robotd` 发起 JSON-RPC 请求。
D2 配置模板见 [`deploy/d2/robotd.toml`](deploy/d2/robotd.toml)。舵机和 IMU 的标定文件安装在
`etc/hd1910-calibration.toml`。

## 2. 快速上手

### 2.1 SDK image 编译

如果不需要自行编译 SDK 镜像，可以直接使用提供的 image，跳过本节下面的编译步骤。

D2 镜像由 SigmaStar SDK 编译，microduck 包在镜像之上单独部署。宿主机要求见厂商的
[编译环境搭建](https://doc.comake.online/d2_sigdoc_zh/customer/IPC/EnvironmentSetup/Environmentsetup_D2_zh.html)
文档。宿主机需要 Ubuntu 18.04 或更新版本，以及 SDK 的编译依赖（`bc`、`bison`、`flex`、`cmake`、
`libncurses5-dev`、`squashfs-tools`、`mtd-utils` 等），并把默认 shell 设为 bash。

交叉工具链解压到仓库内的 `.toolchain/` 目录：

```sh
mkdir -p .toolchain
tar -xvf gcc-11.1.0-20210608-sigmastar-glibc-x86_64_arm-linux-gnueabihf.tar.xz -C .toolchain
```

在当前 shell（或仓库内的环境脚本）中配置编译所需的环境变量：

```sh
export PATH="$PWD/.toolchain/gcc-11.1.0-20210608-sigmastar-glibc-x86_64_arm-linux-gnueabihf/bin:$PATH"
export CROSS_COMPILE=arm-linux-gnueabihf-
export ARCH=arm
```

选中 D2 的 defconfig 并编译镜像：

```sh
cd SourceCode/project
make ipc_iford.emmc.glibc-11.1.0-ext4fs.ssc029d.256.bga8_lpddr4x_d2_microduck_defconfig
make clean; make image -j16          # 首次整编，含 boot 与 kernel
make image-usb-factory -j16          # 生成空片烧录镜像
```

产物在 `project/image/output/images/Usb_Ufu_Upgrade/`，烧录工具也在该目录。切换 defconfig 后必须先
`make clean`；之后只改 kernel 或 boot 时，可单独 `make linux-kernel`、`make boot` 增量编译。

镜像首次启动后，在板端执行脚本建立 USB 调试网络（RNDIS 虚拟网卡，板端地址 `192.168.7.2`）：

```sh
sh /customer/sample_code/bin/resource/setup_rndis.sh
```

PC 侧出现同一网段的网卡后即可挂载文件：

```sh
mount -t nfs -o nolock -o tcp 192.168.7.20:/d/nfs /mnt
```

> 这是开发调试用的 USB 网络。让鸭子接入路由器 Wi-Fi 的步骤见 §2.5。

镜像本身不含 microduck 包；包的编译、打包与上板见 §2.2–§2.4。

### 2.2 编译

编译 microduck 包前，先准备构建前置条件：

- Rust 1.99 或更新版本（见 [`Cargo.toml`](Cargo.toml) 的 `rust-version`）。用 rustup 添加 ARMv7 目标的
  标准库——这只装 Rust 侧的 `std`，不含 C 编译器或 linker：

  ```sh
  rustup target add armv7-unknown-linux-gnueabihf
  ```

- `zig` 与 `cargo-zigbuild`。

  ```sh
  pip install ziglang          # 也可在 conda 环境里安装
  cargo install cargo-zigbuild
  ```
- `wget`，用来从网络下载策略（`policy_base_url`）。

`cargo d2` 是 [`.cargo/config.toml`](.cargo/config.toml) 里的别名，只编译发布包要的那些 crate。
直接 `cargo build --target armv7-unknown-linux-gnueabihf` 只会编译 workspace 的 default-members，
那不是这个镜像。

```sh
cargo d2        # armv7-unknown-linux-gnueabihf 的 release 构建
```

### 2.3 打包

```sh
cargo run -p xtask -- d2
# → microduck.tar.gz 与 microduck.tar.gz.sha256
```

策略用 `wget` 从网络下载（`policy_base_url`），入包前要用它自带的元数据校验。`--policy-dir <dir>` 改为从本地检出
取同一套，`--policy-base-url <url>` 指向镜像。默认的暂存目录是 `dist-armv7/`，`microduck.tar.gz` 和 `microduck.tar.gz.sha256` 生成在当前仓库目录下。

### 2.4 板端配置

1. 把 `microduck.tar.gz` 拷到 D2 上解包。压缩包只有一个顶层 `microduck/` 目录：

   ```sh
   tar -xzf microduck.tar.gz -C /customer      # 生成 /customer/microduck
   cd /customer/microduck
   ```

2. 确认 `etc/hd1910-calibration.toml` 中的舵机与 IMU 标定适用于当前机器人。包内 `etc/robotd.toml` 的
   `[bus].feetech_calibration` 默认指向该文件。
3. 在板端启动机器人。

   ```sh
   ./start-real.sh
   ```

   包内配置和日志见 [D2 部署指南](3rdparty/README_CN.md)。

### 2.5 首次使用

启动后，先让鸭子接入 Wi-Fi，再从同一局域网打开控制台和摄像头预览。

1. 用手机连接 `duck-sigmastar` 热点，密码为 `12345678`。
2. 打开 `http://192.168.43.1:8081/setup`，填写并提交路由器的 WPA2 Wi-Fi 名称和密码。
3. 配网成功后，把手机切换到同一个 Wi-Fi，打开 `http://duck-sigmastar.local:8081/`。配网失败时，重新连接 `duck-sigmastar`，打开同一页面查看结果。详见 [D2 Wi-Fi 配网](3rdparty/README_CN.md#wi-fi-配网)。

- **浏览器控制台**可在可信局域网通过 `http://duck-sigmastar.local:8081/` 打开。实物上电后，先托住机身，再依次点「舵机使能」和「启用策略」。左摇杆控制平移，右摇杆控制转向。按 `Space` 或点「■ 停止移动」可停止移动并保持力矩。[控制台使用说明](duck-remote/README_CN.md)
- **语音控制**用「小鸭」唤醒。听到提示音后五秒内说「叫一声」，机器鸭会用叫声回应。[语音使用指南与关键词列表](duck-kws/README_CN.md#关键词)
- **摄像头预览**随 `start-real.sh` 启动。打开 `http://duck-sigmastar.local:8080/` 查看实时画面。[摄像头服务说明](sgs-mediad/README_CN.md)

## 文档索引

| 任务 | 文档 |
|---|---|
| 部署到 D2 | [包结构、启动与音频配置](3rdparty/README_CN.md) |
| 操作机器人 | [`robotctl` 命令速查](docs/robot/cheatsheet.md) · [局域网控制台](duck-remote/README_CN.md) |
| 对接机器人 | [常见问题](docs/faq.md) · [策略清单格式](docs/policy-manifest.md) |
| 了解 D2 服务 | [系统架构](docs/design/architecture.md) · [控制循环](docs/design/robotd-design.md) · [局域网控制](docs/design/duck-remote.md) · [语音控制](docs/design/voice-control.md) · [摄像头预览](docs/design/sgs-mediad.md) |
| 参与开发 | [构建、测试与发布](CONTRIBUTING.md) |

机器人操作指南、设计文档、项目记录和待讨论事项见[完整文档索引](docs/README.md)。
