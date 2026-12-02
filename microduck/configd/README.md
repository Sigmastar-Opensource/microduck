# configd

[简体中文](README_CN.md)

`configd` manages Wi-Fi and robot identity. On D2, `start-real.sh` and `start-sim.sh` select the BSP Wi-Fi backend with `--d2-wifi`. The daemon owns the BSP supplicant and serves Wi-Fi requests from `duck-remote` over `/run/configd.sock`.

Start the deployment script and open `http://192.168.43.1:8081/setup` while connected to the `duck-setup` hotspot. If setup fails, reopen the page after reconnecting to the hotspot and check `/customer/microduck/configd.log` on the board. Preserve `/customer/microduck/etc/configd/` across upgrades to keep the saved Wi-Fi profile. [D2 Wi-Fi setup](../3rdparty/README.md#wi-fi-setup) · [Provisioning design](../docs/design/app-path-design.md#d2-browser-provisioning)
