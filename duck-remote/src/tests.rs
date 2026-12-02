use super::*;
use tokio::net::UnixListener;

// Test messages omit only the boilerplate wire version.
async fn handle(app: &App, id: u64, text: &str) -> Value {
    let mut value: Value = serde_json::from_str(text).unwrap();
    value["jsonrpc"] = json!("2.0");
    super::handle(app, id, &value.to_string()).await
}

async fn fake() -> (
    App,
    tokio::sync::mpsc::UnboundedReceiver<Value>,
    tokio::task::JoinHandle<()>,
) {
    fake_with_sound_result(json!({"accepted":true})).await
}

async fn fake_with_sound_result(
    sound_result: Value,
) -> (
    App,
    tokio::sync::mpsc::UnboundedReceiver<Value>,
    tokio::task::JoinHandle<()>,
) {
    let path = std::env::temp_dir().join(format!(
        "duck-remote-{}-{}.sock",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let listener = UnixListener::bind(&path).unwrap();
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let task = tokio::spawn(async move {
        loop {
            let (socket, _) = listener.accept().await.unwrap();
            let tx = tx.clone();
            let sound_result = sound_result.clone();
            tokio::spawn(async move {
                let mut socket = BufReader::new(socket);
                while let Ok(v) = line(&mut socket).await {
                    tx.send(v.clone()).unwrap();
                    if v["id"].is_number() {
                        let result = if v["method"] == "robot.sound" {
                            sound_result.clone()
                        } else {
                            json!({"accepted":true})
                        };
                        let mut bytes = json!({"jsonrpc":"2.0","id":v["id"],"result":result})
                            .to_string()
                            .into_bytes();
                        bytes.push(b'\n');
                        socket.get_mut().write_all(&bytes).await.unwrap();
                        if v["method"] == "robot.subscribe" {
                            socket.get_mut().write_all(b"{\"jsonrpc\":\"2.0\",\"method\":\"robot.state\",\"params\":{\"policy\":\"held\"}}\n").await.unwrap();
                        }
                    }
                }
            });
        }
    });
    (
        App {
            path,
            driver: Arc::new(Mutex::new(None)),
            motion: Arc::new(Mutex::new(None)),
            events: broadcast::channel(64).0,
            next: Arc::new(AtomicU64::new(1)),
            occupied: Arc::new(AtomicBool::new(false)),
            epoch: tokio::sync::watch::channel(0).0,
            busy: Arc::new(AtomicBool::new(false)),
            maintenance_busy: Arc::new(AtomicBool::new(false)),
            management: PathBuf::from("/test/microduck"),
        },
        rx,
        task,
    )
}
static NEXT: AtomicU64 = AtomicU64::new(0);

#[tokio::test]
async fn wheee_notifications_share_motion_connection_but_requests_return_refusals() {
    let (app, mut seen, task) =
        fake_with_sound_result(json!({"accepted":false,"reason":"audio disabled"})).await;
    *app.driver.lock().await = Some((1, Instant::now()));
    let reply = handle(
        &app,
        1,
        r#"{"id":1,"method":"robot.sound","params":{"tag":"wheee","hold":true}}"#,
    )
    .await;
    assert_eq!(reply["result"]["accepted"], false);
    assert_eq!(reply["result"]["reason"], "audio disabled");
    assert_eq!(seen.recv().await.unwrap()["method"], "hello");
    assert_eq!(seen.recv().await.unwrap()["id"], 1);

    handle(&app, 1, r#"{"method":"robot.move","params":{"vx":0}}"#).await;
    assert_eq!(seen.recv().await.unwrap()["method"], "hello");
    assert_eq!(seen.recv().await.unwrap()["method"], "robot.move");
    // Every hold and release must reuse that connection, without another hello or RPC ID.
    for hold in [true, true, false] {
        let reply = handle(
            &app,
            1,
            &json!({"method":"robot.sound","params":{"tag":"wheee","hold":hold}}).to_string(),
        )
        .await;
        assert_eq!(reply["result"]["sent"], true);
        let forwarded = seen.recv().await.unwrap();
        assert_eq!(forwarded["method"], "robot.sound");
        assert_eq!(forwarded["params"]["hold"], hold);
        assert!(forwarded.get("id").is_none());
    }
    assert!(
        handle(
            &app,
            2,
            r#"{"method":"robot.sound","params":{"tag":"wheee","hold":true}}"#
        )
        .await["error"]
            .is_string()
    );
    task.abort();
    let _ = std::fs::remove_file(app.path);
}

#[tokio::test]
async fn subscription_ack_does_not_leak_into_browser_request_ids() {
    let (app, _seen, fake_task) = fake().await;
    let mut events = app.events.subscribe();
    let subscriber = tokio::spawn(subscription(app.clone()));
    let event = timeout(Duration::from_secs(1), events.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(event["method"], "robot.state");
    assert!(event.get("id").is_none());
    subscriber.abort();
    fake_task.abort();
    let _ = std::fs::remove_file(app.path);
}

#[tokio::test]
async fn lease_expiry_stops_but_fresh_heartbeat_is_preserved() {
    let (app, mut seen, task) = fake().await;
    *app.driver.lock().await = Some((1, Instant::now()));
    release_if(&app, 1, true).await;
    assert!(app.driver.lock().await.is_some());
    *app.driver.lock().await = Some((1, Instant::now() - LEASE));
    release_if(&app, 1, true).await;
    assert!(app.driver.lock().await.is_none());
    assert_eq!(seen.recv().await.unwrap()["method"], "hello");
    assert_eq!(seen.recv().await.unwrap()["method"], "robot.stop");
    task.abort();
    let _ = std::fs::remove_file(app.path);
}
#[tokio::test]
async fn owner_notifications_release_and_observer_permissions() {
    let (app, mut seen, task) = fake().await;
    assert!(
        handle(
            &app,
            1,
            r#"{"id":1,"method":"robot.move","params":{"vx":0.1}}"#
        )
        .await["error"]
            .is_string()
    );
    assert_eq!(
        handle(&app, 1, r#"{"type":"claim","id":2}"#).await["result"]["claimed"],
        true
    );
    assert!(handle(&app, 2, r#"{"type":"claim","id":3}"#).await["error"].is_string());
    assert_eq!(
        handle(
            &app,
            1,
            r#"{"id":4,"method":"robot.move","params":{"vx":0.1}}"#
        )
        .await["result"]["sent"],
        true
    );
    assert_eq!(seen.recv().await.unwrap()["method"], "hello");
    let move_req = seen.recv().await.unwrap();
    assert_eq!(move_req["method"], "robot.move");
    assert!(move_req.get("id").is_none());
    assert_eq!(move_req["params"]["vx"], 0.1);
    release(&app, 1).await;
    assert!(app.driver.lock().await.is_none());
    assert_eq!(seen.recv().await.unwrap()["method"], "robot.stop");
    let pose = seen.recv().await.unwrap();
    assert_eq!(pose["method"], "robot.pose");
    assert_eq!(pose["params"]["active"], false);
    assert_eq!(seen.recv().await.unwrap()["method"], "robot.sound");
    assert_eq!(
        handle(&app, 2, r#"{"id":5,"method":"robot.health"}"#).await["result"]["accepted"],
        true
    );
    assert!(handle(&app, 2, r#"{"id":6,"method":"system.reboot"}"#).await["error"].is_string());
    task.abort();
    let _ = std::fs::remove_file(app.path);
}
#[test]
fn bus_commands_reject_unknown_or_unsafe_parameters() {
    use extensions::BusCommand;
    assert!(
        BusCommand::parse(json!({"action":"move","id":22,"position":2048,"duration_ms":2000}))
            .is_ok()
    );
    for params in [
        json!({"action":"move","id":99,"position":2048,"duration_ms":2000}),
        json!({"action":"move","id":22,"position":4096,"duration_ms":2000}),
        json!({"action":"move","id":22,"position":2048,"duration_ms":100}),
        json!({"action":"capture","id":22,"angle_deg":0,"direction":0,"min_deg":-20,"max_deg":20}),
        json!({"action":"verify-imu","confirmed":true,"mount_wxyz":[0,0,0,0]}),
        json!({"action":"relax","force":true}),
    ] {
        assert!(
            BusCommand::parse(params.clone()).is_err(),
            "accepted unsafe command: {params}"
        );
    }
    assert!(
        BusCommand::parse(json!({"action":"center","unassembled":true,"duration_ms":1000})).is_ok()
    );
    assert!(BusCommand::parse(json!({"action":"verify-imu","confirmed":true})).is_ok());
}

#[tokio::test]
async fn expired_driver_and_invalid_params_are_refused() {
    let (app, _seen, task) = fake().await;
    *app.driver.lock().await = Some((1, Instant::now() - LEASE));
    assert!(
        handle(
            &app,
            1,
            r#"{"id":1,"method":"robot.move","params":{"vx":0.1}}"#
        )
        .await["error"]
            .is_string()
    );
    assert!(
        handle(
            &app,
            1,
            r#"{"id":2,"method":"robot.head","params":{"typo":1}}"#
        )
        .await["error"]
            .is_string()
    );
    assert!(handle(&app, 1, r#"{"id":3,"method":"robot.subscribe"}"#).await["error"].is_string());
    task.abort();
    let _ = std::fs::remove_file(app.path);
}
#[tokio::test]
async fn unavailable_robot_is_reported_without_hanging() {
    let (app, _seen, task) = fake().await;
    task.abort();
    let _ = std::fs::remove_file(&app.path);
    let reply = timeout(
        Duration::from_secs(1),
        handle(&app, 1, r#"{"id":9,"method":"robot.health"}"#),
    )
    .await
    .unwrap();
    assert_eq!(reply["id"], 9);
    assert!(reply["error"].is_string());
}

#[tokio::test]
async fn websocket_disconnect_stops_and_state_is_forwarded() {
    use futures_util::{SinkExt, StreamExt};
    use tokio_tungstenite::tungstenite::Message as ClientMessage;
    let (app, mut seen, fake_task) = fake().await;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let router = Router::new().route("/ws", get(ws)).with_state(app.clone());
    let server = tokio::spawn(async move {
        axum::serve(listener, router).await.unwrap();
    });
    let (mut browser, _) = tokio_tungstenite::connect_async(format!("ws://{address}/ws"))
        .await
        .unwrap();
    let welcome: Value =
        serde_json::from_str(browser.next().await.unwrap().unwrap().to_text().unwrap()).unwrap();
    assert_eq!(welcome["type"], "welcome");
    browser
        .send(ClientMessage::Text(
            json!({"type":"claim","id":1}).to_string().into(),
        ))
        .await
        .unwrap();
    // Claim response and ownership broadcast may arrive in either order.
    for _ in 0..2 {
        browser.next().await.unwrap().unwrap();
    }
    let state = json!({"jsonrpc":"2.0","method":"robot.state","params":{"policy":"held"}});
    app.events.send(state.clone()).unwrap();
    let forwarded: Value =
        serde_json::from_str(browser.next().await.unwrap().unwrap().to_text().unwrap()).unwrap();
    assert_eq!(forwarded, state);
    browser.close(None).await.unwrap();
    let stop = timeout(Duration::from_secs(2), async {
        loop {
            let v = seen.recv().await.unwrap();
            if v["method"] == "robot.stop" {
                return v;
            }
        }
    })
    .await
    .unwrap();
    assert!(stop.get("id").is_none());
    server.abort();
    fake_task.abort();
    let _ = std::fs::remove_file(app.path);
}

#[tokio::test]
async fn only_one_browser_can_connect_until_cleanup_finishes() {
    use futures_util::{SinkExt, StreamExt};
    use tokio_tungstenite::tungstenite::Message as ClientMessage;
    let (app, mut seen, fake_task) = fake().await;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let router = Router::new().route("/ws", get(ws)).with_state(app.clone());
    let server = tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let url = format!("ws://{address}/ws");
    let (mut first, _) = tokio_tungstenite::connect_async(&url).await.unwrap();
    let welcome: Value =
        serde_json::from_str(first.next().await.unwrap().unwrap().to_text().unwrap()).unwrap();
    assert_eq!(welcome["type"], "welcome");
    first
        .send(ClientMessage::Text(
            json!({"type":"claim","id":1}).to_string().into(),
        ))
        .await
        .unwrap();
    for _ in 0..2 {
        first.next().await.unwrap().unwrap();
    }
    let (mut second, _) = tokio_tungstenite::connect_async(&url).await.unwrap();
    let busy: Value =
        serde_json::from_str(second.next().await.unwrap().unwrap().to_text().unwrap()).unwrap();
    assert_eq!(busy["type"], "busy");
    first.close(None).await.unwrap();
    timeout(Duration::from_secs(2), async {
        loop {
            if seen.recv().await.unwrap()["method"] == "robot.stop" {
                break;
            }
        }
    })
    .await
    .unwrap();
    // Wait for release cleanup, including the stop, before admitting another browser.
    timeout(Duration::from_secs(2), async {
        while app.occupied.load(Ordering::Acquire) {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    let (mut third, _) = tokio_tungstenite::connect_async(&url).await.unwrap();
    let welcome: Value =
        serde_json::from_str(third.next().await.unwrap().unwrap().to_text().unwrap()).unwrap();
    assert_eq!(welcome["type"], "welcome");
    server.abort();
    fake_task.abort();
    let _ = std::fs::remove_file(app.path);
}

/// The served script carries the configured camera port and no token.
#[test]
fn the_console_script_carries_the_configured_camera_port() {
    assert!(include_str!("../design/app.js").contains(VIDEO_PORT_TOKEN));
    let script = app_script(9000);
    assert!(script.contains("9000"), "the moved port is not in the page");
    assert!(
        !script.contains(VIDEO_PORT_TOKEN),
        "the served script still carries the token"
    );
}
