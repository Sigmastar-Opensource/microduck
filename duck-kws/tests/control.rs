#![cfg(unix)]
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Read, Write},
    os::unix::net::UnixListener,
    process::{Command, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

fn exercise(close_pipe: bool) {
    let path = std::env::temp_dir().join(format!(
        "kws-monitor-{}-{close_pipe}.sock",
        std::process::id()
    ));
    let listener = UnixListener::bind(&path).unwrap();
    let (tx, rx) = mpsc::channel();
    let server = thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let mut stream = BufReader::new(stream);
        loop {
            let mut line = String::new();
            if stream.read_line(&mut line).unwrap() == 0 {
                break;
            }
            let req: Value = serde_json::from_str(&line).unwrap();
            let method = req["method"].as_str().unwrap().to_owned();
            assert!(["hello", "robot.head", "robot.stop"].contains(&method.as_str()));
            if let Some(id) = req.get("id") {
                writeln!(
                    stream.get_mut(),
                    "{}",
                    json!({"jsonrpc":"2.0","id":id,"result":{"accepted":true}})
                )
                .unwrap();
            }
            if method == "robot.head" {
                for axis in ["neck_pitch", "head_pitch", "head_yaw", "head_roll"] {
                    assert_eq!(req["params"][axis].as_f64(), Some(0.));
                }
            }
            tx.send(method.clone()).unwrap();
            if method == "robot.stop" {
                break;
            }
        }
    });
    let mut child = Command::new(env!("CARGO_BIN_EXE_duck-kws"))
        .args(["monitor", "--socket"])
        .arg(&path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .unwrap();
    let mut ready = [0];
    child.stdout.take().unwrap().read_exact(&mut ready).unwrap();
    assert_eq!(ready, *b"R");
    assert_eq!(rx.recv_timeout(Duration::from_secs(2)).unwrap(), "hello");
    let started = Instant::now();
    if close_pipe {
        drop(child.stdin.take());
    }
    // With the pipe open, an alive but stalled parent must also be cleaned up.
    assert_eq!(
        rx.recv_timeout(Duration::from_secs(2)).unwrap(),
        "robot.head"
    );
    assert_eq!(
        rx.recv_timeout(Duration::from_secs(2)).unwrap(),
        "robot.stop"
    );
    assert!(started.elapsed() < Duration::from_secs(2));
    assert!(child.wait().unwrap().success());
    server.join().unwrap();
    std::fs::remove_file(path).unwrap();
}
#[test]
fn parent_exit_clears_latched_motion_through_existing_protocol() {
    exercise(true);
}
#[test]
fn stalled_parent_expires_even_with_heartbeat_pipe_open() {
    exercise(false);
}

#[test]
fn config_and_vocabulary_validate_without_sdk_or_robot() {
    let out = Command::new(env!("CARGO_BIN_EXE_duck-kws"))
        .args([
            "--config",
            "../deploy/d2/kws.toml",
            "--model-dir",
            "models",
            "--check",
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let event: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(event["wake_word"], "小鸭");
    assert_eq!(event["command_window_ms"], 5000);
    assert_eq!(event["bindings"], 25);
}
