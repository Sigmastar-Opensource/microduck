# duck-remote

[简体中文](README_CN.md)

Browser control for a robot on the same LAN. The Rust binary embeds its HTML, CSS and JavaScript;
no frontend build, Node.js installation, video daemon or external web service is needed on the board.

```sh
cargo build --release -p duck-remote
./target/release/duck-remote --listen 0.0.0.0:8081 --socket /run/robotd.sock
```

Open `http://<robot-IP>:8081/`; the page claims an available control lease automatically. Only one
browser can connect at a time. Press **舵机使能** to send `robot.init`, then press **启用策略** to
send `robot.enable`. These are separate controls; the gamepad Start button only enables or toggles
policy control. Pressing the policy button again toggles it off. The process needs permission
to connect to robotd's socket (normally root or the `robot` group). The default listener has **no
authentication**, as intended for this LAN deployment. Hardware and MuJoCo use this same binary;
robotd selects the body backend.

The [LAN transport design](../docs/design/duck-remote.md) owns the wire contract, ownership,
timeouts and limitations. Run `cargo test -p duck-remote` for fake-socket and WebSocket tests.
With Node.js available on the development host, `node --test duck-remote/tests/voice.test.cjs`
checks the virtual gamepad's mappings and controls without a browser or robot.

The driving page uses the same HUD on desktop and touch devices. Use the left stick or `WASD`
to move and the right stick or arrow keys to turn. `Space` or **■ 停止移动** stops motion while
keeping torque on. The HUD shows voltage, control frequency, peak servo temperature and valid
joint count. **数据** opens joint feedback and pauses driving input while keeping the policy,
lease and camera active. **设备** pauses driving input and opens settings, runtime details and servo
calibration. Support the body before using **短按卸力 · 长按 2 秒关机** to release torque or power off.
The right stick sits in the bottom-right corner. On a desktop the five skill bindings ring its
upper-left. On a phone they form one row along the bottom edge, just right of the stop button.
LT and RT sit beside the right stick, and the utility buttons are in the top-right corner.

The camera pane shows the robot's own MJPEG stream by default — `sgs-mediad`, reached at
`http://<robot>:<video-port>/`, where the host is the one that served the page and the port is
`--video-port` (default 8080). The browser connects to that URL directly; the bridge does not proxy
video, so a client that can reach 8081 but not the camera's port sees the control surface and no
picture. Pass `video=<url>` (URL-encoded) to point the pane at another HTTP MJPEG source, or
`video=off` to keep the camera off. To review the interface without connecting to robotd, open
`/?preview=1`, which leaves the camera off. The frame fills the landscape viewport and fits inside
the portrait viewport. The camera button pauses or retries the stream. The browser releases the
stream when the tab is hidden or the window loses focus.

D2 lifecycle management is enabled by default. The package directory is derived from the
executable location (`<package>/bin/duck-remote`), with no extra launch parameter. The bridge verifies
the local robotd socket peer and process identity, requires the control lease and torque-off
readback, and restarts only that robotd process. Because the browser interface has no
authentication, use it only on a secured, trusted LAN.

The D2 package startup scripts pass `--setup-socket /run/configd.sock` to enable the browser
Wi-Fi setup page. Follow the [D2 Wi-Fi setup instructions](../3rdparty/README.md#wi-fi-setup).

For D2, build with `cargo-zigbuild` (needs `zig`), pinning glibc to the board's 2.33:

```sh
cargo zigbuild --release --target armv7-unknown-linux-gnueabihf.2.33 -p duck-remote
```

Install `target/armv7-unknown-linux-gnueabihf/release/duck-remote` as
`/customer/microduck/bin/duck-remote`; start it after or alongside robotd. It retries the state
connection when robotd is absent or restarts. It does not require ORT, libudev, audio or video libraries.
