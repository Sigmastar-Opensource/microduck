# configd

[English](README.md)

`configd` 管理 Wi-Fi 和机器人标识。D2 的 `start-real.sh` 和 `start-sim.sh` 用 `--d2-wifi` 选择 BSP 无线网络后端。它负责启动和管理 BSP supplicant，并通过 `/run/configd.sock` 处理 `duck-remote` 的配网请求。

运行启动脚本后，连接 `duck-setup` 热点并打开 `http://192.168.43.1:8081/setup`。如果配网失败，重新连上热点并打开同一页面查看结果，也可在板上查看 `/customer/microduck/configd.log`。升级时保留 `/customer/microduck/etc/configd/`，以保留已保存的 Wi-Fi 配置。[D2 配网步骤](../3rdparty/README_CN.md#wi-fi-配网) · [配网设计](../docs/design/app-path-design.md#d2-browser-provisioning)
