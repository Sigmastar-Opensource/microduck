# sgs-mi

[English](README.md)

`sgs-mi` 是 D2 上 SigmaStar Iford MI 的 Rust 绑定。`ipu` 功能提供模型推理，`media` 功能提供 PAD2 摄像头 JPEG 管线。D2 的 `duck-kws` 和 `sgs-mediad` 在执行 `cargo d2` 时分别启用所需的后端。`src/mi/` 中的 ABI 声明面向 ARMv7 硬浮点目标，更新 SDK 或扩展 API 时需重新检查 ABI。

启动脚本通过 `SGS_MI_LIB_DIR` 指向部署包内的 `lib/mi`。单独运行默认使用 `/customer/microduck/lib/mi`。运行库在首次使用时加载，缺失的库或符号会在启动时报告。D2 BSP 提供内核驱动和 IPU 固件。

```sh
cargo zigbuild --release --target armv7-unknown-linux-gnueabihf.2.33 -p sgs-mi --features ipu,media --example probe
```

将 `probe` 放到 D2 上运行，并将 `SGS_MI_LIB_DIR` 指向包内的运行库。加 `--bind-only` 可单独验证库加载和符号解析。[D2 部署指南](../3rdparty/README_CN.md) · [摄像头管线设计](../docs/design/sgs-mediad.md)
