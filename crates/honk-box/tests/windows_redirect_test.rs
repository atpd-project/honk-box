//! Starts the real Windows client on a provider and a rule set that redirect.
#![cfg(windows)]

use std::io::{BufRead as _, BufReader, Write as _};
use std::net::{SocketAddr, TcpListener};
use std::process::Command;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

const RULES: &str = r#"{"version":3,"rules":[{"domain_suffix":["example"]}]}"#;
const NODES: &str =
    r#"{"outbounds":[{"type":"socks","tag":"a","server":"127.0.0.1","server_port":1}]}"#;

fn answer(path: &str) -> String {
    let body = match path {
        "/nodes" => NODES,
        "/rules" => RULES,
        _ => {
            let to = path.split('?').next().unwrap().trim_start_matches("/to");
            return format!(
                "HTTP/1.1 302 Found\r\nLocation: {to}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            );
        }
    };
    format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

/// Redirects `/to/x?…` to `/x` and hands over the head of every request.
fn serve() -> (SocketAddr, Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let (sender, heads) = channel();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut head = String::new();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            while !head.ends_with("\r\n\r\n") {
                assert!(reader.read_line(&mut head).unwrap() > 0);
            }
            let path = head.split(' ').nth(1).unwrap().to_owned();
            stream.write_all(answer(&path).as_bytes()).unwrap();
            if sender.send(head.to_lowercase()).is_err() {
                return;
            }
        }
    });
    (address, heads)
}

#[test]
fn a_redirected_download_never_shows_the_configured_url() {
    let (address, heads) = serve();
    let directory = tempfile::tempdir().unwrap();
    let config = directory.path().join("config.json");
    let source = serde_json::json!({
        "providers": [{
            "type": "remote",
            "tag": "provider",
            "url": format!("http://{address}/to/nodes?token=SUPERSECRET")
        }],
        "route": {
            "rule_set": [{
                "tag": "list",
                "type": "remote",
                "format": "source",
                "url": format!("http://{address}/to/rules?token=SUPERSECRET")
            }],
            "final": "direct"
        },
        "experimental": { "runtime": { "data_dir": directory.path().join("data") } }
    });
    std::fs::write(&config, source.to_string()).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_honk-box"))
        .arg("--config")
        .arg(&config)
        .spawn()
        .unwrap();
    let mut redirected = Vec::new();
    while redirected.len() < 2 {
        let Ok(head) = heads.recv_timeout(Duration::from_secs(60)) else {
            break;
        };
        if !head.starts_with("get /to/") {
            redirected.push(head);
        }
    }
    let _ = child.kill();
    child.wait().unwrap();
    for path in ["get /nodes ", "get /rules "] {
        let head = redirected.iter().find(|head| head.starts_with(path));
        let head = head.unwrap_or_else(|| panic!("no request for {path}: {redirected:?}"));
        assert!(
            !head.contains("referer") && !head.contains("supersecret"),
            "{head}"
        );
    }
}
