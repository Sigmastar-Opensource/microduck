#![cfg(unix)]
use crate::{
    Action, Binding, VoiceConfig,
    executor::{Work, Worker},
};
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    os::unix::net::UnixListener,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};

fn state(policy: &str) -> Value {
    json!({"jsonrpc":"2.0","method":"robot.state","params":{
        "t":0.,"move":{"requested":[0.,0.,0.],"applied":[0.,0.,0.]},"head":[0.,0.,0.,0.],
        "policy":policy,"safety":{"fallen":false,"limp":false},"loop":{"hz":50.,"missed":0},
        "joints":[],"targets":[]}})
}
fn exercise(cancel: bool) {
    let path = std::env::temp_dir().join(format!("kws-exec-{}-{cancel}.sock", std::process::id()));
    let listener = UnixListener::bind(&path).unwrap();
    listener.set_nonblocking(true).unwrap();
    let running = Arc::new(AtomicBool::new(true));
    let active = Arc::new(AtomicBool::new(false));
    let (tx, rx) = mpsc::channel();
    let server_running = running.clone();
    let server_active = active.clone();
    let server = thread::spawn(move || {
        let mut clients = vec![];
        while server_running.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((stream, _)) => {
                    let active = server_active.clone();
                    let tx = tx.clone();
                    clients.push(thread::spawn(move || {
                        stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
                        let mut stream=BufReader::new(stream);
                        loop {
                            let mut line=String::new();
                            match stream.read_line(&mut line) {Ok(0)|Err(_)=>break,_=>()}
                            let req:Value=serde_json::from_str(&line).unwrap();
                            let method=req["method"].as_str().unwrap();
                            let result=match method {
                                "hello"=>json!({}),
                                "robot.policies"=>json!({"enabled":true,"mode":"walk","homed":true,"sitting":false}),
                                "robot.safeToRestart"=>panic!("voice actions must not use the restart gate"),
                                "robot.skills"=>json!({"skills":[{"name":"roulade"}],"built_in":["ground_pick","sit_toggle"]}),
                                "robot.do"=>{assert_eq!(req["params"]["skill"],"roulade"); active.store(true,Ordering::SeqCst); tx.send("dispatched").unwrap(); json!({"accepted":true})},
                                "robot.stop"=>{let _=tx.send("stopped");json!({"accepted":true})},
                                "robot.subscribe"=>json!({}),
                                other=>panic!("unexpected route {other}"),
                            };
                            writeln!(stream.get_mut(),"{}",json!({"jsonrpc":"2.0","id":req["id"],"result":result})).unwrap();
                            if method=="robot.subscribe" {
                                let mut disconnected = false;
                                while !active.load(Ordering::SeqCst) {
                                    if writeln!(stream.get_mut(),"{}",state("walk")).is_err() {disconnected = true; break;}
                                    thread::sleep(Duration::from_millis(5));
                                }
                                if disconnected { break; }
                                let policies=if cancel {vec!["roulade";40]} else {vec!["roulade","roulade:unwind","walk"]};
                                for policy in policies {
                                    if writeln!(stream.get_mut(),"{}",state(policy)).is_err() {break;}
                                    thread::sleep(Duration::from_millis(20));
                                }
                                break;
                            }
                        }
                    }));
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(5))
                }
                Err(e) => panic!("{e}"),
            }
        }
        for client in clients {
            client.join().unwrap();
        }
    });
    let config = VoiceConfig {
        socket: path.clone(),
        ..VoiceConfig::default()
    };
    let worker = Worker::new(config);
    worker
        .submit(
            9,
            Work::Action(
                Binding {
                    keyword: "前滚翻".into(),
                    action: Action::Roulade,
                    skill: None,
                },
                String::new(),
            ),
        )
        .unwrap();
    assert_eq!(
        rx.recv_timeout(Duration::from_secs(3)).unwrap(),
        "dispatched"
    );
    if cancel {
        worker.cancel();
    }
    let done = worker.done.recv_timeout(Duration::from_secs(3)).unwrap();
    assert_eq!(done.session, 9);
    if cancel {
        assert!(done.result.unwrap_err().contains("cancelled"));
        assert_eq!(rx.recv_timeout(Duration::from_secs(3)).unwrap(), "stopped");
    } else {
        assert!(done.result.is_ok(), "{:?}", done.result);
        let phases: Vec<_> = worker
            .progress
            .try_iter()
            .map(|(_, phase, _)| phase)
            .collect();
        assert!(phases.iter().any(|s| s == "accepted"));
        assert!(phases.iter().any(|s| s == "started"));
    }
    drop(worker);
    running.store(false, Ordering::SeqCst);
    server.join().unwrap();
    std::fs::remove_file(path).unwrap();
}
#[test]
fn skill_requires_observed_start_and_return_before_completion() {
    exercise(false);
}
#[test]
fn cancellation_uses_existing_stop_route_without_replaying_skill() {
    exercise(true);
}
