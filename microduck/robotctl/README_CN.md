# robotctl

[English](README.md)

`robotctl` 是 Microduck 的命令行客户端。在 D2 上，发给 `robotd` 的命令需显式指定 `/run/robotd.sock`。

```sh
cd /customer/microduck
bin/robotctl --robot-socket /run/robotd.sock health
bin/robotctl --robot-socket /run/robotd.sock quack
```

`health` 检查守护进程的健康状态。音频已启用且声音库可用时，`quack` 会播放叫声。使用 `bin/robotctl --help` 查看命令列表，在子命令后加 `--help` 查看其参数。[命令速查](../docs/robot/cheatsheet.md) · [D2 部署指南](../3rdparty/README_CN.md)
