# duck-remote

[English](README.md)

`duck-remote` 提供局域网浏览器控制台，并将操作发给 `/run/robotd.sock`。D2 的 `start-real.sh` 和 `start-sim.sh` 都会启动它。待服务启动后，在可信局域网打开 `http://<D2_IP>:8081/`。控制台无需登录，同一时间只有一个浏览器能取得控制权。

- 实物操作时，先点 **舵机使能**，再点 **启用策略**。再次点策略按钮可关闭策略。手柄的 Start 按钮只控制策略开关。使用摇杆前，先确认机器鸭周围有足够空间。
- 左摇杆或 `WASD` 控制平移，右摇杆或方向键控制转向。按 `Space` 或点「■ 停止移动」可停止移动并保持力矩。顶栏显示电压、控制频率、舵机最高温和有效关节数。
- **数据**显示关节反馈，打开时暂停操控输入，策略、控制权和摄像头继续工作。**设备**会暂停操控输入并打开设置、运行状态和舵机标定。使用「短按卸力 · 长按 2 秒关机」前先托住机身。
- 摄像头默认连接板端 `8080` 端口的 MJPEG。`?video=off` 关闭视频，`?video=<url>` 指向其他 MJPEG 源，`?preview=1` 可在不连接 `robotd` 的情况下查看界面。

D2 启动脚本通过 `--setup-socket /run/configd.sock` 启用浏览器配网，服务日志在 `/customer/microduck/remote.log`。[D2 配网步骤](../3rdparty/README_CN.md#wi-fi-配网) · [局域网传输设计](../docs/design/duck-remote.md)

## 构建与测试

```sh
cargo d2
cargo test -p duck-remote
node --test duck-remote/tests/voice.test.cjs
```

板端单独运行时可用 `--listen` 和 `--socket` 指定监听地址和 `robotd` 套接字。部署优先使用包内的启动脚本。[D2 部署指南](../3rdparty/README_CN.md)
