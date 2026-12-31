//! Tsubasa v2 (`v314.03`) UDP server inbound backed by [`honk_tsubasa`].

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use honk_config::inbound::TsubasaInboundConfig;
use honk_tsubasa::{
    IncomingStream, ObfsMode, RESET_DIAL_FAILED, RESET_NOT_GIVEN, ServerConfig, TsubasaDatagram,
    TsubasaServer, TsubasaStream, is_blocked_metadata_target,
};
use tokio::net::UdpSocket;
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use tracing::{debug, info, warn};

use crate::{InboundMeta, InboundRouter, TargetAddr};

const UDP_BRIDGE_IDLE_TIMEOUT: Duration = Duration::from_secs(60);

pub(crate) fn prevalidate(cfg: &TsubasaInboundConfig) -> anyhow::Result<()> {
    cfg.validate().map_err(anyhow::Error::msg)?;
    let _ = build_server_config(cfg)?;
    let addrs = cfg.listen_addrs().map_err(anyhow::Error::msg)?;
    if addrs.is_empty() {
        anyhow::bail!("tsubasa inbound '{}' has no listen addresses", cfg.tag);
    }
    Ok(())
}

fn build_server_config(cfg: &TsubasaInboundConfig) -> anyhow::Result<ServerConfig> {
    let effective = cfg.effective_users();
    if effective.is_empty() {
        anyhow::bail!("tsubasa inbound '{}' requires password or users", cfg.tag);
    }
    let mut users = Vec::with_capacity(effective.len());
    for (idx, u) in effective.into_iter().enumerate() {
        if u.credential.is_empty() {
            anyhow::bail!("tsubasa inbound '{}' has user with empty password", cfg.tag);
        }
        let name = if u.name.trim().is_empty() {
            format!("user-{idx}")
        } else {
            u.name
        };
        users.push((name, u.credential));
    }

    if cfg.streams == Some(false) {
        anyhow::bail!(
            "tsubasa inbound '{}': 'streams: false' is not supported yet",
            cfg.tag
        );
    }
    if let Some(look_site) = cfg
        .look_site
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("none"))
    {
        anyhow::bail!(
            "tsubasa inbound '{}': 'look_site' ('{look_site}') is not supported yet",
            cfg.tag
        );
    }
    for (field, value) in [
        ("max_rate", cfg.max_rate.as_deref()),
        ("relay_to", cfg.relay_to.as_deref()),
    ] {
        if value.map(str::trim).is_some_and(|v| !v.is_empty()) {
            anyhow::bail!(
                "tsubasa inbound '{}': option '{field}' is not supported yet",
                cfg.tag
            );
        }
    }

    let mut server_cfg = ServerConfig::new(users);
    if let Some(raw) = cfg.obfs_prefix.as_deref() {
        match raw.trim().to_ascii_lowercase().as_str() {
            "" | "none" => server_cfg.obfs_prefix = None,
            "tls" => server_cfg.obfs_prefix = ObfsMode::Tls.prefix(),
            other => anyhow::bail!(
                "tsubasa inbound '{}': unsupported obfs_prefix '{other}'",
                cfg.tag
            ),
        }
    }
    if let Some(fec) = cfg.fec {
        server_cfg.fec = fec;
    }
    if let Some(mtu) = cfg.mtu {
        server_cfg.mtu = mtu;
    }
    server_cfg.block_cloud_metadata = true;
    Ok(server_cfg)
}

pub async fn spawn(
    cfg: TsubasaInboundConfig,
    listen: SocketAddr,
    router: Arc<dyn InboundRouter>,
    tracker: TaskTracker,
    shutdown: crate::InboundShutdown,
) -> anyhow::Result<JoinHandle<()>> {
    let mut server_cfg = build_server_config(&cfg)?;
    let mut addrs = cfg.listen_addrs().map_err(anyhow::Error::msg)?;
    if addrs.is_empty() {
        addrs.push(listen);
    }

    let mut sockets = Vec::with_capacity(addrs.len());
    let mut bound_addrs = Vec::with_capacity(addrs.len());
    for addr in addrs {
        let sock = UdpSocket::bind(addr).await.map_err(|err| {
            anyhow::anyhow!(
                "tsubasa inbound '{}' failed to bind UDP {addr}: {err}",
                cfg.tag
            )
        })?;
        honk_tsubasa::tune_udp_socket(&sock);
        bound_addrs.push(sock.local_addr().unwrap_or(addr));
        sockets.push(Arc::new(sock));
    }
    if bound_addrs.len() > 1 {
        server_cfg.advertised_ports = bound_addrs.iter().map(SocketAddr::port).collect();
    }

    info!(
        inbound = %cfg.tag,
        listen = ?bound_addrs,
        "tsubasa UDP inbound listening"
    );

    Ok(spawn_with_sockets(
        cfg.tag, server_cfg, sockets, router, tracker, shutdown,
    ))
}

fn spawn_with_sockets(
    inbound_name: String,
    server_cfg: ServerConfig,
    sockets: Vec<Arc<UdpSocket>>,
    router: Arc<dyn InboundRouter>,
    tracker: TaskTracker,
    shutdown: crate::InboundShutdown,
) -> JoinHandle<()> {
    let cancel = CancellationToken::new();
    let bridge_cancel = cancel.clone();
    let bridge_shutdown = shutdown.clone();
    tracker.spawn(async move {
        bridge_shutdown.wait().await;
        bridge_cancel.cancel();
    });

    let server = TsubasaServer::new(server_cfg);
    tokio::spawn(async move {
        let res = server
            .serve(
                sockets,
                move |incoming| {
                    let router = Arc::clone(&router);
                    let inbound_name = inbound_name.clone();
                    async move {
                        match incoming {
                            IncomingStream::Tcp {
                                target,
                                user,
                                stream,
                            } => {
                                handle_tcp_stream(inbound_name, target, user, stream, router).await;
                            }
                            IncomingStream::Udp {
                                target,
                                user,
                                datagram,
                            } => {
                                handle_udp_datagram(inbound_name, target, user, datagram, router)
                                    .await;
                            }
                        }
                    }
                },
                cancel,
            )
            .await;
        if let Err(err) = res {
            warn!(error = %err, "tsubasa inbound server exited with error");
        }
    })
}

fn parse_target_addr(raw: &str) -> Option<TargetAddr> {
    let trimmed = raw.trim();
    let addr = trimmed.strip_prefix("udp:").unwrap_or(trimmed);
    if let Ok(sa) = addr.parse::<SocketAddr>() {
        return (sa.port() > 0).then_some(TargetAddr::Ip(sa));
    }
    let (host, port_str) = if let Some(rest) = addr.strip_prefix('[') {
        let (h, tail) = rest.split_once(']')?;
        let p = tail.strip_prefix(':')?;
        (h, p)
    } else {
        addr.rsplit_once(':')?
    };
    let port = port_str.parse::<u16>().ok()?;
    if host.is_empty() || port == 0 {
        return None;
    }
    if let Ok(ip) = host.parse::<IpAddr>() {
        Some(TargetAddr::Ip(SocketAddr::new(ip, port)))
    } else {
        Some(TargetAddr::Domain(host.to_owned(), port))
    }
}

async fn handle_tcp_stream(
    inbound_name: String,
    target: String,
    user: String,
    mut stream: TsubasaStream,
    router: Arc<dyn InboundRouter>,
) {
    if is_blocked_metadata_target(&target) {
        debug!(inbound = %inbound_name, %target, %user, "tsubasa blocked metadata TCP target");
        stream.reset(RESET_NOT_GIVEN);
        return;
    }
    let Some(target_addr) = parse_target_addr(&target) else {
        debug!(inbound = %inbound_name, %target, "tsubasa invalid TCP target");
        stream.reset(RESET_DIAL_FAILED);
        return;
    };

    let meta = InboundMeta {
        inbound_name: inbound_name.clone(),
        inbound_type: "tsubasa",
        protocol: "tsubasa",
        auth_user: (!user.is_empty()).then_some(user),
        src_addr: SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), 0),
    };

    let mut upstream = match router.open_tcp(&meta, &target_addr).await {
        Ok(up) => up,
        Err(err) => {
            debug!(
                inbound = %inbound_name,
                ?target_addr,
                error = %err,
                "tsubasa open_tcp failed"
            );
            stream.reset(RESET_DIAL_FAILED);
            return;
        }
    };

    let _ = tokio::io::copy_bidirectional(&mut stream, &mut *upstream).await;
}

async fn handle_udp_datagram(
    inbound_name: String,
    target: String,
    user: String,
    datagram: TsubasaDatagram,
    router: Arc<dyn InboundRouter>,
) {
    if is_blocked_metadata_target(&target) {
        debug!(inbound = %inbound_name, %target, %user, "tsubasa blocked metadata UDP target");
        datagram.reset(RESET_NOT_GIVEN);
        return;
    }
    let Some(target_addr) = parse_target_addr(&target) else {
        debug!(inbound = %inbound_name, %target, "tsubasa invalid UDP target");
        datagram.reset(RESET_DIAL_FAILED);
        return;
    };

    let meta = InboundMeta {
        inbound_name: inbound_name.clone(),
        inbound_type: "tsubasa",
        protocol: "tsubasa",
        auth_user: (!user.is_empty()).then_some(user),
        src_addr: SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), 0),
    };

    let transport = match router.open_udp(&meta, &target_addr).await {
        Ok(t) => t,
        Err(err) => {
            debug!(
                inbound = %inbound_name,
                ?target_addr,
                error = %err,
                "tsubasa open_udp failed"
            );
            datagram.reset(RESET_DIAL_FAILED);
            return;
        }
    };

    let uplink = async {
        while let Ok(Ok(pkt)) = tokio::time::timeout(UDP_BRIDGE_IDLE_TIMEOUT, datagram.recv()).await
        {
            if transport.send_packet(&pkt).await.is_err() {
                break;
            }
        }
    };

    let downlink = async {
        let mut buf = vec![0u8; 65536];
        while let Ok(Ok((n, _src))) =
            tokio::time::timeout(UDP_BRIDGE_IDLE_TIMEOUT, transport.recv_packet(&mut buf)).await
        {
            if datagram.send(&buf[..n]).await.is_err() {
                break;
            }
        }
    };

    tokio::select! {
        _ = uplink => {}
        _ = downlink => {}
    }
    datagram.close();
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::sync::Arc;
    use std::time::Duration;

    use honk_adapter::{PacketTransport, UdpSocketTransport};
    use honk_config::node::{Node, OutboundConfig, TsubasaConfig};
    use honk_outbound::proxy::tsubasa::TsubasaHandler;
    use honk_outbound::proxy::{PacketOutbound as _, TcpOutbound as _};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    use super::*;

    struct LoopbackRouter;

    #[async_trait::async_trait]
    impl InboundRouter for LoopbackRouter {
        async fn open_tcp(
            &self,
            _meta: &InboundMeta,
            target: &TargetAddr,
        ) -> io::Result<Box<dyn honk_adapter::AsyncReadWrite>> {
            let TargetAddr::Ip(addr) = target else {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "expected IP target in test",
                ));
            };
            let stream = tokio::net::TcpStream::connect(*addr).await?;
            Ok(Box::new(stream))
        }

        async fn open_udp(
            &self,
            _meta: &InboundMeta,
            target: &TargetAddr,
        ) -> io::Result<Arc<dyn PacketTransport>> {
            let TargetAddr::Ip(addr) = target else {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "expected IP target in test",
                ));
            };
            let sock = UdpSocket::bind("127.0.0.1:0").await?;
            Ok(Arc::new(UdpSocketTransport::new(Arc::new(sock), *addr)))
        }
    }

    #[test]
    fn parse_target_addr_handles_ipv4_ipv6_domain_and_udp_prefix() {
        assert_eq!(
            parse_target_addr("1.1.1.1:443"),
            Some(TargetAddr::Ip("1.1.1.1:443".parse().unwrap()))
        );
        assert_eq!(
            parse_target_addr("udp:8.8.8.8:53"),
            Some(TargetAddr::Ip("8.8.8.8:53".parse().unwrap()))
        );
        assert_eq!(
            parse_target_addr("[::1]:8080"),
            Some(TargetAddr::Ip("[::1]:8080".parse().unwrap()))
        );
        assert_eq!(
            parse_target_addr("example.com:443"),
            Some(TargetAddr::Domain("example.com".to_owned(), 443))
        );
        assert_eq!(parse_target_addr("example.com:0"), None);
        assert_eq!(parse_target_addr("no-port"), None);
    }

    #[tokio::test]
    async fn tsubasa_inbound_and_outbound_tcp_udp_roundtrip() {
        // 1. Start local TCP echo server.
        let tcp_echo = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let tcp_echo_addr = tcp_echo.local_addr().unwrap();
        tokio::spawn(async move {
            while let Ok((mut s, _)) = tcp_echo.accept().await {
                tokio::spawn(async move {
                    let mut buf = [0u8; 4096];
                    while let Ok(n) = s.read(&mut buf).await {
                        if n == 0 || s.write_all(&buf[..n]).await.is_err() {
                            break;
                        }
                    }
                });
            }
        });

        // 2. Start local UDP echo server.
        let udp_echo = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let udp_echo_addr = udp_echo.local_addr().unwrap();
        tokio::spawn(async move {
            let mut buf = [0u8; 4096];
            while let Ok((n, peer)) = udp_echo.recv_from(&mut buf).await {
                let _ = udp_echo.send_to(&buf[..n], peer).await;
            }
        });

        // 3. Start Tsubasa inbound on an ephemeral UDP port.
        let server_sock = Arc::new(UdpSocket::bind("127.0.0.1:0").await.unwrap());
        let server_addr = server_sock.local_addr().unwrap();
        let cfg = TsubasaInboundConfig {
            tag: "tsubasa-in".to_owned(),
            listen: Some(server_addr.to_string()),
            password: Some("m1c-secret-password".to_owned()),
            obfs_prefix: Some("tls".to_owned()),
            ..Default::default()
        };
        prevalidate(&cfg).unwrap();
        let server_cfg = build_server_config(&cfg).unwrap();

        let tracker = TaskTracker::new();
        let (shutdown_tx, shutdown) = crate::InboundShutdown::new_pair();
        let server_task = spawn_with_sockets(
            cfg.tag.clone(),
            server_cfg,
            vec![server_sock],
            Arc::new(LoopbackRouter),
            tracker.clone(),
            shutdown,
        );

        // 4. Dial through TsubasaHandler (honk-outbound).
        let node = Node {
            name: "tsubasa-out".to_owned(),
            address: server_addr.ip().to_string(),
            port: server_addr.port(),
            outbound: OutboundConfig::Tsubasa(TsubasaConfig {
                password: "m1c-secret-password".to_owned(),
                obfs: Some(true),
                obfs_prefix: Some("tls".to_owned()),
                ..Default::default()
            }),
            ..Default::default()
        };
        let handler = TsubasaHandler::new();

        // TCP round-trip
        let mut proxy_stream = handler
            .dial(&node, tcp_echo_addr, None, Duration::from_secs(5))
            .await
            .expect("tsubasa TCP dial");
        let payload = b"hello tsubasa tcp m1c!";
        proxy_stream.stream.write_all(payload).await.unwrap();
        let mut reply = vec![0u8; payload.len()];
        proxy_stream.stream.read_exact(&mut reply).await.unwrap();
        assert_eq!(&reply, payload);

        // UDP round-trip (reusing the same shared TsubasaClient session)
        let udp = handler
            .dial_udp_transport(&node, udp_echo_addr, None, Duration::from_secs(5))
            .await
            .expect("tsubasa UDP dial");
        let udp_payload = b"hello tsubasa udp m1c!";
        udp.send_packet(udp_payload).await.unwrap();
        let mut ubuf = [0u8; 128];
        let (n, src) = tokio::time::timeout(Duration::from_secs(5), udp.recv_packet(&mut ubuf))
            .await
            .expect("udp recv timeout")
            .expect("udp recv ok");
        assert_eq!(&ubuf[..n], udp_payload);
        assert_eq!(src, udp_echo_addr);

        drop(handler);
        shutdown_tx.trigger();
        let _ = tokio::time::timeout(Duration::from_secs(2), server_task).await;
    }

    #[test]
    fn prevalidate_fails_closed_on_unsupported_fields() {
        let base = || TsubasaInboundConfig {
            tag: "tsubasa-in".to_owned(),
            listen: Some("127.0.0.1:443".to_owned()),
            password: Some("secret".to_owned()),
            ..Default::default()
        };

        assert!(prevalidate(&base()).is_ok());

        let mut ok_none_look = base();
        ok_none_look.look_site = Some("none".to_owned());
        ok_none_look.streams = Some(true);
        assert!(prevalidate(&ok_none_look).is_ok());

        type Case = (&'static str, fn(&mut TsubasaInboundConfig));
        let cases: &[Case] = &[
            ("streams=false", |c| c.streams = Some(false)),
            ("look_site=example.com:443", |c| {
                c.look_site = Some("example.com:443".to_owned())
            }),
            ("look_site=auto", |c| c.look_site = Some("auto".to_owned())),
            ("max_rate", |c| c.max_rate = Some("100mbps".to_owned())),
            ("relay_to", |c| c.relay_to = Some("1.2.3.4:443".to_owned())),
        ];

        for &(label, mutate) in cases {
            let mut cfg = base();
            mutate(&mut cfg);
            let err = prevalidate(&cfg)
                .expect_err(&format!("expected fail-closed rejection for {label}"));
            assert!(
                err.to_string().contains("not supported"),
                "unexpected error for {label}: {err}"
            );
        }
    }
}
