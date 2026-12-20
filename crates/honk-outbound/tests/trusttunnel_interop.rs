//! Unit and official-endpoint interop tests for TrustTunnel (`honk-outbound`).
//!
//! To run the official TrustTunnel v1.3.1 interop test against
//! <https://github.com/TrustTunnel/TrustTunnel/releases/tag/v1.3.1>:
//! ```sh
//! curl -fsSL https://github.com/TrustTunnel/TrustTunnel/releases/download/v1.3.1/trusttunnel-v1.3.1-linux-x86_64.tar.gz \
//!   | tar -xz -C /tmp
//! HONK_TRUSTTUNNEL_BIN=/tmp/trusttunnel_endpoint \
//!   cargo test -p honk-outbound --test trusttunnel_interop -- --ignored
//! ```

use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use honk_config::Config;
use honk_config::types::NodeProtocol;
use honk_outbound::proxy::TcpOutbound;
use honk_outbound::proxy::trusttunnel::TrustTunnelHandler;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const OFFICIAL_RELEASE_TAG: &str = "v1.3.1";

#[test]
fn trusttunnel_config_aliases_and_mutual_exclusion() {
    let json = r#"{
        "outbounds": [
            {
                "tag": "tt-h2",
                "type": "trust-tunnel",
                "server": "example.com",
                "server_port": 443,
                "username": "alice",
                "password": "secret",
                "h3": false,
                "sni": "cdn.example.com",
                "skip-cert-verify": true,
                "health-check": false,
                "max-streams": 3,
                "client-random-auth-key": "00112233445566778899aabbccddeeff",
                "headers": { "X-Probe": "val-<random-string>" }
            }
        ]
    }"#;
    let cfg = Config::from_json_str(json).expect("parse trusttunnel node with aliases");
    let nodes: Vec<_> = cfg.nodes().collect();
    assert_eq!(nodes.len(), 1);
    let node = nodes[0];
    assert_eq!(node.protocol(), NodeProtocol::TrustTunnel);
    node.validate().expect("valid trusttunnel node");
    let tt = node.trust_tunnel().expect("trust_tunnel config");
    assert!(!tt.quic);
    assert!(!tt.health_check_enabled());
    assert_eq!(tt.max_streams, Some(3));
    assert_eq!(tt.tls.sni.as_deref(), Some("cdn.example.com"));
    assert!(tt.tls.skip_cert_verify);
    assert_eq!(
        tt.client_random_auth_key.as_deref(),
        Some("00112233445566778899aabbccddeeff")
    );

    // max_connections and max_streams are mutually exclusive.
    let bad_mutex = json.replace(
        r#""max-streams": 3"#,
        r#""max-connections": 2, "max-streams": 3"#,
    );
    let err = Config::from_json_str(&bad_mutex)
        .and_then(|c| c.nodes().next().expect("node").validate())
        .expect_err("expected mutual exclusion error");
    assert!(err.to_string().contains("mutually exclusive"), "{err}");

    // Odd-length hex client_random_auth_key is rejected.
    let bad_hex = json.replace("00112233445566778899aabbccddeeff", "abc");
    assert!(
        Config::from_json_str(&bad_hex)
            .and_then(|c| c.nodes().next().expect("node").validate())
            .is_err()
    );
}

#[tokio::test]
async fn trusttunnel_phase1_rejects_quic_and_outbound_client_random_key() {
    let handler = TrustTunnelHandler::new();
    let target: SocketAddr = "127.0.0.1:80".parse().unwrap();

    let quic_json = r#"{
        "outbounds": [{
            "tag": "tt-h3",
            "type": "trusttunnel",
            "server": "127.0.0.1",
            "server_port": 443,
            "username": "alice",
            "password": "secret",
            "h3": true
        }]
    }"#;
    let quic_cfg = Config::from_json_str(quic_json).expect("parse h3 node");
    let quic_node = quic_cfg.nodes().next().expect("h3 node");
    let err = match handler
        .dial(quic_node, target, None, Duration::from_secs(2))
        .await
    {
        Ok(_) => panic!("Phase 1 must reject quic: true"),
        Err(err) => err,
    };
    assert!(err.to_string().contains("Phase 2"), "{err}");

    let crak_json = r#"{
        "outbounds": [{
            "tag": "tt-crak",
            "type": "trusttunnel",
            "server": "127.0.0.1",
            "server_port": 443,
            "username": "alice",
            "password": "secret",
            "client-random-auth-key": "00112233445566778899aabbccddeeff"
        }]
    }"#;
    let crak_cfg = Config::from_json_str(crak_json).expect("parse crak node");
    let crak_node = crak_cfg.nodes().next().expect("crak node");
    let err = match handler
        .dial(crak_node, target, None, Duration::from_secs(2))
        .await
    {
        Ok(_) => panic!("Phase 1 must reject outbound client_random_auth_key"),
        Err(err) => err,
    };
    assert!(err.to_string().contains("Phase 2"), "{err}");
}

struct ChildGuard(Child);

impl Drop for ChildGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn free_tcp_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .expect("bind ephemeral port")
        .local_addr()
        .expect("local addr")
        .port()
}

/// Official `TrustTunnel/TrustTunnel` `v1.3.1` endpoint TCP CONNECT interop test.
#[tokio::test]
#[ignore = "requires HONK_TRUSTTUNNEL_BIN pointing to official TrustTunnel v1.3.1 endpoint binary"]
async fn trusttunnel_official_endpoint_v131_tcp_echo() {
    let bin: PathBuf = std::env::var_os("HONK_TRUSTTUNNEL_BIN")
        .unwrap_or_else(|| {
            panic!("set HONK_TRUSTTUNNEL_BIN to trusttunnel_endpoint ({OFFICIAL_RELEASE_TAG})")
        })
        .into();
    assert!(bin.is_file(), "binary not found: {}", bin.display());

    let dir = tempfile::tempdir().expect("tempdir");
    let cert = rcgen::generate_simple_self_signed(vec!["localhost".to_owned()])
        .expect("generate self-signed cert");
    let cert_path = dir.path().join("cert.pem");
    let key_path = dir.path().join("key.pem");
    std::fs::write(&cert_path, cert.cert.pem()).expect("write cert.pem");
    std::fs::write(&key_path, cert.signing_key.serialize_pem()).expect("write key.pem");

    let listen_port = free_tcp_port();
    let creds_path = dir.path().join("credentials.toml");
    std::fs::write(
        &creds_path,
        "[[client]]\nusername = \"alice\"\npassword = \"secret\"\n",
    )
    .expect("write credentials.toml");

    let vpn_path = dir.path().join("vpn.toml");
    std::fs::write(
        &vpn_path,
        format!(
            "listen_address = \"127.0.0.1:{listen_port}\"\ncredentials_file = \"{}\"\nallow_private_network_connections = true\n\n[listen_protocols.http2]\ninitial_connection_window_size = 8388608\ninitial_stream_window_size = 4194304\nmax_concurrent_streams = 1024\nmax_frame_size = 65536\nheader_table_size = 65536\n\n[forward_protocol.direct]\n",
            creds_path.display()
        ),
    )
    .expect("write vpn.toml");

    let hosts_path = dir.path().join("hosts.toml");
    std::fs::write(
        &hosts_path,
        format!(
            "[[main_hosts]]\nhostname = \"localhost\"\ncert_chain_path = \"{}\"\nprivate_key_path = \"{}\"\n",
            cert_path.display(),
            key_path.display()
        ),
    )
    .expect("write hosts.toml");

    let child = Command::new(&bin)
        .arg(&vpn_path)
        .arg(&hosts_path)
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("spawn official trusttunnel_endpoint");
    let _guard = ChildGuard(child);

    // Wait briefly for the listener socket to accept TCP connections.
    let server_addr: SocketAddr = format!("127.0.0.1:{listen_port}").parse().unwrap();
    let mut ready = false;
    for _ in 0..40 {
        if tokio::net::TcpStream::connect(server_addr).await.is_ok() {
            ready = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(
        ready,
        "official trusttunnel_endpoint did not bind {server_addr}"
    );

    // Start local TCP echo backend.
    let echo = TcpListener::bind("127.0.0.1:0").await.expect("bind echo");
    let echo_addr = echo.local_addr().expect("echo addr");
    tokio::spawn(async move {
        if let Ok((mut s, _)) = echo.accept().await {
            let mut buf = [0u8; 4096];
            if let Ok(n) = s.read(&mut buf).await {
                let _ = s.write_all(&buf[..n]).await;
            }
        }
    });

    let node_json = format!(
        r#"{{
            "outbounds": [{{
                "tag": "tt-official",
                "type": "trusttunnel",
                "server": "127.0.0.1",
                "server_port": {listen_port},
                "username": "alice",
                "password": "secret",
                "sni": "localhost",
                "skip-cert-verify": true
            }}]
        }}"#
    );
    let node_cfg = Config::from_json_str(&node_json).expect("parse node");
    let node = node_cfg.nodes().next().expect("node");
    let handler = TrustTunnelHandler::new();
    let mut proxy = handler
        .dial(node, echo_addr, None, Duration::from_secs(5))
        .await
        .expect("dial official trusttunnel_endpoint");

    let payload = b"honk-trusttunnel-v1.3.1-echo";
    proxy
        .stream
        .write_all(payload)
        .await
        .expect("write echo payload");
    let mut reply = vec![0u8; payload.len()];
    proxy
        .stream
        .read_exact(&mut reply)
        .await
        .expect("read echo reply");
    assert_eq!(reply.as_slice(), payload);
}
