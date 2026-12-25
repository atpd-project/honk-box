#![cfg(all(unix, feature = "core"))]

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
    let source = |cidr: &str| {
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
                    "type": "selector"
                }
            ],
            "route": {
                "final": "direct"
            },
            "experimental": {
                "runtime": {
                    "data_dir": data_dir.display().to_string(),
                    "store_subscribe": false,
                    "tcp_check_url": ["http://127.0.0.1:1/"],
                    "udp_check_dns": ["127.0.0.1:53"],
                    "preconnect_node_count": 0
                },
                "native_api": {
                    "probe_allowed_cidrs": [cidr],
                    "probe_allowed_ports": ["1080"]
                }
            }
        }))
        .unwrap()
    };
    std::fs::write(&path, source("127.0.0.1/32")).unwrap();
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
        let output = output.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(pipe).lines() {
                let mut output = output.lock();
                match line {
                    Ok(line) => {
                        output.push_str(&line);
                        output.push('\n');
                    }
                    Err(error) => {
                        output.push_str(&format!("output read failed: {error}\n"));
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
    let diagnostic_count = |log: &str, setting: &str| {
        log.lines()
            .filter(|line| {
                line.contains("WARN")
                    && line.contains("legacy-config-warning")
                    && line.contains(setting)
            })
            .count()
    };
    let result = (|| -> Result<([usize; 2], [usize; 2]), String> {
        wait_for("startup diagnostic", &|log| {
            diagnostic_count(log, "experimental.native_api.probe_allowed_cidrs") >= 1
        })?;
        wait_for("Router ready", &|log| log.contains("Router ready"))?;
        let startup_diagnostics = {
            let output = output.lock();
            [
                diagnostic_count(&output, "experimental.native_api.probe_allowed_cidrs"),
                diagnostic_count(&output, "experimental.native_api.probe_allowed_ports"),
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
        std::fs::write(&path, source("127.0.0.2/32")).map_err(|error| error.to_string())?;
        nix::sys::signal::kill(
            nix::unistd::Pid::from_raw(child.id() as libc::pid_t),
            nix::sys::signal::Signal::SIGHUP,
        )
        .map_err(|error| error.to_string())?;
        wait_for("SIGHUP diagnostic", &|log| {
            diagnostic_count(log, "experimental.native_api.probe_allowed_cidrs") >= 2
        })?;
        wait_for("SIGHUP reload request 1 applied", &|log| {
            log.contains("SIGHUP reload request 1 applied")
        })?;
        let cumulative_diagnostics = {
            let output = output.lock();
            [
                diagnostic_count(&output, "experimental.native_api.probe_allowed_cidrs"),
                diagnostic_count(&output, "experimental.native_api.probe_allowed_ports"),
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
