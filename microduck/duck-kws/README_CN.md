# duck-kws

[English](README.md)

D2 上的本地中文语音控制。说「小鸭」，听到提示音后五秒内说「叫一声」，机器鸭就会播放一声叫声。

## 启动

D2 的两个启动脚本都会启动 `duck-kws`，语音和浏览器控制可以同时使用。

```sh
# 实物
/customer/microduck/start-real.sh

# 连接 PC 上的 MuJoCo 仿真，PORT 填仿真服务实际监听的端口
/customer/microduck/start-sim.sh <PC_IP:PORT>
```

浏览器控制台位于 `http://<D2_IP>:8081/`。语音日志在 `/customer/microduck/duck-kws.log`。日志中出现关键词表示识别到了词，是否执行还取决于当前会话状态。[日志说明](../docs/design/voice-control.md#capture-and-playback)

## 关键词

1. 说「小鸭」，等待短提示音。
2. 提示音后五秒内说一条指令。第一次可用「叫一声」确认扬声器能正常播放。
3. 说下一条普通指令前重新唤醒。也可以连着说「小鸭，叫一声」，如果指令在提示音前被识别，就会直接执行。

识别器匹配关键词，否定句或引用里的关键词也可能触发动作。没识别到指令时不会回应。已有语音会话、动作或音频模式在运行时，可以直接说「停止」或「取消」。已开始的前滚翻等本体技能可能继续执行。[会话与动作说明](../docs/design/voice-control.md#sessions)

`kws.toml` 未设置 `bindings` 时使用以下默认关键词。

| 想让机器鸭做什么 | 说什么 |
|---|---|
| 唤醒 | 小鸭 |
| 叫一声 | 叫一声 |
| 打招呼 | 打招呼、问好 |
| 坐下 | 坐下、坐下来 |
| 站起来 | 站起来、起立 |
| 停止 | 停止、停下来 |
| 取消 | 取消 |
| 向前翻滚 | 前滚翻、翻跟头 |
| 从地面捡东西 | 捡东西、低头捡东西 |
| 点头 | 点头 |
| 摇头 | 摇头 |
| 歪头 | 歪头 |
| 短暂向前移动 | 走一步、走一小步 |
| 开始复读 | 开始复读 |
| 结束复读 | 结束复读 |
| 开始听音乐 | 听音乐 |
| 结束听音乐 | 结束音乐 |
| 在听音乐模式中询问感受 | 感觉怎么样、喜欢这首歌吗 |

复读模式会复述短句。听音乐模式会监听环境中的音乐，并在听到对应问题时用叫声回应。两个模式都会持续到收到结束指令。也可以说「停止」或「取消」退出。[音频模式说明](../docs/design/voice-control.md#capture-and-playback)

## 检查与排查

```sh
/customer/microduck/bin/duck-kws --check
/customer/microduck/bin/duck-kws --observe
/customer/microduck/bin/duck-kws --wav sample.wav
```

- `--check` 检查配置和关键词覆盖，无需打开 IPU、麦克风、机器人套接字或播放器。
- `--observe` 从麦克风采集，只报告识别出的指令和拟执行的动作。单独运行前先停止启动脚本拉起的 `duck-kws`，避免两个实例同时打开麦克风。无参数运行会通过 `/run/robotd.sock` 执行指令。
- `--wav` 在观察模式下回放 16 kHz 有符号 16 位 PCM WAV，默认读声道 `0`，可用 `--channel` 指定其他声道。D2 麦克风实时采集使用 16 kHz S16_LE 双声道的右声道 `1`（Mic3R）。

JSON 会话事件写到标准输出，关键词诊断写到标准错误。可用 `--seconds` 限制实时采集时长。`SIGINT` 和 `SIGTERM` 会结束采集并取消本地任务。

## 修改关键词

配置文件是 `/customer/microduck/etc/kws.toml`。模型、词表和 pinyin 关键词文件位于 `/customer/microduck/policies/kws/`。自定义 `bindings` 会整组替换默认映射，请保留仍要使用的控制词。新增关键词时，也要按模型词表在 `keywords.txt` 中添加对应的拼音 token。自定义技能使用 `action = "skill"`，并用 `skill` 指定已安装的 `robotd` 技能名。修改关键词无需重新编译 IPU 模型，重启前可用 `--check` 验证。[配置模板](../deploy/d2/kws.toml)

## 构建与验证

```sh
cargo test -p duck-kws --all-targets
cargo clippy -p duck-kws --all-targets --no-deps -- -D warnings
cargo run -p duck-kws -- --config deploy/d2/kws.toml --model-dir duck-kws/models --check
```

用 `cargo d2` 构建板端程序。识别准确率、动作幅度与播放期间的识别效果需在 D2 实机上验证。[MI 运行库说明](../sgs-mi/README_CN.md) · [语音机制设计](../docs/design/voice-control.md)
