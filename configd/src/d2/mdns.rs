//! Advertise the D2 console on its current Wi-Fi network.

use mdns_sd::{DaemonEvent, IfKind, IfPredicate, Receiver, ServiceDaemon, ServiceInfo};
use std::net::{IpAddr, Ipv4Addr};
use std::time::Duration;
use tokio::sync::watch;

const HOST: &str = "duck-sigmastar.local.";
const SERVICE: &str = "_http._tcp.local.";
const INSTANCE: &str = "duck-sigmastar";
const PORT: u16 = 8081;

pub(super) async fn run(mut station: watch::Receiver<Option<Ipv4Addr>>) {
    loop {
        let address = *station.borrow_and_update();
        let changed = match address {
            None => station.changed().await,
            Some(ip) => tokio::select! {
                biased;
                changed = station.changed() => changed,
                () = advertise(ip) => unreachable!("advertise waits for cancellation"),
            },
        };
        if changed.is_err() {
            return;
        }
    }
}

async fn advertise(ip: Ipv4Addr) {
    loop {
        match Publication::start(ip) {
            Ok((publication, events)) => {
                while let Ok(event) = events.recv_async().await {
                    match event {
                        DaemonEvent::NameChange(change) => {
                            // A suffixed name would diverge from the fixed URL on the setup page.
                            drop(publication);
                            tracing::warn!(host = HOST, ip = %ip, interface = %change.intf_name,
                                "D2 mDNS name conflict, stopped advertising the console");
                            // Wait for a Wi-Fi change before probing again.
                            std::future::pending::<()>().await;
                            return;
                        }
                        DaemonEvent::Error(error) => {
                            tracing::warn!(%error, "D2 mDNS responder error");
                        }
                        _ => {}
                    }
                }
            }
            Err(error) => tracing::warn!(host = HOST, ip = %ip, %error, "could not start D2 mDNS"),
        }
        tokio::time::sleep(Duration::from_secs(5)).await;
    }
}

struct Publication {
    daemon: ServiceDaemon,
    fullname: String,
}

impl Publication {
    fn start(ip: Ipv4Addr) -> mdns_sd::Result<(Self, Receiver<DaemonEvent>)> {
        let ip = IpAddr::V4(ip);
        let wlan = IfKind::Predicate(IfPredicate::new(move |intf| {
            intf.name == "wlan0" && intf.ip() == ip
        }));
        Self::start_on(ServiceDaemon::new()?, ip, wlan)
    }

    fn start_on(
        daemon: ServiceDaemon,
        ip: IpAddr,
        interface: IfKind,
    ) -> mdns_sd::Result<(Self, Receiver<DaemonEvent>)> {
        let mut service = ServiceInfo::new(SERVICE, INSTANCE, HOST, ip, PORT, None)?;
        // Bound the stale cache window when Wi-Fi drops before a goodbye can reach clients.
        service.set_host_ttl(30)?;
        service.set_interfaces(vec![interface.clone()]);
        let publication = Self {
            daemon,
            fullname: service.get_fullname().to_owned(),
        };
        publication.daemon.disable_interface(IfKind::All)?;
        publication.daemon.enable_interface(interface)?;
        let events = publication.daemon.monitor()?;
        publication.daemon.register(service)?;
        Ok((publication, events))
    }
}

impl Drop for Publication {
    fn drop(&mut self) {
        // The daemon processes unregister (including the first goodbye) before shutdown.
        let _ = self.daemon.unregister(&self.fullname);
        let _ = self.daemon.shutdown();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mdns_sd::HostnameResolutionEvent;
    use std::net::UdpSocket;

    #[tokio::test]
    async fn fixed_name_answers_a_hostname_query_and_is_withdrawn() {
        // Use loopback and an ephemeral UDP port to avoid advertising on the test host's LAN.
        let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = socket.local_addr().unwrap().port();
        drop(socket);
        let ip = IpAddr::V4(Ipv4Addr::LOCALHOST);
        let (publication, _events) = Publication::start_on(
            ServiceDaemon::new_with_port(port).unwrap(),
            ip,
            IfKind::LoopbackV4,
        )
        .unwrap();
        let resolver = ServiceDaemon::new_with_port(port).unwrap();
        resolver.disable_interface(IfKind::All).unwrap();
        resolver.enable_interface(IfKind::LoopbackV4).unwrap();
        let results = resolver.resolve_hostname(HOST, Some(5_000)).unwrap();

        tokio::time::timeout(Duration::from_secs(6), async {
            loop {
                match results.recv_async().await.unwrap() {
                    HostnameResolutionEvent::AddressesFound(_, addresses) => {
                        assert!(addresses.iter().any(|address| address.to_ip_addr() == ip));
                        break;
                    }
                    HostnameResolutionEvent::SearchTimeout(_) => panic!("hostname did not resolve"),
                    _ => {}
                }
            }

            drop(publication);
            loop {
                match results.recv_async().await.unwrap() {
                    HostnameResolutionEvent::AddressesRemoved(_, addresses) => {
                        assert!(addresses.iter().any(|address| address.to_ip_addr() == ip));
                        break;
                    }
                    HostnameResolutionEvent::SearchTimeout(_) => panic!("no goodbye received"),
                    _ => {}
                }
            }
        })
        .await
        .unwrap();
        resolver.shutdown().unwrap();
    }
}
