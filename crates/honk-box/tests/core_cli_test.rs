#![cfg(all(unix, feature = "ebpf"))]

use std::io::{BufRead, BufReader, Read};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[test]
fn test_daemon_reports_timer_diagnostics_on_startup_and_sighup() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("config.json");
    let port = std::net::TcpListener::bind("[::]:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let data_dir = directory.path().join("data");
    let source = |domain: &str| {
        serde_json::to_string_pretty(&serde_json::json!({
            "inbounds": [{
                "type": "ebpf",
                "tag": "ebpf-in",
                "tproxy_port": port,
                "nfqueue_enable": false
            }],
            "outbounds": [
                {
                    "tag": "loopback",
                    "type": "socks",
                    "server": "127.0.0.1",
                    "server_port": 1
                },
                {
                    "tag": "proxy",
                    "type": "selector",
                    "outbounds": ["loopback"]
                }
            ],
            "route": {
                "rules": [
                    { "action": "hijack-dns", "port": 53 },
                    { "action": "route-options" },
                    { "domain": [domain], "outbound": "proxy" }
                ],
                "final": "direct"
            },
            "experimental": {
                "runtime": {
                    "data_dir": data_dir.display().to_string(),
                    "store_subscribe": false,
                    "tcp_check_url": ["http://127.0.0.1:1/"],
                    "udp_check_dns": ["127.0.0.1:53"],
                    "preconnect_node_count": 0
                }
            }
        }))
        .unwrap()
    };
    std::fs::write(&path, source("one.example")).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_honk-box"))
        .arg("--config")
        .arg(&path)
        .arg("--mock-ebpf")
        .env("RUST_LOG", "info")
        .env("NO_COLOR", "1")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn mock daemon");
    let output = Arc::new(parking_lot::Mutex::new(String::new()));
    let pipes: [Box<dyn Read + Send>; 2] = [
        Box::new(child.stdout.take().unwrap()),
        Box::new(child.stderr.take().unwrap()),
    ];
    let readers = pipes.map(|pipe| {
        let output = Arc::clone(&output);
        std::thread::spawn(move || {
            for line in BufReader::new(pipe).lines() {
                let mut output = output.lock();
                match line {
                    Ok(line) => {
                        output.push_str(&line);
                        output.push('\n');
                    }
                    Err(error) => {
                        use std::fmt::Write as _;
                        let _ = writeln!(output, "output read failed: {error}");
                        break;
                    }
                }
            }
        })
    });
    let wait_for = |description: &str, predicate: &dyn Fn(&str) -> bool| {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if predicate(&output.lock()) {
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err(format!("timed out waiting for {description}"));
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    let diagnostic_count = |log: &str, message: &str| {
        log.lines()
            .filter(|line| {
                line.contains("WARN")
                    && line.contains("ignored-action-only-rule")
                    && line.contains(message)
            })
            .count()
    };
    let result = (|| -> Result<([usize; 2], [usize; 2]), String> {
        wait_for("startup diagnostic", &|log| {
            diagnostic_count(log, "'hijack-dns' is ignored") >= 1
        })?;
        wait_for("Router ready", &|log| log.contains("Router ready"))?;
        let startup_diagnostics = {
            let output = output.lock();
            [
                diagnostic_count(&output, "'hijack-dns' is ignored"),
                diagnostic_count(&output, "'route-options' is ignored"),
            ]
        };
        wait_for("SIGHUP handler registration", &|_| {
            std::fs::read_to_string(format!("/proc/{}/status", child.id()))
                .ok()
                .and_then(|status| {
                    status.lines().find_map(|line| {
                        line.strip_prefix("SigCgt:")
                            .and_then(|mask| u64::from_str_radix(mask.trim(), 16).ok())
                    })
                })
                .is_some_and(|mask| mask & (1 << (libc::SIGHUP - 1)) != 0)
        })?;
        std::fs::write(&path, source("two.example")).map_err(|error| error.to_string())?;
        nix::sys::signal::kill(
            nix::unistd::Pid::from_raw(child.id() as libc::pid_t),
            nix::sys::signal::Signal::SIGHUP,
        )
        .map_err(|error| error.to_string())?;
        wait_for("SIGHUP diagnostic", &|log| {
            diagnostic_count(log, "'hijack-dns' is ignored") >= 2
        })?;
        wait_for("SIGHUP reload request 1 applied", &|log| {
            log.contains("SIGHUP reload request 1 applied")
        })?;
        let cumulative_diagnostics = {
            let output = output.lock();
            [
                diagnostic_count(&output, "'hijack-dns' is ignored"),
                diagnostic_count(&output, "'route-options' is ignored"),
            ]
        };
        Ok((startup_diagnostics, cumulative_diagnostics))
    })();
    let _ = child.kill();
    let status = child.wait();
    for reader in readers {
        reader.join().expect("join daemon output reader");
    }
    status.expect("reap mock daemon");
    let (startup_diagnostics, cumulative_diagnostics) = match result {
        Ok(counts) => counts,
        Err(error) => panic!("{}\n{}", error, output.lock()),
    };
    assert_eq!(
        (startup_diagnostics, cumulative_diagnostics),
        ([1, 1], [2, 2])
    );
}

/// Holds start-up at its rule-set download, sends SIGHUP there, then lets start-up finish.
fn assert_sighup_during_start_up_reloads(
    inbounds: serde_json::Value,
    native_api: serde_json::Value,
    reloaded: &str,
) {
    use std::io::Write as _;

    let directory = tempfile::tempdir().unwrap();
    let config = directory.path().join("config.json");
    let log = directory.path().join("log");
    let rule_sets = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    rule_sets.set_nonblocking(true).unwrap();
    std::fs::write(
        &config,
        serde_json::json!({
            "inbounds": inbounds,
            "route": {
                "rule_set": [{
                    "tag": "list", "type": "remote", "format": "source",
                    "url": format!("http://{}/list.json", rule_sets.local_addr().unwrap())
                }],
                "rules": [{ "rule_set": ["list"], "outbound": "block" }],
                "final": "direct"
            },
            "experimental": {
                "native_api": native_api,
                "runtime": {
                    "data_dir": directory.path().join("data"),
                    "tcp_check_url": ["http://127.0.0.1:1/"],
                    "udp_check_dns": ["127.0.0.1:53"]
                }
            }
        })
        .to_string(),
    )
    .unwrap();
    let output = std::fs::File::create(&log).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_honk-box"))
        .arg("--config")
        .arg(&config)
        .arg("--mock-ebpf")
        .env("RUST_LOG", "info")
        .env("NO_COLOR", "1")
        .stdin(Stdio::null())
        .stderr(output.try_clone().unwrap())
        .stdout(output)
        .spawn()
        .unwrap();

    let deadline = Instant::now() + Duration::from_secs(20);
    let mut wait_for = |description: &str, done: &mut dyn FnMut() -> bool| {
        while !done() {
            if let Some(status) = child.try_wait().unwrap() {
                return Err(format!("{status} while waiting for {description}"));
            }
            if Instant::now() >= deadline {
                return Err(format!("timed out waiting for {description}"));
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        Ok(child.id())
    };
    let mut download = None;
    let result = wait_for("the rule-set download", &mut || {
        download = rule_sets.accept().ok();
        download.is_some()
    })
    .and_then(|pid| {
        nix::sys::signal::kill(
            nix::unistd::Pid::from_raw(pid as libc::pid_t),
            nix::sys::signal::Signal::SIGHUP,
        )
        .unwrap();
        let (mut stream, _) = download.take().unwrap();
        stream.set_nonblocking(false).unwrap();
        let _ = stream.read(&mut [0; 4096]);
        let body = r#"{"version":1,"rules":[{"domain":["blocked.example"]}]}"#;
        let _ = write!(
            stream,
            "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len()
        );
        wait_for("the reload", &mut || {
            String::from_utf8_lossy(&std::fs::read(&log).unwrap()).contains(reloaded)
        })
    });
    let _ = child.kill();
    child.wait().unwrap();
    if let Err(error) = result {
        panic!("{error}\n{}", std::fs::read_to_string(&log).unwrap());
    }
}

fn free_port() -> u16 {
    let listener = std::net::TcpListener::bind("[::]:0").unwrap();
    listener.local_addr().unwrap().port()
}

#[test]
fn sighup_during_gateway_start_up_reloads_once_it_is_running() {
    assert_sighup_during_start_up_reloads(
        serde_json::json!([{
            "type": "ebpf", "tag": "ebpf-in", "tproxy_port": free_port(), "nfqueue_enable": false
        }]),
        serde_json::json!({}),
        "SIGHUP reload request 1 applied",
    );
}

#[test]
fn sighup_during_native_api_gateway_start_up_reloads_once_it_is_running() {
    assert_sighup_during_start_up_reloads(
        serde_json::json!([{
            "type": "ebpf", "tag": "ebpf-in", "tproxy_port": free_port(), "nfqueue_enable": false
        }]),
        serde_json::json!({
            "enabled": true,
            "listen": format!("127.0.0.1:{}", free_port()),
            "secret": "early-sighup-secret"
        }),
        "SIGHUP reload applied",
    );
}

#[test]
fn sighup_during_userspace_start_up_reloads_once_it_is_running() {
    assert_sighup_during_start_up_reloads(
        serde_json::json!([{
            "type": "mixed", "tag": "in", "listen": "127.0.0.1", "listen_port": free_port()
        }]),
        serde_json::json!({}),
        "SIGHUP configuration reloaded",
    );
}

#[test]
fn ctrl_c_during_a_userspace_reload_stops_honk() {
    use std::io::Write as _;

    let directory = tempfile::tempdir().unwrap();
    let config = directory.path().join("config.json");
    let log = directory.path().join("log");
    let rule_sets = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    rule_sets.set_nonblocking(true).unwrap();
    let write_config = |route: serde_json::Value| {
        let source = serde_json::json!({
            "route": route,
            "experimental": { "runtime": {
                "data_dir": directory.path().join("data"),
                "tcp_check_url": ["http://127.0.0.1:1/"],
                "udp_check_dns": ["127.0.0.1:53"]
            }}
        });
        std::fs::write(&config, source.to_string()).unwrap();
    };
    write_config(serde_json::json!({ "final": "direct" }));
    let output = std::fs::File::create(&log).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_honk-box"))
        .arg("--config")
        .arg(&config)
        .env("RUST_LOG", "info")
        .env("NO_COLOR", "1")
        .stdin(Stdio::null())
        .stderr(output.try_clone().unwrap())
        .stdout(output)
        .spawn()
        .unwrap();
    let pid = nix::unistd::Pid::from_raw(child.id() as libc::pid_t);
    let signal = |signal| nix::sys::signal::kill(pid, signal).map_err(|error| error.to_string());
    let wait_for = |description: &str, done: &mut dyn FnMut() -> bool| {
        let deadline = Instant::now() + Duration::from_secs(20);
        while !done() {
            if Instant::now() >= deadline {
                return Err(format!("timed out waiting for {description}"));
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        Ok(())
    };
    let result = (|| -> Result<std::process::ExitStatus, String> {
        wait_for("start-up", &mut || {
            std::fs::read_to_string(&log)
                .unwrap()
                .contains("BoxRuntime started")
        })?;
        write_config(serde_json::json!({
            "rule_set": [{
                "tag": "list", "type": "remote", "format": "source",
                "url": format!("http://{}/list.json", rule_sets.local_addr().unwrap())
            }],
            "rules": [{ "rule_set": ["list"], "outbound": "block" }],
            "final": "direct"
        }));
        signal(nix::sys::signal::Signal::SIGHUP)?;
        let mut download = None;
        wait_for("the rule-set download", &mut || {
            download = rule_sets.accept().ok();
            download.is_some()
        })?;
        signal(nix::sys::signal::Signal::SIGINT)?;
        let (mut stream, _) = download.unwrap();
        stream.set_nonblocking(false).unwrap();
        let _ = stream.read(&mut [0; 4096]);
        let body = r#"{"version":1,"rules":[{"domain":["blocked.example"]}]}"#;
        let _ = write!(
            stream,
            "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len()
        );
        let mut status = None;
        wait_for("honk-box to stop", &mut || {
            status = child.try_wait().unwrap();
            status.is_some()
        })?;
        Ok(status.unwrap())
    })();
    let _ = child.kill();
    child.wait().unwrap();
    let log = std::fs::read_to_string(&log).unwrap();
    assert!(
        result.as_ref().is_ok_and(|status| status.success()),
        "{result:?}\n{log}"
    );
}

#[test]
fn test_mode_command_rejects_dae_without_rewriting() {
    let directory = tempfile::tempdir().expect("create temporary directory");
    let path = directory.path().join("config.dae");
    let source = "# preserve the dae source\nglobal {\n    log_level: info\n}\n";
    std::fs::write(&path, source).expect("write dae source");

    let output = Command::new(env!("CARGO_BIN_EXE_honk-box"))
        .args([
            "--config",
            path.to_str().expect("utf-8 config path"),
            "mode",
            "direct",
        ])
        .output()
        .expect("run mode command");

    assert!(!output.status.success(), "mode unexpectedly rewrote .dae");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), source);
    assert!(
        String::from_utf8_lossy(&output.stderr).contains(".dae"),
        "unexpected mode error: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn check_rejects_a_dangling_dns_detour_and_accepts_the_minimal_example() {
    let check = |path: &std::path::Path| {
        Command::new(env!("CARGO_BIN_EXE_honk-box"))
            .arg("check")
            .arg("--config")
            .arg(path)
            .output()
            .unwrap()
    };
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("config.json");
    std::fs::write(
        &path,
        r#"{"dns":{"servers":[{"tag":"d","type":"udp","server":"192.0.2.1","detour":"missing"}]}}"#,
    )
    .unwrap();
    let output = check(&path);
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("DNS detour target"),
        "{output:?}"
    );

    let example = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../config.min.json");
    let output = check(&example);
    assert!(output.status.success(), "{output:?}");

    for (server, valid) in [("dns.example", true), ("dns..example", false)] {
        std::fs::write(
            &path,
            format!(
                r#"{{"dns":{{"servers":[{{"tag":"d","type":"https","server":"{server}"}}]}}}}"#
            ),
        )
        .unwrap();
        let output = check(&path);
        assert_eq!(output.status.success(), valid, "{output:?}");
    }
}

#[cfg(feature = "clash_api")]
#[test]
fn check_accepts_custom_modes_and_rule_sets_that_are_not_downloaded() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("config.json");
    let check = |rule_set: serde_json::Value, mode: &str| {
        std::fs::write(
            &path,
            serde_json::json!({
                "route": {
                    "rule_set": [rule_set],
                    "rules": [
                        {"rule_set": ["ads"], "outbound": "block"},
                        {"clash_mode": mode, "outbound": "direct"}
                    ],
                    "final": "direct"
                },
                "experimental": {"clash_api": {"mode_list": ["My"]}}
            })
            .to_string(),
        )
        .unwrap();
        Command::new(env!("CARGO_BIN_EXE_honk-box"))
            .args(["check", "--config"])
            .arg(&path)
            .output()
            .unwrap()
    };
    let remote = |key: &str, file: &std::path::Path| {
        serde_json::json!({
            "tag": "ads", "type": "remote", "format": "source",
            "url": "https://192.0.2.1/ads.json", key: file
        })
    };

    let missing = directory.path().join("{tag}.json");
    for key in ["path", "initial_path", "_"] {
        let output = check(remote(key, &missing), "My");
        assert!(output.status.success(), "{key}: {output:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("rule-set-not-downloaded"),
            "{output:?}"
        );
    }
    assert!(!check(remote("path", &missing), "Other").status.success());

    // Startup could not download these.
    for (key, value) in [("url", ""), ("url", "not a url"), ("format", "srs")] {
        let mut broken = remote("path", &missing);
        broken[key] = value.into();
        let output = check(broken, "My");
        assert!(!output.status.success(), "{key}={value}: {output:?}");
    }

    // A local copy is still compiled.
    std::fs::write(directory.path().join("ads.json"), "not a rule set").unwrap();
    assert!(!check(remote("path", &missing), "My").status.success());

    let local = serde_json::json!({
        "tag": "ads", "type": "local", "format": "source",
        "path": directory.path().join("absent.json")
    });
    assert!(!check(local, "My").status.success());
}

/// The Android release builds with `tailscale` and without `server`.
#[cfg(feature = "tailscale")]
#[test]
fn an_ebpf_inbound_runs_beside_a_tailscale_endpoint() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("config.json");
    let log = directory.path().join("log");
    let port = std::net::TcpListener::bind("[::]:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    std::fs::write(
        &path,
        serde_json::json!({
            "inbounds": [{
                "type": "ebpf", "tag": "ebpf-in", "tproxy_port": port, "nfqueue_enable": false
            }],
            "endpoints": [{
                "type": "tailscale", "tag": "ts0", "auth_key": "tskey-x",
                "control_url": "http://127.0.0.1:1", "ephemeral": true
            }],
            "route": { "final": "direct" },
            "experimental": { "runtime": {
                "data_dir": directory.path().join("data").display().to_string(),
                "tcp_check_url": ["http://127.0.0.1:1/"],
                "udp_check_dns": ["127.0.0.1:53"]
            }}
        })
        .to_string(),
    )
    .unwrap();
    let output = std::fs::File::create(&log).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_honk-box"))
        .arg("--config")
        .arg(&path)
        .arg("--mock-ebpf")
        .env("RUST_LOG", "info")
        .stderr(output.try_clone().unwrap())
        .stdout(output)
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(15);
    let running = loop {
        if std::fs::read_to_string(&log)
            .unwrap()
            .contains("honk-core is running")
        {
            break true;
        }
        if child.try_wait().unwrap().is_some() || Instant::now() >= deadline {
            break false;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let _ = child.kill();
    child.wait().unwrap();
    assert!(running, "{}", std::fs::read_to_string(&log).unwrap());
}

/// Without `--mock-ebpf`: the refusal has to come before the real datapath.
#[cfg(not(feature = "quic"))]
#[test]
fn a_config_this_build_cannot_run_never_reaches_the_datapath() {
    use std::os::unix::fs::PermissionsExt as _;

    if nix::unistd::geteuid().is_root() {
        eprintln!("skipped as root: a regression would replace the host's dae0");
        return;
    }
    let directory = tempfile::tempdir().unwrap();
    std::fs::set_permissions(directory.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
    let path = directory.path().join("config.json");
    std::fs::write(
        &path,
        serde_json::json!({
            "inbounds": [
                { "type": "ebpf", "tag": "ebpf-in" },
                {
                    "type": "hysteria2",
                    "tag": "hy2-in",
                    "listen": "127.0.0.1:1080",
                    "password": "pw",
                    "tls": {
                        "enabled": true,
                        "certificate_path": directory.path().join("cert.pem"),
                        "key_path": directory.path().join("key.pem")
                    }
                }
            ],
            "experimental": { "runtime": {
                "data_dir": directory.path().join("data").display().to_string()
            }}
        })
        .to_string(),
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_honk-box"))
        .arg("--config")
        .arg(&path)
        .arg("--data-dir")
        .arg(directory.path().join("data"))
        .env("HONK_RUNTIME_DIR", directory.path())
        .env("RUST_LOG", "info")
        .output()
        .unwrap();
    let log = [output.stdout, output.stderr].concat();
    let log = String::from_utf8_lossy(&log);
    assert!(!output.status.success(), "{log}");
    assert!(log.contains("quic"), "{log}");
    assert!(!log.contains("dae0") && !log.contains("BPF hooks"), "{log}");
}

/// No `--mock-ebpf` and no root: nothing in the configuration needs the kernel datapath.
#[cfg(feature = "clash_api")]
#[test]
fn a_config_without_an_ebpf_inbound_runs_and_reloads_without_the_datapath() {
    use std::io::Write as _;

    if nix::unistd::geteuid().is_root() {
        eprintln!("skipped as root: a regression would replace the host's dae0");
        return;
    }
    struct Instance {
        child: std::process::Child,
        directory: tempfile::TempDir,
        api: u16,
    }
    impl Drop for Instance {
        fn drop(&mut self) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
    impl Instance {
        fn log(&self) -> String {
            std::fs::read_to_string(self.directory.path().join("log")).unwrap()
        }
        fn wait_for(&self, text: &str, count: usize) {
            let deadline = Instant::now() + Duration::from_secs(15);
            while self.log().matches(text).count() < count {
                assert!(Instant::now() < deadline, "no {text:?}: {}", self.log());
                std::thread::sleep(Duration::from_millis(20));
            }
        }
        fn write_config(&self, level: &str, inbounds: serde_json::Value) {
            write_config(self.directory.path(), self.api, level, inbounds);
        }
        fn put(&self, path: &std::path::Path) -> String {
            let body = serde_json::json!({ "path": path }).to_string();
            let mut stream = std::net::TcpStream::connect(("127.0.0.1", self.api)).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(15)))
                .unwrap();
            write!(
                stream,
                "PUT /configs?force=true HTTP/1.1\r\nHost: 127.0.0.1:{}\r\n\
                 Content-Type: application/json\r\nContent-Length: {}\r\n\
                 Connection: close\r\n\r\n{body}",
                self.api,
                body.len()
            )
            .unwrap();
            let mut answer = String::new();
            stream.read_to_string(&mut answer).unwrap();
            answer
        }
    }
    fn write_config(
        directory: &std::path::Path,
        api: u16,
        level: &str,
        inbounds: serde_json::Value,
    ) {
        let config = serde_json::json!({
            "inbounds": inbounds,
            "outbounds": [
                { "type": "socks", "tag": "p", "server": "127.0.0.1", "server_port": 1 },
                { "type": "selector", "tag": "proxy", "outbounds": ["p"] }
            ],
            "route": { "rules": [{ "domain": [level], "outbound": "proxy" }], "final": "direct" },
            "experimental": {
                "clash_api": { "external_controller": format!("127.0.0.1:{api}") },
                "runtime": {
                    "data_dir": directory.join("data"),
                    "tcp_check_url": ["http://127.0.0.1:1/"],
                    "udp_check_dns": ["127.0.0.1:53"]
                }
            }
        });
        std::fs::write(directory.join("config.json"), config.to_string()).unwrap();
    }
    let start = |merged: bool| {
        let directory = tempfile::tempdir().unwrap();
        let api = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        write_config(directory.path(), api, "one.example", serde_json::json!([]));
        std::fs::write(directory.path().join("extra.json"), "{}").unwrap();
        let output = std::fs::File::create(directory.path().join("log")).unwrap();
        let child = Command::new(env!("CARGO_BIN_EXE_honk-box"))
            .arg("-c")
            .arg(directory.path().join("config.json"))
            .args(merged.then_some("-c"))
            .args(merged.then(|| directory.path().join("extra.json")))
            .arg("--data-dir")
            .arg(directory.path())
            .env("RUST_LOG", "info")
            .env("NO_COLOR", "1")
            .stderr(output.try_clone().unwrap())
            .stdout(output)
            .spawn()
            .unwrap();
        let instance = Instance {
            child,
            directory,
            api,
        };
        instance.wait_for("honk-box unified BoxRuntime started", 1);
        instance
    };
    // Two at once: they share neither a lock nor the TPROXY port.
    let first = start(false);
    let second = start(false);

    let reload = Command::new(env!("CARGO_BIN_EXE_honk-box"))
        .arg("--data-dir")
        .arg(first.directory.path())
        .arg("-c")
        .arg(first.directory.path().join("config.json"))
        .arg("reload")
        .output()
        .unwrap();
    assert!(reload.status.success(), "{reload:?}");
    let pid = format!("process {}, found through ", first.child.id());
    let printed = String::from_utf8_lossy(&reload.stdout);
    assert!(printed.contains(&pid), "{printed}");
    first.wait_for("SIGHUP configuration reloaded", 1);
    assert!(!second.log().contains("SIGHUP configuration reloaded"));

    // The API listens a moment after the instance reports that it runs.
    let wait_for_api = |instance: &Instance| {
        let deadline = Instant::now() + Duration::from_secs(15);
        while std::net::TcpStream::connect(("127.0.0.1", instance.api)).is_err() {
            assert!(Instant::now() < deadline, "{}", instance.log());
            std::thread::sleep(Duration::from_millis(20));
        }
    };
    wait_for_api(&second);
    let config = second.directory.path().join("config.json");
    second.write_config("two.example", serde_json::json!([]));
    let answer = second.put(&config);
    assert!(answer.starts_with("HTTP/1.1 204"), "{answer}");
    second.write_config(
        "three.example",
        serde_json::json!([{ "type": "ebpf", "tag": "ebpf-in" }]),
    );
    let answer = second.put(&config);
    assert!(answer.starts_with("HTTP/1.1 400"), "{answer}");
    std::fs::write(&config, "{").unwrap();
    let answer = second.put(&config);
    assert!(answer.starts_with("HTTP/1.1 400"), "{answer}");
    let answer = second.put(&first.directory.path().join("config.json"));
    assert!(
        answer.contains("not the running configuration file"),
        "{answer}"
    );

    // It runs from a copy, so a reload would report success and change nothing.
    let merged = start(true);
    wait_for_api(&merged);
    let answer = merged.put(&merged.directory.path().join("config.json"));
    assert!(answer.contains("merged configuration sources"), "{answer}");
}

#[test]
fn duplicate_ebpf_inbounds_fail_before_creating_data_dir() {
    let directory = tempfile::tempdir().unwrap();
    let config_path = directory.path().join("config.json");
    let data_dir = directory.path().join("data");
    std::fs::write(
        &config_path,
        serde_json::json!({
            "inbounds": [
                { "type": "ebpf", "tag": "ebpf-1", "wan_interface": ["eth0"] },
                { "type": "ebpf", "tag": "ebpf-2", "wan_interface": ["eth1"] }
            ],
            "route": { "final": "direct" },
            "experimental": { "runtime": {
                "data_dir": data_dir.display().to_string()
            }}
        })
        .to_string(),
    )
    .unwrap();

    for extra_args in [
        &[][..],
        &["--mock-ebpf"][..],
        &["--store", "db"][..],
        &["--store", "db", "--mock-ebpf"][..],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_honk-box"))
            .arg("-c")
            .arg(&config_path)
            .arg("--data-dir")
            .arg(&data_dir)
            .args(extra_args)
            .output()
            .unwrap();
        assert!(!output.status.success(), "{output:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("only one ebpf inbound is supported")
                || stderr.contains("duplicate-ebpf-inbound"),
            "{stderr}"
        );
        assert!(
            !data_dir.exists(),
            "duplicate ebpf inbound must fail before creating data_dir"
        );
    }
}

#[test]
fn portable_store_db_and_outbound_dispatch_on_ebpf_build() {
    let directory = tempfile::tempdir().unwrap();
    let config_path = directory.path().join("config.json");
    let data_dir = directory.path().join("data");
    let log_path = directory.path().join("log");
    let api_port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    std::fs::write(
        &config_path,
        serde_json::json!({
            "inbounds": [],
            "route": { "final": "direct" },
            "experimental": {
                "native_api": {
                    "enabled": true,
                    "listen": format!("127.0.0.1:{api_port}"),
                    "config_write": true,
                    "secret": "test-store-db-secret"
                },
                "runtime": {
                    "data_dir": data_dir.display().to_string(),
                    "tcp_check_url": ["http://127.0.0.1:1/"],
                    "udp_check_dns": ["127.0.0.1:53"]
                }
            }
        })
        .to_string(),
    )
    .unwrap();

    let output = std::fs::File::create(&log_path).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_honk-box"))
        .arg("--store")
        .arg("db")
        .arg("-c")
        .arg(&config_path)
        .arg("--data-dir")
        .arg(&data_dir)
        .arg("--outbound")
        .arg("direct")
        .env("RUST_LOG", "info")
        .env("NO_COLOR", "1")
        .stderr(output.try_clone().unwrap())
        .stdout(output)
        .spawn()
        .unwrap();

    let deadline = Instant::now() + Duration::from_secs(15);
    let started = loop {
        if std::fs::read_to_string(&log_path)
            .unwrap()
            .contains("honk-box unified BoxRuntime started")
        {
            break true;
        }
        if child.try_wait().unwrap().is_some() || Instant::now() >= deadline {
            break false;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let _ = child.kill();
    let _ = child.wait();
    assert!(started, "{}", std::fs::read_to_string(&log_path).unwrap());
    assert!(
        data_dir.join("state/honk.db").is_file(),
        "portable --store db should initialize state/honk.db"
    );

    // `--outbound` must still be rejected on configs with an `ebpf` inbound before mutating data_dir.
    let ebpf_config = directory.path().join("ebpf.json");
    let ebpf_data_dir = directory.path().join("ebpf-data");
    std::fs::write(
        &ebpf_config,
        serde_json::json!({
            "inbounds": [{ "type": "ebpf", "tag": "ebpf-in", "nfqueue_enable": false }],
            "route": { "final": "direct" },
            "experimental": { "runtime": { "data_dir": ebpf_data_dir.display().to_string() } }
        })
        .to_string(),
    )
    .unwrap();
    for extra_args in [&[][..], &["--store", "db"][..]] {
        let rejected = Command::new(env!("CARGO_BIN_EXE_honk-box"))
            .arg("-c")
            .arg(&ebpf_config)
            .arg("--mock-ebpf")
            .arg("--outbound")
            .arg("direct")
            .arg("--data-dir")
            .arg(&ebpf_data_dir)
            .args(extra_args)
            .output()
            .unwrap();
        assert!(!rejected.status.success(), "{extra_args:?}: {rejected:?}");
        let stderr = String::from_utf8_lossy(&rejected.stderr);
        assert!(
            stderr.contains("--outbound is not supported with ebpf inbounds"),
            "{extra_args:?}: {stderr}"
        );
        assert!(
            !ebpf_data_dir.exists(),
            "{extra_args:?}: --outbound rejection on ebpf must not create data_dir"
        );
    }
}

#[test]
fn tun_config_dispatches_to_userspace_and_rejects_cli_conflicts_before_setup() {
    let directory = tempfile::tempdir().unwrap();
    let config_path = directory.path().join("config.json");
    let data_dir = directory.path().join("data");
    std::fs::write(
        &config_path,
        serde_json::json!({
            "inbounds": [{
                "type": "tun",
                "tag": "tun-in",
                "interface_name": "honk0",
                "address": ["198.18.0.1/30"]
            }],
            "route": { "final": "direct" },
            "experimental": { "runtime": { "data_dir": data_dir.display().to_string() } }
        })
        .to_string(),
    )
    .unwrap();

    // CLI --tun conflicts with an existing tun inbound and fails before device setup or data_dir creation.
    let conflict = Command::new(env!("CARGO_BIN_EXE_honk-box"))
        .arg("-c")
        .arg(&config_path)
        .arg("--tun")
        .arg("--auto-route")
        .arg("--data-dir")
        .arg(&data_dir)
        .output()
        .unwrap();
    assert!(!conflict.status.success(), "{conflict:?}");
    let stderr = String::from_utf8_lossy(&conflict.stderr);
    assert!(stderr.contains("CLI --tun conflict"), "{stderr}");
    assert!(!data_dir.exists());

    // Explicit real-eBPF flags on a TUN-only config fail in decide_backend before device setup.
    let bad_bpf = Command::new(env!("CARGO_BIN_EXE_honk-box"))
        .arg("-c")
        .arg(&config_path)
        .arg("-b")
        .arg("missing.o")
        .arg("--data-dir")
        .arg(&data_dir)
        .output()
        .unwrap();
    assert!(!bad_bpf.status.success(), "{bad_bpf:?}");
    let stderr = String::from_utf8_lossy(&bad_bpf.stderr);
    assert!(stderr.contains("require an ebpf inbound"), "{stderr}");
    assert!(!data_dir.exists());
}

#[test]
fn native_api_reload_works_on_portable_config_in_ebpf_build() {
    use std::io::Write as _;

    let directory = tempfile::tempdir().unwrap();
    let config_path = directory.path().join("config.json");
    let data_dir = directory.path().join("data");
    let log_path = directory.path().join("log");
    let api_port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let secret = "stage1-portable-native-secret";
    let write_cfg = |domain: &str| {
        std::fs::write(
            &config_path,
            serde_json::json!({
                "inbounds": [],
                "outbounds": [
                    { "type": "socks", "tag": "p", "server": "127.0.0.1", "server_port": 1 }
                ],
                "route": {
                    "rules": [{ "domain": [domain], "outbound": "p" }],
                    "final": "direct"
                },
                "experimental": {
                    "native_api": {
                        "enabled": true,
                        "listen": format!("127.0.0.1:{api_port}"),
                        "secret": secret
                    },
                    "runtime": {
                        "data_dir": data_dir.display().to_string(),
                        "tcp_check_url": ["http://127.0.0.1:1/"],
                        "udp_check_dns": ["127.0.0.1:53"]
                    }
                }
            })
            .to_string(),
        )
        .unwrap();
    };
    write_cfg("one.example");

    let output = std::fs::File::create(&log_path).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_honk-box"))
        .arg("-c")
        .arg(&config_path)
        .arg("--data-dir")
        .arg(&data_dir)
        .env("RUST_LOG", "info")
        .env("NO_COLOR", "1")
        .stderr(output.try_clone().unwrap())
        .stdout(output)
        .spawn()
        .unwrap();

    let request = |method: &str, path: &str| -> String {
        let mut stream = std::net::TcpStream::connect(("127.0.0.1", api_port)).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        let extra = if method == "POST" {
            "Content-Length: 0\r\n"
        } else {
            ""
        };
        write!(
            stream,
            "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{api_port}\r\n\
             Authorization: Bearer {secret}\r\n{extra}\
             Connection: close\r\n\r\n"
        )
        .unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        response
    };

    let test_result = (|| -> Result<(), String> {
        let deadline = Instant::now() + Duration::from_secs(15);
        while !std::fs::read_to_string(&log_path)
            .unwrap()
            .contains("honk-box unified BoxRuntime started")
        {
            if child.try_wait().unwrap().is_some() || Instant::now() >= deadline {
                return Err(format!(
                    "daemon failed to start: {}",
                    std::fs::read_to_string(&log_path).unwrap()
                ));
            }
            std::thread::sleep(Duration::from_millis(20));
        }

        // Wait for native API listener to accept connections.
        let deadline = Instant::now() + Duration::from_secs(10);
        while std::net::TcpStream::connect(("127.0.0.1", api_port)).is_err() {
            if Instant::now() >= deadline {
                return Err(format!(
                    "native API did not listen: {}",
                    std::fs::read_to_string(&log_path).unwrap()
                ));
            }
            std::thread::sleep(Duration::from_millis(20));
        }

        write_cfg("two.example");
        let resp = request("POST", "/api/v1/operations/reload");
        if !resp.starts_with("HTTP/1.1 202") {
            return Err(format!("expected 202 Accepted from reload, got: {resp}"));
        }
        let body = resp
            .split_once("\r\n\r\n")
            .map(|(_, b)| b)
            .ok_or_else(|| format!("malformed HTTP response: {resp}"))?;
        let parsed: serde_json::Value =
            serde_json::from_str(body).map_err(|e| format!("invalid JSON '{body}': {e}"))?;
        let op_id = parsed["operation_id"]
            .as_str()
            .ok_or_else(|| format!("missing operation_id in {parsed}"))?;

        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let poll = request("GET", &format!("/api/v1/operations/{op_id}"));
            let poll_body = poll
                .split_once("\r\n\r\n")
                .map(|(_, b)| b)
                .unwrap_or_default();
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(poll_body) {
                match val["status"].as_str() {
                    Some("succeeded") => return Ok(()),
                    Some("failed") => {
                        return Err(format!("reload operation failed: {val}"));
                    }
                    _ => {}
                }
            }
            if Instant::now() >= deadline {
                return Err(format!("timed out waiting for reload operation: {poll}"));
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    })();

    let _ = child.kill();
    let _ = child.wait();
    if let Err(err) = test_result {
        panic!("{err}");
    }
}
