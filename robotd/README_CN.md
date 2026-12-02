# robotd

[English](README.md)

`robotd` 运行 50 Hz 控制循环。在 D2 实物上读取 IMU、驱动舵机并运行已安装的运动策略，在仿真中连接 PC 上的 MuJoCo 本体。

在 `/customer/microduck` 下通过 `start-real.sh` 或 `start-sim.sh <PC_IP:PORT>` 启动。两个脚本都加载 `etc/robotd.toml`，并将日志写入 `robotd.log`。使能舵机前先检查守护进程的健康状态。

```sh
/customer/microduck/bin/robotctl --robot-socket /run/robotd.sock health
```

如果健康检查报错，查看 `/customer/microduck/robotd.log` 和当前生效的 `etc/robotd.toml`。[配置模板](../deploy/d2/robotd.toml) · [D2 部署指南](../3rdparty/README_CN.md) · [控制循环设计](../docs/design/robotd-design.md)
