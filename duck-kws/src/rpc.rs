//! One bounded JSON-RPC connection. An ambiguous write is never retried.
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Read, Write},
    os::unix::net::UnixStream,
    path::Path,
    time::Duration,
};

pub struct Robot {
    stream: BufReader<UnixStream>,
    next_id: u64,
}
impl Robot {
    pub fn connect(path: &Path) -> Result<Self> {
        let stream =
            UnixStream::connect(path).with_context(|| format!("connect {}", path.display()))?;
        stream.set_read_timeout(Some(Duration::from_millis(600)))?;
        stream.set_write_timeout(Some(Duration::from_millis(600)))?;
        let mut client = Self {
            stream: BufReader::new(stream),
            next_id: 0,
        };
        client.call("hello", json!({"api_version": duck_ipc_proto::API_VERSION}))?;
        Ok(client)
    }
    fn write(&mut self, value: &Value) -> Result<()> {
        serde_json::to_writer(self.stream.get_mut(), value)?;
        self.stream.get_mut().write_all(b"\n")?;
        Ok(())
    }
    pub fn call(&mut self, method: &str, params: Value) -> Result<Value> {
        self.next_id += 1;
        let id = self.next_id;
        self.write(&json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}))?;
        let mut line = String::new();
        self.stream
            .by_ref()
            .take(1024 * 1024)
            .read_line(&mut line)?;
        ensure!(line.ends_with('\n'), "truncated or oversized RPC response");
        let response: Value = serde_json::from_str(&line)?;
        ensure!(response["id"] == id, "unexpected RPC response ID");
        ensure!(
            response.get("error").is_none(),
            "{method}: {}",
            response["error"]
        );
        let result = response
            .get("result")
            .context("missing RPC result")?
            .clone();
        ensure!(
            result.get("accepted").and_then(Value::as_bool) != Some(false),
            "{method}: {}",
            result["reason"]
        );
        Ok(result)
    }
    pub fn intent(&mut self, method: &str, params: Value) -> Result<Value> {
        let result = self.call(method, params)?;
        ensure!(
            result["accepted"] == true,
            "{method}: missing acceptance receipt"
        );
        Ok(result)
    }
    pub fn state(&mut self) -> Result<duck_ipc_proto::RobotState> {
        let mut line = String::new();
        self.stream
            .by_ref()
            .take(1024 * 1024)
            .read_line(&mut line)?;
        ensure!(line.ends_with('\n'), "truncated state frame");
        let value: Value = serde_json::from_str(&line)?;
        ensure!(value["method"] == "robot.state", "unexpected state frame");
        Ok(serde_json::from_value(value["params"].clone())?)
    }
    pub fn notify(&mut self, method: &str, params: Value) -> Result<()> {
        self.write(&json!({"jsonrpc":"2.0","method":method,"params":params}))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{os::unix::net::UnixListener, thread};
    #[test]
    fn refusal_and_ambiguous_disconnect_are_not_replayed() {
        let path = std::env::temp_dir().join(format!("duck-kws-rpc-{}", std::process::id()));
        let listener = UnixListener::bind(&path).unwrap();
        let server = thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut stream = BufReader::new(stream);
            for refused in [false, true] {
                let mut line = String::new();
                stream.read_line(&mut line).unwrap();
                let req: Value = serde_json::from_str(&line).unwrap();
                writeln!(stream.get_mut(), "{}", json!({"jsonrpc":"2.0","id":req["id"],"result":{"accepted":!refused,"reason":"busy"}})).unwrap();
            }
            let mut line = String::new();
            stream.read_line(&mut line).unwrap();
            assert!(line.contains("robot.do"));
            // Drop after reading: the caller cannot know if the robot acted.
        });
        let mut robot = Robot::connect(&path).unwrap();
        assert!(
            robot
                .call("robot.do", json!({"skill":"roulade"}))
                .unwrap_err()
                .to_string()
                .contains("busy")
        );
        assert!(robot.call("robot.do", json!({"skill":"roulade"})).is_err());
        server.join().unwrap();
        std::fs::remove_file(path).unwrap();
    }
}
