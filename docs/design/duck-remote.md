# LAN browser control: duck-remote

`duck-remote` serves an embedded browser console and bridges WebSocket messages to robotd's Unix
socket. It defaults to `0.0.0.0:8081` and `/run/robotd.sock`, configurable with `--listen` and
`--socket`. The control console has no authentication and belongs on a trusted LAN. The same
executable works with hardware, fake I/O and MuJoCo because the body choice belongs to robotd.
Build and install commands are in [the package README](../../duck-remote/README.md).

On D2, `--setup-socket /run/configd.sock` adds the offline Wi-Fi setup page at `/setup`. It is
available through the hotspot address to clients with a hotspot-subnet address. The listener
checks the literal HTTP host and requires a same-origin JSON POST for provisioning. Through this
entry point, only `net.status`, `net.scan` and `net.provision` reach configd. The setup address
serves no control routes. See the [D2 provisioning design](app-path-design.md#d2-browser-provisioning)
for the board-side state and connection deadline.

## Browser protocol

`GET /` serves the console; `/style.css` and `/app.js` are also embedded. `/ws` upgrades to a
WebSocket carrying JSON objects. Only one browser session is admitted at a time. A second connection
receives `{ "type": "busy" }` and closes; the page retries. The slot is released after the first
session has stopped its motion and cleaned up. Server WebSocket ping/pong detects an otherwise idle
half-open connection within approximately 15–20 seconds. The existing 700 ms control lease stops
motion sooner if browser heartbeats cease.

The bridge sends `{ "type": "welcome", "client": 1, "owner": null }` on connection. IDs are
process-local browser identifiers, not user identities.

Send `{ "type": "claim", "id": 1 }` to request the driver seat, `release` to leave it, and
`heartbeat` at least every 700 ms while driving. Driver changes broadcast
`{ "type": "owner", "owner": 1 }` (or null). The page claims the idle lease automatically and
can release or reclaim it using the control button.

Ordinary messages use the shared NDJSON JSON-RPC contract, without the NDJSON newline:

```json
{"jsonrpc":"2.0","id":2,"method":"robot.enable","params":{"on":true}}
```

The bridge validates `Request::as_call()` and accepts only calls whose protocol destination is
`Service::Robot, Lane::Prompt`. Thus skill and gamepad binding configuration also work, but
updater/configuration services and streaming methods cannot be reached through this route.
Robot state arrives automatically via `robot.state` notifications at 10 Hz. The virtual gamepad
uses a subset of these methods; the bridge still accepts the full prompt contract.

Read-only queries (`robot.health`, `robot.safeToRestart`, `robot.modelApi`, the session query,
policies, model, mode, skills and pad bindings) work without ownership. `robot.stop` is available
without ownership. Every other call requires a live driver lease. Response IDs match browser IDs;
transport failures use an `error` string, while robotd errors keep their JSON-RPC error object.
Clients must handle both and inspect `result.accepted`/`result.reason` for semantic refusals.

## Connections and stop behavior

One persistent Unix connection carries continuous move/head/pose/mouth notifications, `wheee`
hold/release notifications and stop. The browser's initial `wheee` press uses a discrete request
so a missing voice is reported before keepalive starts.
Each discrete request uses a separate handshaken connection, so a policy load cannot block the
watchdog's stop. Requests have a 15-second response timeout. Connect, handshake and writes are
individually bounded at 300 ms; motion writes are serialized with lease ownership checks.
The state subscription uses another connection and reconnects every second on failure. Shared
state events have a bounded 64-message broadcast buffer; slow browser sends time out at 300 ms.
WebSocket input is capped at 64 KiB per message and 200 messages per second per connection.

The browser sends active continuous controls at 50 Hz and driver heartbeats at 5 Hz. Releasing a joystick zeros its axes. Space and the
stop button zero movement without relaxing torque; blur, hidden-page and page-exit handlers also
release the driver seat. Start first requests `robot.init`, then asks robotd to toggle the policy;
the per-page initialization state resets on a disconnect or reported limp state.

A 50 ms watchdog checks driver heartbeats. Disconnect, release or expiry sends `robot.stop`,
exits body-pose mode, releases held `wheee` and drops the motion connection before another browser
can claim. If robotd cannot be reached, its own movement deadman remains the final fallback.
Head and mouth control retain robotd's own intent-expiry semantics. A long discrete request can
prevent that browser's incoming heartbeats being read; the lease then expires and must be claimed
again. This favors stopping during a stalled operation.

The lease arbitrates the browser session only. `padd`, robotctl and other Unix clients retain their existing
access and may overwrite intents. Operators must coordinate those clients. This bridge does not
change the control loop or its safety authority. Board power-off, audio and depth support depend
on the running robotd configuration; errors are displayed rather than simulated as success.

## Console state

The console is a virtual gamepad. Drive, head and body-pose modes use the same stick mapping and
nominal limits as `padd`; walk and roller have different velocity curves. Five action buttons read
`pad.bindings`, and holding X resends its configured skill. A roulade requires confirmation the
first time in a browser session. Touch triggers open the mouth fully and play chirp or hold wheee.
Select releases torque on a short release, or requests shutdown after a two-second hold; cancelling
the pointer does neither. Start's initialization state is local to the page, while robotd decides
whether each request is accepted. The `policy` field is the policy that drove the last tick, not a
complete report of the enable latch.

The bridge admits one browser session, while the driver lease remains a separate, short-lived
control deadman. The page attempts to claim an idle lease on connection and offers a button to
claim or release it. The admission rule does not arbitrate other local robotd clients.

The servo data panel is a full-screen sheet under the HUD. Opening it pauses driving: the page
sends `robot.stop`, zeroes the sticks and ignores keyboard, touch and gamepad input until the
sheet closes, while driver heartbeats and the `robot.state` subscription keep running, so the
lease and the joint feedback stay live. `robot.stop` zeroes motion without touching the
`robot.enable` latch, so a policy that was already running stops for the moment but stays
enabled; the sheet says so with a `策略运行中` badge. The camera stream is not interrupted. The
joint table carries the fields `robot.state` actually reports — feedback state, measured and
target angle, error, velocity and current. Per-joint temperature and voltage are not on the
wire; the hottest servo and the pack voltage appear in the HUD from `robot.health`.

The camera pane defaults to the robot's own `sgs-mediad` MJPEG stream, at
`http://<location.hostname>:<video-port>/` where `--video-port` defaults to 8080. `?video=<url>`
points it at another HTTP MJPEG source and `?video=off` disables it; `/?preview=1` leaves it off.
The browser connects to that URL directly — the bridge does not proxy video, so a client that can
reach 8081 but not the camera's port sees the control surface and no picture. The stream is a
diagnostic view and not the robot's video path; [`sgs-mediad.md`](sgs-mediad.md) owns it.
