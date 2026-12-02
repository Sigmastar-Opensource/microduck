//! D2 lifecycle management. Only the verified IPC peer is signalled;
//! the bridge and other robot clients are never restarted by a web request.
use super::*;
use tokio::process::Command;

pub(crate) async fn live(app: &App, browser: u64, epoch: u64) -> bool {
    let driver = app.driver.lock().await;
    *app.epoch.borrow() == epoch
        && driver
            .as_ref()
            .is_some_and(|(id, last)| *id == browser && last.elapsed() < LEASE)
}
fn identity(pid: u32) -> Result<String, String> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).map_err(|e| e.to_string())?;
    stat.rsplit_once(") ")
        .and_then(|(_, fields)| fields.split_whitespace().nth(19))
        .map(str::to_owned)
        .ok_or("invalid process identity".into())
}
fn arguments(
    pid: u32,
    root: &std::path::Path,
    socket: &std::path::Path,
) -> Result<Vec<String>, String> {
    let expected = std::fs::canonicalize(root.join("bin/robotd")).map_err(|e| e.to_string())?;
    if std::fs::read_link(format!("/proc/{pid}/exe")).map_err(|e| e.to_string())? != expected {
        return Err("IPC peer is not this D2 package's robotd".into());
    }
    let bytes = std::fs::read(format!("/proc/{pid}/cmdline")).map_err(|e| e.to_string())?;
    let argv = bytes
        .split(|b| *b == 0)
        .filter(|v| !v.is_empty())
        .map(|v| String::from_utf8(v.to_vec()).map_err(|e| e.to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    let args = &argv[1..];
    let mut cursor = 0;
    let mut params = false;
    let mut endpoint = false;
    let mut output = Vec::new();
    while cursor < args.len() {
        let key = &args[cursor];
        if key == "--commissioning" {
            cursor += 1;
            continue;
        }
        if key == "--no-policy" {
            output.push(key.clone());
            cursor += 1;
            continue;
        }
        if !matches!(key.as_str(), "--params" | "--socket" | "--port") || cursor + 1 >= args.len() {
            return Err(
                "D2 management requires the standard real-hardware launch arguments".into(),
            );
        }
        let value = &args[cursor + 1];
        if key == "--params" {
            if params
                || std::fs::canonicalize(value).map_err(|e| e.to_string())?
                    != std::fs::canonicalize(root.join("etc/robotd.toml"))
                        .map_err(|e| e.to_string())?
            {
                return Err("robotd parameter path mismatch".into());
            }
            params = true;
        }
        if key == "--socket" {
            if endpoint || std::path::Path::new(value) != socket {
                return Err("robotd socket mismatch".into());
            }
            endpoint = true;
        }
        output.extend([key.clone(), value.clone()]);
        cursor += 2;
    }
    if !params || !endpoint {
        return Err("robotd must have explicit package parameters and socket".into());
    }
    Ok(output)
}
async fn new_daemon_ready(app: &App, pid: u32, expected: &str) -> Result<bool, String> {
    if identity(pid).is_err() {
        return Err(format!(
            "robotd exited before reporting {expected} readiness"
        ));
    }
    let stream = match connect(app).await {
        Ok(stream) => stream,
        Err(_) => return Ok(false),
    };
    let peer_pid = stream
        .get_ref()
        .peer_cred()
        .map_err(|e| e.to_string())?
        .pid()
        .ok_or("robotd peer PID is unavailable")? as u32;
    if peer_pid != pid {
        return Ok(false);
    }
    let report = match extensions::query(app, "robot.busStatus", json!({}))
        .await
        .and_then(extensions::result)
    {
        Ok(report) => report,
        Err(_) => return Ok(false),
    };
    let ready = report["mode"] == expected
        && match expected {
            "commissioning" => report["phase"] == "ready",
            "motion" => {
                if report["phase"] != "control" {
                    false
                } else {
                    extensions::query(app, "robot.health", json!({}))
                        .await
                        .and_then(extensions::result)
                        .is_ok_and(|health| health["healthy"] == true)
                }
            }
            _ => false,
        };
    Ok(ready)
}

async fn tool(command: &mut Command) -> Result<(), String> {
    let output = timeout(Duration::from_secs(40), command.kill_on_drop(true).output())
        .await
        .map_err(|_| "D2 preparation timed out".to_owned())?
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr)
            .chars()
            .take(2000)
            .collect());
    }
    Ok(())
}
async fn audio(root: &std::path::Path) -> Result<(), String> {
    let output = Command::new(root.join("bin/robotd"))
        .arg("--params")
        .arg(root.join("etc/robotd.toml"))
        .arg("audio-bank")
        .kill_on_drop(true)
        .output()
        .await
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err("cannot inspect configured audio bank".into());
    }
    let bank = String::from_utf8(output.stdout).map_err(|e| e.to_string())?;
    if bank.trim().is_empty() {
        return Ok(());
    }
    let mut command = Command::new("/bin/sh");
    command
        .arg(root.join("scripts/audio-init.sh"))
        .arg(root.join("etc/audio-mixer.tsv"));
    tool(&mut command).await?;
    let mut command = Command::new(root.join("bin/sounds"));
    command.args(["ensure-bank", "--dir", bank.trim()]);
    if let Ok(seed) = std::env::var("DUCK_VOICE_SEED") {
        command.args(["--seed", &seed]);
    }
    tool(&mut command).await
}
async fn start(
    root: &std::path::Path,
    argv: &[String],
    commissioning: bool,
) -> Result<u32, String> {
    let log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(root.join("robotd.log"))
        .map_err(|e| e.to_string())?;
    let mut command = Command::new(root.join("bin/robotd"));
    command
        .args(argv)
        .stdin(std::process::Stdio::null())
        .stdout(log.try_clone().map_err(|e| e.to_string())?)
        .stderr(log);
    if commissioning {
        command.arg("--commissioning");
    }
    // Retain the child until exit so repeated mode switches do not accumulate zombies.
    let mut child = command.spawn().map_err(|e| e.to_string())?;
    let pid = child.id().ok_or("robotd did not start")?;
    tokio::spawn(async move {
        let _ = child.wait().await;
    });
    Ok(pid)
}
pub(crate) async fn run(
    app: &App,
    browser: u64,
    epoch: u64,
    value: Value,
) -> Result<Value, String> {
    let root = &app.management;
    if value.as_object().is_none_or(|v| {
        v.keys()
            .any(|k| !matches!(k.as_str(), "type" | "id" | "action" | "mode" | "confirmed"))
    }) || value["confirmed"] != true
    {
        return Err("maintenance needs explicit confirmation and known parameters".into());
    }
    let complete = value["action"] == "complete-calibration";
    let target = value["mode"].as_str().unwrap_or("commissioning");
    if (!complete && value["action"] != "switch-mode")
        || !matches!(target, "motion" | "commissioning")
        || (complete && target != "commissioning")
    {
        return Err("unknown maintenance action or mode".into());
    }
    let _maintenance = extensions::Busy::claim(app.maintenance_busy.clone())
        .ok_or("service maintenance already active")?;
    let _calibration = extensions::Busy::claim(app.busy.clone())
        .ok_or("stop the active calibration operation first")?;
    if !live(app, browser, epoch).await {
        return Err("claim control before maintenance".into());
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (root, target, complete);
        return Err("D2 management requires Linux /proc".into());
    }
    #[cfg(target_os = "linux")]
    {
        let stream = connect(app).await?;
        let pid = stream
            .get_ref()
            .peer_cred()
            .map_err(|e| e.to_string())?
            .pid()
            .ok_or("robotd peer PID is unavailable")? as u32;
        let birth = identity(pid)?;
        let argv = arguments(pid, root, &app.path)?;
        drop(stream);
        let report =
            extensions::result(extensions::query(app, "robot.busStatus", json!({})).await?)?;
        if complete && report["mode"] != "commissioning" {
            return Err("complete calibration in commissioning mode".into());
        }
        // A stop response only accepts the request. Wait for actual torque confirmation.
        extensions::result(rpc(app, &Call::RobotRelax).await?)?;
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let report =
                extensions::result(extensions::query(app, "robot.busStatus", json!({})).await?)?;
            let off = if report["mode"] == "commissioning" {
                report["torque_state"] == "off"
                    && report["motion"].is_null()
                    && report["torque_off_pending"].is_null()
            } else {
                report["native"]["torque_state_confirmed"] == false
                    && report["native"]["torque_enabled"] == false
            };
            if off {
                break;
            }
            if Instant::now() >= deadline {
                return Err("torque OFF was not confirmed; service was not stopped".into());
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        if !live(app, browser, epoch).await || identity(pid)? != birth {
            return Err("lease or robotd identity changed; service was not stopped".into());
        }
        arguments(pid, root, &app.path)?;
        // Only a verified peer is signalled, never pidof/killall or an uploaded command.
        if unsafe { libc::kill(pid as i32, libc::SIGTERM) } != 0 {
            return Err(std::io::Error::last_os_error().to_string());
        }
        let deadline = Instant::now() + Duration::from_secs(10);
        while identity(pid).is_ok_and(|value| value == birth) {
            // A child reaper may not have collected an exited process yet.
            if std::fs::read_to_string(format!("/proc/{pid}/stat")).is_ok_and(|s| {
                s.rsplit_once(") ")
                    .is_some_and(|(_, tail)| tail.starts_with("Z "))
            }) {
                break;
            }
            if Instant::now() >= deadline {
                return Err(
                    "robotd did not exit after SIGTERM; no second daemon was started".into(),
                );
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        let preparation = async {
            if !live(app, browser, epoch).await {
                return Err("maintenance cancelled; restarting commissioning".to_owned());
            }
            if complete {
                let mut command = Command::new(root.join("bin/robotd"));
                command
                    .arg("--params")
                    .arg(root.join("etc/robotd.toml"))
                    .arg("--socket")
                    .arg(&app.path)
                    .arg("complete-calibration");
                tool(&mut command).await?;
            } else if target == "motion" {
                audio(root).await?;
            }
            Ok::<(), String>(())
        }
        .await;
        let cancelled = !live(app, browser, epoch).await;
        let commissioning = target != "motion" || complete || preparation.is_err() || cancelled;
        let new_pid = start(root, &argv, commissioning).await?;
        let expected = if commissioning {
            "commissioning"
        } else {
            "motion"
        };
        let deadline = Instant::now() + Duration::from_secs(8);
        let mut observed = false;
        while Instant::now() < deadline {
            match new_daemon_ready(app, new_pid, expected).await {
                Ok(true) => {
                    observed = true;
                    break;
                }
                Ok(false) => {}
                Err(error) => {
                    return Err(format!(
                        "restarted {expected} (PID {new_pid}) but it failed: {error}"
                    ));
                }
            }
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        if let Err(error) = preparation {
            return Err(format!(
                "{error}; restarted {expected} (PID {new_pid}); check startup feedback"
            ));
        }
        if cancelled {
            return Err(format!(
                "control released; restarted commissioning (PID {new_pid})"
            ));
        }
        Ok(
            json!({"accepted":true,"mode":expected,"pid":new_pid,"mode_observed":observed,"message":if complete {"标定完整性校验及运动许可已保存；标定服务已重启，请核对回读"} else {"服务已重启；以启动进度和实际模式回读为准"}}),
        )
    }
}
