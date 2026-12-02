//! Local adapters for robotd's existing R17 extensions; no shared protocol changes.
use super::*;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(tag = "action", rename_all = "kebab-case", deny_unknown_fields)]
pub(crate) enum BusCommand {
    CalibrationStatus,
    Relax,
    Move {
        id: u8,
        position: u16,
        duration_ms: u64,
    },
    Center {
        unassembled: bool,
        duration_ms: u64,
    },
    Capture {
        id: u8,
        angle_deg: f64,
        direction: i8,
        min_deg: f64,
        max_deg: f64,
    },
    VerifyImu {
        confirmed: bool,
        #[serde(default)]
        mount_wxyz: Vec<f64>,
    },
}
impl BusCommand {
    pub(crate) fn parse(params: Value) -> Result<Self, String> {
        let allowed: &[&str] = match params.get("action").and_then(Value::as_str) {
            Some("calibration-status" | "relax") => &["action"],
            Some("move") => &["action", "id", "position", "duration_ms"],
            Some("center") => &["action", "unassembled", "duration_ms"],
            Some("capture") => &[
                "action",
                "id",
                "angle_deg",
                "direction",
                "min_deg",
                "max_deg",
            ],
            Some("verify-imu") => &["action", "confirmed", "mount_wxyz"],
            _ => return Err("unknown bus command".into()),
        };
        if params
            .as_object()
            .is_none_or(|object| object.keys().any(|key| !allowed.contains(&key.as_str())))
        {
            return Err("unknown parameter for bus command".into());
        }
        let command: Self = serde_json::from_value(params).map_err(|e| e.to_string())?;
        let joint =
            |id: u8| [20, 21, 22, 23, 24, 30, 31, 32, 33, 34, 10, 11, 12, 13, 14].contains(&id);
        let valid = match &command {
            Self::CalibrationStatus | Self::Relax => true,
            Self::Move {
                id,
                position,
                duration_ms,
            } => joint(*id) && *position <= 4095 && (500..=60_000).contains(duration_ms),
            Self::Center {
                unassembled,
                duration_ms,
            } => *unassembled && (500..=60_000).contains(duration_ms),
            Self::Capture {
                id,
                angle_deg,
                direction,
                min_deg,
                max_deg,
            } => {
                joint(*id)
                    && [-1, 1].contains(direction)
                    && [angle_deg, min_deg, max_deg].iter().all(|x| x.is_finite())
                    && min_deg < max_deg
                    && (min_deg..=max_deg).contains(&angle_deg)
            }
            Self::VerifyImu {
                confirmed,
                mount_wxyz,
            } => {
                *confirmed
                    && (mount_wxyz.is_empty()
                        || (mount_wxyz.len() == 4
                            && mount_wxyz.iter().all(|x| x.is_finite())
                            && (mount_wxyz.iter().map(|x| x * x).sum::<f64>() - 1.0).abs() < 1e-6))
            }
        };
        if valid {
            Ok(command)
        } else {
            Err("invalid joint, limits, confirmation, duration or IMU quaternion".into())
        }
    }
    pub(crate) fn read_only(&self) -> bool {
        matches!(self, Self::CalibrationStatus)
    }
    pub(crate) fn relax(&self) -> bool {
        matches!(self, Self::Relax)
    }
    pub(crate) fn timeout(&self) -> Duration {
        match self {
            Self::Move { duration_ms, .. } => {
                Duration::from_millis(*duration_ms) + Duration::from_secs(16)
            }
            Self::Center { duration_ms, .. } => {
                Duration::from_millis(*duration_ms * 15) + Duration::from_secs(140)
            }
            _ => Duration::from_secs(15),
        }
    }
}
pub(crate) fn request(method: &str, params: Value) -> Request {
    Request {
        jsonrpc: proto::JSONRPC_VERSION.into(),
        id: Some(proto::Id::Number(1)),
        method: method.into(),
        params: Some(params),
    }
}
pub(crate) async fn query(app: &App, method: &str, params: Value) -> Result<Value, String> {
    exchange(app, &request(method, params), Duration::from_secs(3), None).await
}
pub(crate) async fn exchange(
    app: &App,
    request: &Request,
    limit: Duration,
    owner: Option<(u64, u64)>,
) -> Result<Value, String> {
    // Connect before taking the lease lock; validate again immediately before the write.
    let mut stream = connect(app).await?;
    let mut request = request.clone();
    request.id = Some(proto::Id::Number(1));
    let mut cancellation = app.epoch.subscribe();
    if let Some((id, epoch)) = owner {
        let driver = app.driver.lock().await;
        if *cancellation.borrow() != epoch
            || !driver
                .as_ref()
                .is_some_and(|(who, last)| *who == id && last.elapsed() < LEASE)
        {
            return Err("control lease expired; request cancelled before dispatch".into());
        }
        write(&mut stream, &request).await?;
        drop(driver);
    } else {
        write(&mut stream, &request).await?;
    }
    let receive = async {
        let reply = timeout(limit, line(&mut stream))
            .await
            .map_err(|_| "request timed out; execution result is unknown".to_owned())??;
        if reply.get("id") != Some(&json!(1)) {
            return Err("robotd response ID mismatch".into());
        }
        Ok(reply)
    };
    if owner.is_some() {
        tokio::select! { result=receive=>result, _=cancellation.changed()=>Err("operation cancelled; wait for stop/torque-off readback".into()) }
    } else {
        receive.await
    }
}
pub(crate) fn result(reply: Value) -> Result<Value, String> {
    if let Some(error) = reply.get("error") {
        return Err(error.to_string());
    }
    let result = reply
        .get("result")
        .cloned()
        .ok_or("missing robotd result")?;
    if result["accepted"] == false {
        return Err(result["reason"]
            .as_str()
            .unwrap_or("operation refused")
            .into());
    }
    Ok(result)
}

pub(crate) async fn bus(
    app: &App,
    browser: u64,
    epoch: u64,
    req: Request,
    command: BusCommand,
) -> Result<Value, String> {
    if command.read_only() {
        return exchange(app, &req, Duration::from_secs(3), None).await;
    }
    if command.relax() {
        interrupt(app).await;
        return exchange(app, &req, Duration::from_secs(5), None).await;
    }
    if app.maintenance_busy.load(Ordering::Acquire) {
        return Err("service maintenance in progress".into());
    }
    let _busy = Busy::claim(app.busy.clone()).ok_or("another calibration operation is active")?;
    let report = result(query(app, "robot.busStatus", json!({})).await?)?;
    let age = report["updated_at_us"]
        .as_u64()
        .zip(report["last_sample"]["at_us"].as_u64())
        .map(|(now, sample)| now.saturating_sub(sample));
    if report["mode"] != "commissioning"
        || report["phase"] != "ready"
        || report["torque_state"] != "off"
        || !report["torque_off_pending"].is_null()
        || !age.is_some_and(|age| age < 500_000)
    {
        return Err(
            "commissioning needs fresh feedback, idle motion and confirmed torque OFF".into(),
        );
    }
    // The two independent requests must observe a progressing acquisition, not a frozen cache.
    tokio::time::sleep(Duration::from_millis(120)).await;
    let next = result(query(app, "robot.busStatus", json!({})).await?)?;
    if next["session"] != report["session"]
        || next["last_sample"]["cycle"].as_u64() <= report["last_sample"]["cycle"].as_u64()
        || next["phase"] != "ready"
        || next["torque_state"] != "off"
    {
        return Err("commissioning feedback stopped or changed; operation not sent".into());
    }
    exchange(app, &req, command.timeout(), Some((browser, epoch))).await
}
pub(crate) struct Busy(Arc<AtomicBool>);
impl Busy {
    pub(crate) fn claim(flag: Arc<AtomicBool>) -> Option<Self> {
        flag.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .ok()
            .map(|_| Self(flag))
    }
}
impl Drop for Busy {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

pub(crate) async fn interrupt(app: &App) {
    let _driver = app.driver.lock().await;
    app.epoch
        .send_modify(|epoch| *epoch = epoch.wrapping_add(1));
    let _ = motion(app, &Call::RobotStop).await;
}

pub(crate) async fn telemetry(app: App) {
    let mut tick = tokio::time::interval(Duration::from_millis(200));
    loop {
        tick.tick().await;
        if !app.occupied.load(Ordering::Acquire) {
            continue;
        }
        let event = match query(&app, "robot.busStatus", json!({}))
            .await
            .and_then(result)
        {
            Ok(report) => json!({"type":"bus","report":report}),
            Err(error) => json!({"type":"bus","error":error}),
        };
        let _ = app.events.send(event);
    }
}
pub(crate) async fn startup(app: App) {
    loop {
        let result = async {
            let mut stream = connect(&app).await?;
            write(&mut stream, &request("robot.startupSubscribe", json!({}))).await?;
            let first = timeout(Duration::from_secs(3), line(&mut stream))
                .await
                .map_err(|_| "startup subscription timed out".to_owned())??;
            let report = result(first)?;
            let _ = app.events.send(json!({"type":"startup","report":report}));
            loop {
                let value = line(&mut stream).await?;
                if value["method"] == "robot.startup" {
                    let _ = app
                        .events
                        .send(json!({"type":"startup","report":value["params"]}));
                }
            }
            #[allow(unreachable_code)]
            Ok::<(), String>(())
        }
        .await;
        let _ = app
            .events
            .send(json!({"type":"startup","error":result.err()}));
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}
