//! What a userspace instance reloads on SIGHUP when its native API is enabled.
#![cfg(unix)]

use std::io::{Read as _, Write as _};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use nix::sys::signal::Signal;

struct Honk {
    child: Child,
    directory: tempfile::TempDir,
    api: u16,
}

impl Drop for Honk {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn free_ports<const N: usize>() -> [u16; N] {
    let held: [TcpListener; N] = std::array::from_fn(|_| TcpListener::bind("127.0.0.1:0").unwrap());
    held.map(|listener| listener.local_addr().unwrap().port())
}

fn opened(port: u16) -> bool {
    TcpStream::connect(("127.0.0.1", port)).is_ok()
}

impl Honk {
    fn start(store: &str, inbound: u16) -> Self {
        let directory = tempfile::tempdir().unwrap();
        let [api] = free_ports();
        write_config(&directory, api, &[inbound], None);
        let output = std::fs::File::create(directory.path().join("log")).unwrap();
        let child = Command::new(env!("CARGO_BIN_EXE_honk-box"))
            .args(["--store", store, "--config"])
            .arg(directory.path().join("config.json"))
            .arg("--data-dir")
            .arg(directory.path().join("data"))
            .env("RUST_LOG", "info")
            .env("NO_COLOR", "1")
            // Otherwise a proxy in the environment takes the rule-set download.
            .env("NO_PROXY", "127.0.0.1")
            .env("no_proxy", "127.0.0.1")
            .stdin(Stdio::null())
            .stderr(output.try_clone().unwrap())
            .stdout(output)
            .spawn()
            .unwrap();
        let honk = Self {
            child,
            directory,
            api,
        };
        honk.wait_for("start-up", || honk.log().contains("BoxRuntime started"));
        honk
    }

    fn write_config(&self, inbounds: &[u16], rule_sets: Option<&TcpListener>) {
        write_config(&self.directory, self.api, inbounds, rule_sets);
    }

    fn log(&self) -> String {
        std::fs::read_to_string(self.directory.path().join("log")).unwrap()
    }

    fn wait_for(&self, description: &str, mut done: impl FnMut() -> bool) {
        let deadline = Instant::now() + Duration::from_secs(20);
        while !done() {
            assert!(Instant::now() < deadline, "{description}\n{}", self.log());
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// The next rule-set download, still waiting for its answer.
    fn download(&self, rule_sets: &TcpListener) -> TcpStream {
        rule_sets.set_nonblocking(true).unwrap();
        let mut accepted = None;
        self.wait_for("the rule-set download", || {
            accepted = rule_sets.accept().ok();
            accepted.is_some()
        });
        let (stream, _) = accepted.unwrap();
        stream.set_nonblocking(false).unwrap();
        stream
    }

    fn signal(&self, signal: Signal) {
        let pid = nix::unistd::Pid::from_raw(self.child.id().try_into().unwrap());
        nix::sys::signal::kill(pid, signal).unwrap();
    }

    fn sighup(&self) {
        self.signal(Signal::SIGHUP);
        self.wait_for("the reload", || {
            let log = self.log();
            log.contains("SIGHUP reload applied") || log.contains("SIGHUP configuration reloaded")
        });
    }

    fn call(&self, method: &str, path: &str, headers: &str, body: &str) -> String {
        let mut stream = TcpStream::connect(("127.0.0.1", self.api)).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        write!(
            stream,
            "{method} {path} HTTP/1.1\r\nhost: 127.0.0.1:{}\r\nconnection: close\r\nauthorization: Bearer native-secret-1234\r\n{headers}content-length: {}\r\n\r\n{body}",
            self.api,
            body.len()
        )
        .unwrap();
        let mut reply = String::new();
        stream.read_to_string(&mut reply).unwrap();
        reply
    }

    fn exit_status(&mut self) -> Option<ExitStatus> {
        let deadline = Instant::now() + Duration::from_secs(20);
        while Instant::now() < deadline {
            if let Some(status) = self.child.try_wait().unwrap() {
                return Some(status);
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        None
    }
}

fn write_config(
    directory: &tempfile::TempDir,
    api: u16,
    inbounds: &[u16],
    rule_sets: Option<&TcpListener>,
) {
    let inbounds: Vec<_> = inbounds
        .iter()
        .map(|port| {
            serde_json::json!({
                "type": "mixed", "tag": format!("in-{port}"),
                "listen": "127.0.0.1", "listen_port": port
            })
        })
        .collect();
    let mut route = serde_json::json!({ "final": "direct" });
    if let Some(listener) = rule_sets {
        route["rule_set"] = serde_json::json!([{
            "tag": "list", "type": "remote", "format": "source",
            "url": format!("http://{}/list.json", listener.local_addr().unwrap())
        }]);
        route["rules"] = serde_json::json!([{ "rule_set": ["list"], "outbound": "block" }]);
    }
    let source = serde_json::json!({
        "inbounds": inbounds,
        "route": route,
        "experimental": {
            "native_api": {
                "enabled": true, "config_write": true,
                "listen": format!("127.0.0.1:{api}"), "secret": "native-secret-1234"
            },
            "runtime": {
                "data_dir": directory.path().join("data"),
                "tcp_check_url": ["http://127.0.0.1:1/"],
                "udp_check_dns": ["127.0.0.1:53"]
            }
        }
    });
    std::fs::write(directory.path().join("config.json"), source.to_string()).unwrap();
}

#[test]
fn sighup_with_the_configuration_db_reloads_the_active_revision() {
    let [first, second, third] = free_ports();
    let honk = Honk::start("db", first);
    let shown = honk.call("GET", "/api/v1/config", "", "");
    let config: serde_json::Value =
        serde_json::from_str(shown.split_once("\r\n\r\n").unwrap().1).unwrap();
    let source = &config["sources"][0];
    let content = source["content"].as_str().unwrap();
    let reply = honk.call(
        "PUT",
        &format!("/api/v1/config/sources/{}", source["id"].as_str().unwrap()),
        &format!(
            "content-type: application/json\r\nif-match: \"{}\"\r\n",
            source["content_sha256"].as_str().unwrap()
        ),
        &serde_json::json!({
            "content": content.replace(&first.to_string(), &second.to_string())
        })
        .to_string(),
    );
    honk.wait_for(&format!("the new revision: {reply}"), || {
        opened(second) && !opened(first)
    });

    honk.write_config(&[third], None);
    honk.sighup();
    assert!(
        opened(second) && !opened(first) && !opened(third),
        "{}",
        honk.log()
    );
}

#[test]
fn sighup_applies_the_file_and_the_api_shows_it() {
    let [first, second] = free_ports();
    let honk = Honk::start("file", first);
    honk.write_config(&[first, second], None);
    honk.sighup();
    honk.wait_for("the new inbound", || opened(second));
    let shown = honk.call("GET", "/api/v1/config", "", "");
    assert!(
        shown.contains(&format!("in-{second}")),
        "{shown}\n{}",
        honk.log()
    );
}

#[test]
fn sighup_and_the_api_reload_a_new_remote_rule_set() {
    for api in [false, true] {
        let [first, second] = free_ports();
        let honk = Honk::start("file", first);
        let rule_sets = TcpListener::bind("127.0.0.1:0").unwrap();
        honk.write_config(&[first, second], Some(&rule_sets));
        if api {
            honk.call("POST", "/api/v1/operations/reload", "", "");
        } else {
            honk.signal(Signal::SIGHUP);
        }
        let mut download = honk.download(&rule_sets);
        let _ = download.read(&mut [0; 4096]);
        let body = r#"{"version":1,"rules":[{"domain":["blocked.example"]}]}"#;
        write!(
            download,
            "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
        honk.wait_for(&format!("the reload, api: {api}"), || opened(second));
    }
}

/// `BoxRuntime` gives the configuration service 10 seconds to close.
#[test]
fn ctrl_c_does_not_wait_for_a_stalled_download() {
    let [first] = free_ports();
    let mut honk = Honk::start("file", first);
    let rule_sets = TcpListener::bind("127.0.0.1:0").unwrap();
    honk.write_config(&[first], Some(&rule_sets));
    honk.signal(Signal::SIGHUP);
    let _stalled = honk.download(&rule_sets);
    honk.signal(Signal::SIGINT);
    let status = honk.exit_status();
    assert!(
        status.is_some_and(|status| status.success()),
        "{status:?}\n{}",
        honk.log()
    );
}
