//! LAN browser transport for robotd. No authentication; bind only on a trusted LAN.
use axum::{
    Router,
    extract::{
        State, WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    http::header,
    response::{IntoResponse, Response},
    routing::get,
};
use duck_ipc_proto::{self as proto, Call, Lane, Request, Service};
use serde_json::{Value, json};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::UnixStream,
    sync::{Mutex, broadcast},
    time::timeout,
};
mod extensions;
mod management;
mod setup;
#[cfg(test)]
mod tests;

const LEASE: Duration = Duration::from_millis(700);
const IO_LIMIT: Duration = Duration::from_millis(300);
const PING_INTERVAL: Duration = Duration::from_secs(5);
const PEER_TIMEOUT: Duration = Duration::from_secs(15);
/// The token `app_script` replaces with the on-board camera's port.
const VIDEO_PORT_TOKEN: &str = "{{MEDIAD_PORT}}";
/// The on-board JPEG stream's default port.
const DEFAULT_VIDEO_PORT: u16 = 8080;
#[derive(Clone)]
struct App {
    path: PathBuf,
    driver: Arc<Mutex<Option<(u64, Instant)>>>,
    motion: Arc<Mutex<Option<BufReader<UnixStream>>>>,
    events: broadcast::Sender<Value>,
    next: Arc<AtomicU64>,
    occupied: Arc<AtomicBool>,
    epoch: tokio::sync::watch::Sender<u64>,
    busy: Arc<AtomicBool>,
    maintenance_busy: Arc<AtomicBool>,
    management: PathBuf,
}
fn read_only(c: &Call) -> bool {
    matches!(
        c,
        Call::RobotHealth
            | Call::RobotSafeToRestart
            | Call::RobotModelApi
            | Call::RobotRemoteSessionActive
            | Call::RobotPolicies
            | Call::RobotModel
            | Call::RobotMode
            | Call::RobotSkills
            | Call::PadBindings
    )
}
fn allowed(c: &Call) -> bool {
    matches!(c.destination(), Some((Service::Robot, Lane::Prompt)))
}
fn continuous(c: &Call) -> bool {
    matches!(
        c,
        Call::RobotMove(_) | Call::RobotHead(_) | Call::RobotPose(_) | Call::RobotMouth(_)
    )
}
/// The console script, with the on-board camera's port substituted.
fn app_script(video_port: u16) -> String {
    include_str!("../design/app.js").replace(VIDEO_PORT_TOKEN, &video_port.to_string())
}
async fn write(stream: &mut BufReader<UnixStream>, req: &Request) -> Result<(), String> {
    let mut bytes = serde_json::to_vec(req).map_err(|e| e.to_string())?;
    bytes.push(b'\n');
    timeout(IO_LIMIT, stream.get_mut().write_all(&bytes))
        .await
        .map_err(|_| "robotd write timed out".to_owned())?
        .map_err(|e| e.to_string())
}
async fn line(stream: &mut BufReader<UnixStream>) -> Result<Value, String> {
    // Limit allocations even if a local peer sends a malformed line.
    let mut bytes = Vec::new();
    loop {
        let part = stream.fill_buf().await.map_err(|e| e.to_string())?;
        if part.is_empty() {
            return Err("robotd disconnected".into());
        }
        let n = part
            .iter()
            .position(|b| *b == b'\n')
            .map(|n| n + 1)
            .unwrap_or(part.len());
        if bytes.len() + n > 2 * 1024 * 1024 {
            return Err("robotd frame too large".into());
        }
        bytes.extend_from_slice(&part[..n]);
        stream.consume(n);
        if bytes.last() == Some(&b'\n') {
            break;
        }
    }
    serde_json::from_slice(&bytes).map_err(|e| e.to_string())
}
async fn connect(app: &App) -> Result<BufReader<UnixStream>, String> {
    let socket = timeout(IO_LIMIT, UnixStream::connect(&app.path))
        .await
        .map_err(|_| "robotd connect timed out".to_owned())?
        .map_err(|e| e.to_string())?;
    let mut stream = BufReader::new(socket);
    write(
        &mut stream,
        &Request::call(
            proto::Id::Number(0),
            &Call::Hello(proto::HelloParams {
                api_version: proto::API_VERSION,
            }),
        ),
    )
    .await?;
    let hello = timeout(IO_LIMIT, line(&mut stream))
        .await
        .map_err(|_| "robotd hello timed out".to_owned())??;
    if hello.get("error").is_some() {
        return Err(hello.to_string());
    }
    Ok(stream)
}
async fn rpc(app: &App, call: &Call) -> Result<Value, String> {
    let mut stream = connect(app).await?;
    write(&mut stream, &Request::call(proto::Id::Number(1), call)).await?;
    timeout(Duration::from_secs(15), line(&mut stream))
        .await
        .map_err(|_| "robotd response timed out".to_owned())?
}
// Called while holding driver: no stale movement can cross a release/claim boundary.
async fn motion(app: &App, call: &Call) -> Result<(), String> {
    let mut slot = app.motion.lock().await;
    if slot.is_none() {
        *slot = Some(connect(app).await?);
    }
    let result = write(slot.as_mut().unwrap(), &Request::notify(call)).await;
    if result.is_err() {
        *slot = None;
    }
    result
}
async fn release(app: &App, id: u64) {
    release_if(app, id, false).await;
}
async fn release_if(app: &App, id: u64, expired_only: bool) {
    let mut driver = app.driver.lock().await;
    if driver
        .as_ref()
        .is_some_and(|(who, last)| *who == id && (!expired_only || last.elapsed() >= LEASE))
    {
        app.epoch
            .send_modify(|epoch| *epoch = epoch.wrapping_add(1));
        // Also discard the old control connection. robotd's twist deadman backs up this stop.
        let _ = motion(app, &Call::RobotStop).await;
        let _ = motion(
            app,
            &Call::RobotPose(proto::PoseParams {
                active: false,
                ..Default::default()
            }),
        )
        .await;
        let _ = motion(
            app,
            &Call::RobotSound(proto::SoundParams {
                tag: proto::SoundTag::Wheee,
                hold: Some(false),
            }),
        )
        .await;
        *app.motion.lock().await = None;
        *driver = None;
        let _ = app.events.send(json!({"type":"owner","owner":null}));
    }
}
// The guard also releases the slot if the WebSocket upgrade is abandoned.
struct BrowserSlot(Arc<AtomicBool>);
impl Drop for BrowserSlot {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

async fn session(mut socket: WebSocket, app: App, _slot: BrowserSlot) {
    let id = app.next.fetch_add(1, Ordering::Relaxed);
    let mut events = app.events.subscribe();
    let mut budget_start = Instant::now();
    let mut messages = 0u32;
    let mut last_seen = Instant::now();
    let mut ping = tokio::time::interval(PING_INTERVAL);
    let mut jobs = tokio::task::JoinSet::<Value>::new();
    ping.tick().await;
    let owner = app.driver.lock().await.as_ref().map(|(id, _)| *id);
    if socket
        .send(Message::Text(
            json!({"type":"welcome","client":id,"owner":owner,"management":true})
                .to_string()
                .into(),
        ))
        .await
        .is_err()
    {
        return;
    }
    loop {
        tokio::select! {
            Some(result)=jobs.join_next(), if !jobs.is_empty()=> {
                let value=match result { Ok(value)=>value, Err(_)=>break };
                if !matches!(timeout(IO_LIMIT,socket.send(Message::Text(value.to_string().into()))).await,Ok(Ok(()))){break;}
            }
            event=events.recv()=> {
                let value=match event {Ok(v)=>v,Err(broadcast::error::RecvError::Lagged(_))=>continue,Err(_)=>break};
                if value["type"]=="shutdown" {break;}
                if !matches!(timeout(IO_LIMIT,socket.send(Message::Text(value.to_string().into()))).await, Ok(Ok(()))){break;}
            }
            _=ping.tick()=> {
                if last_seen.elapsed() >= PEER_TIMEOUT {break;}
                if !matches!(timeout(IO_LIMIT, socket.send(Message::Ping(Vec::new().into()))).await, Ok(Ok(()))) {break;}
            }
            msg=socket.recv()=> {
                let Some(Ok(message))=msg else {break};
                last_seen = Instant::now();
                let text=match message { Message::Text(text)=>text, Message::Ping(_) | Message::Pong(_)=>continue, _=>break };
                if budget_start.elapsed()>=Duration::from_secs(1){budget_start=Instant::now();messages=0;}
                messages+=1;
                if messages>200 {break;}
                let value: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
                let quick = matches!(value["type"].as_str(),Some("claim" | "release" | "heartbeat"))
                    || matches!(value["method"].as_str(),Some("robot.move" | "robot.head" | "robot.pose" | "robot.mouth" | "robot.stop"))
                    || (value["method"] == "robot.sound" && value.get("id").is_none());
                let epoch = *app.epoch.borrow();
                if quick {
                    let result=handle_at(&app,id,&text,epoch).await;
                    if !matches!(timeout(IO_LIMIT,socket.send(Message::Text(result.to_string().into()))).await, Ok(Ok(()))){break;}
                } else if jobs.len() < 16 {
                    let app=app.clone();
                    jobs.spawn(async move {handle_at(&app,id,&text,epoch).await});
                } else {
                    let result=json!({"id":value["id"],"error":"too many requests in flight"});
                    if !matches!(timeout(IO_LIMIT,socket.send(Message::Text(result.to_string().into()))).await,Ok(Ok(()))){break;}
                }
            }
        }
    }
    release(&app, id).await;
    // Maintenance finishes its safe restart even if its browser disappears.
    jobs.detach_all();
}
#[cfg(test)]
async fn handle(app: &App, id: u64, text: &str) -> Value {
    let epoch = *app.epoch.borrow();
    handle_at(app, id, text, epoch).await
}
async fn handle_at(app: &App, id: u64, text: &str, epoch: u64) -> Value {
    let v: Value = match serde_json::from_str(text) {
        Ok(v) => v,
        Err(e) => return json!({"error":e.to_string()}),
    };
    let rid = v.get("id").cloned().unwrap_or(Value::Null);
    match v["type"].as_str() {
        Some("claim") => {
            let mut driver = app.driver.lock().await;
            if driver.is_none() || driver.as_ref().is_some_and(|(who, _)| *who == id) {
                if driver.is_none() {
                    app.epoch
                        .send_modify(|epoch| *epoch = epoch.wrapping_add(1));
                }
                *driver = Some((id, Instant::now()));
                let _ = app.events.send(json!({"type":"owner","owner":id}));
                return json!({"id":rid,"result":{"claimed":true}});
            }
            return json!({"id":rid,"error":"another browser is driving"});
        }
        Some("release") => {
            release(app, id).await;
            return json!({"id":rid,"result":true});
        }
        Some("heartbeat") => {
            let mut driver = app.driver.lock().await;
            if let Some((who, last)) = driver.as_mut()
                && *who == id
            {
                *last = Instant::now();
            }
            return json!({"type":"heartbeat"});
        }
        _ => {}
    }
    if v["type"] == "maintenance" {
        return match management::run(app, id, epoch, v.clone()).await {
            Ok(result) => json!({"id":rid,"result":result}),
            Err(error) => json!({"id":rid,"error":error}),
        };
    }
    let req: Request = match serde_json::from_value(v) {
        Ok(r) => r,
        Err(e) => return json!({"id":rid,"error":e.to_string()}),
    };
    if req.jsonrpc != proto::JSONRPC_VERSION {
        return json!({"id":rid,"error":"jsonrpc must be 2.0"});
    }
    if matches!(req.method.as_str(), "robot.busStatus" | "robot.busCommand") {
        if req.id.is_none() {
            return json!({"id":rid,"error":"bus operations require a request ID"});
        }
        let result = if req.method == "robot.busStatus" {
            if req.params.as_ref().is_some_and(|p| p != &json!({})) {
                Err("busStatus accepts no parameters".into())
            } else {
                extensions::query(app, "robot.busStatus", json!({})).await
            }
        } else {
            match extensions::BusCommand::parse(req.params.clone().unwrap_or(Value::Null)) {
                Ok(command) => extensions::bus(app, id, epoch, req, command).await,
                Err(error) => Err(error),
            }
        };
        return match result {
            Ok(mut reply) => {
                reply["id"] = rid;
                reply
            }
            Err(error) => json!({"id":rid,"error":error}),
        };
    }
    let call = match req.as_call() {
        Ok(c) => c,
        Err(e) => return json!({"id":rid,"error":format!("{e:?}")}),
    };
    if !allowed(&call) {
        return json!({"id":rid,"error":"only robotd prompt methods are supported"});
    }
    if !read_only(&call)
        && !matches!(call, Call::RobotStop | Call::RobotRelax)
        && (app.busy.load(Ordering::Acquire) || app.maintenance_busy.load(Ordering::Acquire))
    {
        return json!({"id":rid,"error":"calibration or maintenance is active; stop it first"});
    }
    if matches!(call, Call::RobotStop | Call::RobotRelax) {
        extensions::interrupt(app).await;
    }
    let driver = app.driver.lock().await;
    if !read_only(&call)
        && !matches!(call, Call::RobotStop | Call::RobotRelax)
        && !driver.as_ref().is_some_and(|(who, last)| {
            *who == id && last.elapsed() < LEASE && *app.epoch.borrow() == epoch
        })
    {
        return json!({"id":rid,"error":"claim control first"});
    }
    if continuous(&call)
        || matches!(call, Call::RobotStop)
        || (req.id.is_none()
            && matches!(
                call,
                Call::RobotSound(proto::SoundParams {
                    tag: proto::SoundTag::Wheee,
                    hold: Some(_),
                })
            ))
    {
        return match motion(app, &call).await {
            Ok(()) => json!({"id":rid,"result":{"sent":true}}),
            Err(e) => json!({"id":rid,"error":e}),
        };
    }
    // A policy load must not delay lease expiry or stop notifications.
    drop(driver);
    let owner = if read_only(&call) || matches!(call, Call::RobotRelax) {
        None
    } else {
        Some((id, epoch))
    };
    match extensions::exchange(
        app,
        &Request::call(proto::Id::Number(1), &call),
        Duration::from_secs(15),
        owner,
    )
    .await
    {
        Ok(mut reply) => {
            reply["id"] = rid;
            reply
        }
        Err(e) => json!({"id":rid,"error":e}),
    }
}
async fn subscription(app: App) {
    loop {
        let result = async {
            let mut stream = connect(&app).await?;
            write(
                &mut stream,
                &Request::call(
                    proto::Id::Number(1),
                    &Call::RobotSubscribe(proto::SubscribeParams { hz: Some(10) }),
                ),
            )
            .await?;
            loop {
                let event = timeout(Duration::from_secs(3), line(&mut stream))
                    .await
                    .map_err(|_| "state stream timed out".to_owned())??;
                if event["method"] == proto::method::ROBOT_STATE {
                    let _ = app.events.send(event);
                } else if event.get("error").is_some() || event["result"]["accepted"] == false {
                    return Err(format!("state subscription refused: {event}"));
                }
            }
            #[allow(unreachable_code)]
            Ok::<(), String>(())
        }
        .await;
        let _ = app.events.send(
            json!({"type":"upstream","channel":"state","connected":false,"error":result.err()}),
        );
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}
async fn ws(State(app): State<App>, upgrade: WebSocketUpgrade) -> Response {
    if app.occupied.swap(true, Ordering::AcqRel) {
        return upgrade.on_upgrade(|mut socket| async move {
            let _ = timeout(
                IO_LIMIT,
                socket.send(Message::Text(json!({"type":"busy"}).to_string().into())),
            )
            .await;
            let _ = timeout(IO_LIMIT, socket.send(Message::Close(None))).await;
        });
    }
    let slot = BrowserSlot(app.occupied.clone());
    upgrade
        .max_message_size(64 * 1024)
        .on_upgrade(move |socket| session(socket, app, slot))
}
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut listen = "0.0.0.0:8081".to_owned();
    let mut path = PathBuf::from(proto::socket::ROBOT);
    let mut video_port: u16 = DEFAULT_VIDEO_PORT;
    let mut setup_socket = None;
    let executable = std::env::current_exe()?;
    let management = executable.parent().unwrap().parent().unwrap().to_path_buf();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--listen" => listen = args.next().ok_or("--listen requires an address")?,
            "--socket" => path = args.next().ok_or("--socket requires a path")?.into(),
            "--setup-socket" => {
                setup_socket = Some(PathBuf::from(
                    args.next().ok_or("--setup-socket requires a path")?,
                ))
            }
            "--video-port" => {
                video_port = args
                    .next()
                    .ok_or("--video-port requires a port")?
                    .parse()
                    .map_err(|_| "--video-port must be a port number")?;
            }
            "--help" | "-h" => {
                println!(
                    "duck-remote [--listen 0.0.0.0:8081] [--socket /run/robotd.sock] \
                     [--video-port 8080] [--setup-socket /run/configd.sock]"
                );
                return Ok(());
            }
            _ => return Err(format!("unknown option {arg}").into()),
        }
    }
    let app = App {
        path,
        driver: Arc::new(Mutex::new(None)),
        motion: Arc::new(Mutex::new(None)),
        events: broadcast::channel(64).0,
        next: Arc::new(AtomicU64::new(1)),
        occupied: Arc::new(AtomicBool::new(false)),
        epoch: tokio::sync::watch::channel(0).0,
        busy: Arc::new(AtomicBool::new(false)),
        maintenance_busy: Arc::new(AtomicBool::new(false)),
        management,
    };
    tokio::spawn(extensions::telemetry(app.clone()));
    tokio::spawn(extensions::startup(app.clone()));
    tokio::spawn(subscription(app.clone()));
    let watchdog = app.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_millis(50));
        loop {
            tick.tick().await;
            let expired = watchdog
                .driver
                .lock()
                .await
                .as_ref()
                .filter(|(_, last)| last.elapsed() >= LEASE)
                .map(|(id, _)| *id);
            if let Some(id) = expired {
                release_if(&watchdog, id, true).await;
            }
        }
    });
    let script = app_script(video_port);
    let router = Router::new()
        .route(
            "/",
            get(|| async { axum::response::Html(include_str!("../design/index.html")) }),
        )
        .route(
            "/style.css",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
                    include_str!("../design/style.css"),
                )
                    .into_response()
            }),
        )
        .route(
            "/app.js",
            get(move || {
                let script = script.clone();
                async move {
                    (
                        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
                        script,
                    )
                        .into_response()
                }
            }),
        )
        .route("/ws", get(ws))
        .with_state(app.clone());
    let router = match setup_socket {
        Some(socket) => setup::routes(router, socket),
        None => router,
    };
    let listener = tokio::net::TcpListener::bind(&listen).await?;
    eprintln!(
        "duck-remote listening on {} → {} (no authentication)",
        listener.local_addr()?,
        app.path.display()
    );
    let shutdown_app = app.clone();
    axum::serve(
        listener,
        router.into_make_service_with_connect_info::<setup::Endpoints>(),
    )
    .with_graceful_shutdown(async move {
        let mut terminate =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
                .expect("SIGTERM handler");
        tokio::select! { _=tokio::signal::ctrl_c()=>{}, _=terminate.recv()=>{} }
        let driver = shutdown_app.driver.lock().await.as_ref().map(|(id, _)| *id);
        if let Some(id) = driver {
            release(&shutdown_app, id).await;
        }
        let _ = shutdown_app.events.send(json!({"type":"shutdown"}));
    })
    .await?;
    let driver = app.driver.lock().await.as_ref().map(|(id, _)| *id);
    if let Some(id) = driver {
        release(&app, id).await;
    }
    Ok(())
}
