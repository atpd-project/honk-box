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
        instance.wait_for("honk-core is running", 1);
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
    first.wait_for("reload request 1 received", 1);
    assert!(!second.log().contains("reload request"));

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
