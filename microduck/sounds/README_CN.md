# sounds

[English](README.md)

`sounds` 生成机器鸭的声音库。启用音频后，D2 启动脚本会先按当前 `etc/robotd.toml` 中的声音库路径运行 `sounds ensure-bank`，再启动 `robotd`。启动前可用 `DUCK_VOICE_SEED` 为机器鸭选择一套固定的声音，D2 启动脚本默认使用 `42`。

`robotd` 运行后，在部署目录下测试播放。

```sh
bin/robotctl --robot-socket /run/robotd.sock quack
```

运行 `bin/sounds ensure-bank --help` 查看声音库生成参数。混音设置和播放排查见 [D2 音频部署指南](../3rdparty/README_CN.md)。
