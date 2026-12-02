use axum::extract::{ConnectInfo, Request, State};
use axum::http::{StatusCode, header};
use axum::middleware::Next;
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::serve::IncomingStream;
use axum::{Json, Router};
use duck_ipc_proto as proto;
use serde_json::{Value, json};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::time::Duration;
use tokio::io::BufReader;
use tokio::net::{TcpListener, UnixStream};
use tokio::time::timeout;

const AP: Ipv4Addr = Ipv4Addr::new(192, 168, 43, 1);

#[derive(Clone, Copy)]
pub struct Endpoints {
    local: Option<SocketAddr>,
    peer: SocketAddr,
}

impl axum::extract::connect_info::Connected<IncomingStream<'_, TcpListener>> for Endpoints {
    fn connect_info(stream: IncomingStream<'_, TcpListener>) -> Self {
        Self {
            local: stream.io().local_addr().ok(),
            peer: *stream.remote_addr(),
        }
    }
}

#[derive(Clone)]
struct Setup(PathBuf);

pub fn routes(app: Router, socket: PathBuf) -> Router {
    let setup = Setup(socket);
    app.merge(
        Router::new()
            .route(
                "/setup",
                get(|| async { Html(include_str!("../design/setup.html")) }),
            )
            .route("/setup/status", get(status))
            .route("/setup/scan", get(scan))
            .route("/setup/connect", post(connect))
            .with_state(setup.clone()),
    )
    .layer(axum::extract::DefaultBodyLimit::max(1024))
    .layer(axum::middleware::from_fn_with_state(setup, gate))
}

async fn gate(
    State(setup): State<Setup>,
    ConnectInfo(endpoints): ConnectInfo<Endpoints>,
    req: Request,
    next: Next,
) -> Response {
    let path = req.uri().path();
    let setup_path = matches!(
        path,
        "/setup" | "/setup/status" | "/setup/scan" | "/setup/connect"
    );
    let local = endpoints.local;
    let on_ap = local.is_some_and(|addr| addr.ip() == IpAddr::V4(AP));
    let ap_peer =
        matches!(endpoints.peer.ip(), IpAddr::V4(ip) if ip.octets()[..3] == AP.octets()[..3]);
    if !on_ap {
        // A hotspot station must not reach a control listener through another local address.
        if setup_path || ap_peer {
            return StatusCode::NOT_FOUND.into_response();
        }
        return next.run(req).await;
    }
    if !ap_peer {
        return StatusCode::NOT_FOUND.into_response();
    }
    if path == "/" {
        return Redirect::temporary("/setup").into_response();
    }
    if !setup_path {
        return StatusCode::NOT_FOUND.into_response();
    }

    let port = local.unwrap().port();
    let host = if port == 80 {
        AP.to_string()
    } else {
        format!("{AP}:{port}")
    };
    if req
        .headers()
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
        != Some(&host)
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    if req.method() == axum::http::Method::POST {
        let origin = format!("http://{host}");
        if req
            .headers()
            .get(header::ORIGIN)
            .and_then(|value| value.to_str().ok())
            != Some(&origin)
        {
            return StatusCode::FORBIDDEN.into_response();
        }
        let active = rpc(&setup, &proto::Call::NetStatus)
            .await
            .ok()
            .and_then(|status| {
                status
                    .pointer("/provisioning/hotspot_active")
                    .and_then(Value::as_bool)
            })
            == Some(true);
        if !active {
            return StatusCode::SERVICE_UNAVAILABLE.into_response();
        }
    }
    let mut response = next.run(req).await;
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        header::HeaderValue::from_static("no-store"),
    );
    response
}

async fn rpc(setup: &Setup, call: &proto::Call) -> Result<Value, String> {
    timeout(Duration::from_secs(4), async {
        let stream = UnixStream::connect(&setup.0)
            .await
            .map_err(|_| "配网服务尚未就绪".to_owned())?;
        let mut stream = BufReader::new(stream);
        super::write(
            &mut stream,
            &proto::Request::call(proto::Id::Number(1), call),
        )
        .await
        .map_err(|_| "配网服务写入失败".to_owned())?;
        let reply = super::line(&mut stream)
            .await
            .map_err(|_| "配网服务读取失败".to_owned())?;
        if let Some(error) = reply.pointer("/error/message").and_then(Value::as_str) {
            return Err(error.to_owned());
        }
        reply
            .get("result")
            .cloned()
            .ok_or_else(|| "配网服务返回错误".to_owned())
    })
    .await
    .map_err(|_| "配网服务响应超时".to_owned())?
}

async fn status(State(setup): State<Setup>) -> Response {
    answer(rpc(&setup, &proto::Call::NetStatus).await)
}

async fn scan(State(setup): State<Setup>) -> Response {
    answer(rpc(&setup, &proto::Call::NetScan).await)
}

async fn connect(
    State(setup): State<Setup>,
    Json(params): Json<proto::NetConnectParams>,
) -> Response {
    match rpc(&setup, &proto::Call::NetProvision(params)).await {
        Ok(result) => (StatusCode::ACCEPTED, Json(result)).into_response(),
        Err(error) => (StatusCode::CONFLICT, Json(json!({ "error": error }))).into_response(),
    }
}

fn answer(result: Result<Value, String>) -> Response {
    match result {
        Ok(value) => Json(value).into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": error })),
        )
            .into_response(),
    }
}
