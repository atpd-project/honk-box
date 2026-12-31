use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};

use bytes::Bytes;
use honk_config::Config;
use honk_outbound::proxy::ProxyRegistry;
use honk_provider::state::StateDb;
use honk_tailscale::netstack::ShardedNetstack;
use tempfile::tempdir;

use super::*;
use crate::control::reload::restart_required_fields;

#[test]
fn a_state_directory_takes_over_the_identity_and_is_opened_once() {
    let dir = tempdir().unwrap();
    let data_dir = dir.path();
    let instance = |name: &str, state_directory: Option<&str>| TailscaleConfig {
        name: name.into(),
        state_directory: state_directory.map(str::to_owned),
        ..Default::default()
    };
    let shared_db = Arc::new(StateDb::open(data_dir).unwrap());
    let shared = InstanceRoot {
        root: data_dir.to_path_buf(),
        db: Some(Arc::clone(&shared_db)),
        db_open_error: None,
    };
    let before = load_or_create_identity(&instance("a", None), &shared, &shared).unwrap();

    let configs = [
        instance("a", Some("own")),
        instance("b", Some("./own/")),
        instance("c", Some(".")),
        instance("d", None),
    ];
    let configs: Vec<_> = configs.iter().collect();
    let roots = instance_roots(&configs, data_dir, &shared);
    assert!(Arc::ptr_eq(
        roots[0].db.as_ref().unwrap(),
        roots[1].db.as_ref().unwrap()
    ));
    assert!(!Arc::ptr_eq(roots[0].db.as_ref().unwrap(), &shared_db));
    assert!(
        Arc::ptr_eq(roots[2].db.as_ref().unwrap(), &shared_db)
            && Arc::ptr_eq(roots[3].db.as_ref().unwrap(), &shared_db)
    );

    let moved = load_or_create_identity(configs[0], &roots[0], &shared).unwrap();
    assert_eq!(moved, before);
    drop(roots);

    let empty_shared = InstanceRoot {
        root: data_dir.to_path_buf(),
        db: None,
        db_open_error: None,
    };
    let alone_roots = instance_roots(&configs[..1], data_dir, &empty_shared);
    let alone = load_or_create_identity(configs[0], &alone_roots[0], &empty_shared).unwrap();
    assert_eq!(alone, before, "the identity was not copied");

    // When the shared database is unreadable and the instance has no identity yet, startup fails
    // closed instead of silently generating a replacement identity.
    let named = instance("d", Some("later"));
    let broken_shared = InstanceRoot {
        root: data_dir.to_path_buf(),
        db: None,
        db_open_error: Some(StateError::Corrupt),
    };
    let own = instance_roots(&[&named], data_dir, &broken_shared);
    let err = load_or_create_identity(&named, &own[0], &broken_shared).unwrap_err();
    assert!(
        err.to_string().contains("refusing to generate"),
        "expected fail-closed error, got: {err}"
    );
}

#[tokio::test]
async fn tailscale_manager_preserves_instance_across_routing_reload() {
    let dir = tempdir().unwrap();
    let state = Arc::new(StateDb::open(dir.path()).unwrap());

    let cfg_v1_str = r#"{
        "endpoints": [{
            "type": "tailscale",
            "tag": "ts-home",
            "control_url": "http://127.0.0.1:9",
            "hostname": "honk-test",
            "advertise_tags": ["tag:honk", "tag:exit"]
        }],
        "route": { "final": "ts-home" }
    }"#;
    let mut cfg_v1 = Config::from_json_str(cfg_v1_str).unwrap();
    cfg_v1.runtime_mut().data_dir = dir.path().to_string_lossy().into_owned();
    cfg_v1.ensure_builtin_nodes();

    let liveness_ticks = Arc::new(AtomicUsize::new(0));
    let liveness_counter = Arc::clone(&liveness_ticks);
    let manager = TailscaleManager::start_all_with_transport(
        &cfg_v1,
        Some(Arc::clone(&state)),
        None,
        Arc::new(move |_| {
            liveness_counter.fetch_add(1, Ordering::Relaxed);
        }),
        Arc::new(|ts| Arc::new(CoreTailscaleTransport::new(ts.detour.clone()))),
    )
    .await
    .unwrap();

    let id1 = manager.identity("ts-home").unwrap().clone();
    let handle1 = manager.get("ts-home").unwrap();
    assert!(!handle1.is_ready(), "unready before control handshake");

    let registry = ProxyRegistry::default_resolver().unwrap();
    manager.register_outbounds(&registry);
    let ts_node = cfg_v1.builtin_node("ts-home").unwrap();
    let handler = registry
        .find(honk_config::types::NodeProtocol::Tailscale)
        .unwrap();
    assert!(
        !handler
            .probeable
            .as_ref()
            .unwrap()
            .test_connectivity(&ts_node)
            .await
    );
    assert!(
        registry
            .dial(
                &ts_node,
                "100.64.0.2:80".parse().unwrap(),
                None,
                Duration::from_millis(500)
            )
            .await
            .is_err(),
        "tailscale outbound must fail closed while unready"
    );

    // Simulate a routing-only reload: `endpoints` is unchanged so restart_required_changes is empty,
    // and the process-owned TailscaleManager keeps the exact same instance handle and NodeIdentity.
    let cfg_v2_str = r#"{
        "endpoints": [{
            "type": "tailscale",
            "tag": "ts-home",
            "control_url": "http://127.0.0.1:9",
            "hostname": "honk-test",
            "advertise_tags": ["tag:honk", "tag:exit"]
        }],
        "route": {
            "rules": [{ "domain_suffix": ["ts.net"], "outbound": "ts-home" }],
            "final": "direct"
        }
    }"#;
    let mut cfg_v2 = Config::from_json_str(cfg_v2_str).unwrap();
    cfg_v2.runtime_mut().data_dir = dir.path().to_string_lossy().into_owned();
    cfg_v2.ensure_builtin_nodes();
    assert!(
        restart_required_fields(&cfg_v1, &cfg_v2, &Default::default(), &Default::default())
            .is_empty()
    );

    let handle2 = manager.get("ts-home").unwrap();
    assert_eq!(
        handle1.wg_router().as_ref() as *const _,
        handle2.wg_router().as_ref() as *const _
    );

    // Reopening honk.db / restarting TailscaleManager reloads the exact persisted identity.
    manager.shutdown().await;
    drop(state);
    let reopened = Arc::new(StateDb::open(dir.path()).unwrap());
    let manager2 = TailscaleManager::start_all_with_transport(
        &cfg_v2,
        Some(Arc::clone(&reopened)),
        None,
        Arc::new(|_| {}),
        Arc::new(|ts| Arc::new(CoreTailscaleTransport::new(ts.detour.clone()))),
    )
    .await
    .unwrap();
    let id2 = manager2.identity("ts-home").unwrap();
    assert_eq!(&id1, id2, "persisted NodeIdentity must survive restart");
    let snaps = manager2.snapshots();
    assert_eq!(snaps.len(), 1);
    assert_eq!(snaps[0].name, "ts-home");
    assert_eq!(snaps[0].control_url, "http://127.0.0.1:9");
    assert!(!snaps[0].ready);
    manager2.shutdown().await;
    drop(reopened);

    let inspected = honk_provider::state::inspect_tailscale_state(dir.path()).unwrap();
    assert_eq!(inspected.len(), 1);
    assert_eq!(inspected[0].name, "ts-home");
    assert!(
        inspected[0]
            .machine_public
            .as_deref()
            .is_some_and(|k| k.starts_with("mkey:") && k.len() == 69)
    );
    assert!(
        inspected[0]
            .node_public
            .as_deref()
            .is_some_and(|k| k.starts_with("nodekey:") && k.len() == 72)
    );
}

#[tokio::test]
async fn core_tailscale_transport_routes_tcp_via_detour_and_blocks_direct_udp() {
    use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

    let socks_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let socks_port = socks_listener.local_addr().unwrap().port();
    let recorded_target = Arc::new(parking_lot::Mutex::new(None::<SocketAddr>));
    let recorded_target_srv = Arc::clone(&recorded_target);
    let server = tokio::spawn(async move {
        let (mut stream, _) = socks_listener.accept().await.unwrap();
        let mut greeting = [0u8; 3];
        stream.read_exact(&mut greeting).await.unwrap();
        assert_eq!(greeting[0], 0x05);
        stream.write_all(&[0x05, 0x00]).await.unwrap();

        let mut req_head = [0u8; 4];
        stream.read_exact(&mut req_head).await.unwrap();
        assert_eq!(req_head[0..2], [0x05, 0x01]);
        assert_eq!(req_head[3], 0x01); // IPv4 target
        let mut ip_port = [0u8; 6];
        stream.read_exact(&mut ip_port).await.unwrap();
        let ip = Ipv4Addr::new(ip_port[0], ip_port[1], ip_port[2], ip_port[3]);
        let port = u16::from_be_bytes([ip_port[4], ip_port[5]]);
        *recorded_target_srv.lock() = Some(SocketAddr::new(IpAddr::V4(ip), port));

        stream
            .write_all(&[0x05, 0x00, 0x00, 0x01, 0, 0, 0, 0, 0, 0])
            .await
            .unwrap();

        let mut payload = [0u8; 4];
        stream.read_exact(&mut payload).await.unwrap();
        assert_eq!(&payload, b"ping");
        stream.write_all(b"pong").await.unwrap();
    });

    let cfg_str = format!(
        r#"{{
            "outbounds": [{{ "type": "socks", "tag": "upstream", "server": "127.0.0.1", "server_port": {socks_port} }}],
            "endpoints": [{{ "type": "tailscale", "tag": "ts-home", "control_url": "http://127.0.0.1:9", "detour": "upstream", "accept_routes": true }}],
            "route": {{ "final": "direct" }}
        }}"#
    );
    let cfg = Config::from_json_str(&cfg_str).unwrap();
    let router = Arc::new(tokio::sync::RwLock::new(
        honk_router::Router::from_config(&cfg.routing).unwrap(),
    ));
    let config = Arc::new(tokio::sync::RwLock::new(Arc::new(cfg.clone())));
    let cfg_nodes = cfg.nodes_vec();
    let group_manager =
        honk_group::group::GroupManager::new(&cfg.groups_vec(), &cfg_nodes).into_shared();
    let proxy_registry = Arc::new(ProxyRegistry::default_resolver().unwrap());
    let (runtime_registry, _) =
        honk_outbound::runtime::OutboundRuntimeRegistry::build_reusing_with_dial_ceiling(
            &cfg_nodes, 64, 64, 16, false, None,
        )
        .unwrap();
    let runtime_registry = runtime_registry.into_shared();

    let outbounds = honk_provider::download_route::SharedOutbounds {
        router,
        config,
        group_manager,
        proxy_registry,
        runtime_registry,
    };

    let transport = CoreTailscaleTransport::with_outbounds(Some("upstream".into()), outbounds);
    let udp_err = transport.bind_udp(false).await.unwrap_err();
    assert_eq!(udp_err.kind(), io::ErrorKind::Unsupported);

    let dst: SocketAddr = "192.0.2.10:443".parse().unwrap();
    let mut stream = transport
        .connect_tcp(dst, Duration::from_secs(2))
        .await
        .unwrap();
    stream.write_all(b"ping").await.unwrap();
    let mut reply = [0u8; 4];
    stream.read_exact(&mut reply).await.unwrap();
    assert_eq!(&reply, b"pong");
    assert_eq!(*recorded_target.lock(), Some(dst));
    server.await.unwrap();
}

fn outbounds_for(cfg: &honk_config::Config) -> honk_provider::download_route::SharedOutbounds {
    let cfg_nodes = cfg.nodes_vec();
    let (runtime_registry, _) =
        honk_outbound::runtime::OutboundRuntimeRegistry::build_reusing_with_dial_ceiling(
            &cfg_nodes, 64, 64, 16, false, None,
        )
        .unwrap();
    honk_provider::download_route::SharedOutbounds {
        router: Arc::new(tokio::sync::RwLock::new(
            honk_router::Router::from_config(&cfg.routing).unwrap(),
        )),
        config: Arc::new(tokio::sync::RwLock::new(Arc::new(cfg.clone()))),
        group_manager: honk_group::group::GroupManager::new(&cfg.groups_vec(), &cfg_nodes)
            .into_shared(),
        proxy_registry: Arc::new(ProxyRegistry::default_resolver().unwrap()),
        runtime_registry: runtime_registry.into_shared(),
    }
}

#[test]
fn core_inbound_forwarder_never_reaches_host_local_targets() {
    let forwarder = CoreInboundForwarder::new(
        "ts-home".into(),
        true,
        vec![
            "127.0.0.0/8".parse().unwrap(),
            "192.168.1.0/24".parse().unwrap(),
        ],
        None,
    );
    for forbidden in [
        "127.0.0.1",
        "0.0.0.0",
        "169.254.0.2",
        "224.0.0.251",
        "255.255.255.255",
        "::1",
        "::",
        "fe80::1",
        "ff02::1",
        "::ffff:127.0.0.1",
        "fd00:686f:6e6b::1",
    ] {
        assert!(
            !forwarder.is_permitted(forbidden.parse().unwrap()),
            "{forbidden} must not be forwardable"
        );
    }
    assert!(forwarder.is_permitted("192.168.1.5".parse().unwrap()));
    assert!(forwarder.is_permitted("8.8.8.8".parse().unwrap()));

    let subnet_only = CoreInboundForwarder::new(
        "ts-home".into(),
        false,
        vec!["192.168.1.0/24".parse().unwrap()],
        None,
    );
    assert!(subnet_only.is_permitted("192.168.1.5".parse().unwrap()));
    assert!(!subnet_only.is_permitted("8.8.8.8".parse().unwrap()));
}

#[tokio::test]
async fn core_inbound_forwarder_follows_routing_rules() {
    use honk_tailscale::netstack::{L3PacketSink, NetstackError};
    use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

    let socks_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let socks_port = socks_listener.local_addr().unwrap().port();
    let recorded_target = Arc::new(parking_lot::Mutex::new(None::<SocketAddr>));
    let recorded_target_srv = Arc::clone(&recorded_target);
    let server = tokio::spawn(async move {
        let (mut stream, _) = socks_listener.accept().await.unwrap();
        let mut greeting = [0u8; 3];
        stream.read_exact(&mut greeting).await.unwrap();
        stream.write_all(&[0x05, 0x00]).await.unwrap();
        let mut req = [0u8; 10];
        stream.read_exact(&mut req).await.unwrap();
        let ip = Ipv4Addr::new(req[4], req[5], req[6], req[7]);
        let port = u16::from_be_bytes([req[8], req[9]]);
        *recorded_target_srv.lock() = Some(SocketAddr::new(IpAddr::V4(ip), port));
        stream
            .write_all(&[0x05, 0x00, 0x00, 0x01, 0, 0, 0, 0, 0, 0])
            .await
            .unwrap();
        let mut payload = [0u8; 6];
        stream.read_exact(&mut payload).await.unwrap();
        stream.write_all(&payload).await.unwrap();
    });

    let cfg = Config::from_json_str(&format!(
        r#"{{
            "outbounds": [{{ "type": "socks", "tag": "upstream", "server": "127.0.0.1", "server_port": {socks_port} }}],
            "route": {{
                "rules": [{{ "ip_cidr": ["192.0.2.66"], "outbound": "block" }}],
                "final": "upstream"
            }}
        }}"#
    ))
    .unwrap();
    let forwarder = Arc::new(CoreInboundForwarder::new(
        "ts-home".into(),
        false,
        vec!["192.0.2.0/24".parse().unwrap()],
        Some(outbounds_for(&cfg)),
    ));

    struct PipeSink {
        peer: Mutex<Option<Arc<ShardedNetstack>>>,
    }
    impl L3PacketSink for PipeSink {
        fn send_packets(&self, pkts: &[Bytes]) -> Result<(), NetstackError> {
            if let Some(ns) = self.peer.lock().as_ref() {
                for p in pkts {
                    ns.deliver_inbound(p);
                }
            }
            Ok(())
        }
    }
    let client_sink = Arc::new(PipeSink {
        peer: Mutex::new(None),
    });
    let server_sink = Arc::new(PipeSink {
        peer: Mutex::new(None),
    });
    let (tcp_tx, mut tcp_rx) = tokio::sync::mpsc::channel(8);
    let (udp_tx, mut udp_rx) = tokio::sync::mpsc::channel(8);
    let ns_client = ShardedNetstack::new(1280, 2, client_sink.clone());
    let ns_server = ShardedNetstack::new_with_inbound(1280, 2, server_sink.clone(), tcp_tx, udp_tx);
    *client_sink.peer.lock() = Some(ns_server.clone());
    *server_sink.peer.lock() = Some(ns_client.clone());
    let client_ip = IpAddr::V4(Ipv4Addr::new(100, 64, 0, 10));

    let fwd = Arc::clone(&forwarder);
    let accept_loop = tokio::spawn(async move {
        while let Some(conn) = tcp_rx.recv().await {
            let fwd = Arc::clone(&fwd);
            tokio::spawn(async move { fwd.handle_tcp(conn.src, conn.dst, conn.stream).await });
        }
    });

    // Blocked by a routing rule: the peer's connection is closed without reaching the proxy.
    let mut blocked = ns_client
        .dial_tcp(
            client_ip,
            "192.0.2.66:443".parse().unwrap(),
            Duration::from_secs(2),
        )
        .await
        .unwrap();
    let mut buf = [0u8; 1];
    let n = tokio::time::timeout(Duration::from_secs(2), blocked.read(&mut buf))
        .await
        .unwrap()
        .unwrap_or(0);
    assert_eq!(n, 0);

    // Fallback routes through the proxy, not straight out of the host.
    let dst: SocketAddr = "192.0.2.10:443".parse().unwrap();
    let mut stream = ns_client
        .dial_tcp(client_ip, dst, Duration::from_secs(2))
        .await
        .unwrap();
    stream.write_all(b"ex-tcp").await.unwrap();
    let mut reply = [0u8; 6];
    stream.read_exact(&mut reply).await.unwrap();
    assert_eq!(&reply, b"ex-tcp");
    assert_eq!(*recorded_target.lock(), Some(dst));
    server.await.unwrap();

    // UDP routed to a proxy has no relay here, so it is dropped rather than sent direct.
    let client_udp = ns_client
        .open_udp(client_ip, "192.0.2.10:53".parse().unwrap())
        .unwrap();
    client_udp.send(b"ex-udp").await.unwrap();
    let pkt = udp_rx.recv().await.unwrap();
    forwarder
        .handle_udp(pkt.src, pkt.dst, pkt.payload, Arc::clone(&ns_server))
        .await;
    assert!(forwarder.udp_nat.lock().is_empty());

    accept_loop.abort();
    ns_client.shutdown().await;
    ns_server.shutdown().await;
}

#[tokio::test]
async fn detour_never_rides_a_tailscale_outbound() {
    let mut cfg = Config::from_json_str(
        r#"{
            "endpoints": [{ "type": "tailscale", "tag": "ts0", "auth_key": "tskey-a" }],
            "route": { "final": "direct" }
        }"#,
    )
    .unwrap();
    cfg.ensure_builtin_nodes();
    let transport = CoreTailscaleTransport::with_outbounds(Some("ts0".into()), outbounds_for(&cfg));
    let err = transport
        .connect_tcp("192.0.2.1:443".parse().unwrap(), Duration::from_secs(1))
        .await
        .err()
        .expect("a detour through a tailnet must be refused");
    assert_eq!(err.kind(), io::ErrorKind::PermissionDenied, "{err}");
}

#[tokio::test]
async fn tailscale_manager_runtime_exit_node_and_missing_instance_errors() {
    let dir = tempdir().unwrap();
    let mut cfg = Config::from_json_str(
        r#"{
            "endpoints": [
                {
                    "type": "tailscale",
                    "tag": "ts-work",
                    "control_url": "http://127.0.0.1:9",
                    "advertise_tags": ["tag:laptop", "tag:dns"],
                    "advertise_exit_node": true
                },
                {
                    "type": "tailscale",
                    "tag": "ts-client",
                    "control_url": "http://127.0.0.1:9",
                    "exit_node": "old-exit"
                }
            ],
            "route": { "final": "direct" }
        }"#,
    )
    .unwrap();
    cfg.runtime_mut().data_dir = dir.path().to_string_lossy().into_owned();
    cfg.ensure_builtin_nodes();
    let manager = TailscaleManager::start_all_with_transport(
        &cfg,
        None,
        None,
        Arc::new(|_| {}),
        Arc::new(|ts| Arc::new(CoreTailscaleTransport::new(ts.detour.clone()))),
    )
    .await
    .unwrap();

    assert_eq!(
        manager.snapshot("ts-work").unwrap().advertise_tags,
        vec!["tag:laptop".to_owned(), "tag:dns".to_owned()]
    );
    assert!(matches!(
        manager.set_exit_node("missing", Some("x".into())),
        Err(TailscaleControlError::NotFound(_))
    ));
    assert!(matches!(
        manager.set_exit_node("ts-work", Some("exit-a".into())),
        Err(TailscaleControlError::Conflict(_))
    ));
    let updated = manager.set_exit_node("ts-client", None).unwrap();
    assert_eq!(updated.exit_node, None);
    let updated = manager
        .set_exit_node("ts-client", Some("exit-b".into()))
        .unwrap();
    assert_eq!(updated.exit_node.as_deref(), Some("exit-b"));
    assert!(matches!(
        manager.trigger_reauth("missing").await,
        Err(TailscaleControlError::NotFound(_))
    ));
    manager.shutdown().await;
}

#[test]
fn routing_rules_naming_a_tailscale_instance_compile() {
    let mut cfg = Config::from_json_str(
        r#"{
            "endpoints": [{ "type": "tailscale", "tag": "ts-home", "control_url": "http://127.0.0.1:9" }],
            "route": {
                "rules": [{ "domain_suffix": ["ts.net"], "outbound": "ts-home" }],
                "final": "ts-home"
            }
        }"#,
    )
    .unwrap();
    cfg.ensure_builtin_nodes();
    cfg.validate().unwrap();
    let router = honk_router::Router::from_config(&cfg.routing).unwrap();
    let plan = crate::control::ControlPlane::compile_routing_plan(&cfg, &router).unwrap();
    assert_eq!(
        plan.fallback.outbound,
        honk_ebpf_common::OutboundIndex::ControlPlaneRouting as u8
    );
}

#[derive(Default)]
struct TransportCounters {
    builds: AtomicUsize,
    tcp_connects: AtomicUsize,
    udp_binds: AtomicUsize,
}

struct CountingTransport {
    counters: Arc<TransportCounters>,
}

#[async_trait::async_trait]
impl honk_tailscale::transport::TailscaleTransport for CountingTransport {
    async fn connect_tcp(
        &self,
        _addr: SocketAddr,
        _timeout: Duration,
    ) -> io::Result<Box<dyn honk_tailscale::transport::AsyncReadWrite>> {
        self.counters.tcp_connects.fetch_add(1, Ordering::SeqCst);
        Err(io::Error::new(
            io::ErrorKind::ConnectionRefused,
            "blocked by CountingTransport",
        ))
    }

    async fn bind_udp(&self, _ipv6: bool) -> io::Result<Arc<tokio::net::UdpSocket>> {
        self.counters.udp_binds.fetch_add(1, Ordering::SeqCst);
        Err(io::Error::new(
            io::ErrorKind::ConnectionRefused,
            "blocked by CountingTransport",
        ))
    }
}

fn counting_transport_factory(counters: &Arc<TransportCounters>) -> TransportFactory {
    let counters = Arc::clone(counters);
    Arc::new(move |_| {
        counters.builds.fetch_add(1, Ordering::SeqCst);
        Arc::new(CountingTransport {
            counters: Arc::clone(&counters),
        })
    })
}

fn tailscale_config_for(data_dir: &Path, endpoints_json: &str) -> Config {
    let mut cfg = Config::from_json_str(&format!(
        r#"{{
            "endpoints": {endpoints_json},
            "route": {{ "final": "direct" }}
        }}"#
    ))
    .unwrap();
    cfg.runtime_mut().data_dir = data_dir.to_string_lossy().into_owned();
    cfg.ensure_builtin_nodes();
    cfg
}

fn single_ts_config(
    data_dir: &Path,
    name: &str,
    ephemeral: bool,
    auth_key: Option<&str>,
) -> Config {
    let auth = match auth_key {
        Some(k) => format!(r#", "auth_key": "{k}""#),
        None => String::new(),
    };
    tailscale_config_for(
        data_dir,
        &format!(
            r#"[{{
                "type": "tailscale",
                "tag": "{name}",
                "control_url": "http://127.0.0.1:9",
                "ephemeral": {ephemeral}{auth}
            }}]"#
        ),
    )
}

/// Criterion 1: legacy `tailscale_state` row only -> dedicated identity file created, same keys
/// loaded, legacy DB row retained, and second load reads from the dedicated file.
#[tokio::test]
async fn criterion1_migration_from_legacy_db_row_creates_file_retains_row_and_reloads_from_file() {
    let dir = tempdir().unwrap();
    let legacy = NodeIdentity::generate();
    let legacy_bytes = legacy.to_json_bytes().unwrap();

    let db = Arc::new(StateDb::open(dir.path()).unwrap());
    save_tailscale_identity_with_timestamp(&db, "ts-mig", 1_700_000_100, &legacy_bytes).unwrap();
    let id_path = tailscale_identity_path(dir.path(), "ts-mig");
    assert!(!id_path.exists(), "no identity file before migration");

    let cfg = single_ts_config(dir.path(), "ts-mig", false, Some("tskey-auth-mig"));
    let counters = Arc::new(TransportCounters::default());
    let mgr1 = TailscaleManager::start_all_with_transport(
        &cfg,
        Some(Arc::clone(&db)),
        None,
        Arc::new(|_| {}),
        counting_transport_factory(&counters),
    )
    .await
    .unwrap();
    assert_eq!(mgr1.identity("ts-mig"), Some(&legacy));
    assert!(id_path.is_file(), "migration must create identity file");
    // Legacy DB row must be retained for rollback compatibility.
    let db_row = load_tailscale_identity_record(&db, "ts-mig")
        .unwrap()
        .expect("legacy DB row must be retained after migration");
    assert_eq!(
        NodeIdentity::from_json_bytes(&db_row.record).unwrap(),
        legacy
    );
    mgr1.shutdown().await;
    drop(db);

    // Second load reads directly from the dedicated file even without opening/needing honk.db.
    std::fs::remove_file(dir.path().join("state/honk.db")).unwrap();
    let mgr2 = TailscaleManager::start_all_with_transport(
        &cfg,
        None,
        None,
        Arc::new(|_| {}),
        counting_transport_factory(&counters),
    )
    .await
    .unwrap();
    assert_eq!(mgr2.identity("ts-mig"), Some(&legacy));
    mgr2.shutdown().await;
}

/// Criterion 2: dedicated identity file present + `honk.db` deleted, rebuilt empty, or upgraded to
/// an unsupported newer schema -> same identity loaded with no new registration.
#[tokio::test]
async fn criterion2_decoupling_survives_deleted_rebuilt_and_unsupported_honk_db() {
    let dir = tempdir().unwrap();
    let cfg = single_ts_config(
        dir.path(),
        "ts-decouple",
        false,
        Some("tskey-auth-decouple"),
    );
    let counters = Arc::new(TransportCounters::default());

    let db1 = Arc::new(StateDb::open(dir.path()).unwrap());
    let mgr1 = TailscaleManager::start_all_with_transport(
        &cfg,
        Some(Arc::clone(&db1)),
        None,
        Arc::new(|_| {}),
        counting_transport_factory(&counters),
    )
    .await
    .unwrap();
    let original = mgr1.identity("ts-decouple").unwrap().clone();
    mgr1.shutdown().await;
    drop(db1);

    // (a) Delete honk.db and rebuild it completely empty.
    for f in ["honk.db", "honk.db-wal", "honk.db-shm"] {
        let _ = std::fs::remove_file(dir.path().join("state").join(f));
    }
    let empty_db = Arc::new(StateDb::open(dir.path()).unwrap());
    assert!(
        load_tailscale_identity_record(&empty_db, "ts-decouple")
            .unwrap()
            .is_none()
    );
    let mgr2 = TailscaleManager::start_all_with_transport(
        &cfg,
        Some(Arc::clone(&empty_db)),
        None,
        Arc::new(|_| {}),
        counting_transport_factory(&counters),
    )
    .await
    .unwrap();
    assert_eq!(mgr2.identity("ts-decouple"), Some(&original));
    // Rebuilt DB should also be re-mirrored for rollback parity.
    assert!(
        load_tailscale_identity_record(&empty_db, "ts-decouple")
            .unwrap()
            .is_some()
    );
    mgr2.shutdown().await;
    drop(empty_db);

    // (b) Bump honk.db user_version past SCHEMA_VERSION (rollback onto newer schema).
    let db_path = dir.path().join("state/honk.db");
    {
        let conn = rusqlite::Connection::open(&db_path).unwrap();
        let future = honk_provider::state::SCHEMA_VERSION + 1;
        conn.execute_batch(&format!("PRAGMA user_version = {future};"))
            .unwrap();
    }
    assert_eq!(
        StateDb::open(dir.path()).unwrap_err(),
        StateError::Unsupported
    );
    let mgr3 = TailscaleManager::start_all_with_transport(
        &cfg,
        None,
        None,
        Arc::new(|_| {}),
        counting_transport_factory(&counters),
    )
    .await
    .unwrap();
    assert_eq!(mgr3.identity("ts-decouple"), Some(&original));
    mgr3.shutdown().await;
}

/// Criterion 3: rollback mirror — when identity file and legacy DB row differ, newer `updated_at`
/// wins, ties go to the file, the loser is re-synced, and rotation callback persists without DB.
#[tokio::test]
async fn criterion3_rollback_mirror_newer_updated_at_wins_ties_go_to_file_and_resyncs_loser() {
    let dir = tempdir().unwrap();
    let db = Arc::new(StateDb::open(dir.path()).unwrap());
    let id_a = NodeIdentity::generate();
    let id_b = NodeIdentity::generate();
    let id_c = NodeIdentity::generate();
    assert_ne!(id_a, id_b);
    let bytes_a = id_a.to_json_bytes().unwrap();
    let bytes_b = id_b.to_json_bytes().unwrap();

    let ts = TailscaleConfig {
        name: "ts-mirror".into(),
        ..Default::default()
    };
    let root = InstanceRoot {
        root: dir.path().to_path_buf(),
        db: Some(Arc::clone(&db)),
        db_open_error: None,
    };

    // Case 1: DB row is strictly newer (e.g. rotated by an older binary during rollback).
    save_tailscale_identity_file(dir.path(), "ts-mirror", 100, &bytes_a).unwrap();
    save_tailscale_identity_with_timestamp(&db, "ts-mirror", 200, &bytes_b).unwrap();
    let loaded = load_or_create_identity(&ts, &root, &root).unwrap();
    assert_eq!(loaded, id_b, "newer DB row must win");
    let synced_file = load_tailscale_identity_file(dir.path(), "ts-mirror")
        .unwrap()
        .unwrap();
    assert_eq!(synced_file.updated_at, 200);
    assert_eq!(
        NodeIdentity::from_json_bytes(&synced_file.record).unwrap(),
        id_b
    );

    // Case 2: Identity file is strictly newer -> file wins and DB row is re-synced.
    save_tailscale_identity_file(dir.path(), "ts-mirror", 300, &bytes_a).unwrap();
    let loaded = load_or_create_identity(&ts, &root, &root).unwrap();
    assert_eq!(loaded, id_a, "newer identity file must win");
    let synced_db = load_tailscale_identity_record(&db, "ts-mirror")
        .unwrap()
        .unwrap();
    assert_eq!(synced_db.updated_at, 300);
    assert_eq!(
        NodeIdentity::from_json_bytes(&synced_db.record).unwrap(),
        id_a
    );

    // Case 3: Equal timestamps (tie) -> identity file wins and DB row is re-synced.
    save_tailscale_identity_file(dir.path(), "ts-mirror", 400, &bytes_a).unwrap();
    save_tailscale_identity_with_timestamp(&db, "ts-mirror", 400, &bytes_b).unwrap();
    let loaded = load_or_create_identity(&ts, &root, &root).unwrap();
    assert_eq!(loaded, id_a, "tie must go to identity file");
    let synced_db = load_tailscale_identity_record(&db, "ts-mirror")
        .unwrap()
        .unwrap();
    assert_eq!(
        NodeIdentity::from_json_bytes(&synced_db.record).unwrap(),
        id_a
    );

    // Rotation callback works with DB = None (primary file updated) and DB = Some (dual-written).
    let cb_no_db = build_identity_rotation_cb(dir.path().to_path_buf(), None, "ts-mirror".into());
    cb_no_db(&id_c);
    let after_rot_file = load_tailscale_identity_file(dir.path(), "ts-mirror")
        .unwrap()
        .unwrap();
    assert_eq!(
        NodeIdentity::from_json_bytes(&after_rot_file.record).unwrap(),
        id_c
    );

    let cb_with_db = build_identity_rotation_cb(
        dir.path().to_path_buf(),
        Some(Arc::clone(&db)),
        "ts-mirror".into(),
    );
    cb_with_db(&id_b);
    let after_dual_file = load_tailscale_identity_file(dir.path(), "ts-mirror")
        .unwrap()
        .unwrap();
    let after_dual_db = load_tailscale_identity_record(&db, "ts-mirror")
        .unwrap()
        .unwrap();
    assert_eq!(
        NodeIdentity::from_json_bytes(&after_dual_file.record).unwrap(),
        id_b
    );
    assert_eq!(
        NodeIdentity::from_json_bytes(&after_dual_db.record).unwrap(),
        id_b
    );
}

/// Criterion 4: no identity file and no active DB row, but `honk.db.v<N>.bak` holds the row ->
/// newest version is recovered read-only, identity file is materialized, and DB is mirrored.
#[tokio::test]
async fn criterion4_bak_recovery_uses_newest_version_and_materializes_identity_file() {
    let dir = tempdir().unwrap();
    let db = StateDb::open(dir.path()).unwrap();
    drop(db);

    let state_dir = dir.path().join("state");
    let db_path = state_dir.join("honk.db");
    let id_v4 = NodeIdentity::generate();
    let id_v5 = NodeIdentity::generate();
    assert_ne!(id_v4, id_v5);

    let bak_v4 = state_dir.join("honk.db.v4.bak");
    let bak_v5 = state_dir.join("honk.db.v5.bak");
    std::fs::copy(&db_path, &bak_v4).unwrap();
    std::fs::copy(&db_path, &bak_v5).unwrap();
    {
        let c4 = rusqlite::Connection::open(&bak_v4).unwrap();
        c4.execute(
            "INSERT INTO tailscale_state (name, updated_at, record) VALUES (?1, ?2, ?3)",
            rusqlite::params!["ts-bak", 400i64, id_v4.to_json_bytes().unwrap()],
        )
        .unwrap();
        c4.execute_batch("PRAGMA user_version = 4;").unwrap();
    }
    {
        let c5 = rusqlite::Connection::open(&bak_v5).unwrap();
        c5.execute(
            "INSERT INTO tailscale_state (name, updated_at, record) VALUES (?1, ?2, ?3)",
            rusqlite::params!["ts-bak", 500i64, id_v5.to_json_bytes().unwrap()],
        )
        .unwrap();
        c5.execute_batch("PRAGMA user_version = 5;").unwrap();
    }

    let empty_db = Arc::new(StateDb::open(dir.path()).unwrap());
    let cfg = single_ts_config(dir.path(), "ts-bak", false, Some("tskey-auth-bak"));
    let counters = Arc::new(TransportCounters::default());
    let mgr = TailscaleManager::start_all_with_transport(
        &cfg,
        Some(Arc::clone(&empty_db)),
        None,
        Arc::new(|_| {}),
        counting_transport_factory(&counters),
    )
    .await
    .unwrap();

    assert_eq!(mgr.identity("ts-bak"), Some(&id_v5));
    let materialized = load_tailscale_identity_file(dir.path(), "ts-bak")
        .unwrap()
        .expect("recovered identity must be materialized to identity file");
    assert_eq!(
        NodeIdentity::from_json_bytes(&materialized.record).unwrap(),
        id_v5
    );
    let mirrored = load_tailscale_identity_record(&empty_db, "ts-bak")
        .unwrap()
        .expect("recovered identity must be mirrored into open honk.db");
    assert_eq!(
        NodeIdentity::from_json_bytes(&mirrored.record).unwrap(),
        id_v5
    );
    mgr.shutdown().await;
}

/// Criterion 5: non-ephemeral instance with missing/corrupt identity and no usable recovery fails
/// closed with an explicit error, starts zero engines, and never sends `auth_key`.
#[tokio::test]
async fn criterion5_fail_closed_blocks_startup_and_never_sends_auth_key() {
    // (a) Pre-migration backup exists without a row for this instance.
    {
        let dir = tempdir().unwrap();
        let db = StateDb::open(dir.path()).unwrap();
        drop(db);
        let state_dir = dir.path().join("state");
        std::fs::copy(state_dir.join("honk.db"), state_dir.join("honk.db.v5.bak")).unwrap();

        let empty_db = Arc::new(StateDb::open(dir.path()).unwrap());
        let cfg = single_ts_config(dir.path(), "ts-lost", false, Some("tskey-auth-never-send"));
        let counters = Arc::new(TransportCounters::default());
        let err = TailscaleManager::start_all_with_transport(
            &cfg,
            Some(empty_db),
            None,
            Arc::new(|_| {}),
            counting_transport_factory(&counters),
        )
        .await
        .err()
        .expect("backup without row must fail closed");
        let msg = err.to_string();
        assert!(msg.contains("ts-lost"), "error must name instance: {msg}");
        assert!(
            msg.contains("honk.db.v*.bak"),
            "error must describe backup evidence: {msg}"
        );
        assert_eq!(counters.builds.load(Ordering::SeqCst), 0);
        assert_eq!(counters.tcp_connects.load(Ordering::SeqCst), 0);
        assert_eq!(counters.udp_binds.load(Ordering::SeqCst), 0);
        assert!(!tailscale_identity_path(dir.path(), "ts-lost").exists());
    }

    // (b) Unsupported newer honk.db schema on rollback, no identity file.
    {
        let dir = tempdir().unwrap();
        let db = StateDb::open(dir.path()).unwrap();
        drop(db);
        let conn = rusqlite::Connection::open(dir.path().join("state/honk.db")).unwrap();
        let future = honk_provider::state::SCHEMA_VERSION + 1;
        conn.execute_batch(&format!("PRAGMA user_version = {future};"))
            .unwrap();
        drop(conn);

        let cfg = single_ts_config(
            dir.path(),
            "ts-unsupported",
            false,
            Some("tskey-auth-never-send"),
        );
        let counters = Arc::new(TransportCounters::default());
        let err = TailscaleManager::start_all_with_transport(
            &cfg,
            None,
            None,
            Arc::new(|_| {}),
            counting_transport_factory(&counters),
        )
        .await
        .err()
        .expect("unsupported honk.db with no identity file must fail closed");
        assert!(err.to_string().contains("ts-unsupported"), "{err}");
        assert_eq!(counters.builds.load(Ordering::SeqCst), 0);
        assert_eq!(counters.tcp_connects.load(Ordering::SeqCst), 0);
        assert_eq!(counters.udp_binds.load(Ordering::SeqCst), 0);
    }

    // (c) Corrupt honk.db on disk, no identity file.
    {
        let dir = tempdir().unwrap();
        let db = StateDb::open(dir.path()).unwrap();
        drop(db);
        std::fs::write(dir.path().join("state/honk.db"), b"not a sqlite database").unwrap();

        let cfg = single_ts_config(
            dir.path(),
            "ts-corrupt-db",
            false,
            Some("tskey-auth-never-send"),
        );
        let counters = Arc::new(TransportCounters::default());
        let err = TailscaleManager::start_all_with_transport(
            &cfg,
            None,
            None,
            Arc::new(|_| {}),
            counting_transport_factory(&counters),
        )
        .await
        .err()
        .expect("corrupt honk.db with no identity file must fail closed");
        assert!(err.to_string().contains("ts-corrupt-db"), "{err}");
        assert_eq!(counters.builds.load(Ordering::SeqCst), 0);
        assert_eq!(counters.tcp_connects.load(Ordering::SeqCst), 0);
        assert_eq!(counters.udp_binds.load(Ordering::SeqCst), 0);
    }

    // (d) Corrupt identity file with no DB or .bak fallback.
    {
        let dir = tempdir().unwrap();
        let id = NodeIdentity::generate();
        save_tailscale_identity_file(
            dir.path(),
            "ts-corrupt-file",
            100,
            &id.to_json_bytes().unwrap(),
        )
        .unwrap();
        std::fs::write(
            tailscale_identity_path(dir.path(), "ts-corrupt-file"),
            b"{broken-json",
        )
        .unwrap();

        let cfg = single_ts_config(
            dir.path(),
            "ts-corrupt-file",
            false,
            Some("tskey-auth-never-send"),
        );
        let counters = Arc::new(TransportCounters::default());
        let err = TailscaleManager::start_all_with_transport(
            &cfg,
            None,
            None,
            Arc::new(|_| {}),
            counting_transport_factory(&counters),
        )
        .await
        .err()
        .expect("corrupt identity file with no fallback must fail closed");
        let msg = err.to_string();
        assert!(msg.contains("ts-corrupt-file"), "{msg}");
        assert!(msg.contains("corrupt identity file"), "{msg}");
        assert_eq!(counters.builds.load(Ordering::SeqCst), 0);
        assert_eq!(counters.tcp_connects.load(Ordering::SeqCst), 0);
        assert_eq!(counters.udp_binds.load(Ordering::SeqCst), 0);
    }

    // (e) Multi-instance all-or-nothing: one valid instance + one broken instance -> zero engines started.
    {
        let dir = tempdir().unwrap();
        let ok_id = NodeIdentity::generate();
        save_tailscale_identity_file(dir.path(), "ts-ok", 100, &ok_id.to_json_bytes().unwrap())
            .unwrap();
        save_tailscale_identity_file(dir.path(), "ts-bad", 100, &ok_id.to_json_bytes().unwrap())
            .unwrap();
        std::fs::write(tailscale_identity_path(dir.path(), "ts-bad"), b"corrupt").unwrap();

        let cfg = tailscale_config_for(
            dir.path(),
            r#"[
                { "type": "tailscale", "tag": "ts-ok", "control_url": "http://127.0.0.1:9", "auth_key": "tskey-1" },
                { "type": "tailscale", "tag": "ts-bad", "control_url": "http://127.0.0.1:9", "auth_key": "tskey-2" }
            ]"#,
        );
        let counters = Arc::new(TransportCounters::default());
        let err = TailscaleManager::start_all_with_transport(
            &cfg,
            None,
            None,
            Arc::new(|_| {}),
            counting_transport_factory(&counters),
        )
        .await
        .err()
        .expect("any failing instance must block all engines from starting");
        assert!(err.to_string().contains("ts-bad"), "{err}");
        assert_eq!(counters.builds.load(Ordering::SeqCst), 0);
        assert_eq!(counters.tcp_connects.load(Ordering::SeqCst), 0);
        assert_eq!(counters.udp_binds.load(Ordering::SeqCst), 0);
    }
}

/// Criterion 6: fresh install on an empty data dir generates a new identity, writes & verifies the
/// identity file BEFORE engine start, and reload returns the exact same identity.
#[tokio::test]
async fn criterion6_fresh_install_writes_identity_file_before_engine_start_and_reloads() {
    let dir = tempdir().unwrap();
    let cfg = single_ts_config(dir.path(), "ts-fresh", false, None);
    let expected_path = tailscale_identity_path(dir.path(), "ts-fresh");
    assert!(!expected_path.exists());

    let seen_file_before_engine = Arc::new(AtomicUsize::new(0));
    let seen_flag = Arc::clone(&seen_file_before_engine);
    let check_root = dir.path().to_path_buf();
    let counters = Arc::new(TransportCounters::default());
    let factory_counters = Arc::clone(&counters);
    let mgr1 = TailscaleManager::start_all_with_transport(
        &cfg,
        None,
        None,
        Arc::new(|_| {}),
        Arc::new(move |_| {
            // Transport factory runs immediately before TailscaleEngine::start_with_options.
            if load_tailscale_identity_file(&check_root, "ts-fresh")
                .unwrap()
                .is_some()
            {
                seen_flag.fetch_add(1, Ordering::SeqCst);
            }
            factory_counters.builds.fetch_add(1, Ordering::SeqCst);
            Arc::new(CountingTransport {
                counters: Arc::clone(&factory_counters),
            })
        }),
    )
    .await
    .unwrap();

    assert_eq!(
        seen_file_before_engine.load(Ordering::SeqCst),
        1,
        "identity file must already be persisted before engine construction"
    );
    let id1 = mgr1.identity("ts-fresh").unwrap().clone();
    mgr1.shutdown().await;

    let mgr2 = TailscaleManager::start_all_with_transport(
        &cfg,
        None,
        None,
        Arc::new(|_| {}),
        counting_transport_factory(&counters),
    )
    .await
    .unwrap();
    assert_eq!(mgr2.identity("ts-fresh"), Some(&id1));
    mgr2.shutdown().await;
}

/// Criterion 7: ephemeral instances create no identity file and keep existing in-memory behavior
/// even when on-disk DB state is corrupt.
#[tokio::test]
async fn criterion7_ephemeral_creates_no_file_and_unaffected_by_state_loss() {
    let dir = tempdir().unwrap();
    let db = StateDb::open(dir.path()).unwrap();
    drop(db);
    std::fs::write(dir.path().join("state/honk.db"), b"corrupt-db-bytes").unwrap();

    let cfg = single_ts_config(dir.path(), "ts-eph", true, Some("tskey-auth-eph"));
    let counters = Arc::new(TransportCounters::default());
    let mgr1 = TailscaleManager::start_all_with_transport(
        &cfg,
        None,
        None,
        Arc::new(|_| {}),
        counting_transport_factory(&counters),
    )
    .await
    .unwrap();
    let id1 = mgr1.identity("ts-eph").unwrap().clone();
    assert!(
        !tailscale_identity_path(dir.path(), "ts-eph").exists(),
        "ephemeral instance must never create an identity file"
    );
    mgr1.shutdown().await;

    let mgr2 = TailscaleManager::start_all_with_transport(
        &cfg,
        None,
        None,
        Arc::new(|_| {}),
        counting_transport_factory(&counters),
    )
    .await
    .unwrap();
    assert_ne!(
        mgr2.identity("ts-eph"),
        Some(&id1),
        "ephemeral instance generates a fresh in-memory identity per start"
    );
    assert!(!tailscale_identity_path(dir.path(), "ts-eph").exists());
    mgr2.shutdown().await;
}

/// Criterion 8: identity directory and file are created with private permissions (0700 / 0600),
/// and loose permissions or a symlinked identity path are refused fail-closed.
#[tokio::test]
async fn criterion8_private_permissions_and_symlink_or_loose_perms_refused() {
    use std::os::unix::fs::{PermissionsExt as _, symlink};

    let dir = tempdir().unwrap();
    let cfg = single_ts_config(dir.path(), "ts-perm", false, Some("tskey-auth-perm"));
    let counters = Arc::new(TransportCounters::default());

    let mgr = TailscaleManager::start_all_with_transport(
        &cfg,
        None,
        None,
        Arc::new(|_| {}),
        counting_transport_factory(&counters),
    )
    .await
    .unwrap();
    mgr.shutdown().await;

    let state_dir = dir.path().join("state");
    let ts_dir = state_dir.join("tailscale");
    let id_path = tailscale_identity_path(dir.path(), "ts-perm");
    assert_eq!(
        std::fs::metadata(&state_dir).unwrap().permissions().mode() & 0o777,
        0o700
    );
    assert_eq!(
        std::fs::metadata(&ts_dir).unwrap().permissions().mode() & 0o777,
        0o700
    );
    assert_eq!(
        std::fs::metadata(&id_path).unwrap().permissions().mode() & 0o777,
        0o600
    );

    // Loose permissions on identity file -> refused before starting any engine.
    let loose_counters = Arc::new(TransportCounters::default());
    std::fs::set_permissions(&id_path, std::fs::Permissions::from_mode(0o644)).unwrap();
    let err = TailscaleManager::start_all_with_transport(
        &cfg,
        None,
        None,
        Arc::new(|_| {}),
        counting_transport_factory(&loose_counters),
    )
    .await
    .err()
    .expect("loose permissions on identity file must be refused");
    assert!(err.to_string().contains("ts-perm"), "{err}");
    assert_eq!(loose_counters.builds.load(Ordering::SeqCst), 0);

    // Symlinked identity path -> refused before starting any engine.
    let symlink_counters = Arc::new(TransportCounters::default());
    let decoy = dir.path().join("decoy.identity.json");
    std::fs::copy(&id_path, &decoy).unwrap();
    std::fs::set_permissions(&decoy, std::fs::Permissions::from_mode(0o600)).unwrap();
    std::fs::remove_file(&id_path).unwrap();
    symlink(&decoy, &id_path).unwrap();

    let err = TailscaleManager::start_all_with_transport(
        &cfg,
        None,
        None,
        Arc::new(|_| {}),
        counting_transport_factory(&symlink_counters),
    )
    .await
    .err()
    .expect("symlinked identity path must be refused");
    assert!(err.to_string().contains("ts-perm"), "{err}");
    assert!(err.to_string().contains("symlink"), "{err}");
    assert_eq!(symlink_counters.builds.load(Ordering::SeqCst), 0);
}
