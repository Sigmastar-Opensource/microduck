//! D2 BSP Wi-Fi. The vendor socket acknowledges receipt. The command result is
//! printed on the supplicant's terminal, which we consume privately.
use crate::net::{Net, NetResult};
use duck_ipc_proto as proto;
use proto::{ConnectFailure, ConnectResult, NetConnectParams, NetState, Network};
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::net::Ipv4Addr;
use std::os::fd::FromRawFd;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;
use tokio::process::{Child, Command};
use tokio::sync::{Mutex, RwLock, mpsc, watch};
use tokio::time::{Instant, sleep, timeout, timeout_at};

mod mdns;

const AP_IP: Ipv4Addr = Ipv4Addr::new(192, 168, 43, 1);
const JOIN: Duration = Duration::from_secs(20);
const COMMAND: Duration = Duration::from_secs(3);
const RADIO_SETTLE: Duration = Duration::from_secs(5);
const MODE_READY: Duration = Duration::from_secs(15);
const BSP: &str = "/customer/sample_code/bin/wifi/Sstar_iot_supplicant";
const BSP_DIR: &str = "/customer/sample_code/bin/wifi";
const AP_SSID: &str = "duck-sigmastar";
const AP_KEY: &str = "12345678";

pub struct D2Net {
    inner: Arc<Inner>,
}

struct Inner {
    dir: PathBuf,
    run: PathBuf,
    ap_ssid: String,
    ap_key: String,
    radio: Mutex<Option<Radio>>,
    view: RwLock<View>,
    station_ip: watch::Sender<Option<Ipv4Addr>>,
}

#[derive(Default)]
struct View {
    ap: bool,
    pending: bool,
    last: Option<ConnectResult>,
    station: Option<(String, Ipv4Addr)>,
    scan: Vec<Network>,
}

struct Radio {
    socket: PathBuf,
    _supplicant: Child,
    output: mpsc::Receiver<String>,
    dhcp: Option<Child>,
    auth_failed: bool,
}

impl Radio {
    fn start(_dir: &Path) -> NetResult<Self> {
        // The BSP supplicant creates server_socket in its working directory.
        let socket = Path::new(BSP_DIR).join("server_socket");
        let _ = std::fs::remove_file(&socket);
        // Line-buffer vendor stdout without depending on libutil, absent on D2.
        let flags = libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC;
        let terminal_error = || {
            format!(
                "cannot open supplicant terminal: {}",
                std::io::Error::last_os_error()
            )
        };
        let fd = unsafe { libc::posix_openpt(flags) };
        if fd < 0 {
            return Err(terminal_error());
        }
        let master = unsafe { File::from_raw_fd(fd) };
        if unsafe { libc::grantpt(fd) } < 0 || unsafe { libc::unlockpt(fd) } < 0 {
            return Err(terminal_error());
        }
        let slave_fd = unsafe { libc::ioctl(fd, libc::TIOCGPTPEER, flags) };
        if slave_fd < 0 {
            return Err(terminal_error());
        }
        let slave = unsafe { File::from_raw_fd(slave_fd) };
        let supplicant = Command::new(BSP)
            .current_dir(BSP_DIR)
            .stdin(Stdio::null())
            .stdout(slave)
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .map_err(|e| format!("cannot start D2 supplicant: {e}"))?;
        let (sender, output) = mpsc::channel(256);
        std::thread::spawn(move || {
            for line in BufReader::new(master).split(b'\n').map_while(Result::ok) {
                let line = String::from_utf8_lossy(&line);
                if sender
                    .blocking_send(line.trim_end_matches('\r').to_owned())
                    .is_err()
                {
                    break;
                }
            }
        });
        Ok(Self {
            socket,
            _supplicant: supplicant,
            output,
            dhcp: None,
            auth_failed: false,
        })
    }

    fn event(&mut self, line: &str) {
        if line == "[CONN] Join auth fail" {
            self.auth_failed = true;
        }
    }

    async fn command(&mut self, command: &str) -> NetResult<Vec<String>> {
        while let Ok(line) = self.output.try_recv() {
            self.event(&line);
        }
        let result = timeout(COMMAND, async {
            let mut socket = UnixStream::connect(&self.socket)
                .await
                .map_err(|_| "D2 supplicant socket unavailable")?;
            let mut request = command.as_bytes().to_vec();
            request.push(0);
            socket
                .write_all(&request)
                .await
                .map_err(|_| "D2 supplicant write failed")?;
            let mut ack = [0; 3];
            socket
                .read_exact(&mut ack)
                .await
                .map_err(|_| "D2 supplicant acknowledgement missing")?;
            if &ack != b"OK\0" {
                return Err("invalid D2 supplicant acknowledgement");
            }
            let mut started = false;
            let mut lines = Vec::new();
            while let Some(line) = self.output.recv().await {
                self.event(&line);
                if let Some(echo) = line.strip_prefix("cmd_line: ") {
                    started = echo == command;
                } else if started {
                    match line.as_str() {
                        "OK" => return Ok(lines),
                        "FAIL" => return Err("D2 supplicant rejected command"),
                        _ if lines.len() < 512 => lines.push(line),
                        _ => {}
                    }
                }
            }
            Err("D2 supplicant exited")
        })
        .await;
        result
            .map_err(|_| "D2 supplicant command timed out".to_owned())?
            .map_err(str::to_owned)
    }

    async fn stop_dhcp(&mut self) {
        if let Some(mut dhcp) = self.dhcp.take() {
            let _ = dhcp.kill().await;
        }
    }

    async fn ready(&mut self) -> NetResult<()> {
        let deadline = Instant::now() + Duration::from_secs(8);
        // The BSP needs time to initialize the radio even if the command socket already exists.
        sleep(RADIO_SETTLE).await;
        while !self.socket.exists() && Instant::now() < deadline {
            sleep(Duration::from_millis(100)).await;
        }
        self.command("status").await?;
        Ok(())
    }
}

fn field<'a>(lines: &'a [String], key: &str) -> Option<&'a str> {
    lines.iter().find_map(|line| {
        let (name, value) = line.split_once('=')?;
        (name == key).then_some(value)
    })
}

fn ipv4_on_wlan(ip: Ipv4Addr) -> bool {
    let mut list = std::ptr::null_mut();
    if unsafe { libc::getifaddrs(&mut list) } != 0 {
        return false;
    }
    let mut next = list;
    let mut found = false;
    while !next.is_null() {
        let item = unsafe { &*next };
        if !item.ifa_addr.is_null()
            && unsafe { (*item.ifa_addr).sa_family as i32 } == libc::AF_INET
            && unsafe { std::ffi::CStr::from_ptr(item.ifa_name) }.to_bytes() == b"wlan0"
        {
            let addr = unsafe { &*item.ifa_addr.cast::<libc::sockaddr_in>() };
            found |= addr.sin_addr.s_addr.to_ne_bytes() == ip.octets();
        }
        next = item.ifa_next;
    }
    unsafe { libc::freeifaddrs(list) };
    found
}

fn validate(params: &NetConnectParams) -> NetResult<()> {
    let safe = |s: &str| !s.contains('"') && !s.chars().any(char::is_control);
    if params.ssid.is_empty() || params.ssid.len() > 32 || !safe(&params.ssid) {
        return Err("SSID must be 1–32 bytes without quotes or control characters".into());
    }
    if !params
        .psk
        .as_ref()
        .is_some_and(|key| (8..=63).contains(&key.len()) && safe(key) && key.is_ascii())
    {
        return Err("D2 requires a WPA2 password of 8–63 ASCII characters without quotes or control characters".into());
    }
    Ok(())
}

fn write_private(path: &Path, data: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension("tmp");
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&tmp)?;
    let result = (|| {
        file.write_all(data)?;
        file.sync_all()?;
        fs::rename(&tmp, path)?;
        File::open(path.parent().unwrap())?.sync_all()
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

fn failed(reason: ConnectFailure, detail: impl Into<String>) -> ConnectResult {
    ConnectResult::Failed {
        reason,
        detail: Some(detail.into()),
    }
}

impl D2Net {
    pub fn start(dir: PathBuf, run: PathBuf) -> NetResult<Self> {
        for path in [&dir, &run] {
            fs::create_dir_all(path)
                .and_then(|()| fs::set_permissions(path, fs::Permissions::from_mode(0o700)))
                .map_err(|e| format!("cannot initialize D2 Wi-Fi directories: {e}"))?;
        }
        let (station_ip, station_updates) = watch::channel(None);
        let inner = Arc::new(Inner {
            dir,
            run,
            ap_ssid: AP_SSID.into(),
            ap_key: AP_KEY.into(),
            radio: Mutex::new(None),
            view: RwLock::new(View {
                pending: true,
                ..View::default()
            }),
            station_ip,
        });
        tokio::spawn(mdns::run(station_updates));
        tokio::spawn(Arc::clone(&inner).supervise());
        Ok(Self { inner })
    }
}

impl Inner {
    fn set_station(&self, view: &mut View, station: Option<(String, Ipv4Addr)>) {
        let ip = station.as_ref().map(|(_, ip)| *ip);
        view.station = station;
        self.station_ip.send_if_modified(|current| {
            let changed = *current != ip;
            *current = ip;
            changed
        });
    }

    fn saved(&self) -> Option<NetConnectParams> {
        let params = serde_json::from_slice(&fs::read(self.dir.join("station.json")).ok()?).ok()?;
        validate(&params).ok()?;
        Some(params)
    }

    async fn supervise(self: Arc<Self>) {
        let mut boot = true;
        loop {
            {
                let mut slot = self.radio.lock().await;
                let had_radio = slot.is_some();
                let healthy = match slot.as_mut() {
                    Some(radio) => match radio.command("status").await {
                        Ok(status) => {
                            let mut view = self.view.write().await;
                            if view.ap {
                                field(&status, "wifi_mode") == Some("AP")
                                    && ipv4_on_wlan(AP_IP)
                                    && radio
                                        .dhcp
                                        .as_mut()
                                        .is_some_and(|dhcp| matches!(dhcp.try_wait(), Ok(None)))
                            } else {
                                self.set_station(&mut view, station(&status));
                                true
                            }
                        }
                        Err(_) => false,
                    },
                    None => false,
                };
                if !healthy {
                    if let Some(mut old) = slot.take() {
                        old.stop_dhcp().await;
                        let _ = old._supplicant.kill().await;
                    }
                    let mut view = self.view.write().await;
                    view.ap = false;
                    self.set_station(&mut view, None);
                    view.pending = true;
                    drop(view);
                    if had_radio {
                        tracing::warn!("recovering the D2 Wi-Fi stack");
                    }
                    match self.initialize(boot).await {
                        Ok(radio) => {
                            *slot = Some(radio);
                            boot = false;
                        }
                        Err(e) => tracing::warn!(error = %e, "D2 Wi-Fi initialization failed"),
                    }
                    self.view.write().await.pending = false;
                }
            }
            sleep(Duration::from_secs(3)).await;
        }
    }

    async fn initialize(&self, boot: bool) -> NetResult<Radio> {
        let mut radio = Radio::start(&self.run)?;
        radio.ready().await?;
        if let Some(params) = self.saved() {
            let result = self.join(&mut radio, &params).await;
            let connected = matches!(result, ConnectResult::Connected { .. });
            self.view.write().await.last = Some(result);
            if connected {
                return Ok(radio);
            }
            self.start_ap(&mut radio).await?;
            return Ok(radio);
        }
        // Scan before opening the hotspot. D2 rejects active scans in AP mode.
        let _ = radio.command("auto_reconn 0").await;
        if boot && radio.command("wifi_mode STA").await.is_ok() {
            let _ = self.refresh(&mut radio).await;
        }
        self.start_ap(&mut radio).await?;
        Ok(radio)
    }

    async fn start_ap(&self, radio: &mut Radio) -> NetResult<()> {
        {
            let mut view = self.view.write().await;
            self.set_station(&mut view, None);
        }
        radio.stop_dhcp().await;
        radio.command("wifi_mode AP").await?;
        radio
            .command(&format!("set_ap_cfg ssid \"{}\"", self.ap_ssid))
            .await?;
        radio
            .command(&format!("set_ap_cfg key \"{}\"", self.ap_key))
            .await?;
        radio.command("set_ap_cfg key_mgmt WPA2").await?;
        radio.command("enable_ap_cfg").await?;
        let deadline = Instant::now() + MODE_READY;
        loop {
            let status = timeout_at(deadline, radio.command("status"))
                .await
                .map_err(|_| "D2 AP did not acquire its local address")??;
            if field(&status, "wifi_mode") == Some("AP")
                && field(&status, "wpa_state") == Some("ACTIVE")
                && ipv4_on_wlan(AP_IP)
            {
                break;
            }
            sleep(Duration::from_millis(150)).await;
        }
        let config = self.run.join("udhcpd.conf");
        fs::write(&config, format!("interface wlan0\nstart 192.168.43.20\nend 192.168.43.99\nopt subnet 255.255.255.0\nopt router {AP_IP}\nopt lease 600\nlease_file {}/leases\npidfile {}/udhcpd.pid\n", self.run.display(), self.run.display())).map_err(|e| e.to_string())?;
        let mut child = Command::new("busybox")
            .args(["udhcpd", "-f"])
            .arg(config)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .map_err(|e| format!("cannot start AP DHCP: {e}"))?;
        sleep(Duration::from_millis(100)).await;
        if child.try_wait().map_err(|e| e.to_string())?.is_some() {
            return Err("AP DHCP exited during startup".into());
        }
        radio.dhcp = Some(child);
        let mut view = self.view.write().await;
        view.ap = true;
        tracing::info!(ssid = %self.ap_ssid, ip = %AP_IP, "D2 setup hotspot ready");
        Ok(())
    }

    async fn prepare_sta(&self, radio: &mut Radio, params: &NetConnectParams) -> NetResult<()> {
        radio.stop_dhcp().await;
        let mut view = self.view.write().await;
        view.ap = false;
        self.set_station(&mut view, None);
        drop(view);
        radio.command("auto_reconn 0").await?;
        radio.command("clear_network").await?;
        // The vendor tokenizer supports quoted values. validate() rejects quotes and controls.
        radio
            .command(&format!("set_network ssid \"{}\"", params.ssid))
            .await?;
        radio
            .command(&format!(
                "set_network key \"{}\"",
                params.psk.as_deref().unwrap()
            ))
            .await?;
        radio.command("set_network key_mgmt WPA2").await?;
        radio.command("wifi_mode STA").await?;
        // Clear any stale address left by the previous activation before accepting a new one.
        let status = timeout(
            COMMAND,
            Command::new("ip")
                .args(["-4", "addr", "flush", "dev", "wlan0"])
                .kill_on_drop(true)
                .status(),
        )
        .await
        .map_err(|_| "D2 address reset timed out")?
        .map_err(|_| "D2 address reset could not start")?;
        if !status.success() {
            return Err("D2 address reset failed".into());
        }
        Ok(())
    }

    async fn join(&self, radio: &mut Radio, params: &NetConnectParams) -> ConnectResult {
        if let Err(e) = self.prepare_sta(radio, params).await {
            return failed(ConnectFailure::Other, e);
        }
        radio.auth_failed = false;
        tracing::info!(ssid = %params.ssid, "starting D2 Wi-Fi connection");
        if let Err(e) = radio.command("enable_network").await {
            return failed(ConnectFailure::Other, e);
        }
        let deadline = Instant::now() + JOIN;
        let result = timeout_at(deadline, async {
            // Let association and DHCP start before the first status request.
            sleep(RADIO_SETTLE).await;
            loop {
                let status = radio.command("status").await?;
                if let Some((ssid, ip)) = station(&status).filter(|(ssid, _)| ssid == &params.ssid)
                {
                    let mut view = self.view.write().await;
                    self.set_station(&mut view, Some((ssid.clone(), ip)));
                    return Ok::<_, String>(ConnectResult::Connected {
                        ssid,
                        ip4: Some(ip.to_string()),
                    });
                }
                if radio.auth_failed {
                    return Ok(failed(
                        ConnectFailure::BadKey,
                        "Wi-Fi authentication failed",
                    ));
                }
                sleep(Duration::from_millis(250)).await;
            }
        })
        .await;
        match result {
            Ok(Ok(result)) => result,
            Ok(Err(e)) => failed(ConnectFailure::Other, e),
            Err(_) => failed(
                ConnectFailure::Timeout,
                "Wi-Fi association or DHCP timed out after 20 seconds",
            ),
        }
    }

    async fn refresh(&self, radio: &mut Radio) -> NetResult<()> {
        radio.command("scan").await?;
        sleep(Duration::from_secs(2)).await;
        let output = radio.command("scan_results").await?;
        let saved = self.saved().map(|p| p.ssid);
        self.view.write().await.scan = parse_scan(&output, saved.as_deref());
        Ok(())
    }

    async fn attempt(&self, radio: &mut Radio, params: &NetConnectParams) -> (ConnectResult, bool) {
        let mut result = self.join(radio, params).await;
        if matches!(result, ConnectResult::Connected { .. }) {
            let data = serde_json::to_vec(params).expect("serializable Wi-Fi parameters");
            if let Err(e) = write_private(&self.dir.join("station.json"), &data) {
                tracing::warn!(error = %e, "could not persist D2 Wi-Fi profile");
                result = failed(
                    ConnectFailure::Other,
                    "Wi-Fi connected but the profile could not be saved",
                );
            }
        }
        let mut healthy = true;
        if matches!(result, ConnectResult::Failed { .. }) {
            tracing::info!("recovering D2 setup hotspot after failed connection");
            if let Err(e) = self.start_ap(radio).await {
                tracing::warn!(error = %e, "could not restore D2 setup hotspot");
                healthy = false;
            }
        }
        let mut view = self.view.write().await;
        view.last = Some(result.clone());
        view.pending = false;
        if !healthy {
            self.set_station(&mut view, None);
        }
        (result, healthy)
    }

    async fn submit(
        self: &Arc<Self>,
        params: NetConnectParams,
        from_ap: bool,
    ) -> NetResult<tokio::task::JoinHandle<ConnectResult>> {
        validate(&params)?;
        let slot = self
            .radio
            .try_lock()
            .map_err(|_| "Wi-Fi operation in progress")?;
        // Reserve before acknowledging. The worker owns completion even if the HTTP client leaves.
        let mut view = self.view.write().await;
        if slot.is_none() || view.pending {
            return Err("Wi-Fi operation in progress or unavailable".into());
        }
        if from_ap && !view.ap {
            return Err("setup hotspot is not active".into());
        }
        view.pending = true;
        view.last = None;
        drop(view);
        drop(slot);
        let inner = Arc::clone(self);
        Ok(tokio::spawn(async move {
            let mut slot = inner.radio.lock().await;
            if from_ap {
                sleep(Duration::from_secs(1)).await;
            }
            let (result, healthy) = match slot.as_mut() {
                Some(radio) => inner.attempt(radio, &params).await,
                None => {
                    let result = failed(ConnectFailure::Other, "D2 Wi-Fi is unavailable");
                    let mut view = inner.view.write().await;
                    view.last = Some(result.clone());
                    view.pending = false;
                    (result, false)
                }
            };
            if !healthy && let Some(mut radio) = slot.take() {
                radio.stop_dhcp().await;
                let _ = radio._supplicant.kill().await;
            }
            result
        }))
    }
}

fn station(status: &[String]) -> Option<(String, Ipv4Addr)> {
    if field(status, "wifi_mode") != Some("STA") || field(status, "wpa_state") != Some("ACTIVE") {
        return None;
    }
    let ssid = field(status, "ssid")?.to_owned();
    let ip: Ipv4Addr = field(status, "ip_address")?.parse().ok()?;
    (!ip.is_unspecified() && ip != AP_IP && ipv4_on_wlan(ip)).then_some((ssid, ip))
}

fn parse_scan(lines: &[String], saved: Option<&str>) -> Vec<Network> {
    let mut networks = Vec::<Network>::new();
    for line in lines {
        let fields: Vec<_> = line.splitn(4, '\t').collect();
        let [bssid, _, _, ssid] = fields.as_slice() else {
            continue;
        };
        if bssid.len() != 17
            || !bssid.bytes().all(|b| b.is_ascii_hexdigit() || b == b':')
            || ssid.is_empty()
            || networks.iter().any(|known| known.ssid == *ssid)
        {
            continue;
        }
        // This firmware's scan output provides no usable security or signal information.
        networks.push(Network {
            ssid: (*ssid).to_owned(),
            security: proto::Security::WpaPsk,
            signal: 0,
            saved: saved == Some(*ssid),
        });
    }
    networks
}

#[async_trait::async_trait]
impl Net for D2Net {
    async fn status(&self) -> NetResult<proto::NetStatusResult> {
        let view = self.inner.view.read().await;
        let station = view.station.as_ref();
        Ok(proto::NetStatusResult {
            state: if view.pending {
                NetState::Connecting
            } else if station.is_some() {
                NetState::Connected
            } else if view.ap {
                NetState::Disconnected
            } else {
                NetState::Unavailable
            },
            ssid: station.map(|(ssid, _)| ssid.clone()),
            ip4: station.map(|(_, ip)| ip.to_string()),
            signal: None,
            ip6: None,
            mac: None,
            iface: Some("wlan0".into()),
            provisioning: Some(proto::ProvisioningStatus {
                hotspot_ssid: self.inner.ap_ssid.clone(),
                hotspot_ip: AP_IP,
                hotspot_active: view.ap,
                pending: view.pending,
                last_attempt: view.last.clone(),
            }),
        })
    }

    async fn scan(&self) -> NetResult<proto::NetScanResult> {
        if let Ok(mut radio) = self.inner.radio.try_lock()
            && !self.inner.view.read().await.ap
            && !self.inner.view.read().await.pending
            && let Some(radio) = radio.as_mut()
        {
            self.inner.refresh(radio).await?;
        }
        Ok(proto::NetScanResult {
            networks: self.inner.view.read().await.scan.clone(),
        })
    }

    async fn connect(&self, ssid: &str, psk: Option<&str>) -> NetResult<ConnectResult> {
        self.inner
            .submit(
                NetConnectParams {
                    ssid: ssid.into(),
                    psk: psk.map(str::to_owned),
                },
                false,
            )
            .await?
            .await
            .map_err(|_| "D2 Wi-Fi worker exited".into())
    }

    async fn forget(&self, ssid: &str) -> NetResult<proto::ForgetResult> {
        let mut slot = self
            .inner
            .radio
            .try_lock()
            .map_err(|_| "Wi-Fi operation in progress")?;
        if self.inner.view.read().await.pending {
            return Err("Wi-Fi operation in progress".into());
        }
        if !self.inner.saved().is_some_and(|p| p.ssid == ssid) {
            return Ok(proto::ForgetResult { removed: false });
        }
        if let Some(radio) = slot.as_mut() {
            self.inner.start_ap(radio).await?;
            radio.command("clear_network").await?;
        }
        fs::remove_file(self.inner.dir.join("station.json")).map_err(|e| e.to_string())?;
        self.inner
            .view
            .write()
            .await
            .scan
            .iter_mut()
            .filter(|n| n.ssid == ssid)
            .for_each(|n| n.saved = false);
        Ok(proto::ForgetResult { removed: true })
    }

    async fn provision(&self, params: NetConnectParams) -> NetResult<()> {
        self.inner.submit(params, true).await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoted_vendor_arguments_reject_controls_and_quotes() {
        let mut params = NetConnectParams {
            ssid: "Living room".into(),
            psk: Some("safe # key".into()),
        };
        assert!(validate(&params).is_ok());
        params.ssid = "name\nsecond line".into();
        assert!(validate(&params).is_err());
        params.ssid = "network".into();
        params.psk = Some("\"bad pass\"".into());
        assert!(validate(&params).is_err());
    }

    #[test]
    fn active_ap_status_can_report_the_previous_sta_ssid() {
        let status = [
            "wifi_mode=AP",
            "wpa_state=ACTIVE",
            "ssid=previous-router",
            "ip_address=192.168.43.1",
        ]
        .map(str::to_owned);
        assert_eq!(station(&status), None);
    }

    #[test]
    fn scan_results_deduplicate_ssids_without_splitting_names_on_spaces() {
        let lines = [
            "bssid\t/\tlevel\t/\tchannel\t/\tssid",
            "60:a3:e3:2d:1d:23\t0\t0\tLiving room",
            "60:a3:e3:2d:1d:24\t0\t0\tLiving room",
        ]
        .map(str::to_owned);
        let networks = parse_scan(&lines, Some("Living room"));
        assert_eq!(networks.len(), 1);
        assert_eq!(networks[0].ssid, "Living room");
        assert!(networks[0].saved);
    }
}
