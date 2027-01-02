//! Feature-set acceptance tests for issue #362 (light protocols always on,
//! heavy protocols fail closed with named feature errors, naive inbound stays
//! independent of `naive_outbound`).

use std::io::{Read as _, Write as _};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

fn serve_socks_echo() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            std::thread::spawn(move || {
                let mut stream = stream;
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let mut greeting = [0u8; 2];
                if stream.read_exact(&mut greeting).is_err() {
                    return;
                }
                let mut methods = vec![0u8; greeting[1].into()];
                if stream.read_exact(&mut methods).is_err() {
                    return;
                }
                if stream.write_all(&[5, 0]).is_err() {
                    return;
                }
                let mut req = [0u8; 10];
                if stream.read_exact(&mut req).is_err() {
                    return;
                }
                if stream.write_all(&[5, 0, 0, 1, 0, 0, 0, 0, 0, 0]).is_err() {
                    return;
                }
                let mut buf = [0u8; 256];
                if let Ok(n) = stream.read(&mut buf)
                    && n > 0
                {
                    let _ = stream.write_all(&buf[..n]);
                }
            });
        }
    });
    addr
}

fn round_trip_socks_echo(inbound_port: u16, payload: &[u8]) -> std::io::Result<Vec<u8>> {
    let mut stream = TcpStream::connect(("127.0.0.1", inbound_port))?;
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    stream.write_all(&[5, 1, 0])?;
    let mut method = [0u8; 2];
    stream.read_exact(&mut method)?;
    if method != [5, 0] {
        return Err(std::io::Error::other("unexpected socks5 method"));
    }
    stream.write_all(&[5, 1, 0, 1, 192, 0, 2, 1, 0, 80])?;
    let mut reply = [0u8; 10];
    stream.read_exact(&mut reply)?;
    if reply[1] != 0 {
        return Err(std::io::Error::other("socks5 connect rejected"));
    }
    stream.write_all(payload)?;
    let mut out = vec![0u8; payload.len()];
    stream.read_exact(&mut out)?;
    Ok(out)
}

#[test]
fn minimal_build_serves_light_inbound_and_outbound_end_to_end() {
    let upstream = serve_socks_echo();
    let inbound_port = free_port();
    let directory = tempfile::tempdir().unwrap();
    let config = directory.path().join("config.json");
    let log = directory.path().join("log");
    let source = serde_json::json!({
        "inbounds": [{
            "type": "mixed",
            "tag": "mixed-in",
            "listen": "127.0.0.1",
            "listen_port": inbound_port
        }],
        "outbounds": [{
            "type": "socks",
            "tag": "socks-out",
            "server": "127.0.0.1",
            "server_port": upstream.port()
        }],
        "route": { "final": "socks-out" },
        "experimental": { "runtime": {
            "data_dir": directory.path().join("data")
        }}
    });
    std::fs::write(&config, source.to_string()).unwrap();
    let output = std::fs::File::create(&log).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_honk-box"))
        .arg("--config")
        .arg(&config)
        .env("HONK_RUNTIME_DIR", directory.path())
        .stdin(Stdio::null())
        .stderr(output.try_clone().unwrap())
        .stdout(output)
        .spawn()
        .unwrap();
    let payload = b"honk-light-loopback";
    let deadline = Instant::now() + Duration::from_secs(15);
    let mut echoed = None;
    while echoed.is_none() && Instant::now() < deadline && child.try_wait().unwrap().is_none() {
        match round_trip_socks_echo(inbound_port, payload) {
            Ok(bytes) => echoed = Some(bytes),
            Err(_) => std::thread::sleep(Duration::from_millis(50)),
        }
    }
    let _ = child.kill();
    child.wait().unwrap();
    let log = String::from_utf8_lossy(&std::fs::read(&log).unwrap()).into_owned();
    assert_eq!(echoed.as_deref(), Some(payload.as_slice()), "{log}");
}

fn run_with_timeout(cmd: &mut Command, label: &str) -> (bool, String) {
    let dir = tempfile::tempdir().unwrap();
    let log_path = dir.path().join("out.log");
    let out = std::fs::File::create(&log_path).unwrap();
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(out.try_clone().unwrap())
        .stderr(out)
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(15);
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break Some(status);
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let text = String::from_utf8_lossy(&std::fs::read(&log_path).unwrap()).into_owned();
    let status = status.unwrap_or_else(|| panic!("{label} hung past 15s: {text}"));
    (status.success(), text)
}

#[cfg(not(feature = "quic"))]
#[test]
fn hysteria2_inbound_and_outbound_fail_closed_without_quic() {
    let directory = tempfile::tempdir().unwrap();
    let cert_path = directory.path().join("cert.pem");
    let key_path = directory.path().join("key.pem");
    std::fs::write(&cert_path, "dummy-cert").unwrap();
    std::fs::write(&key_path, "dummy-key").unwrap();

    for (label, source) in [
        (
            "hysteria2 inbound",
            serde_json::json!({
                "inbounds": [{
                    "type": "hysteria2",
                    "tag": "hy2-in",
                    "listen": "127.0.0.1:18443",
                    "password": "pw",
                    "tls": {
                        "enabled": true,
                        "certificate_path": cert_path,
                        "key_path": key_path
                    }
                }],
                "route": { "final": "direct" },
                "experimental": { "runtime": { "data_dir": directory.path().join("data-in") } }
            }),
        ),
        (
            "hysteria2 outbound",
            serde_json::json!({
                "outbounds": [{
                    "type": "hysteria2",
                    "tag": "hy2-out",
                    "server": "127.0.0.1",
                    "server_port": 18443,
                    "password": "pw"
                }],
                "route": { "final": "hy2-out" },
                "experimental": { "runtime": { "data_dir": directory.path().join("data-out") } }
            }),
        ),
    ] {
        let config = directory
            .path()
            .join(format!("{}.json", label.replace(' ', "-")));
        std::fs::write(&config, source.to_string()).unwrap();
        let (ok, text) = run_with_timeout(
            Command::new(env!("CARGO_BIN_EXE_honk-box"))
                .arg("--config")
                .arg(&config)
                .env("HONK_RUNTIME_DIR", directory.path()),
            label,
        );
        assert!(!ok, "{label} unexpectedly succeeded: {text}");
        assert!(
            text.contains("quic"),
            "{label} error must name 'quic': {text}"
        );
    }
}

#[cfg(not(feature = "naive_outbound"))]
#[test]
fn naive_inbound_admitted_and_outbound_fails_closed_without_naive_outbound() {
    let directory = tempfile::tempdir().unwrap();
    let keypair = Command::new(env!("CARGO_BIN_EXE_honk-box"))
        .args(["generate", "tls-keypair", "localhost"])
        .output()
        .unwrap();
    assert!(
        keypair.status.success(),
        "{}",
        String::from_utf8_lossy(&keypair.stderr)
    );
    let pem = String::from_utf8(keypair.stdout).unwrap();
    let split = pem
        .find("-----BEGIN CERTIFICATE-----")
        .expect("tls-keypair output must contain certificate PEM");
    let cert_path = directory.path().join("cert.pem");
    let key_path = directory.path().join("key.pem");
    std::fs::write(&key_path, &pem[..split]).unwrap();
    std::fs::write(&cert_path, &pem[split..]).unwrap();

    let inbound_port = free_port();
    let inbound_cfg = directory.path().join("naive-in.json");
    let inbound_log = directory.path().join("naive-in.log");
    std::fs::write(
        &inbound_cfg,
        serde_json::json!({
            "inbounds": [{
                "type": "naive",
                "tag": "naive-in",
                "listen": "127.0.0.1",
                "listen_port": inbound_port,
                "users": [{ "username": "u", "password": "p" }],
                "tls": {
                    "enabled": true,
                    "certificate_path": cert_path,
                    "key_path": key_path
                }
            }],
            "route": { "final": "direct" },
            "experimental": { "runtime": { "data_dir": directory.path().join("data-in") } }
        })
        .to_string(),
    )
    .unwrap();
    let output = std::fs::File::create(&inbound_log).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_honk-box"))
        .arg("--config")
        .arg(&inbound_cfg)
        .env("HONK_RUNTIME_DIR", directory.path())
        .stdin(Stdio::null())
        .stderr(output.try_clone().unwrap())
        .stdout(output)
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    let listening = loop {
        if TcpStream::connect(("127.0.0.1", inbound_port)).is_ok() {
            break true;
        }
        if child.try_wait().unwrap().is_some() || Instant::now() >= deadline {
            break false;
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let _ = child.kill();
    child.wait().unwrap();
    let log = String::from_utf8_lossy(&std::fs::read(&inbound_log).unwrap()).into_owned();
    assert!(
        !log.contains("naive_outbound"),
        "naive inbound must not require naive_outbound: {log}"
    );
    assert!(listening, "naive inbound failed to listen: {log}");

    let outbound_cfg = directory.path().join("naive-out.json");
    std::fs::write(
        &outbound_cfg,
        serde_json::json!({
            "outbounds": [{
                "type": "naive",
                "tag": "naive-out",
                "server": "127.0.0.1",
                "server_port": 443,
                "username": "u",
                "password": "p"
            }],
            "route": { "final": "naive-out" },
            "experimental": { "runtime": { "data_dir": directory.path().join("data-out") } }
        })
        .to_string(),
    )
    .unwrap();
    let (ok, text) = run_with_timeout(
        Command::new(env!("CARGO_BIN_EXE_honk-box"))
            .arg("--config")
            .arg(&outbound_cfg)
            .env("HONK_RUNTIME_DIR", directory.path()),
        "naive outbound",
    );
    assert!(!ok, "naive outbound unexpectedly succeeded: {text}");
    assert!(
        text.contains("naive_outbound"),
        "naive outbound error must name 'naive_outbound': {text}"
    );
}

#[cfg(not(feature = "mcp"))]
#[test]
fn mcp_service_fails_closed_without_mcp_feature() {
    let directory = tempfile::tempdir().unwrap();
    let config = directory.path().join("mcp.json");
    std::fs::write(
        &config,
        serde_json::json!({
            "services": [{
                "type": "mcp",
                "enabled": true,
                "listen": format!("127.0.0.1:{}", free_port()),
                "secret": "test-mcp-secret"
            }],
            "route": { "final": "direct" },
            "experimental": { "runtime": { "data_dir": directory.path().join("data") } }
        })
        .to_string(),
    )
    .unwrap();
    let (ok, text) = run_with_timeout(
        Command::new(env!("CARGO_BIN_EXE_honk-box"))
            .arg("--config")
            .arg(&config)
            .env("HONK_RUNTIME_DIR", directory.path()),
        "mcp service",
    );
    assert!(!ok, "mcp service unexpectedly succeeded: {text}");
    assert!(
        text.contains("rebuild with --features mcp"),
        "mcp service error must mention 'rebuild with --features mcp': {text}"
    );
}

#[cfg(not(feature = "acme"))]
#[test]
fn acme_certificate_provider_fails_closed_without_acme_feature() {
    let directory = tempfile::tempdir().unwrap();
    let config = directory.path().join("acme.json");
    std::fs::write(
        &config,
        serde_json::json!({
            "certificate_providers": [{
                "type": "acme",
                "tag": "acme-test",
                "domain": ["example.com"]
            }],
            "route": { "final": "direct" },
            "experimental": { "runtime": { "data_dir": directory.path().join("data") } }
        })
        .to_string(),
    )
    .unwrap();
    let (ok, text) = run_with_timeout(
        Command::new(env!("CARGO_BIN_EXE_honk-box"))
            .arg("--config")
            .arg(&config)
            .env("HONK_RUNTIME_DIR", directory.path()),
        "acme certificate provider",
    );
    assert!(
        !ok,
        "acme certificate provider unexpectedly succeeded: {text}"
    );
    assert!(
        text.contains("rebuild with --features acme"),
        "acme provider error must mention 'rebuild with --features acme': {text}"
    );
}

#[test]
fn a_clash_api_listener_config_fails_closed() {
    for (label, clash_api) in [
        (
            "external_controller",
            serde_json::json!({ "external_controller": "127.0.0.1:9090" }),
        ),
        (
            "external_ui",
            serde_json::json!({ "external_ui": "zashboard" }),
        ),
        (
            "secret beside mode_list",
            serde_json::json!({ "secret": "x", "mode_list": ["Work"] }),
        ),
    ] {
        let directory = tempfile::tempdir().unwrap();
        let config = directory.path().join("clash.json");
        let data_dir = directory.path().join("data");
        std::fs::write(
            &config,
            serde_json::json!({
                "route": { "final": "direct" },
                "experimental": {
                    "clash_api": clash_api,
                    "runtime": { "data_dir": data_dir }
                }
            })
            .to_string(),
        )
        .unwrap();
        for subcommand in ["check", "run"] {
            let (ok, text) = run_with_timeout(
                Command::new(env!("CARGO_BIN_EXE_honk-box"))
                    .arg(subcommand)
                    .arg("--config")
                    .arg(&config)
                    .env("HONK_RUNTIME_DIR", directory.path()),
                label,
            );
            assert!(!ok, "{label}, {subcommand}: unexpectedly accepted: {text}");
            for part in ["honk no longer has a Clash API", "experimental.native_api"] {
                assert!(text.contains(part), "{label}, {subcommand}: {text}");
            }
        }
        assert!(
            !data_dir.join("state/honk.db").exists(),
            "{label}: refused before the state db is created"
        );
    }
}

#[cfg(all(unix, feature = "ebpf"))]
#[test]
fn mode_command_does_not_write_a_config_this_build_refuses() {
    let directory = tempfile::tempdir().unwrap();
    let config = directory.path().join("config.json");
    let source =
        r#"{"experimental":{"clash_api":{"external_ui":"zashboard"}},"route":{"final":"direct"}}"#;
    std::fs::write(&config, source).unwrap();
    let (ok, text) = run_with_timeout(
        Command::new(env!("CARGO_BIN_EXE_honk-box"))
            .arg("--config")
            .arg(&config)
            .args(["mode", "global"]),
        "mode global",
    );
    assert!(!ok, "{text}");
    assert!(text.contains("honk no longer has a Clash API"), "{text}");
    assert_eq!(std::fs::read_to_string(&config).unwrap(), source);
}

#[cfg(feature = "sing_api")]
#[test]
fn an_api_service_alone_serves_grpc_and_dashboard() {
    assert_api_service_works(serde_json::json!([]), &[]);
}

#[cfg(all(unix, feature = "sing_api", feature = "ebpf"))]
#[test]
fn an_api_service_works_in_the_ebpf_gateway() {
    let inbound = serde_json::json!([{
        "type": "ebpf", "tag": "ebpf-in", "tproxy_port": free_port(), "nfqueue_enable": false
    }]);
    assert_api_service_works(inbound, &["--mock-ebpf"]);
}

#[cfg(feature = "sing_api")]
fn assert_api_service_works(inbounds: serde_json::Value, args: &[&str]) {
    let port = free_port();
    let directory = tempfile::tempdir().unwrap();
    let dashboard = directory.path().join("data/dashboard");
    let config = directory.path().join("config.json");
    let log = directory.path().join("log");
    std::fs::write(
        &config,
        serde_json::json!({
            "inbounds": inbounds,
            "services": [{
                "type": "api",
                "listen": "127.0.0.1",
                "listen_port": port,
                "dashboard": { "enabled": true }
            }],
            "route": { "final": "direct" },
            "experimental": { "runtime": { "data_dir": directory.path().join("data") } }
        })
        .to_string(),
    )
    .unwrap();
    std::fs::create_dir_all(&dashboard).unwrap();
    std::fs::write(dashboard.join("index.html"), "honk-dashboard-page").unwrap();
    let output = std::fs::File::create(&log).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_honk-box"))
        .arg("--config")
        .arg(&config)
        .args(args)
        .env("HONK_RUNTIME_DIR", directory.path())
        .stdin(Stdio::null())
        .stderr(output.try_clone().unwrap())
        .stdout(output)
        .spawn()
        .unwrap();
    let call = |request: &[u8]| -> std::io::Result<String> {
        let mut stream = TcpStream::connect(("127.0.0.1", port))?;
        stream.set_read_timeout(Some(Duration::from_secs(5)))?;
        stream.write_all(request)?;
        let mut reply = Vec::new();
        stream.read_to_end(&mut reply)?;
        Ok(String::from_utf8_lossy(&reply).into_owned())
    };
    let deadline = Instant::now() + Duration::from_secs(15);
    let mut version = None;
    while version.is_none() && Instant::now() < deadline && child.try_wait().unwrap().is_none() {
        // The five trailing zero bytes are an empty gRPC message.
        version = call(b"POST /daemon.StartedService/GetVersion HTTP/1.0\r\nhost: 127.0.0.1\r\ncontent-type: application/grpc-web+proto\r\ncontent-length: 5\r\n\r\n\0\0\0\0\0").ok();
        if version.is_none() {
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    let page = call(b"GET /dashboard/ HTTP/1.0\r\nhost: 127.0.0.1\r\n\r\n");
    let proxies = call(b"GET /proxies HTTP/1.0\r\nhost: 127.0.0.1\r\n\r\n");
    // `SetClashMode` logs a line; the log stream stays open, so read it until that line arrives.
    let logged = || -> std::io::Result<bool> {
        let mut stream = TcpStream::connect(("127.0.0.1", port))?;
        stream.set_read_timeout(Some(Duration::from_secs(1)))?;
        stream.write_all(b"POST /daemon.StartedService/SubscribeLog HTTP/1.0\r\nhost: 127.0.0.1\r\ncontent-type: application/grpc-web+proto\r\ncontent-length: 5\r\n\r\n\0\0\0\0\0")?;
        let mut lines = Vec::new();
        let mut chunk = [0; 4096];
        while let Ok(length @ 1..) = stream.read(&mut chunk) {
            lines.extend_from_slice(&chunk[..length]);
            if String::from_utf8_lossy(&lines).contains("clash mode updated") {
                return Ok(true);
            }
        }
        Ok(false)
    };
    let mut log_arrived = false;
    while !log_arrived && Instant::now() < deadline && child.try_wait().unwrap().is_none() {
        // Field 3 of the message is the mode, "Direct".
        let _ = call(b"POST /daemon.StartedService/SetClashMode HTTP/1.0\r\nhost: 127.0.0.1\r\ncontent-type: application/grpc-web+proto\r\ncontent-length: 13\r\n\r\n\0\0\0\0\x08\x1a\x06Direct");
        log_arrived = logged().unwrap_or(false);
    }
    let _ = child.kill();
    child.wait().unwrap();
    let log = String::from_utf8_lossy(&std::fs::read(&log).unwrap()).into_owned();
    let version = version.unwrap_or_else(|| panic!("the api service did not answer: {log}"));
    assert!(
        version.contains("honk ") && version.contains("grpc-status: 0"),
        "{version}\n{log}"
    );
    assert!(
        log_arrived,
        "no log line reached the dashboard: {version}\n{log}"
    );
    let page = page.unwrap();
    assert!(page.contains("honk-dashboard-page"), "{page}\n{log}");
    let proxies = proxies.unwrap();
    // Unknown pages lead to the dashboard; there is no Clash route behind them.
    assert!(
        proxies.contains("location: /dashboard/"),
        "{proxies}\n{log}"
    );
}

#[test]
fn custom_clash_modes_switch_through_the_native_api() {
    for (label, clash_api) in [
        ("named by a rule", serde_json::json!({})),
        (
            "declared",
            serde_json::json!({ "default_mode": "Google VPN", "mode_list": ["Google VPN"] }),
        ),
    ] {
        let port = free_port();
        let directory = tempfile::tempdir().unwrap();
        let config = directory.path().join("config.json");
        let log = directory.path().join("log");
        std::fs::write(
            &config,
            serde_json::json!({
                "route": {
                    "rules": [{ "clash_mode": "Google VPN", "outbound": "direct" }],
                    "final": "direct"
                },
                "experimental": {
                    "clash_api": clash_api,
                    "native_api": { "enabled": true, "listen": format!("127.0.0.1:{port}"), "secret": "native-secret" },
                    "runtime": { "data_dir": directory.path().join("data") }
                }
            })
            .to_string(),
        )
        .unwrap();
        let (ok, text) = run_with_timeout(
            Command::new(env!("CARGO_BIN_EXE_honk-box"))
                .arg("check")
                .arg("--config")
                .arg(&config),
            label,
        );
        assert!(ok, "{label}: check refused the config: {text}");

        let output = std::fs::File::create(&log).unwrap();
        let mut child = Command::new(env!("CARGO_BIN_EXE_honk-box"))
            .arg("--config")
            .arg(&config)
            .env("HONK_RUNTIME_DIR", directory.path())
            .stdin(Stdio::null())
            .stderr(output.try_clone().unwrap())
            .stdout(output)
            .spawn()
            .unwrap();
        let call = |method: &str, body: &str| -> std::io::Result<String> {
            let mut stream = TcpStream::connect(("127.0.0.1", port))?;
            stream.set_read_timeout(Some(Duration::from_secs(5)))?;
            write!(
                stream,
                "{method} /api/v1/x-honk/runtime/mode HTTP/1.1\r\nhost: 127.0.0.1:{port}\r\nconnection: close\r\nauthorization: Bearer native-secret\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{body}",
                body.len()
            )?;
            let mut reply = Vec::new();
            stream.read_to_end(&mut reply)?;
            Ok(String::from_utf8_lossy(&reply).into_owned())
        };
        let deadline = Instant::now() + Duration::from_secs(15);
        let mut switched = String::new();
        while !switched.contains("200 OK")
            && Instant::now() < deadline
            && child.try_wait().unwrap().is_none()
        {
            switched = call("PUT", r#"{"mode":"google vpn"}"#).unwrap_or_default();
            std::thread::sleep(Duration::from_millis(50));
        }
        let current = call("GET", "");
        let _ = child.kill();
        child.wait().unwrap();
        let log = String::from_utf8_lossy(&std::fs::read(&log).unwrap()).into_owned();
        assert!(switched.contains("200 OK"), "{label}: {switched}\n{log}");
        let current = current.unwrap();
        for part in [
            r#""mode":"Google VPN""#,
            r#""mode_list":["Rule","Global","Direct","Google VPN"]"#,
        ] {
            assert!(current.contains(part), "{label}: {current}\n{log}");
        }
    }
}
