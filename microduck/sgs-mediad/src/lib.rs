//! The fan-out between the encoder and HTTP clients.
//!
//! [`sgs_mi::media::Camera`] produces one JPEG at a time. This module keeps only the latest one
//! and wakes every listener when it changes, so a slow client skips frames rather than queueing
//! them and falling behind.
//!
//! The HTTP server is deliberately `std::net` and not a framework: a single `multipart/
//! x-mixed-replace` endpoint is a loop that writes a header and a frame, and a dependency or an
//! async runtime would be more binary, not less code.

mod camera;

use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

pub use camera::Capture;

/// The boundary written into the response `Content-Type` and in front of every part.
pub const BOUNDARY: &str = "boundarydonotcross";
/// Enough for a browser plus a few watchers on a LAN; the rest get `503`.
const MAX_CLIENTS: usize = 8;
/// How long a listener waits for the next generation before checking whether it should stop.
const WAIT_TIMEOUT: Duration = Duration::from_millis(500);

/// What [`Latest::wait`] saw.
pub enum Next {
    Frame(Vec<u8>, u64),
    Timeout,
    Closed,
}

#[derive(Default)]
struct State {
    jpeg: Vec<u8>,
    generation: u64,
    closed: bool,
}

#[derive(Clone, Default)]
pub struct Latest(Arc<Inner>);

#[derive(Default)]
struct Inner {
    state: Mutex<State>,
    arrived: Condvar,
}

impl Latest {
    pub fn publish(&self, jpeg: Vec<u8>) {
        let mut state = self.0.state.lock().expect("latest lock");
        if state.closed {
            return;
        }
        state.jpeg = jpeg;
        state.generation = state.generation.wrapping_add(1);
        self.0.arrived.notify_all();
    }

    pub fn current(&self) -> Option<Vec<u8>> {
        let state = self.0.state.lock().expect("latest lock");
        (!state.jpeg.is_empty()).then(|| state.jpeg.clone())
    }

    /// Blocks until the frame is newer than `seen`, the timeout elapses, or the stream is closed.
    pub fn wait(&self, seen: u64, timeout: Duration) -> Next {
        let state = self.0.state.lock().expect("latest lock");
        let (state, _) = self
            .0
            .arrived
            .wait_timeout_while(state, timeout, |s| !s.closed && s.generation == seen)
            .expect("latest lock");
        if state.closed {
            Next::Closed
        } else if state.generation == seen {
            Next::Timeout
        } else {
            Next::Frame(state.jpeg.clone(), state.generation)
        }
    }

    pub fn close(&self) {
        let mut state = self.0.state.lock().expect("latest lock");
        state.closed = true;
        self.0.arrived.notify_all();
    }

    pub fn closed(&self) -> bool {
        self.0.state.lock().expect("latest lock").closed
    }
}

/// A bound listener served on a worker thread. Dropping it stops accepting.
pub struct Server {
    stop: Arc<AtomicBool>,
    join: Option<JoinHandle<()>>,
    local: SocketAddr,
}

impl Server {
    pub fn start(listener: TcpListener, latest: Latest) -> std::io::Result<Self> {
        listener.set_nonblocking(true)?;
        let local = listener.local_addr()?;
        let stop = Arc::new(AtomicBool::new(false));
        let clients = Arc::new(AtomicUsize::new(0));
        let stopping = Arc::clone(&stop);
        let join = thread::Builder::new()
            .name("sgs-mediad-http".into())
            .spawn(move || {
                while !stopping.load(Ordering::Acquire) {
                    match listener.accept() {
                        Ok((stream, _)) => {
                            if clients.fetch_add(1, Ordering::AcqRel) >= MAX_CLIENTS {
                                clients.fetch_sub(1, Ordering::AcqRel);
                                let _ = refuse(stream);
                                continue;
                            }
                            let latest = latest.clone();
                            let clients = Arc::clone(&clients);
                            let stop = Arc::clone(&stopping);
                            let _ = thread::Builder::new()
                                .name("sgs-mediad-client".into())
                                .spawn(move || {
                                    let _ = serve_client(stream, &latest, &stop);
                                    clients.fetch_sub(1, Ordering::AcqRel);
                                });
                        }
                        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                            thread::sleep(Duration::from_millis(20));
                        }
                        Err(_) => thread::sleep(Duration::from_millis(100)),
                    }
                }
            })?;
        Ok(Self {
            stop,
            join: Some(join),
            local,
        })
    }

    pub fn local_addr(&self) -> SocketAddr {
        self.local
    }

    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop();
    }
}

fn refuse(mut stream: TcpStream) -> std::io::Result<()> {
    stream.write_all(
        b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
    )
}

/// One connection: only `GET /` streams; anything else is a `404`.
fn serve_client(mut stream: TcpStream, latest: &Latest, stop: &AtomicBool) -> std::io::Result<()> {
    let _ = stream.set_nodelay(true);
    let mut request = String::new();
    {
        let mut reader = BufReader::new(stream.try_clone()?);
        reader.read_line(&mut request)?;
    }
    let mut parts = request.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("");
    if method != "GET" || path != "/" {
        return stream.write_all(
            b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        );
    }

    stream.write_all(
        format!(
            "HTTP/1.1 200 OK\r\n\
             Content-Type: multipart/x-mixed-replace; boundary={BOUNDARY}\r\n\
             Cache-Control: no-cache, no-store, must-revalidate\r\n\
             Pragma: no-cache\r\n\
             Connection: close\r\n\r\n"
        )
        .as_bytes(),
    )?;
    stream.flush()?;

    let mut seen = 0u64;
    while !stop.load(Ordering::Acquire) {
        match latest.wait(seen, WAIT_TIMEOUT) {
            Next::Frame(jpeg, id) => {
                seen = id;
                let header = format!(
                    "--{BOUNDARY}\r\nContent-Type: image/jpeg\r\nContent-Length: {}\r\n\r\n",
                    jpeg.len()
                );
                if stream.write_all(header.as_bytes()).is_err()
                    || stream.write_all(&jpeg).is_err()
                    || stream.write_all(b"\r\n").is_err()
                    || stream.flush().is_err()
                {
                    break;
                }
            }
            Next::Timeout => {}
            Next::Closed => break,
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn multipart_header_names_the_frame_length() {
        let jpeg = [0xff, 0xd8, 0xff, 0xd9];
        let header = format!(
            "--{BOUNDARY}\r\nContent-Type: image/jpeg\r\nContent-Length: {}\r\n\r\n",
            jpeg.len()
        );
        assert_eq!(
            header,
            "--boundarydonotcross\r\nContent-Type: image/jpeg\r\nContent-Length: 4\r\n\r\n"
        );
    }

    #[test]
    fn wait_sees_the_next_generation_and_times_out_otherwise() {
        let latest = Latest::default();
        assert!(matches!(
            latest.wait(0, Duration::from_millis(10)),
            Next::Timeout
        ));
        latest.publish(vec![1, 2, 3]);
        match latest.wait(0, Duration::from_millis(50)) {
            Next::Frame(bytes, id) => {
                assert_eq!(bytes, vec![1, 2, 3]);
                assert_eq!(id, 1);
            }
            _ => panic!("the published frame must be delivered"),
        }
        // A reader that already saw generation 1 waits for the *next* one, then times out.
        assert!(matches!(
            latest.wait(1, Duration::from_millis(10)),
            Next::Timeout
        ));
    }

    #[test]
    fn close_wakes_waiters() {
        let latest = Latest::default();
        let waiting = latest.clone();
        let task = thread::spawn(move || waiting.wait(0, Duration::from_secs(5)));
        thread::sleep(Duration::from_millis(20));
        latest.close();
        assert!(matches!(task.join().unwrap(), Next::Closed));
        assert!(latest.closed());
        assert!(latest.current().is_none());
    }

    #[test]
    fn a_slow_client_skips_to_the_latest_frame() {
        let latest = Latest::default();
        for n in 0..4 {
            latest.publish(vec![n as u8]);
        }
        match latest.wait(0, Duration::from_millis(50)) {
            Next::Frame(bytes, id) => {
                assert_eq!(bytes, vec![3]);
                assert_eq!(id, 4);
            }
            _ => panic!("a client that missed frames must get the latest one"),
        }
    }

    #[test]
    fn get_root_streams_multipart_and_other_paths_are_refused() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let latest = Latest::default();
        let mut server = Server::start(listener, latest.clone()).unwrap();
        latest.publish(vec![0xff, 0xd8, 0xff, 0xd9]);

        let mut stream = TcpStream::connect(addr).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        stream
            .write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .unwrap();
        let mut response = Vec::new();
        // Read until the first complete JPEG body; a fixed read would race the header writes.
        let mut chunk = [0u8; 256];
        while !response.windows(2).any(|w| w == [0xff, 0xd9]) {
            match stream.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => response.extend_from_slice(&chunk[..n]),
                Err(_) => break,
            }
        }
        let text = String::from_utf8_lossy(&response);
        assert!(text.contains("200 OK"), "{text}");
        assert!(text.contains("multipart/x-mixed-replace; boundary=boundarydonotcross"));
        assert!(response.windows(4).any(|w| w == [0xff, 0xd8, 0xff, 0xd9]));

        let mut stream = TcpStream::connect(addr).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        stream
            .write_all(b"GET /snapshot HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .unwrap();
        let mut buf = [0u8; 64];
        let n = stream.read(&mut buf).unwrap();
        assert!(String::from_utf8_lossy(&buf[..n]).contains("404 Not Found"));

        latest.close();
        server.stop();
    }
}
