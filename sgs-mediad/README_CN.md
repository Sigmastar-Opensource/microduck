# sgs-mediad

[English](README.md)

`sgs-mediad` 提供 D2 摄像头的局域网 MJPEG 预览。运行 `start-real.sh` 后，在浏览器打开 `http://<D2_IP>:8080/`。D2 接在 PAD2 的 GC2053 传感器通过 VIF、ISP、SCL 和 JPEG 编码输出 1920×1080、30 fps 的画面。仿真脚本不启动摄像头服务。

如需单独运行，先停止已有的 `sgs-mediad` 实例。可用 `--iqbin` 指定 ISP 调校文件，用 `--port` 指定监听端口。启动脚本已选择部署包内的调校文件，并把日志写入 `/customer/microduck/sgs-mediad.log`。

```sh
/customer/microduck/bin/sgs-mediad --iqbin /customer/microduck/etc/iqfile/gc2053_2M30fps.bin --port 8080
```

用 `cargo d2` 构建板端程序。`cargo test -p sgs-mediad --all-targets` 在开发机上验证 HTTP 服务等逻辑。[摄像头管线设计](../docs/design/sgs-mediad.md) · [D2 部署指南](../3rdparty/README_CN.md)
