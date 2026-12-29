//! Starts the real Windows client with a remote rule set and no `data_dir`.
#![cfg(windows)]

use std::io::{BufRead as _, BufReader, Write as _};
use std::process::Command;
use std::time::{Duration, Instant};

/// The rule set as the client stored it, or its log when it stored none.
fn downloaded(url: &str, format: &str, file: &str) -> Result<Vec<u8>, String> {
    let directory = tempfile::tempdir().unwrap();
    let config = directory.path().join("config.json");
    let source = serde_json::json!({
        "route": {
            "rule_set": [{ "tag": "list", "type": "remote", "format": format, "url": url }],
            "final": "direct"
        }
    });
    std::fs::write(&config, source.to_string()).unwrap();
    let log_path = directory.path().join("log.txt");
    let log = std::fs::File::create(&log_path).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_honk-box"))
        .arg("--config")
        .arg(&config)
        .env("LOCALAPPDATA", directory.path())
        .stdout(log.try_clone().unwrap())
        .stderr(log)
        .spawn()
        .unwrap();
    let stored = directory.path().join("honk").join("rule_sets").join(file);
    let deadline = Instant::now() + Duration::from_secs(60);
    while !stored.is_file() && Instant::now() < deadline && child.try_wait().unwrap().is_none() {
        std::thread::sleep(Duration::from_millis(50));
    }
    let _ = child.kill();
    child.wait().unwrap();
    std::fs::read(&stored).map_err(|_| std::fs::read_to_string(&log_path).unwrap())
}

#[test]
fn a_remote_rule_set_is_stored_in_the_default_data_directory() {
    const RULES: &str = r#"{"version":3,"rules":[{"domain_suffix":["example"]}]}"#;
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/list.json", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        for line in BufReader::new(stream.try_clone().unwrap()).lines() {
            if line.unwrap().is_empty() {
                break;
            }
        }
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{RULES}",
            RULES.len()
        )
        .unwrap();
    });
    let stored = downloaded(&url, "source", "list.json");
    assert_eq!(
        stored.unwrap_or_else(|log| panic!("{log}")),
        RULES.as_bytes()
    );
}

/// Needs the internet: only a public server shows that the client trusts public roots.
#[test]
fn a_remote_rule_set_is_downloaded_from_a_public_https_server() {
    let url =
        "https://raw.githubusercontent.com/SagerNet/sing-geosite/rule-set/geosite-anthropic.srs";
    let mut stored = downloaded(url, "binary", "list.srs");
    for _ in 0..2 {
        // A network error may pass; a refused certificate fails every time.
        stored = stored.or_else(|_| downloaded(url, "binary", "list.srs"));
    }
    let stored = stored.unwrap_or_else(|log| panic!("{log}"));
    assert!(stored.starts_with(b"SRS"), "{} bytes", stored.len());
}
